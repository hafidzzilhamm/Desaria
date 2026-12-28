//! Kampung: kamera, tanah, benda, dan bagian yang boleh diinjak.
//! Semua datanya dibuat oleh `node seni/bangun.js`.

use crate::pemain::Pemain;
use macroquad::prelude::*;
use std::collections::HashMap;

const SEL: f32 = 4.0; // satu petak = 4x4 sel tabrakan
const SETENGAH_LEBAR: f32 = 1536.0;
const TINGGI: f32 = 1536.0;

/// Petak ke satuan gambar. x ke kanan bawah, y ke kiri bawah.
pub fn iso(p: Vec2) -> Vec2 {
    vec2((p.x - p.y) * 48.0, (p.x + p.y) * 24.0)
}

pub fn tekstur(isi: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(isi, Some(ImageFormat::Png));
    t.set_filter(FilterMode::Linear);
    t
}

pub struct Kamera {
    pusat: Vec2, // satuan gambar
}

impl Kamera {
    pub fn baru(petak: Vec2) -> Self {
        Self { pusat: iso(petak) }
    }
    /// Luas pandangan kira-kira sama di HP berdiri maupun layar lebar.
    pub fn zoom(&self) -> f32 {
        let (l, t) = (screen_width(), screen_height());
        let pas = (l / (SETENGAH_LEBAR * 2.0)).max(t / TINGGI);
        ((l * t).sqrt() / 680.0).max(pas)
    }
    pub fn ikuti(&mut self, petak: Vec2, dt: f32) {
        let tujuan = iso(petak) - vec2(0.0, 28.0);
        self.pusat += (tujuan - self.pusat) * (1.0 - (-5.0 * dt).exp());
    }
    /// Satuan gambar ke titik layar. Pandangan ditahan di dalam lukisan tanah.
    pub fn ke_layar(&self, p: Vec2) -> Vec2 {
        let z = self.zoom();
        let setengah = vec2(screen_width(), screen_height()) / (2.0 * z);
        let batas_x = (SETENGAH_LEBAR - setengah.x).max(0.0);
        let pusat = vec2(
            self.pusat.x.clamp(-batas_x, batas_x),
            self.pusat.y.clamp(setengah.y, (TINGGI - setengah.y).max(setengah.y)),
        );
        (p - pusat + setengah) * z
    }
}

struct Gambar {
    asal: Rect,   // letak di atlas
    jangkar: Vec2, // titik yang menempel di tanah
}

struct Benda {
    gambar: usize,
    posisi: Vec2,
    telapak: Rect,
    mengapung: bool,
    pudar: f32, // 0 = padat, 1 = tembus pandang karena tokoh di belakangnya
}

impl Benda {
    fn kedalaman(&self) -> f32 {
        let c = self.telapak.center();
        c.x + c.y
    }
    fn di_depan(&self, p: Vec2) -> bool {
        let t = &self.telapak;
        let (lewat_x, lewat_y) = (p.x >= t.right(), p.y >= t.bottom());
        let (sebelum_x, sebelum_y) = (p.x < t.x, p.y < t.y);
        if (lewat_x && sebelum_y) || (lewat_y && sebelum_x) {
            return self.kedalaman() > p.x + p.y;
        }
        !(lewat_x || lewat_y)
    }
}

struct Riak {
    posisi: Vec2,
    panjang: f32,
    fase: f32,
}

pub struct Kampung {
    tanah: [Texture2D; 4],
    atlas: Texture2D,
    gambar: Vec<Gambar>,
    benda: Vec<Benda>,
    pijakan: Vec<&'static [u8]>,
    riak: Vec<Riak>,
}

