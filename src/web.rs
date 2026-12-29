//! Jembatan ke browser. Pasangannya ada di `web/jembatan.js`.

/// Hal yang bisa diambil dari browser.
#[derive(Clone, Copy)]
pub enum Ambil {
    Simpanan = 0,
    Bareng = 1,
    Nama = 2,
    Setelan = 3,
    LayarPenuh = 4,
    Pasang = 5,
}

#[cfg(target_arch = "wasm32")]
mod asli {
    #[link(wasm_import_module = "env")]
    extern "C" {
        pub fn kampung_siap();
        pub fn simpan(teks: *const u8, panjang: usize);
        pub fn ambil(jenis: u32, tujuan: *mut u8, muat: usize) -> usize;
        pub fn minta_nama(teks: *const u8, panjang: usize);
        pub fn bareng_buka();
        pub fn bareng_kabar(teks: *const u8, panjang: usize);
        pub fn bunyi(nama: *const u8, panjang: usize, nada: f32, keras: f32);
        pub fn suasana(air: f32, malam: f32, hujan: f32, musik: u32);
        pub fn atur_suara(musik: f32, efek: f32, alam: f32);
        pub fn simpan_setelan(teks: *const u8, panjang: usize);
        pub fn ganti_layar_penuh();
        pub fn simpanan_buka();
        pub fn pasang_game();
    }
}

/// Di luar browser semua fungsi ini tidak melakukan apa-apa.
#[cfg(not(target_arch = "wasm32"))]
mod asli {
    pub unsafe fn kampung_siap() {}
    pub unsafe fn simpan(_: *const u8, _: usize) {}
    pub unsafe fn ambil(_: u32, _: *mut u8, _: usize) -> usize {
        0
    }
    pub unsafe fn minta_nama(_: *const u8, _: usize) {}
    pub unsafe fn bareng_buka() {}
    pub unsafe fn bareng_kabar(_: *const u8, _: usize) {}
    pub unsafe fn bunyi(_: *const u8, _: usize, _: f32, _: f32) {}
    pub unsafe fn suasana(_: f32, _: f32, _: f32, _: u32) {}
    pub unsafe fn atur_suara(_: f32, _: f32, _: f32) {}
    pub unsafe fn simpan_setelan(_: *const u8, _: usize) {}
    pub unsafe fn ganti_layar_penuh() {}
    pub unsafe fn simpanan_buka() {}
    pub unsafe fn pasang_game() {}
}

pub fn kampung_siap() {
    unsafe { asli::kampung_siap() }
}
pub fn simpan(teks: &str) {
    unsafe { asli::simpan(teks.as_ptr(), teks.len()) }
}
pub fn minta_nama(kini: &str) {
    unsafe { asli::minta_nama(kini.as_ptr(), kini.len()) }
}
pub fn bareng_buka() {
    unsafe { asli::bareng_buka() }
}
pub fn bareng_kabar(teks: &str) {
    unsafe { asli::bareng_kabar(teks.as_ptr(), teks.len()) }
}
pub fn bunyi(nama: &str, nada: f32, keras: f32) {
    unsafe { asli::bunyi(nama.as_ptr(), nama.len(), nada, keras) }
}
/// `air`, `malam`, dan `hujan` 0 sampai 1. `musik` 1 = kampung, 2 = malam dan cerita.
pub fn suasana(air: f32, malam: f32, hujan: f32, musik: u32) {
    unsafe { asli::suasana(air, malam, hujan, musik) }
}
/// Keras tiap jenis suara, 0 sampai 1.
pub fn atur_suara(musik: f32, efek: f32, alam: f32) {
    unsafe { asli::atur_suara(musik, efek, alam) }
}
pub fn simpan_setelan(teks: &str) {
    unsafe { asli::simpan_setelan(teks.as_ptr(), teks.len()) }
}
/// Sedang layar penuh atau tidak. None kalau browsernya tidak bisa, seperti Safari di iPhone.
pub fn layar_penuh() -> Option<bool> {
    ambil(Ambil::LayarPenuh).map(|t| t == "1")
}
pub fn ganti_layar_penuh() {
    unsafe { asli::ganti_layar_penuh() }
}
/// Kertas berisi kode simpanan, untuk pindah ke perangkat lain.
pub fn simpanan_buka() {
    unsafe { asli::simpanan_buka() }
}
/// Bisa dipasang di layar utama dan belum terpasang.
pub fn bisa_pasang() -> bool {
    ambil(Ambil::Pasang).is_some()
}
pub fn pasang_game() {
    unsafe { asli::pasang_game() }
}

pub fn ambil(jenis: Ambil) -> Option<String> {
    // Simpanan bisa panjang kalau bakulnya penuh ikan
    let muat = if let Ambil::Simpanan = jenis { 256 } else { 16 } * 1024;
    let mut isi = vec![0u8; muat];
    let n = unsafe { asli::ambil(jenis as u32, isi.as_mut_ptr(), isi.len()) };
    if n == 0 || n > isi.len() {
        return None;
    }
    isi.truncate(n);
    String::from_utf8(isi).ok()
}
