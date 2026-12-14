# tax-colombia-packages

Reusable packages for Colombian DIAN electronic invoicing: a Rust engine published as crates, the same engine compiled
to WebAssembly and published as npm packages, and Odoo 20 addons. They render UBL 2.1 invoices, notes, events,
payroll and RIPS documents, compute CUFE, CUDE, CUDS and CUNE codes, sign with XAdES-EPES, build the secured SOAP
messages of the DIAN web service and print the graphic representation as PDF.

The documentation of the whole Tax Colombia project lives in
[tax-colombia-docs](https://github.com/Ronald-Cifuentes/tax-colombia-docs).

## Packages

| Package | Registry | What it does |
|---|---|---|
| [`dian`](crates/dian) | crates.io | UBL 2.1 documents, CUFE/CUDE/CUDS codes, events, attached documents and RIPS |
| [`dian-signature`](crates/dian-signature) | crates.io | XAdES-EPES enveloped signatures, Canonical XML and WS-Security |
| [`dian-transmission`](crates/dian-transmission) | crates.io | Secured SOAP 1.2 messages, ZIP packaging and response parsing for every DIAN operation |
| [`dian-payroll`](crates/dian-payroll) | crates.io | Electronic payroll and payroll adjustment documents with their CUNE |
| [`dian-pdf`](crates/dian-pdf) | crates.io | PDF graphic representation, typeset with Typst |
| [`dian-test-credentials`](crates/dian-test-credentials) | crates.io | Test-only keystores derived from public seeds, for `[dev-dependencies]` only |
| [`dian-engine`](npm/dian-engine) | npm | `dian`, `dian-signature`, `dian-transmission` and `dian-payroll` as WebAssembly for Node.js, Bun, Deno, browsers and Cloudflare Workers |
| [`dian-pdf`](npm/dian-pdf) | npm | `dian-pdf` as WebAssembly for the same runtimes |
| [`l10n_co_apidian`](odoo/l10n_co_apidian) | Odoo addon | Electronic invoices, notes, support documents and RADIAN events through an apidian-compatible API |
| [`l10n_co_apidian_pos`](odoo/l10n_co_apidian_pos) | Odoo addon | Point of sale electronic equivalent documents and their adjustment notes |

`crates/dian-wasm` holds the WebAssembly bindings behind both npm packages and is not published as a crate. The
crates support Rust 1.94 or later (`rust-version`); builds and CI use the toolchain pinned in `rust-toolchain.toml`.

## Requirements

Docker with the Compose plugin; nothing else is installed on the host. Everything was verified with Docker Engine 29.8
and Docker Compose 5.5.1.

## Run the Odoo demo

```sh
infisical run -- docker compose up
```

`docker compose up` starts PostgreSQL 18 and Odoo 20 with both addons in the addons path, and serves Odoo at
<http://127.0.0.1:8069>. A one-shot `odoo-init` service creates the `demo` database and sets the password of the
`admin` user from the `ODOO_ADMIN_PASSWORD` secret before Odoo starts. `odoo-init` is the only service without a
read-only root filesystem, because Docker Compose refuses to deliver `environment:`-sourced secrets to read-only
containers. Log in as `admin`, open **Apps**, remove the **Apps** filter, search for `apidian` and install the addons.

The database and its filestore persist in the `db-data` and `odoo-data` volumes. `docker compose down -v` deletes them.
The admin password is set from the secret again on every start.

## Test

```sh
docker compose run --rm test
```

The `test` service is the single entry point. It depends on one service per toolchain; they run one after another to
keep memory bounded, and the command exits non-zero as soon as one of them fails:

| Service | Gates |
|---|---|
| `odoo-test` | every test of both addons on Odoo 20 and a throwaway PostgreSQL, with 100% line and branch coverage |
| `rust` | `cargo fmt`, `cargo audit`, `cargo clippy -D warnings` on every target and on `wasm32-unknown-unknown` with the `engine` and `pdf` features, `cargo check` with the minimum supported Rust version, `cargo llvm-cov` at 100% of lines after `cargo llvm-cov clean`, and `cargo publish --workspace --dry-run --locked` |
| `npm` | `npm audit`, `npm audit signatures`, ESLint, the WebAssembly build of both features, unit tests at 100% of lines, branches and functions, and smoke tests of the packed tarballs on Node.js 22, 24 and 26 (`import` and `require`), Bun, Deno, workerd, Chromium and TypeScript |

When a gate fails, the run stops with `service "<name>" didn't complete successfully` and
`docker compose --profile test logs <name>` shows what happened. One toolchain can run alone, for example
`docker compose run --rm --no-deps rust`.

Dependabot does not update the `node22`, `node24` and `node26` stages of the `Dockerfile`: it would move all three to
the newest Node.js and drop the older ones from the smoke matrix. Bump each within its own major by hand, and add or
remove a stage when a Node.js line enters or leaves LTS. It also skips TypeScript majors: with TypeScript 7,
`ts-api-utils`, which `typescript-eslint` and `eslint-plugin-sonarjs` load, fails with `Cannot read properties of
undefined (reading 'Intrinsic')` and ESLint stops.

Images are rebuilt on every run, so the tests always see the current tree. The Cargo registry and target directory
are kept in the `cargo-home` and `cargo-target` volumes between runs; `docker compose --profile test down -v` removes
them along with everything else.

## Configure

| Setting | Used by | How to set it |
|---|---|---|
| `ODOO_ADMIN_PASSWORD` | `docker compose up` | Secret. Export it or inject it with `infisical run`; `odoo-init` reads it from `/run/secrets/odoo_admin_password` through `ODOO_ADMIN_PASSWORD_FILE` and stops when it is missing or empty. |

The tests need no secret: they generate every credential at run time with `dian-test-credentials`. The demo PostgreSQL
accepts connections without a password only because it sits on an internal network that nothing outside Compose can
reach.

## Reports and SonarQube

Each test run leaves its reports and the packed npm tarballs in the `artifacts` volume. Copy them out and scan:

```sh
docker compose cp npm:/workspace/artifacts/. artifacts/
infisical run -- sonar-scanner
```

`sonar-project.properties` reads `artifacts/rust.lcov`, `artifacts/clippy.json`, `artifacts/npm.lcov` and
`artifacts/odoo.xml`; the scanner takes `SONAR_HOST_URL` and `SONAR_TOKEN` from the environment.

## Release

Both release workflows run the full test suite first and publish from the protected `release` environment through
trusted publishing, without long-lived registry tokens:

- a `crates-v<version>` tag publishes the six crates to crates.io;
- an `npm-v<version>` tag publishes `dian-engine` and `dian-pdf` to npm with provenance attestations.

crates.io and npm only let you configure trusted publishing for a name that already exists, so the first version of
each crate and package is published once by hand.

## Security

See [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). `dian-pdf` also embeds the DejaVu fonts under the Bitstream Vera license.
