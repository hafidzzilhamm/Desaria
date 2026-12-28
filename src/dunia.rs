//! Keadaan permainan: hari, jam, energi, isi bakul, dan kebun.

use crate::barang::{
    Barang::{self, *},
    SEMUA,
};
use crate::cerita::{Hadiah, Hal, Isi as Butuh, Tugas, BAB, LANGKAH, PERMINTAAN, UTANG};
use crate::warga::{self, DARMAN};
use macroquad::rand;
use nanoserde::{DeJson, SerJson};

pub const BANGUN: f32 = 6.0 * 60.0;
const TENGAH_MALAM: f32 = 24.0 * 60.0;
const DETIK_SEHARI: f32 = 5.0 * 60.0; // lama satu hari di dunia nyata
const PELUANG_HUJAN: f32 = 0.35;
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

pub struct Perbaikan {
    pub nama: &'static str,
    pub harga: u32,
    pub energi: f32, // energi penuh sesudahnya
}

pub static PERBAIKAN: [Perbaikan; 3] = [
    Perbaikan { nama: "Atap baru", harga: 100_000, energi: 110.0 },
    Perbaikan { nama: "Teras dan cat", harga: 200_000, energi: 125.0 },
    Perbaikan { nama: "Ukiran dan lis", harga: 350_000, energi: 140.0 },
];

/// Keadaan permintaan sampingan.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Minta {
    Belum, // belum waktunya ditawarkan
    Tawar,
    Jalan,
    Selesai,
}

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
    // Kolom di bawah belum ada di simpanan lama
    #[nserde(default)]
    pub langkah: usize, // langkah cerita yang sedang dijalani
    #[nserde(default)]
    pub hitung: u32, // kemajuan tugas yang dihitung
    #[nserde(default)]
    permintaan: Vec<u8>, // 0 belum diterima, 1 jalan, 2 selesai
    #[nserde(default)]
    pub rumah: usize, // berapa PERBAIKAN yang sudah jadi
    #[nserde(default)]
    pub hari_tamat: u32,
    #[nserde(default)]
    pub hujan: (f32, f32), // menit mulai dan selesai hari ini, 0 kalau cerah
}

