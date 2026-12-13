# dian-pdf

The graphic representation (PDF) of Colombian DIAN electronic documents with apidian's designs, typeset by the Tax
Colombia `dian-pdf` Rust crate (Typst and embedded DejaVu fonts) compiled to WebAssembly. It is a separate package
from `dian-engine` because the typesetter and its fonts weigh several megabytes: install it only where documents are
printed.

```sh
npm install dian-pdf
```

## Runtimes

| Runtime | Export condition | How the WebAssembly is loaded |
|---|---|---|
| Node.js, `import` and `require` | `node` → `dist/nodejs.cjs` | `fs.readFileSync` next to the glue |
| Bun | `node` → `dist/nodejs.cjs` | same as Node.js |
| Deno | `deno` → `dist/module.js` | source phase import, no permission needed |
| Cloudflare Workers | `workerd` → `dist/module.js` | source phase import, within the 64 MiB Worker size limit of every plan |
| Browsers and bundlers | `default` → `browser.js` | `fetch` of `dist/dian_pdf_bg.wasm`, awaited at module top level |

The packed tarball is tested on Node.js 22, 24 and 26 (`import` and `require`), Bun 1.4, Deno 2.9, workerd through
wrangler 4.173 and headless Chromium 160.

With Vite, add `dian-pdf` to `optimizeDeps.exclude` and keep `build.target` at `es2022` or later.

## Usage

```js
import { renderInvoicePdf } from "dian-pdf";

const pdf = renderInvoicePdf(
  JSON.stringify({ company, resolution, stamped, today, template, representation, request }),
  logo,
  signature,
  providerLogo,
);
```

Every function returns the PDF as a `Uint8Array` or throws an `Error` with the typesetter message. The three image
arguments are optional `Uint8Array`s with the company logo, the signature and the software provider logo.

| Function | Input |
|---|---|
| `renderInvoicePdf` | invoice, export, contingency, support and equivalent documents (POS included) |
| `renderCreditNotePdf` | credit notes, support document adjustments and equivalent credit notes |
| `renderDebitNotePdf` | debit notes and equivalent debit notes |
| `renderEventPdf` | `{ ..., request, attached_document }`: the event and the AttachedDocument it answers |
| `renderPayrollPdf`, `renderPayrollAdjustmentPdf` | `{ company, stamped, time, software_id, representation?, request }` |
| `renderPdf` | a printable document already laid out by the caller |

The invoice, note and event inputs share `{ company, resolution, stamped, today, template, representation, request }`:
`company` is the same object `dian-engine` takes in `issuer.company`, `stamped` is the `{ xml, code, qr }` returned by
`stamp`, `today` is `{ date, time }`, `resolution` is `{ number, date, prefix, from, to, valid_from, valid_to }` as
printed on the document, `template` is apidian's `{ number, receipt, own_stylesheet }`, `representation` carries
apidian's printing fields (`head_note`, `foot_note`, `seller`, `bank_accounts`, `previous_balance`…) and `request` is
the apidian body of the document. `renderPdf` takes `dian_pdf::printable_document::PrintableDocument` as JSON.

`dist/THIRD-PARTY-LICENSES.md` lists the licenses of every Rust crate compiled into the WebAssembly module.
