//! Keadaan permainan: hari, jam, energi, isi bakul, dan kebun.

use crate::bahasa::{alih, rangkai};
use crate::barang::{
    Ikan, IKAN,
    Barang::{self, *},
    SEMUA,
};
use crate::cerita::{Hadiah, Hal, Isi as Butuh, Pesanan, Tugas, BAB, BAB_PESANAN, LANGKAH, PERMINTAAN, PESANAN, UTANG};
use crate::ternak::MUAT;
use crate::warga::{self, DARMAN};
use macroquad::math::{vec2, Vec2};
use macroquad::rand;
use nanoserde::{DeJson, SerJson};

pub const BANGUN: f32 = 6.0 * 60.0;
const TENGAH_MALAM: f32 = 24.0 * 60.0;
const DETIK_SEHARI: f32 = 5.0 * 60.0; // lama satu hari di dunia nyata
pub const PASAR_BUKA: &str = "Pasar terapung buka jam 06.00 sampai 09.00. Dayung jukungmu ke sana";
const PASAR_TUTUP: f32 = 9.0;
pub const LUBUK: [Vec2; 6] = [vec2(3.4, 25.0), vec2(8.2, 26.0), vec2(10.4, 24.2), vec2(20.4, 23.6), vec2(22.8, 24.0), vec2(28.6, 25.6)];
const IKAN_LUBUK: u32 = 3; // tiap lubuk, tiap hari
const PELUANG_HUJAN: f32 = 0.35;
const ENERGI_KETIDURAN: f32 = 60.0;
pub const ENERGI_MANCING: f32 = 1.0;
const LAMA_KHASIAT: f32 = 60.0; // detik
pub const HASIL_PANEN: u32 = 3;
pub const JUMLAH_PETAK: usize = 18;

pub struct Tanaman {
    pub bibit: Barang,
    pub hasil: Barang,
    pub detik: f32, // lama tumbuh sesudah disiram
    gambar: [&'static str; 3],
}

pub static TANAMAN: [Tanaman; 3] = [
    Tanaman { bibit: BibitCabai, hasil: Cabai, detik: 30.0, gambar: ["tunas", "cabai2", "cabai3"] },
    Tanaman { bibit: BibitTerong, hasil: Terong, detik: 45.0, gambar: ["tunas", "terong2", "terong3"] },
    Tanaman { bibit: BibitJagung, hasil: Jagung, detik: 60.0, gambar: ["tunas", "jagung2", "jagung3"] },
];

#[derive(Clone, Copy, Default, SerJson, DeJson)]
pub struct Petak {
    pub isi: Option<(usize, f32)>, // (nomor TANAMAN, sudah tumbuh berapa detik)
    pub basah: bool,               // sudah disiram; tanaman kering tidak tumbuh
}

/// Yang ditulis di dekat tanaman.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kabar {
    Kering,
    Tumbuh(u32), // detik lagi
    Siap,
}

impl Petak {
    pub fn gambar(&self) -> Option<&'static str> {
        let (t, umur) = self.isi?;
        let t = &TANAMAN[t];
        Some(t.gambar[((umur / t.detik * 2.0) as usize).min(2)])
    }
    fn matang(&self) -> bool {
        self.isi.is_some_and(|(t, umur)| umur >= TANAMAN[t].detik)
    }
    pub fn kabar(&self) -> Option<Kabar> {
        let (t, umur) = self.isi?;
        Some(match TANAMAN[t].detik - umur {
            sisa if sisa <= 0.0 => Kabar::Siap,
            _ if !self.basah => Kabar::Kering,
            sisa => Kabar::Tumbuh(sisa.ceil() as u32),
        })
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
            Kerja::Tanam | Kerja::Siram => 1.0,
            Kerja::Panen => 0.0,
        }
    }
}

/// Efek makanan. Nomornya dipakai di simpanan pemain.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Khasiat {
    CepatGigit,
    CepatJalan,
    IkanBesar,
    PanenLebih,
}

impl Khasiat {
    pub const SEMUA: [Khasiat; 4] = [Khasiat::CepatGigit, Khasiat::CepatJalan, Khasiat::IkanBesar, Khasiat::PanenLebih];