impl Dunia {
    pub fn baru() -> Self {
        let mut d = Self {
            hari: 1,
            menit: BANGUN,
            energi: 100.0,
            petak: Default::default(),
            bibit: 0,
            uang: 15_000,
            bakul: Vec::new(),
            rekor: Vec::new(),
            obrolan: Vec::new(),
            langkah: 0,
            hitung: 0,
            permintaan: Vec::new(),
            rumah: 0,
            hari_tamat: 0,
            hujan: (0.0, 0.0),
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
        self.obrolan.resize(warga::JUMLAH, 0);
        self.permintaan.resize(PERMINTAAN.len(), 0);
        self.langkah = self.langkah.min(LANGKAH.len());
        self.rumah = self.rumah.min(PERBAIKAN.len());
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
        if b != Sandal {
            self.catat(Hal::Ikan);
        }
        let lama = self.rekor[b as usize];
        self.rekor[b as usize] = lama.max(ukuran);
        lama > 0.0 && ukuran > lama && b != Sandal
    }

    pub fn belum_pernah_dapat_ikan(&self) -> bool {
        self.rekor.iter().all(|r| *r == 0.0)
    }

    /// Mengurangi energi. Gagal kalau sisanya tidak cukup.
    pub fn pakai_energi(&mut self, n: f32) -> bool {
        let cukup = self.energi >= n;
        if cukup {
            self.energi -= n;
        }
        cukup
    }

    pub fn energi_penuh(&self) -> f32 {
        self.rumah.checked_sub(1).map_or(100.0, |n| PERBAIKAN[n].energi)
    }

    /// Menjual `n` barang. Menghasilkan uang yang didapat.
    pub fn jual(&mut self, b: Barang, n: u32, pasar: bool) -> u32 {
        let n = n.min(self.punya(b));
        self.bakul[b as usize] -= n;
        self.uang += n * b.harga_di(pasar);
        n * b.harga_di(pasar)
    }

    pub fn beli(&mut self, d: &Dagangan) -> Result<(), &'static str> {
        if self.uang < d.harga {
            return Err("Uangmu belum cukup");
        }
        match d.isi {
            Isi::Bibit(b) => self.tambah(b, 1),
            Isi::Makanan { energi, .. } => {
                if self.energi >= self.energi_penuh() {
                    return Err("Masih kenyang");
                }
                self.energi = (self.energi + energi).min(self.energi_penuh());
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

    /// 0 = cerah, 1 = hujan lebat. Datang dan redanya pelan-pelan.
    pub fn lebat_hujan(&self) -> f32 {
        const PELAN: f32 = 25.0; // menit di dalam game
        let (mulai, selesai) = self.hujan;
        ((self.menit - mulai).min(selesai - self.menit) / PELAN).clamp(0.0, 1.0)
    }

    /// Hujan menyiram semua tanaman. True kalau ada yang baru tersiram.
    pub fn tersiram_hujan(&mut self) -> bool {
        if self.lebat_hujan() < 0.5 {
            return false;
        }
        let kering = self.petak.iter_mut().filter(|p| p.isi.is_some() && !p.basah);
        kering.map(|p| p.basah = true).count() > 0
    }

    /// Ganti hari. Tanaman yang disiram bertambah umur.
    pub fn tidur(&mut self, ketiduran: bool) {
        self.hari += 1;
        self.menit = BANGUN;
        self.energi = if ketiduran { ENERGI_KETIDURAN } else { self.energi_penuh() };
        self.hujan = (0.0, 0.0);
        if rand::gen_range(0.0, 1.0) < PELUANG_HUJAN {
            let mulai = rand::gen_range(6.5, 20.0) * 60.0;
            self.hujan = (mulai, (mulai + rand::gen_range(2.5, 6.0) * 60.0).min(TENGAH_MALAM));
        }
        self.catat(Hal::Tidur);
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
                self.catat(Hal::Tanam);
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
                self.catat(Hal::Panen);
                Ok(Some(hasil))
            }
        }
    }
}

/// Cerita utama, permintaan warga, dan perbaikan rumah.
impl Dunia {
    pub fn tugas(&self) -> Option<Tugas> {
        LANGKAH.get(self.langkah).map(|l| l.tugas)
    }
    pub fn tamat(&self) -> bool {
        self.langkah >= LANGKAH.len()
    }
    /// Bab yang sedang berjalan. Sesudah tamat nilainya satu lebih dari bab terakhir.
    pub fn bab(&self) -> usize {
        LANGKAH.get(self.langkah).map_or(BAB.len(), |l| l.bab)
    }
    fn catat(&mut self, hal: Hal) {
        if matches!(self.tugas(), Some(Tugas::Hitung(h, _)) if h == hal) {
            self.hitung += 1;
        }
    }
    fn lengkap(&self, butuh: Butuh) -> bool {
        butuh.iter().all(|&(b, n)| self.punya(b) >= n)
    }
    fn serahkan(&mut self, butuh: Butuh) {
        for &(b, n) in butuh {
            self.bakul[b as usize] -= n;
        }
    }

    /// Syarat langkah sekarang sudah terpenuhi, tinggal menemui orang atau tempatnya.
    pub fn siap(&self) -> bool {
        match self.tugas() {
            None => false,
            Some(Tugas::Mulai | Tugas::Bicara(_) | Tugas::Periksa(_)) => true,
            Some(Tugas::BicaraMalam(_)) => self.malam(),
            Some(Tugas::Antar(butuh, _)) => self.lengkap(butuh),
            Some(Tugas::Bayar(n, _) | Tugas::Kumpul(n)) => self.uang >= n,
            Some(Tugas::Hitung(_, n)) => self.hitung >= n,
        }
    }

    /// Menyelesaikan langkah sekarang: menyerahkan yang diminta dan menerima hadiahnya.
    pub fn lanjut(&mut self) {
        if !self.siap() {
            return;
        }
        let l = &LANGKAH[self.langkah];
        match l.tugas {
            Tugas::Antar(butuh, _) => self.serahkan(butuh),
            Tugas::Bayar(n, _) => self.uang -= n,
            _ => {}
        }
        l.hadiah.iter().for_each(|&h| self.terima(h));
        self.langkah += 1;
        self.hitung = 0;
        if self.tamat() {
            self.hari_tamat = self.hari;
        }
    }

    fn terima(&mut self, h: Hadiah) {
        match h {
            Hadiah::Uang(n) => self.uang += n,
            Hadiah::Barang(b, n) => self.tambah(b, n),
            // Tidak disimpan sendiri, lihat `dapat`
            Hadiah::Jukung | Hadiah::Joran | Hadiah::Sasirangan => {}
        }
    }

