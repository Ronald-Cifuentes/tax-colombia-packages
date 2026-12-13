# dian-test-credentials

> **For tests only. Never use these keys or certificates in production.**
>
> Every private key, certificate and keystore password in this crate is derived from a fixed seed that is published
> in its source code. Anyone can rebuild them byte for byte, so they protect nothing. Do not sign real documents with
> them, do not trust their certificates, do not ship them in a production build, and add the crate only under
> `[dev-dependencies]`.

Deterministic PKCS#12 keystores and X.509 chains for testing XAdES signatures and WS-Security messages for the
Colombian DIAN, without keeping a single key file in your repository. The crate derives the keys in memory at test
time from public seeds, so the same bytes come out on every run and every machine, and signed fixtures stay
byte-exact.

```toml
[dev-dependencies]
dian-test-credentials = "0.1"
```

```rust
use dian_signature::Credentials;

let keystore = dian_test_credentials::modern();
let credentials = Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)?;
```

## Keystores

Each function returns a `&'static Keystore` with the PKCS#12 bytes (`pkcs12`) and the password that opens them
(`password`). The password is derived from a seed too, so it is not a secret either.

| Function | Contents |
|---|---|
| `modern()` | RSA-2048 signing key and its chain (leaf plus test root), protected with PBES2, AES-256-CBC and an HMAC-SHA-256 MAC |
| `legacy()` | The same key and chain protected with RC2-40, 3DES and an HMAC-SHA-1 MAC, the way older certification authorities export them |
| `elliptic_curve()` | A P-256 key instead of RSA, for testing how unsupported keys are rejected |
| `certificates_only()` | The test root certificate without any private key |
| `oversized_serial()` | A leaf whose serial number is longer than RFC 5280 allows |
| `oversized_issuer_serial()` | A chain whose issuing authority has an oversized serial number |
| `expired()` | A leaf that was valid only from 2020-01-01 to 2020-01-02 |

`random_secret()` returns 32 bytes from the operating system's random generator as 64 hexadecimal characters, for
tests that need a fresh value on every run.

The certificates name a fictitious authority, `AC Raíz de Pruebas` (valid until 2036-01-01), and a fictitious
company, `EMPRESA DE PRUEBAS SAS` (valid from 2026-01-01 to 2031-12-31). No certification authority issued them,
so no real system trusts them.

## Other runtimes

The crate also builds a binary that writes the `modern()` keystore as JSON, so tests in other languages can use the
same credentials:

```sh
cargo install dian-test-credentials
dian-test-credentials keystore.json
```

The file holds `password` and `pkcs12` (Base64).

## License

MIT. Part of [tax-colombia-packages](https://github.com/Ronald-Cifuentes/tax-colombia-packages).
