//! Kontrol: papan ketik, atau geser jari / tetikus di mana saja seperti stik.

use macroquad::prelude::*;

const JANGKAUAN: f32 = 52.0;

#[derive(Default)]
pub struct Stik {
    pegang: Option<(Option<u64>, Vec2, Vec2)>, // (jari atau tetikus, titik awal, titik kini)
    pub sentuh: bool,
}

impl Stik {
    /// Arah di layar dengan panjang 0 sampai 1.
    pub fn baca(&mut self) -> Vec2 {
        self.perbarui();
        let tekan = |a, b| (is_key_down(a) || is_key_down(b)) as i32 as f32;
        let tombol = vec2(
            tekan(KeyCode::D, KeyCode::Right) - tekan(KeyCode::A, KeyCode::Left),
            tekan(KeyCode::S, KeyCode::Down) - tekan(KeyCode::W, KeyCode::Up),
        );
        if tombol != Vec2::ZERO {
            return tombol.normalize();
        }
        let Some((_, awal, kini)) = self.pegang else {
            return Vec2::ZERO;
        };
        let tarik = (kini - awal) / JANGKAUAN;
        if tarik.length() < 0.15 {
            return Vec2::ZERO;
        }
        // Tinggi layar isometrik separuh lebarnya, jadi y dikali 2 agar tokoh menuju arah jari
        vec2(tarik.x, tarik.y * 2.0).normalize() * tarik.length().clamp(0.45, 1.0)
    }

    fn perbarui(&mut self) {
        let jari = jari();
        if !jari.is_empty() {
            self.sentuh = true;
        }
        self.pegang = match self.pegang {
            Some((Some(id), awal, _)) => jari
                .iter()
                .find(|t| t.id == id && !lepas(t))
                .map(|t| (Some(id), awal, t.position)),
            Some((None, awal, _)) if is_mouse_button_down(MouseButton::Left) => {
                Some((None, awal, mouse_position().into()))
            }
            _ => jari
                .iter()
                .find(|t| !lepas(t))
                .map(|t| (Some(t.id), t.position, t.position))
                .or_else(|| {
                    let p = mouse_position().into();
                    is_mouse_button_pressed(MouseButton::Left).then_some((None, p, p))
                }),
        };
    }

    /// Dipakai di layar judul.
    pub fn mulai_ditekan(&mut self) -> bool {
        let diketuk = touches().iter().any(|t| t.phase == TouchPhase::Ended);
        self.sentuh |= diketuk;
        diketuk
            || is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
    }

    pub fn gambar(&self) {
        let Some((_, awal, kini)) = self.pegang else {
            return;
        };
        let ujung = awal + (kini - awal).clamp_length_max(JANGKAUAN);
        draw_circle(awal.x, awal.y, JANGKAUAN, Color::new(0.29, 0.18, 0.14, 0.22));
        draw_circle_lines(awal.x, awal.y, JANGKAUAN, 2.5, Color::new(0.96, 0.90, 0.78, 0.6));
        draw_circle(ujung.x, ujung.y, 21.0, Color::new(0.96, 0.90, 0.78, 0.85));
        draw_circle_lines(ujung.x, ujung.y, 21.0, 2.5, crate::tampilan::ULIN);
    }
}

/// Sentuhan dalam ukuran layar. Macroquad memberinya dalam piksel fisik,
/// berbeda dengan posisi tetikus.
fn jari() -> Vec<Touch> {
    let mut semua = touches();
    for t in &mut semua {
        t.position /= screen_dpi_scale();
    }
    semua
}

fn lepas(t: &Touch) -> bool {
    matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)
}
