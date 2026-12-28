//! Tokoh pemain: gerak, tabrakan, dan gambar berlapis.

use crate::peta::Kampung;
use macroquad::prelude::*;

const LAJU: f32 = 3.1; // petak per detik
const SEL: Vec2 = vec2(48.0, 84.0); // ukuran satu pose di lembar gambar
const KAKI: Vec2 = vec2(24.0, 76.0);
const SKALA_LEMBAR: f32 = 3.0;

pub struct Pemain {
    pub posisi: Vec2,
    pub jarak: f32, // total langkah, dalam petak
    jalan: bool,
    hadap_kanan: bool,
    hadap_belakang: bool,
    baju: Color,
    rambut: Color,
}

impl Pemain {
    pub fn baru(posisi: Vec2) -> Self {
        Self {
            posisi,
            jarak: 0.0,
            jalan: false,
            hadap_kanan: false,
            hadap_belakang: false,
            baju: Color::from_hex(0xCF6A42),
            rambut: Color::from_hex(0x5A4238),
        }
    }

    /// `arah` adalah arah di layar dengan panjang 0 sampai 1.
    pub fn gerak(&mut self, arah: Vec2, dt: f32, kampung: &Kampung) {
        self.jalan = false;
        if arah.length() < 0.05 {
            return;
        }
        if arah.x.abs() > 0.1 {
            self.hadap_kanan = arah.x > 0.0;
        }
        if arah.y.abs() > 0.1 {
            self.hadap_belakang = arah.y < 0.0;
        }

        // Layar diputar 45 derajat menjadi arah petak
        let langkah = vec2(arah.x + arah.y, arah.y - arah.x) * std::f32::consts::FRAC_1_SQRT_2 * LAJU * dt;
        let awal = self.posisi;
        // Tiap sumbu dicoba sendiri supaya tokoh menyusuri dinding, bukan macet
        for geser in [vec2(langkah.x, 0.0), vec2(0.0, langkah.y)] {
            if kampung.bisa_diinjak(self.posisi + geser) {
                self.posisi += geser;
            }
        }
        let pindah = (self.posisi - awal).length();
        self.jarak += pindah;
        self.jalan = pindah > langkah.length() * 0.2;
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
        let p = kaki - (KAKI + vec2(0.0, naik)) * z;
        for (baris, warna) in [WHITE, self.baju, self.rambut].into_iter().enumerate() {
            let asal = vec2(kolom, baris as f32) * SEL * SKALA_LEMBAR;
            let ukuran = SEL * SKALA_LEMBAR;
            let param = DrawTextureParams {
                dest_size: Some(SEL * z),
                source: Some(Rect::new(asal.x, asal.y, ukuran.x, ukuran.y)),
                flip_x: self.hadap_kanan,
                ..Default::default()
            };
            draw_texture_ex(lembar, p.x, p.y, warna, param);
        }
    }
}
