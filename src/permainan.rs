//! Alur permainan: apa yang terjadi di tiap layar dan urutan menggambarnya.

use crate::barang::{pilih_ikan, Barang};
use crate::dunia::{Dunia, Kerja, TANAMAN};
use crate::efek::Efek;
use crate::gambar::{tekstur, Atlas};
use crate::kontrol::Kontrol;
use crate::mancing::{Hasil, Pancing, Tahap};
use crate::pemain::Pemain;
use crate::peta::{iso, sinar, Kamera, Kampung};
use crate::tampilan::{self, Tampilan};
use macroquad::prelude::*;

const DEPAN_RUMAH: Vec2 = vec2(9.1, 18.3);
const ENERGI_MANCING: f32 = 7.0;
const BUIH: Color = Color::new(0.80, 0.90, 0.84, 0.9);
const TANAH: Color = Color::new(0.49, 0.33, 0.22, 1.0);

enum Layar {
    Judul,
    Main,
    Bakul,
    Mancing(Pancing, Vec2),
    Tangkapan { ikan: Barang, ukuran: f32, rekor: bool, umur: f32 },
    Tidur { umur: f32, ketiduran: bool },
}

#[derive(Clone, Copy)]
enum Aksi {
    Kebun(usize, Kerja),
    Tidur,
    Mancing(Vec2),
}

impl Aksi {
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Aksi::Kebun(_, Kerja::Tanam) => ("Tanam", "tunas"),
            Aksi::Kebun(_, Kerja::Siram) => ("Siram", "gembor"),
            Aksi::Kebun(_, Kerja::Panen) => ("Panen", "bakul"),
            Aksi::Tidur => ("Tidur", "bantal"),
            Aksi::Mancing(_) => ("Mancing", "joran"),
        }
    }
}

pub struct Permainan {
    layar: Layar,
    dunia: Dunia,
    kampung: Kampung,
    tokoh: Pemain,
    kamera: Kamera,
    kontrol: Kontrol,
    efek: Efek,
    ui: Tampilan,
    atlas: Atlas,
    lembar_tokoh: Texture2D,
    cahaya: Texture2D,
    pesan: Option<(&'static str, f32)>,
    waktu_main: f32,
    sudah_beraksi: bool,
}

impl Permainan {
    pub fn baru() -> Self {
        let atlas = Atlas::muat();
        Self {
            layar: Layar::Judul,
            dunia: Dunia::baru(),
            kampung: Kampung::muat(&atlas),
            tokoh: Pemain::baru(vec2(12.9, 19.9)),
            kamera: Kamera::baru(vec2(14.0, 15.6)),
            kontrol: Kontrol::default(),
            efek: Efek::default(),
            ui: Tampilan::muat(),
            atlas,
            lembar_tokoh: tekstur(include_bytes!("../aset/orang.png")),
            cahaya: bulatan_cahaya(),
            pesan: None,
            waktu_main: 0.0,
            sudah_beraksi: false,
        }
    }

    pub fn maju(&mut self, dt: f32) {
        self.kontrol.perbarui();
        self.efek.maju(dt);
        if let Some((_, umur)) = &mut self.pesan {
            *umur += dt;
        }
        self.pesan = self.pesan.filter(|p| p.1 < 2.6);
        #[cfg(feature = "uji")]
        uji::terapkan(self);

        match &mut self.layar {
            Layar::Judul => {
                if self.kontrol.tekan() {
                    self.layar = Layar::Main;
                }
            }
            Layar::Main => self.maju_main(dt),
            Layar::Bakul => {
                if self.kontrol.tekan() || is_key_pressed(KeyCode::B) || is_key_pressed(KeyCode::Escape) {
                    self.layar = Layar::Main;
                }
            }
            Layar::Mancing(..) => self.maju_mancing(dt),
            Layar::Tangkapan { umur, .. } => {
                *umur += dt;
                if *umur > 0.7 && self.kontrol.tekan() {
                    self.layar = Layar::Main;
                }
            }
            Layar::Tidur { umur, ketiduran } => {
                let sebelum = *umur;
                *umur += dt;
                let (umur, ketiduran) = (*umur, *ketiduran);
                if sebelum < 0.7 && umur >= 0.7 {
                    self.dunia.tidur(ketiduran);
                    self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
                    self.tokoh.posisi = DEPAN_RUMAH;
                    self.tokoh.menghadap(DEPAN_RUMAH + vec2(0.0, 1.0));
                    self.kamera.lompat(DEPAN_RUMAH);
                }
                if umur > 3.0 {
                    self.layar = Layar::Main;
                }
            }
        }
    }

