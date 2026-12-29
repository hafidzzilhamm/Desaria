//! Semua barang yang bisa masuk bakul, dan sifat ikannya.
//! Barang baru ditambah di akhir: urutannya dipakai di simpanan pemain.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Barang {
    Seluang,
    Sapat,
    Papuyu,
    Haruan,
    Baung,
    Patin,
    Sandal,
    Cabai,
    Terong,
    Jagung,
    BibitCabai,
    BibitTerong,
    BibitJagung,
    Kain,
    Plastik,
    Botol,
    Sampah,
    Tapah,
    TelurAyam,
    TelurItik,
    Dedak,
    JagungBakar,
    SeluangGoreng,
    TelurDadar,
    TelurAsin,
    PapuyuBaubar,
    GanganHaruan,
}
use crate::bahasa::{self, alih, rangkai};
use Barang::*;

pub const SEMUA: [Barang; 27] = [
    Seluang, Sapat, Papuyu, Haruan, Baung, Patin, Sandal, Cabai, Terong, Jagung, BibitCabai,
    BibitTerong, BibitJagung, Kain, Plastik, Botol, Sampah, Tapah, TelurAyam, TelurItik, Dedak,
    JagungBakar, SeluangGoreng, TelurDadar, TelurAsin, PapuyuBaubar, GanganHaruan,
];

impl Barang {
    pub fn nama(self) -> &'static str {
        alih(match self {
            Seluang => "Seluang",
            Sapat => "Sapat",
            Papuyu => "Papuyu",
            Haruan => "Haruan",
            Baung => "Baung",
            Patin => "Patin",
            Sandal => "Sandal hanyut",
            Cabai => "Cabai",
            Terong => "Terong",
            Jagung => "Jagung",
            BibitCabai => "Bibit cabai",
            BibitTerong => "Bibit terong",
            BibitJagung => "Bibit jagung",
            Kain => "Kain bekas",
            Plastik => "Plastik bekas",
            Botol => "Botol bekas",
            Sampah => "Sampah",
            Tapah => "Tapah",
            TelurAyam => "Telur ayam",
            TelurItik => "Telur itik",
            Dedak => "Dedak",
            JagungBakar => "Jagung bakar",
            SeluangGoreng => "Seluang goreng",
            TelurDadar => "Telur dadar",
            TelurAsin => "Telur asin",
            PapuyuBaubar => "Papuyu baubar",
            GanganHaruan => "Gangan haruan",
        })
    }

    /// Harga jual di warung, dalam rupiah. Untuk ikan ini harga ukuran sedang, lihat `Ikan::harga`.
    pub fn harga(self) -> u32 {
        match self {
            Seluang => 2_000,
            Sapat => 4_000,
            Papuyu => 7_000,
            Haruan => 18_000,
            Baung => 22_000,
            Patin => 35_000,
            Sandal => 500,
            Cabai => 2_500,
            Terong => 3_500,
            Jagung => 4_500,
            BibitCabai => 1_000,
            BibitTerong => 1_500,
            BibitJagung => 2_000,
            Kain => 1_500,
            Plastik => 300,
            Botol => 1_000,
            Sampah => 200,
            Tapah => 60_000,
            TelurAyam => 2_500,
            TelurItik => 3_500,
            Dedak => 1_000,
            JagungBakar => 7_000,
            SeluangGoreng => 6_000,
            TelurDadar => 5_500,
            TelurAsin => 8_000,
            PapuyuBaubar => 12_500,
            GanganHaruan => 18_500,
        }
    }

    /// Data ikannya, kalau barang ini ikan.
    pub fn ikan(self) -> Option<&'static Ikan> {
        IKAN.iter().find(|i| i.barang == self && !self.hanyut())
    }

    /// Bukan ikan, tapi bisa tersangkut di kail.
    pub fn hanyut(self) -> bool {
        matches!(self, Sandal | Kain | Plastik | Botol | Sampah)
    }

    /// Bekal bertani, tidak ikut dijual supaya tidak terjual tak sengaja.
    pub fn bekal(self) -> bool {
        matches!(self, BibitCabai | BibitTerong | BibitJagung | Dedak)
    }

    /// Nama gambarnya di atlas.
    pub fn gambar(self) -> &'static str {
        match self {
            Seluang => "seluang",
            Sapat => "sapat",
            Papuyu => "papuyu",
            Haruan => "haruan",
            Baung => "baung",
            Patin => "patin",
            Sandal => "sandal",
            Cabai => "cabai",
            Terong => "terong",
            Jagung => "jagung",
            BibitCabai => "bibitCabai",
            BibitTerong => "bibitTerong",
            BibitJagung => "bibitJagung",
            Kain => "kain",
            Plastik => "plastik",
            Botol => "botol",
            Sampah => "sampah",
            Tapah => "tapah",
            TelurAyam => "telurAyam",
            TelurItik => "telurItik",
            Dedak => "dedak",
            JagungBakar => "jagungBakar",
            SeluangGoreng => "seluangGoreng",
            TelurDadar => "telurDadar",
            TelurAsin => "telurAsin",
            PapuyuBaubar => "papuyuBaubar",
            GanganHaruan => "ganganHaruan",
        }
    }
}

