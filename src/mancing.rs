//! Memancing: lempar, tunggu, ketuk waktu digigit, lalu ikuti bulatan.
//! Tiap bulatan punya cincin yang mengecil. Ketuk saat cincinnya pas di tepi bulatan.

use crate::barang::Ikan;
use macroquad::math::{vec2, Vec2};
use macroquad::rand::RandGenerator;

pub const WAKTU_GIGIT: f32 = 1.4;
const NYAWA: u32 = 4;
const JARAK_PAS: f32 = 0.2; // detik, sebelum atau sesudah saat yang tepat
const JARAK_LUMAYAN: f32 = 0.4;
const JARAK_CEPAT: f32 = 0.6; // ketukan yang lebih awal dari ini diabaikan, bukan dihitung meleset

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Nilai {
    Pas,
    Lumayan,
    Meleset,
}

pub struct Bulatan {
    pub letak: Vec2, // -1 sampai 1, dipetakan ke layar oleh tampilan
    pub saat: f32,   // detik ke berapa harus diketuk
    pub nilai: Option<(Nilai, f32)>, // dan kapan dinilai
}

pub struct Tarikan {
    pub bulatan: Vec<Bulatan>,
    pub umur: f32,
    pub muncul: f32, // berapa detik sebelum `saat` bulatannya mulai terlihat
    pub nyawa: u32,
    pub baru: Option<Nilai>, // nilai yang keluar di gambar ini
    longgar: f32,
}

pub enum Tahap {
    Lempar(f32),
    Tunggu { sisa: f32, colek: f32 }, // colek > 0: umpannya baru dicolek
    Gigit(f32),
    Tarik(Tarikan),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Hasil {
    Dapat { mutu: f32 }, // 1 = semua ketukan pas
    TerlaluLambat,
    Lepas,
}

pub struct Pancing {
    pub ikan: &'static Ikan,
    pub tahap: Tahap,
    pub tunggu: f32, // 1 = biasa, lebih kecil = lebih cepat digigit
    joran_kuning: bool,
    acak: RandGenerator,
}

impl Pancing {
    pub fn lempar(ikan: &'static Ikan, joran_kuning: bool, benih: u64) -> Self {
        let acak = RandGenerator::new();
        acak.srand(benih);
        Self { ikan, tahap: Tahap::Lempar(0.0), tunggu: 1.0, joran_kuning, acak }
    }

    /// `ketuk`: layar baru diketuk. Saat menarik, artinya bulatan yang sedang giliran kena ketuk.
    pub fn maju(&mut self, dt: f32, ketuk: bool) -> Option<Hasil> {
        match &mut self.tahap {
            Tahap::Lempar(t) => {
                *t += dt / 0.45;
                if *t >= 1.0 {
                    self.tahap = Tahap::Tunggu { sisa: self.acak.gen_range(1.4, 3.6) * self.tunggu, colek: 0.0 };
                }
            }
            Tahap::Tunggu { sisa, colek } => {
                *sisa -= dt;
                *colek -= dt;
                if *colek < -0.5 && *sisa > 0.6 && self.acak.gen_range(0.0, 1.0) < dt * 0.55 {
                    *colek = 0.3;
                }
                if *sisa <= 0.0 {
                    self.tahap = Tahap::Gigit(WAKTU_GIGIT);
                }
            }
            Tahap::Gigit(sisa) => {
                *sisa -= dt;
                if ketuk {
                    self.tahap = Tahap::Tarik(Tarikan::baru(self.ikan.kuat, self.joran_kuning, &self.acak));
                } else if *sisa <= 0.0 {
                    return Some(Hasil::TerlaluLambat);
                }
            }
            Tahap::Tarik(t) => return t.maju(dt, ketuk),
        }
        None
    }
}

impl Tarikan {
    /// Ikan yang lebih kuat bulatannya lebih banyak dan lebih rapat.
    fn baru(kuat: f32, joran_kuning: bool, acak: &RandGenerator) -> Self {
        let muncul = 1.4 - kuat * 0.25;
        let jeda = 1.0 - kuat * 0.2;
        let (mut saat, mut kotak) = (muncul + 0.15, vec![4]);
        let bulatan = (0..4 + (kuat * 4.0).round() as usize)
            .map(|i| {
                if i > 0 {
                    // Satu petak dari 3 x 3, tidak mengulang dua petak terakhir supaya tidak bertumpuk
                    let pilihan: Vec<i32> = (0..9).filter(|k| !kotak.iter().rev().take(2).any(|l| l == k)).collect();
                    kotak.push(pilihan[acak.gen_range(0, pilihan.len() as i32) as usize]);
                    saat += jeda * if acak.gen_range(0.0, 1.0) < 0.25 { 1.5 } else { 1.0 };
                }
                let k = kotak[i];
                let geser = vec2(acak.gen_range(-0.05, 0.05), acak.gen_range(-0.05, 0.05));
                let letak = vec2((k % 3 - 1) as f32, (k / 3 - 1) as f32) * 0.88 + geser;
                Bulatan { letak, saat, nilai: None }
            })
            .collect();
        let (nyawa, longgar) = if joran_kuning { (NYAWA + 1, 1.25) } else { (NYAWA, 1.0) };
        Self { bulatan, umur: 0.0, muncul, nyawa, baru: None, longgar }
    }

