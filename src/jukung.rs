//! Jukung yang bisa didayung: geraknya, gambarnya, dan jukung para pedagang pasar.

use crate::gambar::Atlas;
use crate::pemain::Pemain;
use crate::peta::iso;
use crate::tampilan::ULIN;
use macroquad::prelude::*;
use std::f32::consts::PI;

pub const TAMBATAN: Vec2 = vec2(15.6, 23.2); // tempat jukung Abah, sama dengan seni/peta.js
const MANGKAL: [Vec2; 2] = [vec2(19.4, 25.4), vec2(22.6, 26.6)];
const LAJU: f32 = 3.4; // petak per detik
const PUTAR: f32 = 2.4; // radian per detik
const KAYUH: f32 = 1.8; // radian per petak
pub const ARAH: usize = 8; // gambar tiap 22,5 derajat. Dua ujungnya sama, jadi cukup setengah putaran

#[derive(Clone, Copy)]
pub struct Jukung {
    laju: Vec2,
    pub arah: f32, // sudut haluan di petak, 0 sampai PI
    pub memancing: bool, // dayungnya diletakkan
    dagang: bool,
}

impl Jukung {
    pub fn baru(arah: f32) -> Self {
        Self { laju: Vec2::ZERO, arah, memancing: false, dagang: false }
    }
    /// Nomor gambar yang paling dekat dengan arahnya.
    pub fn nomor(&self) -> usize {
        (self.arah / PI * ARAH as f32).round() as usize % ARAH
    }
    pub fn dari_nomor(n: usize) -> Self {
        Self::baru(n as f32 * PI / ARAH as f32)
    }

    /// Menghasilkan perpindahan yang diinginkan. Jukung meluncur sebentar setelah berhenti dikayuh.
    fn kayuh(&mut self, ingin: Vec2, dt: f32) -> Vec2 {
        self.laju += (ingin * LAJU - self.laju) * (1.0 - (-1.9 * dt).exp());
        self.laju * dt
    }
    /// Haluan berputar pelan ke arah laju, lewat sisi yang lebih dekat.
    fn putar(&self, dt: f32) -> f32 {
        if self.laju.length() < 0.4 {
            return self.arah;
        }
        let beda = (self.laju.to_angle() - self.arah + PI / 2.0).rem_euclid(PI) - PI / 2.0;
        (self.arah + beda.clamp(-PUTAR * dt, PUTAR * dt)).rem_euclid(PI)
    }
}

impl Pemain {
    pub fn naik(&mut self) {
        self.posisi = TAMBATAN;
        self.atur_arah(true, false);
        self.jukung = Some(Jukung::baru(PI / 2.0));
    }
    pub fn turun(&mut self, ke: Vec2) {
        self.jukung = None;
        self.posisi = ke;
    }

    /// `arah` di layar, `boleh` menerima letak dan haluan. True kalau dayungnya baru masuk air.
    pub fn dayung(&mut self, arah: Vec2, dt: f32, boleh: impl Fn(Vec2, f32) -> bool) -> bool {
        let Some(mut j) = self.jukung else { return false };
        let ingin = self.hadapkan(arah);
        if ingin != Vec2::ZERO {
            self.hadap = ingin.normalize();
            j.memancing = false;
        }
        let langkah = j.kayuh(ingin, dt);
        let haluan = j.putar(dt);
        if boleh(self.posisi, haluan) {
            j.arah = haluan;
        }
        let awal = (self.posisi, self.jarak);
        for sumbu in [Vec2::X, Vec2::Y] {
            let ke = self.posisi + langkah * sumbu;
            if boleh(ke, j.arah) {
                self.posisi = ke;
            } else {
                j.laju *= Vec2::ONE - sumbu;
            }
        }
        self.jarak += self.posisi.distance(awal.0);
        self.jalan = ingin != Vec2::ZERO && self.jarak > awal.1;
        self.jukung = Some(j);
        let kayuhan = |jarak: f32| (jarak * KAYUH / (2.0 * PI)) as u32;
        self.jalan && kayuhan(self.jarak) != kayuhan(awal.1)
    }