impl Kampung {
    pub fn muat() -> Self {
        let mut nomor = HashMap::new();
        let mut gambar = Vec::new();
        for baris in include_str!("../aset/benda.txt").lines() {
            let (nama, a) = pecah::<6>(baris);
            nomor.insert(nama, gambar.len());
            gambar.push(Gambar {
                asal: Rect::new(a[0], a[1], a[2], a[3]),
                jangkar: vec2(a[4], a[5]),
            });
        }

        let mut benda: Vec<Benda> = include_str!("../aset/letak.txt")
            .lines()
            .map(|baris| {
                let (nama, a) = pecah::<6>(baris);
                Benda {
                    gambar: nomor[nama],
                    posisi: vec2(a[0], a[1]),
                    telapak: Rect::new(a[0] + a[2], a[1] + a[3], a[4] - a[2], a[5] - a[3]),
                    mengapung: nama.starts_with("jukung"),
                    pudar: 0.0,
                }
            })
            .collect();
        benda.sort_by(|a, b| a.kedalaman().total_cmp(&b.kedalaman()));

        let pijakan: Vec<&[u8]> = include_str!("../aset/pijakan.txt")
            .lines()
            .map(str::as_bytes)
            .collect();

        let mut riak = Vec::new();
        while riak.len() < 45 {
            let p = vec2(rand::gen_range(0.0, 32.0), rand::gen_range(22.5, 29.0));
            if sel(&pijakan, p) == b'~' {
                riak.push(Riak {
                    posisi: p,
                    panjang: rand::gen_range(0.3, 0.9),
                    fase: rand::gen_range(0.0, 1.0),
                });
            }
        }

        Self {
            tanah: [
                tekstur(include_bytes!("../aset/tanah0.png")),
                tekstur(include_bytes!("../aset/tanah1.png")),
                tekstur(include_bytes!("../aset/tanah2.png")),
                tekstur(include_bytes!("../aset/tanah3.png")),
            ],
            atlas: tekstur(include_bytes!("../aset/benda.png")),
            gambar,
            benda,
            pijakan,
            riak,
        }
    }

    /// Badan tokoh dianggap kotak kecil di sekitar kakinya.
    pub fn bisa_diinjak(&self, p: Vec2) -> bool {
        const R: f32 = 0.18;
        [(-R, -R), (R, -R), (-R, R), (R, R)]
            .iter()
            .all(|&(x, y)| sel(&self.pijakan, p + vec2(x, y)) == b'.')
    }

    pub fn gambar_tanah(&self, kamera: &Kamera) {
        let ukuran = vec2(SETENGAH_LEBAR, TINGGI / 2.0) * kamera.zoom();
        for (i, t) in self.tanah.iter().enumerate() {
            let sudut = vec2(
                (i % 2) as f32 * SETENGAH_LEBAR - SETENGAH_LEBAR,
                (i / 2) as f32 * TINGGI / 2.0,
            );
            let p = kamera.ke_layar(sudut);
            let param = DrawTextureParams {
                dest_size: Some(ukuran),
                ..Default::default()
            };
            draw_texture_ex(t, p.x, p.y, WHITE, param);
        }

        // Riak hanyut searah arus lalu hilang
        for r in &self.riak {
            let umur = (get_time() as f32 * 0.16 + r.fase).fract();
            let a = r.posisi + vec2(umur * 1.4, 0.0);
            let b = a + vec2(r.panjang, 0.0);
            if sel(&self.pijakan, a) != b'~' || sel(&self.pijakan, b) != b'~' {
                continue;
            }
            let (a, b) = (kamera.ke_layar(iso(a)), kamera.ke_layar(iso(b)));
            let warna = Color::new(0.96, 0.90, 0.78, (umur * std::f32::consts::PI).sin() * 0.4);
            draw_line(a.x, a.y, b.x, b.y, 1.6 * kamera.zoom(), warna);
        }
    }

