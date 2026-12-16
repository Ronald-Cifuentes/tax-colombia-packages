FROM rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS rust
WORKDIR /workspace
COPY rust-toolchain.toml ./
RUN rustup toolchain install

FROM rust AS cargo-tools
RUN cargo install --locked --root /opt/cargo-tools cargo-audit@0.23.0 cargo-llvm-cov@0.9.4 wasm-bindgen-cli@0.2.130 \
 && cargo install --locked --root /opt/cargo-tools --features cli cargo-about@0.9.3

FROM node:22.24.0-trixie-slim@sha256:8aab0e10f343ab58893adc2250a47ec2bd1d3bf0d255e2d971a3045abbaea4e1 AS node22

FROM node:24.24.0-trixie-slim@sha256:dba4ec110a0d6a2f5c030319586a231e634325e344b80577e25f9cbf303aa6f7 AS node24

FROM node:26.15.0-trixie-slim@sha256:d1bc497dd8ceb2b022365a924f667bca16d1cfe64079911ede70f426a8346818 AS node26

FROM oven/bun:1.4.5-slim@sha256:b780593f3e10918cbdaec3d5a08d52224b9198069a65eb47812085c2ec007643 AS bun

FROM rust AS toolchain
ENV CARGO_HOME=/cache/cargo \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=lld" \
    CARGO_TARGET_DIR=/cache/target \
    CARGO_INCREMENTAL=0 \
    HOME=/tmp \
    NPM_CONFIG_UPDATE_NOTIFIER=false \
    PLAYWRIGHT_BROWSERS_PATH=/opt/playwright
COPY --from=cargo-tools /opt/cargo-tools/bin/ /usr/local/bin/
COPY --from=node22 /usr/local/bin/node /usr/local/bin/node22
COPY --from=node24 /usr/local/bin/node /usr/local/bin/node24
COPY --from=node26 /usr/local/bin/node /usr/local/bin/node
COPY --from=node26 /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
 && ln -s "$(rustc --print sysroot)/lib/rustlib/$(rustc --print host-tuple)/bin/gcc-ld/ld.lld" /usr/local/bin/ld.lld \
 && groupadd --gid 10001 builder \
 && useradd --uid 10001 --gid builder --home-dir /tmp --no-create-home --shell /usr/sbin/nologin builder \
 && install -d -o builder -g builder /cache/cargo /cache/target \
 && install -d -m 1777 artifacts
COPY npm/package.json npm/package-lock.json npm/
RUN apt-get update \
 && apt-get install --yes --no-install-recommends libxml2-utils=2.12.7+dfsg+really2.9.14-2.1+deb13u3 xmlsec1=1.2.41-1+b1 \
 && npm ci --prefix npm --ignore-scripts --no-audit --no-fund \
 && npm/node_modules/.bin/playwright-core install --with-deps --only-shell chromium \
 && rm -rf /var/lib/apt/lists/* /tmp/* /tmp/.[!.]*
COPY Cargo.toml Cargo.lock LICENSE ./
RUN export CARGO_HOME=/usr/local/cargo \
 && msrv="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml)" \
 && rustup toolchain install --profile minimal "$msrv" \
 && rustup toolchain link msrv "$(rustup run "$msrv" rustc --print sysroot)"
COPY .cargo .cargo
COPY crates crates
COPY npm npm
COPY scripts/rust.sh scripts/npm.sh scripts/
USER 10001:10001

FROM odoo:20.0-20261203@sha256:d6055b1c76fab523e9e441c8ce89d8392c634a18f28f604ad4b4d89c9dcff11b AS odoo
ENV PYTHONDONTWRITEBYTECODE=1
WORKDIR /workspace
COPY odoo/odoo.conf /etc/odoo/odoo.conf
COPY odoo/l10n_co_apidian odoo/l10n_co_apidian
COPY odoo/l10n_co_apidian_pos odoo/l10n_co_apidian_pos
COPY scripts/odoo-init.sh scripts/

FROM odoo AS odoo-test
USER root
RUN apt-get update \
 && apt-get install --yes --no-install-recommends python3-coverage=7.4.4+dfsg1-0ubuntu2 \
 && rm -rf /var/lib/apt/lists/* \
 && install -d -m 1777 artifacts
USER 100:101
COPY odoo/.coveragerc odoo/
COPY scripts/odoo-test.sh scripts/
