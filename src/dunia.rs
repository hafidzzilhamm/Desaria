//! Keadaan permainan: hari, jam, energi, isi bakul, dan kebun.

use crate::barang::{
    Barang::{self, *},
    SEMUA,
};
use nanoserde::{DeJson, SerJson};

pub const BANGUN: f32 = 6.0 * 60.0;
const TENGAH_MALAM: f32 = 24.0 * 60.0;
const DETIK_SEHARI: f32 = 12.0 * 60.0; // lama satu hari di dunia nyata
pub const ENERGI_PENUH: f32 = 100.0;
const ENERGI_KETIDURAN: f32 = 60.0;
pub const HASIL_PANEN: u32 = 3;
pub const JUMLAH_PETAK: usize = 18;

pub struct Tanaman {
    pub bibit: Barang,
    pub hasil: Barang,
    hari: u32, // berapa kali harus disiram sampai panen
    gambar: [&'static str; 3],
}

pub static TANAMAN: [Tanaman; 3] = [
    Tanaman { bibit: BibitCabai, hasil: Cabai, hari: 2, gambar: ["tunas", "cabai2", "cabai3"] },
    Tanaman { bibit: BibitTerong, hasil: Terong, hari: 3, gambar: ["tunas", "terong2", "terong3"] },
    Tanaman { bibit: BibitJagung, hasil: Jagung, hari: 4, gambar: ["tunas", "jagung2", "jagung3"] },
];

#[derive(Clone, Copy, Default, SerJson, DeJson)]
pub struct Petak {
    pub isi: Option<(usize, u32)>, // (nomor TANAMAN, umur)
    pub basah: bool,
}

impl Petak {
    pub fn gambar(&self) -> Option<&'static str> {
        let (t, umur) = self.isi?;
        let t = &TANAMAN[t];
        Some(t.gambar[if umur >= t.hari { 2 } else { (umur * 2 / t.hari).min(1) as usize }])
    }
    fn matang(&self) -> bool {
        self.isi.is_some_and(|(t, umur)| umur >= TANAMAN[t].hari)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kerja {
    Tanam,
    Siram,
    Panen,
}

impl Kerja {
    fn energi(self) -> f32 {
        match self {
            Kerja::Tanam => 3.0,
            Kerja::Siram => 2.0,
            Kerja::Panen => 2.0,
        }
    }
}

pub enum Isi {
    Bibit(Barang),
    Makanan { nama: &'static str, gambar: &'static str, energi: f32 },
}

pub struct Dagangan {
    pub isi: Isi,
    pub harga: u32,
}

/// Yang dijual Acil Imah. Makanan langsung dimakan di tempat.
pub static DAGANGAN: [Dagangan; 5] = [
    Dagangan { isi: Isi::Bibit(BibitCabai), harga: 6_000 },
    Dagangan { isi: Isi::Bibit(BibitTerong), harga: 8_000 },
    Dagangan { isi: Isi::Bibit(BibitJagung), harga: 10_000 },
    Dagangan { isi: Isi::Makanan { nama: "Pisang goreng", gambar: "pisangGoreng", energi: 25.0 }, harga: 7_000 },
    Dagangan { isi: Isi::Makanan { nama: "Es teh", gambar: "esTeh", energi: 10.0 }, harga: 3_000 },
];

#[derive(SerJson, DeJson)]
pub struct Dunia {
    pub hari: u32,
    pub menit: f32,
    pub energi: f32,
    pub petak: [Petak; JUMLAH_PETAK],
    pub bibit: usize, // nomor TANAMAN yang sedang dipilih
    pub uang: u32,
    bakul: Vec<u32>,
    rekor: Vec<f32>,       // ikan terpanjang tiap jenis
    pub obrolan: Vec<u32>, // berapa kali sudah bicara dengan tiap warga
}

impl Dunia {
    pub fn baru() -> Self {
        let mut d = Self {
            hari: 1,
            menit: BANGUN,
            energi: ENERGI_PENUH,
            petak: Default::default(),
            bibit: 0,
            uang: 15_000,
            bakul: Vec::new(),
            rekor: Vec::new(),
            obrolan: Vec::new(),
        }
        .rapikan();
        d.tambah(BibitCabai, 6);
        d.tambah(BibitTerong, 4);
        d.tambah(BibitJagung, 4);
        d
    }

    /// Simpanan lama bisa kekurangan kolom atau berisi nomor yang sudah tidak ada.
    pub fn rapikan(mut self) -> Self {
        self.bakul.resize(SEMUA.len(), 0);
        self.rekor.resize(SEMUA.len(), 0.0);
        self.obrolan.resize(crate::warga::semua().len(), 0);
        self.bibit %= TANAMAN.len();
        for p in &mut self.petak {
            p.isi = p.isi.filter(|i| i.0 < TANAMAN.len());
        }
        self
    }

    pub fn punya(&self, b: Barang) -> u32 {
        self.bakul[b as usize]
    }
    pub fn tambah(&mut self, b: Barang, n: u32) {
        self.bakul[b as usize] += n;
    }

    /// Memasukkan ikan ke bakul. True kalau memecahkan rekor jenis itu.
    pub fn catat_ikan(&mut self, b: Barang, ukuran: f32) -> bool {
        self.tambah(b, 1);
        let lama = self.rekor[b as usize];
        self.rekor[b as usize] = lama.max(ukuran);
        lama > 0.0 && ukuran > lama && b != Sandal
    }

    /// Mengurangi energi. Gagal kalau sisanya tidak cukup.
    pub fn pakai_energi(&mut self, n: f32) -> bool {
        let cukup = self.energi >= n;
        if cukup {
            self.energi -= n;
        }
        cukup
    }

    /// Menjual `n` barang ke warung. Menghasilkan uang yang didapat.
    pub fn jual(&mut self, b: Barang, n: u32) -> u32 {
        let n = n.min(self.punya(b));
        self.bakul[b as usize] -= n;
        self.uang += n * b.harga();
        n * b.harga()
    }

    pub fn beli(&mut self, d: &Dagangan) -> Result<(), &'static str> {
        if self.uang < d.harga {
            return Err("Uangmu belum cukup");
        }
        match d.isi {
            Isi::Bibit(b) => self.tambah(b, 1),
            Isi::Makanan { energi, .. } => {
                if self.energi >= ENERGI_PENUH {
                    return Err("Masih kenyang");
                }
                self.energi = (self.energi + energi).min(ENERGI_PENUH);
            }
        }
        self.uang -= d.harga;
        Ok(())
    }

    pub fn malam(&self) -> bool {
        self.menit >= 18.0 * 60.0
    }

    /// Memajukan jam. Menghasilkan true kalau sudah tengah malam.
    pub fn maju(&mut self, dt: f32) -> bool {
        self.menit = (self.menit + dt * (TENGAH_MALAM - BANGUN) / DETIK_SEHARI).min(TENGAH_MALAM);
        self.menit >= TENGAH_MALAM
    }

    /// Ganti hari. Tanaman yang disiram bertambah umur.
    pub fn tidur(&mut self, ketiduran: bool) {
        self.hari += 1;
        self.menit = BANGUN;
        self.energi = if ketiduran { ENERGI_KETIDURAN } else { ENERGI_PENUH };
        for p in &mut self.petak {
            if let (Some((_, umur)), true) = (&mut p.isi, p.basah) {
                *umur += 1;
            }
            p.basah = false;
        }
    }

    /// Memilih bibit berikutnya yang masih ada.
    pub fn ganti_bibit(&mut self) {
        for i in 1..=TANAMAN.len() {
            let n = (self.bibit + i) % TANAMAN.len();
            if self.punya(TANAMAN[n].bibit) > 0 {
                self.bibit = n;
                return;
            }
        }
    }

    pub fn kerja_di(&self, n: usize) -> Option<Kerja> {
        let p = &self.petak[n];
        match p.isi {
            None => TANAMAN.iter().any(|t| self.punya(t.bibit) > 0).then_some(Kerja::Tanam),
            Some(_) if p.matang() => Some(Kerja::Panen),
            Some(_) => (!p.basah).then_some(Kerja::Siram),
        }
    }

    /// Mengerjakan petak. Err kalau energi kurang, Ok berisi hasil panen kalau ada.
    pub fn kerjakan(&mut self, n: usize, kerja: Kerja) -> Result<Option<(Barang, u32)>, ()> {
        if !self.pakai_energi(kerja.energi()) {
            return Err(());
        }
        match kerja {
            Kerja::Tanam => {
                if self.punya(TANAMAN[self.bibit].bibit) == 0 {
                    self.ganti_bibit();
                }
                self.bakul[TANAMAN[self.bibit].bibit as usize] -= 1;
                self.petak[n].isi = Some((self.bibit, 0));
                if self.punya(TANAMAN[self.bibit].bibit) == 0 {
                    self.ganti_bibit();
                }
                Ok(None)
            }
            Kerja::Siram => {
                self.petak[n].basah = true;
                Ok(None)
            }
            Kerja::Panen => {
                let (t, _) = self.petak[n].isi.take().expect("petak kosong dipanen");
                let hasil = (TANAMAN[t].hasil, HASIL_PANEN);
                self.tambah(hasil.0, hasil.1);
                Ok(Some(hasil))
            }
        }
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn cabai_dari_bibit_sampai_panen() {
        let mut d = Dunia::baru();
        assert_eq!(d.kerja_di(0), Some(Kerja::Tanam));
        d.kerjakan(0, Kerja::Tanam).unwrap();
        assert_eq!(d.punya(BibitCabai), 5);
        for _ in 0..2 {
            assert_eq!(d.kerja_di(0), Some(Kerja::Siram));
            d.kerjakan(0, Kerja::Siram).unwrap();
            assert_eq!(d.kerja_di(0), None);
            d.tidur(false);
        }
        assert_eq!(d.petak[0].gambar(), Some("cabai3"));
        assert_eq!(d.kerja_di(0), Some(Kerja::Panen));
        assert_eq!(d.kerjakan(0, Kerja::Panen), Ok(Some((Cabai, 3))));
        assert_eq!((d.punya(Cabai), d.punya(BibitCabai)), (3, 5));
        assert_eq!(d.kerja_di(0), Some(Kerja::Tanam));
    }

    #[test]
    fn tanaman_tidak_disiram_tidak_tumbuh() {
        let mut d = Dunia::baru();
        d.kerjakan(0, Kerja::Tanam).unwrap();
        d.tidur(false);
        assert_eq!(d.petak[0].isi, Some((0, 0)));
    }

    #[test]
    fn bibit_habis_pindah_ke_jenis_lain() {
        let mut d = Dunia::baru();
        for n in 0..14 {
            d.energi = ENERGI_PENUH;
            d.kerjakan(n, Kerja::Tanam).unwrap();
        }
        assert_eq!(d.kerja_di(14), None);
        assert_eq!(d.petak[13].isi, Some((2, 0)));
    }

    #[test]
    fn energi_habis_tidak_mengubah_apa_pun() {
        let mut d = Dunia::baru();
        d.energi = 1.0;
        assert_eq!(d.kerjakan(0, Kerja::Tanam), Err(()));
        assert!(d.petak[0].isi.is_none() && d.punya(BibitCabai) == 6);
    }

    #[test]
    fn jual_beli_di_warung() {
        let mut d = Dunia::baru();
        d.tambah(Haruan, 2);
        assert_eq!(d.jual(Haruan, 5), 36_000);
        assert_eq!((d.uang, d.punya(Haruan)), (51_000, 0));
        d.beli(&DAGANGAN[0]).unwrap();
        assert_eq!((d.uang, d.punya(BibitCabai)), (45_000, 7));
        assert!(d.beli(&DAGANGAN[3]).is_err(), "masih kenyang, uang jangan terpotong");
        d.energi = 90.0;
        d.beli(&DAGANGAN[3]).unwrap();
        assert_eq!((d.uang, d.energi), (38_000, 100.0));
        d.uang = 100;
        assert!(d.beli(&DAGANGAN[4]).is_err());
        assert_eq!(d.uang, 100);
    }

    #[test]
    fn semua_tanaman_menguntungkan() {
        for t in &TANAMAN {
            let modal = DAGANGAN.iter().find(|d| matches!(d.isi, Isi::Bibit(b) if b == t.bibit)).unwrap().harga;
            assert!(t.hasil.harga() * HASIL_PANEN > modal && t.bibit.harga() < modal);
        }
    }

    #[test]
    fn simpanan_utuh_setelah_dibaca_lagi() {
        let mut d = Dunia::baru();
        d.kerjakan(3, Kerja::Tanam).unwrap();
        d.catat_ikan(Patin, 61.5);
        let e = Dunia::deserialize_json(&d.serialize_json()).unwrap().rapikan();
        assert_eq!((e.hari, e.uang, e.energi, e.petak[3].isi), (d.hari, d.uang, d.energi, d.petak[3].isi));
        assert_eq!((e.bakul, e.rekor), (d.bakul, d.rekor));
    }

    #[test]
    fn satu_hari_dua_belas_menit() {
        let mut d = Dunia::baru();
        assert!(!d.maju(11.9 * 60.0));
        assert!(d.maju(0.2 * 60.0));
        d.tidur(true);
        assert_eq!((d.hari, d.menit, d.energi), (2, BANGUN, 60.0));
    }
}
