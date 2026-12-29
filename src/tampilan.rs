//! Papan, tombol, dan tulisan di atas permainan.

use crate::bahasa::{self, alih, rangkai};
use crate::bareng::{Bareng, SAPAAN};
use crate::barang::{singkat_berat, tulis_berat, Barang, Ikan, IKAN, SEMUA};
use crate::cerita::{BAB, BAB_PESANAN, LANGKAH, PERMINTAAN};
use crate::lomba::{aku_menang, Peserta, HADIAH};
use crate::dapur::{Matang, Wajan, LEBAR_PAS, RESEP};
use crate::dunia::{Khasiat, Dunia, Isi, Kabar, Minta, DAGANGAN, PASAR_BUKA, PERBAIKAN, TANAMAN};
use crate::efek::lenting;
use crate::gambar::{tekstur, Atlas};
use crate::mancing::{Nilai, Tarikan, WAKTU_GIGIT};
use crate::pemain::Pemain;
use crate::peta::iso;
use crate::rupa::{Rupa, WARNA_KAIN};
use crate::ternak::TERNAK;
use crate::setelan::{Setelan, PENUH};
use macroquad::prelude::*;

pub const ULIN: Color = Color::new(0.290, 0.184, 0.141, 1.0);
pub const BERAS: Color = Color::new(0.957, 0.902, 0.784, 1.0);
pub const DAUN: Color = Color::new(0.435, 0.541, 0.235, 1.0);
pub const KUNYIT: Color = Color::new(0.890, 0.639, 0.169, 1.0);
pub const BATA: Color = Color::new(0.710, 0.325, 0.184, 1.0);
pub const SUNGAI: Color = Color::new(0.247, 0.455, 0.439, 1.0);

const HIJAU: Color = Color::new(0.64, 0.82, 0.31, 1.0);

const TEPI: f32 = 14.0;
const SEL_BAKUL: Vec2 = vec2(104.0, 82.0);
const SEL_ALBUM: Vec2 = vec2(178.0, 148.0);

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
    // Di layar pendek dikecilkan supaya tiga tombol berjajar tidak menyentuh tombol aksi
    let s = (54.0 * skala()).min((tombol_aksi().y - TEPI - 42.0) / 3.0);
    Rect::new(screen_width() - s - TEPI, TEPI, s, s)
}

fn di_bawah(k: Rect) -> Rect {
    Rect::new(k.x, k.bottom() + 16.0, k.w, k.h)
}
pub fn tombol_setelan() -> Rect {
    di_bawah(tombol_bakul())
}
/// Hanya ada selama main bareng.
pub fn tombol_sapa() -> Rect {
    di_bawah(tombol_setelan())
}

/// Bagian kampung yang ada di gambar peta, dalam satuan gambar. Sama dengan yang di seni/bangun.js.
const WILAYAH: Rect = Rect::new(-1120.0, 120.0, 2240.0, 1280.0);

/// Minimap di antara papan hari dan bakul.
pub fn minimap() -> Rect {
    let s = skala();
    let kanan = tombol_bakul().x - 12.0;
    let l = (140.0 * s).min(kanan - TEPI - 176.0 * s - 12.0);
    Rect::new(kanan - l, TEPI, l, l * WILAYAH.h / WILAYAH.w)
}

/// Papan peta besar dan letak gambarnya.
fn tata_peta() -> (Rect, Rect, f32) {
    let (l, t, s) = (screen_width(), screen_height(), skala());
    let lebar = (l - 28.0).min((t - 28.0 - 82.0 * s) * WILAYAH.w / WILAYAH.h).min(1000.0);
    let tinggi = lebar * WILAYAH.h / WILAYAH.w;
    let k = Rect::new((l - lebar) / 2.0, (t - tinggi - 82.0 * s) / 2.0, lebar, tinggi + 82.0 * s);
    (k, Rect::new(k.x, k.y + 44.0 * s, lebar, tinggi), s)
}

/// Letak semua bagian papan pengaturan.
pub struct TataSetelan {
    s: f32,
    pub panel: Rect,
    pub tutup: Rect,
    pub geser: [Rect; 3],
    pub peta: Rect,
    pub bahasa: Rect,
    pub simpanan: Rect,
    pub penuh: Rect,
    pub pasang: Rect,
    pub bareng: Rect,
    pub judul: Rect,
}

/// Yang tidak selalu ada di papan pengaturan.
#[derive(Clone, Copy, Default)]
pub struct AdaSetelan {
    pub penuh: Option<bool>, // layar penuh atau tidak, kosong kalau browsernya tidak bisa
    pub pasang: bool,
    pub main: bool, // dibuka saat bermain, bukan dari judul
}

