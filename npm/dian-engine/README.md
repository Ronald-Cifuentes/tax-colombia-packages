# dian-engine

The Tax Colombia DIAN engine, compiled from the same Rust crates (`dian`, `dian-signature`, `dian-transmission`,
`dian-payroll`) to WebAssembly. It renders apidian-shaped JSON into UBL 2.1 documents, payroll and RIPS, computes
CUFE, CUDE, CUDS and CUNE codes, signs with XAdES-EPES, builds signed DIAN SOAP requests and parses their responses.
The graphic representation lives in the separate `dian-pdf` package.

```sh
npm install dian-engine
```

## Runtimes

One WebAssembly binary serves every runtime; `package.json` conditional exports pick the loader.

| Runtime | Export condition | How the WebAssembly is loaded | Calling DIAN |
|---|---|---|---|
| Node.js, `import` and `require` | `node` → `dist/nodejs.cjs` | `fs.readFileSync` next to the glue, compiled synchronously | `fetch` |
| Bun | `node` → `dist/nodejs.cjs` | same as Node.js | `fetch` |
| Deno | `deno` → `dist/module.js` | source phase import, no permission needed | `fetch` with `--allow-net=vpfe.dian.gov.co,vpfe-hab.dian.gov.co` |
| Cloudflare Workers | `workerd` → `dist/module.js` | source phase import of the module wrangler uploads | `fetch` |
| Browsers and bundlers | `default` → `browser.js` | `fetch` of `dist/dian_engine_bg.wasm`, awaited at module top level | through your own proxy: DIAN sends no CORS headers |

The packed tarball is tested on Node.js 22, 24 and 26 (`import` and `require`), Bun 1.4, Deno 2.9, workerd through
wrangler 4.173 and headless Chromium 160; the same run type-checks the declarations with TypeScript 6 under `nodenext`
and `bundler` resolution.

Every runtime exposes the same synchronous functions as soon as the import resolves. With Vite, add `dian-engine` to
`optimizeDeps.exclude` so the `.wasm` URL keeps pointing at the package, and keep `build.target` at `es2022` or later
(the default since Vite 7) for the top-level await.

## Usage

Inputs are JSON strings, PKCS#12 keystores are `Uint8Array`s, and every function throws an `Error` with the engine
message on failure. Nothing reads the clock: pass the dates and times you want in the documents and signatures.

```js
import { renderInvoice, signDocument, soapRequest, soapResponse, stamp, zipDocument } from "dian-engine";

const xml = renderInvoice(JSON.stringify({ issuer, resolution, today: { date: "2026-12-11", time: "10:15:30" }, request }));
const stamped = JSON.parse(stamp(JSON.stringify({ xml, software_id, software_pin, technical_key: resolution.technical_key })));
const signed = signDocument(
  JSON.stringify({ xml: stamped.xml, password, extension_content_position: 1, signing_time: new Date().toISOString(), claimed_role: "supplier" }),
  pkcs12,
);
const content_file = zipDocument(JSON.stringify({ file_name: "z.zip", xml: signed }));
const now = Date.now();
const call = JSON.parse(
  soapRequest(
    JSON.stringify({
      operation: "SendBillSync",
      parameters: { file_name: "z.zip", content_file },
      environment: "habilitation",
      password,
      created: new Date(now).toISOString(),
      expires: new Date(now + 60_000).toISOString(),
    }),
    pkcs12,
  ),
);
const reply = await fetch(call.url, call);
const result = JSON.parse(soapResponse(JSON.stringify({ operation: "SendBillSync", xml: await reply.text() })));
```

`soapRequest` returns `{ url, method, headers, body }`, a ready `fetch` request: send it with `fetch`, a proxy or any
HTTP client.

## Functions

| Function | Input | Output |
|---|---|---|
| `catalog(name)` | apidian table name, e.g. `municipalities` or `type_workers` | JSON array of rows |
| `checkDigit(identification_number)` | NIT digits | check digit, or `undefined` when they are not digits |
| `renderInvoice`, `renderAiuInvoice`, `renderMandateInvoice`, `renderTransportInvoice` | `{ issuer, resolution, today, request }` for document types 1, 2, 3, 11, 12 and the equivalent documents 15 (POS) to 24 | UBL XML |
| `renderCreditNote`, `renderDebitNote` | `{ issuer, resolution, today, request }` for types 4, 13, 26 and 5, 25 | UBL XML |
| `renderEvent` | `{ issuer, today, request, attached_document }` for every event, RADIAN 035 to 051 included | ApplicationResponse XML |
| `renderAttachedDocument` | `{ issuer, today, document, application_response, code, receiver? }` | AttachedDocument XML |
| `renderRips` | `{ obligated, invoice, note?: { kind, number }, request: { usuarios } }` | RIPS JSON |
| `stamp` | `{ xml, software_id, software_pin, technical_key? }` | `{ xml, code, qr }` |
| `renderPayroll`, `renderPayrollAdjustment` | `{ issuer, time, request }`, with `software_pin` in `issuer` | `{ xml, code, qr }` |
| `credentials` | `{ password }`, keystore | `{ certificate, valid_until }` |
| `signDocument` | `{ xml, password, extension_content_position, signing_time, claimed_role }`, keystore | signed XML |
| `verifyDocument` | signed XML | nothing, or throws |
| `zipDocument` | `{ file_name, xml }` | base64 ZIP |
| `soapRequest` | `{ operation, parameters, environment, password, created, expires }`, keystore | `{ url, method, headers, body }` |
| `soapResponse` | `{ operation, xml }` | parsed response JSON |

`issuer` is `{ company, software_id, type_environment_id, type_currency_id, catalog_url }`, where `company` holds
`name`, `email`, `identification_number`, `dv`, `type_document_identification_id`, `type_organization_id`,
`type_regime_id`, `type_liability_id`, `type_liability_ids`, `municipality_id`, `country_id`, `language_id`, `tax_id`,
`merchant_registration`, `address` and `phone`. `resolution` mirrors apidian's resolution:
`type_document_id`, `prefix`, `resolution`, `technical_key`, `from`, `to`, `date_from`, `date_to`. `request` is the
body apidian accepts for the same document. `environment` is `habilitation` or `production`, and `operation` is the
name of any DIAN web service operation, with `parameters` in snake case.

`dist/THIRD-PARTY-LICENSES.md` lists the licenses of every Rust crate compiled into the WebAssembly module.
