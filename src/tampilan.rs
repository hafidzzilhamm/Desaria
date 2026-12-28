//! Papan, tombol, dan tulisan di atas permainan.

use crate::bareng::{Bareng, SAPAAN};
use crate::barang::{Barang, SEMUA};
use crate::cerita::{BAB, LANGKAH, PERMINTAAN};
use crate::dunia::{Dunia, Isi, Minta, DAGANGAN, PERBAIKAN, TANAMAN};
use crate::efek::lenting;
use crate::gambar::{tekstur, Atlas};
use crate::mancing::{Nilai, Tarikan, WAKTU_GIGIT};
use crate::pemain::Pemain;
use crate::rupa::{Rupa, WARNA_KAIN};
use macroquad::prelude::*;

pub const ULIN: Color = Color::new(0.290, 0.184, 0.141, 1.0);
pub const BERAS: Color = Color::new(0.957, 0.902, 0.784, 1.0);
pub const DAUN: Color = Color::new(0.435, 0.541, 0.235, 1.0);
pub const KUNYIT: Color = Color::new(0.890, 0.639, 0.169, 1.0);
pub const BATA: Color = Color::new(0.710, 0.325, 0.184, 1.0);
pub const SUNGAI: Color = Color::new(0.247, 0.455, 0.439, 1.0);

const HIJAU: Color = Color::new(0.64, 0.82, 0.31, 1.0);

const TEPI: f32 = 14.0;

