# DESARIA

![Logo DESARIA](seni/logo/logo.svg)

Game simulasi kehidupan kampung tepi sungai, terinspirasi dari Kalimantan Selatan. Isometrik 2D, dimainkan di browser HP maupun PC.

Dibuat dengan Rust, [Macroquad](https://macroquad.rs), dan WebAssembly.

## Yang sudah ada

- Kampung kecil: rumah keluarga, warung, rumah Bubungan Tinggi, titian, jukung, kebun
- Tokoh yang bisa berjalan, digambar berlapis (badan, baju, rambut)
- Kontrol geser jari atau tetikus, WASD, dan tombol panah

- Memancing: enam jenis ikan sungai, beda peluang siang dan malam
- Berkebun: cabai, terong, dan jagung, disiram tiap hari sampai panen
- Energi, jam, malam hari, dan tidur. Satu hari lamanya 12 menit

Warung, warga, simpan permainan, dan cerita masih dikerjakan.

## Menjalankan

```sh
rustup target add wasm32-unknown-unknown
./bangun.sh
python3 -m http.server -d docs
```

Lalu buka `http://localhost:8000`. `cargo test` memeriksa aturan kebun, energi, memancing, dan apakah semua tempat penting bisa dicapai.

Tombol di PC: `E` aksi, `Q` ganti bibit, `B` bakul.

## Isi folder

| Folder | Isi |
|---|---|
| `src/` | Kode game |
| `seni/` | Pembuat gambar. `peta.js` mengatur letak semua benda, `logo/` berisi logo SVG |
| `aset/` | Hasil dari `node seni/bangun.js` (butuh Playwright, Python, dan Pillow) |
| `web/` | Halaman HTML |
| `docs/` | Hasil akhir untuk GitHub Pages |

## Lisensi pihak lain

- Huruf Averia Serif Libre: SIL Open Font License, lihat `aset/huruf-lisensi.txt`
- `web/gl.js` dari miniquad: MIT / Apache-2.0
