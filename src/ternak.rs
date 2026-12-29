//! Kandang di samping kebun: ayam kampung dan itik Alabio, telurnya, dan gerak-gerik mereka.

use crate::barang::Barang::{self, *};
use crate::dunia::{Dunia, Kabar};
use crate::gambar::Atlas;
use crate::peta::{iso, Kamera};
use crate::suara::Bunyi;
use macroquad::prelude::*;

/// Sama dengan KANDANG di seni/peta.js.
pub const KANDANG: Rect = Rect::new(2.6, 17.5, 3.0, 1.5);
/// Tempat hewannya berkeliaran, di depan rumah-rumahan dan sarangnya.
const HALAMAN: Rect = Rect::new(2.95, 18.25, 2.35, 0.5);
const PINTU: Vec2 = vec2(3.35, 18.45);
const LAJU: f32 = 0.55;
pub const MUAT: u32 = 3; // tiap jenis
const LAMA_BERTELUR: f32 = 60.0; // detik sesudah diberi makan

pub struct Ternak {
    pub nama: &'static str,
    pub gambar: &'static str,
    pub telur: Barang,
}

/// Nomornya dipakai di simpanan pemain.
pub static TERNAK: [Ternak; 2] = [
    Ternak { nama: "Ayam", gambar: "ayam", telur: TelurAyam },
    Ternak { nama: "Itik", gambar: "itik", telur: TelurItik },
];

impl Dunia {
    pub fn jumlah_ternak(&self) -> u32 {
        self.ternak.iter().sum()
    }

    /// None kalau kandangnya kosong. Kering berarti lapar, Siap berarti ada telur.
    pub fn kabar_kandang(&self) -> Option<Kabar> {
        (self.jumlah_ternak() > 0).then_some(match self.pakan {
            _ if self.telur.iter().sum::<u32>() > 0 => Kabar::Siap,
            sisa if sisa > 0.0 => Kabar::Tumbuh(sisa.ceil() as u32),
            _ => Kabar::Kering,
        })
    }

    /// Dedak dulu, baru jagung dari kebun. Sekali beri makan cukup untuk semuanya.
    pub fn punya_pakan(&self) -> Option<Barang> {
        [Dedak, Jagung].into_iter().find(|&b| self.punya(b) > 0)
    }

    pub fn beri_makan(&mut self) -> Option<Barang> {
        let b = self.punya_pakan()?;
        self.serahkan(&[(b, 1)]);
        self.pakan = LAMA_BERTELUR;
        Some(b)
    }

    /// True kalau baru saja bertelur.
    pub fn maju_kandang(&mut self, dt: f32) -> bool {
        if self.pakan <= 0.0 {
            return false;
        }
        self.pakan = (self.pakan - dt).max(0.0);
        if self.pakan == 0.0 {
            self.telur = self.ternak;
        }
        self.pakan == 0.0
    }

    /// Memindahkan telur ke bakul. Menghasilkan jumlah tiap jenisnya.
    pub fn ambil_telur(&mut self) -> [u32; 2] {
        let telur = std::mem::take(&mut self.telur);
        for (t, n) in TERNAK.iter().zip(telur) {
            self.tambah(t.telur, n);
        }
        telur
    }
}

struct Hewan {
    jenis: usize,
    gambar: &'static str, // tanpa nomor posenya
    posisi: Vec2,
    tujuan: Vec2,
    jeda: f32, // detik sebelum berjalan lagi
    mematuk: bool,
    kanan: bool,
    jarak: f32,
}

impl Hewan {
    fn baru(jenis: usize, nomor: usize) -> Self {
        let posisi = titik_acak();
        let gambar = if jenis == 0 { ["ayamA", "ayamB", "ayamC"][nomor % 3] } else { "itik" };
        Self { jenis, gambar, posisi, tujuan: posisi, jeda: rand::gen_range(0.0, 3.0), mematuk: false, kanan: nomor.is_multiple_of(2), jarak: 0.0 }
    }

