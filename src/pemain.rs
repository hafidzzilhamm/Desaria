//! Tokoh pemain: gerak, tabrakan, dan gambar berlapis.

use crate::gambar::Atlas;
use crate::jukung::Jukung;
use crate::rupa::Lapisan;
use macroquad::prelude::*;

const LAJU: f32 = 3.1; // petak per detik
const SEL: Vec2 = vec2(48.0, 84.0); // ukuran satu pose di lembar gambar
const KAKI: Vec2 = vec2(24.0, 76.0);
const SKALA_LEMBAR: f32 = 3.0;
const BARIS: usize = 9; // lapisan per blok kolom, sama dengan seni/orang.js

#[derive(Clone)]
pub struct Pemain {
    pub posisi: Vec2,
    pub jarak: f32, // total langkah, dalam petak
    pub hadap: Vec2, // arah di petak, panjang 1
    kerja: f32,     // sisa waktu membungkuk, 1 sampai 0
    pub jalan: bool,
    hadap_kanan: bool,
    hadap_belakang: bool,
    pub lapisan: Lapisan,
    pub jukung: Option<Jukung>, // kalau sedang di atas jukung
}

impl Pemain {
    pub fn baru(posisi: Vec2, lapisan: Lapisan) -> Self {
        Self {
            posisi,
            jarak: 0.0,
            hadap: vec2(0.0, 1.0),
            kerja: 0.0,
            jalan: false,
            hadap_kanan: false,
            hadap_belakang: false,
            lapisan,
            jukung: None,
        }
    }

    /// `arah` adalah arah di layar dengan panjang 0 sampai 1.
    pub fn gerak(&mut self, arah: Vec2, dt: f32, boleh: impl Fn(Vec2) -> bool) {
        self.jalan = false;
        self.kerja = (self.kerja - dt / 0.28).max(0.0);
        if arah.length() < 0.05 || self.kerja > 0.0 {
            return;
        }
        let langkah = self.hadapkan(arah) * LAJU * dt;
        self.hadap = langkah.normalize_or_zero();
        let awal = self.posisi;
        // Tiap sumbu dicoba sendiri supaya tokoh menyusuri dinding, bukan macet
        for geser in [vec2(langkah.x, 0.0), vec2(0.0, langkah.y)] {
            if boleh(self.posisi + geser) {
                self.posisi += geser;
            }
        }
        let pindah = (self.posisi - awal).length();
        self.jarak += pindah;
        self.jalan = pindah > langkah.length() * 0.2;
    }

    /// Menoleh ke arah di layar. Menghasilkan arahnya di petak, yang terputar 45 derajat.
    pub fn hadapkan(&mut self, arah: Vec2) -> Vec2 {
        if arah.length() < 0.05 {
            return Vec2::ZERO;
        }
        if arah.x.abs() > 0.1 {
            self.hadap_kanan = arah.x > 0.0;
        }
        if arah.y.abs() > 0.1 {
            self.hadap_belakang = arah.y < 0.0;
        }
        vec2(arah.x + arah.y, arah.y - arah.x) * std::f32::consts::FRAC_1_SQRT_2
    }

    pub fn kanan(&self) -> bool {
        self.hadap_kanan
    }
    pub fn atur_arah(&mut self, kanan: bool, belakang: bool) {
        self.hadap_kanan = kanan;
        self.hadap_belakang = belakang;
    }
    /// Salinan yang menghadap depan, untuk potret di kotak obrolan.
    pub fn potret(&self) -> Self {
        let mut p = self.clone();
        p.atur_arah(false, false);
        p
    }
    pub fn tanda_arah(&self) -> u8 {
        self.hadap_kanan as u8 | (self.hadap_belakang as u8) << 1 | (self.jalan as u8) << 2
    }

    /// Untuk pemain lain: bergeser halus ke posisi terakhir yang dikabarkan.
    pub fn menuju(&mut self, tujuan: Vec2, dt: f32) {
        let awal = self.posisi;
        self.posisi += (tujuan - awal) * (1.0 - (-9.0 * dt).exp());
        self.jarak += (self.posisi - awal).length();
    }

    /// Berapa kali telapak kaki sudah menapak, sesuai gambar langkahnya.
    pub fn tapak(&self) -> u32 {
        (self.jarak * 3.4 / 2.0) as u32
    }

