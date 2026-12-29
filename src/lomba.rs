//! Lomba mancing waktu main bareng: siapa dapat ikan terberat dalam tiga menit.
//! Tidak ada wasit. Tiap pemain mengirim nomor lomba, sisa waktu, dan ikan terberatnya,
//! lalu semua menyusun papan peringkat yang sama dari kabar itu.

use crate::barang::{Barang, IKAN, SEMUA};

pub const LAMA: f32 = 180.0;
pub const HADIAH: u32 = 30_000;
const TUNGGU: f32 = 2.0; // detik menunggu kabar terakhir dari yang lain
const PALING_TELAT: f32 = 5.0; // sisa waktu paling sedikit untuk ikut masuk

/// Ikan terberat seorang pemain. Gramnya 0 kalau belum dapat.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Catatan {
    nomor: u32,
    sisa: f32,
    pub gram: u32,
    pub barang: Barang,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Peserta {
    pub nama: String,
    pub gram: u32,
    pub barang: Barang,
    pub aku: bool,
}

/// Aku juara, dan ada lawannya.
pub fn aku_menang(papan: &[Peserta]) -> bool {
    papan.len() > 1 && papan[0].aku && papan[0].gram > 0
}

#[derive(Default)]
pub struct Lomba {
    kini: Option<Catatan>,
    lalu: u32, // nomor lomba yang baru selesai, supaya tidak ikut lagi
}

impl Lomba {
    /// `nomor` acak, bukan 0.
    pub fn mulai(&mut self, nomor: u32) {
        self.kini = Some(Catatan { nomor, sisa: LAMA, gram: 0, barang: IKAN[0].barang });
    }
    pub fn sisa(&self) -> Option<f32> {
        self.kini.map(|k| k.sisa.max(0.0))
    }

    /// Mencatat ikan yang baru didapat. True kalau jadi yang terberat.
    pub fn tangkap(&mut self, gram: u32, barang: Barang) -> bool {
        match &mut self.kini {
            Some(k) if k.sisa > 0.0 && gram > k.gram => {
                (k.gram, k.barang) = (gram, barang);
                true
            }
            _ => false,
        }
    }

    pub fn kabar(&self) -> Vec<u32> {
        self.kini.map_or(Vec::new(), |k| vec![k.nomor, (k.sisa.max(0.0) * 10.0) as u32, k.gram, k.barang as u32])
    }
    /// Membaca kabar pemain lain. Angka yang tidak masuk akal dianggap tidak ikut.
    pub fn baca(kabar: &[u32]) -> Option<Catatan> {
        let &[nomor, sisa, gram, barang] = kabar else { return None };
        let barang = *SEMUA.get(barang as usize)?;
        let ikan = barang.ikan()?;
        let wajar = gram as f32 <= ikan.berat(ikan.panjang.1) + 1.0 && sisa as f32 <= LAMA * 10.0;
        (nomor > 0 && wajar).then_some(Catatan { nomor, sisa: sisa as f32 / 10.0, gram, barang })
    }

    /// Ikut lomba yang dimulai orang lain. True kalau baru saja ikut.
    pub fn dengar(&mut self, lain: &Catatan) -> bool {
        // Kalau dua orang memulai bersamaan, semua pindah ke nomor yang lebih besar
        let baru = self.kini.is_none_or(|k| lain.nomor > k.nomor);
        if !baru || lain.nomor == self.lalu || lain.sisa < PALING_TELAT {
            return false;
        }
        let tadi = self.kini;
        self.kini = Some(Catatan { gram: 0, barang: IKAN[0].barang, ..*lain });
        tadi.is_none()
    }

    /// True tepat saat peringkatnya sudah pasti. Panggil `selesai` sesudah papannya disusun.
    pub fn maju(&mut self, dt: f32) -> bool {
        let Some(k) = &mut self.kini else { return false };
        k.sisa -= dt;
        k.sisa <= -TUNGGU
    }
    pub fn selesai(&mut self) {
        self.lalu = self.kini.take().map_or(0, |k| k.nomor);
    }

    /// Peringkat dari yang paling berat. Kosong kalau sedang tidak ada lomba.
    pub fn papan<'a>(&self, namaku: &str, lain: impl Iterator<Item = (&'a str, Option<Catatan>)>) -> Vec<Peserta> {
        let Some(k) = self.kini else { return Vec::new() };
        let mut semua = vec![Peserta { nama: namaku.to_string(), gram: k.gram, barang: k.barang, aku: true }];
        semua.extend(lain.filter_map(|(nama, c)| {
            let c = c.filter(|c| c.nomor == k.nomor)?;
            Some(Peserta { nama: nama.to_string(), gram: c.gram, barang: c.barang, aku: false })
        }));
        semua.sort_by(|a, b| b.gram.cmp(&a.gram).then_with(|| a.nama.cmp(&b.nama)));
        semua
    }
}

#[cfg(test)]
mod tes {
    use super::*;
    use Barang::*;

    #[test]
    fn dua_pemain_melihat_peringkat_yang_sama() {
        let (mut a, mut b) = (Lomba::default(), Lomba::default());
        a.mulai(77);
        a.maju(3.0);
        let kabar = Lomba::baca(&a.kabar()).unwrap();
        assert!(b.dengar(&kabar) && !b.dengar(&kabar), "ikutnya sekali saja");
        assert!((a.sisa().unwrap() - b.sisa().unwrap()).abs() < 0.2);
        assert!(a.tangkap(800, Haruan) && !a.tangkap(300, Papuyu) && b.tangkap(1200, Patin));
        let (ka, kb) = (Lomba::baca(&a.kabar()), Lomba::baca(&b.kabar()));
        let (pa, pb) = (a.papan("Siti", [("Udin", kb)].into_iter()), b.papan("Udin", [("Siti", ka)].into_iter()));
        let urut = |p: &[Peserta]| p.iter().map(|p| (p.nama.clone(), p.gram)).collect::<Vec<_>>();
        assert_eq!(urut(&pa), [("Udin".to_string(), 1200), ("Siti".to_string(), 800)]);
        assert_eq!(urut(&pa), urut(&pb));
        assert!(aku_menang(&pb) && !aku_menang(&pa) && !aku_menang(&pb[..1]));

        assert!(!a.maju(177.5) && a.sisa() == Some(0.0) && !a.tangkap(5000, Patin), "waktunya habis");
        assert!(a.maju(2.0));
        a.selesai();
        assert!(!a.dengar(&kabar) && a.sisa().is_none(), "lomba yang sudah selesai tidak diikuti lagi");
    }

    #[test]
    fn mulai_bersamaan_tetap_satu_lomba() {
        let (mut a, mut b) = (Lomba::default(), Lomba::default());
        a.mulai(5);
        b.mulai(9);
        let (ka, kb) = (Lomba::baca(&a.kabar()).unwrap(), Lomba::baca(&b.kabar()).unwrap());
        a.dengar(&kb);
        b.dengar(&ka);
        assert_eq!((a.kabar()[0], b.kabar()[0]), (9, 9));
    }

    #[test]
    fn kabar_curang_atau_rusak_ditolak() {
        for k in [&[][..], &[1, 2], &[0, 900, 0, 0], &[3, 900, 999_999, 5], &[3, 900, 10, 200], &[3, 900, 10, Sandal as u32], &[3, 99_999, 0, 0]] {
            assert!(Lomba::baca(k).is_none(), "{k:?}");
        }
        assert!(Lomba::baca(&[3, 900, 4000, Patin as u32]).is_some());
    }
}
