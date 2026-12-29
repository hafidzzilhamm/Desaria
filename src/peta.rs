//! Kampung: kamera, tanah, benda, dan bagian yang boleh diinjak.
//! Semua datanya dibuat oleh `node seni/bangun.js`.

use crate::dunia::{Petak, JUMLAH_PETAK};
use crate::gambar::{pecah, tekstur, Atlas, Potongan};
use crate::pemain::Pemain;
use crate::ternak::Kawanan;
use macroquad::prelude::*;

const SEL: f32 = 4.0; // satu petak = 4x4 sel tabrakan
const SETENGAH_LEBAR: f32 = 1536.0;
const TINGGI: f32 = 1536.0;

/// Petak ke satuan gambar. x ke kanan bawah, y ke kiri bawah.
pub fn iso(p: Vec2) -> Vec2 {
    vec2((p.x - p.y) * 48.0, (p.x + p.y) * 24.0)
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
        #[cfg(feature = "uji")]
        let l = l * crate::permainan::uji::KAMERA.get().map_or(1.0, |k| k.2 * k.2);
        ((l * t).sqrt() / 680.0).max(pas)
    }
    pub fn ikuti(&mut self, petak: Vec2, dt: f32) {
        let tujuan = iso(petak) - vec2(0.0, 28.0);
        self.pusat += (tujuan - self.pusat) * (1.0 - (-5.0 * dt).exp());
    }
    pub fn lompat(&mut self, petak: Vec2) {
        self.pusat = iso(petak) - vec2(0.0, 28.0);
    }
    /// Satuan gambar ke titik layar. Pandangan ditahan di dalam lukisan tanah.
    pub fn ke_layar(&self, p: Vec2) -> Vec2 {
        let (z, pusat) = (self.zoom(), self.pusat);
        #[cfg(feature = "uji")]
        let pusat = crate::permainan::uji::KAMERA.get().filter(|k| k.0 >= 0.0).map_or(pusat, |k| iso(vec2(k.0, k.1)));
        let setengah = vec2(screen_width(), screen_height()) / (2.0 * z);
        let batas_x = (SETENGAH_LEBAR - setengah.x).max(0.0);
        let pusat = vec2(
            pusat.x.clamp(-batas_x, batas_x),
            pusat.y.clamp(setengah.y, (TINGGI - setengah.y).max(setengah.y)),
        );
        (p - pusat + setengah) * z
    }
}

struct Benda {
    nama: &'static str,
    gambar: Option<Potongan>, // None untuk petak yang belum ditanami
    petak: Option<usize>,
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
    benda: Vec<Benda>,
    pijakan: Vec<&'static [u8]>,
    riak: Vec<Riak>,
    lampu: Vec<(Vec2, f32)>,
    pub letak_petak: Vec<Vec2>,
    pub jukung_didayung: bool, // tidak ada di tambatannya
    pub kawanan: Kawanan,
}

impl Kampung {
    pub fn muat(atlas: &Atlas) -> Self {
        let mut letak_petak = Vec::new();
        let mut benda: Vec<Benda> = include_str!("../aset/letak.txt")
            .lines()
            .map(|baris| {
                let (nama, a) = pecah::<6>(baris);
                let posisi = vec2(a[0], a[1]);
                let petak = (nama == "petak").then(|| {
                    letak_petak.push(posisi);
                    letak_petak.len() - 1
                });
                Benda {
                    nama,
                    gambar: petak.is_none().then(|| atlas.cari(nama)),
                    petak,
                    posisi,
                    telapak: Rect::new(a[0] + a[2], a[1] + a[3], a[4] - a[2], a[5] - a[3]),
                    mengapung: nama.starts_with("jukung"),
                    pudar: 0.0,
                }
            })
            .collect();
        assert_eq!(letak_petak.len(), JUMLAH_PETAK);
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

        let lampu = include_str!("../aset/lampu.txt").lines().map(|baris| {
            let a: Vec<f32> = baris.split(' ').map(|k| k.parse().expect("lampu.txt rusak")).collect();
            (iso(vec2(a[0], a[1])) - vec2(0.0, a[2] * 48.0), a[3])
        });

        Self {
            tanah: [
                tekstur(include_bytes!("../aset/tanah0.png")),
                tekstur(include_bytes!("../aset/tanah1.png")),
                tekstur(include_bytes!("../aset/tanah2.png")),
                tekstur(include_bytes!("../aset/tanah3.png")),
            ],
            benda,
            pijakan,
            riak,
            lampu: lampu.collect(),
            letak_petak,
            jukung_didayung: false,
            kawanan: Kawanan::default(),
        }
    }

