//! Gambar hujan: garis air, cipratan di tanah, dan langit yang meredup.
//! Kapan turunnya ditentukan `dunia.rs`.

use crate::peta::Kamera;
use macroquad::prelude::*;

const LAMA_CIPRAT: f64 = 0.45;

/// Angka tetap 0 sampai 1 untuk tiap pasangan nomor, supaya letaknya tidak perlu disimpan.
fn acak(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// `lebat` 0 sampai 1.
pub fn gambar(kamera: &Kamera, lebat: f32) {
    let (l, t, z) = (screen_width(), screen_height(), kamera.zoom());
    let waktu = get_time();
    draw_rectangle(0.0, 0.0, l, t, Color::new(0.13, 0.21, 0.27, 0.34 * lebat));

    // Ikut bergeser dengan kampung, jadi hujannya tidak terasa menempel di layar
    let geser = kamera.ke_layar(Vec2::ZERO);
    let jumlah = ((l * t / 2300.0).clamp(140.0, 380.0) * lebat) as u32;
    let air = |a: f32| Color::new(0.86, 0.94, 0.95, a);

    for i in 0..jumlah / 3 {
        let kini = waktu / LAMA_CIPRAT + acak(i, 1) as f64;
        let (ke, u) = (kini as u32, kini.fract() as f32);
        let x = (acak(i, ke.wrapping_add(7)) * l + geser.x).rem_euclid(l);
        let y = (acak(i, ke.wrapping_add(90)) * t + geser.y).rem_euclid(t);
        let r = (2.0 + 7.0 * u) * z;
        draw_ellipse_lines(x, y, r, r * 0.5, 0.0, 1.2 * z, air(0.5 * (1.0 - u)));
        if u < 0.4 {
            let naik = (3.0 + 12.0 * u) * z;
            draw_line(x, y, x - naik * 0.5, y - naik, 1.2 * z, air(0.6));
            draw_line(x, y, x + naik * 0.6, y - naik * 0.8, 1.2 * z, air(0.6));
        }
    }
    for i in 0..jumlah {
        // Yang dekat lebih panjang, lebih cepat, dan lebih jelas
        let dekat = acak(i, 2);
        let panjang = (13.0 + 17.0 * dekat) * z;
        let laju = (620.0 + 420.0 * dekat) * z;
        let turun = (waktu * laju as f64 % (t + panjang) as f64) as f32;
        let y = (acak(i, 3) * t + geser.y + turun).rem_euclid(t + panjang);
        let x = (acak(i, 4) * l + geser.x - y * 0.2).rem_euclid(l + 20.0);
        draw_line(x, y - panjang, x - panjang * 0.2, y, (0.9 + 0.7 * dekat) * z, air(0.22 + 0.26 * dekat));
    }
}