    /// Membungkuk sebentar untuk mengerjakan kebun.
    pub fn bungkuk(&mut self) {
        self.kerja = 1.0;
        self.jalan = false;
    }

    /// Berhenti dan menghadap satu titik di peta.
    pub fn menghadap(&mut self, tujuan: Vec2) {
        let d = crate::peta::iso(tujuan) - crate::peta::iso(self.posisi);
        self.hadap = (tujuan - self.posisi).normalize_or_zero();
        self.hadap_kanan = d.x > 0.0;
        self.hadap_belakang = d.y < 0.0;
        self.jalan = false;
    }

    /// Letak tangan, dalam satuan gambar.
    pub fn tangan(&self) -> Vec2 {
        let tinggi = if self.jukung.is_some() { 4.0 } else { 22.0 };
        crate::peta::iso(self.posisi) + vec2(if self.hadap_kanan { 10.0 } else { -10.0 }, -tinggi)
    }
    /// Sedikit di atas kepala, dalam satuan gambar.
    pub fn atas_kepala(&self) -> Vec2 {
        crate::peta::iso(self.posisi) - vec2(0.0, if self.jukung.is_some() { 54.0 } else { 74.0 })
    }

    /// Badan yang duduk di jukung: `tinggi` satuan pertama dari puncak pose, 56 sampai pinggang.
    /// `bawah` adalah tepi bawah potongannya.
    pub fn gambar_separuh(&self, lembar: &Texture2D, bawah: Vec2, z: f32, tinggi: f32) {
        let kolom = if self.hadap_belakang { 3 } else { 0 };
        for (nomor, warna) in self.lapisan {
            let asal = vec2((nomor / BARIS * 6 + kolom) as f32, (nomor % BARIS) as f32) * SEL * SKALA_LEMBAR;
            let param = DrawTextureParams {
                dest_size: Some(vec2(SEL.x, tinggi) * z),
                source: Some(Rect::new(asal.x, asal.y, SEL.x * SKALA_LEMBAR, tinggi * SKALA_LEMBAR)),
                flip_x: self.hadap_kanan,
                ..Default::default()
            };
            draw_texture_ex(lembar, bawah.x - KAKI.x * z, bawah.y - tinggi * z, warna, param);
        }
    }

    /// Di kampung, berdiri atau di atas jukungnya.
    pub fn gambar_di_kampung(&self, lembar: &Texture2D, atlas: &Atlas, titik: Vec2, z: f32) {
        match self.jukung {
            Some(j) => self.gambar_di_jukung(j, lembar, atlas, titik, z),
            None => self.gambar(lembar, titik, z),
        }
    }

    pub fn gambar(&self, lembar: &Texture2D, kaki: Vec2, z: f32) {
        let langkah = self.jarak * 3.4;
        let pose = if self.jalan { [1.0, 0.0, 2.0, 0.0][langkah as usize % 4] } else { 0.0 };
        let kolom = pose + if self.hadap_belakang { 3.0 } else { 0.0 };
        let naik = if self.jalan {
            (langkah * std::f32::consts::FRAC_PI_2).cos().abs() * -1.6 + 1.6
        } else {
            (get_time() as f32 * 2.2).sin() * 0.35
        };

        draw_ellipse(kaki.x, kaki.y, 13.0 * z, 5.5 * z, 0.0, Color::new(0.18, 0.31, 0.31, 0.38));
        // Badan memendek dan melebar sedikit saat membungkuk, kaki tetap di tempat
        let tekuk = (self.kerja * std::f32::consts::PI).sin();
        let regang = vec2(1.0 + 0.06 * tekuk, 1.0 - 0.13 * tekuk);
        let p = kaki - (KAKI * regang + vec2(0.0, naik)) * z;
        for (nomor, warna) in self.lapisan {
            let blok = (nomor / BARIS * 6) as f32;
            let asal = vec2(kolom + blok, (nomor % BARIS) as f32) * SEL * SKALA_LEMBAR;
            let ukuran = SEL * SKALA_LEMBAR;
            let param = DrawTextureParams {
                dest_size: Some(SEL * regang * z),
                source: Some(Rect::new(asal.x, asal.y, ukuran.x, ukuran.y)),
                flip_x: self.hadap_kanan,
                ..Default::default()
            };
            draw_texture_ex(lembar, p.x, p.y, warna, param);
        }
    }
}
