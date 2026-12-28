//! Tulisan dan papan di atas permainan.

use crate::peta::tekstur;
use macroquad::prelude::*;

pub const ULIN: Color = Color::new(0.290, 0.184, 0.141, 1.0);
pub const BERAS: Color = Color::new(0.957, 0.902, 0.784, 1.0);
pub const DAUN: Color = Color::new(0.435, 0.541, 0.235, 1.0);
const KUNYIT: Color = Color::new(0.890, 0.639, 0.169, 1.0);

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
        self.papan("Ketuk untuk mulai", t * 0.86 + goyang, 22.0, 1.0);
    }

    /// Cara main, hilang sendiri setelah pemain berjalan cukup jauh.
    pub fn petunjuk(&self, waktu: f32, jarak: f32, sentuh: bool) {
        let alfa = (waktu * 2.0).min(1.0) * (1.0 - (jarak - 3.0)).clamp(0.0, 1.0);
        if alfa <= 0.0 {
            return;
        }
        let teks = if sentuh {
            "Geser jari di layar untuk berjalan"
        } else {
            "Berjalan: WASD, tombol panah, atau geser tetikus"
        };
        self.papan(teks, screen_height() - 58.0, 17.0, alfa);
    }

    /// Papan kayu kecil di tengah layar. `y` adalah titik tengahnya.
    fn papan(&self, teks: &str, y: f32, ukuran: f32, alfa: f32) {
        let ukuran = ukuran.min(screen_width() / teks.len() as f32 * 1.75);
        // Huruf dibuat sebesar piksel asli layar, lalu dikecilkan supaya tajam
        let dpi = screen_dpi_scale();
        let (besar, skala) = ((ukuran * dpi) as u16, 1.0 / dpi);
        let m = measure_text(teks, Some(&self.huruf), besar, skala);
        let (l, t) = (m.width + ukuran * 2.0, ukuran * 2.3);
        let (x, atas) = ((screen_width() - l) / 2.0, y - t / 2.0);
        let w = |c: Color| Color::new(c.r, c.g, c.b, alfa);
        draw_rectangle(x - 3.0, atas - 3.0, l + 6.0, t + 9.0, w(ULIN));
        draw_rectangle(x, atas, l, t, w(BERAS));
        draw_rectangle(x, atas + t - 4.0, l, 4.0, w(KUNYIT));
        let param = TextParams {
            font: Some(&self.huruf),
            font_size: besar,
            font_scale: skala,
            color: w(ULIN),
            ..Default::default()
        };
        draw_text_ex(teks, x + ukuran, atas + t * 0.5 + ukuran * 0.28, param);
    }
}

/// Lapisan tipis warna kunyit supaya semua terasa kena matahari sore.
pub fn cahaya_sore() {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.95, 0.62, 0.2, 0.09));
}