    /// Menyamakan gambar tanaman dengan keadaan kebun.
    pub fn atur_kebun(&mut self, petak: &[Petak], atlas: &Atlas) {
        for b in &mut self.benda {
            if let Some(n) = b.petak {
                b.gambar = petak[n].gambar().map(|nama| atlas.cari(nama));
            }
        }
    }

    /// Menyamakan rumah dan jukung Abah dengan perbaikannya.
    pub fn atur_bangunan(&mut self, rumah: usize, jukung_baik: bool, atlas: &Atlas) {
        for b in &mut self.benda {
            let kini = match b.nama {
                "rumahAyah" => ["rumahAyah", "rumahAyah1", "rumahAyah2", "rumahAyah3"][rumah],
                "jukungAyah" if jukung_baik => "jukungBaru",
                "jukungAyah" => "jukungAyah",
                _ => continue,
            };
            b.gambar = Some(atlas.cari(kini));
        }
    }

    /// Menyamakan sarang dan palungan dengan isinya.
    pub fn atur_kandang(&mut self, ada_telur: bool, ada_pakan: bool, atlas: &Atlas) {
        for b in &mut self.benda {
            let kini = match b.nama {
                "sarang0" => ["sarang0", "sarang1"][ada_telur as usize],
                "palungan0" => ["palungan0", "palungan1"][ada_pakan as usize],
                _ => continue,
            };
            b.gambar = Some(atlas.cari(kini));
        }
    }

    pub fn tengah_kebun(&self) -> Vec2 {
        self.letak_petak.iter().sum::<Vec2>() / self.letak_petak.len() as f32
    }