    /// Bulatan yang sedang giliran diketuk.
    pub fn giliran(&self) -> Option<&Bulatan> {
        self.bulatan.iter().find(|b| b.nilai.is_none())
    }

    /// Bulatan giliran sudah boleh diketuk dan nilainya pasti Pas.
    pub fn saatnya(&self) -> bool {
        self.giliran().is_some_and(|b| (self.umur - b.saat).abs() <= JARAK_PAS * self.longgar)
    }

    pub fn selesai(&self) -> f32 {
        let kena = self.bulatan.iter().filter(|b| b.nilai.is_some()).count();
        kena as f32 / self.bulatan.len() as f32
    }

    fn maju(&mut self, dt: f32, ketuk: bool) -> Option<Hasil> {
        self.umur += dt;
        self.baru = None;
        if let Some(b) = self.bulatan.iter_mut().find(|b| b.nilai.is_none()) {
            let selisih = (self.umur - b.saat) / self.longgar;
            let nilai = match selisih.abs() {
                _ if selisih > JARAK_LUMAYAN => Some(Nilai::Meleset),
                _ if !ketuk => None,
                j if j <= JARAK_PAS => Some(Nilai::Pas),
                j if j <= JARAK_LUMAYAN => Some(Nilai::Lumayan),
                j if j <= JARAK_CEPAT => Some(Nilai::Meleset),
                _ => None,
            };
            if let Some(n) = nilai {
                b.nilai = Some((n, self.umur));
                self.baru = nilai;
                if n == Nilai::Meleset {
                    self.nyawa -= 1;
                    if self.nyawa == 0 {
                        return Some(Hasil::Lepas);
                    }
                }
            }
            return None;
        }
        // Jeda sebentar supaya nilai bulatan terakhir sempat terlihat
        let terakhir = self.bulatan.last()?.nilai?.1;
        let nilai = |b: &Bulatan| match b.nilai {
            Some((Nilai::Pas, _)) => 1.0,
            Some((Nilai::Lumayan, _)) => 0.5,
            _ => 0.0,
        };
        let mutu = self.bulatan.iter().map(nilai).sum::<f32>() / self.bulatan.len() as f32;
        (self.umur - terakhir > 0.35).then_some(Hasil::Dapat { mutu })
    }
}

#[cfg(test)]
mod tes {
    use super::*;
    use crate::barang::{Barang, IKAN};

    /// Memainkan satu tangkapan. Tiap ketukan meleset paling jauh `goyah` detik dari saat yang tepat.
    fn mainkan(ikan: &'static Ikan, benih: u64, goyah: f32, kuning: bool) -> (Hasil, f32) {
        let mut p = Pancing::lempar(ikan, kuning, benih);
        let tangan = RandGenerator::new();
        tangan.srand(benih + 1);
        let (mut lama, mut rencana) = (0.0, None);
        loop {
            let ketuk = match &p.tahap {
                Tahap::Gigit(_) => true,
                Tahap::Tarik(t) => t.giliran().is_some_and(|b| {
                    let (_, kapan) = *rencana
                        .filter(|r: &(f32, f32)| r.0 == b.saat)
                        .get_or_insert_with(|| (b.saat, b.saat + tangan.gen_range(-goyah, goyah)));
                    rencana = Some((b.saat, kapan));
                    t.umur >= kapan
                }),
                _ => false,
            };
            if let Some(h) = p.maju(1.0 / 60.0, ketuk) {
                return (h, lama);
            }
            lama += 1.0 / 60.0;
            assert!(lama < 60.0, "tidak pernah selesai");
        }
    }