pub struct Ikan {
    pub barang: Barang,
    pub panjang: (f32, f32), // cm
    gemuk: (f32, f32),       // a dan b di rumus berat = a x panjang^b
    pub kuat: f32,           // 0 mudah ditarik, 1 paling melawan
    siang: f32,              // peluang relatif
    malam: f32,
}

const fn ikan(barang: Barang, panjang: (f32, f32), gemuk: (f32, f32), kuat: f32, siang: f32, malam: f32) -> Ikan {
    Ikan { barang, panjang, gemuk, kuat, siang, malam }
}

const fn hanyut(barang: Barang, panjang: f32, peluang: f32) -> Ikan {
    ikan(barang, (panjang, panjang), (0.0, 1.0), 0.0, peluang, peluang)
}

/// Panjang dan beratnya mengikuti ikan asli. Angka `gemuk` haruan, baung, dan patin dari FishBase,
/// papuyu dari penelitian di rawa Mahakam, sapat dihitung dari ikan tangkapan di rawa Kabupaten Banjar.
/// Seluang dan tapah memakai angka perkiraan untuk ikan sebentuk.
/// Barang hanyut semuanya sekitar 1 dari 10 lemparan. Urutannya sama dengan lembar ikan di seni/bangun.js.
pub static IKAN: [Ikan; 12] = [
    ikan(Seluang, (6.0, 14.0), (0.008, 3.02), 0.05, 30.0, 14.0),
    ikan(Sapat, (9.0, 18.0), (0.0196, 3.0), 0.2, 24.0, 12.0),
    ikan(Papuyu, (10.0, 20.0), (0.0151, 3.06), 0.4, 20.0, 14.0),
    ikan(Haruan, (25.0, 60.0), (0.00912, 2.97), 0.7, 13.0, 10.0),
    ikan(Baung, (25.0, 55.0), (0.01, 2.96), 0.75, 3.0, 34.0),
    ikan(Patin, (40.0, 90.0), (0.00457, 3.09), 1.0, 5.0, 11.0),
    hanyut(Sandal, 26.0, 5.0),
    hanyut(Kain, 24.0, 1.5),
    hanyut(Plastik, 20.0, 1.5),
    hanyut(Botol, 24.0, 1.5),
    hanyut(Sampah, 22.0, 1.5),
    ikan(Tapah, (70.0, 140.0), (0.005, 3.0), 1.15, 0.0, 0.0), // hanya di lubuk, lihat `pilih_ikan`
];

impl Ikan {
    /// Berat dalam gram.
    pub fn berat(&self, panjang: f32) -> f32 {
        self.gemuk.0 * panjang.powf(self.gemuk.1)
    }

    /// Berat ikan ukuran sedang, patokan harganya.
    pub fn berat_sedang(&self) -> f32 {
        let (kecil, besar) = self.panjang;
        self.berat(kecil + (besar - kecil) * 0.55)
    }

    /// Harga jual di warung menurut beratnya, dibulatkan ke seratus rupiah.
    pub fn harga(&self, gram: u32) -> u32 {
        let harga = self.barang.harga() as f32 * gram as f32 / self.berat_sedang();
        (harga / 100.0).round().max(1.0) as u32 * 100
    }

    /// Kapan paling mudah didapat, untuk album.
    pub fn waktu(&self) -> &'static str {
        alih(match self.siang / self.malam {
            _ if self.barang == Tapah => "Hanya di lubuk sungai",
            n if n > 1.6 => "Banyak di siang hari",
            n if n < 0.6 => "Banyak di malam hari",
            _ => "Ada siang dan malam",
        })
    }

    /// Sebaris cerita di album, atau celetukan waktu barang hanyut terangkat.
    pub fn cerita(&self) -> &'static str {
        alih(match self.barang {
            Seluang => "Enak digoreng garing",
            Sapat => "Sering dijadikan ikan asin",
            Papuyu => "Bisa merayap di darat",
            Haruan => "Lauk ketupat Kandangan",
            Baung => "Berkumis, tidak bersisik",
            Patin => "Gemuk, gurih dibakar",
            Tapah => "Raja lubuk, rakus sekali",
            Sandal => "Punya siapa, nah?",
            Kain => "Lepas dari jemuran orang hulu.",
            Plastik => "Kukira tadi ikan besar.",
            Botol => "Kosong. Tidak ada suratnya.",
            Sampah => "Daripada dibiarkan di sungai.",
            _ => "",
        })
    }

    /// "Patin besar", "Patin", atau "Patin kecil", dibanding ikan sejenisnya.
    pub fn sebutan(&self, panjang: f32) -> String {
        let (kecil, besar) = self.panjang;
        let nama = self.barang.nama();
        match (panjang - kecil) / (besar - kecil) {
            _ if self.barang.hanyut() => nama.to_string(),
            n if n < 0.3 => rangkai("{1} kecil", &[&nama]),
            n if n > 0.7 => rangkai("{1} besar", &[&nama]),
            _ => nama.to_string(),
        }
    }
}

