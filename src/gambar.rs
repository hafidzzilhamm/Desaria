//! Atlas: satu gambar besar berisi semua benda, dipanggil dengan nama.

use macroquad::prelude::*;
use std::collections::HashMap;

pub fn tekstur(isi: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(isi, Some(ImageFormat::Png));
    t.set_filter(FilterMode::Linear);
    t
}

/// Baris "nama angka angka ..." menjadi nama dan N angka.
pub fn pecah<const N: usize>(baris: &str) -> (&str, [f32; N]) {
    let mut kata = baris.split_whitespace();
    let nama = kata.next().expect("baris data kosong");
    let mut angka = [0.0; N];
    for a in &mut angka {
        *a = kata.next().and_then(|k| k.parse().ok()).expect("angka di data kurang");
    }
    (nama, angka)
}

#[derive(Clone, Copy)]
pub struct Potongan {
    asal: Rect,
    pub ukuran: Vec2,  // satuan gambar
    pub jangkar: Vec2, // titik yang menempel di tanah
}

pub struct Atlas {
    tekstur: Texture2D,
    isi: HashMap<&'static str, Potongan>,
}

impl Atlas {
    pub fn muat() -> Self {
        let isi = include_str!("../aset/benda.txt").lines().map(|baris| {
            let (nama, [x, y, l, t, ax, ay]) = pecah(baris);
            // Atlas digambar 2x lebih besar dari satuan gambar
            let p = Potongan {
                asal: Rect::new(x, y, l, t),
                ukuran: vec2(l, t) / 2.0,
                jangkar: vec2(ax, ay) / 2.0,
            };
            (nama, p)
        });
        Self {
            tekstur: tekstur(include_bytes!("../aset/benda.png")),
            isi: isi.collect(),
        }
    }

    pub fn cari(&self, nama: &str) -> Potongan {
        self.isi[nama]
    }

    /// `posisi` di layar adalah tempat jangkar.
    pub fn gambar(&self, nama: &str, posisi: Vec2, skala: f32, warna: Color) {
        self.gambar_potongan(&self.cari(nama), posisi, skala, warna);
    }

    pub fn gambar_potongan(&self, p: &Potongan, posisi: Vec2, skala: f32, warna: Color) {
        self.lukis(p, posisi, skala, warna, false);
    }

    /// Dibalik kiri ke kanan kalau `cermin`.
    pub fn gambar_cermin(&self, nama: &str, posisi: Vec2, skala: f32, cermin: bool) {
        self.lukis(&self.cari(nama), posisi, skala, WHITE, cermin);
    }

    fn lukis(&self, p: &Potongan, posisi: Vec2, skala: f32, warna: Color, cermin: bool) {
        let jangkar = if cermin { vec2(p.ukuran.x - p.jangkar.x, p.jangkar.y) } else { p.jangkar };
        let sudut = posisi - jangkar * skala;
        let param = DrawTextureParams {
            dest_size: Some(p.ukuran * skala),
            source: Some(p.asal),
            flip_x: cermin,
            ..Default::default()
        };
        draw_texture_ex(&self.tekstur, sudut.x, sudut.y, warna, param);
    }
}
