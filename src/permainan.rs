//! Alur permainan: apa yang terjadi di tiap layar dan urutan menggambarnya.

use crate::bareng::{Bareng, SAPAAN};
use crate::barang::{pilih_ikan, Barang};
use crate::dunia::{Dunia, Kerja, DAGANGAN, HASIL_PANEN, TANAMAN};
use crate::efek::Efek;
use crate::gambar::{tekstur, Atlas};
use crate::kontrol::Kontrol;
use crate::mancing::{Hasil, Pancing, Tahap, WAKTU_SENTAK};
use crate::pemain::Pemain;
use crate::peta::{iso, sinar, Kamera, Kampung};
use crate::rupa::{rapikan_nama, Rupa, WARNA_KAIN, WARNA_RAMBUT};
use crate::tampilan::{self, Tampilan};
use crate::warga::{self, Warga, JAM_WARUNG_TUTUP};
use crate::web::{self, Ambil};
use macroquad::prelude::*;
use nanoserde::{DeJson, SerJson};

const DEPAN_RUMAH: Vec2 = vec2(9.1, 18.3);
const AWAL: Vec2 = vec2(12.9, 19.9);
const DEPAN_MEJA: Vec2 = vec2(18.2, 18.0);
const JEDA_SIMPAN: f32 = 5.0;
const HURUF_PER_DETIK: f32 = 45.0;
const ENERGI_MANCING: f32 = 7.0;
const BUIH: Color = Color::new(0.80, 0.90, 0.84, 0.9);
const TANAH: Color = Color::new(0.49, 0.33, 0.22, 1.0);