/// Ukuran tombol dan tulisan menyesuaikan layar.
fn skala() -> f32 {
    (screen_width().min(screen_height()) / 420.0).clamp(0.85, 1.2)
}
fn alfa(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn tombol_aksi() -> Rect {
    let (l, t) = (158.0 * skala(), 56.0 * skala());
    Rect::new(screen_width() - l - TEPI, screen_height() - t - TEPI - 6.0, l, t)
}
pub fn tombol_bibit() -> Rect {
    let a = tombol_aksi();
    Rect::new(a.x - a.h * 1.25 - 12.0, a.y, a.h * 1.25, a.h)
}
pub fn tombol_bakul() -> Rect {
    let s = 54.0 * skala();
    Rect::new(screen_width() - s - TEPI, TEPI, s, s)
}

fn di_bawah(k: Rect) -> Rect {
    Rect::new(k.x, k.bottom() + 16.0, k.w, k.h)
}
pub fn tombol_bareng() -> Rect {
    di_bawah(tombol_bakul())
}
pub fn tombol_sapa() -> Rect {
    di_bawah(tombol_bareng())
}
pub fn pilihan_sapa(n: usize) -> Rect {
    let (s, k) = (skala(), tombol_sapa());
    let (l, t) = (136.0 * s, 36.0 * s);
    Rect::new(k.x - l - 14.0, k.y + n as f32 * (t + 11.0), l, t)
}
/// Tombol di layar judul, `n` dari `jumlah`.
pub fn tombol_judul(n: usize, jumlah: usize) -> Rect {
    let s = skala();
    let (l, t) = (210.0 * s, 50.0 * s);
    let bawah = screen_height() - 34.0 * s - (jumlah - n) as f32 * (t + 16.0) + 16.0;
    Rect::new((screen_width() - l) / 2.0, bawah, l, t)
}

/// Papan kecil di atas selama menarik ikan. Di layar berdiri letaknya di bawah papan hari.
fn papan_tarikan() -> Rect {
    let s = skala();
    let y = if screen_width() > screen_height() { 0.0 } else { 98.0 * s };
    Rect::new(screen_width() / 2.0 - 125.0 * s, TEPI + y, 250.0 * s, 44.0 * s)
}

/// Titik tengah dan jari-jari satu bulatan di layar.
pub fn letak_bulatan(letak: Vec2) -> (Vec2, f32) {
    let (l, t, s) = (screen_width(), screen_height(), skala());
    let r = (50.0 * s).min(t * 0.11);
    let (atas, bawah) = (papan_tarikan().bottom() + r + 14.0, t - r - 10.0 * s);
    let setengah = vec2((l / 2.0 - r - 10.0).min(250.0 * s), ((bawah - atas) / 2.0).min(210.0 * s));
    (vec2(l / 2.0, (atas + bawah) / 2.0) + letak * setengah, r)
}

/// Tombol suara di dalam papan catatan.
pub fn tombol_suara_catatan() -> Rect {
    let (k, s) = papan_catatan();
    Rect::new(k.right() - 54.0 * s, k.y + 12.0 * s, 38.0 * s, 38.0 * s)
}
fn papan_catatan() -> (Rect, f32) {
    let s = skala().min((screen_height() - 24.0) / 372.0);
    let l = (430.0 * s).min(screen_width() - 28.0);
    (Rect::new((screen_width() - l) / 2.0, (screen_height() - 360.0 * s) / 2.0, l, 360.0 * s), s)
}

/// Papan tujuan di bawah papan hari. Tingginya mengikuti panjang tulisan.
fn papan_tujuan(baris: usize) -> Rect {
    let s = skala();
    Rect::new(TEPI, TEPI + 98.0 * s, 222.0 * s, (30.0 + baris as f32 * 17.0) * s)
}

/// Tiga pilihan di panel rumah, lalu tombol tutup.
pub fn tata_rumah() -> (Rect, [Rect; 3], Rect) {
    let s = skala().min((screen_height() - 24.0) / 272.0);
    let l = (350.0 * s).min(screen_width() - 28.0);
    let k = Rect::new((screen_width() - l) / 2.0, (screen_height() - 264.0 * s) / 2.0, l, 264.0 * s);
    let baris = |n: usize| Rect::new(k.x + 16.0 * s, k.y + (60.0 + n as f32 * 65.0) * s, l - 32.0 * s, 54.0 * s);
    (k, [baris(0), baris(1), baris(2)], Rect::new(k.right() - 50.0 * s, k.y + 12.0 * s, 34.0 * s, 34.0 * s))
}

/// Skala lukisan dan letak sudut kiri atasnya. `fokus`: tinggi bagian lukisan yang harus kelihatan.
fn tata_lukisan(fokus: f32) -> (f32, Vec2) {
    const UKURAN: Vec2 = vec2(1200.0, 900.0);
    let (l, t) = (screen_width(), screen_height());
    // Di layar berdiri lukisan mengisi bagian atas saja, sisanya untuk kotak obrolan
    let tinggi = if l > t { t } else { t * 0.72 };
    let z = (l / UKURAN.x).max(tinggi / UKURAN.y);
    let y = (if l > t { t * 0.28 } else { tinggi * 0.40 } - fokus * z).max(tinggi - UKURAN.y * z).min(0.0);
    (z, vec2(l / 2.0 - 600.0 * z, y))
}

/// Letak semua pilihan di layar pembuatan tokoh.
pub struct TataTokoh {
    pub panel: Rect,
    pub nama: Rect,
    pub jenis: [Rect; 2],
    pub rambut: [Rect; 2],
    pub warna_rambut: [Rect; 4],
    pub baju: [Rect; 2],
    pub warna_baju: [Rect; 5],
    pub putar: Rect,
    pub mulai: Rect,
}

pub fn tata_tokoh() -> TataTokoh {
    let s = skala().min((screen_width() - 24.0) / 366.0).min((screen_height() - 24.0) / 352.0);
    let panel = Rect::new((screen_width() - 366.0 * s) / 2.0, (screen_height() - 352.0 * s) / 2.0, 366.0 * s, 352.0 * s);
    let (x, l) = (panel.x + 128.0 * s, 224.0 * s);
    let kotak = |baris: f32, geser: f32, lebar: f32| Rect::new(x + geser * s, panel.y + (16.0 + baris * 45.0) * s, lebar * s, 34.0 * s);
    let panah = |baris: f32| [kotak(baris, 0.0, 38.0), kotak(baris, 224.0 - 38.0, 38.0)];
    TataTokoh {
        nama: Rect::new(x, panel.y + 16.0 * s, l, 34.0 * s),
        jenis: [kotak(1.0, 0.0, 108.0), kotak(1.0, 116.0, 108.0)],
        rambut: panah(2.0),
        warna_rambut: std::array::from_fn(|i| kotak(3.0, i as f32 * 45.0, 38.0)),
        baju: panah(4.0),
        warna_baju: std::array::from_fn(|i| kotak(5.0, i as f32 * 45.0, 38.0)),
        putar: Rect::new(panel.x + 14.0 * s, panel.y + 16.0 * s, 100.0 * s, 259.0 * s),
        mulai: Rect::new(panel.x + 14.0 * s, panel.y + 292.0 * s, panel.w - 28.0 * s, 42.0 * s),
        panel,
    }
}

/// Letak kotak di panel warung.
pub struct TataWarung {
    s: f32,
    pub panel: Rect,
    pub tab: [Rect; 2],
    pub tutup: Rect,
    pub sel: Vec<Rect>,
    pub semua: Rect,
}

pub fn tata_warung(jumlah: usize) -> TataWarung {
    let (l, t) = (screen_width(), screen_height());
    let datar = l > t;
    // Panel selalu cukup untuk isi terbanyak supaya letaknya tidak berubah-ubah
    let (kolom, baris) = if datar { (5, 2) } else { (3, 4) };
    let penuh = vec2(kolom as f32 * 106.0 + 26.0, baris as f32 * 98.0 + 122.0);
    let s = 1.2f32.min((l - 24.0) / penuh.x).min((t - 24.0) / penuh.y);
    let panel = Rect::new((l - penuh.x * s) / 2.0, (t - penuh.y * s) / 2.0, penuh.x * s, penuh.y * s);
    let di = |x: f32, y: f32, l: f32, t: f32| Rect::new(panel.x + x * s, panel.y + y * s, l * s, t * s);
    TataWarung {
        s,
        tab: [di(16.0, 14.0, 84.0, 36.0), di(108.0, 14.0, 84.0, 36.0)],
        tutup: di(penuh.x - 52.0, 14.0, 36.0, 36.0),
        sel: (0..jumlah).map(|i| di(16.0 + (i % kolom) as f32 * 106.0, 62.0 + (i / kolom) as f32 * 98.0, 98.0, 90.0)).collect(),
        semua: di(penuh.x - 186.0, penuh.y - 50.0, 170.0, 36.0),
        panel,
    }
}

/// Barang di bakul yang laku dijual. Bibit tidak ikut supaya tidak terjual tak sengaja.
pub fn bisa_dijual(d: &Dunia) -> Vec<Barang> {
    SEMUA.into_iter().filter(|&b| d.punya(b) > 0 && !b.bibit()).collect()
}

pub fn rupiah(n: u32) -> String {
    let angka = n.to_string();
    let mut hasil = String::from("Rp");
    for (i, c) in angka.chars().enumerate() {
        if i > 0 && (angka.len() - i).is_multiple_of(3) {
            hasil.push('.');
        }
        hasil.push(c);
    }
    hasil
}

pub struct Tampilan {
    huruf: Font,
    logo: Texture2D,
}

impl Tampilan {
    pub fn muat() -> Self {
        Self {
            huruf: load_ttf_font_from_bytes(include_bytes!("../aset/huruf.ttf")).expect("huruf rusak"),
            logo: tekstur(include_bytes!("../aset/logo.png")),
        }
    }

    fn lebar(&self, teks: &str, ukuran: f32) -> f32 {
        let dpi = screen_dpi_scale();
        measure_text(teks, Some(&self.huruf), (ukuran * dpi) as u16, 1.0 / dpi).width
    }

    /// `rata` 0 = mulai dari x, 0.5 = di tengah x, 1 = berakhir di x. `y` titik tengah huruf.
    fn tulis(&self, teks: &str, x: f32, y: f32, ukuran: f32, rata: f32, warna: Color) {
        // Huruf dibuat sebesar piksel asli layar, lalu dikecilkan supaya tajam
        let dpi = screen_dpi_scale();
        let param = TextParams {
            font: Some(&self.huruf),
            font_size: (ukuran * dpi) as u16,
            font_scale: 1.0 / dpi,
            color: warna,
            ..Default::default()
        };
        draw_text_ex(teks, x - self.lebar(teks, ukuran) * rata, y + ukuran * 0.3, param);
    }

    fn papan(&self, k: Rect, a: f32) {
        draw_rectangle(k.x - 3.0, k.y - 3.0, k.w + 6.0, k.h + 9.0, alfa(ULIN, a));
        draw_rectangle(k.x, k.y, k.w, k.h, alfa(BERAS, a));
        draw_rectangle(k.x, k.y + k.h - 4.0, k.w, 4.0, alfa(KUNYIT, a));
    }

    /// Papan sebesar tulisannya, di tengah layar.
    fn papan_teks(&self, teks: &str, x: f32, y: f32, ukuran: f32, a: f32) {
        let ukuran = ukuran.min(ukuran * screen_width() * 0.86 / self.lebar(teks, ukuran));
        let (l, t) = (self.lebar(teks, ukuran) + ukuran * 2.0, ukuran * 2.3);
        self.papan(Rect::new(x - l / 2.0, y - t / 2.0, l, t), a);
        self.tulis(teks, x, y - 1.0, ukuran, 0.5, alfa(ULIN, a));
    }

    fn batang(&self, k: Rect, isi: f32, warna: Color) {
        draw_rectangle(k.x - 2.0, k.y - 2.0, k.w + 4.0, k.h + 4.0, ULIN);
        draw_rectangle(k.x, k.y, k.w, k.h, Color::from_hex(0xD8BE8C));
        draw_rectangle(k.x, k.y, k.w * isi.clamp(0.0, 1.0), k.h, warna);
    }

    fn tombol(&self, k: Rect, teks: &str, ukuran: f32, dipilih: bool) {
        draw_rectangle(k.x - 2.5, k.y - 2.5, k.w + 5.0, k.h + 7.0, ULIN);
        draw_rectangle(k.x, k.y, k.w, k.h, if dipilih { KUNYIT } else { BERAS });
        self.tulis(teks, k.center().x, k.center().y, ukuran, 0.5, ULIN);
    }

    fn panah(&self, k: Rect, kanan: bool) {
        self.tombol(k, "", 1.0, false);
        let (c, a) = (k.center(), k.h * 0.2);
        let arah = if kanan { a } else { -a };
        draw_triangle(c + vec2(arah, 0.0), c + vec2(-arah, -a * 1.2), c + vec2(-arah, a * 1.2), ULIN);
    }

    /// 0 = semua bunyi, 1 = tanpa musik, 2 = senyap.
    fn tombol_suara(&self, k: Rect, suara: u32, atlas: &Atlas) {
        self.tombol(k, "", 1.0, false);
        atlas.gambar(["suara", "suaraSaja", "senyap"][suara as usize], k.center(), k.w / 48.0, WHITE);
    }

    pub fn judul(&self, tombol: &[&str], suara: u32, atlas: &Atlas) {
        self.tombol_suara(tombol_bakul(), suara, atlas);
        let (l, t) = (screen_width(), screen_height());
        let lebar = (l * 0.86).min(t * 0.95).min(640.0);
        let tinggi = lebar * self.logo.height() / self.logo.width();
        let y = (t * 0.2 - tinggi * 0.4).max(8.0);
        let param = DrawTextureParams {
            dest_size: Some(vec2(lebar, tinggi)),
            ..Default::default()
        };
        draw_texture_ex(&self.logo, (l - lebar) / 2.0, y, WHITE, param);
        for (n, teks) in tombol.iter().enumerate() {
            self.tombol(tombol_judul(n, tombol.len()), teks, 20.0 * skala(), n == 0);
        }
    }

    pub fn buat_tokoh(&self, r: &Rupa, nama: &str, contoh: &Pemain, lembar: &Texture2D, ganti: bool) {
        let k = tata_tokoh();
        let s = k.nama.h / 34.0;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.35));
        self.papan(k.panel, 1.0);
        draw_rectangle(k.putar.x, k.putar.y, k.putar.w, k.putar.h, Color::from_hex(0xDCC79A));
        let kaki = vec2(k.putar.center().x, k.putar.y + k.putar.h * 0.74);
        contoh.gambar(lembar, kaki, 2.1 * s);
        self.tulis("Ketuk: balik", kaki.x, k.putar.bottom() - 16.0 * s, 12.0 * s, 0.5, ULIN);

        self.tombol(k.nama, if nama.is_empty() { "Isi nama..." } else { nama }, 17.0 * s, false);
        self.tombol(k.jenis[0], "Cowok", 16.0 * s, !r.cewek);
        self.tombol(k.jenis[1], "Cewek", 16.0 * s, r.cewek);
        for (p, teks) in [(k.rambut, r.nama_rambut()), (k.baju, r.nama_baju())] {
            self.panah(p[0], false);
            self.panah(p[1], true);
            self.tulis(teks, (p[0].x + p[1].right()) / 2.0, p[0].center().y, 15.0 * s, 0.5, ULIN);
        }
        let pilih = |kotak: Rect, warna: u32, dipilih: bool| {
            let tepi = if dipilih { 5.0 } else { 2.5 };
            draw_rectangle(kotak.x - tepi, kotak.y - tepi, kotak.w + tepi * 2.0, kotak.h + tepi * 2.0, ULIN);
            if dipilih {
                draw_rectangle(kotak.x - 2.5, kotak.y - 2.5, kotak.w + 5.0, kotak.h + 5.0, KUNYIT);
            }
            draw_rectangle(kotak.x, kotak.y, kotak.w, kotak.h, Color::from_hex(warna));
        };
        for (i, w) in r.pilihan_warna_rambut().into_iter().enumerate() {
            pilih(k.warna_rambut[i], w, r.warna_rambut as usize == i);
        }
        for (i, w) in WARNA_KAIN.into_iter().enumerate() {
            pilih(k.warna_baju[i], w, r.warna_baju as usize == i);
        }
        self.tombol(k.mulai, if ganti { "Selesai" } else { "Pulang ke kampung" }, 18.0 * s, true);
    }

    pub fn warung(&self, d: &Dunia, beli: bool, pasar: bool, atlas: &Atlas) {
        let jual = bisa_dijual(d);
        let k = tata_warung(if beli { DAGANGAN.len() } else { jual.len() });
        let s = k.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k.panel, 1.0);
        if pasar {
            let y = k.tab[0].center().y;
            self.tulis("Pasar terapung", k.tab[0].x + 4.0 * s, y, 20.0 * s, 0.0, ULIN);
        } else {
            self.tombol(k.tab[0], "Jual", 17.0 * s, !beli);
            self.tombol(k.tab[1], "Beli", 17.0 * s, beli);
        }
        self.tombol(k.tutup, "X", 17.0 * s, false);
        let bawah = k.semua.center().y;
        atlas.gambar("uang", vec2(k.panel.x + 34.0 * s, bawah), 0.8 * s, WHITE);
        self.tulis(&rupiah(d.uang), k.panel.x + 58.0 * s, bawah, 18.0 * s, 0.0, ULIN);

        let kotak = |c: Rect, gambar: &str, nama: &str, harga: u32, jumlah: Option<u32>, redup: bool| {
            draw_rectangle(c.x, c.y, c.w, c.h, Color::from_hex(0xE4D1A5));
            draw_rectangle_lines(c.x, c.y, c.w, c.h, 3.0, ULIN);
            let a = if redup { 0.4 } else { 1.0 };
            atlas.gambar(gambar, vec2(c.center().x, c.y + 29.0 * s), 1.05 * s, Color::new(1.0, 1.0, 1.0, a));
            self.tulis(nama, c.center().x, c.y + 59.0 * s, 12.0 * s, 0.5, alfa(ULIN, a));
            self.tulis(&rupiah(harga), c.center().x, c.y + 76.0 * s, 13.0 * s, 0.5, alfa(BATA, a));
            if let Some(n) = jumlah {
                self.tulis(&format!("x{n}"), c.right() - 7.0 * s, c.y + 12.0 * s, 13.0 * s, 1.0, ULIN);
            }
        };
        if beli {
            for (c, b) in k.sel.iter().zip(&DAGANGAN) {
                let (gambar, nama, jumlah) = match b.isi {
                    Isi::Bibit(b) => (b.gambar(), b.nama(), Some(d.punya(b))),
                    Isi::Makanan { nama, gambar, .. } => (gambar, nama, None),
                };
                kotak(*c, gambar, nama, b.harga, jumlah, d.uang < b.harga);
            }
            self.tulis("Makanan menambah energi", k.panel.right() - 16.0 * s, bawah, 12.0 * s, 1.0, ULIN);
        } else if jual.is_empty() {
            let c = k.panel.center();
            self.tulis("Bakulmu belum ada isinya.", c.x, c.y - 12.0 * s, 16.0 * s, 0.5, ULIN);
            self.tulis(if pasar { "Besok pagi datang lagi." } else { "Bawa ikan atau hasil kebun ke sini." }, c.x, c.y + 14.0 * s, 14.0 * s, 0.5, ULIN);
        } else {
            for (c, &b) in k.sel.iter().zip(&jual) {
                kotak(*c, b.gambar(), b.nama(), b.harga_di(pasar), Some(d.punya(b)), false);
            }
            let total = jual.iter().map(|&b| b.harga_di(pasar) * d.punya(b)).sum();
            self.tombol(k.semua, &format!("Jual semua {}", rupiah(total)), 13.0 * s, true);
        }
    }

    /// Memecah kalimat supaya muat di lebar tertentu.
    fn bungkus(&self, teks: &str, ukuran: f32, lebar: f32) -> Vec<String> {
        let mut baris = vec![String::new()];
        for kata in teks.split(' ') {
            let kini = baris.last_mut().expect("selalu ada satu baris");
            let coba = if kini.is_empty() { kata.to_string() } else { format!("{kini} {kata}") };
            if self.lebar(&coba, ukuran) <= lebar || kini.is_empty() {
                *kini = coba;
            } else {
                baris.push(kata.to_string());
            }
        }
        baris
    }

    /// Lukisan cerita. `orang` duduk di jukung: letak pinggang di lukisan dan sosoknya.
    pub fn lukisan(&self, gambar: &Texture2D, orang: &[(Vec2, Pemain)], lembar: &Texture2D) {
        // Lukisan tanpa orang adalah buku, tulisannya mulai lebih atas
        let (z, sudut) = tata_lukisan(if orang.is_empty() { 285.0 } else { 400.0 });
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), ULIN);
        let param = DrawTextureParams {
            dest_size: Some(vec2(1200.0, 900.0) * z),
            ..Default::default()
        };
        draw_texture_ex(gambar, sudut.x, sudut.y, WHITE, param);
        for (p, sosok) in orang {
            sosok.gambar_separuh(lembar, sudut + *p * z, 3.6 * z);
        }
    }

    /// Kotak obrolan. `huruf` adalah berapa huruf yang sudah muncul. Tanpa nama berarti narasi.
    pub fn obrolan(&self, nama: &str, teks: &str, huruf: usize, sosok: Option<&Pemain>, lembar: &Texture2D) {
        let s = skala();
        let lebar = (screen_width() - 28.0).min(620.0 * s);
        let k = Rect::new((screen_width() - lebar) / 2.0, screen_height() - 148.0 * s, lebar, 124.0 * s);
        if let Some(p) = sosok {
            p.gambar(lembar, vec2(k.x + 54.0 * s, k.y + 42.0 * s), 1.9 * s);
        }
        self.papan(k, 1.0);
        if !nama.is_empty() {
            let x = k.x + if sosok.is_some() { 104.0 } else { 18.0 } * s;
            let plat = Rect::new(x, k.y - 17.0 * s, self.lebar(nama, 16.0 * s) + 26.0 * s, 30.0 * s);
            self.tombol(plat, nama, 16.0 * s, true);
        }
        // Dibungkus dulu baru dipotong, supaya kata tidak pindah baris saat muncul
        let mut sisa = huruf;
        for (i, b) in self.bungkus(teks, 17.0 * s, k.w - 36.0 * s).iter().enumerate() {
            let tampil: String = b.chars().take(sisa).collect();
            sisa -= tampil.chars().count();
            self.tulis(&tampil, k.x + 18.0 * s, k.y + (34.0 + i as f32 * 24.0) * s, 17.0 * s, 0.0, ULIN);
        }
        if huruf >= teks.chars().count() {
            let y = k.bottom() - 18.0 * s + (get_time() as f32 * 5.0).sin() * 2.0;
            let x = k.right() - 20.0 * s;
            draw_triangle(vec2(x - 7.0, y - 4.0), vec2(x + 7.0, y - 4.0), vec2(x, y + 5.0), BATA);
        }
    }

    /// Nama kecil di atas kepala, dan sapaannya kalau ada.
    pub fn nama_orang(&self, kepala: Vec2, nama: &str, sapa: Option<&str>) {
        for d in [vec2(-1.2, 0.0), vec2(1.2, 0.0), vec2(0.0, -1.2), vec2(0.0, 1.2)] {
            self.tulis(nama, kepala.x + d.x, kepala.y + d.y, 13.0, 0.5, ULIN);
        }
        self.tulis(nama, kepala.x, kepala.y, 13.0, 0.5, BERAS);
        if let Some(t) = sapa {
            self.papan_teks(t, kepala.x, kepala.y - 28.0, 15.0, 1.0);
        }
    }

    pub fn tombol_bareng(&self, b: &Bareng, pilih_sapa: bool, atlas: &Atlas, sentuh: bool) {
        let k = tombol_bareng();
        self.papan(k, 1.0);
        atlas.gambar("bareng", k.center() - vec2(0.0, 2.0), k.w / 50.0, WHITE);
        self.tuts("M", k, sentuh);
        if !b.nyala {
            return;
        }
        let teks = format!("{} / {} orang", b.kode, b.tamu.len() + 1);
        self.papan_teks(&teks, k.x - 74.0 * skala(), k.center().y, 13.0 * skala(), 1.0);
        let k = tombol_sapa();
        self.papan(k, 1.0);
        atlas.gambar("bicara", k.center(), k.w / 54.0, WHITE);
        self.tuts("T", k, sentuh);
        if pilih_sapa {
            for (n, t) in SAPAAN.iter().enumerate() {
                self.tombol(pilihan_sapa(n), t, 15.0 * skala(), false);
            }
        }
    }

    /// Tujuan cerita di kiri atas. Menghasilkan kotaknya supaya bisa ditekan.
    pub fn kotak_tujuan(&self, d: &Dunia) -> Rect {
        let s = skala();
        papan_tujuan(self.bungkus(&d.teks_tujuan(), 13.0 * s, 200.0 * s).len())
    }

    pub fn tujuan(&self, d: &Dunia, sentuh: bool) {
        let s = skala();
        let k = self.kotak_tujuan(d);
        self.papan(k, 1.0);
        let judul = if d.tamat() { "Hari-hari biasa" } else { BAB[d.bab()] };
        self.tulis(judul, k.x + 11.0 * s, k.y + 14.0 * s, 12.0 * s, 0.0, BATA);
        for (i, b) in self.bungkus(&d.teks_tujuan(), 13.0 * s, 200.0 * s).iter().enumerate() {
            self.tulis(b, k.x + 11.0 * s, k.y + (32.0 + i as f32 * 17.0) * s, 13.0 * s, 0.0, ULIN);
        }
        self.tuts("C", Rect::new(k.right() - 14.0, k.y, 0.0, 0.0), sentuh);
    }

    /// Tanda di atas orang atau tempat yang dituju, atau panah di tepi layar kalau jauh.
    pub fn penanda(&self, p: Vec2, utama: bool) {
        let (l, t, s) = (screen_width(), screen_height(), skala());
        let naik = (get_time() as f32 * 4.0).sin() * 3.0;
        let warna = if utama { KUNYIT } else { BERAS };
        let aman = Rect::new(20.0, 20.0, l - 40.0, t - 40.0);
        if aman.contains(p) {
            let c = p - vec2(0.0, 14.0 * s + naik);
            for (besar, w) in [(1.0, ULIN), (0.72, warna)] {
                let a = 13.0 * s * besar;
                draw_triangle(c + vec2(-a, -a * 0.7), c + vec2(a, -a * 0.7), c + vec2(0.0, a), w);
            }
            return;
        }
        if !utama {
            return;
        }
        let tengah = vec2(l, t) / 2.0;
        let arah = (p - tengah).normalize_or_zero();
        // Dijauhkan dari papan dan tombol di sudut
        let jangkau = vec2(l / 2.0 - 34.0, t / 2.0 - 34.0) * if l > t { vec2(0.62, 0.9) } else { vec2(0.9, 0.5) };
        let c = tengah + arah * (jangkau.x / arah.x.abs().max(0.01)).min(jangkau.y / arah.y.abs().max(0.01)) + arah * naik;
        for (besar, w) in [(1.0, ULIN), (0.7, warna)] {
            let a = 17.0 * s * besar;
            let sisi = arah.perp() * a * 0.8;
            draw_triangle(c + arah * a, c - arah * a * 0.7 + sisi, c - arah * a * 0.7 - sisi, w);
        }
    }

    pub fn rumah(&self, d: &Dunia, atlas: &Atlas) {
        let (k, baris, tutup) = tata_rumah();
        let s = tutup.h / 34.0;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k, 1.0);
        self.tulis("Rumah Abah", k.x + 18.0 * s, tutup.center().y, 20.0 * s, 0.0, ULIN);
        self.tombol(tutup, "X", 17.0 * s, false);
        let (judul, ket) = match PERBAIKAN.get(d.rumah) {
            Some(p) => (format!("Perbaiki: {}", p.nama), format!("{}, energi penuh jadi {}", rupiah(p.harga), p.energi)),
            None => ("Rumah sudah selesai diperbaiki".to_string(), format!("Energi penuh {}", d.energi_penuh())),
        };
        let isi = [
            ("bantal", "Tidur".to_string(), "Ganti hari dan mengisi energi".to_string()),
            ("baju", "Ganti baju".to_string(), "Rambut dan baju bisa diganti kapan saja".to_string()),
            ("palu", judul, ket),
        ];
        for (n, (b, (ikon, judul, ket))) in baris.into_iter().zip(isi).enumerate() {
            self.tombol(b, "", 1.0, n == 0);
            atlas.gambar(ikon, vec2(b.x + 28.0 * s, b.center().y), 0.95 * s, WHITE);
            self.tulis(&judul, b.x + 58.0 * s, b.y + 19.0 * s, 16.0 * s, 0.0, ULIN);
            self.tulis(&ket, b.x + 58.0 * s, b.y + 38.0 * s, 12.0 * s, 0.0, ULIN);
        }
    }

    /// Catatan: cerita sampai mana, sisa utang, dan permintaan warga.
    pub fn catatan(&self, d: &Dunia, suara: u32, atlas: &Atlas) {
        let (k, s) = papan_catatan();
        let l = k.w;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k, 1.0);
        let x = k.x + 18.0 * s;
        atlas.gambar("buku", vec2(x + 12.0 * s, k.y + 30.0 * s), 0.9 * s, WHITE);
        self.tombol_suara(tombol_suara_catatan(), suara, atlas);
        let judul = match d.bab() {
            0 => "Prolog: Pulang".to_string(),
            n if n < BAB.len() => format!("Bab {n}: {}", BAB[n]),
            _ => format!("Tamat di hari ke-{}", d.hari_tamat),
        };
        self.tulis(&judul, x + 36.0 * s, k.y + 30.0 * s, 19.0 * s, 0.0, ULIN);
        let mut y = k.y + 66.0 * s;
        for b in self.bungkus(&d.teks_tujuan(), 15.0 * s, l - 36.0 * s) {
            self.tulis(&b, x, y, 15.0 * s, 0.0, ULIN);
            y += 20.0 * s;
        }
        y += 6.0 * s;
        let maju = d.langkah as f32 / LANGKAH.len() as f32;
        self.batang(Rect::new(x, y, l - 36.0 * s, 9.0 * s), maju, DAUN);
        y += 28.0 * s;
        let utang = if d.sisa_utang() == 0 { "Utang Abah: lunas".to_string() } else { format!("Sisa utang Abah: {}", rupiah(d.sisa_utang())) };
        self.tulis(&utang, x, y, 15.0 * s, 0.0, BATA);

        y += 36.0 * s;
        self.tulis("Permintaan warga", x, y, 16.0 * s, 0.0, ULIN);
        y += 26.0 * s;
        let mut kosong = true;
        for (n, p) in PERMINTAAN.iter().enumerate() {
            let (teks, warna) = match d.keadaan_minta(n) {
                Minta::Jalan => (d.teks_minta(n), ULIN),
                Minta::Selesai => (format!("{}, selesai", p.nama), DAUN),
                _ => continue,
            };
            kosong = false;
            for b in self.bungkus(&teks, 13.0 * s, l - 36.0 * s) {
                self.tulis(&b, x, y, 13.0 * s, 0.0, warna);
                y += 17.0 * s;
            }
            y += 4.0 * s;
        }
        if kosong {
            self.tulis("Belum ada. Coba ngobrol dengan warga.", x, y, 13.0 * s, 0.0, ULIN);
        }
    }

    /// Judul bab di layar gelap.
    pub fn bab(&self, bab: usize, umur: f32) {
        let (l, t) = (screen_width(), screen_height());
        let a = (umur * 2.5).min(1.0);
        draw_rectangle(0.0, 0.0, l, t, Color::new(0.10, 0.13, 0.15, 1.0));
        self.tulis(&format!("Bab {bab}"), l / 2.0, t / 2.0 - 34.0, 18.0, 0.5, alfa(KUNYIT, a));
        let ukuran = 34.0f32.min(l / 13.0);
        self.tulis(BAB[bab], l / 2.0, t / 2.0 + 6.0, ukuran, 0.5, alfa(BERAS, (umur * 2.5 - 0.8).clamp(0.0, 1.0)));
    }

    pub fn tamat(&self, d: &Dunia, umur: f32) {
        let s = skala();
        let a = (umur * 1.2).min(1.0);
        let (l, t) = (screen_width(), screen_height());
        let k = Rect::new(l / 2.0 - 165.0 * s, t - 190.0 * s, 330.0 * s, 160.0 * s);
        self.papan(k, a);
        self.tulis("Tamat", l / 2.0, k.y + 34.0 * s, 30.0 * s, 0.5, alfa(ULIN, a));
        let hari = format!("Utang Abah lunas di hari ke-{}.", d.hari_tamat);
        let ket = [&hari, "Kampungnya masih di sini. Pasar terapung", "sekarang buka tiap pagi untukmu."];
        for (i, b) in ket.iter().enumerate() {
            self.tulis(b, l / 2.0, k.y + (72.0 + i as f32 * 20.0) * s, 14.0 * s, 0.5, alfa(ULIN, a));
        }
        if umur > 1.5 {
            self.tulis("Ketuk untuk kembali ke kampung", l / 2.0, k.bottom() - 16.0 * s, 12.0 * s, 0.5, BATA);
        }
    }

    /// Hari, jam, dan energi di kiri atas; bakul di kanan atas.
    pub fn status(&self, d: &Dunia, atlas: &Atlas, sentuh: bool) {
        let s = skala();
        let k = Rect::new(TEPI, TEPI, 176.0 * s, 82.0 * s);
        self.papan(k, 1.0);
        let y = k.y + 19.0 * s;
        // Dibulatkan ke 10 menit supaya angkanya tidak gelisah
        let menit = d.menit as u32 / 10 * 10;
        self.tulis(&format!("Hari {}", d.hari), k.x + 11.0 * s, y, 16.0 * s, 0.0, ULIN);
        self.tulis(&format!("{:02}.{:02}", menit / 60 % 24, menit % 60), k.right() - 11.0 * s, y, 16.0 * s, 1.0, ULIN);
        self.tulis("Energi", k.x + 11.0 * s, k.y + 41.0 * s, 12.0 * s, 0.0, ULIN);
        let batang = Rect::new(k.x + 58.0 * s, k.y + 37.0 * s, k.w - 69.0 * s, 9.0 * s);
        self.batang(batang, d.energi / d.energi_penuh(), if d.energi < 20.0 { BATA } else { DAUN });

        atlas.gambar("uang", vec2(k.x + 23.0 * s, k.y + 63.0 * s), 0.55 * s, WHITE);
        self.tulis(&rupiah(d.uang), k.x + 40.0 * s, k.y + 63.0 * s, 15.0 * s, 0.0, ULIN);

        let b = tombol_bakul();
        self.papan(b, 1.0);
        atlas.gambar("bakul", b.center() - vec2(0.0, 1.0), b.w / 50.0, WHITE);
        self.tuts("B", b, sentuh);
    }

    /// Petunjuk tombol papan ketik di sudut, hanya kalau tidak memakai sentuhan.
    fn tuts(&self, huruf: &str, k: Rect, sentuh: bool) {
        if !sentuh {
            draw_rectangle(k.x - 7.0, k.y - 8.0, 20.0, 20.0, ULIN);
            self.tulis(huruf, k.x + 3.0, k.y + 1.5, 13.0, 0.5, BERAS);
        }
    }

    pub fn aksi(&self, teks: &str, ikon: &str, atlas: &Atlas, sentuh: bool) {
        let k = tombol_aksi();
        self.papan(k, 1.0);
        atlas.gambar(ikon, vec2(k.x + k.h * 0.55, k.y + k.h * 0.47), k.h / 52.0, WHITE);
        self.tulis(teks, k.x + k.h * 1.02, k.y + k.h * 0.46, 18.0 * skala(), 0.0, ULIN);
        self.tuts("E", k, sentuh);
    }

    pub fn pilihan_bibit(&self, d: &Dunia, atlas: &Atlas, sentuh: bool) {
        let k = tombol_bibit();
        let bibit = TANAMAN[d.bibit].bibit;
        self.papan(k, 1.0);
        atlas.gambar(bibit.gambar(), vec2(k.x + k.w * 0.32, k.y + k.h * 0.47), k.h / 48.0, WHITE);
        self.tulis(&d.punya(bibit).to_string(), k.right() - 9.0, k.y + k.h * 0.46, 18.0 * skala(), 1.0, ULIN);
        self.tuts("Q", k, sentuh);
    }

    pub fn petunjuk(&self, teks: &str, a: f32) {
        self.papan_teks(teks, screen_width() / 2.0, screen_height() - 118.0 * skala(), 16.0, a);
    }

    pub fn pesan(&self, teks: &str, umur: f32) {
        let a = ((2.6 - umur) / 0.4).clamp(0.0, 1.0);
        // Di layar berdiri digeser ke bawah papan tujuan
        let y = if screen_width() > screen_height() { 40.0 } else { 232.0 } * skala() - 14.0 * (1.0 - lenting(umur / 0.25));
        self.papan_teks(teks, screen_width() / 2.0, y, 16.0, a);
    }

    /// Umpan dimakan: ajakan mengetuk, dengan sisa waktunya.
    pub fn gigit(&self, kepala: Vec2, sisa: f32) {
        let umur = WAKTU_GIGIT - sisa;
        let s = skala();
        self.papan_teks("Ketuk!", kepala.x, kepala.y - 26.0 * s, 24.0 * s * lenting(umur / 0.15).max(0.3), 1.0);
        let l = 76.0 * s;
        self.batang(Rect::new(kepala.x - l / 2.0, kepala.y + 8.0 * s, l, 6.0 * s), sisa / WAKTU_GIGIT, KUNYIT);
    }

    /// Bulatan yang harus diketuk, sisa pelampung, dan sejauh mana ikannya terangkat.
    pub fn tarikan(&self, t: &Tarikan, petunjuk: bool, atlas: &Atlas) {
        let (l, s) = (screen_width(), skala());
        draw_rectangle(0.0, 0.0, l, screen_height(), alfa(ULIN, 0.32 * (t.umur * 4.0).min(1.0)));

        let k = papan_tarikan();
        self.papan(k, 1.0);
        self.batang(Rect::new(k.x + 14.0 * s, k.y + 17.0 * s, k.w - 142.0 * s, 11.0 * s), t.selesai(), SUNGAI);
        for i in 0..t.nyawa {
            atlas.gambar("pelampung", vec2(k.right() - (18.0 + i as f32 * 23.0) * s, k.y + 30.0 * s), 1.1 * s, WHITE);
        }

        let tampak = |i: usize| t.bulatan.get(i).filter(|b| t.umur >= b.saat - t.muncul);
        let giliran = t.bulatan.iter().position(|b| b.nilai.is_none()).unwrap_or(usize::MAX);
        for i in 1..t.bulatan.len() {
            // Tali ke bulatan berikutnya supaya mata tahu harus ke mana
            if let (Some(a), Some(b), true) = (tampak(i - 1), tampak(i), i > giliran) {
                let ((p, r), (q, _)) = (letak_bulatan(a.letak), letak_bulatan(b.letak));
                let arah = (q - p).normalize_or_zero() * r;
                let (p, q) = (p + arah, q - arah);
                draw_line(p.x, p.y, q.x, q.y, 3.0 * s, alfa(BERAS, 0.7));
            }
        }
        for i in (0..t.bulatan.len()).rev() {
            let Some(b) = tampak(i) else { continue };
            let (p, r) = letak_bulatan(b.letak);
            let bulat = |r: f32, c: Color| draw_poly(p.x, p.y, 40, r, 0.0, c);
            let cincin = |r: f32, tebal: f32, c: Color| draw_poly_lines(p.x, p.y, 48, r, 0.0, tebal, c);
            let Some((nilai, kapan)) = b.nilai else {
                let sisa = (b.saat - t.umur) / t.muncul;
                let a = ((1.0 - sisa) * t.muncul / 0.18).clamp(0.0, 1.0);
                // Hijau berarti sekarang waktunya
                let kini = i == giliran && t.saatnya();
                let r = if kini { r * 1.06 } else { r };
                bulat(r + 3.0 * s, alfa(ULIN, a));
                bulat(r, alfa(if kini { HIJAU } else if i == giliran { KUNYIT } else { BERAS }, a));
                self.tulis(&(i + 1).to_string(), p.x, p.y, 34.0 * s, 0.5, alfa(ULIN, a));
                let r = r * (1.0 + 1.6 * sisa.max(0.0));
                cincin(r + 1.5 * s, 7.0 * s, alfa(ULIN, a));
                cincin(r, 4.0 * s, alfa(if kini { HIJAU } else { BERAS }, a));
                continue;
            };
            let u = (t.umur - kapan) / 0.45;
            if u >= 1.0 {
                continue;
            }
            let (teks, warna) = match nilai {
                Nilai::Pas => ("Pas!", HIJAU),
                Nilai::Lumayan => ("Lumayan", BERAS),
                Nilai::Meleset => ("Meleset", Color::from_hex(0xE27A55)),
            };
            if nilai != Nilai::Meleset {
                bulat(r * (1.0 + 0.2 * u), alfa(warna, 0.6 * (1.0 - u)));
                cincin(r * (1.0 + 0.9 * u * (2.0 - u)), 5.0 * s * (1.0 - u) + 0.5, alfa(warna, 1.0 - u));
            }
            let y = p.y - 16.0 * s * u;
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                self.tulis(teks, p.x + dx, y + dy, 20.0 * s, 0.5, alfa(ULIN, 1.0 - u * u));
            }
            self.tulis(teks, p.x, y, 20.0 * s, 0.5, alfa(warna, 1.0 - u * u));
        }
        if petunjuk && giliran == 0 {
            self.papan_teks("Ketuk waktu bulatannya hijau", l / 2.0, screen_height() - 34.0 * s, 15.0, 1.0);
        }
    }

    pub fn tangkapan(&self, b: Barang, ukuran: f32, rekor: bool, pas: bool, umur: f32, atlas: &Atlas) {
        let (l, t, s) = (screen_width(), screen_height(), skala());
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.35 * (umur * 5.0).min(1.0)));
        let besar = lenting(umur / 0.28);
        let k = Rect::new(l / 2.0 - 130.0 * s, t / 2.0 - 100.0 * s * besar, 260.0 * s, 190.0 * s * besar);
        self.papan(k, 1.0);
        if umur < 0.2 {
            return;
        }
        atlas.gambar(b.gambar(), vec2(l / 2.0, k.y + 62.0 * s), 3.0 * s * lenting((umur - 0.2) / 0.3), WHITE);
        self.tulis(b.nama(), l / 2.0, k.y + 124.0 * s, 24.0 * s, 0.5, ULIN);
        let ket = match (b, rekor) {
            (Barang::Sandal, _) => "Punya siapa, nah?".to_string(),
            (_, true) => format!("{ukuran:.0} cm, paling panjang sejauh ini"),
            _ if pas => format!("{ukuran:.0} cm, semua ketukan pas"),
            _ => format!("{ukuran:.0} cm"),
        };
        self.tulis(&ket, l / 2.0, k.y + 154.0 * s, 14.0 * s, 0.5, if rekor { BATA } else { ULIN });
    }

    pub fn bakul(&self, d: &Dunia, atlas: &Atlas) {
        let (l, t, s) = (screen_width(), screen_height(), skala());
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.45));
        let isi: Vec<Barang> = SEMUA.into_iter().filter(|&b| d.punya(b) > 0).collect();
        let sel = vec2(104.0, 82.0) * s;
        let kolom = (((l - 40.0) / sel.x) as usize).clamp(1, if t < 500.0 { 7 } else { 4 }).min(isi.len().max(3));
        let baris = isi.len().div_ceil(kolom).max(1);
        let ukuran = vec2(kolom as f32 * sel.x + 16.0, baris as f32 * sel.y + 54.0 * s);
        let k = Rect::new((l - ukuran.x) / 2.0, ((t - ukuran.y) / 2.0).max(10.0), ukuran.x, ukuran.y);
        self.papan(k, 1.0);
        self.tulis("Isi bakul", k.x + 18.0, k.y + 24.0 * s, 20.0 * s, 0.0, ULIN);
        for (i, b) in isi.into_iter().enumerate() {
            let p = vec2(k.x + 8.0 + (i % kolom) as f32 * sel.x, k.y + 44.0 * s + (i / kolom) as f32 * sel.y);
            let tengah = p + vec2(sel.x / 2.0, sel.y * 0.36);
            atlas.gambar(b.gambar(), tengah, 1.15 * s, WHITE);
            self.tulis(b.nama(), tengah.x, p.y + sel.y * 0.76, 12.0 * s, 0.5, ULIN);
            self.tulis(&d.punya(b).to_string(), p.x + sel.x - 12.0, p.y + sel.y * 0.55, 17.0 * s, 1.0, BATA);
        }
    }

    /// Layar gelap saat berganti hari. `gelap` 0 sampai 1.
    pub fn tidur(&self, gelap: f32, hari: u32, catatan: Option<&str>) {
        let (l, t) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, l, t, Color::new(0.10, 0.13, 0.15, gelap));
        if gelap >= 1.0 {
            self.tulis(&format!("Hari {hari}"), l / 2.0, t / 2.0, 38.0, 0.5, BERAS);
            if let Some(c) = catatan {
                self.tulis(c, l / 2.0, t / 2.0 + 40.0, 15.0, 0.5, KUNYIT);
            }
        }
    }
}