    /// Menggambar benda dari belakang ke depan, tokoh diselipkan di urutannya.
    pub fn gambar_benda(
        &mut self,
        kamera: &Kamera,
        tokoh: Option<&Pemain>,
        gambar_tokoh: &Texture2D,
        dt: f32,
    ) {
        let z = kamera.zoom();
        let layar = Rect::new(0.0, 0.0, screen_width(), screen_height());
        let kaki = tokoh.map(|t| kamera.ke_layar(iso(t.posisi)));
        let mut belum = tokoh;

        for b in &mut self.benda {
            let g = &self.gambar[b.gambar];
            // Atlas berskala 2x
            let mut p = kamera.ke_layar(iso(b.posisi) - g.jangkar / 2.0);
            let ukuran = g.asal.size() / 2.0 * z;
            let kotak = Rect::new(p.x, p.y, ukuran.x, ukuran.y);
            if !kotak.overlaps(&layar) {
                continue;
            }

            let mut menutupi = false;
            if let (Some(t), Some(kaki)) = (tokoh, kaki) {
                let badan = Rect::new(kaki.x - 12.0 * z, kaki.y - 60.0 * z, 24.0 * z, 60.0 * z);
                if kotak.overlaps(&badan) && b.di_depan(t.posisi) {
                    if let Some(t) = belum.take() {
                        t.gambar(gambar_tokoh, kaki, z);
                    }
                    let dada = kaki - vec2(0.0, 30.0 * z);
                    menutupi = ukuran.y > 70.0 * z
                        && dada.x > kotak.x + ukuran.x * 0.12
                        && dada.x < kotak.right() - ukuran.x * 0.12
                        && dada.y > kotak.y + ukuran.y * 0.1;
                }
            }
            let tujuan = if menutupi { 1.0 } else { 0.0 };
            b.pudar += (tujuan - b.pudar) * (1.0 - (-9.0 * dt).exp());

            if b.mengapung {
                p.y += (get_time() as f32 * 1.4 + b.posisi.x).sin() * 1.3 * z;
            }
            let param = DrawTextureParams {
                dest_size: Some(ukuran),
                source: Some(g.asal),
                ..Default::default()
            };
            let warna = Color::new(1.0, 1.0, 1.0, 1.0 - b.pudar * 0.6);
            draw_texture_ex(&self.atlas, p.x, p.y, warna, param);
        }
        if let (Some(t), Some(kaki)) = (belum, kaki) {
            t.gambar(gambar_tokoh, kaki, z);
        }
    }
}

fn sel(pijakan: &[&[u8]], p: Vec2) -> u8 {
    if p.x < 0.0 || p.y < 0.0 {
        return b'#';
    }
    let (kolom, baris) = ((p.x * SEL) as usize, (p.y * SEL) as usize);
    pijakan
        .get(baris)
        .and_then(|b| b.get(kolom))
        .copied()
        .unwrap_or(b'#')
}

/// Baris "nama angka angka ..." menjadi nama dan N angka.
fn pecah<const N: usize>(baris: &str) -> (&str, [f32; N]) {
    let mut kata = baris.split_whitespace();
    let nama = kata.next().expect("baris data kosong");
    let mut angka = [0.0; N];
    for a in &mut angka {
        *a = kata.next().and_then(|k| k.parse().ok()).expect("angka di data kurang");
    }
    (nama, angka)
}

#[cfg(test)]
mod tes {
    use super::*;

    /// Semua tempat penting harus bisa dicapai dengan jalan kaki dari titik awal.
    #[test]
    fn tempat_penting_terjangkau() {
        let peta: Vec<&[u8]> = include_str!("../aset/pijakan.txt").lines().map(str::as_bytes).collect();
        let muat = |x: i32, y: i32| {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / SEL;
            [(-0.18, -0.18), (0.18, -0.18), (-0.18, 0.18), (0.18, 0.18)]
                .iter()
                .all(|&(a, b)| sel(&peta, p + vec2(a, b)) == b'.')
        };
        let mut sudah = std::collections::HashSet::new();
        let mut antre = vec![((12.9 * SEL) as i32, (19.9 * SEL) as i32)];
        while let Some((x, y)) = antre.pop() {
            if muat(x, y) && sudah.insert((x, y)) {
                antre.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
        for (nama, x, y) in [
            ("ujung titian", 14.4, 25.8),
            ("titian Kai", 25.0, 23.5),
            ("tangga rumah Ayah", 9.1, 17.8),
            ("meja warung", 18.4, 18.0),
            ("rumah Kai", 23.9, 17.8),
            ("rumah Haji Darman", 21.0, 8.6),
            ("rumah kuning", 8.0, 7.8),
            ("kebun", 3.4, 15.0),
        ] {
            assert!(sudah.contains(&((x * SEL) as i32, (y * SEL) as i32)), "{nama} tidak terjangkau");
        }
    }
}
