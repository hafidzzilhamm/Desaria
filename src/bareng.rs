//! Main bareng: mengirim kabar tokoh sendiri dan menampilkan tamu.
//! Sambungannya diurus `web/bareng.js`. Kebun, uang, dan hari tetap milik masing-masing.

use crate::jukung::{Jukung, ARAH};
use crate::lomba::{Catatan, Lomba, Peserta};
use crate::pemain::Pemain;
use crate::rupa::{rapikan_nama, Rupa};
use crate::suara::Bunyi;
use crate::web::{self, Ambil};
use macroquad::prelude::*;
use nanoserde::{DeJson, SerJson};

pub const SAPAAN: [&str; 4] = ["Halo!", "Ke sini!", "Hayu mancing", "Tarima kasih"];
const JEDA: f32 = 0.12;
const LAMA_SAPA: f32 = 3.5;

/// Kabar satu pemain. Nama kolomnya pendek karena sering dikirim.
#[derive(SerJson, DeJson, Default, Clone, Debug)]
#[nserde(default)]
struct Kabar {
    i: String,  // tanda pengenal, diisi bareng.js
    n: String,  // nama
    r: Vec<u8>, // rupa
    x: f32,
    y: f32,
    h: u8, // bit 0 hadap kanan, bit 1 hadap belakang, bit 2 berjalan
    s: u8, // sapaan, 0 kalau tidak ada
    p: u8, // haluan jukung mulai dari 1, 0 kalau di darat
    l: Vec<u32>, // lomba mancing, lihat `Lomba::kabar`
}

#[derive(DeJson, Default)]
#[nserde(default)]
struct Keadaan {
    nyala: bool,
    kode: String,
    orang: Vec<Kabar>,
}

pub struct Tamu {
    id: String,
    pub nama: String,
    pub sosok: Pemain,
    tujuan: Vec2,
    pub sapa: Option<&'static str>,
    lomba: Option<Catatan>,
}

#[derive(Default)]
pub struct Bareng {
    pub nyala: bool,
    pub kode: String,
    pub tamu: Vec<Tamu>,
    pub lomba: Lomba,
    /// Yang baru saja mengajak lomba. Diambil permainan untuk diumumkan.
    pub pengajak: Option<String>,
    jeda: f32,
    sapa: Option<(usize, f32)>,
}

impl Bareng {
    pub fn sapa(&mut self, n: usize) {
        self.sapa = Some((n, LAMA_SAPA));
    }
    /// Peringkat lomba yang sedang berjalan. Kosong kalau tidak ada.
    pub fn papan_lomba(&self, namaku: &str) -> Vec<Peserta> {
        self.lomba.papan(namaku, self.tamu.iter().map(|t| (t.nama.as_str(), t.lomba)))
    }
    pub fn sapaku(&self) -> Option<&'static str> {
        self.sapa.map(|(n, _)| SAPAAN[n])
    }

    pub fn maju(&mut self, dt: f32, nama: &str, rupa: Rupa, aku: &Pemain) {
        self.sapa = self.sapa.map(|(n, t)| (n, t - dt)).filter(|s| s.1 > 0.0);
        self.jeda -= dt;
        if self.jeda <= 0.0 {
            self.jeda = JEDA;
            let keadaan = web::ambil(Ambil::Bareng).and_then(|t| Keadaan::deserialize_json(&t).ok());
            self.terima(keadaan.unwrap_or_default());
            if self.nyala {
                let kabar = Kabar {
                    i: String::new(),
                    n: nama.to_string(),
                    r: rupa.ke_angka(),
                    x: aku.posisi.x,
                    y: aku.posisi.y,
                    h: aku.tanda_arah(),
                    s: self.sapa.map_or(0, |(n, _)| n as u8 + 1),
                    p: aku.jukung.map_or(0, |j| j.nomor() as u8 + 1),
                    l: self.lomba.kabar(),
                };
                web::bareng_kabar(&kabar.serialize_json());
            }
        }
        for t in &mut self.tamu {
            t.sosok.menuju(t.tujuan, dt);
        }
    }

    fn terima(&mut self, k: Keadaan) {
        self.nyala = k.nyala;
        if !self.nyala {
            self.lomba = Lomba::default();
        }
        self.kode = k.kode;
        self.tamu.retain(|t| k.orang.iter().any(|o| o.i == t.id));
        for o in k.orang {
            if !(o.x.is_finite() && o.y.is_finite()) {
                continue;
            }
            let tujuan = vec2(o.x, o.y).clamp(Vec2::ZERO, Vec2::splat(32.0));
            let lapisan = Rupa::dari_angka(&o.r).lapisan();
            let n = self.tamu.iter().position(|t| t.id == o.i).unwrap_or_else(|| {
                self.tamu.push(Tamu {
                    id: o.i.clone(),
                    nama: String::new(),
                    sosok: Pemain::baru(tujuan, lapisan),
                    tujuan,
                    sapa: None,
                    lomba: None,
                });
                self.tamu.len() - 1
            });
            let t = &mut self.tamu[n];
            t.nama = rapikan_nama(&o.n);
            t.tujuan = tujuan;
            t.sosok.lapisan = lapisan;
            t.sosok.atur_arah(o.h & 1 != 0, o.h & 2 != 0);
            t.sosok.jalan = o.h & 4 != 0;
            t.sosok.jukung = (o.p as usize).checked_sub(1).filter(|n| *n < ARAH).map(Jukung::dari_nomor);
            // Yang selesai lebih dulu berhenti mengabari, jadi catatan terakhirnya disimpan
            if let Some(l) = Lomba::baca(&o.l) {
                t.lomba = Some(l);
                if self.lomba.dengar(&l) {
                    self.pengajak = Some(t.nama.clone());
                }
            }
            let lama = t.sapa;
            t.sapa = (o.s as usize).checked_sub(1).and_then(|n| SAPAAN.get(n).copied());
            if t.sapa.is_some() && t.sapa != lama {
                Bunyi::Sapa.nada(0.9, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn kabar_rusak_tidak_merusak_permainan() {
        let mut b = Bareng::default();
        let teks = r#"{"nyala":true,"kode":"ABCDE","orang":[
            {"i":"a","n":"<b>Udin</b> sangat panjang","r":[9,250,250,250,250],"x":1e9,"y":-5.0,"h":255,"s":200,"p":99},
            {"i":"b"}]}"#;
        b.terima(Keadaan::deserialize_json(teks).unwrap());
        assert_eq!(b.tamu.len(), 2);
        assert_eq!(b.tamu[0].nama, "bUdinb sanga");
        assert_eq!(b.tamu[0].tujuan, vec2(32.0, 0.0));
        assert!(b.tamu[0].sapa.is_none() && b.tamu[0].sosok.jukung.is_none());
        b.terima(Keadaan::default());
        assert!(b.tamu.is_empty() && !b.nyala);
    }
}
