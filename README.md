# DESARIA

![Logo DESARIA](seni/logo/logo.svg)

Game simulasi kehidupan kampung tepi sungai, terinspirasi dari Kalimantan Selatan. Isometrik 2D, dimainkan di browser HP maupun PC.

Dibuat dengan Rust, [Macroquad](https://macroquad.rs), dan WebAssembly.

## Yang sudah ada

- Cerita utama: prolog, lima bab, dan epilog. Pulang ke kampung untuk melunasi utang Abah ke bekas sahabatnya
- Empat permintaan warga, dua di antaranya berhadiah joran bambu kuning dan baju sasirangan
- Rumah Abah bisa diperbaiki tiga tahap. Tiap tahap menambah energi
- Pasar terapung yang buka tiap pagi setelah cerita tamat
- Kampung tepi sungai: rumah keluarga, warung, rumah Bubungan Tinggi, titian, jukung, kebun
- Pembuatan tokoh: nama, cowok atau cewek, rambut, baju, dan warnanya
- Memancing enam jenis ikan sungai, beda peluang siang dan malam
- Berkebun cabai, terong, dan jagung
- Warung untuk menjual hasil dan membeli bibit atau makanan
- Empat warga dengan obrolannya masing-masing
- Energi, jam, malam hari, dan tidur. Satu hari lamanya 12 menit
- Permainan tersimpan otomatis di browser
- Main bareng sampai 8 orang lewat kode kampung

## Menjalankan

```sh
rustup target add wasm32-unknown-unknown
./bangun.sh
python3 -m http.server -d docs
```

Lalu buka `http://localhost:8000`. `cargo test` memeriksa aturan kebun, warung, simpanan, cerita bisa ditamatkan, tingkat kesulitan memancing, dan apakah semua tempat penting bisa dicapai.

Tombol di PC: `E` aksi, `Q` ganti bibit, `B` bakul, `C` catatan, `M` main bareng, `T` menyapa.

## Cara kerja main bareng

Tidak ada server game. Pemain saling tersambung langsung lewat WebRTC, dan yang membuka kampung meneruskan kabar ke tamunya. Server umum [PeerJS](https://peerjs.com) hanya dipakai untuk mempertemukan mereka lewat kode. Yang dikirim: nama, tampilan, posisi, dan sapaan. Kebun, uang, dan hari tetap milik masing-masing.

## Isi folder

| Folder | Isi |
|---|---|
| `src/` | Kode game. Naskah cerita dan permintaan warga ada di `cerita.rs` |
| `seni/` | Pembuat gambar. `peta.js` mengatur letak semua benda, `lukisan.js` berisi lukisan cerita, `logo/` berisi logo SVG |
| `aset/` | Hasil dari `node seni/bangun.js` (butuh Playwright, Python, dan Pillow) |
| `web/` | Halaman HTML |
| `docs/` | Hasil akhir untuk GitHub Pages |

## Lisensi pihak lain

- Huruf Averia Serif Libre: SIL Open Font License, lihat `aset/huruf-lisensi.txt`
- `web/gl.js` dari miniquad: MIT / Apache-2.0
- `web/peerjs.min.js` dari PeerJS: MIT
