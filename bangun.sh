#!/bin/sh
# Merakit game ke folder docs/ (yang dipakai GitHub Pages).
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp web/* docs/
cp aset/huruf.ttf seni/logo/logo.svg seni/logo/ikon.png docs/
cp target/wasm32-unknown-unknown/release/desaria.wasm docs/
touch docs/.nojekyll