    fn peluang(ikan: &'static Ikan, goyah: f32, kuning: bool) -> (f32, f32) {
        let hasil: Vec<_> = (0..400).map(|b| mainkan(ikan, b * 7919, goyah, kuning)).collect();
        let dapat = hasil.iter().filter(|h| matches!(h.0, Hasil::Dapat { .. })).count() as f32 / 4.0;
        (dapat, hasil.iter().map(|h| h.1).sum::<f32>() / 400.0)
    }

    /// Pemain santai hampir selalu dapat. Yang asal ketuk masih dapat ikan kecil, jarang ikan besar.
    #[test]
    fn tingkat_kesulitan() {
        for ikan in &IKAN {
            let (santai, asal) = (peluang(ikan, 0.4, false), peluang(ikan, 0.65, false));
            let kuning = peluang(ikan, 0.65, true);
            println!("{:?}: santai {:.0}% {:.1} dtk, asal {:.0}%, asal joran kuning {:.0}%", ikan.barang, santai.0, santai.1, asal.0, kuning.0);
            assert!(santai.0 >= 97.0, "{:?} terlalu susah: {santai:?}", ikan.barang);
            assert!(santai.1 < 14.0, "{:?} terlalu lama: {santai:?}", ikan.barang);
            assert!(kuning.0 >= asal.0, "joran kuning tidak membantu {:?}", ikan.barang);
            if ikan.kuat >= 0.7 {
                assert!(asal.0 <= 80.0, "{:?} terlalu gampang: {asal:?}", ikan.barang);
            }
        }
    }

    #[test]
    fn tepat_semua_bermutu_penuh_dan_dibiarkan_lepas() {
        for ikan in &IKAN {
            assert_eq!(mainkan(ikan, 5, 0.01, false).0, Hasil::Dapat { mutu: 1.0 });
            assert_eq!(mainkan(ikan, 5, 0.0, false).0, Hasil::Dapat { mutu: 1.0 });
        }
        let mut p = Pancing::lempar(&IKAN[3], false, 1);
        while !matches!(p.tahap, Tahap::Gigit(_)) {
            assert_eq!(p.maju(0.02, true), None, "ketukan sebelum digigit tidak boleh menghukum");
        }
        p.maju(0.02, true);
        assert_eq!((0..2000).find_map(|_| p.maju(0.02, false)), Some(Hasil::Lepas));
    }

    #[test]
    fn mengetuk_terus_menerus_tidak_berhasil() {
        for ikan in IKAN.iter().filter(|i| i.kuat >= 0.2) {
            let mut p = Pancing::lempar(ikan, false, 3);
            assert_eq!((0..2000).find_map(|i| p.maju(0.02, i % 5 == 0)), Some(Hasil::Lepas));
        }
    }

    /// Bulatan yang tampil bersamaan tidak boleh bertumpuk.
    #[test]
    fn bulatan_berurutan_berjauhan() {
        for benih in 0..300 {
            let acak = RandGenerator::new();
            acak.srand(benih);
            let t = Tarikan::baru(1.0, false, &acak);
            for (i, b) in t.bulatan.iter().enumerate() {
                assert!(b.letak.abs().max_element() <= 1.0);
                for c in &t.bulatan[i + 1..(i + 3).min(t.bulatan.len())] {
                    assert!((b.letak - c.letak).abs().max_element() > 0.75);
                }
            }
        }
    }

    #[test]
    fn baung_lebih_banyak_waktu_malam() {
        let hitung = |malam| (0..1000).filter(|&i| crate::barang::pilih_ikan(malam, false, i as f32 / 1000.0).barang == Barang::Baung).count();
        assert!(hitung(true) > hitung(false) * 5);
    }
}
