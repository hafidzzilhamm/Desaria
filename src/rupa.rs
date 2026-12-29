//! Pilihan tampilan tokoh dan cara menyusunnya dari lapisan di `aset/orang.png`.

use crate::bahasa::alih;
use macroquad::prelude::Color;
use nanoserde::{DeJson, SerJson};

/// Badan, baju, rambut: nomor lapisan di lembar gambar dan warnanya.
pub type Lapisan = [(usize, Color); 3];

pub const WARNA_RAMBUT: [u32; 4] = [0x453634, 0x6B4A38, 0x99583A, 0xB98A4C];
pub const WARNA_KAIN: [u32; 5] = [0xCF6A42, 0xEDB24A, 0x5E9A92, 0x93AD58, 0xF7EEDB];
const KERUDUNG: u8 = 3;
/// Baju terakhir, sasirangan, baru bisa dipilih setelah didapat dari Haji Darman.
pub const JUMLAH_BAJU: u8 = 5;

#[derive(Clone, Copy, PartialEq, Debug, Default, SerJson, DeJson)]
pub struct Rupa {
    pub cewek: bool,
    pub rambut: u8,
    pub warna_rambut: u8,
    pub baju: u8,
    pub warna_baju: u8,
}

impl Rupa {
    pub fn nama_rambut(&self) -> &'static str {
        let nama = if self.cewek {
            ["Pendek", "Kuncir", "Panjang", "Kerudung"]
        } else {
            ["Pendek", "Belah tengah", "Ikal", "Cepak"]
        };
        alih(nama[self.rambut as usize])
    }

    pub fn nama_baju(&self) -> &'static str {
        alih(
            ["Kaus", "Kaus garis", "Kemeja", if self.cewek { "Baju kurung" } else { "Koko" }, "Sasirangan"]
                [self.baju as usize],
        )
    }

    /// Kerudung memakai warna kain, bukan warna rambut.
    pub fn pilihan_warna_rambut(&self) -> [u32; 4] {
        if self.cewek && self.rambut == KERUDUNG {
            [WARNA_KAIN[0], WARNA_KAIN[1], WARNA_KAIN[2], WARNA_KAIN[4]]
        } else {
            WARNA_RAMBUT
        }
    }

    pub fn lapisan(&self) -> Lapisan {
        let baju = [4, 5, 6, if self.cewek { 8 } else { 7 }, 18][self.baju as usize];
        let rambut = if self.cewek { 13 } else { 9 } + self.rambut as usize;
        [
            (self.cewek as usize, Color::from_hex(0xFFFFFF)),
            (baju, Color::from_hex(WARNA_KAIN[self.warna_baju as usize])),
            (rambut, Color::from_hex(self.pilihan_warna_rambut()[self.warna_rambut as usize])),
        ]
    }

    /// Data dari simpanan atau pemain lain bisa rusak, jadi dipaskan ke batasnya.
    pub fn rapikan(mut self) -> Self {
        self.rambut %= 4;
        self.warna_rambut %= WARNA_RAMBUT.len() as u8;
        self.baju %= JUMLAH_BAJU;
        self.warna_baju %= WARNA_KAIN.len() as u8;
        self
    }

    pub fn ke_angka(self) -> Vec<u8> {
        vec![self.cewek as u8, self.rambut, self.warna_rambut, self.baju, self.warna_baju]
    }
    pub fn dari_angka(a: &[u8]) -> Self {
        let ambil = |i| a.get(i).copied().unwrap_or(0);
        Self {
            cewek: ambil(0) == 1,
            rambut: ambil(1),
            warna_rambut: ambil(2),
            baju: ambil(3),
            warna_baju: ambil(4),
        }
        .rapikan()
    }
}

/// Nama hanya huruf, angka, spasi, dan tanda hubung. Paling panjang 12 huruf.
pub fn rapikan_nama(nama: &str) -> String {
    let bersih: String = nama
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '\''))
        .take(12)
        .collect();
    bersih.trim().to_string()
}
