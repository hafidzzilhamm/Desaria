# DESARIA

![Logo DESARIA](seni/logo/logo.svg)

Game simulasi kehidupan kampung tepi sungai di Kalimantan Selatan. Kamu pulang setelah Abah meninggal, lalu memancing, berkebun, dan berdagang untuk melunasi utangnya ke bekas sahabatnya.

**[Main di browser](https://hafidzzilhamm.github.io/Desaria/)**, di HP maupun PC. Tidak perlu memasang apa pun.

**[Baca studi kasusnya](https://hafidzzilhamm.github.io/Desaria/docs/studi/)**: trailer, warna, gambar dari kode, cara memancing yang diganti, dan cara kerja main bareng.

| | |
|---|---|
| ![Kampung di siang hari](cuplikan/kampung.jpg) | ![Memancing dengan mengetuk bulatan](cuplikan/mancing.gif) |
| ![Lukisan pembuka cerita](cuplikan/cerita.jpg) | ![Kampung di malam hari](cuplikan/malam.jpg) |

## Isi game

- Cerita utama: prolog, lima bab, dan epilog, dengan lima lukisan. Sesudah tamat ada kredit berisi catatan perjalanan pemain
- Empat permintaan warga, dua di antaranya berhadiah joran bambu kuning dan baju sasirangan
- Pesanan harian: tiap pagi seorang warga memesan sesuatu dan membayar dua kali harga warung
- Jukung Abah bisa didayung setelah ditambal. Tiap hari ada dua lubuk di sungai yang isinya ikan besar, dan hanya di sana ada tapah
- Memancing tujuh jenis ikan sungai dengan mengetuk bulatan mengikuti irama. Ikan yang kuat bulatannya lebih banyak dan lebih rapat
- Berat ikan dalam gram dan kilogram, dihitung dari panjangnya dengan rumus panjang-berat tiap jenis ikan. Harganya mengikuti beratnya
- Sekitar satu dari sepuluh lemparan yang tersangkut bukan ikan: sandal, kain, plastik, botol, atau sampah. Semuanya laku di warung
- Album ikan berisi rekor berat tiap jenis. Yang belum dapat hanya kelihatan bayangannya
- Berkebun cabai, terong, dan jagung. Tumbuhnya 30 detik sampai 1 menit, sisa waktunya tertulis di tiap tanaman
- Hujan turun sewaktu-waktu dan menyiram kebun
- Warung untuk menjual hasil dan membeli bibit atau makanan. Pisang goreng membuat ikan cepat menggigit, es teh membuat jalan lebih cepat, masing-masing semenit
- Pasar terapung yang buka tiap pagi setelah cerita tamat. Pedagangnya didatangi dengan jukung
- Rumah Abah bisa diperbaiki tiga tahap. Atap baru menyiram kebun tiap malam, teras menaikkan harga ikan 20%, dan ukiran membuat tetangga memberi bibit tiap pagi
- Minimap, dan peta besar dengan nama tempat, letak warga, dan tujuan cerita
- Kandang untuk ayam kampung dan itik Alabio. Diberi makan dedak atau jagung, semenit kemudian ada telurnya
- Memasak enam masakan di dapur Abah. Wajan yang diangkat waktu matangnya pas jadi dua piring
- Pengaturan: keras musik, efek, dan suara alam masing-masing, minimap, bahasa Indonesia atau Inggris, dan layar penuh
- Bisa dipasang di layar utama HP dan dimainkan tanpa internet, kecuali main bareng
- Kode simpanan untuk melanjutkan permainan di perangkat lain
- Pembuatan tokoh: nama, cowok atau cewek, rambut, baju, dan warnanya
- Main bareng sampai 8 orang lewat kode kampung, dibuka dari pengaturan
- Lomba mancing waktu main bareng: tiga menit, ikan terberat menang. Dimulai dari tombol sapa
- Musik petikan senar dan suling, suara sungai, hujan, burung, dan jangkrik
- Satu hari lamanya 5 menit. Permainan tersimpan otomatis di browser

## Tombol

| | HP | PC |
|---|---|---|
| Berjalan dan mendayung | geser jari | `WASD`, panah, atau geser tetikus |
| Aksi | tombol kanan bawah | `E` |
| Memancing | ketuk bulatan | klik bulatan, `E`, atau spasi |
| Catatan | ketuk papan tujuan | `C` |
| Peta besar | ketuk minimap | `N` |
| Pengaturan | tombol roda gigi | `P` atau `Esc` |
| Bakul, menyapa, ganti bibit | tombol di layar | `B`, `T`, `Q` |
| Album ikan | tombol di dalam bakul | `I` |
| Main bareng | tombol di pengaturan | `M` |

## Pembuat

**[Hafidz](https://github.com/hafidzzilhamm)**, desainer dan programer

## Cara dibuat

Rust, [Macroquad](https://macroquad.rs), dan WebAssembly, ditambah HTML, CSS, dan JavaScript untuk halamannya.

- **Gambar dari kode.** Bangunan, orang, ikan, dan lukisan ditulis sebagai SVG di `seni/`, lalu dirakit menjadi satu lembar gambar. Tokoh disusun dari lapisan rambut, baju, dan badan yang warnanya diatur saat bermain.
- **Suara dari kode.** `seni/suara.py` menghitung petikan senar, suling, babun, dan gong, lalu menyusun lagunya.
- **Main bareng tanpa server game.** Pemain saling tersambung langsung lewat WebRTC, dan yang membuka kampung meneruskan kabar ke tamunya. Server umum [PeerJS](https://peerjs.com) hanya mempertemukan mereka lewat kode. Yang dikirim: nama, tampilan, posisi, arah jukung, sapaan, dan ikan terberat waktu lomba. Kebun, uang, dan hari tetap milik masing-masing.
- **Main tanpa internet.** `web/pekerja.js` menyimpan semua berkas game di perangkat. Daftarnya diisi `bangun.sh`, jadi tiap rilis baru otomatis diunduh ulang.
- **Tes.** `cargo test` memainkan cerita dari awal sampai tamat, menghitung peluang dapat tiap ikan dari 400 percobaan, dan memeriksa apakah semua tempat penting bisa dicapai dengan jalan kaki atau jukung. Tesnya juga gagal kalau ada teks yang belum punya terjemahan.

## Menjalankan sendiri

```sh
rustup target add wasm32-unknown-unknown
./bangun.sh
python3 -m http.server -d docs
```

Lalu buka `http://localhost:8000`.

| Folder | Isi |
|---|---|
| `src/` | Kode game. Naskah cerita dan permintaan warga ada di `cerita.rs`, terjemahan Inggrisnya di `inggris.rs` |
| `seni/` | Pembuat gambar dan suara. `peta.js` mengatur letak semua benda, `lukisan.js` berisi lukisan cerita, `logo/` berisi logo SVG |
| `seni/trailer/` | Pembuat video trailer. `rekam.js` merekam adegan dari game (dirakit dengan `--features uji`), `sunting.js` menyusun gambarnya, `musik.py` menyusun musiknya |
| `aset/` | Hasil dari `node seni/bangun.js` (butuh Playwright, Python, dan Pillow) |
| `web/` | Halaman HTML. `web/suara/` hasil dari `python3 seni/suara.py` (butuh numpy dan ffmpeg) |
| `docs/` | Hasil akhir untuk GitHub Pages |

## Lisensi pihak lain

- Huruf Averia Serif Libre: SIL Open Font License, lihat `aset/huruf-lisensi.txt`
- `web/gl.js` dari miniquad: MIT / Apache-2.0
- `web/peerjs.min.js` dari PeerJS: MIT
