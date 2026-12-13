import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const entries = [
  { name: "dian-engine", binding: "stamp" },
  { name: "dian-pdf", binding: "renderPdf" },
];

for (const { name, binding } of entries) {
  test(`${name} browser entry instantiates the wasm fetched next to its glue`, async (context) => {
    const wasm = new URL(`../${name}/dist/${name.replace("-", "_")}_bg.wasm`, import.meta.url);
    const fetch = context.mock.method(globalThis, "fetch", async (url) =>
      new Response(await readFile(url), { headers: { "content-type": "application/wasm" } }),
    );
    const entry = await import(`../${name}/browser.js`);
    assert.equal(fetch.mock.calls[0].arguments[0].href, wasm.href);
    assert.throws(() => entry[binding]("{"), { name: "Error", message: "EOF while parsing an object at line 1 column 1" });
  });
}