/// Satu kolom di layar berdiri, dua kolom di layar mendatar supaya tombolnya tidak mengecil.
pub fn tata_setelan(ada: AdaSetelan) -> TataSetelan {
    let datar = screen_width() > screen_height();
    let tambahan = [ada.penuh.is_some(), ada.pasang, ada.main];
    let baris = 6 + tambahan.iter().filter(|&&t| t).count();
    let per_kolom = if datar { baris.div_ceil(2) } else { baris };
    let ukuran = vec2(if datar { 680.0 } else { 340.0 }, 66.0 + per_kolom as f32 * 44.0 + if ada.main { 60.0 } else { 0.0 });
    let s = skala().min((screen_height() - 24.0) / ukuran.y).min((screen_width() - 24.0) / ukuran.x);
    let k = Rect::new((screen_width() - ukuran.x * s) / 2.0, (screen_height() - ukuran.y * s) / 2.0, ukuran.x * s, ukuran.y * s);
    let di = |x: f32, y: f32, l: f32, t: f32| Rect::new(k.x + x * s, k.y + y * s, l * s, t * s);
    let sel = |n: usize| vec2((n / per_kolom) as f32 * 340.0, 63.0 + (n % per_kolom) as f32 * 44.0);
    let tombol = |n: usize| di(sel(n).x + 228.0, sel(n).y, 96.0, 32.0);
    // Baris yang tidak ada letaknya disamakan dengan baris sesudahnya, dan tidak digambar
    let lewat = |n: usize| tombol(6 + tambahan[..n].iter().filter(|&&t| t).count());
    TataSetelan {
        s,
        panel: k,
        tutup: di(ukuran.x - 50.0, 12.0, 34.0, 34.0),
        geser: std::array::from_fn(|n| di(sel(n).x + 132.0, sel(n).y + 11.0, 148.0, 12.0)),
        peta: tombol(3),
        bahasa: tombol(4),
        simpanan: tombol(5),
        penuh: lewat(0),
        pasang: lewat(1),
        bareng: lewat(2),
        judul: di(16.0, ukuran.y - 56.0, ukuran.x - 32.0, 38.0),
    }
}
pub fn pilihan_sapa(n: usize) -> Rect {
    let (s, k) = (skala(), tombol_sapa());
    let (l, t) = (136.0 * s, 36.0 * s);
    // Satu tempat lagi untuk tombol lomba
    let atas = k.y.min(tombol_aksi().y - 12.0 - (SAPAAN.len() + 1) as f32 * (t + 11.0));
    Rect::new(k.x - l - 14.0, atas + n as f32 * (t + 11.0), l, t)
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

fn papan_catatan() -> (Rect, f32) {
    let s = skala().min((screen_height() - 24.0) / 432.0);
    let l = (430.0 * s).min(screen_width() - 28.0);
    (Rect::new((screen_width() - l) / 2.0, (screen_height() - 420.0 * s) / 2.0, l, 420.0 * s), s)
}

/// Di pojok papan catatan, hanya ada sesudah cerita tamat.
pub fn tombol_kredit() -> Rect {
    let (k, s) = papan_catatan();
    Rect::new(k.right() - 104.0 * s, k.y + 14.0 * s, 86.0 * s, 32.0 * s)
}

/// Papan tujuan di bawah papan hari. Tingginya mengikuti panjang tulisan.
fn papan_tujuan(baris: usize) -> Rect {
    let s = skala();
    Rect::new(TEPI, TEPI + 98.0 * s, 222.0 * s, (30.0 + baris as f32 * 17.0) * s)
}

pub fn isi_bakul(d: &Dunia) -> Vec<Barang> {
    SEMUA.into_iter().filter(|&b| d.punya(b) > 0).collect()
}

pub struct TataBakul {
    s: f32,
    panel: Rect,
    pub sel: Vec<Rect>,
    pub album: Rect,
}

/// Papan bakul untuk `n` macam barang. Kalau isinya banyak semuanya dikecilkan sampai muat.
pub fn tata_bakul(n: usize) -> TataBakul {
    let (l, t) = (screen_width(), screen_height());
    let mut s = skala();
    loop {
        let sel = SEL_BAKUL * s;
        let kolom = (((l - 40.0) / sel.x) as usize).clamp(1, if t < 620.0 { 7 } else { 4 }).min(n.max(3));
        let ukuran = vec2(kolom as f32 * sel.x + 16.0, n.div_ceil(kolom).max(1) as f32 * sel.y + 54.0 * s);
        if ukuran.y > t - 20.0 && s > 0.4 {
            s *= 0.95;
            continue;
        }
        let k = Rect::new((l - ukuran.x) / 2.0, (t - ukuran.y) / 2.0, ukuran.x, ukuran.y);
        let letak = |i: usize| vec2(k.x + 8.0 + (i % kolom) as f32 * sel.x, k.y + 44.0 * s + (i / kolom) as f32 * sel.y);
        return TataBakul {
            s,
            panel: k,
            sel: (0..n).map(|i| Rect::new(letak(i).x, letak(i).y, sel.x, sel.y)).collect(),
            album: Rect::new(k.right() - 136.0 * s, k.y + 9.0 * s, 124.0 * s, 30.0 * s),
        };
    }
}

/// Empat pilihan di panel rumah, lalu tombol tutup.
pub fn tata_rumah() -> (Rect, [Rect; 4], Rect) {
    let s = skala().min((screen_height() - 24.0) / 337.0);
    let l = (350.0 * s).min(screen_width() - 28.0);
    let k = Rect::new((screen_width() - l) / 2.0, (screen_height() - 329.0 * s) / 2.0, l, 329.0 * s);
    let baris = |n: usize| Rect::new(k.x + 16.0 * s, k.y + (60.0 + n as f32 * 65.0) * s, l - 32.0 * s, 54.0 * s);
    (k, std::array::from_fn(baris), Rect::new(k.right() - 50.0 * s, k.y + 12.0 * s, 34.0 * s, 34.0 * s))
}

pub struct TataDapur {
    s: f32,
    panel: Rect,
    pub baris: Vec<Rect>,
    pub tutup: Rect,
}

/// Daftar resep: satu kolom di layar tegak, dua kolom di layar lebar.
pub fn tata_dapur() -> TataDapur {
    let (l, t) = (screen_width(), screen_height());
    let kolom = if l > t { 2 } else { 1 };
    let perkolom = RESEP.len().div_ceil(kolom);
    let penuh = vec2(kolom as f32 * 344.0 + 24.0, perkolom as f32 * 84.0 + 70.0);
    let s = skala().min((l - 20.0) / penuh.x).min((t - 20.0) / penuh.y);
    let k = Rect::new((l - penuh.x * s) / 2.0, (t - penuh.y * s) / 2.0, penuh.x * s, penuh.y * s);
    let baris = |i: usize| Rect::new(k.x + (16.0 + (i / perkolom) as f32 * 344.0) * s, k.y + (60.0 + (i % perkolom) as f32 * 84.0) * s, 336.0 * s, 74.0 * s);
    TataDapur { s, panel: k, baris: (0..RESEP.len()).map(baris).collect(), tutup: Rect::new(k.right() - 50.0 * s, k.y + 12.0 * s, 34.0 * s, 34.0 * s) }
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

pub fn tata_warung(beli: bool, jual: usize) -> TataWarung {
    let (l, t) = (screen_width(), screen_height());
    let datar = l > t;
    // Panel selalu cukup untuk isi terbanyak supaya letaknya tidak berubah-ubah selama menjual
    let jumlah = if beli { DAGANGAN.len() } else { jual };
    let (kolom, baris) = match (datar, beli) {
        (true, _) => (8, 2),
        (false, true) => (3, 3),
        (false, false) => (if jual > 15 { 4 } else { 3 }, 5),
    };
    let baris = jumlah.div_ceil(kolom).max(baris);
    // Di layar tegak khasiat makanannya butuh tempat sendiri di bawah barang
    let khasiat = if beli && !datar { 40.0 } else { 0.0 };
    let penuh = vec2(kolom as f32 * 106.0 + 26.0, baris as f32 * 98.0 + 122.0 + khasiat);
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
    SEMUA.into_iter().filter(|&b| d.punya(b) > 0 && !b.bekal()).collect()
}

pub fn rupiah(n: u32) -> String {
    let angka = n.to_string();
    let mut hasil = String::from("Rp");
    for (i, c) in angka.chars().enumerate() {
        if i > 0 && (angka.len() - i).is_multiple_of(3) {
            hasil.push(if bahasa::inggris() { ',' } else { '.' });
        }
        hasil.push(c);
    }
    hasil
}

/// 21.00, atau 21:00 dalam bahasa Inggris.
fn jam(menit: u32) -> String {
    let titik = if bahasa::inggris() { ':' } else { '.' };
    format!("{:02}{titik}{:02}", menit / 60 % 24, menit % 60)
}

/// Yang ditandai di peta.
#[derive(Clone, Copy, PartialEq)]
pub enum Tanda {
    Warga,
    Teman,
    Minta,
    Tujuan,
    Aku,
}

pub struct Tampilan {
    huruf: Font,
    logo: Texture2D,
    peta: Texture2D,
    minimap: Texture2D,
    ikan: Texture2D,
}

impl Tampilan {
    pub fn muat() -> Self {
        Self {
            huruf: load_ttf_font_from_bytes(include_bytes!("../aset/huruf.ttf")).expect("huruf rusak"),
            logo: tekstur(include_bytes!("../aset/logo.png")),
            peta: tekstur(include_bytes!("../aset/peta.png")),
            minimap: tekstur(include_bytes!("../aset/minimap.png")),
            ikan: tekstur(include_bytes!("../aset/ikan.png")),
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

    /// Ukuran huruf yang dikecilkan kalau tulisannya lebih panjang dari `muat`.
    fn pas(&self, teks: &str, ukuran: f32, muat: f32) -> f32 {
        ukuran.min(ukuran * muat / self.lebar(teks, ukuran))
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

    fn tombol_ikon(&self, k: Rect, ikon: &str, atlas: &Atlas) {
        self.papan(k, 1.0);
        atlas.gambar(ikon, k.center() - vec2(0.0, 2.0), k.w / 50.0, WHITE);
    }

    pub fn setelan(&self, mut isi: Setelan, ada: AdaSetelan, bareng: &Bareng, atlas: &Atlas) {
        let k = tata_setelan(ada);
        let s = k.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k.panel, 1.0);
        self.tulis(alih("Pengaturan"), k.panel.x + 18.0 * s, k.tutup.center().y, 20.0 * s, 0.0, ULIN);
        self.tombol(k.tutup, "X", 17.0 * s, false);
        // `x` tepi kiri kolomnya
        let nama = |ikon: &str, teks: &str, x: f32, y: f32| {
            atlas.gambar(ikon, vec2(x + 34.0 * s, y), 0.72 * s, WHITE);
            self.tulis(alih(teks), x + 58.0 * s, y, 16.0 * s, 0.0, ULIN);
        };
        for (n, (ikon, teks)) in [("nada", "Musik"), ("suara", "Efek"), ("alam", "Alam")].into_iter().enumerate() {
            let (g, keras) = (k.geser[n], *isi.keras(n));
            let kolom = g.x - 132.0 * s;
            nama(ikon, teks, kolom, g.center().y);
            let bagian = keras as f32 / PENUH as f32;
            self.batang(g, bagian, DAUN);
            self.tombol(Rect::new(g.x + g.w * bagian - 7.0 * s, g.y - 7.0 * s, 14.0 * s, 26.0 * s), "", 1.0, true);
            self.tulis(&keras.to_string(), kolom + 322.0 * s, g.center().y, 16.0 * s, 1.0, ULIN);
        }
        let baris = |kotak: Rect, ikon: &str, teks: &str, tombol: &str, nyala: bool| {
            nama(ikon, teks, kotak.x - 228.0 * s, kotak.center().y);
            self.tombol(kotak, alih(tombol), 15.0 * s, nyala);
        };
        let saklar = |nyala: bool| if nyala { "Nyala" } else { "Mati" };
        baris(k.peta, "peta", "Minimap", saklar(isi.peta), isi.peta);
        baris(k.bahasa, "bicara", "Bahasa / Language", if isi.inggris { "English" } else { "Indonesia" }, false);
        baris(k.simpanan, "buku", "Kode simpanan", "Buka", false);
        if let Some(penuh) = ada.penuh {
            baris(k.penuh, "layar", "Layar penuh", saklar(penuh), penuh);
        }
        if ada.pasang {
            baris(k.pasang, "rumah", "Pasang gamenya", "Pasang", false);
        }
        if ada.main {
            let (teks, tombol) = match bareng.nyala {
                true => (rangkai("Bareng, {1} orang", &[&(bareng.tamu.len() + 1)]), bareng.kode.as_str()),
                false => (alih("Main bareng").to_string(), "Buka"),
            };
            baris(k.bareng, "bareng", &teks, tombol, bareng.nyala);
            self.tombol(k.judul, alih("Simpan dan ke layar judul"), 15.0 * s, false);
        }
    }

    fn gambar_peta(&self, gambar: &Texture2D, k: Rect) {
        let param = DrawTextureParams { dest_size: Some(k.size()), ..Default::default() };
        draw_texture_ex(gambar, k.x, k.y, WHITE, param);
    }

    fn gambar_tanda(&self, k: Rect, tanda: &[(Tanda, Vec2)], r: f32) {
        for &(jenis, p) in tanda {
            let p = (p - WILAYAH.point()) / WILAYAH.size() * k.size() + k.point();
            let p = p.clamp(k.point() + r, k.point() + k.size() - r);
            self.tanda(jenis, p, r);
        }
    }

    fn tanda(&self, jenis: Tanda, p: Vec2, r: f32) {
        let bulat = |besar: f32, warna: Color| draw_circle(p.x, p.y, r * besar, warna);
        match jenis {
            Tanda::Warga | Tanda::Teman => {
                bulat(1.0, ULIN);
                bulat(0.62, if jenis == Tanda::Warga { BERAS } else { HIJAU });
            }
            Tanda::Aku => {
                bulat(1.5, ULIN);
                bulat(1.15, BERAS);
                bulat(0.75, BATA);
            }
            Tanda::Tujuan | Tanda::Minta => {
                let c = p - vec2(0.0, r * 2.2);
                for (besar, w) in [(2.1, ULIN), (1.3, if jenis == Tanda::Tujuan { KUNYIT } else { BERAS })] {
                    let a = r * besar;
                    draw_triangle(c + vec2(-a, -a * 0.7), c + vec2(a, -a * 0.7), c + vec2(0.0, a), w);
                }
            }
        }
    }

    pub fn peta_kecil(&self, tanda: &[(Tanda, Vec2)], sentuh: bool) {
        let k = minimap();
        self.papan(Rect::new(k.x, k.y, k.w, k.h + 4.0), 1.0);
        self.gambar_peta(&self.minimap, k);
        self.gambar_tanda(k, tanda, 3.8 * skala());
        self.tuts("N", k, sentuh);
    }

    pub fn peta_besar(&self, tanda: &[(Tanda, Vec2)], lubuk: impl Iterator<Item = Vec2>) {
        const TEMPAT: [(&str, Vec2); 6] = [
            ("Kebun", vec2(4.1, 15.9)),
            ("Rumah Abah", vec2(10.6, 17.0)),
            ("Warung", vec2(16.5, 13.7)),
            ("Rumah Kai Usup", vec2(24.6, 16.8)),
            ("Rumah Haji Darman", vec2(21.4, 7.0)),
            ("Titian", vec2(14.4, 25.6)),
        ];
        let (k, g, s) = tata_peta();
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k, 1.0);
        self.tulis(alih("Peta kampung"), k.x + 16.0 * s, k.y + 23.0 * s, 19.0 * s, 0.0, ULIN);
        self.tulis(alih("Ketuk untuk menutup"), k.right() - 16.0 * s, k.y + 23.0 * s, 12.0 * s, 1.0, BATA);
        self.gambar_peta(&self.peta, g);
        let huruf = (g.w / 44.0).clamp(10.0, 15.0);
        for (nama, p) in TEMPAT.into_iter().chain(lubuk.map(|p| ("Lubuk", p))) {
            let nama = alih(nama);
            let p = (iso(p) - WILAYAH.point()) / WILAYAH.size() * g.size() + g.point();
            let l = self.lebar(nama, huruf) + huruf;
            draw_rectangle(p.x - l / 2.0, p.y - huruf * 0.75, l, huruf * 1.5, alfa(ULIN, 0.82));
            self.tulis(nama, p.x, p.y, huruf, 0.5, BERAS);
        }
        self.gambar_tanda(g, tanda, (g.w / 125.0).clamp(4.0, 6.0));
        let y = g.bottom() + 18.0 * s;
        let mut x = k.x + 18.0 * s;
        for (jenis, teks) in [(Tanda::Aku, "Kamu"), (Tanda::Warga, "Warga"), (Tanda::Teman, "Teman"), (Tanda::Tujuan, "Tujuan"), (Tanda::Minta, "Permintaan")] {
            let teks = alih(teks);
            let turun = if matches!(jenis, Tanda::Tujuan | Tanda::Minta) { 9.0 * s } else { 0.0 };
            self.tanda(jenis, vec2(x, y + turun), 4.2 * s);
            self.tulis(teks, x + 11.0 * s, y, 11.5 * s, 0.0, ULIN);
            x += self.lebar(teks, 11.5 * s) + 27.0 * s;
        }
    }

    pub fn judul(&self, tombol: &[&str], atlas: &Atlas) {
        self.tombol_ikon(tombol_bakul(), "roda", atlas);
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
            self.tombol(tombol_judul(n, tombol.len()), alih(teks), 20.0 * skala(), n == 0);
        }
        self.nama_orang(vec2(l / 2.0, t - 15.0 * skala()), alih("Dibuat oleh Hafidz"), None);
    }

    pub fn buat_tokoh(&self, r: &Rupa, nama: &str, contoh: &Pemain, lembar: &Texture2D, ganti: bool) {
        let k = tata_tokoh();
        let s = k.nama.h / 34.0;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.35));
        self.papan(k.panel, 1.0);
        draw_rectangle(k.putar.x, k.putar.y, k.putar.w, k.putar.h, Color::from_hex(0xDCC79A));
        let kaki = vec2(k.putar.center().x, k.putar.y + k.putar.h * 0.74);
        contoh.gambar(lembar, kaki, 2.1 * s);
        self.tulis(alih("Ketuk: balik"), kaki.x, k.putar.bottom() - 16.0 * s, 12.0 * s, 0.5, ULIN);

        self.tombol(k.nama, if nama.is_empty() { alih("Isi nama...") } else { nama }, 17.0 * s, false);
        self.tombol(k.jenis[0], alih("Cowok"), 16.0 * s, !r.cewek);
        self.tombol(k.jenis[1], alih("Cewek"), 16.0 * s, r.cewek);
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
        self.tombol(k.mulai, alih(if ganti { "Selesai" } else { "Pulang ke kampung" }), 18.0 * s, true);
    }

    pub fn warung(&self, d: &Dunia, beli: bool, pasar: bool, atlas: &Atlas) {
        let jual = bisa_dijual(d);
        let k = tata_warung(beli, jual.len());
        let s = k.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k.panel, 1.0);
        if pasar {
            let y = k.tab[0].center().y;
            self.tulis(alih("Pasar terapung"), k.tab[0].x + 4.0 * s, y, 20.0 * s, 0.0, ULIN);
        } else {
            self.tombol(k.tab[0], alih("Jual"), 17.0 * s, !beli);
            self.tombol(k.tab[1], alih("Beli"), 17.0 * s, beli);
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
                    Isi::Bahan(b) => (b.gambar(), b.nama(), Some(d.punya(b))),
                    Isi::Makanan { nama, gambar, .. } => (gambar, alih(nama), None),
                    Isi::Ternak(n) => (TERNAK[n].gambar, alih(TERNAK[n].nama), Some(d.ternak[n])),
                };
                kotak(*c, gambar, nama, b.harga, jumlah, d.uang < b.harga);
            }
            let mut y = bawah - 66.0 * s;
            for b in &DAGANGAN {
                if let Isi::Makanan { nama, energi, khasiat, .. } = b.isi {
                    let teks = rangkai("{1}: energi +{2}, {3} semenit", &[&alih(nama), &energi, &khasiat.efek()]);
                    self.tulis(&teks, k.panel.x + 18.0 * s, y, self.pas(&teks, 12.0 * s, k.panel.w - 36.0 * s), 0.0, ULIN);
                    y += 20.0 * s;
                }
            }
        } else if jual.is_empty() {
            let c = k.panel.center();
            self.tulis(alih("Bakulmu belum ada isinya."), c.x, c.y - 12.0 * s, 16.0 * s, 0.5, ULIN);
            self.tulis(alih(if pasar { "Besok pagi datang lagi." } else { "Bawa ikan atau hasil kebun ke sini." }), c.x, c.y + 14.0 * s, 14.0 * s, 0.5, ULIN);
        } else {
            for (c, &b) in k.sel.iter().zip(&jual) {
                // Ikan dijual satu-satu mulai dari yang paling berat
                let nama = match d.berat(b).last() {
                    Some(&g) => format!("{} {}", b.nama(), singkat_berat(g)),
                    None => b.nama().to_string(),
                };
                kotak(*c, b.gambar(), &nama, d.harga_jual(b, 1, pasar), Some(d.punya(b)), false);
            }
            let total = jual.iter().map(|&b| d.harga_jual(b, u32::MAX, pasar)).sum();
            self.tombol(k.semua, &rangkai("Jual semua {1}", &[&rupiah(total)]), 13.0 * s, true);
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
            sosok.gambar_separuh(lembar, sudut + *p * z, 3.6 * z, 56.0);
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
            self.papan_teks(alih(t), kepala.x, kepala.y - 28.0, 15.0, 1.0);
        }
    }

    /// Tombol pengaturan, lalu tombol menyapa kalau sedang main bareng.
    pub fn tombol_kanan(&self, nyala: bool, pilih_sapa: bool, bisa_lomba: bool, atlas: &Atlas, sentuh: bool) {
        let k = tombol_setelan();
        self.tombol_ikon(k, "roda", atlas);
        self.tuts("P", k, sentuh);
        if !nyala {
            return;
        }
        let k = tombol_sapa();
        self.papan(k, 1.0);
        atlas.gambar("bicara", k.center(), k.w / 54.0, WHITE);
        self.tuts("T", k, sentuh);
        if pilih_sapa {
            for (n, t) in SAPAAN.iter().enumerate() {
                self.tombol(pilihan_sapa(n), alih(t), 15.0 * skala(), false);
            }
            if bisa_lomba {
                self.tombol(pilihan_sapa(SAPAAN.len()), alih("Lomba mancing"), 15.0 * skala(), true);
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
        let judul = alih(if d.tamat() { "Hari-hari biasa" } else { BAB[d.bab()] });
        self.tulis(judul, k.x + 11.0 * s, k.y + 14.0 * s, 12.0 * s, 0.0, BATA);
        for (i, b) in self.bungkus(&d.teks_tujuan(), 13.0 * s, 200.0 * s).iter().enumerate() {
            self.tulis(b, k.x + 11.0 * s, k.y + (32.0 + i as f32 * 17.0) * s, 13.0 * s, 0.0, ULIN);
        }
        self.tuts("C", Rect::new(k.right() - 14.0, k.y, 0.0, 0.0), sentuh);
    }

    /// Peringkat lomba, menggantikan papan tujuan selama lombanya jalan.
    pub fn lomba(&self, papan: &[Peserta], sisa: f32) {
        let s = skala();
        // Tiga teratas, ditambah aku kalau di luar itu
        let tampak = papan.iter().enumerate().filter(|(n, p)| *n < 3 || p.aku);
        let k = papan_tujuan(tampak.clone().count());
        self.papan(k, 1.0);
        let y = k.y + 14.0 * s;
        self.tulis(alih("Lomba mancing"), k.x + 11.0 * s, y, 12.0 * s, 0.0, BATA);
        let detik = sisa.ceil() as u32;
        let waktu = format!("{}:{:02}", detik / 60, detik % 60);
        self.tulis(&waktu, k.right() - 11.0 * s, y, 13.0 * s, 1.0, if detik <= 10 { BATA } else { ULIN });
        for (i, (n, p)) in tampak.enumerate() {
            let y = k.y + (32.0 + i as f32 * 17.0) * s;
            let berat = if p.gram == 0 { "-".to_string() } else { format!("{} {}", p.barang.nama(), singkat_berat(p.gram)) };
            self.tulis(&format!("{}. {}", n + 1, p.nama), k.x + 11.0 * s, y, 13.0 * s, 0.0, if p.aku { BATA } else { ULIN });
            self.tulis(&berat, k.right() - 11.0 * s, y, 13.0 * s, 1.0, ULIN);
        }
    }

    pub fn hasil_lomba(&self, papan: &[Peserta], umur: f32, atlas: &Atlas) {
        let (l, t) = (screen_width(), screen_height());
        let tinggi = 132.0 + papan.len() as f32 * 30.0;
        let s = skala().min((t - 24.0) / tinggi);
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.45));
        let besar = lenting(umur / 0.28);
        let k = Rect::new(l / 2.0 - 150.0 * s, t / 2.0 - tinggi / 2.0 * s * besar, 300.0 * s, tinggi * s * besar);
        self.papan(k, 1.0);
        if umur < 0.2 {
            return;
        }
        let judul = match papan.first() {
            Some(p) if p.gram == 0 => alih("Tidak ada yang dapat ikan").to_string(),
            Some(p) if p.aku => alih("Kamu menang!").to_string(),
            Some(p) => rangkai("{1} menang!", &[&p.nama]),
            None => return,
        };
        self.tulis(&judul, l / 2.0, k.y + 32.0 * s, 24.0 * s, 0.5, ULIN);
        for (n, p) in papan.iter().enumerate() {
            let y = k.y + (76.0 + n as f32 * 30.0) * s;
            if n == 0 && p.gram > 0 {
                draw_rectangle(k.x + 10.0 * s, y - 14.0 * s, k.w - 20.0 * s, 28.0 * s, alfa(KUNYIT, 0.55));
            }
            self.tulis(&format!("{}. {}", n + 1, p.nama), k.x + 20.0 * s, y, 16.0 * s, 0.0, if p.aku { BATA } else { ULIN });
            if p.gram > 0 {
                atlas.gambar(p.barang.gambar(), vec2(k.right() - 104.0 * s, y), 0.62 * s, WHITE);
                self.tulis(&singkat_berat(p.gram), k.right() - 20.0 * s, y, 16.0 * s, 1.0, ULIN);
            }
        }
        let bawah = if aku_menang(papan) { rangkai("Hadiahnya {1}", &[&rupiah(HADIAH)]) } else { alih("Tantang lagi dari tombol sapa").to_string() };
        self.tulis(&bawah, l / 2.0, k.bottom() - 28.0 * s, 14.0 * s, 0.5, BATA);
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
        let mut c = tengah + arah * (jangkau.x / arah.x.abs().max(0.01)).min(jangkau.y / arah.y.abs().max(0.01)) + arah * naik;
        c.y = c.y.max(TEPI + 114.0 * s);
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
        self.tulis(alih("Rumah Abah"), k.x + 18.0 * s, tutup.center().y, 20.0 * s, 0.0, ULIN);
        self.tombol(tutup, "X", 17.0 * s, false);
        let (judul, ket) = match PERBAIKAN.get(d.rumah) {
            Some(p) => (rangkai("Perbaiki: {1}", &[&alih(p.nama)]), format!("{}, {}", rupiah(p.harga), alih(p.efek))),
            None => (alih("Rumah sudah selesai diperbaiki").to_string(), alih("Semua manfaatnya terasa tiap hari").to_string()),
        };
        let isi = [
            ("bantal", alih("Tidur").to_string(), rangkai("Ganti hari, energi penuh lagi jadi {1}", &[&d.energi_penuh()])),
            ("masak", alih("Masak").to_string(), alih("Bahannya dari kebun, sungai, dan kandang").to_string()),
            ("baju", alih("Ganti baju").to_string(), alih("Rambut dan baju bisa diganti kapan saja").to_string()),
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
    pub fn catatan(&self, d: &Dunia, atlas: &Atlas) {
        let (k, s) = papan_catatan();
        let l = k.w;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k, 1.0);
        let x = k.x + 18.0 * s;
        atlas.gambar("buku", vec2(x + 12.0 * s, k.y + 30.0 * s), 0.9 * s, WHITE);
        let judul = match d.bab() {
            0 => alih("Prolog: Pulang").to_string(),
            n if n < BAB.len() => rangkai("Bab {1}: {2}", &[&n, &alih(BAB[n])]),
            _ => rangkai("Tamat di hari ke-{1}", &[&d.hari_tamat]),
        };
        self.tulis(&judul, x + 36.0 * s, k.y + 30.0 * s, if d.tamat() { 17.0 } else { 19.0 } * s, 0.0, ULIN);
        if d.tamat() {
            self.tombol(tombol_kredit(), alih("Kredit"), 15.0 * s, false);
        }
        let mut y = k.y + 66.0 * s;
        let tujuan = if d.tamat() { alih(PASAR_BUKA).to_string() } else { d.teks_tujuan() };
        for b in self.bungkus(&tujuan, 15.0 * s, l - 36.0 * s) {
            self.tulis(&b, x, y, 15.0 * s, 0.0, ULIN);
            y += 20.0 * s;
        }
        y += 6.0 * s;
        let maju = d.langkah as f32 / LANGKAH.len() as f32;
        self.batang(Rect::new(x, y, l - 36.0 * s, 9.0 * s), maju, DAUN);
        y += 28.0 * s;
        let utang = if d.sisa_utang() == 0 { alih("Utang Abah: lunas").to_string() } else { rangkai("Sisa utang Abah: {1}", &[&rupiah(d.sisa_utang())]) };
        self.tulis(&utang, x, y, 15.0 * s, 0.0, BATA);

        if d.bab() >= BAB_PESANAN {
            y += 36.0 * s;
            self.tulis(&rangkai("Pesanan hari ini ({1} sudah diantar)", &[&d.pesanan_diantar]), x, y, 16.0 * s, 0.0, ULIN);
            y += 24.0 * s;
            let teks = d.pesanan().map_or(alih("Beres. Besok ada lagi.").to_string(), |p| d.teks_pesanan(p));
            for b in self.bungkus(&teks, 13.0 * s, l - 36.0 * s) {
                self.tulis(&b, x, y, 13.0 * s, 0.0, ULIN);
                y += 17.0 * s;
            }
            y -= 17.0 * s;
        }

        y += 36.0 * s;
        self.tulis(alih("Permintaan warga"), x, y, 16.0 * s, 0.0, ULIN);
        y += 26.0 * s;
        let mut kosong = true;
        for (n, p) in PERMINTAAN.iter().enumerate() {
            let (teks, warna) = match d.keadaan_minta(n) {
                Minta::Jalan => (d.teks_minta(n), ULIN),
                Minta::Selesai => (rangkai("{1}, selesai", &[&alih(p.nama)]), DAUN),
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
            self.tulis(alih("Belum ada. Coba ngobrol dengan warga."), x, y, 13.0 * s, 0.0, ULIN);
        }
    }

    /// Judul bab di layar gelap.
    pub fn bab(&self, bab: usize, umur: f32) {
        let (l, t) = (screen_width(), screen_height());
        let a = (umur * 2.5).min(1.0);
        draw_rectangle(0.0, 0.0, l, t, Color::new(0.10, 0.13, 0.15, 1.0));
        self.tulis(&rangkai("Bab {1}", &[&bab]), l / 2.0, t / 2.0 - 34.0, 18.0, 0.5, alfa(KUNYIT, a));
        let ukuran = 34.0f32.min(l / 13.0);
        self.tulis(alih(BAB[bab]), l / 2.0, t / 2.0 + 6.0, ukuran, 0.5, alfa(BERAS, (umur * 2.5 - 0.8).clamp(0.0, 1.0)));
    }

    /// Halaman sesudah cerita selesai: tamat, perjalanan pemain, pembuatnya, lalu terima kasih.
    /// Baris yang kanannya kosong ditulis di tengah.
    pub fn tamat(&self, d: &Dunia, nama: &str, halaman: usize, umur: f32) {
        let tengah = |t: &str| (t.to_string(), String::new());
        let berat = |(i, rekor): &(&Ikan, f32)| i.berat(*rekor);
        let terberat = d.album().filter(|(_, rekor)| *rekor > 0.0).max_by(|a, b| berat(a).total_cmp(&berat(b)));
        let dapat = d.album().filter(|(_, rekor)| *rekor > 0.0).count();
        let minta = (0..PERMINTAAN.len()).filter(|&n| d.keadaan_minta(n) == Minta::Selesai).count();
        let dari = |n: usize, semua: usize| rangkai("{1} dari {2}", &[&n, &semua]);
        let baris = |kiri: &str, kanan: String| (alih(kiri).to_string(), kanan);
        let (judul, isi) = match halaman {
            0 => (alih("Tamat").to_string(), vec![tengah(&rangkai("Utang Abah lunas di hari ke-{1}.", &[&d.hari_tamat]))]),
            1 => (alih("Perjalananmu").to_string(), vec![
                baris("Ikan terberat", terberat.map_or("-".to_string(), |i| format!("{} {}", i.0.barang.nama(), tulis_berat(berat(&i))))),
                baris("Isi album ikan", dari(dapat, d.album().count())),
                baris("Permintaan warga", dari(minta, PERMINTAAN.len())),
                baris("Pesanan diantar", d.pesanan_diantar.to_string()),
                baris("Perbaikan rumah", dari(d.rumah, PERBAIKAN.len())),
            ]),
            2 => ("Hafidz".to_string(), vec![
                tengah(alih("Desainer dan programer")),
                tengah(alih("Dibuat dengan Rust dan Macroquad")),
                tengah(alih("Huruf Averia Serif Libre, sambungan PeerJS")),
            ]),
            _ => (rangkai("Terima kasih sudah pulang, {1}", &[&nama]), vec![
                tengah(alih("Kampungnya masih di sini. Pasar terapung")),
                tengah(alih("sekarang buka tiap pagi untukmu.")),
            ]),
        };
        let (l, t, s) = (screen_width(), screen_height(), skala());
        let a = ((umur - 0.3) * 1.6).clamp(0.0, 1.0);
        // Kalau bukan halaman pertama, lukisannya muncul dari gelap
        if halaman > 0 {
            draw_rectangle(0.0, 0.0, l, t, Color::new(0.10, 0.13, 0.15, (1.0 - umur / 0.6).max(0.0)));
        }
        let (lebar, tinggi) = ((l - 28.0).min(370.0 * s), (84.0 + isi.len() as f32 * 22.0) * s);
        let k = Rect::new((l - lebar) / 2.0, t - 30.0 * s - tinggi, lebar, tinggi);
        self.papan(k, a);
        let besar = self.pas(&judul, 28.0 * s, lebar - 32.0 * s);
        self.tulis(&judul, l / 2.0, k.y + 32.0 * s, besar, 0.5, alfa(ULIN, a));
        for (i, (kiri, kanan)) in isi.iter().enumerate() {
            let y = k.y + (64.0 + i as f32 * 22.0) * s;
            if kanan.is_empty() {
                self.tulis(kiri, l / 2.0, y, 15.0 * s, 0.5, alfa(ULIN, a));
            } else {
                self.tulis(kiri, k.x + 24.0 * s, y, 15.0 * s, 0.0, alfa(ULIN, a));
                self.tulis(kanan, k.right() - 24.0 * s, y, 15.0 * s, 1.0, alfa(BATA, a));
            }
        }
        if umur > 1.0 {
            let teks = if halaman == 3 { "Ketuk untuk kembali ke kampung" } else { "Ketuk untuk lanjut" };
            self.tulis(alih(teks), l / 2.0, k.bottom() - 17.0 * s, 12.0 * s, 0.5, BATA);
        }
    }

    /// Hari, jam, dan energi di kiri atas, khasiat makanan di bawah minimap; bakul di kanan atas.
    pub fn status(&self, d: &Dunia, atlas: &Atlas, sentuh: bool) {
        let s = skala();
        let k = Rect::new(TEPI, TEPI, 176.0 * s, 82.0 * s);
        self.papan(k, 1.0);
        let y = k.y + 19.0 * s;
        // Dibulatkan ke 10 menit supaya angkanya tidak gelisah
        let menit = d.menit as u32 / 10 * 10;
        self.tulis(&rangkai("Hari {1}", &[&d.hari]), k.x + 11.0 * s, y, 16.0 * s, 0.0, ULIN);
        self.tulis(&jam(menit), k.right() - 11.0 * s, y, 16.0 * s, 1.0, ULIN);
        self.tulis(alih("Energi"), k.x + 11.0 * s, k.y + 41.0 * s, 12.0 * s, 0.0, ULIN);
        let batang = Rect::new(k.x + 58.0 * s, k.y + 37.0 * s, k.w - 69.0 * s, 9.0 * s);
        self.batang(batang, d.energi / d.energi_penuh(), if d.energi < 20.0 { BATA } else { DAUN });

        atlas.gambar("uang", vec2(k.x + 23.0 * s, k.y + 63.0 * s), 0.55 * s, WHITE);
        self.tulis(&rupiah(d.uang), k.x + 40.0 * s, k.y + 63.0 * s, 15.0 * s, 0.0, ULIN);

        let (peta, l) = (minimap(), 44.0 * s);
        let mut y = peta.bottom() + 12.0;
        for khasiat in Khasiat::SEMUA {
            let sisa = d.khasiat(khasiat);
            if sisa > 0.0 {
                let kotak = Rect::new(peta.right() - l, y, l, 48.0 * s);
                self.papan(kotak, 1.0);
                atlas.gambar(khasiat.gambar(), vec2(kotak.center().x, kotak.y + 19.0 * s), 0.72 * s, WHITE);
                self.batang(Rect::new(kotak.x + 7.0 * s, kotak.y + 37.0 * s, 30.0 * s, 6.0 * s), sisa, KUNYIT);
                y += kotak.h + 10.0;
            }
        }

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
        let ukuran = self.pas(teks, 18.0 * skala(), k.w - k.h * 1.02 - 12.0);
        self.tulis(teks, k.x + k.h * 1.02, k.y + k.h * 0.46, ukuran, 0.0, ULIN);
        self.tuts("E", k, sentuh);
    }

    /// Di kaki tanaman dan di kandang: sisa detiknya, atau gambar pekerjaan yang harus dilakukan.
    /// `perlu` gambar untuk yang kering atau lapar, `p` di layar, `z` perbesaran kamera.
    pub fn kabar(&self, p: Vec2, kabar: Kabar, perlu: &str, z: f32, atlas: &Atlas) {
        let naik = vec2(0.0, (get_time() as f32 * 3.0).sin() * 1.5 * z);
        let Kabar::Tumbuh(detik) = kabar else {
            let ikon = if kabar == Kabar::Siap { "bakul" } else { perlu };
            return atlas.gambar(ikon, p - naik, 0.5 * z, WHITE);
        };
        let huruf = (11.5 * z).max(11.0);
        let l = self.lebar("00", huruf) + 5.0;
        draw_rectangle(p.x - l / 2.0, p.y - huruf * 0.62, l, huruf * 1.24, alfa(ULIN, 0.88));
        self.tulis(&detik.to_string(), p.x, p.y, huruf, 0.5, BERAS);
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

    /// `main`: sedang berjalan di kampung, jadi harus menghindari minimap dan papan tujuan.
    pub fn pesan(&self, teks: &str, umur: f32, main: bool) {
        let a = ((2.6 - umur) / 0.4).clamp(0.0, 1.0);
        let (l, s) = (screen_width(), skala());
        let (x, y) = match (l > screen_height(), main) {
            (true, true) => ((TEPI + 222.0 * s + tombol_bakul().x) / 2.0, 124.0 * s),
            (_, false) => (l / 2.0, 40.0 * s),
            _ => (l / 2.0, 243.0 * s),
        };
        self.papan_teks(teks, x, y - 14.0 * (1.0 - lenting(umur / 0.25)), 16.0, a);
    }

    /// Umpan dimakan: ajakan mengetuk, dengan sisa waktunya.
    pub fn gigit(&self, kepala: Vec2, sisa: f32) {
        let umur = WAKTU_GIGIT - sisa;
        let s = skala();
        self.papan_teks(alih("Ketuk!"), kepala.x, kepala.y - 26.0 * s, 24.0 * s * lenting(umur / 0.15).max(0.3), 1.0);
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
            let (teks, y) = (alih(teks), p.y - 16.0 * s * u);
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                self.tulis(teks, p.x + dx, y + dy, 20.0 * s, 0.5, alfa(ULIN, 1.0 - u * u));
            }
            self.tulis(teks, p.x, y, 20.0 * s, 0.5, alfa(warna, 1.0 - u * u));
        }
        if petunjuk && giliran == 0 {
            self.papan_teks(alih("Ketuk waktu bulatannya hijau"), l / 2.0, screen_height() - 34.0 * s, 15.0, 1.0);
        }
    }

    /// Gambar ikan besar dari lembar ikan. `z` 1 = lebarnya 56 titik.
    fn gambar_ikan(&self, b: Barang, pusat: Vec2, z: f32, warna: Color) {
        let n = IKAN.iter().position(|i| i.barang == b).unwrap_or(0);
        let sel = vec2(self.ikan.width() / 4.0, self.ikan.height() / 3.0);
        let ukuran = vec2(56.0, 40.0) * z;
        let param = DrawTextureParams {
            dest_size: Some(ukuran),
            source: Some(Rect::new((n % 4) as f32 * sel.x, (n / 4) as f32 * sel.y, sel.x, sel.y)),
            ..Default::default()
        };
        draw_texture_ex(&self.ikan, pusat.x - ukuran.x / 2.0, pusat.y - ukuran.y / 2.0, warna, param);
    }

    pub fn album(&self, d: &Dunia) {
        let (l, t) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.45));
        let kolom = if l > t { 4 } else { 2 };
        let ukuran = vec2(kolom as f32 * SEL_ALBUM.x + 18.0, 8usize.div_ceil(kolom) as f32 * SEL_ALBUM.y + 60.0);
        let s = skala().min((l - 24.0) / ukuran.x).min((t - 24.0) / ukuran.y);
        let k = Rect::new((l - ukuran.x * s) / 2.0, (t - ukuran.y * s) / 2.0, ukuran.x * s, ukuran.y * s);
        self.papan(k, 1.0);
        self.tulis(alih("Album ikan"), k.x + 16.0 * s, k.y + 26.0 * s, 20.0 * s, 0.0, ULIN);
        let dapat = d.album().filter(|(_, rekor)| *rekor > 0.0).count();
        let teks = if dapat == d.album().count() { alih("Lengkap").to_string() } else { rangkai("{1} dari {2} jenis", &[&dapat, &d.album().count()]) };
        self.tulis(&teks, k.right() - 16.0 * s, k.y + 26.0 * s, 15.0 * s, 1.0, BATA);
        for (n, (ikan, rekor)) in d.album().enumerate() {
            let sudut = vec2(9.0 + (n % kolom) as f32 * SEL_ALBUM.x, 48.0 + (n / kolom) as f32 * SEL_ALBUM.y);
            let p = k.point() + sudut * s;
            let (x, y) = (p.x + SEL_ALBUM.x / 2.0 * s, |y: f32| p.y + y * s);
            let kotak = Rect::new(p.x + 4.0 * s, y(4.0), (SEL_ALBUM.x - 8.0) * s, (SEL_ALBUM.y - 8.0) * s);
            draw_rectangle(kotak.x - 1.5, kotak.y - 1.5, kotak.w + 3.0, kotak.h + 3.0, ULIN);
            draw_rectangle(kotak.x, kotak.y, kotak.w, kotak.h, Color::from_hex(0xE5D2A6));
            let tertangkap = rekor > 0.0;
            // Yang belum dapat hanya bayangannya
            let warna = if tertangkap { WHITE } else { Color::new(0.0, 0.0, 0.0, 0.4) };
            self.gambar_ikan(ikan.barang, vec2(x, y(41.0)), 1.8 * s, warna);
            self.tulis(ikan.barang.nama(), x, y(82.0), 16.0 * s, 0.5, ULIN);
            if tertangkap {
                let teks = format!("{}, {rekor:.0} cm", tulis_berat(ikan.berat(rekor)));
                self.tulis(&teks, x, y(102.0), 14.0 * s, 0.5, BATA);
                self.tulis(ikan.cerita(), x, y(122.0), 12.0 * s, 0.5, ULIN);
            } else {
                self.tulis(alih("Belum dapat"), x, y(102.0), 14.0 * s, 0.5, alfa(ULIN, 0.7));
                self.tulis(ikan.waktu(), x, y(122.0), 12.0 * s, 0.5, ULIN);
            }
        }
    }

    /// `catatan` ditulis di belakang panjangnya, boleh kosong.
    pub fn tangkapan(&self, d: &Dunia, ikan: &Ikan, panjang: f32, catatan: &str, umur: f32) {
        let (l, t, s) = (screen_width(), screen_height(), skala());
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.35 * (umur * 5.0).min(1.0)));
        let besar = lenting(umur / 0.28);
        let k = Rect::new(l / 2.0 - 130.0 * s, t / 2.0 - 122.0 * s * besar, 260.0 * s, 234.0 * s * besar);
        self.papan(k, 1.0);
        if umur < 0.2 {
            return;
        }
        // Gambarnya ikut panjang ikan. Dipangkatkan supaya seluang tetap kelihatan di sebelah patin
        let z = 4.0 * (panjang.min(100.0) / 90.0).powf(0.36) * s * lenting((umur - 0.2) / 0.3);
        self.gambar_ikan(ikan.barang, vec2(l / 2.0, k.y + 62.0 * s), z, WHITE);
        self.tulis(&ikan.sebutan(panjang), l / 2.0, k.y + 124.0 * s, 22.0 * s, 0.5, ULIN);
        if ikan.barang.hanyut() {
            self.tulis(ikan.cerita(), l / 2.0, k.y + 156.0 * s, 14.0 * s, 0.5, ULIN);
            let harga = rangkai("Laku {1} di warung", &[&rupiah(ikan.barang.harga())]);
            return self.tulis(&harga, l / 2.0, k.y + 188.0 * s, 15.0 * s, 0.5, BATA);
        }
        let gram = ikan.berat(panjang);
        self.tulis(&tulis_berat(gram), l / 2.0, k.y + 154.0 * s, 24.0 * s, 0.5, BATA);
        let harga = rangkai("Harga di warung {1}", &[&rupiah(d.harga_ikan(ikan, gram.round() as u32))]);
        self.tulis(&harga, l / 2.0, k.y + 184.0 * s, 15.0 * s, 0.5, ULIN);
        let koma = if catatan.is_empty() { "" } else { ", " };
        self.tulis(&format!("{}{koma}{}", rangkai("Panjang {1} cm", &[&panjang.round()]), alih(catatan)), l / 2.0, k.y + 208.0 * s, 13.0 * s, 0.5, ULIN);
    }

    pub fn bakul(&self, d: &Dunia, atlas: &Atlas, sentuh: bool) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        let isi = isi_bakul(d);
        let k = tata_bakul(isi.len());
        let s = k.s;
        self.papan(k.panel, 1.0);
        self.tombol(k.album, alih("Album ikan"), 15.0 * s, true);
        self.tuts("I", k.album, sentuh);
        self.tulis(alih("Isi bakul"), k.panel.x + 18.0, k.panel.y + 24.0 * s, 20.0 * s, 0.0, ULIN);
        for (b, r) in isi.into_iter().zip(k.sel) {
            let tengah = r.point() + vec2(r.w / 2.0, r.h * 0.36);
            if b.resep().is_some() {
                // Masakan bisa diketuk untuk dimakan
                self.tombol(Rect::new(r.x + 3.0, r.y - 2.0 * s, r.w - 6.0, r.h - 4.0 * s), "", 1.0, false);
                self.tulis(alih("Makan"), r.x + 9.0 * s, r.y + 9.0 * s, 11.0 * s, 0.0, BATA);
            }
            atlas.gambar(b.gambar(), tengah, 1.15 * s, WHITE);
            let nama = match d.berat(b).iter().sum::<u32>() {
                0 => b.nama().to_string(),
                gram => format!("{} {}", b.nama(), singkat_berat(gram)),
            };
            self.tulis(&nama, tengah.x, r.y + r.h * 0.76, 12.0 * s, 0.5, ULIN);
            self.tulis(&d.punya(b).to_string(), r.right() - 12.0, r.y + r.h * 0.55, 17.0 * s, 1.0, BATA);
        }
    }

    /// Daftar resep. Yang bahannya belum lengkap diredupkan.
    pub fn dapur(&self, d: &Dunia, atlas: &Atlas) {
        let k = tata_dapur();
        let s = k.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), alfa(ULIN, 0.45));
        self.papan(k.panel, 1.0);
        self.tulis(alih("Dapur Abah"), k.panel.x + 18.0 * s, k.tutup.center().y, 20.0 * s, 0.0, ULIN);
        self.tombol(k.tutup, "X", 17.0 * s, false);
        for (r, b) in RESEP.iter().zip(k.baris) {
            let bisa = d.bisa_masak(r);
            let a = if bisa { 1.0 } else { 0.5 };
            self.tombol(b, "", 1.0, bisa);
            atlas.gambar(r.hasil.gambar(), vec2(b.x + 34.0 * s, b.center().y - 1.0 * s), 1.2 * s, Color::new(1.0, 1.0, 1.0, a));
            let x = b.x + 68.0 * s;
            self.tulis(r.hasil.nama(), x, b.y + 15.0 * s, 16.0 * s, 0.0, ULIN);
            if d.punya(r.hasil) > 0 {
                self.tulis(&format!("x{}", d.punya(r.hasil)), b.right() - 10.0 * s, b.y + 15.0 * s, 13.0 * s, 1.0, ULIN);
            }
            let mut geser = x;
            for &(bahan, perlu) in r.bahan {
                let ada = d.punya(bahan).min(99);
                let teks = format!("{ada}/{perlu} {}", bahan.nama().to_lowercase());
                atlas.gambar(bahan.gambar(), vec2(geser + 11.0 * s, b.y + 36.0 * s), 0.52 * s, WHITE);
                self.tulis(&teks, geser + 26.0 * s, b.y + 36.0 * s, 12.0 * s, 0.0, if ada >= perlu { ULIN } else { BATA });
                geser += self.lebar(&teks, 12.0 * s) + 38.0 * s;
            }
            let ket = rangkai("Energi +{1}, {2} {3} menit", &[&r.energi, &r.khasiat.efek(), &r.menit]);
            self.tulis(&ket, x, b.y + 56.0 * s, self.pas(&ket, 11.5 * s, b.right() - x - 8.0 * s), 0.0, ULIN);
        }
    }

    /// Wajan di atas api. Jarumnya berjalan dari mentah, matang, sampai gosong.
    pub fn masak(&self, w: &Wajan, atlas: &Atlas) {
        let (l, t) = (screen_width(), screen_height());
        let s = (skala() * 1.15).min((t - 24.0) / 350.0).min((l - 24.0) / 330.0);
        let k = Rect::new(l / 2.0 - 160.0 * s, t / 2.0 - 165.0 * s, 320.0 * s, 330.0 * s);
        let (r, waktu, tengah) = (&RESEP[w.resep], get_time() as f32, l / 2.0);
        draw_rectangle(0.0, 0.0, l, t, alfa(ULIN, 0.45));
        self.papan(k, 1.0);
        self.tulis(r.hasil.nama(), tengah, k.y + 26.0 * s, 22.0 * s, 0.5, ULIN);

        let wajan = vec2(tengah, k.y + 128.0 * s);
        let z = 1.55 * s;
        atlas.gambar("tungku", wajan, z, WHITE);
        if w.hasil.is_none() {
            for i in 0..5 {
                let kedip = (waktu * (7.0 + i as f32) + i as f32 * 1.7).sin();
                let (x, tinggi) = (wajan.x + (i as f32 - 2.0) * 7.0 * z, (17.0 + 6.0 * kedip) * z);
                let bawah = wajan.y + 53.0 * z;
                draw_triangle(vec2(x - 6.0 * z, bawah), vec2(x + 6.0 * z, bawah), vec2(x + kedip * 2.0 * z, bawah - tinggi), BATA);
                draw_triangle(vec2(x - 3.4 * z, bawah), vec2(x + 3.4 * z, bawah), vec2(x + kedip * z, bawah - tinggi * 0.6), KUNYIT);
            }
        }
        // Bahannya mental-mental di wajan, makin matang makin cokelat
        let bahan: Vec<Barang> = r.bahan.iter().flat_map(|&(b, n)| std::iter::repeat_n(b, n as usize)).collect();
        let matang = 1.0 - w.jarum * 0.45;
        let warna = Color::new(matang, matang * (1.0 - w.jarum * 0.12), matang * (1.0 - w.jarum * 0.3), 1.0);
        if w.hasil.is_none() {
            for (i, b) in bahan.iter().enumerate() {
                let sisi = i as f32 - (bahan.len() - 1) as f32 / 2.0;
                let loncat = (waktu * 9.0 + i as f32 * 2.1).sin().max(0.0) * 4.0;
                let p = wajan + vec2(sisi * 17.0, (i % 2) as f32 * 5.0 - 5.0 - loncat) * z;
                atlas.gambar(b.gambar(), p, 0.62 * z, warna);
            }
        }
        // Uap makin tebal, dan menghitam kalau kelewatan
        let lewat = w.jarum > w.hijau + LEBAR_PAS;
        for i in 0..6 {
            let umur = (waktu * 0.55 + i as f32 / 6.0).fract();
            let p = wajan + vec2((i as f32 - 2.5) * 11.0 + (umur * 5.0 + i as f32).sin() * 4.0, -12.0 - umur * 44.0) * z;
            let asap = if lewat { Color::new(0.25, 0.2, 0.18, 0.5) } else { Color::new(0.72, 0.77, 0.74, 0.8) };
            draw_circle(p.x, p.y, (2.5 + umur * 6.0) * z, alfa(asap, asap.a * (1.0 - umur) * w.jarum.max(0.25)));
        }

        let Some(hasil) = w.hasil else {
            let b = Rect::new(k.x + 28.0 * s, k.bottom() - 74.0 * s, k.w - 56.0 * s, 20.0 * s);
            let bagian = |dari: f32, sampai: f32, warna: Color| draw_rectangle(b.x + b.w * dari, b.y, b.w * (sampai - dari), b.h, warna);
            bagian(0.0, w.hijau, Color::from_hex(0xE4D1A5));
            bagian(w.hijau, w.hijau + LEBAR_PAS, HIJAU);
            bagian(w.hijau + LEBAR_PAS, 1.0, BATA);
            draw_rectangle_lines(b.x, b.y, b.w, b.h, 3.0 * s, ULIN);
            let x = b.x + b.w * w.jarum;
            draw_rectangle(x - 3.5 * s, b.y - 7.0 * s, 7.0 * s, b.h + 14.0 * s, ULIN);
            draw_rectangle(x - 1.5 * s, b.y - 5.0 * s, 3.0 * s, b.h + 10.0 * s, BERAS);
            return self.tulis(alih("Ketuk waktu jarumnya di bagian hijau"), tengah, k.bottom() - 26.0 * s, 14.0 * s, 0.5, ULIN);
        };
        let besar = lenting(w.umur / 0.35);
        for n in 0..hasil.piring() {
            let geser = if hasil.piring() == 2 { n as f32 * 60.0 - 30.0 } else { 0.0 };
            atlas.gambar(r.hasil.gambar(), wajan + vec2(geser, -4.0) * z, 1.25 * z * besar, WHITE);
        }
        let (judul, ket) = match hasil {
            Matang::Pas => ("Matangnya pas!", "Jadi dua piring"),
            Matang::Mentah => ("Terlalu cepat diangkat", "Sebagian masih mentah, jadi satu piring"),
            Matang::Gosong => ("Sedikit gosong", "Yang bisa dimakan cuma satu piring"),
        };
        self.tulis(alih(judul), tengah, k.bottom() - 74.0 * s, 19.0 * s, 0.5, if hasil == Matang::Pas { DAUN } else { BATA });
        self.tulis(alih(ket), tengah, k.bottom() - 50.0 * s, 13.0 * s, 0.5, ULIN);
        if w.umur > 0.6 {
            self.tulis(alih("Makan atau jual dari bakul. Ketuk untuk lanjut"), tengah, k.bottom() - 24.0 * s, 11.5 * s, 0.5, BATA);
        }
    }

    /// Layar gelap saat berganti hari. `gelap` 0 sampai 1.
    pub fn tidur(&self, gelap: f32, hari: u32, catatan: &[String]) {
        let (l, t) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, l, t, Color::new(0.10, 0.13, 0.15, gelap));
        if gelap >= 1.0 {
            self.tulis(&rangkai("Hari {1}", &[&hari]), l / 2.0, t / 2.0, 38.0, 0.5, BERAS);
            let baris = catatan.iter().flat_map(|c| self.bungkus(c, 15.0, l - 40.0));
            for (i, b) in baris.enumerate() {
                self.tulis(&b, l / 2.0, t / 2.0 + 40.0 + i as f32 * 24.0, 15.0, 0.5, KUNYIT);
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
