//! Bahasa teksnya. Naskah aslinya bahasa Indonesia, terjemahannya di `inggris.rs`.

use crate::inggris::KAMUS;
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;

thread_local! {
    static INGGRIS: Cell<bool> = const { Cell::new(false) };
    static ARTI: HashMap<&'static str, &'static str> = KAMUS.iter().copied().collect();
}

pub fn atur(inggris: bool) {
    INGGRIS.set(inggris);
}
pub fn inggris() -> bool {
    INGGRIS.get()
}

/// Mengalihkan teks ke bahasa yang dipilih. Yang tidak ada di kamus dikembalikan apa adanya.
pub fn alih(teks: &str) -> &str {
    if !inggris() {
        return teks;
    }
    ARTI.with(|a| a.get(teks).copied()).unwrap_or(teks)
}

/// Seperti `alih`, lalu `{1}`, `{2}`, dan seterusnya diganti isinya.
pub fn rangkai(pola: &str, isi: &[&dyn Display]) -> String {
    let mut teks = alih(pola).to_string();
    for (n, i) in isi.iter().enumerate() {
        teks = teks.replace(&format!("{{{}}}", n + 1), &i.to_string());
    }
    teks
}

#[cfg(test)]
mod tes {
    use super::*;

    const SUMBER: [&str; 10] = [
        include_str!("barang.rs"),
        include_str!("bareng.rs"),
        include_str!("cerita.rs"),
        include_str!("dapur.rs"),
        include_str!("dunia.rs"),
        include_str!("permainan.rs"),
        include_str!("rupa.rs"),
        include_str!("tampilan.rs"),
        include_str!("ternak.rs"),
        include_str!("warga.rs"),
    ];

    /// Semua teks di dalam tanda kutip, tanpa bagian tesnya.
    fn kutipan() -> Vec<String> {
        let mut hasil = Vec::new();
        for s in SUMBER {
            let s = s.split("#[cfg(test)]\nmod tes").next().unwrap().replace("\\\"", "\u{1}");
            for baris in s.lines().map(str::trim).filter(|b| !b.starts_with("//") && !b.contains(".expect(")) {
                hasil.extend(baris.split('"').skip(1).step_by(2).map(|k| k.replace('\u{1}', "\"")));
            }
        }
        hasil
    }

    #[test]
    fn semua_teks_ada_terjemahannya() {
        let arti: HashMap<_, _> = KAMUS.iter().copied().collect();
        // Nama orang dan ikan, dan tulisan yang bukan bahasa
        const SAMA: [&str; 14] = [
            "Hafidz", "Acil Imah", "Kai Usup", "Galuh", "Haji Darman", "Seluang", "Sapat", "Papuyu", "Haruan", "Baung", "Patin", "Tapah", "Rp", "X",
        ];
        for k in kutipan().iter().filter(|k| !SAMA.contains(&k.as_str())) {
            // Kunci gambar dan suara diawali huruf kecil tanpa spasi. Pola angka dan satuan sama di semua bahasa
            let pola = k.contains("{}") || k.contains(":0") || k.contains(":.") || k.contains("{n}") || k.contains("{kini}") || k.contains("{titik}");
            let kalimat = k.len() > 1 && k.starts_with(|c: char| c.is_ascii_uppercase()) || k.contains(' ') && k.chars().any(char::is_alphabetic);
            if kalimat && !pola {
                assert!(arti.contains_key(k.as_str()), "belum diterjemahkan: {k}");
            }
        }
    }

    #[test]
    fn kamus_tidak_basi_dan_muat_di_layar() {
        let dipakai = kutipan();
        for (asal, arti) in KAMUS {
            assert!(dipakai.iter().any(|k| k == asal), "sudah tidak dipakai: {asal}");
            assert!(arti.is_ascii() && arti.len() <= 145, "terlalu panjang atau hurufnya tidak ada: {arti}");
            for lubang in ["{nama}", "{1}", "{2}", "{3}", "{4}"] {
                assert_eq!(asal.contains(lubang), arti.contains(lubang), "{asal}");
            }
        }
        let beda: HashMap<_, _> = KAMUS.iter().copied().collect();
        assert_eq!(beda.len(), KAMUS.len(), "ada kunci yang dobel");
    }

    #[test]
    fn bahasa_bisa_diganti() {
        assert_eq!(alih("Selesai"), "Selesai");
        assert_eq!(rangkai("Hari {1}", &[&3]), "Hari 3");
        atur(true);
        assert_eq!(alih("Selesai"), "Done");
        assert_eq!(rangkai("Hari {1}", &[&3]), "Day 3");
        assert_eq!(alih("tidak dikenal"), "tidak dikenal");
    }
}
