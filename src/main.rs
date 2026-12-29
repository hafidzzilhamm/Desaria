mod barang;
mod bahasa;
mod bareng;
mod cerita;
mod dapur;
mod dunia;
mod efek;
mod gambar;
mod hujan;
mod inggris;
mod jukung;
mod kontrol;
mod lomba;
mod mancing;
mod pemain;
mod permainan;
mod peta;
mod rupa;
mod setelan;
mod suara;
mod tampilan;
mod ternak;
mod warga;
mod web;

use macroquad::prelude::*;

fn pengaturan() -> Conf {
    Conf {
        window_title: "DESARIA".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(pengaturan)]
async fn main() {
    simulate_mouse_with_touch(false);
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut permainan = permainan::Permainan::baru();
    web::kampung_siap();

    loop {
        // Dibatasi supaya tokoh tidak melompat setelah tab lama ditinggal
        let dt = get_frame_time().min(0.05);
        permainan.maju(dt);
        permainan.gambar(dt);
        next_frame().await;
    }
}
