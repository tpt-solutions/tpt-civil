#!/usr/bin/env bash
# Build the static page with the WebAssembly model, into dist/pages/.
#
#   tools/build-pages.sh
#
# Needs the wasm32 target: rustup target add wasm32-unknown-unknown
# Then serve dist/pages/ with any static file server (no tpt-civil server is needed), or let the
# Pages workflow publish it (.github/workflows/pages.yml).
set -euo pipefail

cd "$(dirname "$0")/.."
OUT=dist/pages

cargo build -q -p tpt-civil-wasm --target wasm32-unknown-unknown --release
rm -rf "$OUT" && mkdir -p "$OUT"
cp crates/tpt-civil-server/static/index.html crates/tpt-civil-server/static/app.js \
   crates/tpt-civil-server/static/wasm-bridge.js "$OUT/"
cp target/wasm32-unknown-unknown/release/tpt_civil_wasm.wasm "$OUT/tpt_civil.wasm"
echo "wrote $OUT (open $OUT/index.html through a static server; the page calls the model in WebAssembly)"
