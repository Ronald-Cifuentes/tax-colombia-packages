# Security

## Reporting a vulnerability

Report vulnerabilities privately through this repository's **Security** tab (**Report a vulnerability**). Do not open
public issues for them.

## Secrets

This repository follows the
[Tax Colombia security policy](https://github.com/Ronald-Cifuentes/tax-colombia-docs/blob/main/content/security.md).
In short:

- No secret lives in the repository, an image, a compose file or a default value: no private keys, certificates with
  keys, passwords, tokens or password hashes, not even throwaway test values.
- Tests generate the credentials they need at run time. `dian-test-credentials` derives keys and PKCS#12 keystores in
  memory from public seeds; they protect nothing and no system trusts them.
- Services read secrets from files named by `<NAME>_FILE`. Docker Compose mounts them at `/run/secrets` from its
  `secrets:` section, fed by environment variables that `infisical run` injects. A service stops when a secret it
  needs is missing, and no secret is ever printed.
- CI scans the whole Git history with gitleaks 8.30.1 and `.gitleaks.toml` on every push and pull request.

## Containers

- Every image is pinned by tag and digest, and every process runs as a non-root user.
- Root filesystems are read-only, with tmpfs or volumes only where a process writes. The single exception is the
  one-shot `odoo-init` service: Docker Compose copies environment-sourced secrets into the container filesystem and
  refuses to do so for read-only services, so `odoo-init` keeps a writable root filesystem while it creates the
  demo database. It publishes no port, reaches only the internal database network and exits when done. The
  long-running Odoo service receives no secret, keeps its root filesystem read-only and has the database manager
  disabled.
- Every Linux capability is dropped and `no-new-privileges` is set on every service.
- Databases live on internal networks; the only published port binds to `127.0.0.1`.
- Long-running services have health checks, services start in dependency order, and all of them run with memory and
  CPU limits.
- No container mounts the Docker socket.

## Supply chain

- `Cargo.lock` and `npm/package-lock.json` are committed and used with `--locked` and `npm ci`; npm installs run
  without lifecycle scripts and `npm audit signatures` checks the registry signatures.
- Dependabot proposes Cargo, npm, Docker, Docker Compose and GitHub Actions updates after a seven-day cooldown.
- Actions are pinned by commit SHA and every workflow starts with read-only permissions.
- Crates and npm packages are published only from GitHub Actions through trusted publishing, from the `release`
  environment; npm packages carry provenance attestations.

## Known advisories

`cargo audit` ignores two advisories in `.cargo/audit.toml`:

- [RUSTSEC-2026-0194](https://rustsec.org/advisories/RUSTSEC-2026-0194) and
  [RUSTSEC-2026-0195](https://rustsec.org/advisories/RUSTSEC-2026-0195) report denial of service in `quick-xml` 0.38
  when it parses untrusted XML. `dian-pdf` pulls it in through `typst` → `hayagriva` → `citationberg`, which uses it
  only to read CSL bibliography styles. `dian-pdf` compiles its own embedded templates, which never cite or
  load a bibliography, and passes document data as values, never as Typst source, so that code cannot be reached. The
  latest `citationberg` (0.7.0) still requires `quick-xml` 0.38; remove both entries as soon as a release moves to
  0.41 or later.

`cargo audit` also prints "unmaintained" warnings for crates that `typst` depends on; they report no vulnerability.
