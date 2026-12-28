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
}
use Barang::*;

pub const SEMUA: [Barang; 13] = [
    Seluang, Sapat, Papuyu, Haruan, Baung, Patin, Sandal, Cabai, Terong, Jagung, BibitCabai,
    BibitTerong, BibitJagung,
];

impl Barang {
    pub fn nama(self) -> &'static str {
        match self {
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
        }
    }

    /// Harga jual di warung, dalam rupiah.
    pub fn harga(self) -> u32 {
        match self {
            Seluang => 2_000,
            Sapat => 4_000,
            Papuyu => 7_000,
            Haruan => 18_000,
            Baung => 22_000,
            Patin => 35_000,
            Sandal => 500,
            Cabai => 5_000,
            Terong => 7_000,
            Jagung => 9_000,
            BibitCabai => 3_000,
            BibitTerong => 4_000,
            BibitJagung => 5_000,
        }
    }

    /// Di pasar terapung harganya lebih bagus daripada di warung.
    pub fn harga_di(self, pasar: bool) -> u32 {
        if pasar { self.harga() * 13 / 10 } else { self.harga() }
    }

    pub fn bibit(self) -> bool {
        matches!(self, BibitCabai | BibitTerong | BibitJagung)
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
        }
    }
}

pub struct Ikan {
    pub barang: Barang,
    pub ukuran: (f32, f32), // cm
    pub kuat: f32,          // 0 mudah ditarik, 1 paling melawan
    siang: f32,             // peluang relatif
    malam: f32,
}

const fn ikan(barang: Barang, ukuran: (f32, f32), kuat: f32, siang: f32, malam: f32) -> Ikan {
    Ikan { barang, ukuran, kuat, siang, malam }
}

pub static IKAN: [Ikan; 7] = [
    ikan(Seluang, (6.0, 13.0), 0.05, 30.0, 14.0),
    ikan(Sapat, (9.0, 18.0), 0.2, 24.0, 12.0),
    ikan(Papuyu, (10.0, 20.0), 0.4, 20.0, 14.0),
    ikan(Haruan, (25.0, 60.0), 0.7, 13.0, 10.0),
    ikan(Baung, (25.0, 55.0), 0.75, 3.0, 34.0),
    ikan(Patin, (40.0, 90.0), 1.0, 5.0, 11.0),
    ikan(Sandal, (24.0, 28.0), 0.0, 5.0, 5.0),
];

/// Memilih ikan. `acak` antara 0 dan 1.
pub fn pilih_ikan(malam: bool, acak: f32) -> &'static Ikan {
    let bobot = |i: &Ikan| if malam { i.malam } else { i.siang };
    let mut sisa = acak * IKAN.iter().map(bobot).sum::<f32>();
    for i in &IKAN {
        sisa -= bobot(i);
        if sisa <= 0.0 {
            return i;
        }
    }
    &IKAN[0]
}
