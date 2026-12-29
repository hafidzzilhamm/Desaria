//! Pengaturan pemain: keras suara, minimap, dan bahasa. Disimpan terpisah dari permainan.

use crate::bahasa;
use crate::web::{self, Ambil};
use nanoserde::{DeJson, SerJson};

pub const PENUH: u8 = 10;

#[derive(SerJson, DeJson, Clone, Copy, PartialEq, Debug)]
pub struct Setelan {
    #[nserde(default = "10")]
    pub musik: u8,
    #[nserde(default = "10")]
    pub efek: u8,
    #[nserde(default = "10")]
    pub alam: u8,
    #[nserde(default = "true")]
    pub peta: bool,
    #[nserde(default)]
    pub inggris: bool,
}

impl Setelan {
    pub fn muat() -> Self {
        let mut s = Self::baca(&web::ambil(Ambil::Setelan).unwrap_or_default());
        for n in 0..3 {
            *s.keras(n) = (*s.keras(n)).min(PENUH);
        }
        s.terapkan();
        s
    }

    fn baca(teks: &str) -> Self {
        Self::deserialize_json(teks).unwrap_or(Self { musik: PENUH, efek: PENUH, alam: PENUH, peta: true, inggris: false })
    }

    /// Urutannya sama dengan baris di papan pengaturan: musik, efek, alam.
    pub fn keras(&mut self, n: usize) -> &mut u8 {
        [&mut self.musik, &mut self.efek, &mut self.alam].into_iter().nth(n).expect("baris pengaturan")
    }

    pub fn terapkan(self) {
        let bagian = |n: u8| n as f32 / PENUH as f32;
        bahasa::atur(self.inggris);
        web::atur_suara(bagian(self.musik), bagian(self.efek), bagian(self.alam));
    }

    pub fn simpan(self) {
        web::simpan_setelan(&self.serialize_json());
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn setelan_kosong_atau_sebagian_tetap_terbaca() {
        let penuh = Setelan::baca("");
        assert_eq!((penuh.musik, penuh.efek, penuh.alam, penuh.peta), (10, 10, 10, true));
        assert_eq!(Setelan::baca(r#"{"musik":0}"#), Setelan { musik: 0, ..penuh });
        let s = Setelan { alam: 3, peta: false, inggris: true, ..penuh };
        assert_eq!(Setelan::baca(&s.serialize_json()), s);
    }
}