    pub(crate) fn gambar_di_jukung(&self, j: Jukung, lembar: &Texture2D, atlas: &Atlas, titik: Vec2, z: f32) {
        let titik = titik + vec2(0.0, (get_time() as f32 * 1.4 + self.posisi.x).sin() * 1.3 * z);
        if j.dagang {
            atlas.gambar_cermin("jukungDagang", titik, z, true);
            // Duduk di buritan, di belakang bakul dagangannya
            return self.gambar_separuh(lembar, titik + iso(vec2(-1.0, 0.0)) * z + vec2(0.0, 2.0 * z), z, 58.0);
        }
        let (n, cermin) = [(4, true), (3, true), (2, false), (3, false), (4, false), (5, false), (6, false), (5, true)][j.nomor()];
        atlas.gambar_cermin(&format!("jukungBawah{n}"), titik, z, cermin);
        self.gambar_separuh(lembar, titik + vec2(0.0, 10.0 * z), z, 64.0);
        atlas.gambar_cermin(&format!("jukungAtas{n}"), titik, z, cermin);
        if !j.memancing {
            self.gambar_dayung(j, titik, z);
        }
    }

    fn gambar_dayung(&self, j: Jukung, titik: Vec2, z: f32) {
        let haluan = Vec2::from_angle(j.arah);
        // Dayungnya di sisi yang menghadap penonton
        let samping = haluan.perp();
        let layar = iso(samping);
        let balik = if layar.y.abs() > 8.0 { layar.y < 0.0 } else { (layar.x > 0.0) != self.kanan() };
        let samping = if balik { -samping } else { samping };
        let fase = self.jarak * KAYUH;
        let ayun = fase.cos() * 0.5 * if self.hadap.dot(haluan) < 0.0 { -1.0 } else { 1.0 };
        let angkat = (-fase.sin()).max(0.0) * 9.0;
        let bilah = titik + (iso(samping * 0.62 + haluan * ayun) + vec2(0.0, 5.0 - angkat)) * z;
        let gagang = titik + (iso(samping * 0.1 - haluan * ayun * 0.3) - vec2(0.0, 24.0)) * z;
        let leher = bilah.lerp(gagang, 0.34);
        let garis = |a: Vec2, b: Vec2, tebal: f32, warna| draw_line(a.x, a.y, b.x, b.y, tebal * z, warna);
        let kayu = Color::from_hex(0xC2A05E);
        garis(gagang, bilah, 4.6, ULIN);
        garis(leher, bilah, 8.4, ULIN);
        garis(gagang, bilah, 2.2, kayu);
        garis(leher.lerp(bilah, 0.06), leher.lerp(bilah, 0.94), 5.6, kayu);
    }
}

/// Dua pedagang pasar terapung.
pub fn pedagang() -> [Pemain; 2] {
    let c = Color::from_hex;
    let duduk = |n: usize, lapisan| {
        let mut p = Pemain::baru(MANGKAL[n], lapisan);
        p.jukung = Some(Jukung { dagang: true, ..Jukung::baru(0.0) });
        p.atur_arah(n == 0, false);
        p
    };
    [duduk(0, [(1, WHITE), (8, c(0xB5532F)), (16, c(0xF4E6C8))]), duduk(1, [(1, WHITE), (6, c(0xE3A32B)), (14, c(0x453634))])]
}
/// Menaruh pedagang `geser` petak ke hilir dari tempat mangkalnya.
pub fn atur_pedagang(orang: &mut [Pemain; 2], geser: f32) {
    for (p, m) in orang.iter_mut().zip(MANGKAL) {
        p.posisi = m + vec2(geser, 0.0);
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    fn dayung(p: &mut Pemain, arah: Vec2, detik: f32) {
        for _ in 0..(detik * 60.0) as usize {
            p.dayung(arah, 1.0 / 60.0, |q, _| q.y < 27.0);
        }
    }

    #[test]
    fn jukung_meluncur_dan_berputar() {
        let mut p = Pemain::baru(vec2(14.6, 23.2), [(0, WHITE); 3]);
        p.naik();
        assert_eq!((p.posisi, p.jukung.unwrap().nomor()), (TAMBATAN, 4));
        // Kanan bawah di layar = sumbu x di petak
        dayung(&mut p, vec2(1.0, 1.0).normalize(), 2.0);
        assert!(p.posisi.x > 18.0 && (p.posisi.y - 23.2).abs() < 0.01 && p.jukung.unwrap().nomor() == 0);
        let x = p.posisi.x;
        dayung(&mut p, Vec2::ZERO, 3.0);
        assert!((0.5..3.0).contains(&(p.posisi.x - x)), "meluncur {}", p.posisi.x - x);
        dayung(&mut p, vec2(-1.0, 1.0).normalize(), 4.0);
        assert!(p.posisi.y < 27.0 && p.posisi.y > 26.8, "berhenti di batas air");
        assert_eq!(p.jukung.unwrap().nomor(), 4);
        for n in 0..ARAH {
            assert_eq!(Jukung::dari_nomor(n).nomor(), n);
        }
    }
}