    pub fn efek(self) -> &'static str {
        alih(match self {
            Khasiat::CepatGigit => "ikan cepat menggigit",
            Khasiat::CepatJalan => "jalan lebih cepat",
            Khasiat::IkanBesar => "ikannya lebih besar",
            Khasiat::PanenLebih => "panen dapat lebih",
        })
    }
    pub fn gambar(self) -> &'static str {
        match self {
            Khasiat::CepatGigit => "joran",
            Khasiat::CepatJalan => "sandal",
            Khasiat::IkanBesar => "patin",
            Khasiat::PanenLebih => "bakul",
        }
    }
}

pub enum Isi {
    Bahan(Barang), // masuk bakul
    Ternak(usize), // langsung masuk kandang
    Makanan { nama: &'static str, gambar: &'static str, energi: f32, khasiat: Khasiat },
}

pub struct Dagangan {
    pub isi: Isi,
    pub harga: u32,
}

/// Yang dijual Acil Imah. Makanan langsung dimakan di tempat.
pub static DAGANGAN: [Dagangan; 8] = [
    Dagangan { isi: Isi::Bahan(BibitCabai), harga: 3_000 },
    Dagangan { isi: Isi::Bahan(BibitTerong), harga: 4_000 },
    Dagangan { isi: Isi::Bahan(BibitJagung), harga: 5_000 },
    Dagangan { isi: Isi::Makanan { nama: "Pisang goreng", gambar: "pisangGoreng", energi: 25.0, khasiat: Khasiat::CepatGigit }, harga: 7_000 },
    Dagangan { isi: Isi::Makanan { nama: "Es teh", gambar: "esTeh", energi: 10.0, khasiat: Khasiat::CepatJalan }, harga: 3_000 },
    Dagangan { isi: Isi::Bahan(Dedak), harga: 2_000 },
    Dagangan { isi: Isi::Ternak(0), harga: 25_000 },
    Dagangan { isi: Isi::Ternak(1), harga: 35_000 },
];

pub struct Perbaikan {
    pub nama: &'static str,
    pub harga: u32,
    pub energi: f32, // energi penuh sesudahnya
    pub efek: &'static str,
}