    /// Hadiah tetap yang sudah didapat, dibaca dari langkah dan permintaan yang selesai.
    pub fn dapat(&self, h: Hadiah) -> bool {
        LANGKAH[..self.langkah].iter().any(|l| l.hadiah.contains(&h))
            || (0..PERMINTAAN.len()).any(|n| self.permintaan[n] == 2 && PERMINTAAN[n].hadiah == h)
    }

    pub fn sisa_utang(&self) -> u32 {
        let bayar = |t: &Tugas| if let Tugas::Bayar(n, DARMAN) = *t { n } else { 0 };
        UTANG - LANGKAH[..self.langkah].iter().map(|l| bayar(&l.tugas)).sum::<u32>()
    }

    pub fn keadaan_minta(&self, n: usize) -> Minta {
        match self.permintaan[n] {
            0 if self.bab() < PERMINTAAN[n].mulai => Minta::Belum,
            0 => Minta::Tawar,
            1 => Minta::Jalan,
            _ => Minta::Selesai,
        }
    }
    pub fn minta_siap(&self, n: usize) -> bool {
        self.keadaan_minta(n) == Minta::Jalan && self.lengkap(PERMINTAAN[n].butuh)
    }
    pub fn terima_minta(&mut self, n: usize) {
        self.permintaan[n] = 1;
    }
    pub fn selesaikan_minta(&mut self, n: usize) {
        if !self.minta_siap(n) {
            return;
        }
        self.serahkan(PERMINTAAN[n].butuh);
        self.permintaan[n] = 2;
        self.terima(PERMINTAAN[n].hadiah);
    }

    pub fn perbaiki(&mut self) -> Result<&'static Perbaikan, &'static str> {
        let p = PERBAIKAN.get(self.rumah).ok_or("Rumahnya sudah bagus")?;
        if self.uang < p.harga {
            return Err("Uangmu belum cukup");
        }
        self.uang -= p.harga;
        self.rumah += 1;
        Ok(p)
    }

    /// Pasar terapung: tiap pagi, sesudah cerita tamat.
    pub fn pasar_buka(&self) -> bool {
        self.tamat() && self.menit < 9.0 * 60.0
    }

    fn kemajuan(&self, butuh: Butuh) -> String {
        let satu = |&(b, n): &(Barang, u32)| format!("{} {}/{n}", b.nama().to_lowercase(), self.punya(b).min(n));
        butuh.iter().map(satu).collect::<Vec<_>>().join(", ")
    }

