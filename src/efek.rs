//! Percikan kecil dan barang yang melayang naik. Hanya hiasan.

use crate::gambar::Atlas;
use crate::peta::Kamera;
use macroquad::prelude::*;

struct Percik {
    posisi: Vec2,
    laju: Vec2,
    sisa: f32,
    besar: f32,
    warna: Color,
}

struct Melayang {
    gambar: &'static str,
    posisi: Vec2,
    umur: f32,
}

#[derive(Default)]
pub struct Efek {
    percik: Vec<Percik>,
    melayang: Vec<Melayang>,
}

impl Efek {
    /// Percikan ke atas dari satu titik (satuan gambar).
    pub fn percik(&mut self, posisi: Vec2, jumlah: usize, warna: Color) {
        for _ in 0..jumlah {
            self.percik.push(Percik {
                posisi: posisi + vec2(rand::gen_range(-6.0, 6.0), rand::gen_range(-3.0, 3.0)),
                laju: vec2(rand::gen_range(-38.0, 38.0), rand::gen_range(-95.0, -35.0)),
                sisa: rand::gen_range(0.3, 0.6),
                besar: rand::gen_range(1.4, 3.0),
                warna,
            });
        }
    }

    pub fn melayang(&mut self, gambar: &'static str, posisi: Vec2) {
        self.melayang.push(Melayang { gambar, posisi, umur: 0.0 });
    }

    pub fn maju(&mut self, dt: f32) {
        for p in &mut self.percik {
            p.laju.y += 260.0 * dt;
            p.posisi += p.laju * dt;
            p.sisa -= dt;
        }
        self.percik.retain(|p| p.sisa > 0.0);
        for m in &mut self.melayang {
            m.umur += dt;
        }
        self.melayang.retain(|m| m.umur < 1.1);
    }

    pub fn gambar(&self, kamera: &Kamera, atlas: &Atlas) {
        let z = kamera.zoom();
        for p in &self.percik {
            let q = kamera.ke_layar(p.posisi);
            draw_circle(q.x, q.y, p.besar * z, p.warna);
        }
        for m in &self.melayang {
            let naik = 1.0 - (1.0 - (m.umur / 0.5).min(1.0)).powi(3);
            let q = kamera.ke_layar(m.posisi - vec2(0.0, 30.0 * naik));
            let alfa = ((1.1 - m.umur) / 0.3).min(1.0);
            atlas.gambar(m.gambar, q, z * lenting(m.umur / 0.3), Color::new(1.0, 1.0, 1.0, alfa));
        }
    }
}

/// Dari 0 ke 1 dengan sedikit kelebihan di ujungnya.
pub fn lenting(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * u * u * u + 1.7 * u * u
}