    fn maju(&mut self, dt: f32, malam: bool) {
        if malam {
            self.tujuan = PINTU;
            self.jeda = 0.0;
        }
        let arah = self.tujuan - self.posisi;
        if arah.length() < 0.04 {
            self.jeda -= dt;
            if self.jeda <= 0.0 && !malam {
                self.tujuan = titik_acak();
                self.jeda = rand::gen_range(1.2, 4.5);
                self.mematuk = rand::gen_range(0.0, 1.0) < 0.6;
            }
            return;
        }
        let langkah = arah.clamp_length_max(LAJU * dt);
        self.posisi += langkah;
        self.jarak += langkah.length();
        self.kanan = iso(arah).x > 0.0;
    }

    fn nama_pose(&self) -> String {
        let jalan = self.tujuan.distance(self.posisi) >= 0.04;
        let pose = match (jalan, self.mematuk) {
            (true, _) => (self.jarak * 9.0) as u32 % 2,
            (false, true) => if ((self.jeda * 3.2) as u32).is_multiple_of(3) { 0 } else { 2 },
            _ => 0,
        };
        format!("{}{pose}", self.gambar)
    }
}

fn titik_acak() -> Vec2 {
    vec2(rand::gen_range(HALAMAN.x, HALAMAN.right()), rand::gen_range(HALAMAN.y, HALAMAN.bottom()))
}

/// Hewan yang kelihatan di peta. Jumlahnya mengikuti `Dunia::ternak`.
#[derive(Default)]
pub struct Kawanan {
    isi: Vec<Hewan>,
    malam: bool,
    jeda_bunyi: f32,
}

impl Kawanan {
    pub fn maju(&mut self, dt: f32, d: &Dunia, tokoh: Vec2) {
        for (jenis, &jumlah) in d.ternak.iter().enumerate() {
            let ada = self.isi.iter().filter(|h| h.jenis == jenis).count();
            self.isi.extend((ada..jumlah as usize).map(|n| Hewan::baru(jenis, n)));
        }
        self.isi.retain(|h| d.ternak[h.jenis] > 0);
        let malam = d.malam();
        if self.malam && !malam {
            self.isi.iter_mut().for_each(|h| (h.tujuan, h.jeda) = (titik_acak(), rand::gen_range(0.5, 3.0)));
        }
        self.malam = malam;
        self.isi.iter_mut().for_each(|h| h.maju(dt, malam));

        self.jeda_bunyi -= dt;
        let dekat = 1.0 - tokoh.distance(KANDANG.center()) / 6.0;
        if self.jeda_bunyi <= 0.0 && dekat > 0.0 && !malam && !self.isi.is_empty() {
            self.jeda_bunyi = rand::gen_range(4.0, 10.0);
            self.bersuara(dekat * 0.6);
        }
    }

    /// Salah satu hewannya berbunyi.
    pub fn bersuara(&self, keras: f32) {
        if let Some(h) = self.isi.get(rand::rand() as usize % self.isi.len().max(1)) {
            let b = if h.jenis == 0 { Bunyi::Ayam } else { Bunyi::Itik };
            b.nada(rand::gen_range(0.9, 1.12), keras);
        }
    }

    /// Semuanya berebut ke palungan.
    pub fn makan(&mut self) {
        for (n, h) in self.isi.iter_mut().enumerate() {
            h.tujuan = vec2(4.62 + n as f32 * 0.15, 18.22 + (n % 2) as f32 * 0.16);
            h.jeda = rand::gen_range(4.0, 6.0);
            h.mematuk = true;
        }
    }

