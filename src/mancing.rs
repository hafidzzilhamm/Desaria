//! Memancing: lempar, tunggu, sentak waktu digigit, lalu tarik.
//! Makin tegang senarnya makin cepat ikan terangkat, tapi makin dekat juga ke putus.

use crate::barang::Ikan;

pub const WAKTU_SENTAK: f32 = 0.7;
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
    Tunggu { sisa: f32, colek: f32 }, // colek > 0: umpan cuma dicolek, jangan disentak dulu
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
    lentur: f32, // pengali tegangan, lebih kecil = joran lebih sabar
}

impl Pancing {
    pub fn lempar(ikan: &'static Ikan, tunggu: f32, joran_kuning: bool) -> Self {
        Self { ikan, tahap: Tahap::Lempar(0.0), tunggu, lentur: if joran_kuning { 0.8 } else { 1.0 } }
    }

    /// `tekan` = baru ditekan, `tahan` = sedang ditahan, `acak` antara 0 dan 1.
    pub fn maju(&mut self, dt: f32, tekan: bool, tahan: bool, acak: f32) -> Option<Hasil> {
        match &mut self.tahap {
            Tahap::Lempar(t) => {
                *t += dt / 0.45;
                if *t >= 1.0 {
                    self.tahap = Tahap::Tunggu { sisa: self.tunggu, colek: 0.0 };
                }
            }
            Tahap::Tunggu { sisa, colek } => {
                if tekan {
                    return Some(Hasil::TerlaluCepat);
                }
                *sisa -= dt;
                *colek -= dt;
                if *colek < -0.5 && *sisa > 0.6 && acak < dt * 0.55 {
                    *colek = 0.3;
                }
                if *sisa <= 0.0 {
                    self.tahap = Tahap::Gigit(WAKTU_SENTAK);
                }
            }
            Tahap::Gigit(sisa) => {
                *sisa -= dt;
                if tekan {
                    self.tahap = Tahap::Tarik(Tarikan {
                        tegang: 0.3,
                        maju: 0.1,
                        berontak: false,
                        ganti: 1.2,
                        kendur: 0.0,
                    });
                } else if *sisa <= 0.0 {
                    return Some(Hasil::TerlaluLambat);
                }
            }
            Tahap::Tarik(t) => return t.maju(dt, tahan, acak, self.ikan.kuat, self.lentur),
        }
        None
    }
}

impl Tarikan {
    fn maju(&mut self, dt: f32, tahan: bool, acak: f32, kuat: f32, lentur: f32) -> Option<Hasil> {
        self.ganti -= dt;
        if self.ganti <= 0.0 {
            self.berontak = !self.berontak && kuat > 0.0;
            self.ganti = if self.berontak {
                0.4 + acak * 0.4 + kuat * 0.35
            } else {
                0.8 + acak * 1.4
            };
        }
        let laju_tegang = match (tahan, self.berontak) {
            (true, false) => (0.5 + kuat * 0.2) * lentur,
            (true, true) => (0.75 + kuat * 1.0) * lentur,
            (false, false) => -0.7,
            (false, true) => -0.25,
        };
        self.tegang = (self.tegang + laju_tegang * dt).max(0.0);
        let laju_maju = match (tahan, self.berontak) {
            (true, _) => (0.16 + 0.5 * self.tegang) * (1.0 - kuat * 0.2),
            (false, false) => -0.05,
            (false, true) => -0.05 - kuat * 0.03,
        };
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

    /// Memainkan satu tangkapan. `cara` menentukan kapan pemain menahan,
    /// `telat` waktu reaksinya dalam gambar (60 per detik).
    fn mainkan(ikan: &'static Ikan, benih: u32, telat: usize, cara: impl Fn(f32, bool) -> bool) -> (Hasil, f32) {
        let mut p = Pancing::lempar(ikan, 1.0, false);
        let (mut b, mut lama) = (benih, 0.0);
        let mut ingatan = std::collections::VecDeque::new();
        loop {
            b = b.wrapping_mul(1664525).wrapping_add(1013904223);
            let acak = (b >> 8) as f32 / (1u32 << 24) as f32;
            let (tekan, tahan) = match &p.tahap {
                Tahap::Gigit(_) => (true, true),
                Tahap::Tarik(t) => {
                    ingatan.push_back((t.tegang, t.berontak));
                    let (tegang, berontak) = if ingatan.len() > telat { ingatan.pop_front().unwrap() } else { (0.3, false) };
                    (false, cara(tegang, berontak))
                }
                _ => (false, false),
            };
            if let Some(h) = p.maju(1.0 / 60.0, tekan, tahan, acak) {
                return (h, lama);
            }
            lama += 1.0 / 60.0;
            assert!(lama < 90.0, "tidak pernah selesai");
        }
    }

    /// Persentase dapat dan lama rata-rata dari 400 percobaan.
    fn peluang(ikan: &'static Ikan, telat: usize, batas: f32) -> (f32, f32) {
        let hasil: Vec<_> = (0..400).map(|b| mainkan(ikan, b * 7919, telat, |t, br| !br && t < batas)).collect();
        let dapat = hasil.iter().filter(|h| h.0 == Hasil::Dapat).count() as f32 / 4.0;
        (dapat, hasil.iter().map(|h| h.1).sum::<f32>() / 400.0)
    }

    /// Reaksi 0,25 detik: hati-hati hampir selalu dapat, serakah sering putus di ikan besar.
    #[test]
    fn tingkat_kesulitan() {
        for ikan in &IKAN {
            let (hati, serakah) = (peluang(ikan, 15, 0.5), peluang(ikan, 15, 0.8));
            println!("{:?}: hati-hati {:.0}% {:.1} dtk, serakah {:.0}% {:.1} dtk", ikan.barang, hati.0, hati.1, serakah.0, serakah.1);
            assert!(hati.0 >= 85.0, "{:?} terlalu susah: {hati:?}", ikan.barang);
            assert!(hati.1 < 25.0, "{:?} terlalu lama: {hati:?}", ikan.barang);
            if ikan.kuat >= 0.7 {
                assert!(serakah.0 <= 60.0, "{:?} terlalu gampang: {serakah:?}", ikan.barang);
            }
        }
    }

    #[test]
    fn menahan_terus_memutus_senar_ikan_kuat() {
        for ikan in IKAN.iter().filter(|i| i.kuat >= 0.4) {
            for benih in 0..50 {
                assert_eq!(mainkan(ikan, benih, 0, |_, _| true).0, Hasil::Putus);
            }
        }
    }

    #[test]
    fn dibiarkan_ikan_lepas_dan_sentak_harus_tepat() {
        assert_eq!(mainkan(&IKAN[3], 1, 0, |_, _| false).0, Hasil::Lepas);
        let mut p = Pancing::lempar(&IKAN[0], 1.0, false);
        p.maju(0.5, false, false, 0.0);
        assert_eq!(p.maju(0.1, true, true, 0.0), Some(Hasil::TerlaluCepat));
    }

    #[test]
    fn baung_lebih_banyak_waktu_malam() {
        let hitung = |malam| (0..1000).filter(|&i| crate::barang::pilih_ikan(malam, i as f32 / 1000.0).barang == Barang::Baung).count();
        assert!(hitung(true) > hitung(false) * 5);
    }
}