enum Layar {
    Judul { yakin: bool }, // yakin: sudah sekali menekan Main baru padahal ada simpanan
    BuatTokoh,
    Main,
    Bakul,
    Warung { beli: bool },
    Bicara { warga: usize, kata: Vec<String>, ke: usize, umur: f32 },
    Mancing(Pancing, Vec2),
    Tangkapan { ikan: Barang, ukuran: f32, rekor: bool, umur: f32 },
    Tidur { umur: f32, ketiduran: bool },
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
    Tidur,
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
            Aksi::Tidur => ("Tidur", "bantal"),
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
    pesan: Option<(String, f32)>,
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
            bareng: Bareng::default(),
            pilih_sapa: false,
            simpanan: web::ambil(Ambil::Simpanan).and_then(|t| Simpanan::deserialize_json(&t).ok()),
            jeda_simpan: JEDA_SIMPAN,
            kamera: Kamera::baru(vec2(14.0, 15.6)),
            kontrol: Kontrol::default(),
            efek: Efek::default(),
            ui: Tampilan::muat(),
            atlas,
            lembar_tokoh: tekstur(include_bytes!("../aset/orang.png")),
            cahaya: bulatan_cahaya(),
            pesan: None,
            waktu_main: 0.0,
            sudah_beraksi: false,
        }
    }

    pub fn maju(&mut self, dt: f32) {
        self.kontrol.perbarui();
        self.efek.maju(dt);
        self.pesan = self.pesan.take().map(|(t, umur)| (t, umur + dt)).filter(|p| p.1 < 2.6);
        #[cfg(feature = "uji")]
        uji::terapkan(self);
        if !matches!(self.layar, Layar::Judul { .. } | Layar::BuatTokoh) {
            self.bareng.maju(dt, &self.nama, self.rupa, &self.tokoh);
            self.jeda_simpan -= dt;
            if self.jeda_simpan <= 0.0 {
                self.simpan();
            }
        }
        // Tokoh hanya berjalan kalau digerakkan di gambar ini
        self.tokoh.jalan = false;

        match &mut self.layar {
            Layar::Judul { .. } => self.maju_judul(),
            Layar::BuatTokoh => self.maju_buat_tokoh(),
            Layar::Main => self.maju_main(dt),
            Layar::Warung { .. } => self.maju_warung(),
            Layar::Bicara { kata, ke, umur, .. } => {
                *umur += dt;
                if self.kontrol.tekan() {
                    let penuh = kata[*ke].chars().count() as f32 / HURUF_PER_DETIK;
                    if *umur < penuh {
                        *umur = penuh;
                    } else if *ke + 1 < kata.len() {
                        *ke += 1;
                        *umur = 0.0;
                    } else {
                        self.layar = Layar::Main;
                    }
                }
            }
            Layar::Bakul => {
                if self.kontrol.tekan() || is_key_pressed(KeyCode::B) || is_key_pressed(KeyCode::Escape) {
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
                    self.tokoh.posisi = DEPAN_RUMAH;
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

    fn simpan(&mut self) {
        self.jeda_simpan = JEDA_SIMPAN;
        // Dunia dipinjam sebentar supaya tidak perlu disalin
        let s = Simpanan {
            nama: self.nama.clone(),
            rupa: self.rupa,
            dunia: std::mem::replace(&mut self.dunia, Dunia::baru()),
            x: self.tokoh.posisi.x,
            y: self.tokoh.posisi.y,
        };
        web::simpan(&s.serialize_json());
        self.dunia = s.dunia;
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
        let jumlah = self.tulisan_judul(yakin).len();
        let ditekan = (0..jumlah).find(|&n| self.kontrol.ketuk(tampilan::tombol_judul(n, jumlah)));
        match ditekan.or(self.kontrol.tombol_aksi().then_some(0)) {
            Some(0) => match self.simpanan.take() {
                Some(s) => self.lanjutkan(s),
                None => self.layar = Layar::BuatTokoh,
            },
            Some(_) if yakin => self.layar = Layar::BuatTokoh,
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
        self.sudah_beraksi = true;
        self.kamera.lompat(self.tokoh.posisi);
        self.layar = Layar::Main;
    }

    fn maju_buat_tokoh(&mut self) {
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
            r.baju = (r.baju + if n == 1 { 1 } else { 3 }) % 4;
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
            } else {
                self.dunia = Dunia::baru();
                self.tokoh.atur_arah(false, false);
                self.layar = Layar::Main;
                self.simpan();
            }
        }
    }

    fn maju_warung(&mut self) {
        let Layar::Warung { beli } = &mut self.layar else { return };
        let jual = tampilan::bisa_dijual(&self.dunia);
        let k = tampilan::tata_warung(if *beli { DAGANGAN.len() } else { jual.len() });
        let c = &mut self.kontrol;
        if c.ketuk(k.tab[0]) {
            *beli = false;
        } else if c.ketuk(k.tab[1]) {
            *beli = true;
        } else if let Some(n) = k.sel.iter().position(|&s| c.ketuk(s)) {
            if *beli {
                let hasil = self.dunia.beli(&DAGANGAN[n]);
                self.pesan = Some((hasil.err().unwrap_or("Tarima kasih, Ding!").to_string(), 0.0));
            } else {
                let dapat = self.dunia.jual(jual[n], 1);
                self.pesan = Some((format!("{} laku {}", jual[n].nama(), tampilan::rupiah(dapat)), 0.0));
            }
        } else if !*beli && !jual.is_empty() && c.ketuk(k.semua) {
            let dapat = jual.iter().map(|&b| self.dunia.jual(b, u32::MAX)).sum();
            self.pesan = Some((format!("Semua laku {}", tampilan::rupiah(dapat)), 0.0));
        } else if c.ketuk(k.tutup) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::E) {
            self.layar = Layar::Main;
            self.simpan();
        }
    }

    /// Tombol main bareng dan sapaan. True kalau ada yang ditekan.
    fn tombol_bareng(&mut self) -> bool {
        let c = &mut self.kontrol;
        if c.ketuk(tampilan::tombol_bareng()) || is_key_pressed(KeyCode::M) {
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
                self.bareng.sapa(n);
                self.pilih_sapa = false;
                return true;
            }
        }
        if c.ketuk(tampilan::tombol_sapa()) || is_key_pressed(KeyCode::T) {
            self.pilih_sapa = !self.pilih_sapa;
            return true;
        }
        false
    }

    fn maju_main(&mut self, dt: f32) {
        self.waktu_main += dt;
        if self.dunia.maju(dt) {
            return self.mulai_tidur(true);
        }
        if self.kontrol.ketuk(tampilan::tombol_bakul()) || is_key_pressed(KeyCode::B) {
            self.kontrol.lepas_stik();
            self.layar = Layar::Bakul;
            return;
        }
        if self.tombol_bareng() {
            return;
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
        let (warga, menit, kampung) = (&self.warga, self.dunia.menit, &self.kampung);
        let kini = self.tokoh.posisi;
        self.tokoh.gerak(arah, dt, |p| {
            // Boleh menjauh dari warga, supaya tidak pernah terjebak
            let terhalang = |w: &Warga| {
                let jarak = w.sosok.posisi.distance(p);
                w.ada(menit) && jarak < 0.42 && jarak < w.sosok.posisi.distance(kini)
            };
            kampung.bisa_diinjak(p) && !warga.iter().any(terhalang)
        });
        self.kamera.ikuti(self.tokoh.posisi, dt);
    }

    fn aksi_tersedia(&self) -> Option<Aksi> {
        let p = self.tokoh.posisi;
        if let Some(n) = self.kampung.petak_dekat(p + self.tokoh.hadap * 0.35) {
            return self.dunia.kerja_di(n).map(|k| Aksi::Kebun(n, k));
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
            return Some(Aksi::Tidur);
        }
        self.kampung.tempat_lempar(p, self.tokoh.hadap).map(Aksi::Mancing)
    }

    fn jalankan(&mut self, aksi: Aksi) {
        self.sudah_beraksi = true;
        match aksi {
            Aksi::Tidur => self.mulai_tidur(false),
            Aksi::Belanja => {
                if self.dunia.menit >= JAM_WARUNG_TUTUP * 60.0 {
                    self.pesan = Some(("Warung sudah tutup, buka lagi besok pagi".to_string(), 0.0));
                    return;
                }
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(DEPAN_MEJA - vec2(0.0, 1.0));
                self.layar = Layar::Warung { beli: tampilan::bisa_dijual(&self.dunia).is_empty() };
            }
            Aksi::Bicara(n) => {
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(self.warga[n].sosok.posisi);
                self.warga[n].sosok.menghadap(self.tokoh.posisi);
                let kata = self.warga[n].kata(self.dunia.obrolan[n], &self.nama);
                self.dunia.obrolan[n] += 1;
                self.layar = Layar::Bicara { warga: n, kata, ke: 0, umur: 0.0 };
            }
            Aksi::Mancing(tujuan) => {
                if !self.dunia.pakai_energi(ENERGI_MANCING) {
                    return self.capek();
                }
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(tujuan);
                let ikan = pilih_ikan(self.dunia.malam(), rand::gen_range(0.0, 1.0));
                self.layar = Layar::Mancing(Pancing::lempar(ikan, rand::gen_range(1.6, 5.0)), tujuan);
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
                        self.efek.percik(titik, 6, TANAH);
                        self.efek.melayang(bibit.gambar(), titik - vec2(0.0, 20.0));
                    }
                    Kerja::Siram => {
                        self.efek.percik(titik - vec2(0.0, 14.0), 10, BUIH);
                        self.efek.melayang("gembor", titik - vec2(0.0, 26.0));
                    }
                    Kerja::Panen => {
                        self.efek.percik(titik - vec2(0.0, 12.0), 8, tampilan::DAUN);
                        if let Some((b, _)) = hasil {
                            self.efek.melayang(b.gambar(), titik - vec2(0.0, 28.0));
                            self.pesan = Some((format!("Dapat {HASIL_PANEN} {}", b.nama().to_lowercase()), 0.0));
                        }

                    }
                }
            }
        }
    }

    fn capek(&mut self) {
        self.pesan = Some(("Badan sudah capek. Tidur, atau jajan di warung.".to_string(), 0.0));
    }

    fn mulai_tidur(&mut self, ketiduran: bool) {
        self.kontrol.lepas_stik();
        self.layar = Layar::Tidur { umur: 0.0, ketiduran };
    }

    fn maju_mancing(&mut self, dt: f32) {
        if self.dunia.maju(dt) {
            return self.mulai_tidur(true);
        }
        self.kamera.ikuti(self.tokoh.posisi, dt);
        let Layar::Mancing(pancing, tujuan) = &mut self.layar else { return };
        let air = iso(*tujuan);
        let menunggu = matches!(pancing.tahap, Tahap::Lempar(_) | Tahap::Tunggu { .. });
        let dicolek = matches!(pancing.tahap, Tahap::Tunggu { colek, .. } if colek > 0.0);
        let sedang_lempar = matches!(pancing.tahap, Tahap::Lempar(_));
        let hasil = pancing.maju(dt, self.kontrol.tekan(), self.kontrol.tahan(), rand::gen_range(0.0, 1.0));

        let kecipak = match &pancing.tahap {
            Tahap::Tunggu { .. } if sedang_lempar => 7,
            Tahap::Tunggu { colek, .. } if *colek > 0.0 && !dicolek => 2,
            Tahap::Gigit(_) if menunggu => 12,
            Tahap::Tarik(t) if t.berontak && rand::gen_range(0.0, 1.0) < dt * 14.0 => 3,
            _ => 0,
        };
        self.efek.percik(air, kecipak, BUIH);

        let Some(hasil) = hasil else { return };
        let ikan = pancing.ikan;
        self.layar = Layar::Main;
        let pesan = match hasil {
            Hasil::Dapat => {
                self.efek.percik(air, 16, BUIH);
                let (kecil, besar) = ikan.ukuran;
                // Dikuadratkan supaya ikan besar lebih jarang
                let ukuran = kecil + (besar - kecil) * rand::gen_range(0.0f32, 1.0).powi(2);
                let rekor = self.dunia.catat_ikan(ikan.barang, ukuran);
                self.layar = Layar::Tangkapan { ikan: ikan.barang, ukuran, rekor, umur: 0.0 };
                return;
            }
            Hasil::TerlaluCepat => "Belum digigit, pancingnya terangkat",
            Hasil::TerlaluLambat => "Umpannya habis dimakan",
            Hasil::Putus => "Senarnya putus! Jangan ditahan terus",
            Hasil::Lepas => "Senar kendur, ikannya lepas",
        };
        self.pesan = Some((pesan.to_string(), 0.0));
    }

    pub fn gambar(&mut self, dt: f32) {
        let aksi = matches!(self.layar, Layar::Main).then(|| self.aksi_tersedia()).flatten();
        let di_judul = matches!(self.layar, Layar::Judul { .. } | Layar::BuatTokoh);

        clear_background(tampilan::DAUN);
        self.kampung.gambar_tanah(&self.kamera);
        let dituju = match aksi {
            Some(Aksi::Kebun(n, _)) => Some(n),
            _ => None,
        };
        self.kampung.gambar_petak(&self.kamera, &self.dunia.petak, dituju);
        let menit = if di_judul { 15.0 * 60.0 } else { self.dunia.menit };
        let mut orang: Vec<&Pemain> = self.warga.iter().filter(|w| w.ada(menit)).map(|w| &w.sosok).collect();
        orang.extend(self.bareng.tamu.iter().map(|t| &t.sosok));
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
        self.gambar_ui(aksi);
    }

    fn gambar_ui(&self, aksi: Option<Aksi>) {
        let sentuh = self.kontrol.sentuh;
        match self.layar {
            Layar::Judul { yakin } => return self.ui.judul(self.tulisan_judul(yakin)),
            Layar::BuatTokoh => return self.ui.buat_tokoh(&self.rupa, &self.nama, &self.tokoh, &self.lembar_tokoh),
            _ => {}
        }
        let kepala = |p: Vec2| self.kamera.ke_layar(iso(p) - vec2(0.0, 74.0));
        for t in &self.bareng.tamu {
            self.ui.nama_orang(kepala(t.sosok.posisi), &t.nama, t.sapa);
        }
        if self.bareng.nyala {
            self.ui.nama_orang(kepala(self.tokoh.posisi), &self.nama, self.bareng.sapaku());
        }
        if let Some(Aksi::Bicara(n)) = aksi {
            self.ui.nama_orang(kepala(self.warga[n].sosok.posisi), self.warga[n].nama, None);
        }
        self.ui.status(&self.dunia, &self.atlas, sentuh);
        match &self.layar {
            Layar::Main => {
                self.kontrol.gambar_stik();
                self.ui.tombol_bareng(&self.bareng, self.pilih_sapa, &self.atlas, sentuh);
                if let Some(aksi) = aksi {
                    let (teks, ikon) = aksi.label();
                    self.ui.aksi(teks, ikon, &self.atlas, sentuh);
                    if let Aksi::Kebun(_, Kerja::Tanam) = aksi {
                        self.ui.pilihan_bibit(&self.dunia, &self.atlas, sentuh);
                    }
                }
                self.petunjuk_awal();
            }
            Layar::Mancing(p, _) => match &p.tahap {
                Tahap::Lempar(_) | Tahap::Tunggu { .. } => self.ui.petunjuk("Tunggu pelampungnya tenggelam", 1.0),
                Tahap::Gigit(sisa) => {
                    let kepala = self.kamera.ke_layar(iso(self.tokoh.posisi) - vec2(0.0, 68.0));
                    self.ui.sentak(kepala, WAKTU_SENTAK - sisa);
                }
                Tahap::Tarik(t) => self.ui.tarikan(t),
            },
            _ => {}
        }
        match &self.layar {
            Layar::Bakul => self.ui.bakul(&self.dunia, &self.atlas),
            Layar::Warung { beli } => self.ui.warung(&self.dunia, *beli, &self.atlas),
            Layar::Bicara { warga, kata, ke, umur } => {
                let (w, huruf) = (&self.warga[*warga], (umur * HURUF_PER_DETIK) as usize);
                self.ui.obrolan(w.nama, &kata[*ke], huruf, &w.sosok.potret(), &self.lembar_tokoh);
            }
            Layar::Tangkapan { ikan, ukuran, rekor, umur } => {
                self.ui.tangkapan(*ikan, *ukuran, *rekor, *umur, &self.atlas)
            }
            Layar::Tidur { umur, ketiduran } => {
                let gelap = (umur / 0.6).min((3.0 - umur) / 0.7).clamp(0.0, 1.0);
                let catatan = ketiduran.then_some("Kamu ketiduran di luar, badan kurang segar");
                // Tulisan baru muncul setelah harinya berganti
                self.ui.tidur(gelap.min(if *umur < 0.7 { 0.99 } else { 1.0 }), self.dunia.hari, catatan);
            }
            _ => {}
        }
        if let Some((teks, umur)) = &self.pesan {
            self.ui.pesan(teks, *umur);
        }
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
            self.ui.petunjuk(teks, masuk * (4.0 - jarak).min(1.0));
        } else {
            self.ui.petunjuk("Coba mancing di titian, atau berkebun di samping rumah", (jarak - 4.0).min(1.0));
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
                pelampung = air.lerp(iso(self.tokoh.posisi), t.maju * 0.45);
                if t.berontak {
                    pelampung += vec2((waktu * 17.0).sin() * 7.0, (waktu * 23.0).cos() * 3.0);
                }
                ujung = ujung.lerp(pelampung, 0.1 + t.tegang * 0.16);
                kendur = 16.0 * (1.0 - t.tegang).max(0.0);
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

/// Hanya ada di rakitan tes (`--features uji`): membaca keadaan dan memindahkan tokoh.
#[cfg(feature = "uji")]
pub mod uji {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        static KEADAAN: Cell<i32> = const { Cell::new(0) };
        static PINDAH: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
        static BERI: Cell<u32> = const { Cell::new(0) };
        static UANG: Cell<u32> = const { Cell::new(0) };
        static MENIT: Cell<Option<f32>> = const { Cell::new(None) };
    }

    pub(super) fn terapkan(p: &mut Permainan) {
        if let Some((x, y)) = PINDAH.take() {
            p.tokoh.posisi = vec2(x, y);
            p.kamera.lompat(p.tokoh.posisi);
        }
        if let Some(m) = MENIT.take() {
            p.dunia.menit = m;
        }
        let beri = BERI.take();
        for b in crate::barang::SEMUA.into_iter().filter(|b| beri > 0 && !b.bibit()) {
            p.dunia.tambah(b, beri);
        }
        UANG.set(p.dunia.uang);
        KEADAAN.set(match &p.layar {
            Layar::Judul { .. } => 0,
            Layar::BuatTokoh => 5,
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
                Tahap::Tarik(t) if t.berontak || t.tegang > 0.5 => 14,
                Tahap::Tarik(_) => 13,
            },
        });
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
    pub extern "C" fn uji_uang() -> u32 {
        UANG.get()
    }
    #[no_mangle]
    pub extern "C" fn uji_menit(m: f32) {
        MENIT.set(Some(m));
    }
}