    /// Petak kebun terdekat dari titik di depan tokoh.
    pub fn petak_dekat(&self, p: Vec2) -> Option<usize> {
        (0..self.letak_petak.len())
            .map(|n| (n, self.letak_petak[n].distance(p)))
            .filter(|&(_, jarak)| jarak < 0.75)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n)
    }

    /// Tempat pelampung jatuh kalau memancing dari `p`. Arah hadap didahulukan.
    pub fn tempat_lempar(&self, p: Vec2, hadap: Vec2) -> Option<Vec2> {
        // Lebih jauh dari ini air tertutup pohon di seberang
        const BATAS_SEBERANG: f32 = 27.5;
        let kosong = |q: Vec2| {
            q.y < BATAS_SEBERANG
                && sel(&self.pijakan, q) == b'~'
                && !self.benda.iter().any(|b| b.mengapung && b.telapak.contains(q))
        };
        let arah = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, std::f32::consts::PI];
        arah.iter().map(|&a| Vec2::from_angle(a).rotate(hadap)).find_map(|a| {
            // Harus berdiri tepat di tepi air, bukan di tengah jalan
            if ![0.5, 0.8, 1.1].iter().any(|&j| sel(&self.pijakan, p + a * j) == b'~') {
                return None;
            }
            [2.6, 2.2, 1.8, 1.4, 1.1].iter().map(|&j| p + a * j).find(|&q| kosong(q))
        })
    }

    /// Jukung muat di `p` dengan haluan `arah`.
    pub fn bisa_dilayari(&self, p: Vec2, arah: f32) -> bool {
        muat_jukung(p, arah, |q| {
            let kena = |b: &Benda| b.mengapung && b.nama != "jukungAyah" && b.telapak.contains(q);
            sel(&self.pijakan, q) == b'~' && !self.benda.iter().any(kena)
        })
    }

    /// Sedekat apa ke sungai: 1 di tepi air, 0 kalau jauh.
    pub fn dekat_air(&self, p: Vec2) -> f32 {
        let basah = |r: i32| (0..8).any(|a| sel(&self.pijakan, p + Vec2::from_angle(a as f32 * 0.785) * r as f32) == b'~');
        (1..=8).find(|&r| basah(r)).map_or(0.0, |r| 1.0 - (r - 1) as f32 / 8.0)
    }

    /// Berdiri di atas papan titian: ada air di dua sisi atau lebih.
    pub fn di_titian(&self, p: Vec2) -> bool {
        [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().filter(|&&a| sel(&self.pijakan, p + a * 1.1) == b'~').count() >= 2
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

    /// Tanah basah dan penanda petak yang sedang dituju.
    pub fn gambar_petak(&self, kamera: &Kamera, petak: &[Petak], dituju: Option<usize>) {
        let kotak = |p: Vec2, l: f32, t: f32| {
            [vec2(-l, -t), vec2(l, -t), vec2(l, t), vec2(-l, t)]
                .map(|d| kamera.ke_layar(iso(p + d) - vec2(0.0, 4.0)))
        };
        for (n, &p) in self.letak_petak.iter().enumerate() {
            if petak[n].basah {
                let [a, b, c, d] = kotak(p, 0.32, 0.25);
                let warna = Color::new(0.16, 0.12, 0.13, 0.5);
                draw_triangle(a, b, c, warna);
                draw_triangle(a, c, d, warna);
            }
            if dituju == Some(n) {
                let q = kotak(p, 0.38, 0.29);
                for i in 0..4 {
                    let (a, b) = (q[i], q[(i + 1) % 4]);
                    draw_line(a.x, a.y, b.x, b.y, 2.2 * kamera.zoom(), crate::tampilan::BERAS);
                }
            }
        }
    }

    /// Lubuk: riak melingkar dan bayangan ikan besar yang berputar di bawahnya.
    pub fn gambar_lubuk(&self, kamera: &Kamera, lubuk: impl Iterator<Item = Vec2>) {
        let (z, waktu) = (kamera.zoom(), get_time() as f32);
        for l in lubuk {
            let p = kamera.ke_layar(iso(l));
            for i in 0..3 {
                let a = waktu * 0.5 + i as f32 * 2.1;
                let ikan = p + vec2(a.cos() * 34.0, a.sin() * 15.0) * z;
                let arah = vec2(-a.sin() * 34.0, a.cos() * 15.0).to_angle().to_degrees();
                draw_ellipse(ikan.x, ikan.y, 15.0 * z, 4.6 * z, arah, Color::new(0.10, 0.25, 0.25, 1.0));
            }
            for i in 0..3 {
                let umur = (waktu * 0.28 + i as f32 / 3.0 + l.x).fract();
                let warna = Color::new(0.96, 0.90, 0.78, (umur * std::f32::consts::PI).sin() * 0.55);
                draw_ellipse_lines(p.x, p.y, (12.0 + umur * 50.0) * z, (5.5 + umur * 23.0) * z, 0.0, 1.8 * z, warna);
            }
        }
    }

    /// Cahaya jendela. `terang` 0 siang, 1 malam.
    pub fn gambar_lampu(&self, kamera: &Kamera, cahaya: &Texture2D, terang: f32) {
        for &(p, besar) in &self.lampu {
            sinar(cahaya, kamera.ke_layar(p), 62.0 * besar * kamera.zoom(), terang * 0.75);
        }
    }

    /// Menggambar benda dari belakang ke depan, orang diselipkan di urutannya.
    /// Benda yang menutupi `aku` menjadi tembus pandang.
    pub fn gambar_benda(
        &mut self,
        kamera: &Kamera,
        atlas: &Atlas,
        orang: &mut Vec<&Pemain>,
        aku: Option<&Pemain>,
        lembar: &Texture2D,
        dt: f32,
    ) {
        let z = kamera.zoom();
        let layar = Rect::new(0.0, 0.0, screen_width(), screen_height());
        // Yang paling depan di awal, supaya bisa diambil dari belakang daftar
        orang.sort_by(|a, b| (b.posisi.x + b.posisi.y).total_cmp(&(a.posisi.x + a.posisi.y)));

        for b in &mut self.benda {
            let Some(g) = &b.gambar else { continue };
            if self.jukung_didayung && b.nama == "jukungAyah" {
                continue;
            }
            let mut titik = kamera.ke_layar(iso(b.posisi));
            let sudut = titik - g.jangkar * z;
            let kotak = Rect::new(sudut.x, sudut.y, g.ukuran.x * z, g.ukuran.y * z);
            if !kotak.overlaps(&layar) {
                continue;
            }

            let tertutup = |p: &Pemain| {
                let kaki = kamera.ke_layar(iso(p.posisi));
                let badan = match p.jukung {
                    Some(_) => Rect::new(kaki.x - 70.0 * z, kaki.y - 50.0 * z, 140.0 * z, 70.0 * z),
                    None => Rect::new(kaki.x - 12.0 * z, kaki.y - 60.0 * z, 24.0 * z, 60.0 * z),
                };
                kotak.overlaps(&badan) && b.di_depan(p.posisi)
            };
            if let Some(n) = orang.iter().position(|p| tertutup(p)) {
                for p in orang.drain(n..).rev() {
                    p.gambar_di_kampung(lembar, atlas, kamera.ke_layar(iso(p.posisi)), z);
                }
            }
            if b.nama == "kandangDepan" {
                self.kawanan.gambar(kamera, atlas); // di belakang pagar depannya
            }
            let menutupi = aku.is_some_and(|p| {
                let dada = kamera.ke_layar(iso(p.posisi)) - vec2(0.0, 30.0 * z);
                !b.mengapung
                    && kotak.h > 70.0 * z
                    && dada.x > kotak.x + kotak.w * 0.12
                    && dada.x < kotak.right() - kotak.w * 0.12
                    && dada.y > kotak.y + kotak.h * 0.1
                    && tertutup(p)
            });
            let tujuan = if menutupi { 1.0 } else { 0.0 };
            b.pudar += (tujuan - b.pudar) * (1.0 - (-9.0 * dt).exp());

            if b.mengapung {
                titik.y += (get_time() as f32 * 1.4 + b.posisi.x).sin() * 1.3 * z;
            }
            let warna = Color::new(1.0, 1.0, 1.0, 1.0 - b.pudar * 0.6);
            atlas.gambar_potongan(g, titik, z, warna);
        }
        for p in orang.drain(..).rev() {
            p.gambar_di_kampung(lembar, atlas, kamera.ke_layar(iso(p.posisi)), z);
        }
    }
}

/// Bulatan cahaya kunyit yang memudar ke tepi.
pub fn sinar(cahaya: &Texture2D, p: Vec2, jari: f32, alfa: f32) {
    let param = DrawTextureParams {
        dest_size: Some(Vec2::splat(jari * 2.0)),
        ..Default::default()
    };
    draw_texture_ex(cahaya, p.x - jari, p.y - jari, Color::new(1.0, 0.78, 0.36, alfa), param);
}

/// Badan jukung dan kedua ujungnya harus di air, tidak terlalu dekat ke seberang yang tertutup pohon.
fn muat_jukung(p: Vec2, arah: f32, air: impl Fn(Vec2) -> bool) -> bool {
    let ujung = Vec2::from_angle(arah) * 1.25;
    p.y < 27.4 && (0..8).all(|i| air(p + Vec2::from_angle(i as f32 * 0.785) * 0.5)) && air(p + ujung) && air(p - ujung)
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

#[cfg(test)]
mod tes {
    use super::*;

    /// Dari tambatan, jukung harus bisa sampai ke semua lubuk.
    #[test]
    fn lubuk_terjangkau_jukung() {
        use crate::{dunia::LUBUK, jukung::TAMBATAN};
        let peta: Vec<&[u8]> = include_str!("../aset/pijakan.txt").lines().map(str::as_bytes).collect();
        let muat = |x: i32, y: i32, n: i32| {
            muat_jukung(vec2(x as f32, y as f32) / SEL, n as f32 * std::f32::consts::FRAC_PI_8, |q| sel(&peta, q) == b'~')
        };
        assert!(muat_jukung(TAMBATAN, std::f32::consts::FRAC_PI_2, |q| sel(&peta, q) == b'~'), "tersangkut di tambatan");
        let mut sudah = std::collections::HashSet::new();
        let mut antre = vec![((TAMBATAN.x * SEL) as i32 + 1, (TAMBATAN.y * SEL) as i32, 4)];
        while let Some((x, y, n)) = antre.pop() {
            if muat(x, y, n) && sudah.insert((x, y, n)) {
                antre.extend([(x + 1, y, n), (x - 1, y, n), (x, y + 1, n), (x, y - 1, n), (x, y, (n + 1) % 8), (x, y, (n + 7) % 8)]);
            }
        }
        for l in LUBUK {
            let dekat = sudah.iter().any(|&(x, y, _)| vec2(x as f32, y as f32).distance(l * SEL) < 2.0);
            assert!(dekat, "lubuk {l} tidak terjangkau");
        }
    }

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
            ("depan kandang", 4.1, 19.6),
        ] {
            assert!(sudah.contains(&((x * SEL) as i32, (y * SEL) as i32)), "{nama} tidak terjangkau");
        }
    }
}