    fn maju_main(&mut self, dt: f32) {
        self.waktu_main += dt;
        if self.dunia.maju(dt) {
            return self.mulai_tidur(true);
        }
        if self.kontrol.ketuk(tampilan::tombol_bakul()) || is_key_pressed(KeyCode::B) {
            self.kontrol.lepas_stik();
            self.layar = Layar::Bakul;
            return;
        }
        if let Some(aksi) = self.aksi_tersedia() {
            let menanam = matches!(aksi, Aksi::Kebun(_, Kerja::Tanam));
            if menanam && (self.kontrol.ketuk(tampilan::tombol_bibit()) || is_key_pressed(KeyCode::Q)) {
                self.dunia.ganti_bibit();
            }
            if self.kontrol.ketuk(tampilan::tombol_aksi()) || self.kontrol.tombol_aksi() {
                return self.jalankan(aksi);
            }
        }
        let arah = self.kontrol.arah();
        self.tokoh.gerak(arah, dt, &self.kampung);
        self.kamera.ikuti(self.tokoh.posisi, dt);
    }

    fn aksi_tersedia(&self) -> Option<Aksi> {
        let p = self.tokoh.posisi;
        if let Some(n) = self.kampung.petak_dekat(p + self.tokoh.hadap * 0.35) {
            return self.dunia.kerja_di(n).map(|k| Aksi::Kebun(n, k));
        }
        if p.distance(DEPAN_RUMAH) < 0.9 {
            return Some(Aksi::Tidur);
        }
        self.kampung.tempat_lempar(p, self.tokoh.hadap).map(Aksi::Mancing)
    }

    fn jalankan(&mut self, aksi: Aksi) {
        self.sudah_beraksi = true;
        match aksi {
            Aksi::Tidur => self.mulai_tidur(false),
            Aksi::Mancing(tujuan) => {
                if !self.dunia.pakai_energi(ENERGI_MANCING) {
                    return self.capek();
                }
                self.kontrol.lepas_stik();
                self.tokoh.menghadap(tujuan);
                let ikan = pilih_ikan(self.dunia.malam(), rand::gen_range(0.0, 1.0));
                self.layar = Layar::Mancing(Pancing::lempar(ikan, rand::gen_range(1.6, 5.0)), tujuan);
            }
            Aksi::Kebun(n, kerja) => {
                let bibit = TANAMAN[self.dunia.bibit].bibit;
                let Ok(hasil) = self.dunia.kerjakan(n, kerja) else {
                    return self.capek();
                };
                let letak = self.kampung.letak_petak[n];
                let titik = iso(letak);
                self.tokoh.menghadap(letak);
                self.tokoh.bungkuk();
                self.kampung.atur_kebun(&self.dunia.petak, &self.atlas);
                match kerja {
                    Kerja::Tanam => {
                        self.efek.percik(titik, 6, TANAH);
                        self.efek.melayang(bibit.gambar(), titik - vec2(0.0, 20.0));
                    }
                    Kerja::Siram => {
                        self.efek.percik(titik - vec2(0.0, 14.0), 10, BUIH);
                        self.efek.melayang("gembor", titik - vec2(0.0, 26.0));
                    }
                    Kerja::Panen => {
                        self.efek.percik(titik - vec2(0.0, 12.0), 8, tampilan::DAUN);
                        if let Some((b, _)) = hasil {
                            self.efek.melayang(b.gambar(), titik - vec2(0.0, 28.0));
                        }
                        self.pesan = Some(("Dapat 3 buah dan 1 bibit", 0.0));
                    }
                }
            }
        }
    }