pub static PERBAIKAN: [Perbaikan; 3] = [
    Perbaikan { nama: "Atap baru", harga: 100_000, energi: 110.0, efek: "kebun tersiram tiap malam" },
    Perbaikan { nama: "Teras dan cat", harga: 200_000, energi: 125.0, efek: "harga ikan naik 20%" },
    Perbaikan { nama: "Ukiran dan lis", harga: 350_000, energi: 140.0, efek: "dapat bibit tiap pagi" },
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
    berat: Vec<Vec<u32>>, // gram tiap ekor ikan di bakul, dari yang paling ringan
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
    #[nserde(default)]
    khasiat: (f32, f32), // sisa detik CepatGigit dan CepatJalan
    #[nserde(default)]
    hari_antar: u32, // hari terakhir pesanan harian diantar
    #[nserde(default)]
    pub pesanan_diantar: u32,
    #[nserde(default)]
    lubuk_dipancing: [u32; 2], // berapa kali hari ini
    #[nserde(default)]
    pub ternak: [u32; 2], // jumlah tiap TERNAK di kandang
    #[nserde(default)]
    pub pakan: f32, // sisa detik sampai bertelur, 0 kalau belum diberi makan
    #[nserde(default)]
    pub telur: [u32; 2], // yang belum diambil dari sarang
    #[nserde(default)]
    khasiat_masakan: (f32, f32), // sisa detik IkanBesar dan PanenLebih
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
            berat: Vec::new(),
            langkah: 0,
            hitung: 0,
            permintaan: Vec::new(),
            rumah: 0,
            hari_tamat: 0,
            hujan: (0.0, 0.0),
            khasiat: (0.0, 0.0),
            hari_antar: 0,
            pesanan_diantar: 0,
            lubuk_dipancing: [0; 2],
            ternak: [0; 2],
            pakan: 0.0,
            telur: [0; 2],
            khasiat_masakan: (0.0, 0.0),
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
        self.berat.resize(SEMUA.len(), Vec::new());
        // Ikan dari simpanan lama belum punya berat, dianggap ukuran sedang
        for b in SEMUA {
            let sedang = b.ikan().map(|i| i.berat_sedang().round() as u32);
            let ekor = sedang.map_or(0, |_| self.punya(b) as usize);
            self.berat[b as usize].resize(ekor, sedang.unwrap_or(0));
            self.berat[b as usize].sort_unstable();
        }
        self.obrolan.resize(warga::JUMLAH, 0);
        self.permintaan.resize(PERMINTAAN.len(), 0);
        self.langkah = self.langkah.min(LANGKAH.len());
        self.rumah = self.rumah.min(PERBAIKAN.len());
        self.bibit %= TANAMAN.len();
        self.ternak = self.ternak.map(|n| n.min(MUAT));
        for p in &mut self.petak {
            p.isi = p.isi.filter(|i| i.0 < TANAMAN.len() && i.1.is_finite());
        }
        self
    }

    pub fn punya(&self, b: Barang) -> u32 {
        self.bakul[b as usize]
    }
    pub fn tambah(&mut self, b: Barang, n: u32) {
        let gram = b.ikan().map_or(0, |i| i.berat_sedang().round() as u32);
        (0..n).for_each(|_| self.masukkan(b, gram));
    }
    fn masukkan(&mut self, b: Barang, gram: u32) {
        self.bakul[b as usize] += 1;
        if b.ikan().is_some() {
            let berat = &mut self.berat[b as usize];
            berat.insert(berat.partition_point(|&g| g <= gram), gram);
        }
    }
    /// Berat tiap ekor di bakul, dari yang paling ringan. Kosong kalau bukan ikan.
    pub fn berat(&self, b: Barang) -> &[u32] {
        &self.berat[b as usize]
    }

    /// Panjang ikan terbesar jenis ini. Nol kalau belum pernah dapat.
    pub fn rekor(&self, b: Barang) -> f32 {
        self.rekor[b as usize]
    }

    /// Ikan di album, beserta panjang rekornya. Barang hanyut tidak masuk hitungan.
    pub fn album(&self) -> impl Iterator<Item = (&'static Ikan, f32)> + '_ {
        IKAN.iter().filter(|i| !i.barang.hanyut()).map(|i| (i, self.rekor(i.barang)))
    }

    /// Memasukkan ikan ke bakul. Menghasilkan catatan kalau tangkapannya istimewa.
    pub fn catat_ikan(&mut self, b: Barang, ukuran: f32) -> Option<&'static str> {
        self.masukkan(b, b.ikan().map_or(0, |i| i.berat(ukuran).round() as u32));
        if !b.hanyut() {
            self.catat(Hal::Ikan);
        }
        let lama = self.rekor[b as usize];
        self.rekor[b as usize] = lama.max(ukuran);
        if b.hanyut() || ukuran <= lama {
            None
        } else if lama > 0.0 {
            Some("paling berat sejauh ini")
        } else if self.album().all(|(_, rekor)| rekor > 0.0) {
            Some("album ikanmu lengkap")
        } else {
            Some("baru di album")
        }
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

    fn sisa_khasiat(&mut self) -> [&mut f32; 4] {
        [&mut self.khasiat.0, &mut self.khasiat.1, &mut self.khasiat_masakan.0, &mut self.khasiat_masakan.1]
    }

    /// Sisa khasiat makanan. 0 = tidak ada, 1 = masih semenit atau lebih.
    pub fn khasiat(&self, k: Khasiat) -> f32 {
        let sisa = match k {
            Khasiat::CepatGigit => self.khasiat.0,
            Khasiat::CepatJalan => self.khasiat.1,
            Khasiat::IkanBesar => self.khasiat_masakan.0,
            Khasiat::PanenLebih => self.khasiat_masakan.1,
        };
        (sisa / LAMA_KHASIAT).min(1.0)
    }

    /// Makan. Ditolak kalau energi dan khasiatnya masih ada, supaya tidak terbuang.
    pub fn isi_perut(&mut self, energi: f32, khasiat: Khasiat, detik: f32) -> Result<(), &'static str> {
        if self.energi >= self.energi_penuh() && self.khasiat(khasiat) > 0.5 {
            return Err("Masih kenyang");
        }
        self.energi = (self.energi + energi).min(self.energi_penuh());
        let [a, b, c, d] = self.sisa_khasiat();
        let sisa = match khasiat {
            Khasiat::CepatGigit => a,
            Khasiat::CepatJalan => b,
            Khasiat::IkanBesar => c,
            Khasiat::PanenLebih => d,
        };
        *sisa = sisa.max(detik);
        Ok(())
    }

    /// Harga seekor ikan di warung. Kalau terasnya sudah jadi, ikannya bisa dijemur dulu dan lebih mahal.
    pub fn harga_ikan(&self, i: &Ikan, gram: u32) -> u32 {
        let harga = i.harga(gram);
        if self.rumah >= 2 { (harga * 12 / 10 + 50) / 100 * 100 } else { harga }
    }

    /// Harga `n` barang kalau dijual, ikan yang paling berat lebih dulu.
    /// Di pasar terapung harganya lebih bagus daripada di warung.
    pub fn harga_jual(&self, b: Barang, n: u32, pasar: bool) -> u32 {
        let n = n.min(self.punya(b));
        let harga = match b.ikan() {
            Some(i) => self.berat(b).iter().rev().take(n as usize).map(|&g| self.harga_ikan(i, g)).sum(),
            None => b.harga() * n,
        };
        if pasar { harga * 13 / 10 } else { harga }
    }

    /// Menjual `n` barang. Menghasilkan uang yang didapat.
    pub fn jual(&mut self, b: Barang, n: u32, pasar: bool) -> u32 {
        let n = n.min(self.punya(b));
        let dapat = self.harga_jual(b, n, pasar);
        self.bakul[b as usize] -= n;
        let sisa = self.berat(b).len().saturating_sub(n as usize);
        self.berat[b as usize].truncate(sisa);
        self.uang += dapat;
        dapat
    }

    pub fn beli(&mut self, d: &Dagangan) -> Result<(), &'static str> {
        if self.uang < d.harga {
            return Err("Uangmu belum cukup");
        }
        match d.isi {
            Isi::Bahan(b) => self.tambah(b, 1),
            Isi::Ternak(n) if self.ternak[n] >= MUAT => return Err("Kandangnya sudah penuh"),
            Isi::Ternak(n) => self.ternak[n] += 1,
            Isi::Makanan { energi, khasiat, .. } => self.isi_perut(energi, khasiat, LAMA_KHASIAT)?,
        }
        self.uang -= d.harga;
        Ok(())
    }

    pub fn malam(&self) -> bool {
        self.menit >= 18.0 * 60.0
    }

    /// Memajukan jam. Menghasilkan true kalau sudah tengah malam.
    pub fn maju(&mut self, dt: f32) -> bool {
        self.sisa_khasiat().into_iter().for_each(|s| *s = (*s - dt).max(0.0));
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

    /// Menumbuhkan tanaman yang sudah disiram. Menghasilkan petak yang gambarnya berganti.
    pub fn tumbuhkan(&mut self, dt: f32) -> Vec<usize> {
        let mut berganti = Vec::new();
        for (n, p) in self.petak.iter_mut().enumerate().filter(|(_, p)| p.basah && !p.matang()) {
            let lama = p.gambar();
            if let Some((_, umur)) = &mut p.isi {
                *umur += dt;
            }
            if p.gambar() != lama {
                berganti.push(n);
            }
        }
        berganti
    }

    /// Ganti hari. Tanaman yang sudah disiram selesai tumbuh selama tidur.
    pub fn tidur(&mut self, ketiduran: bool) {
        self.hari += 1;
        self.menit = BANGUN;
        self.energi = if ketiduran { ENERGI_KETIDURAN } else { self.energi_penuh() };
        self.hujan = (0.0, 0.0);
        if rand::gen_range(0.0, 1.0) < PELUANG_HUJAN {
            let mulai = rand::gen_range(6.5, 20.0) * 60.0;
            self.hujan = (mulai, (mulai + rand::gen_range(2.5, 6.0) * 60.0).min(TENGAH_MALAM));
        }
        self.sisa_khasiat().into_iter().for_each(|s| *s = 0.0);
        self.lubuk_dipancing = [0; 2];
        self.catat(Hal::Tidur);
        if self.rumah >= 1 {
            // Talang di atap baru menyiram kebun semalaman
            self.petak.iter_mut().filter(|p| p.isi.is_some()).for_each(|p| p.basah = true);
        }
        self.tumbuhkan(DETIK_SEHARI);
        self.maju_kandang(DETIK_SEHARI);
        if self.rumah >= 3 {
            TANAMAN.iter().for_each(|t| self.tambah(t.bibit, 1));
        }
    }

    /// Kabar dari rumah yang sudah diperbaiki dan pesanan hari ini, dibaca waktu bangun.
    pub fn kabar_pagi(&self) -> Vec<String> {
        let ada_tanaman = self.petak.iter().any(|p| p.isi.is_some());
        let rumah = match self.rumah {
            0 => None,
            1 | 2 => ada_tanaman.then_some("Talang di atap menyiram kebunmu semalaman"),
            _ => Some("Tetangga menaruh tiga bibit di teras"),
        };
        let telur = (self.telur.iter().sum::<u32>() > 0).then_some("Ada telur di kandang");
        rumah.into_iter().chain(telur).map(|r| alih(r).to_string()).chain(self.pesanan().map(|p| self.teks_pesanan(p))).collect()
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
                self.petak[n] = Petak { isi: Some((self.bibit, 0.0)), basah: false };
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
                let tambahan = (self.khasiat(Khasiat::PanenLebih) > 0.0) as u32;
                let hasil = (TANAMAN[t].hasil, HASIL_PANEN + tambahan);
                self.petak[n].basah = false;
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
    pub fn lengkap(&self, butuh: &[(Barang, u32)]) -> bool {
        butuh.iter().all(|&(b, n)| self.punya(b) >= n)
    }
    pub fn serahkan(&mut self, butuh: &[(Barang, u32)]) {
        for &(b, n) in butuh {
            self.bakul[b as usize] -= n;
            // Yang diberikan yang paling ringan, supaya yang besar tetap bisa dijual
            let berat = &mut self.berat[b as usize];
            berat.drain(..berat.len().min(n as usize));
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

    /// Pesanan hari ini, kalau belum diantar.
    pub fn pesanan(&self) -> Option<&'static Pesanan> {
        let ada = self.bab() >= BAB_PESANAN && self.hari_antar != self.hari;
        ada.then(|| &PESANAN[self.hari as usize % PESANAN.len()])
    }
    pub fn pesanan_siap(&self) -> Option<&'static Pesanan> {
        self.pesanan().filter(|p| self.lengkap(&[(p.barang, p.jumlah)]))
    }
    /// Menyerahkan pesanan. Menghasilkan bayarannya.
    pub fn antar_pesanan(&mut self) -> Option<u32> {
        let p = self.pesanan_siap()?;
        self.serahkan(&[(p.barang, p.jumlah)]);
        self.uang += p.bayaran();
        self.hari_antar = self.hari;
        self.pesanan_diantar += 1;
        Some(p.bayaran())
    }
    pub fn teks_pesanan(&self, p: &Pesanan) -> String {
        let bayar = crate::tampilan::rupiah(p.bayaran());
        rangkai("{1} memesan {2} {3}, dibayar {4}", &[&warga::NAMA[p.warga], &p.jumlah, &p.barang.nama().to_lowercase(), &bayar])
    }

    /// Dua lubuk hari ini, yang masih ada ikannya. Tempatnya berpindah tiap hari.
    pub fn lubuk(&self) -> impl Iterator<Item = (usize, Vec2)> + '_ {
        let (n, hari) = (LUBUK.len(), self.hari as usize);
        let tempat = [hari % n, (hari + 2 + hari / n % 3) % n];
        let ada = move |i: &usize| self.dapat(Hadiah::Jukung) && self.lubuk_dipancing[*i] < IKAN_LUBUK;
        (0..2).filter(ada).map(move |i| (i, LUBUK[tempat[i]]))
    }
    pub fn pancing_lubuk(&mut self, n: usize) {
        self.lubuk_dipancing[n] += 1;
    }

    /// Seberapa jauh jukung pedagang dari tempat mangkalnya. Sesudah pasar tutup mereka pergi ke hilir.
    pub fn pedagang(&self) -> Option<f32> {
        let sesudah = (self.menit - PASAR_TUTUP * 60.0).max(0.0) / 60.0;
        (self.tamat() && sesudah < 1.0).then_some(sesudah * 18.0)
    }

    /// Pasar terapung: tiap pagi, sesudah cerita tamat.
    pub fn pasar_buka(&self) -> bool {
        self.tamat() && self.menit < PASAR_TUTUP * 60.0
    }

    fn kemajuan(&self, butuh: Butuh) -> String {
        let satu = |&(b, n): &(Barang, u32)| format!("{} {}/{n}", b.nama().to_lowercase(), self.punya(b).min(n));
        butuh.iter().map(satu).collect::<Vec<_>>().join(", ")
    }

    /// Warga yang harus ditemui sekarang tapi sudah masuk rumah, jadi pemain perlu tidur dulu.
    pub fn sudah_pulang(&self) -> Option<usize> {
        match self.tugas()? {
            Tugas::Bicara(n) | Tugas::BicaraMalam(n) | Tugas::Antar(_, n) | Tugas::Bayar(_, n) if self.siap() => {
                (self.menit >= warga::PULANG[n] * 60.0).then_some(n)
            }
            _ => None,
        }
    }

    /// Tujuan sekarang beserta kemajuannya.
    pub fn teks_tujuan(&self) -> String {
        let Some(l) = LANGKAH.get(self.langkah) else {
            let pesanan = self.pesanan().filter(|p| self.menit < warga::PULANG[p.warga] * 60.0);
            return match pesanan {
                Some(p) => format!("{} ({}/{})", self.teks_pesanan(p), self.punya(p.barang).min(p.jumlah), p.jumlah),
                None => alih(PASAR_BUKA).to_string(),
            };
        };
        if let Some(n) = self.sudah_pulang() {
            return rangkai("{1} sudah pulang. Tidur dulu di rumah Abah, temui lagi besok", &[&warga::NAMA[n]]);
        }
        let maju = match l.tugas {
            Tugas::Hitung(_, n) if n > 1 => format!(" ({}/{n})", self.hitung.min(n)),
            Tugas::Antar(butuh, _) => format!(" ({})", self.kemajuan(butuh)),
            Tugas::Bayar(n, _) if self.uang < n => rangkai(" (perlu {1})", &[&crate::tampilan::rupiah(n)]),
            Tugas::Kumpul(n) => rangkai(" (kurang {1})", &[&crate::tampilan::rupiah(n.saturating_sub(self.uang))]),
            _ => String::new(),
        };
        format!("{}{maju}", alih(l.tujuan))
    }
    pub fn teks_minta(&self, n: usize) -> String {
        format!("{} ({})", alih(PERMINTAAN[n].nama), self.kemajuan(PERMINTAAN[n].butuh))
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
        assert_eq!((d.kerja_di(0), d.petak[0].kabar()), (Some(Kerja::Siram), Some(Kabar::Kering)));
        d.kerjakan(0, Kerja::Siram).unwrap();
        assert_eq!((d.kerja_di(0), d.petak[0].kabar()), (None, Some(Kabar::Tumbuh(30))));
        assert!(d.tumbuhkan(14.5).is_empty());
        assert_eq!(d.tumbuhkan(1.0), [0]);
        assert_eq!((d.petak[0].gambar(), d.petak[0].kabar()), (Some("cabai2"), Some(Kabar::Tumbuh(15))));
        assert_eq!(d.tumbuhkan(20.0), [0]);
        assert_eq!(d.petak[0].kabar(), Some(Kabar::Siap));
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
        assert_eq!(d.petak[0].isi, Some((0, 0.0)));
    }

    #[test]
    fn tanaman_siap_dalam_semenit_atau_sesudah_tidur() {
        assert!(TANAMAN.iter().all(|t| (30.0..=60.0).contains(&t.detik)));
        let mut d = Dunia::baru();
        d.kerjakan(0, Kerja::Tanam).unwrap();
        d.kerjakan(0, Kerja::Siram).unwrap();
        d.tidur(false);
        assert_eq!(d.kerja_di(0), Some(Kerja::Panen));
        d.kerjakan(0, Kerja::Panen).unwrap();
        d.kerjakan(0, Kerja::Tanam).unwrap();
        assert_eq!(d.kerja_di(0), Some(Kerja::Siram), "tanaman baru harus disiram lagi");
    }

    #[test]
    fn ikan_dijual_menurut_beratnya() {
        let mut d = Dunia::baru();
        for cm in [80.0, 40.0, 60.0] {
            d.catat_ikan(Patin, cm);
        }
        let harga = |cm| Patin.ikan().unwrap().harga(Patin.ikan().unwrap().berat(cm).round() as u32);
        assert_eq!(d.harga_jual(Patin, 9, false), harga(40.0) + harga(60.0) + harga(80.0));
        assert_eq!(d.harga_jual(Patin, 1, true), harga(80.0) * 13 / 10);
        d.serahkan(&[(Patin, 1)]);
        assert_eq!(d.jual(Patin, 1, false), harga(80.0));
        assert_eq!(d.jual(Patin, 5, false), harga(60.0));
        assert_eq!((d.punya(Patin), d.berat(Patin).len(), d.jual(Patin, 1, false)), (0, 0, 0));
    }

    #[test]
    fn ikan_dan_kebun_dari_simpanan_lama_masih_dipakai() {
        let mut d = Dunia::baru();
        d.tambah(Haruan, 3);
        d.petak[2] = Petak { isi: Some((1, 7.0)), basah: true };
        let teks = d.serialize_json();
        let (awal, akhir) = (teks.find("\"berat\"").unwrap(), teks.find("\"langkah\"").unwrap());
        let lama = format!("{}{}", &teks[..awal], &teks[akhir..]).replace("[1,7.0]", "[1,2]").replace("[1,7]", "[1,2]");
        assert!(lama.contains("[1,2]"));
        let d = Dunia::deserialize_json(&lama).unwrap().rapikan();
        assert_eq!((d.punya(Haruan), d.berat(Haruan).len(), d.petak[2].isi), (3, 3, Some((1, 2.0))));
    }

    #[test]
    fn bibit_habis_pindah_ke_jenis_lain() {
        let mut d = Dunia::baru();
        for n in 0..14 {
            d.energi = 100.0;
            d.kerjakan(n, Kerja::Tanam).unwrap();
        }
        assert_eq!(d.kerja_di(14), None);
        assert_eq!(d.petak[13].isi, Some((2, 0.0)));
    }

    #[test]
    fn energi_habis_tidak_mengubah_apa_pun() {
        let mut d = Dunia::baru();
        d.energi = 0.0;
        assert_eq!(d.kerjakan(0, Kerja::Tanam), Err(()));
        assert!(d.petak[0].isi.is_none() && d.punya(BibitCabai) == 6);
        d.petak[0] = Petak { isi: Some((0, DETIK_SEHARI)), basah: true };
        assert_eq!(d.kerjakan(0, Kerja::Panen), Ok(Some((Cabai, HASIL_PANEN))), "panen tidak butuh energi");
    }

    /// Paling banyak sekitar 45 lemparan dalam sehari.
    #[test]
    fn energi_cukup_untuk_mancing_seharian() {
        let mut d = Dunia::baru();
        d.tidur(true);
        assert!((0..45).all(|_| d.pakai_energi(ENERGI_MANCING)));
    }

    #[test]
    fn pesanan_harian_sekali_sehari() {
        let mut d = Dunia::baru();
        assert!(d.pesanan().is_none(), "prolog belum ada pesanan");
        d.langkah = LANGKAH.len();
        for _ in 0..PESANAN.len() {
            let p = d.pesanan().unwrap();
            assert!(d.antar_pesanan().is_none());
            d.tambah(p.barang, p.jumlah);
            assert!(p.bayaran() > d.harga_jual(p.barang, p.jumlah, true), "{p:?} lebih baik dijual ke pasar");
            let uang = d.uang;
            assert_eq!(d.antar_pesanan(), Some(p.bayaran()));
            assert_eq!((d.uang, d.punya(p.barang)), (uang + p.bayaran(), 0));
            assert!(d.pesanan().is_none() && d.antar_pesanan().is_none());
            d.tidur(false);
            assert_ne!(d.pesanan().unwrap().warga, p.warga, "warganya bergiliran");
        }
        assert_eq!(d.pesanan_diantar as usize, PESANAN.len());
    }

    #[test]
    fn lubuk_dua_sehari_dan_bisa_habis() {
        let mut d = Dunia::baru();
        assert_eq!(d.lubuk().count(), 0, "belum punya jukung");
        d.langkah = LANGKAH.len();
        for _ in 0..40 {
            let l: Vec<_> = d.lubuk().collect();
            assert!(l.len() == 2 && l[0].1 != l[1].1);
            d.tidur(false);
        }
        (0..IKAN_LUBUK).for_each(|_| d.pancing_lubuk(0));
        assert_eq!(d.lubuk().map(|l| l.0).collect::<Vec<_>>(), [1]);
        d.tidur(false);
        assert_eq!(d.lubuk().count(), 2);
    }

    #[test]
    fn khasiat_makanan_semenit() {
        let mut d = Dunia::baru();
        d.beli(&DAGANGAN[4]).unwrap();
        assert_eq!((d.khasiat(Khasiat::CepatJalan), d.khasiat(Khasiat::CepatGigit)), (1.0, 0.0));
        assert!(d.beli(&DAGANGAN[4]).is_err(), "masih kenyang, uang jangan terpotong");
        assert_eq!(d.uang, 12_000);
        d.maju(40.0);
        d.beli(&DAGANGAN[4]).unwrap();
        d.maju(59.0);
        assert!(d.khasiat(Khasiat::CepatJalan) > 0.0);
        d.maju(2.0);
        assert_eq!(d.khasiat(Khasiat::CepatJalan), 0.0);
    }

    #[test]
    fn rumah_yang_diperbaiki_ada_manfaatnya() {
        let mut d = Dunia::baru();
        d.tambah(Patin, 1);
        d.petak[0].isi = Some((0, 0.0));
        d.tidur(false);
        assert!(!d.petak[0].matang() && d.kabar_pagi().is_empty());
        d.rumah = 1;
        d.tidur(false);
        assert!(d.petak[0].matang() && d.kabar_pagi().len() == 1);
        assert_eq!((d.harga_jual(Patin, 1, false), d.punya(BibitCabai)), (35_000, 6));
        d.rumah = 3;
        d.tidur(false);
        assert_eq!((d.harga_jual(Patin, 1, false), d.punya(BibitCabai)), (42_000, 7));
    }

    #[test]
    fn jual_beli_di_warung() {
        let mut d = Dunia::baru();
        d.tambah(Haruan, 2);
        assert_eq!(d.jual(Haruan, 5, false), 36_000);
        assert_eq!((d.uang, d.punya(Haruan)), (51_000, 0));
        d.beli(&DAGANGAN[0]).unwrap();
        assert_eq!((d.uang, d.punya(BibitCabai)), (48_000, 7));
        d.energi = 90.0;
        d.beli(&DAGANGAN[3]).unwrap();
        assert_eq!((d.uang, d.energi), (41_000, 100.0));
        d.uang = 100;
        assert!(d.beli(&DAGANGAN[4]).is_err());
        assert_eq!(d.uang, 100);
    }

    #[test]
    fn semua_tanaman_menguntungkan() {
        for t in &TANAMAN {
            let modal = DAGANGAN.iter().find(|d| matches!(d.isi, Isi::Bahan(b) if b == t.bibit)).unwrap().harga;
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
        assert_eq!((e.bakul, e.rekor, e.berat), (d.bakul, d.rekor, d.berat));
    }

    #[test]
    fn simpanan_hari_ketiga_masih_bisa_dibaca() {
        let baru = Dunia::baru().serialize_json();
        let lama = format!("{}}}", &baru[..baru.find(",\"berat\"").unwrap()]);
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
                    for &(b, _) in butuh {
                        d.jual(b, u32::MAX, false);
                    }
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
    fn disuruh_tidur_kalau_yang_dituju_sudah_pulang() {
        let mut d = Dunia::baru();
        d.langkah = LANGKAH.iter().position(|l| matches!(l.tugas, Tugas::Antar(..))).unwrap();
        d.menit = 22.0 * 60.0;
        assert_eq!(d.sudah_pulang(), None, "cabainya belum ada, masih bisa dicari");
        d.tambah(Cabai, 5);
        assert_eq!(d.sudah_pulang(), Some(warga::IMAH));
        assert!(d.teks_tujuan().starts_with("Acil Imah sudah pulang"));
        d.tidur(false);
        assert!(d.sudah_pulang().is_none() && d.siap());
    }

    #[test]
    fn album_terisi_sampai_lengkap() {
        let mut d = Dunia::baru();
        assert_eq!((d.album().count(), d.catat_ikan(Sandal, 25.0)), (7, None));
        assert_eq!(d.catat_ikan(Patin, 60.0), Some("baru di album"));
        assert_eq!(d.catat_ikan(Patin, 50.0), None);
        assert_eq!(d.catat_ikan(Patin, 70.0), Some("paling berat sejauh ini"));
        let sisa = [Seluang, Sapat, Papuyu, Haruan, Baung, Tapah].map(|b| d.catat_ikan(b, 10.0));
        assert_eq!((sisa[4], sisa[5]), (Some("baru di album"), Some("album ikanmu lengkap")));
        assert_eq!(d.rekor(Patin), 70.0);
        assert!(d.album().all(|(i, _)| !i.cerita().is_empty()));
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
