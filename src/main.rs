mod kontrol;
mod pemain;
mod peta;
mod tampilan;

use macroquad::prelude::*;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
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

enum Layar {
    Judul,
    Main,
}

#[macroquad::main(pengaturan)]
async fn main() {
    simulate_mouse_with_touch(false);

    let mut kampung = peta::Kampung::muat();
    let gambar_tokoh = peta::tekstur(include_bytes!("../aset/orang.png"));
    let ui = tampilan::Tampilan::muat();
    let mut tokoh = pemain::Pemain::baru(vec2(12.9, 19.9));
    let mut stik = kontrol::Stik::default();
    let mut kamera = peta::Kamera::baru(vec2(14.0, 15.6));
    let mut layar = Layar::Judul;
    let mut waktu_main = 0.0;

    #[cfg(target_arch = "wasm32")]
    unsafe {
        kampung_siap()
    };

    loop {
        // Dibatasi supaya tokoh tidak melompat setelah tab lama ditinggal
        let dt = get_frame_time().min(0.05);

        match layar {
            Layar::Judul => {
                if stik.mulai_ditekan() {
                    layar = Layar::Main;
                }
            }
            Layar::Main => {
                waktu_main += dt;
                let arah = stik.baca();
                tokoh.gerak(arah, dt, &kampung);
                kamera.ikuti(tokoh.posisi, dt);
            }
        }

        clear_background(tampilan::DAUN);
        kampung.gambar_tanah(&kamera);
        let terlihat = matches!(layar, Layar::Main).then_some(&tokoh);
        kampung.gambar_benda(&kamera, terlihat, &gambar_tokoh, dt);
        tampilan::cahaya_sore();

        match layar {
            Layar::Judul => ui.judul(),
            Layar::Main => {
                stik.gambar();
                ui.petunjuk(waktu_main, tokoh.jarak, stik.sentuh);
            }
        }
        next_frame().await;
    }
}
