#!/bin/sh
# Merakit game ke folder docs/ (yang dipakai GitHub Pages).
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp -r web/* docs/
cp aset/huruf.ttf seni/logo/logo.svg seni/logo/ikon.png docs/
cp target/wasm32-unknown-unknown/release/desaria.wasm docs/
touch docs/.nojekyll
# Nomor versi di alamat berkas, supaya browser tidak mencampur berkas lama dan baru
versi=$(cat docs/desaria.wasm docs/*.js | cksum | cut -d' ' -f1)
sed -i.lama -E "s/(src=\"[a-z]+\.js|desaria\.wasm)/\1?v=$versi/g" docs/index.html
rm docs/index.html.lama
