//! Memasak di rumah Abah: resep, khasiatnya kalau dimakan, dan mengangkat wajan di waktu yang pas.

use crate::barang::Barang::{self, *};
use crate::dunia::{Dunia, Khasiat};

const LAMA_MASAK: f32 = 5.0; // detik sampai gosong
pub const LEBAR_PAS: f32 = 0.24; // bagian hijau, dari seluruh batangnya

pub struct Resep {
    pub hasil: Barang,
    pub bahan: &'static [(Barang, u32)],
    pub energi: f32,
    pub khasiat: Khasiat,
    pub menit: u32, // lama khasiatnya
}

pub static RESEP: [Resep; 6] = [
    Resep { hasil: JagungBakar, bahan: &[(Jagung, 2)], energi: 15.0, khasiat: Khasiat::CepatJalan, menit: 2 },
    Resep { hasil: SeluangGoreng, bahan: &[(Seluang, 4)], energi: 20.0, khasiat: Khasiat::CepatGigit, menit: 2 },
    Resep { hasil: TelurDadar, bahan: &[(TelurAyam, 2), (Cabai, 1)], energi: 25.0, khasiat: Khasiat::PanenLebih, menit: 2 },
    Resep { hasil: TelurAsin, bahan: &[(TelurItik, 3)], energi: 25.0, khasiat: Khasiat::IkanBesar, menit: 2 },
    Resep { hasil: PapuyuBaubar, bahan: &[(Papuyu, 2), (Cabai, 1)], energi: 40.0, khasiat: Khasiat::PanenLebih, menit: 4 },
    Resep { hasil: GanganHaruan, bahan: &[(Haruan, 1), (Terong, 2)], energi: 60.0, khasiat: Khasiat::IkanBesar, menit: 4 },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Matang {
    Mentah,
    Pas,
    Gosong,
}

impl Matang {
    pub fn piring(self) -> u32 {
        if self == Matang::Pas { 2 } else { 1 }
    }
}

/// Wajan yang sedang di atas api.
pub struct Wajan {
    pub resep: usize,
    pub hijau: f32, // awal bagian hijau
    pub jarum: f32, // 0 baru ditaruh, 1 gosong
    pub hasil: Option<Matang>,
    pub umur: f32, // detik sejak ditaruh, lalu sejak diangkat
}

impl Wajan {
    /// `acak` 0 sampai 1.
    pub fn baru(resep: usize, acak: f32) -> Self {
        Self { resep, hijau: 0.48 + 0.24 * acak, jarum: 0.0, hasil: None, umur: 0.0 }
    }

    /// Menghasilkan kematangannya sekali saja, waktu wajannya diangkat atau gosong sendiri.
    pub fn maju(&mut self, dt: f32, diangkat: bool) -> Option<Matang> {
        self.umur += dt;
        if self.hasil.is_some() {
            return None;
        }
        self.jarum = (self.jarum + dt / LAMA_MASAK).min(1.0);
        let diangkat = diangkat && self.umur > 0.4; // ketukan yang memilih resepnya jangan ikut terhitung
        if !diangkat && self.jarum < 1.0 {
            return None;
        }
        self.umur = 0.0;
        self.hasil = Some(match self.jarum - self.hijau {
            n if n < 0.0 => Matang::Mentah,
            n if n <= LEBAR_PAS => Matang::Pas,
            _ => Matang::Gosong,
        });
        self.hasil
    }
}

impl Barang {
    pub fn resep(self) -> Option<&'static Resep> {
        RESEP.iter().find(|r| r.hasil == self)
    }
}

impl Dunia {
    pub fn bisa_masak(&self, r: &Resep) -> bool {
        self.lengkap(r.bahan)
    }

    /// Bahannya baru dipakai waktu wajannya diangkat, jadi tidak hilang kalau gamenya ditutup.
    pub fn masak(&mut self, r: &Resep, matang: Matang) {
        if self.bisa_masak(r) {
            self.serahkan(r.bahan);
            self.tambah(r.hasil, matang.piring());
        }
    }