    fn capek(&mut self) {
        self.pesan = Some(("Badan sudah capek. Tidur dulu di rumah.", 0.0));
    }

    fn mulai_tidur(&mut self, ketiduran: bool) {
        self.kontrol.lepas_stik();
        self.layar = Layar::Tidur { umur: 0.0, ketiduran };
    }

    fn maju_mancing(&mut self, dt: f32) {
        if self.dunia.maju(dt) {
            return self.mulai_tidur(true);
        }
        self.kamera.ikuti(self.tokoh.posisi, dt);
        let Layar::Mancing(pancing, tujuan) = &mut self.layar else { return };
        let air = iso(*tujuan);
        let menunggu = matches!(pancing.tahap, Tahap::Lempar(_) | Tahap::Tunggu(_));
        let sedang_lempar = matches!(pancing.tahap, Tahap::Lempar(_));
        let hasil = pancing.maju(dt, self.kontrol.tekan(), self.kontrol.tahan(), rand::gen_range(0.0, 1.0));

        let kecipak = match &pancing.tahap {
            Tahap::Tunggu(_) if sedang_lempar => 7,
            Tahap::Gigit(_) if menunggu => 12,
            Tahap::Tarik(t) if t.berontak && rand::gen_range(0.0, 1.0) < dt * 14.0 => 3,
            _ => 0,
        };
        self.efek.percik(air, kecipak, BUIH);

        let Some(hasil) = hasil else { return };
        let ikan = pancing.ikan;
        self.layar = Layar::Main;
        let pesan = match hasil {
            Hasil::Dapat => {
                self.efek.percik(air, 16, BUIH);
                let (kecil, besar) = ikan.ukuran;
                // Dikuadratkan supaya ikan besar lebih jarang
                let ukuran = kecil + (besar - kecil) * rand::gen_range(0.0f32, 1.0).powi(2);
                let rekor = self.dunia.catat_ikan(ikan.barang, ukuran);
                self.layar = Layar::Tangkapan { ikan: ikan.barang, ukuran, rekor, umur: 0.0 };
                return;
            }
            Hasil::TerlaluCepat => "Belum digigit, pancingnya terangkat",
            Hasil::TerlaluLambat => "Umpannya habis dimakan",
            Hasil::Putus => "Senarnya putus! Jangan ditahan terus",
            Hasil::Lepas => "Senar kendur, ikannya lepas",
        };
        self.pesan = Some((pesan, 0.0));
    }

    pub fn gambar(&mut self, dt: f32) {
        let aksi = matches!(self.layar, Layar::Main).then(|| self.aksi_tersedia()).flatten();
        let di_judul = matches!(self.layar, Layar::Judul);

        clear_background(tampilan::DAUN);
        self.kampung.gambar_tanah(&self.kamera);
        let dituju = match aksi {
            Some(Aksi::Kebun(n, _)) => Some(n),
            _ => None,
        };
        self.kampung.gambar_petak(&self.kamera, &self.dunia.petak, dituju);
        let tokoh = (!di_judul).then_some(&self.tokoh);
        self.kampung.gambar_benda(&self.kamera, &self.atlas, tokoh, &self.lembar_tokoh, dt);
        if let Layar::Mancing(p, tujuan) = &self.layar {
            self.gambar_pancing(p, *tujuan);
        }
        self.efek.gambar(&self.kamera, &self.atlas);

        let menit = if di_judul { 15.0 * 60.0 } else { self.dunia.menit };
        tampilan::langit(menit);
        let terang = tampilan::terang_lampu(menit);
        if terang > 0.0 {
            self.kampung.gambar_lampu(&self.kamera, &self.cahaya, terang);
            let badan = self.kamera.ke_layar(iso(self.tokoh.posisi) - vec2(0.0, 28.0));
            sinar(&self.cahaya, badan, 95.0 * self.kamera.zoom(), terang * 0.3);
        }
        self.gambar_ui(aksi);
    }

