import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { once } from "node:events";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { after, before, test } from "node:test";
import { promisify } from "node:util";
import { chromium } from "playwright-core";
import { unstable_startWorker } from "wrangler";

const execute = promisify(execFile);
const workspace = new URL("../../", import.meta.url);
const fixtures = new URL("crates/dian-wasm/tests/fixtures/", workspace);
const apidianCufe = "af8eaffc8985ba3c76ed45c8ca6999b19486b00f191ec9c5fc61293aabb9a9ffd0b213e5c96e3e45542123714ebff359";
const packages = ["dian-engine", "dian-pdf"];
const consumer = await mkdtemp(join(tmpdir(), "dian-smoke-"));
const environment = { ...process.env, DENO_DIR: join(consumer, ".deno"), npm_config_cache: join(consumer, ".npm") };
const contentTypes = { ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".wasm": "application/wasm" };
const importMap = JSON.stringify({ imports: Object.fromEntries(packages.map((name) => [name, `/node_modules/${name}/browser.js`])) });
const html = `<!doctype html><html lang="en"><title>smoke</title><script type="importmap">${importMap}</script></html>`;
let baseline;

async function output(command, ...args) {
  const { stdout } = await execute(command, args, { cwd: consumer, env: environment });
  return JSON.parse(stdout);
}

async function serve(request, response) {
  const { pathname } = new URL(request.url, "http://localhost");
  try {
    const body = pathname === "/" ? html : await readFile(join(consumer, pathname));
    response.writeHead(200, { "content-type": contentTypes[extname(pathname) || ".html"] }).end(body);
  } catch {
    response.writeHead(404).end();
  }
}

before(async () => {
  await cp(new URL("consumer/", import.meta.url), consumer, { recursive: true });
  const keystoreFile = join(consumer, "keystore.json");
  await execute("cargo", ["run", "--quiet", "--locked", "--package", "dian-test-credentials", "--", keystoreFile], { cwd: workspace });
  const { password, pkcs12 } = JSON.parse(await readFile(keystoreFile, "utf8"));
  await rm(keystoreFile);
  const documents = JSON.parse(await readFile(new URL("documents.json", fixtures), "utf8"));
  documents.signature.password = password;
  documents.transmission.security.password = password;
  await writeFile(join(consumer, "documents.json"), JSON.stringify(documents));
  const logo = await readFile(new URL("logo.png", fixtures));
  await writeFile(join(consumer, "binaries.json"), JSON.stringify({ pkcs12, logo: logo.toString("base64") }));
  const tarballs = [];
  for (const name of packages) {
    const { stdout } = await execute("npm", ["pack", "--silent", "--pack-destination", consumer], { cwd: new URL(`../${name}/`, import.meta.url), env: environment });
    tarballs.push(join(consumer, stdout.trim()));
  }
  await execute("npm", ["install", "--offline", "--no-audit", "--no-fund", ...tarballs], { cwd: consumer, env: environment });
  baseline = await output("node", "host.js");
});

after(() => rm(consumer, { recursive: true, force: true }));

test("node 26 renders, stamps, signs, packs and prints every document family like apidian", () => {
  assert.equal(baseline.code, apidianCufe);
  assert.equal(baseline.qr, `https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=${apidianCufe}`);
  assert.equal(baseline.request.url, "https://vpfe-hab.dian.gov.co/WcfDianCustomerServices.svc");
  assert.match(baseline.request.body, /<wcf:SendBillSync><wcf:fileName>z09001234560002600000001\.zip<\/wcf:fileName><wcf:contentFile>UEsDB/);
  assert.deepEqual(baseline.checks, { pointOfSale: true, aval: true, pdfs: true });
  assert.equal(Object.keys(baseline.documents).length, 9);
  assert.equal(Object.keys(baseline.pdfs).length, 8);
});

test("node 26 requires the packages", async () => {
  assert.deepEqual(await output("node", "host.cjs"), baseline);
});

for (const [runtime, command] of [["node 22", "node22"], ["node 24", "node24"], ["bun", "bun"]]) {
  test(`${runtime} imports the packages`, async () => {
    assert.deepEqual(await output(command, "host.js"), baseline);
  });

  test(`${runtime} requires the packages`, async () => {
    assert.deepEqual(await output(command, "host.cjs"), baseline);
  });
}

test("deno imports the packages without permissions", async () => {
  assert.deepEqual(await output("deno", "run", "--no-prompt", "host.js"), baseline);
});

test("workerd runs the packages inside a Worker", async () => {
  const worker = await unstable_startWorker({ config: join(consumer, "wrangler.json") });
  try {
    const response = await worker.fetch("http://localhost/");
    assert.deepEqual(await response.json(), baseline);
  } finally {
    await worker.dispose();
  }
});

test("chromium runs the packages in a page", async () => {
  const server = createServer(serve).listen(0, "127.0.0.1");
  await once(server, "listening");
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    const result = await page.evaluate(async (names) => {
      const [{ run }, ...engines] = await Promise.all(["/scenario.js", ...names].map((specifier) => import(specifier)));
      return run(...engines);
    }, packages);
    assert.deepEqual(result, baseline);
  } finally {
    await browser.close();
    server.close();
  }
});

test("typescript resolves the declarations", async () => {
  for (const options of [["--module", "nodenext"], ["--module", "preserve", "--moduleResolution", "bundler"]]) {
    await assert.doesNotReject(execute("tsc", ["--noEmit", "--strict", ...options, "consumer.ts"], { cwd: consumer }));
  }
});