    pub fn gambar(&self, kamera: &Kamera, atlas: &Atlas) {
        let z = kamera.zoom();
        // Malam hari yang sudah sampai di pintu tidur di dalam
        let luar = |h: &&Hewan| !(self.malam && h.posisi.distance(PINTU) < 0.06);
        let mut urut: Vec<&Hewan> = self.isi.iter().filter(luar).collect();
        urut.sort_by(|a, b| (a.posisi.x + a.posisi.y).total_cmp(&(b.posisi.x + b.posisi.y)));
        for h in urut {
            let kaki = kamera.ke_layar(iso(h.posisi));
            draw_ellipse(kaki.x, kaki.y, 9.0 * z, 3.6 * z, 0.0, Color::new(0.18, 0.31, 0.31, 0.38));
            atlas.gambar_cermin(&h.nama_pose(), kaki, 0.82 * z, h.kanan);
        }
    }
}

#[cfg(test)]
mod tes {
    use super::*;
    use crate::dunia::{Isi, DAGANGAN};

    fn beli(d: &mut Dunia, jenis: usize) -> Result<(), &'static str> {
        d.beli(DAGANGAN.iter().find(|b| matches!(b.isi, Isi::Ternak(j) if j == jenis)).unwrap())
    }

    #[test]
    fn dari_beli_sampai_telur() {
        let mut d = Dunia::baru();
        assert_eq!((d.kabar_kandang(), beli(&mut d, 0)), (None, Err("Uangmu belum cukup")));
        d.uang = 1_000_000;
        beli(&mut d, 0).unwrap();
        beli(&mut d, 0).unwrap();
        beli(&mut d, 1).unwrap();
        assert_eq!((d.ternak, d.kabar_kandang(), d.beri_makan()), ([2, 1], Some(Kabar::Kering), None));
        d.tambah(Jagung, 1);
        assert_eq!((d.beri_makan(), d.punya(Jagung), d.kabar_kandang()), (Some(Jagung), 0, Some(Kabar::Tumbuh(60))));
        assert!(!d.maju_kandang(59.0) && d.maju_kandang(2.0) && !d.maju_kandang(2.0));
        assert_eq!((d.kabar_kandang(), d.ambil_telur()), (Some(Kabar::Siap), [2, 1]));
        assert_eq!((d.punya(TelurAyam), d.punya(TelurItik), d.kabar_kandang()), (2, 1, Some(Kabar::Kering)));
    }

    #[test]
    fn dedak_dipakai_dulu_dan_tidur_membuat_bertelur() {
        let mut d = Dunia::baru();
        (d.ternak, d.uang) = ([0, 1], 0);
        d.tambah(Jagung, 1);
        d.tambah(Dedak, 1);
        assert_eq!(d.beri_makan(), Some(Dedak));
        d.tidur(false);
        assert_eq!(d.kabar_kandang(), Some(Kabar::Siap));
        assert!(d.kabar_pagi().iter().any(|k| k.contains("telur")));
    }

    #[test]
    fn kandang_ada_batasnya() {
        let mut d = Dunia::baru();
        d.uang = 1_000_000;
        (0..MUAT).for_each(|_| beli(&mut d, 1).unwrap());
        let uang = d.uang;
        assert!(beli(&mut d, 1).is_err() && d.uang == uang && beli(&mut d, 0).is_ok());
    }

    /// Seekor pun sudah untung, dan harga belinya kembali dalam 15 kali bertelur.
    #[test]
    fn memelihara_ternak_menguntungkan() {
        let harga = |cari: &dyn Fn(&Isi) -> bool| DAGANGAN.iter().find(|b| cari(&b.isi)).unwrap().harga;
        let dedak = harga(&|i| matches!(i, Isi::Bahan(Dedak)));
        for (n, t) in TERNAK.iter().enumerate() {
            let beli = harga(&|i| matches!(i, Isi::Ternak(j) if *j == n));
            assert!(t.telur.harga() > dedak && beli <= t.telur.harga() * 15);
        }
    }

    #[test]
    fn halaman_di_dalam_kandang() {
        assert!(KANDANG.contains(HALAMAN.point()) && KANDANG.contains(vec2(HALAMAN.right(), HALAMAN.bottom())));
    }
}