    /// Tujuan sekarang beserta kemajuannya.
    pub fn teks_tujuan(&self) -> String {
        let Some(l) = LANGKAH.get(self.langkah) else {
            return "Pasar terapung buka jam 06.00 sampai 09.00. Naik dari ujung titian".to_string();
        };
        let maju = match l.tugas {
            Tugas::Hitung(_, n) if n > 1 => format!(" ({}/{n})", self.hitung.min(n)),
            Tugas::Antar(butuh, _) => format!(" ({})", self.kemajuan(butuh)),
            Tugas::Bayar(n, _) if self.uang < n => format!(" (perlu {})", crate::tampilan::rupiah(n)),
            Tugas::Kumpul(n) => format!(" (kurang {})", crate::tampilan::rupiah(n.saturating_sub(self.uang))),
            _ => String::new(),
        };
        format!("{}{maju}", l.tujuan)
    }
    pub fn teks_minta(&self, n: usize) -> String {
        format!("{} ({})", PERMINTAAN[n].nama, self.kemajuan(PERMINTAAN[n].butuh))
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
            d.energi = 100.0;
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
        assert_eq!(d.jual(Haruan, 5, false), 36_000);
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
    fn simpanan_hari_ketiga_masih_bisa_dibaca() {
        let baru = Dunia::baru().serialize_json();
        let lama = format!("{}}}", &baru[..baru.find(",\"langkah\"").unwrap()]);
        let d = Dunia::deserialize_json(&lama).unwrap().rapikan();
        assert_eq!((d.langkah, d.rumah, d.permintaan.len(), d.uang), (0, 0, 4, 15_000));
    }

    /// Memainkan seluruh cerita: tiap langkah harus bisa selesai dan tidak pernah buntu.
    #[test]
    fn cerita_bisa_ditamatkan() {
        let mut d = Dunia::baru();
        let mut dicari = 0;
        while let Some(tugas) = d.tugas() {
            let sebelum = d.langkah;
            match tugas {
                Tugas::Mulai | Tugas::Bicara(_) | Tugas::Periksa(_) => {}
                Tugas::BicaraMalam(_) => {
                    d.menit = 9.0 * 60.0;
                    assert!(!d.siap());
                    d.menit = 19.0 * 60.0;
                }
                Tugas::Antar(butuh, _) => {
                    butuh.iter().for_each(|&(b, _)| d.bakul[b as usize] = 0);
                    assert!(!d.siap());
                    butuh.iter().for_each(|&(b, n)| d.tambah(b, n));
                }
                Tugas::Bayar(n, _) | Tugas::Kumpul(n) => {
                    dicari += n.saturating_sub(d.uang);
                    d.uang = d.uang.max(n);
                }
                Tugas::Hitung(Hal::Ikan, n) => (0..n).for_each(|_| {
                    d.catat_ikan(Seluang, 9.0);
                }),
                Tugas::Hitung(Hal::Tidur, n) => (0..n).for_each(|_| d.tidur(false)),
                Tugas::Hitung(hal, n) => (0..n).for_each(|_| d.catat(hal)),
            }
            assert!(d.siap() && !d.teks_tujuan().contains("(perlu"), "langkah {sebelum}");
            d.lanjut();
            assert_eq!(d.langkah, sebelum + 1);
        }
        println!("uang yang harus dicari pemain: {dicari}");
        assert!((600_000..1_100_000).contains(&dicari));
        assert!(d.tamat() && d.sisa_utang() == 0 && d.dapat(Hadiah::Jukung) && d.pasar_buka());
    }

    #[test]
    fn permintaan_warga_dan_perbaikan_rumah() {
        let mut d = Dunia::baru();
        assert_eq!(d.keadaan_minta(3), Minta::Belum);
        d.langkah = LANGKAH.len();
        for (n, p) in PERMINTAAN.iter().enumerate() {
            assert_eq!(d.keadaan_minta(n), Minta::Tawar);
            d.terima_minta(n);
            assert!(!d.minta_siap(n));
            // Upah barang atau uang harus lebih menguntungkan daripada menjual ke warung
            let nilai: u32 = p.butuh.iter().map(|&(b, n)| b.harga() * n).sum();
            if let Hadiah::Uang(u) = p.hadiah {
                assert!(u > nilai);
            }
            p.butuh.iter().for_each(|&(b, n)| d.tambah(b, n));
            d.selesaikan_minta(n);
            assert_eq!(d.keadaan_minta(n), Minta::Selesai);
        }
        assert!(d.dapat(Hadiah::Joran) && d.dapat(Hadiah::Sasirangan));

        d.uang = 650_000;
        for p in &PERBAIKAN {
            d.perbaiki().unwrap();
            assert_eq!(d.energi_penuh(), p.energi);
        }
        assert!(d.perbaiki().is_err() && d.uang == 0);
    }

    #[test]
    fn satu_hari_lima_menit() {
        let mut d = Dunia::baru();
        assert!(!d.maju(4.9 * 60.0));
        assert!(d.maju(0.2 * 60.0));
        d.tidur(true);
        assert_eq!((d.hari, d.menit, d.energi), (2, BANGUN, 60.0));
    }

    #[test]
    fn hujan_kadang_turun_dan_menyiram_kebun() {
        let mut d = Dunia::baru();
        assert_eq!(d.lebat_hujan(), 0.0);
        let mut kali = 0;
        for _ in 0..2000 {
            d.tidur(false);
            let (mulai, selesai) = d.hujan;
            if selesai > 0.0 {
                kali += 1;
                assert!(mulai > BANGUN && selesai <= TENGAH_MALAM && selesai - mulai >= 120.0);
            }
        }
        assert!((500..900).contains(&kali), "hujan {kali} dari 2000 hari");

        let mut d = Dunia::baru();
        d.kerjakan(0, Kerja::Tanam).unwrap();
        d.hujan = (600.0, 800.0);
        d.menit = 599.0;
        assert!(!d.tersiram_hujan() && d.kerja_di(0) == Some(Kerja::Siram));
        d.menit = 700.0;
        assert_eq!(d.lebat_hujan(), 1.0);
        assert!(d.tersiram_hujan() && !d.tersiram_hujan());
        assert!(d.kerja_di(0).is_none());
        d.menit = 801.0;
        assert_eq!(d.lebat_hujan(), 0.0);
    }
}