    fn gambar_ui(&self, aksi: Option<Aksi>) {
        let sentuh = self.kontrol.sentuh;
        if let Layar::Judul = self.layar {
            return self.ui.judul();
        }
        self.ui.status(&self.dunia, &self.atlas, sentuh);
        match &self.layar {
            Layar::Main => {
                self.kontrol.gambar_stik();
                if let Some(aksi) = aksi {
                    let (teks, ikon) = aksi.label();
                    self.ui.aksi(teks, ikon, &self.atlas, sentuh);
                    if let Aksi::Kebun(_, Kerja::Tanam) = aksi {
                        self.ui.pilihan_bibit(&self.dunia, &self.atlas, sentuh);
                    }
                }
                self.petunjuk_awal();
            }
            Layar::Mancing(p, _) => match &p.tahap {
                Tahap::Lempar(_) | Tahap::Tunggu(_) => self.ui.petunjuk("Tunggu sampai umpannya digigit", 1.0),
                Tahap::Gigit(sisa) => {
                    let kepala = self.kamera.ke_layar(iso(self.tokoh.posisi) - vec2(0.0, 68.0));
                    self.ui.sentak(kepala, 0.95 - sisa);
                }
                Tahap::Tarik(t) => self.ui.tarikan(t),
            },
            _ => {}
        }
        if let Some((teks, umur)) = self.pesan {
            self.ui.pesan(teks, umur);
        }
        match &self.layar {
            Layar::Bakul => self.ui.bakul(&self.dunia, &self.atlas),
            Layar::Tangkapan { ikan, ukuran, rekor, umur } => {
                self.ui.tangkapan(*ikan, *ukuran, *rekor, *umur, &self.atlas)
            }
            Layar::Tidur { umur, ketiduran } => {
                let gelap = (umur / 0.6).min((3.0 - umur) / 0.7).clamp(0.0, 1.0);
                let catatan = ketiduran.then_some("Kamu ketiduran di luar, badan kurang segar");
                // Tulisan baru muncul setelah harinya berganti
                self.ui.tidur(gelap.min(if *umur < 0.7 { 0.99 } else { 1.0 }), self.dunia.hari, catatan);
            }
            _ => {}
        }
    }

    /// Cara main untuk pemain baru. Hilang setelah dipakai.
    fn petunjuk_awal(&self) {
        let masuk = (self.waktu_main * 2.0).min(1.0);
        let jarak = self.tokoh.jarak;
        if self.sudah_beraksi {
            return;
        }
        if jarak < 4.0 {
            let teks = if self.kontrol.sentuh {
                "Geser jari di layar untuk berjalan"
            } else {
                "Berjalan: WASD, tombol panah, atau geser tetikus"
            };
            self.ui.petunjuk(teks, masuk * (4.0 - jarak).min(1.0));
        } else {
            self.ui.petunjuk("Coba mancing di titian, atau berkebun di samping rumah", (jarak - 4.0).min(1.0));
        }
    }

