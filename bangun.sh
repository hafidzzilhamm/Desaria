#!/bin/sh
# Merakit game ke folder docs/ (yang dipakai GitHub Pages).
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp -r web/* docs/
cp aset/huruf.ttf seni/logo/logo.svg seni/logo/ikon*.png docs/
cp target/wasm32-unknown-unknown/release/desaria.wasm docs/
touch docs/.nojekyll
cd docs
# Nomor versi di alamat berkas, supaya browser tidak mencampur berkas lama dan baru
versi=$(cat desaria.wasm index.html ./*.js suara/* | cksum | cut -d' ' -f1)
sed -i.lama -E "s/(src=\"[a-z]+\.js|desaria\.wasm)/\1?v=$versi/g" index.html
rm index.html.lama
# Daftar berkas yang disimpan di perangkat untuk main tanpa internet
daftar="'./', 'desaria.wasm?v=$versi'"
for b in $(sed -nE 's/.*src="([a-z]+\.js\?v=[0-9]+)".*/\1/p' index.html) aplikasi.webmanifest huruf.ttf logo.svg ikon.png suara/*; do
  daftar="$daftar, '$b'"
done
sed -i.lama "s|VERSI_BERKAS|desaria-$versi|; s|/\* DAFTAR_BERKAS \*/|$daftar|" pekerja.js
rm pekerja.js.lama
