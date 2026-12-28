//! Jembatan ke browser. Pasangannya ada di `web/jembatan.js`.

/// Hal yang bisa diambil dari browser.
#[derive(Clone, Copy)]
pub enum Ambil {
    Simpanan = 0,
    Bareng = 1,
    Nama = 2,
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

pub fn ambil(jenis: Ambil) -> Option<String> {
    let mut isi = vec![0u8; 16 * 1024];
    let n = unsafe { asli::ambil(jenis as u32, isi.as_mut_ptr(), isi.len()) };
    if n == 0 || n > isi.len() {
        return None;
    }
    isi.truncate(n);
    String::from_utf8(isi).ok()
}
