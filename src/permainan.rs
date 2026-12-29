//! Alur permainan: apa yang terjadi di tiap layar dan urutan menggambarnya.

use crate::bahasa::{alih, rangkai};
use crate::bareng::{Bareng, SAPAAN};
use crate::barang::{pilih_ikan, tulis_berat, Barang, Ikan};
use crate::cerita::{self, Baris, Hadiah, Hal, Siapa, Tempat, Tugas, LANGKAH, PERMINTAAN};
use crate::dapur::{Matang, Wajan, RESEP};
use crate::dunia::{Dunia, Kabar, Isi, Kerja, Khasiat, Minta, DAGANGAN, ENERGI_MANCING, TANAMAN};
use crate::efek::Efek;
use crate::gambar::{tekstur, Atlas};
use crate::hujan;
use crate::jukung::{self, TAMBATAN};
use crate::kontrol::Kontrol;
use crate::lomba::{self, Peserta, HADIAH};
use crate::mancing::{Hasil, Nilai, Pancing, Tahap};
use crate::pemain::Pemain;
use crate::peta::{iso, sinar, Kamera, Kampung};
use crate::rupa::{rapikan_nama, Lapisan, Rupa, JUMLAH_BAJU, WARNA_KAIN, WARNA_RAMBUT};
use crate::setelan::{Setelan, PENUH};
use crate::tampilan::{self, AdaSetelan, Tampilan, Tanda};
use crate::suara::{tangga, Bunyi};
use crate::ternak::{KANDANG, TERNAK};
use crate::warga::{self, Warga, DARMAN, JAM_WARUNG_TUTUP};
use crate::web::{self, Ambil};
use macroquad::prelude::*;
use nanoserde::{DeJson, SerJson};

const DEPAN_RUMAH: Vec2 = vec2(9.1, 18.3);
const PEMANDANGAN: Vec2 = vec2(14.0, 15.6); // tengah layar judul
const AWAL: Vec2 = vec2(12.9, 19.9);
const DEPAN_MEJA: Vec2 = vec2(18.2, 18.0);
const DEKAT_JUKUNG: Vec2 = vec2(14.65, 23.2); // di titian, di sebelah jukung Abah
const JEDA_SIMPAN: f32 = 5.0;
/// Lukisan di tiap halaman kredit, urutannya sama dengan `Tampilan::tamat`.
const LUKISAN_TAMAT: [usize; 4] = [cerita::PASAR, cerita::PULANG, cerita::KENANGAN, cerita::PASAR];
const LAMA_HALAMAN: f32 = 9.0;
const HURUF_PER_DETIK: f32 = 45.0;
const BUIH: Color = Color::new(0.80, 0.90, 0.84, 0.9);
const TANAH: Color = Color::new(0.49, 0.33, 0.22, 1.0);

enum Layar {
    Judul { yakin: bool }, // yakin: sudah sekali menekan Main baru padahal ada simpanan
    BuatTokoh { ganti: bool }, // ganti: dibuka dari rumah untuk ganti baju
    Main,
    Bakul,
    Album,
    Warung { beli: bool, pasar: bool },
    Bicara { kata: Vec<(Siapa, String)>, ke: usize, umur: f32, lalu: Lalu },
    Rumah,
    Dapur,
    Masak(Wajan),
    Catatan,
    Peta,
    Setelan { dari_judul: bool, geser: Option<usize> }, // geser: baris suara yang sedang ditarik
    Bab { umur: f32 },
    Tamat { halaman: usize, umur: f32 },
    Mancing(Pancing, Vec2),
    Tangkapan { ikan: &'static Ikan, panjang: f32, catatan: &'static str, umur: f32 },
    Tidur { umur: f32, ketiduran: bool },
    HasilLomba { papan: Vec<Peserta>, umur: f32 },
}

/// Yang terjadi setelah obrolan selesai.
#[derive(Clone, Copy)]
enum Lalu {
    Biasa,
    Pesanan,
    Cerita,
    TerimaMinta(usize),
    SelesaiMinta(usize),
}

/// Yang disimpan di browser.
#[derive(SerJson, DeJson)]
struct Simpanan {
    nama: String,
    rupa: Rupa,
    dunia: Dunia,
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
enum Aksi {
    Kebun(usize, Kerja),
    BeriMakan,
    AmbilTelur,
    KandangKosong,
    Periksa,
    Rumah,
    Pasar,
    Naik,
    Turun,
    Belanja,
    Bicara(usize),
    Mancing(Vec2),
}

impl Aksi {
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Aksi::Kebun(_, Kerja::Tanam) => ("Tanam", "tunas"),
            Aksi::Kebun(_, Kerja::Siram) => ("Siram", "gembor"),
            Aksi::Kebun(_, Kerja::Panen) => ("Panen", "bakul"),
            Aksi::BeriMakan => ("Beri makan", "dedak"),
            Aksi::AmbilTelur => ("Ambil telur", "telurAyam"),
            Aksi::KandangKosong => ("Kandang", "ayam"),
            Aksi::Periksa => ("Periksa", "buku"),
            Aksi::Rumah => ("Rumah", "rumah"),
            Aksi::Pasar => ("Ke pasar", "bakul"),
            Aksi::Naik => ("Naik", "jukungKecil"),
            Aksi::Turun => ("Turun", "jukungKecil"),
            Aksi::Belanja => ("Warung", "uang"),
            Aksi::Bicara(_) => ("Ngobrol", "bicara"),
            Aksi::Mancing(_) => ("Mancing", "joran"),
        }
    }
}

pub struct Permainan {
    layar: Layar,
    dunia: Dunia,
    kampung: Kampung,
    nama: String,
    rupa: Rupa,
    tokoh: Pemain,
    warga: Vec<Warga>,
    pedagang: [Pemain; 2],
    bareng: Bareng,
    pilih_sapa: bool,
    simpanan: Option<Simpanan>,
    jeda_simpan: f32,
    kamera: Kamera,
    kontrol: Kontrol,
    efek: Efek,
    ui: Tampilan,
    atlas: Atlas,
    lembar_tokoh: Texture2D,
    cahaya: Texture2D,
    lukisan: Option<(usize, Texture2D)>,
    hasil_lomba: Option<Vec<Peserta>>, // menunggu layar kembali ke Main
    pesan: Option<(String, f32)>,
    setelan: Setelan,
    ada_setelan: AdaSetelan,
    jeda_suasana: f32,
    waktu_main: f32,
    sudah_beraksi: bool,
}

impl Permainan {
    pub fn baru() -> Self {
        let atlas = Atlas::muat();
        let rupa = Rupa::default();
        Self {
            layar: Layar::Judul { yakin: false },
            dunia: Dunia::baru(),
            kampung: Kampung::muat(&atlas),
            nama: String::new(),
            rupa,
            tokoh: Pemain::baru(AWAL, rupa.lapisan()),
            warga: warga::semua(),
            pedagang: jukung::pedagang(),
            bareng: Bareng::default(),
            pilih_sapa: false,
            simpanan: web::ambil(Ambil::Simpanan).and_then(|t| Simpanan::deserialize_json(&t).ok()),
            jeda_simpan: JEDA_SIMPAN,
            kamera: Kamera::baru(PEMANDANGAN),
            kontrol: Kontrol::default(),
            efek: Efek::default(),
            ui: Tampilan::muat(),
            atlas,
            lembar_tokoh: tekstur(include_bytes!("../aset/orang.png")),
            cahaya: bulatan_cahaya(),
            lukisan: None,
            hasil_lomba: None,
            pesan: None,
            setelan: Setelan::muat(),
            ada_setelan: AdaSetelan::default(),
            jeda_suasana: 0.0,
            waktu_main: 0.0,
            sudah_beraksi: false,
        }
    }

    pub fn maju(&mut self, dt: f32) {
        self.kontrol.perbarui();
        self.efek.maju(dt);
        // Selama judul bab tampil pesannya menunggu, supaya sempat terbaca
        if !matches!(self.layar, Layar::Bab { .. }) {
            self.pesan = self.pesan.take().map(|(t, umur)| (t, umur + dt)).filter(|p| p.1 < 2.6);
        }
        #[cfg(feature = "uji")]
        uji::terapkan(self);
        if !self.di_judul() && !matches!(self.layar, Layar::BuatTokoh { .. }) {
            self.bareng.maju(dt, &self.nama, self.rupa, &self.tokoh);
            self.maju_lomba();
            self.tumbuhkan(dt);
            self.jeda_simpan -= dt;
            if self.jeda_simpan <= 0.0 {
                self.simpan();
            }
        }
        // Tokoh hanya berjalan kalau digerakkan di gambar ini
        self.tokoh.jalan = false;
        self.suasana(dt);
        // Bunyi klik untuk tombol yang membuka atau menutup papan
        let sebelum = std::mem::discriminant(&self.layar);
        self.maju_layar(dt);
        let papan = |l: &Layar| matches!(l, Layar::Bakul | Layar::Album | Layar::Warung { .. } | Layar::Rumah | Layar::Dapur | Layar::Catatan | Layar::Peta | Layar::Setelan { .. } | Layar::BuatTokoh { .. });
        if std::mem::discriminant(&self.layar) != sebelum && (papan(&self.layar) || matches!(self.layar, Layar::Main | Layar::Judul { .. })) {
            Bunyi::Klik.main();
        }
    }

    /// Air, serangga, burung, dan musik mengikuti tempat dan jam.
    fn suasana(&mut self, dt: f32) {
        self.jeda_suasana -= dt;
        if self.jeda_suasana > 0.0 {
            return;
        }
        self.jeda_suasana = 0.4;
        let malam = tampilan::terang_lampu(self.dunia.menit);
        let cerita = self.lukisan.is_some() || matches!(self.layar, Layar::Bab { .. } | Layar::Tidur { .. });
        let air = if self.lukisan.is_some() { 1.0 } else { self.kampung.dekat_air(self.tokoh.posisi) };
        let hujan = if self.di_judul() || self.lukisan.is_some() { 0.0 } else { self.dunia.lebat_hujan() };
        web::suasana(air, malam, hujan, if cerita || malam > 0.5 { 2 } else { 1 });
    }

    /// Belum masuk ke permainan. Dunianya masih kosong, jadi tidak boleh disimpan.
    fn di_judul(&self) -> bool {
        matches!(self.layar, Layar::Judul { .. } | Layar::BuatTokoh { ganti: false } | Layar::Setelan { dari_judul: true, .. })
    }

    fn buka_setelan(&mut self, dari_judul: bool) {
        if !dari_judul {
            self.simpan(); // supaya kode simpanannya yang terbaru
        }
        self.kontrol.lepas_stik();
        self.ada_setelan = AdaSetelan { penuh: web::layar_penuh(), pasang: web::bisa_pasang(), main: !dari_judul };
        self.layar = Layar::Setelan { dari_judul, geser: None };
    }

