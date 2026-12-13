#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
wasm="${CARGO_TARGET_DIR:-$(pwd)/../target}/wasm32-unknown-unknown/release/dian_wasm.wasm"
for feature in engine pdf; do
  cargo build -p dian-wasm --release --locked --target wasm32-unknown-unknown --no-default-features --features "$feature" --config profile.release.strip=false --config 'profile.release.opt-level="z"'
  name="dian_$feature"
  dist="dian-$feature/dist"
  mkdir -p "$dist"
  find "$dist" -mindepth 1 -delete
  for target in nodejs module web; do
    wasm-bindgen "$wasm" --target "$target" --out-dir "$dist/$target" --out-name "$name" --remove-name-section --remove-producers-section
  done
  mv "$dist/nodejs/$name.js" "$dist/nodejs.cjs"
  mv "$dist/module/$name.js" "$dist/module.js"
  mv "$dist/web/$name.js" "$dist/web.js"
  mv "$dist/module/$name.d.ts" "$dist/module/${name}_bg.wasm" "$dist/"
  rm -r "$dist/nodejs" "$dist/module" "$dist/web"
  cp ../LICENSE "$dist/"
  cargo about generate -m ../crates/dian-wasm/Cargo.toml --no-default-features --features "$feature" --frozen --fail ../crates/dian-wasm/about.hbs -o "$dist/THIRD-PARTY-LICENSES.md"
done
cp ../crates/dian-pdf/fonts/LICENSE-DejaVu dian-pdf/dist/
