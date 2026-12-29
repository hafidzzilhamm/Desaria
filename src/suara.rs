//! Bunyi dan musik. Rekamannya dibuat `seni/suara.py`, pemutarnya di `web/suara.js`.

use crate::web;

#[derive(Clone, Copy)]
pub enum Bunyi {
    Langkah,
    Papan,
    Klik,
    Huruf,
    Lempar,
    Colek,
    Gigit,
    Petik,
    Meleset,
    Dapat,
    Lepas,
    Tanam,
    Siram,
    Panen,
    Koin,
    Palu,
    Gong,
    Tidur,
    Sapa,
    Ayam,
    Itik,
    Goreng,
}

impl Bunyi {
    fn berkas(self) -> &'static str {
        match self {
            Bunyi::Langkah => "langkah",
            Bunyi::Papan => "papan",
            Bunyi::Klik => "klik",
            Bunyi::Huruf => "huruf",
            Bunyi::Lempar => "lempar",
            Bunyi::Colek => "colek",
            Bunyi::Gigit => "gigit",
            Bunyi::Petik => "petik",
            Bunyi::Meleset => "meleset",
            Bunyi::Dapat => "dapat",
            Bunyi::Lepas => "lepas",
            Bunyi::Tanam => "tanam",
            Bunyi::Siram => "siram",
            Bunyi::Panen => "panen",
            Bunyi::Koin => "koin",
            Bunyi::Palu => "palu",
            Bunyi::Gong => "gong",
            Bunyi::Tidur => "tidur",
            Bunyi::Sapa => "sapa",
            Bunyi::Ayam => "ayam",
            Bunyi::Itik => "itik",
            Bunyi::Goreng => "goreng",
        }
    }

    pub fn main(self) {
        self.nada(1.0, 1.0);
    }

    /// `nada` 2 = satu oktaf lebih tinggi. `keras` 0 sampai 1.
    pub fn nada(self, nada: f32, keras: f32) {
        web::bunyi(self.berkas(), nada, keras);
    }
}

/// Tangga nada pentatonik, naik terus: petikan senar tiap bulatan yang kena.
pub fn tangga(n: usize) -> f32 {
    const SEMITON: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
    2f32.powf(SEMITON[n % 5] / 12.0 + (n / 5) as f32)
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn semua_rekaman_ada() {
        use Bunyi::*;
        for b in [
            Langkah, Papan, Klik, Huruf, Lempar, Colek, Gigit, Petik, Meleset, Dapat, Lepas, Tanam, Siram, Panen, Koin,
            Palu, Gong, Tidur, Sapa, Ayam, Itik, Goreng,
        ] {
            let berkas = format!("web/suara/{}.wav", b.berkas());
            assert!(std::path::Path::new(&berkas).exists(), "{berkas} belum ada, jalankan seni/suara.py");
            assert!(include_str!("../web/suara.js").contains(&format!("'{}'", b.berkas())), "{berkas} tidak dimuat suara.js");
        }
    }

    #[test]
    fn tangga_naik() {
        assert!((0..9).all(|n| tangga(n + 1) > tangga(n)) && tangga(5) == 2.0);
    }
}
