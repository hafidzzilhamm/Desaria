mod barang;
mod dunia;
mod efek;
mod gambar;
mod kontrol;
mod mancing;
mod pemain;
mod permainan;
mod peta;
mod tampilan;

use macroquad::prelude::*;

#[link(wasm_import_module = "env")]
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn kampung_siap(); // menutup layar muat di index.html
}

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

    #[cfg(target_arch = "wasm32")]
    unsafe {
        kampung_siap()
    };

    loop {
        // Dibatasi supaya tokoh tidak melompat setelah tab lama ditinggal
        let dt = get_frame_time().min(0.05);
        permainan.maju(dt);
        permainan.gambar(dt);
        next_frame().await;
    }
}
