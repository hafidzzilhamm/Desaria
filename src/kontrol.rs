//! Kontrol: papan ketik, jari, dan tetikus.
//! Tekanan baru ditawarkan dulu ke tombol lewat `ketuk`; sisanya menjadi stik.

use macroquad::prelude::*;

const JANGKAUAN: f32 = 52.0;
const TETIKUS: u64 = u64::MAX;

#[derive(Default)]
pub struct Kontrol {
    pegang: Vec<(u64, Vec2)>,         // semua jari yang menempel di layar
    baru: Option<(u64, Vec2)>,        // tekanan baru yang belum dipakai tombol
    stik: Option<(u64, Vec2)>,        // jari yang memegang stik dan titik awalnya
    pub sentuh: bool,
}

impl Kontrol {
    /// Dipanggil sekali di awal tiap gambar.
    pub fn perbarui(&mut self) {
        // Macroquad memberi posisi sentuhan dalam piksel fisik, beda dengan tetikus
        let jari: Vec<Touch> = touches();
        self.sentuh |= !jari.is_empty();
        let mut kini: Vec<(u64, Vec2, bool)> = jari
            .iter()
            .map(|t| (t.id, t.position / screen_dpi_scale(), !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)))
            .collect();
        if is_mouse_button_down(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Left) {
            kini.push((TETIKUS, mouse_position().into(), true));
        }
        self.baru = kini
            .iter()
            .find(|(id, ..)| !self.pegang.iter().any(|(lama, _)| lama == id))
            .map(|&(id, p, _)| (id, p));
        self.pegang = kini.iter().filter(|t| t.2).map(|&(id, p, _)| (id, p)).collect();
        if self.stik.is_some_and(|(id, _)| !self.pegang.iter().any(|p| p.0 == id)) {
            self.stik = None;
        }
    }

    /// True kalau ada tekanan baru di dalam kotak.
    pub fn ketuk(&mut self, kotak: Rect) -> bool {
        let kena = self.baru.is_some_and(|(_, p)| kotak.contains(p));
        if kena {
            self.baru = None;
        }
        kena
    }

    /// Tekanan baru di mana saja, atau tombol aksi.
    pub fn tekan(&mut self) -> bool {
        self.baru.take().is_some() || self.tombol_aksi()
    }

    pub fn tombol_aksi(&self) -> bool {
        [KeyCode::E, KeyCode::Space, KeyCode::Enter].into_iter().any(is_key_pressed)
    }

    /// Letak tekanan baru, kalau ada.
    pub fn titik(&mut self) -> Option<Vec2> {
        self.baru.take().map(|b| b.1)
    }

    /// Letak jari atau tetikus yang sedang menekan.
    pub fn jari(&self) -> Option<Vec2> {
        self.pegang.first().map(|p| p.1)
    }

    pub fn lepas_stik(&mut self) {
        self.stik = None;
    }

    /// Arah di layar dengan panjang 0 sampai 1.
    pub fn arah(&mut self) -> Vec2 {
        if self.stik.is_none() {
            self.stik = self.baru.take();
        }
        let tekan = |a, b| (is_key_down(a) || is_key_down(b)) as i32 as f32;
        let tombol = vec2(
            tekan(KeyCode::D, KeyCode::Right) - tekan(KeyCode::A, KeyCode::Left),
            tekan(KeyCode::S, KeyCode::Down) - tekan(KeyCode::W, KeyCode::Up),
        );
        if tombol != Vec2::ZERO {
            return tombol.normalize();
        }
        let Some((awal, kini)) = self.titik_stik() else {
            return Vec2::ZERO;
        };
        let tarik = (kini - awal) / JANGKAUAN;
        if tarik.length() < 0.15 {
            return Vec2::ZERO;
        }
        // Tinggi layar isometrik separuh lebarnya, jadi y dikali 2 agar tokoh menuju arah jari
        vec2(tarik.x, tarik.y * 2.0).normalize() * tarik.length().clamp(0.45, 1.0)
    }

    fn titik_stik(&self) -> Option<(Vec2, Vec2)> {
        let (id, awal) = self.stik?;
        let (_, kini) = self.pegang.iter().find(|p| p.0 == id)?;
        Some((awal, *kini))
    }

    pub fn gambar_stik(&self) {
        let Some((awal, kini)) = self.titik_stik() else {
            return;
        };
        let ujung = awal + (kini - awal).clamp_length_max(JANGKAUAN);
        draw_circle(awal.x, awal.y, JANGKAUAN, Color::new(0.29, 0.18, 0.14, 0.22));
        draw_circle_lines(awal.x, awal.y, JANGKAUAN, 2.5, Color::new(0.96, 0.90, 0.78, 0.6));
        draw_circle(ujung.x, ujung.y, 21.0, Color::new(0.96, 0.90, 0.78, 0.85));
        draw_circle_lines(ujung.x, ujung.y, 21.0, 2.5, crate::tampilan::ULIN);
    }
}
