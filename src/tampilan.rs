//! Papan, tombol, dan tulisan di atas permainan.

use crate::bareng::{Bareng, SAPAAN};
use crate::barang::{Barang, SEMUA};
use crate::dunia::{Dunia, Isi, DAGANGAN, ENERGI_PENUH, TANAMAN};
use crate::efek::lenting;
use crate::gambar::{tekstur, Atlas};
use crate::mancing::Tarikan;
use crate::pemain::Pemain;
use crate::rupa::{Rupa, WARNA_KAIN};
use macroquad::prelude::*;

pub const ULIN: Color = Color::new(0.290, 0.184, 0.141, 1.0);
pub const BERAS: Color = Color::new(0.957, 0.902, 0.784, 1.0);
pub const DAUN: Color = Color::new(0.435, 0.541, 0.235, 1.0);
pub const KUNYIT: Color = Color::new(0.890, 0.639, 0.169, 1.0);
pub const BATA: Color = Color::new(0.710, 0.325, 0.184, 1.0);
pub const SUNGAI: Color = Color::new(0.247, 0.455, 0.439, 1.0);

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

    pub fn judul(&self, tombol: &[&str]) {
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

    pub fn buat_tokoh(&self, r: &Rupa, nama: &str, contoh: &Pemain, lembar: &Texture2D) {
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
        self.tombol(k.mulai, "Pulang ke kampung", 18.0 * s, true);
    }

    pub fn warung(&self, d: &Dunia, beli: bool, atlas: &Atlas) {
        let jual = bisa_dijual(d);
        let k = tata_warung(if beli { DAGANGAN.len() } else { jual.len() });
        let s = k.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k.panel, 1.0);
        self.tombol(k.tab[0], "Jual", 17.0 * s, !beli);
        self.tombol(k.tab[1], "Beli", 17.0 * s, beli);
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
            self.tulis("Bawa ikan atau hasil kebun ke sini.", c.x, c.y + 14.0 * s, 14.0 * s, 0.5, ULIN);
        } else {
            for (c, &b) in k.sel.iter().zip(&jual) {
                kotak(*c, b.gambar(), b.nama(), b.harga(), Some(d.punya(b)), false);
            }
            let total = jual.iter().map(|&b| b.harga() * d.punya(b)).sum();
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

    /// Kotak obrolan. `huruf` adalah berapa huruf yang sudah muncul.
    pub fn obrolan(&self, nama: &str, teks: &str, huruf: usize, sosok: &Pemain, lembar: &Texture2D) {
        let s = skala();
        let lebar = (screen_width() - 28.0).min(620.0 * s);
        let k = Rect::new((screen_width() - lebar) / 2.0, screen_height() - 148.0 * s, lebar, 124.0 * s);
        sosok.gambar(lembar, vec2(k.x + 54.0 * s, k.y + 42.0 * s), 1.9 * s);
        self.papan(k, 1.0);
        let plat = Rect::new(k.x + 104.0 * s, k.y - 17.0 * s, self.lebar(nama, 16.0 * s) + 26.0 * s, 30.0 * s);
        self.tombol(plat, nama, 16.0 * s, true);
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
        self.batang(batang, d.energi / ENERGI_PENUH, if d.energi < 20.0 { BATA } else { DAUN });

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
        let y = 128.0 * skala() - 14.0 * (1.0 - lenting(umur / 0.25));
        self.papan_teks(teks, screen_width() / 2.0, y, 16.0, a);
    }

    pub fn sentak(&self, kepala: Vec2, umur: f32) {
        self.papan_teks("Sentak!", kepala.x, kepala.y - 26.0, 22.0 * lenting(umur / 0.15).max(0.3), 1.0);
    }

    /// Batang tegangan senar dan jarak ikan.
    pub fn tarikan(&self, t: &Tarikan) {
        let s = skala();
        let lebar = (330.0 * s).min(screen_width() - 40.0);
        let k = Rect::new((screen_width() - lebar) / 2.0, screen_height() - 132.0 * s, lebar, 104.0 * s);
        self.papan(k, 1.0);
        let teks = if t.berontak { "Ikan berontak!" } else { "Tahan untuk menarik" };
        self.tulis(teks, k.center().x, k.y + 18.0 * s, 16.0 * s, 0.5, if t.berontak { BATA } else { ULIN });

        let (kiri, l) = (k.x + 76.0 * s, k.w - 92.0 * s);
        self.tulis("Senar", k.x + 13.0 * s, k.y + 47.0 * s, 14.0 * s, 0.0, ULIN);
        let warna = if t.tegang > 0.78 { BATA } else if t.tegang > 0.5 { KUNYIT } else { DAUN };
        let getar = if t.tegang > 0.78 { (get_time() as f32 * 50.0).sin() * 1.5 } else { 0.0 };
        self.batang(Rect::new(kiri + getar, k.y + 40.0 * s, l, 13.0 * s), t.tegang, warna);
        self.tulis("Ikan", k.x + 13.0 * s, k.y + 77.0 * s, 14.0 * s, 0.0, ULIN);
        self.batang(Rect::new(kiri, k.y + 70.0 * s, l, 13.0 * s), t.maju, SUNGAI);
    }

    pub fn tangkapan(&self, b: Barang, ukuran: f32, rekor: bool, umur: f32, atlas: &Atlas) {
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
