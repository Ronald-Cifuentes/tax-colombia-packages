#!/bin/sh
set -eu

rm -f artifacts/rust.lcov artifacts/clippy.json
cargo fmt --all --check
cargo fetch --locked
cargo audit
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --locked --message-format=json -- -D warnings > artifacts/clippy.json
for feature in engine pdf; do
  cargo clippy --package dian-wasm --target wasm32-unknown-unknown --no-default-features --features "$feature" --locked -- -D warnings
done
cargo +msrv check --workspace --locked
cargo llvm-cov clean --workspace
cargo llvm-cov --workspace --locked --no-report
cargo llvm-cov report --summary-only --fail-under-lines 100
cargo llvm-cov report --lcov --output-path artifacts/rust.lcov
sed -i "s|^SF:$(pwd)/|SF:|" artifacts/rust.lcov
cargo llvm-cov clean
rm -rf "$CARGO_TARGET_DIR/package"
CARGO_PROFILE_DEV_DEBUG=0 cargo publish --workspace --dry-run --locked