    pub fn makan(&mut self, b: Barang) -> Result<&'static Resep, &'static str> {
        let r = b.resep().filter(|_| self.punya(b) > 0).ok_or("Bukan makanan")?;
        self.isi_perut(r.energi, r.khasiat, r.menit as f32 * 60.0)?;
        self.serahkan(&[(b, 1)]);
        Ok(r)
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    fn nilai(bahan: &[(Barang, u32)]) -> u32 {
        bahan.iter().map(|&(b, n)| b.harga() * n).sum()
    }

    /// Dua piring untung, satu piring rugi sedikit. Yang pas lebih mahal daripada menjual bahannya.
    #[test]
    fn masak_yang_pas_menguntungkan() {
        for r in &RESEP {
            let (bahan, piring) = (nilai(r.bahan), r.hasil.harga());
            assert!(piring * 2 * 10 >= bahan * 14, "{:?} kurang untung", r.hasil);
            assert!(piring * 10 >= bahan * 7 && piring < bahan, "{:?} satu piring", r.hasil);
            assert!(r.hasil.resep().is_some() && !r.hasil.bekal());
        }
    }

    #[test]
    fn mengangkat_wajan() {
        let angkat = |kapan: f32| {
            let mut w = Wajan::baru(0, 0.5);
            loop {
                if let Some(m) = w.maju(0.01, w.jarum >= kapan) {
                    return m;
                }
            }
        };
        assert_eq!([0.0, 0.5, 0.62, 0.82, 0.9, 2.0].map(angkat), {
            use Matang::*;
            [Mentah, Mentah, Pas, Pas, Gosong, Gosong]
        });
        for acak in [0.0, 1.0] {
            let w = Wajan::baru(0, acak);
            assert!(w.hijau > 0.4 && w.hijau + LEBAR_PAS < 0.97);
        }
        const { assert!(LEBAR_PAS * LAMA_MASAK > 1.0, "waktunya harus lebih dari sedetik") };
    }

    #[test]
    fn dari_bahan_sampai_dimakan() {
        let mut d = Dunia::baru();
        let r = TelurDadar.resep().unwrap();
        d.tambah(TelurAyam, 5);
        assert!(!d.bisa_masak(r), "cabainya belum ada");
        d.masak(r, Matang::Pas);
        assert_eq!((d.punya(TelurDadar), d.punya(TelurAyam)), (0, 5));
        d.tambah(Cabai, 2);
        d.masak(r, Matang::Pas);
        d.masak(r, Matang::Gosong);
        assert_eq!((d.punya(TelurDadar), d.punya(TelurAyam), d.punya(Cabai)), (3, 1, 0));
        d.energi = 50.0;
        assert!(d.makan(TelurDadar).is_ok());
        assert_eq!((d.energi, d.khasiat(Khasiat::PanenLebih), d.punya(TelurDadar)), (75.0, 1.0, 2));
        d.energi = 100.0;
        assert!(d.makan(TelurDadar).is_err() && d.punya(TelurDadar) == 2, "masih kenyang, jangan terbuang");
        d.maju(119.0);
        assert!(d.khasiat(Khasiat::PanenLebih) > 0.0);
        d.maju(2.0);
        assert_eq!(d.khasiat(Khasiat::PanenLebih), 0.0);
        assert!(d.makan(Jagung).is_err() && d.makan(GanganHaruan).is_err());
    }

    #[test]
    fn jajan_tidak_memendekkan_khasiat_masakan() {
        let mut d = Dunia::baru();
        d.tambah(JagungBakar, 1);
        d.makan(JagungBakar).unwrap();
        d.maju(10.0);
        d.energi = 10.0;
        d.beli(&crate::dunia::DAGANGAN[4]).unwrap(); // es teh, semenit
        d.maju(100.0);
        assert!(d.khasiat(Khasiat::CepatJalan) > 0.0);
    }
}