/// 85 menjadi "85 gram", 1400 menjadi "1,4 kg".
pub fn tulis_berat(gram: f32) -> String {
    let gram = gram.round().max(1.0);
    if gram < 1000.0 {
        return rangkai("{1} gram", &[&gram]);
    }
    let kilo = format!("{:.1} kg", gram / 1000.0);
    if bahasa::inggris() { kilo } else { kilo.replace('.', ",") }
}

/// Versi pendek untuk kotak yang sempit: "85 g" atau "1,4 kg".
pub fn singkat_berat(gram: u32) -> String {
    if gram < 1000 { format!("{} g", gram.max(1)) } else { tulis_berat(gram as f32) }
}

/// Memilih ikan. `acak` antara 0 dan 1. Di lubuk hanya ada ikan besar, seperempatnya tapah.
pub fn pilih_ikan(malam: bool, lubuk: bool, acak: f32) -> &'static Ikan {
    let biasa = |i: &Ikan| if malam { i.malam } else { i.siang };
    let besar = |i: &&Ikan| i.kuat >= 0.7 && i.barang != Tapah;
    let bobot = |i: &Ikan| match i.barang {
        _ if !lubuk => biasa(i),
        Tapah => IKAN.iter().filter(besar).map(biasa).sum::<f32>() / 3.0,
        _ if besar(&i) => biasa(i),
        _ => 0.0,
    };
    let mut sisa = acak * IKAN.iter().map(bobot).sum::<f32>();
    for i in &IKAN {
        sisa -= bobot(i);
        if sisa <= 0.0 {
            return i;
        }
    }
    &IKAN[0]
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn berat_ikan_masuk_akal() {
        let rentang = |b: Barang| {
            let i = IKAN.iter().find(|i| i.barang == b).unwrap();
            (tulis_berat(i.berat(i.panjang.0)), tulis_berat(i.berat(i.panjang.1)))
        };
        let sama = |b, kecil: &str, besar: &str| assert_eq!(rentang(b), (kecil.to_string(), besar.to_string()));
        sama(Seluang, "2 gram", "23 gram");
        sama(Sapat, "14 gram", "114 gram");
        sama(Papuyu, "17 gram", "145 gram");
        sama(Haruan, "129 gram", "1,7 kg");
        sama(Baung, "137 gram", "1,4 kg");
        sama(Patin, "408 gram", "5,0 kg");
        sama(Tapah, "1,7 kg", "13,7 kg");
        assert_eq!(tulis_berat(999.7), "1,0 kg");
    }

    #[test]
    fn harga_ikan_ikut_berat() {
        for i in IKAN.iter().filter(|i| !i.barang.hanyut()) {
            let harga = |panjang: f32| i.harga(i.berat(panjang).round() as u32);
            assert!(harga(i.panjang.0) * 5 < harga(i.panjang.1));
            assert_eq!(i.harga(i.berat_sedang().round() as u32).abs_diff(i.barang.harga()) / 500, 0);
        }
        assert_eq!(Patin.ikan().unwrap().harga(5000), 85_200);
        assert!(Sandal.ikan().is_none() && Cabai.ikan().is_none());
    }

    #[test]
    fn barang_hanyut_jarang_tapi_laku() {
        for malam in [false, true] {
            let dapat: Vec<_> = (0..1000).map(|i| pilih_ikan(malam, false, (i as f32 + 0.5) / 1000.0).barang).collect();
            assert!(!dapat.contains(&Tapah), "tapah hanya di lubuk");
            let lubuk = (0..1000).map(|i| pilih_ikan(malam, true, (i as f32 + 0.5) / 1000.0));
            let (tapah, lain): (Vec<_>, Vec<_>) = lubuk.partition(|i| i.barang == Tapah);
            assert_eq!(tapah.len(), 250);
            assert!(lain.iter().all(|i| i.kuat >= 0.7));
            let hanyut = dapat.iter().filter(|b| b.hanyut()).count();
            assert!((80..=120).contains(&hanyut), "{hanyut} dari 1000");
            for b in SEMUA.into_iter().filter(|b| b.hanyut()) {
                assert!(dapat.contains(&b) && b.harga() > 0 && b.harga() < Seluang.harga(), "{b:?}");
            }
        }
    }
}