    fn maju_setelan(&mut self) {
        let Layar::Setelan { dari_judul, geser } = self.layar else { return };
        self.ada_setelan.penuh = web::layar_penuh();
        let ada = self.ada_setelan;
        let k = tampilan::tata_setelan(ada);
        let c = &mut self.kontrol;
        // Jari jarang tepat di batangnya, jadi daerah tekannya dilebihkan
        let luas = |r: Rect| Rect::new(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0);
        let geser = geser.or_else(|| (0..k.geser.len()).find(|&n| c.ketuk(luas(k.geser[n]))));
        if let Some(n) = geser {
            let jari = c.jari();
            if let Some(p) = jari {
                let g = k.geser[n];
                *self.setelan.keras(n) = ((p.x - g.x) / g.w * PENUH as f32).round().clamp(0.0, PENUH as f32) as u8;
                self.setelan.terapkan();
            } else {
                self.setelan.simpan();
                Bunyi::Klik.main();
            }
            self.layar = Layar::Setelan { dari_judul, geser: jari.and(geser) };
            return;
        }
        if c.ketuk(k.peta) {
            self.setelan.peta = !self.setelan.peta;
            self.setelan.simpan();
            Bunyi::Klik.main();
        } else if c.ketuk(k.bahasa) {
            self.setelan.inggris = !self.setelan.inggris;
            self.setelan.terapkan();
            self.setelan.simpan();
            Bunyi::Klik.main();
        } else if ada.penuh.is_some() && c.ketuk(k.penuh) {
            web::ganti_layar_penuh();
            Bunyi::Klik.main();
        } else if c.ketuk(k.simpanan) {
            Bunyi::Klik.main();
            web::simpanan_buka();
        } else if ada.pasang && c.ketuk(k.pasang) {
            Bunyi::Klik.main();
            web::pasang_game();
        } else if !dari_judul && (c.ketuk(k.bareng) || is_key_pressed(KeyCode::M)) {
            self.layar = Layar::Main;
            web::bareng_buka();
        } else if !dari_judul && c.ketuk(k.judul) {
            self.ke_judul();
        } else if c.ketuk(k.tutup)
            || c.titik().is_some_and(|p| !k.panel.contains(p))
            || is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::P)
        {
            self.layar = if dari_judul { Layar::Judul { yakin: false } } else { Layar::Main };
        }
    }

    fn ke_judul(&mut self) {
        // Dibaca dari teksnya, bukan dari browser, karena mode privat tidak menyimpan apa-apa
        self.simpanan = Simpanan::deserialize_json(&self.simpan()).ok();
        self.dunia = Dunia::baru();
        self.nama.clear();
        self.rupa = Rupa::default();
        self.tokoh = Pemain::baru(AWAL, self.rupa.lapisan());
        self.kampung.jukung_didayung = false;
        self.bareng.tamu.clear();
        self.bareng.lomba = Default::default();
        self.hasil_lomba = None;
        self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
        self.atur_bangunan();
        self.atur_kandang();
        self.kamera = Kamera::baru(PEMANDANGAN);
        self.pesan = None;
        self.waktu_main = 0.0;
        self.sudah_beraksi = false;
        self.layar = Layar::Judul { yakin: false };
    }

    fn maju_layar(&mut self, dt: f32) {
        match &mut self.layar {
            Layar::Judul { .. } => self.maju_judul(),
            Layar::BuatTokoh { .. } => self.maju_buat_tokoh(),
            Layar::Rumah => self.maju_rumah(),
            Layar::Dapur => self.maju_dapur(),
            Layar::Masak(_) => self.maju_masak(dt),
            Layar::Setelan { .. } => self.maju_setelan(),
            Layar::Main => self.maju_main(dt),
            Layar::Warung { .. } => self.maju_warung(),
            Layar::Bicara { kata, ke, umur, lalu } => {
                let huruf = |umur: f32| (umur * HURUF_PER_DETIK / 3.0) as usize;
                let awal = huruf(*umur);
                *umur += dt;
                if huruf(*umur) != awal && huruf(*umur) * 3 < kata[*ke].1.len() {
                    // Tiap orang punya tinggi suara sendiri
                    let nada = match kata[*ke].0 {
                        Siapa::Warga(n) => [1.25, 0.72, 1.5, 0.85][n],
                        Siapa::Aku => 1.1,
                        _ => 0.6,
                    };
                    Bunyi::Huruf.nada(nada * rand::gen_range(0.95, 1.06), 0.5);
                }
                if self.kontrol.tekan() {
                    let penuh = kata[*ke].1.chars().count() as f32 / HURUF_PER_DETIK;
                    if *umur < penuh {
                        *umur = penuh;
                    } else if *ke + 1 < kata.len() {
                        *ke += 1;
                        *umur = 0.0;
                        self.siapkan_lukisan();
                    } else {
                        let lalu = *lalu;
                        self.selesai_bicara(lalu);
                    }
                }
            }
            Layar::Catatan => {
                if self.dunia.tamat() && self.kontrol.ketuk(tampilan::tombol_kredit()) {
                    self.buka_tamat(0);
                } else if self.kontrol.tekan() || is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::Escape) {
                    self.layar = Layar::Main;
                }
            }
            Layar::Peta => {
                if self.kontrol.tekan() || is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::Escape) {
                    self.layar = Layar::Main;
                }
            }
            Layar::Album => {
                if self.kontrol.tekan() || is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Escape) {
                    self.layar = Layar::Main;
                }
            }
            Layar::HasilLomba { umur, .. } => {
                *umur += dt;
                if *umur > 0.8 && self.kontrol.tekan() {
                    self.layar = Layar::Main;
                }
            }
            Layar::Bab { umur } => {
                *umur += dt;
                if *umur > 3.2 || (*umur > 0.8 && self.kontrol.tekan()) {
                    self.layar = Layar::Main;
                }
            }
            Layar::Tamat { halaman, umur } => {
                *umur += dt;
                let (berikut, umur) = (*halaman + 1, *umur);
                let terakhir = berikut == LUKISAN_TAMAT.len();
                if umur > 1.0 && self.kontrol.tekan() || umur > LAMA_HALAMAN && !terakhir {
                    if terakhir {
                        self.lukisan = None;
                        self.layar = Layar::Main;
                    } else {
                        self.buka_tamat(berikut);
                    }
                }
            }
            Layar::Bakul => {
                let isi = tampilan::isi_bakul(&self.dunia);
                let k = tampilan::tata_bakul(isi.len());
                let ditekan = isi.into_iter().zip(&k.sel).find(|(b, r)| b.resep().is_some() && self.kontrol.ketuk(**r));
                if let Some((b, _)) = ditekan {
                    self.makan(b);
                } else if self.kontrol.ketuk(k.album) || is_key_pressed(KeyCode::I) {
                    self.layar = Layar::Album;
                } else if self.kontrol.tekan() || is_key_pressed(KeyCode::B) || is_key_pressed(KeyCode::Escape) {
                    self.layar = Layar::Main;
                }
            }
            Layar::Mancing(..) => self.maju_mancing(dt),
            Layar::Tangkapan { umur, .. } => {
                *umur += dt;
                if *umur > 0.7 && self.kontrol.tekan() {
                    self.layar = Layar::Main;
                }
            }
            Layar::Tidur { umur, ketiduran } => {
                let sebelum = *umur;
                *umur += dt;
                let (umur, ketiduran) = (*umur, *ketiduran);
                if sebelum < 0.7 && umur >= 0.7 {
                    self.dunia.tidur(ketiduran);
                    self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
                    self.atur_kandang();
                    self.tokoh.turun(DEPAN_RUMAH);
                    self.kampung.jukung_didayung = false;
                    self.tokoh.menghadap(DEPAN_RUMAH + vec2(0.0, 1.0));
                    self.kamera.lompat(DEPAN_RUMAH);
                    self.simpan();
                }
                if umur > 3.0 {
                    self.layar = Layar::Main;
                }
            }
        }
    }

    /// Menghasilkan teks yang disimpan.
    fn simpan(&mut self) -> String {
        self.jeda_simpan = JEDA_SIMPAN;
        // Dunia dipinjam sebentar supaya tidak perlu disalin
        let s = Simpanan {
            nama: self.nama.clone(),
            rupa: self.rupa,
            dunia: std::mem::replace(&mut self.dunia, Dunia::baru()),
            x: self.tokoh.posisi.x,
            y: self.tokoh.posisi.y,
        };
        let teks = s.serialize_json();
        web::simpan(&teks);
        self.dunia = s.dunia;
        teks
    }

    fn tulisan_judul(&self, yakin: bool) -> &'static [&'static str] {
        match (&self.simpanan, yakin) {
            (None, _) => &["Mulai"],
            (Some(_), false) => &["Lanjut", "Main baru"],
            (Some(_), true) => &["Lanjut yang lama", "Ya, hapus dan ulang"],
        }
    }

    fn maju_judul(&mut self) {
        let Layar::Judul { yakin } = self.layar else { return };
        if self.kontrol.ketuk(tampilan::tombol_bakul()) {
            return self.buka_setelan(true);
        }
        let jumlah = self.tulisan_judul(yakin).len();
        let ditekan = (0..jumlah).find(|&n| self.kontrol.ketuk(tampilan::tombol_judul(n, jumlah)));
        match ditekan.or(self.kontrol.tombol_aksi().then_some(0)) {
            Some(0) => match self.simpanan.take() {
                Some(s) => self.lanjutkan(s),
                None => self.layar = Layar::BuatTokoh { ganti: false },
            },
            Some(_) if yakin => self.layar = Layar::BuatTokoh { ganti: false },
            Some(_) => self.layar = Layar::Judul { yakin: true },
            None => {}
        }
    }

    fn lanjutkan(&mut self, s: Simpanan) {
        self.nama = rapikan_nama(&s.nama);
        self.rupa = s.rupa.rapikan();
        self.dunia = s.dunia.rapikan();
        self.tokoh.lapisan = self.rupa.lapisan();
        let p = vec2(s.x, s.y);
        self.tokoh.posisi = if self.kampung.bisa_diinjak(p) { p } else { AWAL };
        self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
        self.atur_bangunan();
        self.atur_kandang();
        self.sudah_beraksi = true;
        self.kamera.lompat(self.tokoh.posisi);
        self.layar = Layar::Main;
    }

    fn maju_buat_tokoh(&mut self) {
        let ganti = matches!(self.layar, Layar::BuatTokoh { ganti: true });
        let jumlah_baju = if self.dunia.dapat(Hadiah::Sasirangan) { JUMLAH_BAJU } else { JUMLAH_BAJU - 1 };
        if let Some(n) = web::ambil(Ambil::Nama) {
            self.nama = rapikan_nama(&n);
        }
        let k = tampilan::tata_tokoh();
        let tekan = |kontrol: &mut Kontrol, kotak: &[Rect]| kotak.iter().position(|&r| kontrol.ketuk(r));
        let c = &mut self.kontrol;
        if c.ketuk(k.nama) {
            web::minta_nama(&self.nama);
        }
        if c.ketuk(k.putar) {
            let kini = self.tokoh.tanda_arah();
            // Depan kiri, depan kanan, belakang kanan, belakang kiri
            let (kanan, belakang) = [(true, false), (true, true), (false, false), (false, true)][kini as usize & 3];
            self.tokoh.atur_arah(kanan, belakang);
        }
        let r = &mut self.rupa;
        if let Some(n) = tekan(c, &k.jenis) {
            r.cewek = n == 1;
        }
        if let Some(n) = tekan(c, &k.rambut) {
            r.rambut = (r.rambut + if n == 1 { 1 } else { 3 }) % 4;
        }
        if let Some(n) = tekan(c, &k.baju) {
            r.baju = (r.baju + if n == 1 { 1 } else { jumlah_baju - 1 }) % jumlah_baju;
        }
        if let Some(n) = tekan(c, &k.warna_rambut[..WARNA_RAMBUT.len()]) {
            r.warna_rambut = n as u8;
        }
        if let Some(n) = tekan(c, &k.warna_baju[..WARNA_KAIN.len()]) {
            r.warna_baju = n as u8;
        }
        self.tokoh.lapisan = r.lapisan();
        if c.ketuk(k.mulai) || c.tombol_aksi() {
            if self.nama.is_empty() {
                web::minta_nama("");
            } else if ganti {
                self.tokoh.atur_arah(false, false);
                self.layar = Layar::Main;
                self.simpan();
            } else {
                self.dunia = Dunia::baru();
                self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
                self.atur_bangunan();
                self.atur_kandang();
                self.tokoh.atur_arah(false, false);
                self.layar = Layar::Main;
                self.simpan();
            }
        }
    }

    fn maju_warung(&mut self) {
        let Layar::Warung { beli, pasar } = &mut self.layar else { return };
        let jual = tampilan::bisa_dijual(&self.dunia);
        let k = tampilan::tata_warung(*beli, jual.len());
        let c = &mut self.kontrol;
        let pasar = *pasar;
        if !pasar && c.ketuk(k.tab[0]) {
            *beli = false;
        } else if !pasar && c.ketuk(k.tab[1]) {
            *beli = true;
        } else if let Some(n) = k.sel.iter().position(|&s| c.ketuk(s)) {
            if *beli {
                let hasil = self.dunia.beli(&DAGANGAN[n]);
                if hasil.is_ok() { Bunyi::Koin } else { Bunyi::Meleset }.main();
                let pesan = match (hasil, &DAGANGAN[n].isi) {
                    (Err(e), _) => alih(e).to_string(),
                    (_, Isi::Makanan { nama, khasiat, .. }) => rangkai("{1}: {2} selama semenit", &[&alih(nama), &khasiat.efek()]),
                    (_, Isi::Ternak(_)) => {
                        self.kampung.kawanan.bersuara(0.8);
                        alih("Sudah diantar ke kandang di samping kebun").to_string()
                    }
                    _ => alih("Tarima kasih, Ding!").to_string(),
                };
                self.pesan = Some((pesan, 0.0));
            } else {
                Bunyi::Koin.main();
                let berat = self.dunia.berat(jual[n]).last().map_or(String::new(), |&g| format!(" {}", tulis_berat(g as f32)));
                let dapat = self.dunia.jual(jual[n], 1, pasar);
                self.pesan = Some((rangkai("{1}{2} laku {3}", &[&jual[n].nama(), &berat, &tampilan::rupiah(dapat)]), 0.0));
            }
        } else if !*beli && !jual.is_empty() && c.ketuk(k.semua) {
            Bunyi::Koin.main();
            let dapat = jual.iter().map(|&b| self.dunia.jual(b, u32::MAX, pasar)).sum();
            self.pesan = Some((rangkai("Semua laku {1}", &[&tampilan::rupiah(dapat)]), 0.0));
        } else if c.ketuk(k.tutup) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::E) {
            self.layar = Layar::Main;
            self.simpan();
        }
    }

    fn atur_bangunan(&mut self) {
        self.kampung.atur_bangunan(self.dunia.rumah, self.dunia.dapat(Hadiah::Jukung), &self.atlas);
    }

    fn atur_kandang(&mut self) {
        let ada_telur = self.dunia.telur.iter().sum::<u32>() > 0;
        self.kampung.atur_kandang(ada_telur, self.dunia.pakan > 0.0, &self.atlas);
    }

    fn maju_rumah(&mut self) {
        let (_, baris, tutup) = tampilan::tata_rumah();
        let c = &mut self.kontrol;
        if c.ketuk(baris[0]) || c.tombol_aksi() {
            self.mulai_tidur(false);
        } else if c.ketuk(baris[1]) {
            self.layar = Layar::Dapur;
        } else if c.ketuk(baris[2]) {
            self.layar = Layar::BuatTokoh { ganti: true };
        } else if c.ketuk(baris[3]) {
            let pesan = match self.dunia.perbaiki() {
                Ok(p) => {
                    self.atur_bangunan();
                    self.efek.percik(iso(DEPAN_RUMAH) - vec2(0.0, 70.0), 26, tampilan::KUNYIT);
                    Bunyi::Palu.main();
                    self.efek.melayang("palu", iso(DEPAN_RUMAH) - vec2(0.0, 80.0));
                    self.layar = Layar::Main;
                    rangkai("{1} selesai: {2}", &[&alih(p.nama), &alih(p.efek)])
                }
                Err(e) => alih(e).to_string(),
            };
            self.pesan = Some((pesan, 0.0));
            self.simpan();
        } else if c.ketuk(tutup) || is_key_pressed(KeyCode::Escape) {
            self.layar = Layar::Main;
        }
    }

    fn maju_dapur(&mut self) {
        let k = tampilan::tata_dapur();
        let c = &mut self.kontrol;
        if let Some(n) = k.baris.iter().position(|&r| c.ketuk(r)) {
            if self.dunia.bisa_masak(&RESEP[n]) {
                Bunyi::Goreng.main();
                self.layar = Layar::Masak(Wajan::baru(n, rand::gen_range(0.0, 1.0)));
            } else {
                Bunyi::Meleset.nada(1.0, 0.6);
                self.pesan = Some((alih("Bahannya belum lengkap").to_string(), 0.0));
            }
        } else if c.ketuk(k.tutup) || is_key_pressed(KeyCode::Escape) {
            self.layar = Layar::Rumah;
        }
    }

    fn maju_masak(&mut self, dt: f32) {
        let tekan = self.kontrol.tekan();
        let Layar::Masak(w) = &mut self.layar else { return };
        let r = &RESEP[w.resep];
        let sebelum = w.umur;
        if let Some(matang) = w.maju(dt, tekan) {
            self.dunia.masak(r, matang);
            match matang {
                Matang::Pas => Bunyi::Dapat.main(),
                _ => Bunyi::Lepas.main(),
            }
            self.simpan();
        } else if w.hasil.is_some() {
            if tekan && w.umur > 0.6 {
                self.layar = Layar::Dapur;
            }
        } else if (sebelum / 1.2) as u32 != (w.umur / 1.2) as u32 {
            Bunyi::Goreng.nada(1.0 + w.jarum * 0.25, 0.9);
        }
    }

    /// Menyantap masakan dari bakul.
    fn makan(&mut self, b: Barang) {
        self.pesan = Some((match self.dunia.makan(b) {
            Ok(r) => {
                Bunyi::Panen.nada(0.8, 0.8);
                self.simpan();
                rangkai("{1}: {2} selama {3} menit", &[&b.nama(), &r.khasiat.efek(), &r.menit])
            }
            Err(e) => {
                Bunyi::Meleset.nada(1.0, 0.6);
                alih(e).to_string()
            }
        }, 0.0));
    }

    fn mulai_adegan(&mut self, baris: &[Baris], lalu: Lalu) {
        self.kontrol.lepas_stik();
        let kata = baris.iter().map(|(s, t)| (*s, alih(t).replace("{nama}", &self.nama))).collect();
        self.layar = Layar::Bicara { kata, ke: 0, umur: 0.0, lalu };
        self.siapkan_lukisan();
    }

    fn buka_tamat(&mut self, halaman: usize) {
        self.buka_lukisan(LUKISAN_TAMAT[halaman]);
        self.layar = Layar::Tamat { halaman, umur: 0.0 };
    }

    /// Lukisan dibuka saat dibutuhkan saja supaya tidak memenuhi memori HP.
    fn buka_lukisan(&mut self, n: usize) {
        const ISI: [&[u8]; 5] = [
            include_bytes!("../aset/lukisan0.png"),
            include_bytes!("../aset/lukisan1.png"),
            include_bytes!("../aset/lukisan2.png"),
            include_bytes!("../aset/lukisan3.png"),
            include_bytes!("../aset/lukisan4.png"),
        ];
        if self.lukisan.as_ref().is_none_or(|l| l.0 != n) {
            self.lukisan = Some((n, tekstur(ISI[n])));
        }
    }

    fn siapkan_lukisan(&mut self) {
        let Layar::Bicara { kata, ke, .. } = &self.layar else { return };
        let terakhir = kata[..=*ke].iter().rev().find(|k| matches!(k.0, Siapa::Lukis(_) | Siapa::Kembali));
        match terakhir.map(|k| k.0) {
            Some(Siapa::Lukis(n)) => self.buka_lukisan(n),
            _ => self.lukisan = None,
        }
    }

    fn selesai_bicara(&mut self, lalu: Lalu) {
        self.layar = Layar::Main;
        match lalu {
            Lalu::Biasa => {}
            Lalu::Cerita => {
                let bab = self.dunia.bab();
                let hadiah = LANGKAH.get(self.dunia.langkah).map_or(&[][..], |l| l.hadiah);
                self.dunia.lanjut();
                self.umumkan(hadiah);
                self.atur_bangunan();
                if self.dunia.tamat() {
                    Bunyi::Gong.main();
                    self.buka_tamat(0);
                } else if self.dunia.bab() != bab {
                    Bunyi::Gong.main();
                    self.layar = Layar::Bab { umur: 0.0 };
                }
            }
            Lalu::Pesanan => {
                if let Some(uang) = self.dunia.antar_pesanan() {
                    self.umumkan(&[Hadiah::Uang(uang)]);
                }
            }
            Lalu::TerimaMinta(n) => {
                self.dunia.terima_minta(n);
                self.pesan = Some((rangkai("Dicatat: {1}", &[&alih(PERMINTAAN[n].nama)]), 0.0));
            }
            Lalu::SelesaiMinta(n) => {
                self.dunia.selesaikan_minta(n);
                self.umumkan(&[PERMINTAAN[n].hadiah]);
                if PERMINTAAN[n].hadiah == Hadiah::Sasirangan {
                    self.rupa.baju = JUMLAH_BAJU - 1;
                    self.tokoh.lapisan = self.rupa.lapisan();
                }
            }
        }
        if !self.dunia.tamat() || !matches!(self.layar, Layar::Tamat { .. }) {
            self.lukisan = None;
        }
        self.simpan();
    }

    fn umumkan(&mut self, hadiah: &[Hadiah]) {
        let sebut = |h: &Hadiah| match h {
            Hadiah::Uang(n) => tampilan::rupiah(*n),
            Hadiah::Barang(b, n) => format!("{n} {}", b.nama().to_lowercase()),
            Hadiah::Jukung => alih("jukung yang sudah ditambal").to_string(),
            Hadiah::Joran => alih("joran bambu kuning").to_string(),
            Hadiah::Sasirangan => alih("baju sasirangan").to_string(),
        };
        if !hadiah.is_empty() {
            Bunyi::Koin.main();
            let isi: Vec<String> = hadiah.iter().map(sebut).collect();
            self.pesan = Some((rangkai("Dapat {1}", &[&isi.join(alih(" dan "))]), 0.0));
        }
    }

    /// Bicara dengan warga: cerita dulu, lalu permintaannya, baru obrolan biasa.
    fn bicara(&mut self, n: usize) {
        self.tokoh.menghadap(self.warga[n].sosok.posisi);
        self.warga[n].sosok.menghadap(self.tokoh.posisi);
        let langkah = LANGKAH.get(self.dunia.langkah);
        let dituju = matches!(self.dunia.tugas(),
            Some(Tugas::Bicara(w) | Tugas::BicaraMalam(w) | Tugas::Antar(_, w) | Tugas::Bayar(_, w)) if w == n);
        if let (Some(l), true, true) = (langkah, dituju, self.dunia.siap()) {
            return self.mulai_adegan(l.adegan, Lalu::Cerita);
        }
        let permintaan = PERMINTAAN.iter().enumerate().find(|(_, p)| p.warga == n);
        if let Some((m, p)) = permintaan {
            if self.dunia.minta_siap(m) {
                return self.mulai_adegan(p.selesai, Lalu::SelesaiMinta(m));
            }
            if self.dunia.keadaan_minta(m) == Minta::Tawar {
                return self.mulai_adegan(p.minta, Lalu::TerimaMinta(m));
            }
        }
        let pesanan = self.dunia.pesanan().filter(|p| p.warga == n);
        if let (Some(p), true) = (pesanan, self.dunia.pesanan_siap().is_some()) {
            return self.mulai_adegan(&[(Siapa::Warga(n), p.selesai)], Lalu::Pesanan);
        }
        // Selang-seling antara mengingatkan dan mengobrol
        let kali = self.dunia.obrolan[n];
        self.dunia.obrolan[n] = kali.wrapping_add(1);
        let ingat = match (langkah, permintaan) {
            (Some(l), _) if dituju => Some(l.belum),
            (_, Some((m, p))) if self.dunia.keadaan_minta(m) == Minta::Jalan => Some(p.belum),
            _ => pesanan.map(|p| p.minta),
        };
        let kata = match ingat {
            Some(k) if kali.is_multiple_of(2) => k,
            Some(_) => self.warga[n].kata(kali / 2, self.dunia.bab()),
            None if self.dunia.lebat_hujan() > 0.5 && kali.is_multiple_of(2) => warga::KATA_HUJAN[n],
            None => self.warga[n].kata(kali, self.dunia.bab()),
        };
        self.mulai_adegan(&[(Siapa::Warga(n), kata)], Lalu::Biasa);
    }

    /// Titik di kampung yang dituju cerita sekarang.
    fn letak_tujuan(&self) -> Option<Vec2> {
        let orang = |n: usize| {
            let w = &self.warga[n];
            w.ada(self.dunia.menit).then(|| iso(w.sosok.posisi) - vec2(0.0, 72.0))
        };
        if self.dunia.sudah_pulang().is_some() {
            return Some(iso(DEPAN_RUMAH) - vec2(0.0, 40.0));
        }
        if self.dunia.pasar_buka() {
            return Some(iso(self.pedagang[0].posisi - Vec2::X) - vec2(0.0, 62.0));
        }
        match self.dunia.tugas()? {
            Tugas::Bicara(n) => orang(n),
            Tugas::BicaraMalam(n) | Tugas::Antar(_, n) | Tugas::Bayar(_, n) => {
                self.dunia.siap().then(|| orang(n)).flatten()
            }
            Tugas::Periksa(Tempat::Rumah) | Tugas::Hitung(Hal::Tidur, _) => Some(iso(DEPAN_RUMAH) - vec2(0.0, 40.0)),
            Tugas::Periksa(Tempat::Jukung) => Some(iso(vec2(15.6, 23.2)) - vec2(0.0, 26.0)),
            Tugas::Hitung(Hal::Tanam | Hal::Panen, _) => Some(iso(self.kampung.tengah_kebun()) - vec2(0.0, 30.0)),
            _ => None,
        }
    }

    /// Kebun terus tumbuh walaupun papan warung atau bakul sedang dibuka.
    fn tumbuhkan(&mut self, dt: f32) {
        self.kampung.kawanan.maju(dt, &self.dunia, self.tokoh.posisi);
        if self.dunia.maju_kandang(dt) {
            self.atur_kandang();
            self.kampung.kawanan.bersuara(0.8);
            if matches!(self.layar, Layar::Main) {
                self.pesan = Some((alih("Ada telur di kandang").to_string(), 0.0));
            }
        }
        let berganti = self.dunia.tumbuhkan(dt);
        if berganti.is_empty() {
            return;
        }
        self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
        let petak = &self.dunia.petak;
        let mut siap = berganti.into_iter().filter(|&n| petak[n].kabar() == Some(Kabar::Siap)).peekable();
        if siap.peek().is_none() {
            return;
        }
        for n in siap {
            self.efek.percik(iso(self.kampung.letak_petak[n]) - vec2(0.0, 16.0), 5, tampilan::KUNYIT);
        }
        let masih = petak.iter().any(|p| matches!(p.kabar(), Some(Kabar::Tumbuh(_))));
        let jauh = self.tokoh.posisi.distance(self.kampung.tengah_kebun()) > 5.0;
        if !masih && jauh && matches!(self.layar, Layar::Main) {
            Bunyi::Panen.nada(1.2, 0.5);
            self.pesan = Some((alih("Kebunmu sudah siap dipanen").to_string(), 0.0));
        }
    }

    /// Semua yang ditandai di peta, yang paling penting terakhir supaya di atas.
    fn tanda_peta(&self) -> Vec<(Tanda, Vec2)> {
        let ada = |w: &&Warga| w.ada(self.dunia.menit);
        let mut hasil: Vec<_> = self.warga.iter().filter(ada).map(|w| (Tanda::Warga, iso(w.sosok.posisi))).collect();
        hasil.extend(self.bareng.tamu.iter().map(|t| (Tanda::Teman, iso(t.sosok.posisi))));
        hasil.extend(self.warga_perlu().map(|w| (Tanda::Minta, iso(w.sosok.posisi))));
        hasil.extend(self.letak_tujuan().map(|p| (Tanda::Tujuan, p + vec2(0.0, 40.0))));
        hasil.push((Tanda::Aku, iso(self.tokoh.posisi)));
        hasil
    }

    /// Warga yang punya permintaan baru, atau permintaannya siap diserahkan.
    fn warga_perlu(&self) -> impl Iterator<Item = &Warga> {
        let perlu = |n: usize| self.dunia.keadaan_minta(n) == Minta::Tawar || self.dunia.minta_siap(n);
        let siap = PERMINTAAN.iter().enumerate().filter(move |(n, _)| perlu(*n)).map(|(_, p)| &self.warga[p.warga]);
        let pesanan = self.dunia.pesanan_siap().map(|p| &self.warga[p.warga]);
        siap.chain(pesanan).filter(|w| w.ada(self.dunia.menit))
    }

    /// Papan main bareng dan tombol sapaan. True kalau ada yang ditekan.
    fn tombol_bareng(&mut self) -> bool {
        let c = &mut self.kontrol;
        if is_key_pressed(KeyCode::M) {
            c.lepas_stik();
            web::bareng_buka();
            return true;
        }
        if !self.bareng.nyala {
            self.pilih_sapa = false;
            return false;
        }
        if self.pilih_sapa {
            if let Some(n) = (0..SAPAAN.len()).find(|&n| c.ketuk(tampilan::pilihan_sapa(n))) {
                Bunyi::Sapa.main();
                self.bareng.sapa(n);
                self.pilih_sapa = false;
                return true;
            }
            if self.bisa_lomba() && self.kontrol.ketuk(tampilan::pilihan_sapa(SAPAAN.len())) {
                self.bareng.lomba.mulai(rand::rand() % 1_000_000_000 + 1);
                self.pilih_sapa = false;
                self.umumkan_lomba(alih("Lomba dimulai. Ikan terberat menang!").to_string());
                return true;
            }
        }
        let c = &mut self.kontrol;
        if c.ketuk(tampilan::tombol_sapa()) || is_key_pressed(KeyCode::T) {
            self.pilih_sapa = !self.pilih_sapa;
            return true;
        }
        false
    }

    fn bisa_lomba(&self) -> bool {
        !self.bareng.tamu.is_empty() && self.bareng.lomba.sisa().is_none()
    }

    fn umumkan_lomba(&mut self, pesan: String) {
        Bunyi::Gong.main();
        self.pesan = Some((pesan, 0.0));
    }

    fn maju_lomba(&mut self) {
        if let Some(nama) = self.bareng.pengajak.take() {
            self.umumkan_lomba(rangkai("{1} mengajak lomba. Ikan terberat menang!", &[&nama]));
        }
        // Waktu nyata, bukan `dt` yang dibatasi, supaya jam semua pemain sama
        if self.bareng.lomba.maju(get_frame_time()) {
            let papan = self.bareng.papan_lomba(&self.nama);
            self.bareng.lomba.selesai();
            if lomba::aku_menang(&papan) {
                self.dunia.uang += HADIAH;
            }
            self.hasil_lomba = Some(papan);
        }
        // Yang masih menarik ikan dibiarkan selesai dulu
        if !matches!(self.layar, Layar::Main) {
            return;
        }
        if let Some(papan) = self.hasil_lomba.take() {
            self.kontrol.lepas_stik();
            Bunyi::Gong.main();
            self.layar = Layar::HasilLomba { papan, umur: 0.0 };
        }
    }

    /// Memajukan jam dan cuaca. True kalau sudah tengah malam.
    fn jam_maju(&mut self, dt: f32) -> bool {
        let cerah = self.dunia.lebat_hujan() == 0.0;
        let ingatkan = (JAM_WARUNG_TUTUP - 1.0) * 60.0;
        let belum = self.dunia.menit < ingatkan;
        let larut = self.dunia.maju(dt);
        if belum && self.dunia.menit >= ingatkan {
            self.pesan = Some((alih("Sejam lagi warung tutup").to_string(), 0.0));
        }
        if self.dunia.tersiram_hujan() {
            self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
        }
        if cerah && self.dunia.lebat_hujan() > 0.0 {
            self.pesan = Some((alih("Hujan turun, kebunmu tersiram sendiri").to_string(), 0.0));
        }
        larut
    }

    fn maju_main(&mut self, dt: f32) {
        self.waktu_main += dt;
        if self.jam_maju(dt) {
            return self.mulai_tidur(true);
        }
        if self.kontrol.ketuk(tampilan::tombol_bakul()) || is_key_pressed(KeyCode::B) {
            self.kontrol.lepas_stik();
            self.layar = Layar::Bakul;
            return;
        }
        if is_key_pressed(KeyCode::I) {
            self.layar = Layar::Album;
            return;
        }
        if self.kontrol.ketuk(tampilan::tombol_setelan()) || is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
            return self.buka_setelan(false);
        }
        if (self.setelan.peta && self.kontrol.ketuk(tampilan::minimap())) || is_key_pressed(KeyCode::N) {
            self.kontrol.lepas_stik();
            self.layar = Layar::Peta;
            return;
        }
        if self.tombol_bareng() {
            return;
        }
        let kotak = self.ui.kotak_tujuan(&self.dunia);
        if self.kontrol.ketuk(kotak) || is_key_pressed(KeyCode::C) {
            self.kontrol.lepas_stik();
            self.layar = Layar::Catatan;
            return;
        }
        // Langkah yang tidak perlu ditemui siapa-siapa langsung berjalan
        let otomatis = matches!(self.dunia.tugas(), Some(Tugas::Mulai | Tugas::Hitung(..) | Tugas::Kumpul(_)));
        if otomatis && self.dunia.siap() {
            return self.mulai_adegan(LANGKAH[self.dunia.langkah].adegan, Lalu::Cerita);
        }
        if let Some(aksi) = self.aksi_tersedia() {
            let menanam = matches!(aksi, Aksi::Kebun(_, Kerja::Tanam));
            if menanam && (self.kontrol.ketuk(tampilan::tombol_bibit()) || is_key_pressed(KeyCode::Q)) {
                self.dunia.ganti_bibit();
            }
            if self.kontrol.ketuk(tampilan::tombol_aksi()) || self.kontrol.tombol_aksi() {
                return self.jalankan(aksi);
            }
        }
        let arah = self.kontrol.arah();
        if self.tokoh.jukung.is_some() {
            return self.maju_dayung(arah, dt);
        }
        let (warga, menit, kampung) = (&self.warga, self.dunia.menit, &self.kampung);
        let kini = self.tokoh.posisi;
        let cepat = if self.dunia.khasiat(Khasiat::CepatJalan) > 0.0 { 1.4 } else { 1.0 };
        let tapak = self.tokoh.tapak();
        self.tokoh.gerak(arah, dt * cepat, |p| {
            // Boleh menjauh dari warga, supaya tidak pernah terjebak
            let terhalang = |w: &Warga| {
                let jarak = w.sosok.posisi.distance(p);
                w.ada(menit) && jarak < 0.42 && jarak < w.sosok.posisi.distance(kini)
            };
            kampung.bisa_diinjak(p) && !warga.iter().any(terhalang)
        });
        if self.tokoh.tapak() != tapak {
            let b = if self.kampung.di_titian(self.tokoh.posisi) { Bunyi::Papan } else { Bunyi::Langkah };
            b.nada(rand::gen_range(0.88, 1.12), 0.55);
        }
        self.kamera.ikuti(self.tokoh.posisi, dt);
    }

    fn maju_dayung(&mut self, arah: Vec2, dt: f32) {
        let (kampung, kini) = (&self.kampung, self.tokoh.posisi);
        let pedagang = self.dunia.pedagang().map(|_| &self.pedagang);
        let muat = |p: Vec2, haluan: f32| {
            // Boleh menjauh dari jukung lain, supaya tidak pernah terjebak
            let terhalang = |q: Vec2| ((p - q) / vec2(2.2, 1.0)).length() < 1.0 && p.distance(q) < kini.distance(q);
            kampung.bisa_dilayari(p, haluan) && !pedagang.into_iter().flatten().any(|o| terhalang(o.posisi))
        };
        if self.tokoh.dayung(arah, dt, muat) {
            Bunyi::Colek.nada(rand::gen_range(0.55, 0.7), 0.7);
            self.efek.percik(iso(self.tokoh.posisi) + vec2(0.0, 14.0), 3, BUIH);
        }
        self.kamera.ikuti(self.tokoh.posisi, dt);
    }

    fn aksi_di_jukung(&self) -> Option<Aksi> {
        let p = self.tokoh.posisi;
        if self.dunia.pasar_buka() && self.pedagang.iter().any(|o| o.posisi.distance(p) < 2.4) {
            return Some(Aksi::Pasar);
        }
        if p.distance(TAMBATAN) < 1.3 {
            return Some(Aksi::Turun);
        }
        // Di dekat lubuk kailnya dilempar ke tengah lubuk
        let lubuk = self.lubuk_dekat().map(|(_, l)| l).filter(|l| l.distance(p) > 1.2);
        lubuk.or_else(|| self.kampung.tempat_lempar(p, self.tokoh.hadap)).map(Aksi::Mancing)
    }
    fn lubuk_dekat(&self) -> Option<(usize, Vec2)> {
        self.tokoh.jukung?;
        self.dunia.lubuk().find(|(_, l)| l.distance(self.tokoh.posisi) < 2.6)
    }

    fn aksi_tersedia(&self) -> Option<Aksi> {
        if self.tokoh.jukung.is_some() {
            return self.aksi_di_jukung();
        }
        let p = self.tokoh.posisi;
        if let Some(n) = self.kampung.petak_dekat(p + self.tokoh.hadap * 0.35) {
            return self.dunia.kerja_di(n).map(|k| Aksi::Kebun(n, k));
        }
        let periksa = |t: Tempat| self.dunia.tugas() == Some(Tugas::Periksa(t));
        if p.distance(DEKAT_JUKUNG) < 0.9 {
            if periksa(Tempat::Jukung) {
                return Some(Aksi::Periksa);
            }
            if self.dunia.dapat(Hadiah::Jukung) {
                return Some(Aksi::Naik);
            }
        }
        let terdekat = (0..self.warga.len())
            .filter(|&n| self.warga[n].ada(self.dunia.menit))
            .map(|n| (n, self.warga[n].sosok.posisi.distance(p)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let ke_meja = p.distance(DEPAN_MEJA);
        if let Some((n, _)) = terdekat.filter(|t| t.1 < 1.05 && t.1 < ke_meja) {
            return Some(Aksi::Bicara(n));
        }
        if ke_meja < 1.0 {
            return Some(Aksi::Belanja);
        }
        if p.distance(DEPAN_RUMAH) < 0.9 {
            return Some(if periksa(Tempat::Rumah) { Aksi::Periksa } else { Aksi::Rumah });
        }
        let dekat = p.clamp(KANDANG.point(), vec2(KANDANG.right(), KANDANG.bottom())).distance(p);
        if dekat < 0.8 {
            return match self.dunia.kabar_kandang() {
                None => Some(Aksi::KandangKosong),
                Some(Kabar::Kering) => Some(Aksi::BeriMakan),
                Some(Kabar::Siap) => Some(Aksi::AmbilTelur),
                Some(Kabar::Tumbuh(_)) => None,
            };
        }
        self.kampung.tempat_lempar(p, self.tokoh.hadap).map(Aksi::Mancing)
    }

    fn urus_kandang(&mut self, aksi: Aksi) {
        let pesan = match aksi {
            Aksi::BeriMakan => {
                self.tokoh.menghadap(vec2(5.0, 18.0));
                let Some(b) = self.dunia.beri_makan() else {
                    self.pesan = Some((alih("Perlu dedak atau jagung. Dedak ada di warung").to_string(), 0.0));
                    return;
                };
                Bunyi::Tanam.nada(1.25, 0.8);
                self.efek.melayang(b.gambar(), iso(vec2(5.0, 17.9)) - vec2(0.0, 24.0));
                self.efek.percik(iso(vec2(5.0, 17.9)) - vec2(0.0, 10.0), 8, tampilan::KUNYIT);
                self.kampung.kawanan.makan();
                self.kampung.kawanan.bersuara(1.0);
                alih("Mereka makan lahap. Telurnya siap semenit lagi").to_string()
            }
            Aksi::AmbilTelur => {
                let sarang = iso(vec2(4.25, 17.85));
                self.tokoh.menghadap(vec2(4.25, 17.85));
                Bunyi::Panen.main();
                self.efek.percik(sarang - vec2(0.0, 8.0), 8, tampilan::BERAS);
                let dapat: Vec<_> = TERNAK.iter().zip(self.dunia.ambil_telur()).filter(|t| t.1 > 0).collect();
                for (n, (t, _)) in dapat.iter().enumerate() {
                    self.efek.melayang(t.telur.gambar(), sarang - vec2(n as f32 * 30.0, 18.0));
                }
                let sebut: Vec<String> = dapat.iter().map(|(t, n)| format!("{n} {}", t.telur.nama().to_lowercase())).collect();
                rangkai("Dapat {1}", &[&sebut.join(alih(" dan "))])
            }
            _ => alih("Kandangnya kosong. Ayam dan itik ada di warung").to_string(),
        };
        self.tokoh.bungkuk();
        self.pesan = Some((pesan, 0.0));
        self.atur_kandang();
        self.simpan();
    }

    fn jalankan(&mut self, aksi: Aksi) {
        self.sudah_beraksi = true;
        match aksi {
            Aksi::Periksa => self.mulai_adegan(LANGKAH[self.dunia.langkah].adegan, Lalu::Cerita),
            Aksi::Rumah => {
                self.kontrol.lepas_stik();
                self.layar = Layar::Rumah;
            }
            Aksi::Naik => {
                Bunyi::Papan.main();
                self.tokoh.naik();
                self.kampung.jukung_didayung = true;
                if self.dunia.rekor(Barang::Tapah) == 0.0 {
                    self.pesan = Some((alih("Cari lubuk, airnya beriak melingkar").to_string(), 0.0));
                }
            }
            Aksi::Turun => {
                Bunyi::Papan.main();
                self.tokoh.turun(DEKAT_JUKUNG);
                self.kampung.jukung_didayung = false;
            }
            Aksi::Pasar => {
                self.kontrol.lepas_stik();
                self.layar = Layar::Warung { beli: false, pasar: true };
            }
            Aksi::Belanja => {
                if self.dunia.menit >= JAM_WARUNG_TUTUP * 60.0 {
                    self.pesan = Some((alih("Warung tutup jam 21.00. Tidur dulu di rumah").to_string(), 0.0));
                    return;
                }
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(DEPAN_MEJA - vec2(0.0, 1.0));
                self.layar = Layar::Warung { beli: tampilan::bisa_dijual(&self.dunia).is_empty(), pasar: false };
            }
            Aksi::Bicara(n) => self.bicara(n),
            Aksi::BeriMakan | Aksi::AmbilTelur | Aksi::KandangKosong => self.urus_kandang(aksi),
            Aksi::Mancing(tujuan) => {
                if !self.dunia.pakai_energi(ENERGI_MANCING) {
                    return self.capek();
                }
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(tujuan);
                let lubuk = self.lubuk_dekat();
                if let Some((n, _)) = lubuk {
                    self.dunia.pancing_lubuk(n);
                }
                if let Some(j) = &mut self.tokoh.jukung {
                    j.memancing = true;
                }
                let ikan = pilih_ikan(self.dunia.malam(), lubuk.is_some(), rand::gen_range(0.0, 1.0));
                let mut pancing = Pancing::lempar(ikan, self.dunia.dapat(Hadiah::Joran), rand::rand() as u64);
                if self.dunia.khasiat(Khasiat::CepatGigit) > 0.0 {
                    pancing.tunggu = 0.4;
                }
                self.layar = Layar::Mancing(pancing, tujuan);
            }
            Aksi::Kebun(n, kerja) => {
                let bibit = TANAMAN[self.dunia.bibit].bibit;
                let Ok(hasil) = self.dunia.kerjakan(n, kerja) else {
                    return self.capek();
                };
                let letak = self.kampung.letak_petak[n];
                let titik = iso(letak);
                self.tokoh.menghadap(letak);
                self.tokoh.bungkuk();
                self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
                match kerja {
                    Kerja::Tanam => {
                        Bunyi::Tanam.nada(rand::gen_range(0.92, 1.08), 1.0);
                        self.efek.percik(titik, 6, TANAH);
                        self.efek.melayang(bibit.gambar(), titik - vec2(0.0, 20.0));
                    }
                    Kerja::Siram => {
                        Bunyi::Siram.nada(rand::gen_range(0.95, 1.05), 1.0);
                        self.efek.percik(titik - vec2(0.0, 14.0), 10, BUIH);
                        self.efek.melayang("gembor", titik - vec2(0.0, 26.0));
                    }
                    Kerja::Panen => {
                        Bunyi::Panen.main();
                        self.efek.percik(titik - vec2(0.0, 12.0), 8, tampilan::DAUN);
                        if let Some((b, n)) = hasil {
                            self.efek.melayang(b.gambar(), titik - vec2(0.0, 28.0));
                            self.pesan = Some((rangkai("Dapat {1} {2}", &[&n, &b.nama().to_lowercase()]), 0.0));
                        }
                    }
                }
            }
        }
    }

    fn capek(&mut self) {
        self.pesan = Some((alih("Badan sudah capek. Tidur, atau jajan di warung.").to_string(), 0.0));
    }

    fn mulai_tidur(&mut self, ketiduran: bool) {
        self.kontrol.lepas_stik();
        Bunyi::Tidur.main();
        self.layar = Layar::Tidur { umur: 0.0, ketiduran };
    }

    fn maju_mancing(&mut self, dt: f32) {
        if self.jam_maju(dt) {
            return self.mulai_tidur(true);
        }
        self.kamera.ikuti(self.tokoh.posisi, dt);
        let Layar::Mancing(pancing, tujuan) = &mut self.layar else { return };
        let air = iso(*tujuan);
        let menunggu = matches!(pancing.tahap, Tahap::Lempar(_) | Tahap::Tunggu { .. });
        let dicolek = matches!(pancing.tahap, Tahap::Tunggu { colek, .. } if colek > 0.0);
        let sedang_lempar = matches!(pancing.tahap, Tahap::Lempar(_));
        let titik = self.kontrol.titik();
        let kena = match &pancing.tahap {
            Tahap::Tarik(t) => titik.zip(t.giliran()).is_some_and(|(p, b)| {
                let (q, r) = tampilan::letak_bulatan(b.letak);
                p.distance(q) < r * 1.6 // sedikit lebih luas dari gambarnya, untuk jari
            }),
            _ => titik.is_some(),
        };
        let hasil = pancing.maju(dt, kena || self.kontrol.tombol_aksi());

        let kecipak = match &pancing.tahap {
            Tahap::Tunggu { .. } if sedang_lempar => {
                Bunyi::Lempar.main();
                7
            }
            Tahap::Tunggu { colek, .. } if *colek > 0.0 && !dicolek => {
                Bunyi::Colek.nada(rand::gen_range(0.9, 1.15), 0.7);
                2
            }
            Tahap::Gigit(_) if menunggu => {
                Bunyi::Gigit.main();
                12
            }
            Tahap::Tarik(t) => match t.baru {
                Some(Nilai::Meleset) => {
                    Bunyi::Meleset.main();
                    3
                }
                Some(nilai) => {
                    let ke = t.bulatan.iter().filter(|b| b.nilai.is_some()).count() - 1;
                    Bunyi::Petik.nada(tangga(ke), if nilai == Nilai::Pas { 1.0 } else { 0.6 });
                    8
                }
                None => 0,
            },
            _ => 0,
        };
        self.efek.percik(air, kecipak, BUIH);

        let Some(hasil) = hasil else { return };
        let ikan = pancing.ikan;
        self.layar = Layar::Main;
        let pesan = match hasil {
            Hasil::Dapat { mutu } => {
                Bunyi::Dapat.nada(if ikan.barang.hanyut() { 0.7 } else { 1.0 }, 1.0);
                self.efek.percik(air, 16, BUIH);
                let (kecil, besar) = ikan.panjang;
                let kenyang = if self.dunia.khasiat(Khasiat::IkanBesar) > 0.0 { 0.4 } else { 1.0 };
                // Makin banyak ketukan yang pas, makin besar kemungkinan ikannya besar
                let panjang = kecil + (besar - kecil) * rand::gen_range(0.0f32, 1.0).powf((2.5 - 1.8 * mutu) * kenyang);
                let biasa = if mutu > 0.99 { "semua ketukan pas" } else { "" };
                let catatan = self.dunia.catat_ikan(ikan.barang, panjang).unwrap_or(biasa);
                self.catat_lomba(ikan, panjang);
                self.layar = Layar::Tangkapan { ikan, panjang, catatan, umur: 0.0 };
                return;
            }
            Hasil::TerlaluLambat => "Umpannya habis dimakan",
            Hasil::Lepas => "Ikannya lepas. Coba lagi, tunggu bulatannya hijau",
        };
        Bunyi::Lepas.main();
        self.pesan = Some((alih(pesan).to_string(), 0.0));
    }

    fn catat_lomba(&mut self, ikan: &Ikan, panjang: f32) {
        if !ikan.barang.hanyut() {
            self.bareng.lomba.tangkap(ikan.berat(panjang).round() as u32, ikan.barang);
        }
    }

    pub fn gambar(&mut self, dt: f32) {
        if let Some(geser) = self.dunia.pedagang() {
            jukung::atur_pedagang(&mut self.pedagang, geser);
        }
        let aksi = matches!(self.layar, Layar::Main).then(|| self.aksi_tersedia()).flatten();
        #[cfg(feature = "uji")]
        let aksi = aksi.filter(|_| uji::POLOS.get() == 0);
        let di_judul = self.di_judul();

        clear_background(tampilan::DAUN);
        self.kampung.gambar_tanah(&self.kamera);
        self.kampung.gambar_lubuk(&self.kamera, self.dunia.lubuk().map(|l| l.1));
        let dituju = match aksi {
            Some(Aksi::Kebun(n, _)) => Some(n),
            _ => None,
        };
        self.kampung.gambar_petak(&self.kamera, &self.dunia.petak, dituju);
        let menit = if di_judul { 15.0 * 60.0 } else { self.dunia.menit };
        let mut orang: Vec<&Pemain> = self.warga.iter().filter(|w| w.ada(menit)).map(|w| &w.sosok).collect();
        orang.extend(self.bareng.tamu.iter().map(|t| &t.sosok));
        orang.extend(self.dunia.pedagang().iter().flat_map(|_| &self.pedagang));
        let aku = (!di_judul).then_some(&self.tokoh);
        orang.extend(aku);
        self.kampung.gambar_benda(&self.kamera, &self.atlas, &mut orang, aku, &self.lembar_tokoh, dt);
        if let Layar::Mancing(p, tujuan) = &self.layar {
            self.gambar_pancing(p, *tujuan);
        }
        self.efek.gambar(&self.kamera, &self.atlas);

        tampilan::langit(menit);
        let terang = tampilan::terang_lampu(menit);
        if terang > 0.0 {
            self.kampung.gambar_lampu(&self.kamera, &self.cahaya, terang);
            for p in std::iter::once(&self.tokoh).chain(self.bareng.tamu.iter().map(|t| &t.sosok)) {
                let badan = self.kamera.ke_layar(iso(p.posisi) - vec2(0.0, 28.0));
                sinar(&self.cahaya, badan, 95.0 * self.kamera.zoom(), terang * 0.3);
            }
        }
        if !di_judul && self.dunia.lebat_hujan() > 0.0 {
            hujan::gambar(&self.kamera, self.dunia.lebat_hujan());
        }
        self.gambar_ui(aksi);
    }

    fn gambar_ui(&self, aksi: Option<Aksi>) {
        let sentuh = self.kontrol.sentuh;
        match self.layar {
            Layar::Judul { yakin } => return self.ui.judul(self.tulisan_judul(yakin), &self.atlas),
            Layar::Setelan { dari_judul: true, .. } => {
                return self.ui.setelan(self.setelan, self.ada_setelan, &self.bareng, &self.atlas);
            }
            Layar::BuatTokoh { ganti } => {
                return self.ui.buat_tokoh(&self.rupa, &self.nama, &self.tokoh, &self.lembar_tokoh, ganti);
            }
            Layar::Bab { umur } => return self.ui.bab(self.dunia.bab(), umur),
            _ if self.lukisan.is_some() => return self.gambar_lukisan(),
            #[cfg(feature = "uji")]
            _ if uji::POLOS.get() == 2 => return,
            _ => {}
        }
        let kepala = |p: &Pemain| self.kamera.ke_layar(p.atas_kepala());
        for t in &self.bareng.tamu {
            self.ui.nama_orang(kepala(&t.sosok), &t.nama, t.sapa);
        }
        if self.bareng.nyala {
            self.ui.nama_orang(kepala(&self.tokoh), &self.nama, self.bareng.sapaku());
        }
        #[cfg(feature = "uji")]
        if uji::POLOS.get() == 1 {
            return self.gambar_papan(sentuh);
        }
        if let Layar::Main | Layar::Mancing(..) = self.layar {
            for (p, petak) in self.kampung.letak_petak.iter().zip(&self.dunia.petak) {
                // Yang di belakang badan tokoh dilewati supaya mukanya tidak tertutup
                let jarak = iso(self.tokoh.posisi) - iso(*p);
                let tertutup = jarak.x.abs() < 20.0 && (8.0..76.0).contains(&jarak.y);
                if let Some(kabar) = petak.kabar().filter(|_| !tertutup) {
                    self.ui.kabar(self.kamera.ke_layar(iso(*p)), kabar, "gembor", self.kamera.zoom(), &self.atlas);
                }
            }
            if let Some(kabar) = self.dunia.kabar_kandang() {
                let p = self.kamera.ke_layar(iso(vec2(4.25, 17.85)) - vec2(0.0, 26.0));
                self.ui.kabar(p, kabar, "dedak", self.kamera.zoom(), &self.atlas);
            }
        }
        if let Some(Aksi::Bicara(n)) = aksi {
            self.ui.nama_orang(kepala(&self.warga[n].sosok), self.warga[n].nama, None);
        }
        if let Layar::Main = self.layar {
            for w in self.warga_perlu() {
                self.ui.penanda(kepala(&w.sosok) - vec2(0.0, 6.0), false);
            }
            if let Some(p) = self.letak_tujuan() {
                self.ui.penanda(self.kamera.ke_layar(p) - vec2(0.0, 6.0), true);
            }
        }
        self.ui.status(&self.dunia, &self.atlas, sentuh);
        match &self.layar {
            Layar::Main => {
                self.kontrol.gambar_stik();
                match self.bareng.lomba.sisa() {
                    Some(sisa) => self.ui.lomba(&self.bareng.papan_lomba(&self.nama), sisa),
                    None => self.ui.tujuan(&self.dunia, sentuh),
                }
                if self.setelan.peta {
                    self.ui.peta_kecil(&self.tanda_peta(), sentuh);
                }
                self.ui.tombol_kanan(self.bareng.nyala, self.pilih_sapa, self.bisa_lomba(), &self.atlas, sentuh);
                if let Some(aksi) = aksi {
                    let (teks, ikon) = match aksi {
                        Aksi::Rumah if self.dunia.malam() => ("Tidur", "bantal"),
                        _ => aksi.label(),
                    };
                    self.ui.aksi(alih(teks), ikon, &self.atlas, sentuh);
                    if let Aksi::Kebun(_, Kerja::Tanam) = aksi {
                        self.ui.pilihan_bibit(&self.dunia, &self.atlas, sentuh);
                    }
                }
                self.petunjuk_awal();
                let dekat = self.kampung.petak_dekat(self.tokoh.posisi + self.tokoh.hadap * 0.35);
                if let Some(p) = dekat.map(|n| &self.dunia.petak[n]) {
                    if let (Some((t, _)), Some(Kabar::Tumbuh(detik))) = (p.isi, p.kabar()) {
                        self.ui.petunjuk(&rangkai("{1} siap dipanen {2} detik lagi", &[&TANAMAN[t].hasil.nama(), &detik]), 1.0);
                    }
                }
            }
            Layar::Mancing(p, _) => {
                if let Tahap::Lempar(_) | Tahap::Tunggu { .. } = &p.tahap {
                    let baru = self.dunia.belum_pernah_dapat_ikan();
                    self.ui.petunjuk(alih(if baru { "Nanti ketuk tiap bulatan waktu warnanya hijau" } else { "Tunggu pelampungnya tenggelam" }), 1.0)
                }
            }
            _ => {}
        }
        self.gambar_papan(sentuh);
        let tertutup = matches!(self.layar, Layar::Album | Layar::Catatan | Layar::Rumah | Layar::Masak(_) | Layar::Peta | Layar::Setelan { .. });
        if let Some((teks, umur)) = self.pesan.as_ref().filter(|_| !tertutup) {
            self.ui.pesan(teks, *umur, matches!(self.layar, Layar::Main | Layar::Bicara { .. }));
        }
    }

    /// Papan yang sedang dibuka dan bulatan memancing.
    fn gambar_papan(&self, sentuh: bool) {
        match &self.layar {
            Layar::Mancing(p, _) => match &p.tahap {
                Tahap::Gigit(sisa) => {
                    let kepala = self.kamera.ke_layar(iso(self.tokoh.posisi) - vec2(0.0, 68.0));
                    self.ui.gigit(kepala, *sisa);
                }
                Tahap::Tarik(t) => {
                    let baru = self.dunia.belum_pernah_dapat_ikan();
                    self.ui.tarikan(t, baru, &self.atlas);
                }
                _ => {}
            },
            Layar::Bakul => self.ui.bakul(&self.dunia, &self.atlas, sentuh),
            Layar::Album => self.ui.album(&self.dunia),
            Layar::Warung { beli, pasar } => self.ui.warung(&self.dunia, *beli, *pasar, &self.atlas),
            Layar::Rumah => self.ui.rumah(&self.dunia, &self.atlas),
            Layar::Dapur => self.ui.dapur(&self.dunia, &self.atlas),
            Layar::Masak(w) => self.ui.masak(w, &self.atlas),
            Layar::Catatan => self.ui.catatan(&self.dunia, &self.atlas),
            Layar::Peta => self.ui.peta_besar(&self.tanda_peta(), self.dunia.lubuk().map(|l| l.1)),
            Layar::Setelan { .. } => self.ui.setelan(self.setelan, self.ada_setelan, &self.bareng, &self.atlas),
            Layar::Bicara { .. } => self.gambar_obrolan(true),
            Layar::Tangkapan { ikan, panjang, catatan, umur } => self.ui.tangkapan(&self.dunia, ikan, *panjang, catatan, *umur),
            Layar::Tidur { umur, ketiduran } => {
                let gelap = (umur / 0.6).min((3.0 - umur) / 0.7).clamp(0.0, 1.0);
                let mut catatan = self.dunia.kabar_pagi();
                if *ketiduran {
                    catatan.insert(0, alih("Kamu ketiduran di luar, badan kurang segar").to_string());
                }
                // Tulisan baru muncul setelah harinya berganti
                self.ui.tidur(gelap.min(if *umur < 0.7 { 0.99 } else { 1.0 }), self.dunia.hari, &catatan);
            }
            Layar::HasilLomba { papan, umur } => self.ui.hasil_lomba(papan, *umur, &self.atlas),
            _ => {}
        }
    }

    fn gambar_obrolan(&self, potret: bool) {
        let Layar::Bicara { kata, ke, umur, .. } = &self.layar else { return };
        let (siapa, teks) = &kata[*ke];
        let (nama, sosok) = match siapa {
            Siapa::Narasi | Siapa::Lukis(_) | Siapa::Kembali => ("", None),
            Siapa::Buku => (alih("Buku Abah"), None),
            Siapa::Aku => (self.nama.as_str(), Some(self.tokoh.potret())),
            Siapa::Warga(n) => (self.warga[*n].nama, Some(self.warga[*n].sosok.potret())),
        };
        let sosok = sosok.filter(|_| potret);
        self.ui.obrolan(nama, teks, (umur * HURUF_PER_DETIK) as usize, sosok.as_ref(), &self.lembar_tokoh);
    }

    fn gambar_lukisan(&self) {
        let Some((n, gambar)) = &self.lukisan else { return };
        let duduk = |x: f32, y: f32, lapisan: Lapisan, kanan: bool| {
            let mut p = Pemain::baru(Vec2::ZERO, lapisan);
            p.atur_arah(kanan, false);
            (vec2(x, y), p)
        };
        let c = Color::from_hex;
        let aku = self.tokoh.lapisan;
        let orang = match *n {
            cerita::PULANG => vec![duduk(440.0, 522.0, aku, false)],
            // Idris dan Darman waktu muda
            cerita::KENANGAN => vec![
                duduk(440.0, 522.0, [(0, WHITE), (5, c(0xEDB24A)), (9, c(0x453634))], true),
                duduk(770.0, 522.0, [(0, WHITE), (4, c(0xF7EEDB)), (11, c(0x453634))], false),
            ],
            cerita::PASAR => vec![
                duduk(430.0, 532.0, aku, true),
                duduk(775.0, 532.0, self.warga[DARMAN].sosok.lapisan, false),
            ],
            _ => vec![],
        };
        self.ui.lukisan(gambar, &orang, &self.lembar_tokoh);
        if let Layar::Tamat { halaman, umur } = self.layar {
            return self.ui.tamat(&self.dunia, &self.nama, halaman, umur);
        }
        self.gambar_obrolan(false);
    }

    /// Cara main untuk pemain baru. Hilang setelah dipakai.
    fn petunjuk_awal(&self) {
        let masuk = (self.waktu_main * 2.0).min(1.0);
        let jarak = self.tokoh.jarak;
        if self.sudah_beraksi || self.pilih_sapa {
            return;
        }
        if jarak < 4.0 {
            let teks = if self.kontrol.sentuh {
                "Geser jari di layar untuk berjalan"
            } else {
                "Berjalan: WASD, tombol panah, atau geser tetikus"
            };
            self.ui.petunjuk(alih(teks), masuk * (4.0 - jarak).min(1.0));
        } else {
            self.ui.petunjuk(alih("Ikuti tanda kuning untuk melanjutkan cerita"), (jarak - 4.0).min(1.0));
        }
    }

    fn gambar_pancing(&self, p: &Pancing, tujuan: Vec2) {
        let z = self.kamera.zoom();
        let waktu = get_time() as f32;
        let tangan = self.tokoh.tangan();
        let air = iso(tujuan);
        let arah = (air - tangan).normalize_or_zero();
        let mut ujung = tangan + vec2(arah.x * 30.0, arah.y * 16.0 - 32.0);
        let mut pelampung = air + vec2(0.0, (waktu * 2.6).sin() * 1.2);
        let mut kendur = 16.0;
        match &p.tahap {
            Tahap::Lempar(t) => {
                let t = t.min(1.0);
                pelampung = ujung.lerp(air, t) - vec2(0.0, (t * std::f32::consts::PI).sin() * 46.0);
                ujung += arah * 10.0 * (1.0 - t);
            }
            Tahap::Tunggu { colek, .. } if *colek > 0.0 => pelampung.y += 2.5,
            Tahap::Tunggu { .. } => {}
            Tahap::Gigit(_) => pelampung.y += 5.0 + (waktu * 30.0).sin() * 2.0,
            Tahap::Tarik(t) => {
                pelampung = air.lerp(iso(self.tokoh.posisi), t.selesai() * 0.45);
                // Ikan menyentak keras sebentar setelah ketukan meleset
                let sentak = t.bulatan.iter().filter_map(|b| b.nilai).next_back().filter(|n| n.0 == Nilai::Meleset);
                let kuat = if sentak.is_some_and(|n| t.umur - n.1 < 0.5) { 9.0 } else { 3.0 };
                pelampung += vec2((waktu * 17.0).sin() * kuat, (waktu * 23.0).cos() * kuat * 0.45);
                ujung = ujung.lerp(pelampung, 0.1 + kuat * 0.012);
                kendur = 4.0;
            }
        }
        let [a, b, c] = [tangan, ujung, pelampung].map(|q| self.kamera.ke_layar(q));
        draw_line(a.x, a.y, b.x, b.y, 5.0 * z, tampilan::ULIN);
        draw_line(a.x, a.y, b.x, b.y, 2.6 * z, Color::from_hex(0xC2A05E));
        self.atlas.gambar("pelampung", c, z, WHITE);
        // Senar melengkung sesuai tegangannya
        let c = c - vec2(0.0, 12.0 * z);
        let tengah = (b + c) / 2.0 + vec2(0.0, kendur * z);
        let titik = |t: f32| b.lerp(tengah, t).lerp(tengah.lerp(c, t), t);
        for i in 0..10 {
            let (p, q) = (titik(i as f32 / 10.0), titik((i + 1) as f32 / 10.0));
            draw_line(p.x, p.y, q.x, q.y, 1.1 * z, tampilan::BERAS);
        }
    }
}

fn bulatan_cahaya() -> Texture2D {
    let mut g = Image::gen_image_color(64, 64, WHITE);
    for y in 0..64 {
        for x in 0..64 {
            let jarak = vec2(x as f32 - 31.5, y as f32 - 31.5).length() / 31.5;
            let a = (1.0 - jarak).max(0.0).powi(2);
            g.set_pixel(x, y, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let t = Texture2D::from_image(&g);
    t.set_filter(FilterMode::Linear);
    t
}

/// Hanya ada di rakitan tes (`--features uji`): membaca keadaan, memindahkan tokoh, dan merekam trailer.
#[cfg(feature = "uji")]
pub mod uji {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        static KEADAAN: Cell<i32> = const { Cell::new(0) };
        static PINDAH: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
        static BERI: Cell<u32> = const { Cell::new(0) };
        static UANG: Cell<u32> = const { Cell::new(0) };
        static LANGKAH_KE: Cell<Option<usize>> = const { Cell::new(None) };
        static KINI: Cell<usize> = const { Cell::new(0) };
        static PENUHI: Cell<bool> = const { Cell::new(false) };
        static BULATAN: Cell<[f32; 3]> = const { Cell::new([0.0; 3]) };
        static IKAN_KE: Cell<Option<(usize, f32)>> = const { Cell::new(None) };
        static LOMBA: Cell<f32> = const { Cell::new(0.0) };
        static HUJAN: Cell<bool> = const { Cell::new(false) };
        static MENIT: Cell<Option<f32>> = const { Cell::new(None) };
        static TETAS: Cell<bool> = const { Cell::new(false) };
        static PETAK_KE: Cell<Option<(usize, i32, f32)>> = const { Cell::new(None) };
        static RUMAH_KE: Cell<Option<usize>> = const { Cell::new(None) };
        static RUPA_KE: Cell<Option<u32>> = const { Cell::new(None) };
        static GIGIT: Cell<Option<usize>> = const { Cell::new(None) };
        /// Untuk merekam: 1 = tanpa tombol dan papan keterangan, 2 = hanya kampungnya.
        pub static POLOS: Cell<u32> = const { Cell::new(0) };
        /// Pandangan yang diatur dari luar: letak petak, lalu perbesaran.
        pub static KAMERA: Cell<Option<(f32, f32, f32)>> = const { Cell::new(None) };
    }

    pub(super) fn terapkan(p: &mut Permainan) {
        if let Some((x, y)) = PINDAH.take() {
            p.tokoh.posisi = vec2(x, y);
            p.kamera.lompat(p.tokoh.posisi);
        }
        if let Some((n, bagian)) = IKAN_KE.take() {
            let ikan = &crate::barang::IKAN[n];
            let panjang = ikan.panjang.0 + (ikan.panjang.1 - ikan.panjang.0) * bagian;
            let catatan = p.dunia.catat_ikan(ikan.barang, panjang).unwrap_or("");
            p.catat_lomba(ikan, panjang);
            p.layar = Layar::Tangkapan { ikan, panjang, catatan, umur: 0.0 };
        }
        if let Some((n, jenis, bagian)) = PETAK_KE.take() {
            let tanaman = usize::try_from(jenis).ok();
            p.dunia.petak[n].isi = tanaman.map(|t| (t, TANAMAN[t].detik * bagian));
            p.dunia.petak[n].basah = bagian > 0.0;
            p.kampung.atur_kebun(&p.dunia.petak, &p.atlas);
            let warna = if bagian >= 1.0 { tampilan::KUNYIT } else { TANAH };
            p.efek.percik(iso(p.kampung.letak_petak[n]) - vec2(0.0, 10.0), 7, warna);
            if tanaman.is_none() {
                p.efek.melayang(TANAMAN[n / 6].hasil.gambar(), iso(p.kampung.letak_petak[n]) - vec2(0.0, 24.0));
            }
        }
        if let Some(n) = RUMAH_KE.take() {
            p.dunia.rumah = n;
            p.atur_bangunan();
            for i in 0..12 {
                p.efek.percik(iso(vec2(7.6 + i as f32 * 0.35, 17.2)) - vec2(0.0, 30.0), 5, BUIH);
            }
        }
        if let Some(angka) = RUPA_KE.take() {
            p.rupa = Rupa::dari_angka(&[4, 3, 2, 1, 0].map(|n| (angka / 10u32.pow(n) % 10) as u8));
            p.tokoh.lapisan = p.rupa.lapisan();
        }
        if let (Some(n), Layar::Mancing(pancing, _)) = (GIGIT.take(), &mut p.layar) {
            pancing.ikan = &crate::barang::IKAN[n];
            pancing.tahap = Tahap::Gigit(crate::mancing::WAKTU_GIGIT);
        }
        p.bareng.lomba.maju(LOMBA.take());
        if HUJAN.take() {
            p.dunia.hujan = (p.dunia.menit + 1.0, p.dunia.menit + 400.0);
        }
        if TETAS.take() {
            p.dunia.pakan = p.dunia.pakan.min(0.1);
        }
        if let Some(m) = MENIT.take() {
            p.dunia.menit = m;
        }
        let beri = BERI.take();
        for b in crate::barang::SEMUA.into_iter().filter(|b| beri > 0 && !b.bekal()) {
            p.dunia.tambah(b, beri);
        }
        if let Some(n) = LANGKAH_KE.take() {
            p.dunia.langkah = n;
            p.dunia.hitung = 0;
            p.layar = Layar::Main;
            p.lukisan = None;
            p.atur_bangunan();
        }
        if PENUHI.take() {
            match p.dunia.tugas() {
                Some(Tugas::Antar(butuh, _)) => butuh.iter().for_each(|&(b, n)| p.dunia.tambah(b, n)),
                Some(Tugas::Bayar(n, _) | Tugas::Kumpul(n)) => p.dunia.uang = p.dunia.uang.max(n),
                Some(Tugas::Hitung(_, n)) => p.dunia.hitung = n,
                Some(Tugas::BicaraMalam(_)) => p.dunia.menit = 19.0 * 60.0,
                _ => p.dunia.menit = 10.0 * 60.0,
            }
        }
        if let Layar::Mancing(Pancing { tahap: Tahap::Tarik(t), .. }, _) = &p.layar {
            if let Some(b) = t.giliran() {
                let q = tampilan::letak_bulatan(b.letak).0;
                BULATAN.set([q.x, q.y, b.saat - t.umur]);
            }
        }
        if let Layar::Masak(w) = &p.layar {
            BULATAN.set([w.hijau, w.jarum, w.umur]);
        }
        KINI.set(p.dunia.langkah);
        UANG.set(p.dunia.uang);
        KEADAAN.set(match &p.layar {
            Layar::Judul { .. } => 0,
            Layar::BuatTokoh { .. } => 5,
            Layar::Rumah => 8,
            Layar::Dapur => 26,
            Layar::Masak(_) => 27,
            Layar::Catatan => 9,
            Layar::Peta => 22,
            Layar::Setelan { .. } => 23,
            Layar::Album => 24,
            Layar::Bab { .. } => 20,
            Layar::Tamat { .. } => 21,
            Layar::HasilLomba { .. } => 25,
            Layar::Warung { .. } => 6,
            Layar::Bicara { .. } => 7,
            Layar::Main => 1,
            Layar::Bakul => 2,
            Layar::Tangkapan { .. } => 3,
            Layar::Tidur { .. } => 4,
            Layar::Mancing(p, _) => match &p.tahap {
                Tahap::Lempar(_) => 10,
                Tahap::Tunggu { .. } => 11,
                Tahap::Gigit(_) => 12,
                Tahap::Tarik(_) => 13,
            },
        });
    }
    #[no_mangle]
    pub extern "C" fn uji_lomba(detik: f32) {
        LOMBA.set(detik);
    }
    #[no_mangle]
    pub extern "C" fn uji_keadaan() -> i32 {
        KEADAAN.get()
    }
    #[no_mangle]
    pub extern "C" fn uji_pindah(x: f32, y: f32) {
        PINDAH.set(Some((x, y)));
    }
    #[no_mangle]
    pub extern "C" fn uji_beri(n: u32) {
        BERI.set(n);
    }
    #[no_mangle]
    pub extern "C" fn uji_langkah(n: u32) {
        LANGKAH_KE.set(Some(n as usize));
    }
    /// 0 dan 1: letak bulatan yang giliran. 2: berapa detik lagi harus diketuk.
    #[no_mangle]
    pub extern "C" fn uji_bulatan(n: u32) -> f32 {
        BULATAN.get()[n as usize]
    }
    /// Langsung membuka papan tangkapan. `bagian` 0 = paling kecil, 1 = paling besar.
    #[no_mangle]
    pub extern "C" fn uji_ikan(n: u32, bagian: f32) {
        IKAN_KE.set(Some((n as usize, bagian)));
    }
    #[no_mangle]
    pub extern "C" fn uji_hujan() {
        HUJAN.set(true);
    }
    #[no_mangle]
    pub extern "C" fn uji_kini() -> u32 {
        KINI.get() as u32
    }
    #[no_mangle]
    pub extern "C" fn uji_penuhi() {
        PENUHI.set(true);
    }
    #[no_mangle]
    pub extern "C" fn uji_uang() -> u32 {
        UANG.get()
    }
    #[no_mangle]
    pub extern "C" fn uji_polos(n: u32) {
        POLOS.set(n);
    }
    /// Letak -1 tetap mengikuti tokoh. Perbesaran 0 mengembalikan kamera seperti biasa.
    #[no_mangle]
    pub extern "C" fn uji_kamera(x: f32, y: f32, z: f32) {
        KAMERA.set((z > 0.0).then_some((x, y, z)));
    }
    /// Jenis tanaman -1 mengosongkan petak. `bagian` 0 = baru ditanam, 1 = siap panen.
    #[no_mangle]
    pub extern "C" fn uji_petak(n: u32, jenis: i32, bagian: f32) {
        PETAK_KE.set(Some((n as usize, jenis, bagian)));
    }
    #[no_mangle]
    pub extern "C" fn uji_rumah(n: u32) {
        RUMAH_KE.set(Some(n as usize));
    }
    /// Lima angka: cewek, rambut, warna rambut, baju, warna baju.
    #[no_mangle]
    pub extern "C" fn uji_rupa(angka: u32) {
        RUPA_KE.set(Some(angka));
    }
    /// Ikan jenis ini langsung menggigit.
    #[no_mangle]
    pub extern "C" fn uji_gigit(n: u32) {
        GIGIT.set(Some(n as usize));
    }
    /// Ternak yang sudah makan langsung bertelur.
    #[no_mangle]
    pub extern "C" fn uji_tetas() {
        TETAS.set(true);
    }
    #[no_mangle]
    pub extern "C" fn uji_menit(m: f32) {
        MENIT.set(Some(m));
    }
}
