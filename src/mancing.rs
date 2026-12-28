//! Memancing: lempar, tunggu, sentak waktu digigit, lalu tarik.
//! Tahan untuk menarik. Kalau ikan berontak, lepas dulu supaya senar tidak putus.

use crate::barang::Ikan;

const WAKTU_SENTAK: f32 = 0.95;
const BATAS_KENDUR: f32 = 2.6;

pub struct Tarikan {
    pub tegang: f32, // 1 = senar putus
    pub maju: f32,   // 1 = ikan terangkat
    pub berontak: bool,
    ganti: f32, // sisa waktu sampai ikan berubah sikap
    kendur: f32,
}

pub enum Tahap {
    Lempar(f32),
    Tunggu(f32),
    Gigit(f32),
    Tarik(Tarikan),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Hasil {
    Dapat,
    TerlaluCepat,
    TerlaluLambat,
    Putus,
    Lepas,
}

pub struct Pancing {
    pub ikan: &'static Ikan,
    pub tahap: Tahap,
    tunggu: f32,
}

impl Pancing {
    pub fn lempar(ikan: &'static Ikan, tunggu: f32) -> Self {
        Self { ikan, tahap: Tahap::Lempar(0.0), tunggu }
    }

    /// `tekan` = baru ditekan, `tahan` = sedang ditahan, `acak` antara 0 dan 1.
    pub fn maju(&mut self, dt: f32, tekan: bool, tahan: bool, acak: f32) -> Option<Hasil> {
        match &mut self.tahap {
            Tahap::Lempar(t) => {
                *t += dt / 0.45;
                if *t >= 1.0 {
                    self.tahap = Tahap::Tunggu(self.tunggu);
                }
            }
            Tahap::Tunggu(sisa) => {
                if tekan {
                    return Some(Hasil::TerlaluCepat);
                }
                *sisa -= dt;
                if *sisa <= 0.0 {
                    self.tahap = Tahap::Gigit(WAKTU_SENTAK);
                }
            }
            Tahap::Gigit(sisa) => {
                *sisa -= dt;
                if tekan {
                    self.tahap = Tahap::Tarik(Tarikan {
                        tegang: 0.35,
                        maju: 0.1,
                        berontak: false,
                        ganti: 1.2,
                        kendur: 0.0,
                    });
                } else if *sisa <= 0.0 {
                    return Some(Hasil::TerlaluLambat);
                }
            }
            Tahap::Tarik(t) => return t.maju(dt, tahan, acak, self.ikan.kuat),
        }
        None
    }
}

impl Tarikan {
    fn maju(&mut self, dt: f32, tahan: bool, acak: f32, kuat: f32) -> Option<Hasil> {
        self.ganti -= dt;
        if self.ganti <= 0.0 {
            self.berontak = !self.berontak && kuat > 0.0;
            self.ganti = if self.berontak {
                0.45 + acak * 0.4 + kuat * 0.4
            } else {
                1.0 + acak * 1.5
            };
        }
        let laju_tegang = match (tahan, self.berontak) {
            (true, false) => 0.42,
            (true, true) => 0.9 + kuat * 0.9,
            (false, false) => -0.75,
            (false, true) => -0.35,
        };
        self.tegang = (self.tegang + laju_tegang * dt).max(0.0);
        let laju_maju = if tahan { 0.42 - kuat * 0.2 } else { -0.05 };
        self.maju = (self.maju + laju_maju * dt).max(0.0);
        self.kendur = if self.tegang <= 0.02 { self.kendur + dt } else { 0.0 };

        if self.maju >= 1.0 {
            Some(Hasil::Dapat)
        } else if self.tegang >= 1.0 {
            Some(Hasil::Putus)
        } else if self.kendur > BATAS_KENDUR {
            Some(Hasil::Lepas)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tes {
    use super::*;
    use crate::barang::{Barang, IKAN};

    /// Memainkan satu tangkapan. `cara` menentukan kapan pemain menahan.
    fn mainkan(ikan: &'static Ikan, benih: u32, cara: fn(&Tarikan) -> bool) -> (Hasil, f32) {
        let mut p = Pancing::lempar(ikan, 1.0);
        let (mut b, mut lama) = (benih, 0.0);
        loop {
            b = b.wrapping_mul(1664525).wrapping_add(1013904223);
            let acak = (b >> 8) as f32 / (1u32 << 24) as f32;
            let (tekan, tahan) = match &p.tahap {
                Tahap::Gigit(_) => (true, true),
                Tahap::Tarik(t) => (false, cara(t)),
                _ => (false, false),
            };
            if let Some(h) = p.maju(1.0 / 60.0, tekan, tahan, acak) {
                return (h, lama);
            }
            lama += 1.0 / 60.0;
            assert!(lama < 60.0, "tidak pernah selesai");
        }
    }

    #[test]
    fn pemain_sabar_selalu_dapat() {
        for ikan in &IKAN {
            for benih in 0..200 {
                let (h, lama) = mainkan(ikan, benih, |t| !t.berontak && t.tegang < 0.75);
                assert_eq!(h, Hasil::Dapat, "{:?} benih {benih}", ikan.barang);
                assert!(lama < 25.0, "{:?} terlalu lama: {lama}", ikan.barang);
            }
        }
    }

    #[test]
    fn menahan_terus_memutus_senar_ikan_kuat() {
        for ikan in IKAN.iter().filter(|i| i.kuat >= 0.4) {
            for benih in 0..50 {
                assert_eq!(mainkan(ikan, benih, |_| true).0, Hasil::Putus);
            }
        }
    }

    #[test]
    fn dibiarkan_ikan_lepas_dan_sentak_harus_tepat() {
        assert_eq!(mainkan(&IKAN[3], 1, |_| false).0, Hasil::Lepas);
        let mut p = Pancing::lempar(&IKAN[0], 1.0);
        p.maju(0.5, false, false, 0.0);
        assert_eq!(p.maju(0.1, true, true, 0.0), Some(Hasil::TerlaluCepat));
    }

    #[test]
    fn baung_lebih_banyak_waktu_malam() {
        let hitung = |malam| (0..1000).filter(|&i| crate::barang::pilih_ikan(malam, i as f32 / 1000.0).barang == Barang::Baung).count();
        assert!(hitung(true) > hitung(false) * 5);
    }
}
