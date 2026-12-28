//! Papan, tombol, dan tulisan di atas permainan.

use crate::barang::{Barang, SEMUA};
use crate::dunia::{Dunia, ENERGI_PENUH, TANAMAN};
use crate::efek::lenting;
use crate::gambar::{tekstur, Atlas};
use crate::mancing::Tarikan;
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

    pub fn judul(&self) {
        let (l, t) = (screen_width(), screen_height());
        let lebar = (l * 0.86).min(t * 1.05).min(640.0);
        let tinggi = lebar * self.logo.height() / self.logo.width();
        let y = (t * 0.2 - tinggi * 0.35).max(12.0);
        let param = DrawTextureParams {
            dest_size: Some(vec2(lebar, tinggi)),
            ..Default::default()
        };
        draw_texture_ex(&self.logo, (l - lebar) / 2.0, y, WHITE, param);
        let goyang = (get_time() as f32 * 2.4).sin() * 3.0;
        self.papan_teks("Ketuk untuk mulai", l / 2.0, t * 0.86 + goyang, 22.0, 1.0);
    }

    /// Hari, jam, dan energi di kiri atas; bakul di kanan atas.
    pub fn status(&self, d: &Dunia, atlas: &Atlas, sentuh: bool) {
        let s = skala();
        let k = Rect::new(TEPI, TEPI, 172.0 * s, 60.0 * s);
        self.papan(k, 1.0);
        let y = k.y + 19.0 * s;
        // Dibulatkan ke 10 menit supaya angkanya tidak gelisah
        let menit = d.menit as u32 / 10 * 10;
        self.tulis(&format!("Hari {}", d.hari), k.x + 11.0 * s, y, 16.0 * s, 0.0, ULIN);
        self.tulis(&format!("{:02}.{:02}", menit / 60 % 24, menit % 60), k.right() - 11.0 * s, y, 16.0 * s, 1.0, ULIN);
        self.tulis("Energi", k.x + 11.0 * s, k.y + 41.0 * s, 12.0 * s, 0.0, ULIN);
        let batang = Rect::new(k.x + 58.0 * s, k.y + 37.0 * s, k.w - 69.0 * s, 9.0 * s);
        self.batang(batang, d.energi / ENERGI_PENUH, if d.energi < 20.0 { BATA } else { DAUN });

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
        let y = 112.0 * skala() - 14.0 * (1.0 - lenting(umur / 0.25));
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
        let teks = if t.berontak { "Ikan berontak, lepas dulu!" } else { "Tahan untuk menarik" };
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