/// Warna langit menurut jam, dilapiskan tipis di atas kampung.
pub fn langit(menit: f32) {
    const JAM: [(f32, [f32; 4]); 8] = [
        (6.0, [0.98, 0.72, 0.52, 0.13]),
        (8.0, [1.00, 0.85, 0.55, 0.06]),
        (14.0, [0.98, 0.72, 0.30, 0.07]),
        (16.5, [0.95, 0.55, 0.20, 0.17]),
        (18.0, [0.62, 0.28, 0.26, 0.34]),
        (19.5, [0.10, 0.15, 0.27, 0.56]),
        (24.0, [0.06, 0.11, 0.21, 0.64]),
        (99.0, [0.06, 0.11, 0.21, 0.64]),
    ];
    let jam = (menit / 60.0).max(6.0);
    let i = JAM.iter().rposition(|k| k.0 <= jam).unwrap_or(0).min(JAM.len() - 2);
    let (a, b) = (JAM[i], JAM[i + 1]);
    let t = (jam - a.0) / (b.0 - a.0);
    let c: [f32; 4] = std::array::from_fn(|n| a.1[n] + (b.1[n] - a.1[n]) * t);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(c[0], c[1], c[2], c[3]));
}

/// 0 siang, 1 malam.
pub fn terang_lampu(menit: f32) -> f32 {
    ((menit / 60.0 - 17.3) / 1.7).clamp(0.0, 1.0)
}