    fn gambar_pancing(&self, p: &Pancing, tujuan: Vec2) {
        let z = self.kamera.zoom();
        let waktu = get_time() as f32;
        let tangan = self.tokoh.tangan();
        let air = iso(tujuan);
        let arah = (air - tangan).normalize_or_zero();
        let mut ujung = tangan + vec2(arah.x * 30.0, arah.y * 16.0 - 32.0);
        let mut pelampung = air + vec2(0.0, (waktu * 2.6).sin() * 1.2);
        let mut kendur = 16.0;
        match &p.tahap {
            Tahap::Lempar(t) => {
                let t = t.min(1.0);
                pelampung = ujung.lerp(air, t) - vec2(0.0, (t * std::f32::consts::PI).sin() * 46.0);
                ujung += arah * 10.0 * (1.0 - t);
            }
            Tahap::Tunggu(_) => {}
            Tahap::Gigit(_) => pelampung.y += 5.0 + (waktu * 30.0).sin() * 2.0,
            Tahap::Tarik(t) => {
                pelampung = air.lerp(iso(self.tokoh.posisi), t.maju * 0.45);
                if t.berontak {
                    pelampung += vec2((waktu * 17.0).sin() * 7.0, (waktu * 23.0).cos() * 3.0);
                }
                ujung = ujung.lerp(pelampung, 0.1 + t.tegang * 0.16);
                kendur = 16.0 * (1.0 - t.tegang).max(0.0);
            }
        }
        let [a, b, c] = [tangan, ujung, pelampung].map(|q| self.kamera.ke_layar(q));
        draw_line(a.x, a.y, b.x, b.y, 5.0 * z, tampilan::ULIN);
        draw_line(a.x, a.y, b.x, b.y, 2.6 * z, Color::from_hex(0xC2A05E));
        self.atlas.gambar("pelampung", c, z, WHITE);
        // Senar melengkung sesuai tegangannya
        let c = c - vec2(0.0, 12.0 * z);
        let tengah = (b + c) / 2.0 + vec2(0.0, kendur * z);
        let titik = |t: f32| b.lerp(tengah, t).lerp(tengah.lerp(c, t), t);
        for i in 0..10 {
            let (p, q) = (titik(i as f32 / 10.0), titik((i + 1) as f32 / 10.0));
            draw_line(p.x, p.y, q.x, q.y, 1.1 * z, tampilan::BERAS);
        }
    }
}

fn bulatan_cahaya() -> Texture2D {
    let mut g = Image::gen_image_color(64, 64, WHITE);
    for y in 0..64 {
        for x in 0..64 {
            let jarak = vec2(x as f32 - 31.5, y as f32 - 31.5).length() / 31.5;
            let a = (1.0 - jarak).max(0.0).powi(2);
            g.set_pixel(x, y, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let t = Texture2D::from_image(&g);
    t.set_filter(FilterMode::Linear);
    t
}

/// Hanya ada di rakitan tes (`--features uji`): membaca keadaan dan memindahkan tokoh.
#[cfg(feature = "uji")]
pub mod uji {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        static KEADAAN: Cell<i32> = const { Cell::new(0) };
        static PINDAH: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
        static MENIT: Cell<Option<f32>> = const { Cell::new(None) };
    }

    pub(super) fn terapkan(p: &mut Permainan) {
        if let Some((x, y)) = PINDAH.take() {
            p.tokoh.posisi = vec2(x, y);
            p.kamera.lompat(p.tokoh.posisi);
        }
        if let Some(m) = MENIT.take() {
            p.dunia.menit = m;
        }
        KEADAAN.set(match &p.layar {
            Layar::Judul => 0,
            Layar::Main => 1,
            Layar::Bakul => 2,
            Layar::Tangkapan { .. } => 3,
            Layar::Tidur { .. } => 4,
            Layar::Mancing(p, _) => match &p.tahap {
                Tahap::Lempar(_) => 10,
                Tahap::Tunggu(_) => 11,
                Tahap::Gigit(_) => 12,
                Tahap::Tarik(t) if t.berontak || t.tegang > 0.65 => 14,
                Tahap::Tarik(_) => 13,
            },
        });
    }
    #[no_mangle]
    pub extern "C" fn uji_keadaan() -> i32 {
        KEADAAN.get()
    }
    #[no_mangle]
    pub extern "C" fn uji_pindah(x: f32, y: f32) {
        PINDAH.set(Some((x, y)));
    }
    #[no_mangle]
    pub extern "C" fn uji_menit(m: f32) {
        MENIT.set(Some(m));
    }
}
