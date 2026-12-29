//! Warga kampung: tempat berdiri, tampilan, dan obrolan sehari-harinya.
//! Obrolan yang menggerakkan cerita ada di `cerita.rs`.

use crate::pemain::Pemain;
use crate::rupa::Lapisan;
use macroquad::prelude::*;

pub const IMAH: usize = 0;
pub const USUP: usize = 1;
pub const GALUH: usize = 2;
pub const DARMAN: usize = 3;
pub const JUMLAH: usize = 4;
pub const JAM_WARUNG_TUTUP: f32 = 21.0;
/// Nama dan jam masuk rumah tiap warga. Kai Usup tidak pernah pulang.
pub const NAMA: [&str; JUMLAH] = ["Acil Imah", "Kai Usup", "Galuh", "Haji Darman"];
pub const PULANG: [f32; JUMLAH] = [JAM_WARUNG_TUTUP, 99.0, 21.0, 21.0];

pub struct Warga {
    pub nama: &'static str,
    pub sosok: Pemain,
    pulang: f32, // jam masuk rumah
    obrolan: &'static [Obrolan],
}

/// Dipakai kalau babnya di antara `dari` dan `sampai`.
struct Obrolan {
    dari: usize,
    sampai: usize,
    kata: &'static str,
}
const fn o(dari: usize, sampai: usize, kata: &'static str) -> Obrolan {
    Obrolan { dari, sampai, kata }
}

/// Diucapkan saat hujan, urut sesuai nomor warga.
pub const KATA_HUJAN: [&str; JUMLAH] = [
    "Masuk sini dulu, {nama}. Kalau demam, siapa yang belanja di warung Acil?",
    "Hujan begini iwak tetap lapar. Kai juga.",
    "Enak ya, hari ini ikam kada perlu menyiram kebun.",
    "Abahmu senang hujan. Katanya, itu upah gasan orang yang rajin menanam.",
];

impl Warga {
    pub fn ada(&self, menit: f32) -> bool {
        menit < self.pulang * 60.0
    }

    /// Obrolan ringan, bergantian sesuai berapa kali sudah bicara. `bab` 6 = sudah tamat.
    pub fn kata(&self, berapa_kali: u32, bab: usize) -> &'static str {
        let cocok: Vec<&Obrolan> = self.obrolan.iter().filter(|o| (o.dari..=o.sampai).contains(&bab)).collect();
        cocok[berapa_kali as usize % cocok.len()].kata
    }
}

pub fn semua() -> Vec<Warga> {
    let warga = |n: usize, (x, y): (f32, f32), lapisan: Lapisan, obrolan| {
        Warga { nama: NAMA[n], sosok: Pemain::baru(vec2(x, y), lapisan), pulang: PULANG[n], obrolan }
    };
    let c = Color::from_hex;
    vec![
        warga(
            IMAH,
            (19.6, 17.25),
            [(1, WHITE), (8, c(0xCF6A42)), (16, c(0xEDB24A))],
            const {
                &[
                o(0, 6, "Pisang goreng baru diangkat. Makan dulu, jangan kerja dengan perut kosong."),
                o(0, 2, "Kalau perlu bibit atau handak menjual iwak, ke meja depan saja."),
                o(0, 6, "Kandang di samping kebun itu sudah lama kosong. Kalau handak memelihara ayam atau itik, Acil ada."),
                o(0, 1, "Abahmu dulu tiap pagi ngopi di sini. Duduknya selalu di pojok, membelakangi jalan."),
                o(2, 3, "Haji Darman tadi lewat, mukanya kusut. Jangan bilang Acil yang cerita, nah."),
                o(1, 4, "Cabai lagi dicari orang. Tanam yang rajin, {nama}."),
                o(4, 4, "Ikam makin mirip abahmu. Kerjanya rajin, minta tolongnya kada."),
                o(5, 6, "Haji Darman sekarang ngopi di sini tiap pagi. Duduknya di pojok yang sama."),
                o(6, 6, "Harga pisang goreng tetap. Acil orangnya memegang janji."),
                ]
            },
        ),
        warga(
            USUP,
            (25.1, 23.65),
            [(2, WHITE), (4, c(0x93AD58)), (17, c(0x5A4A44))],
            const {
                &[
                o(0, 6, "Dapur abahmu masih bisa dipakai, kan? Bahannya kebun, sungai, sama kandang. Apinya jangan ditinggal."),
                o(0, 6, "Baung itu keluarnya malam. Siang hari paling-paling dapat seluang."),
                o(0, 6, "Makin kuat iwaknya, makin rapat iramanya. Dengarkan petikan senarnya, jangan cuma dilihat."),
                o(1, 6, "Patin besar pernah menarik Kai sampai tercebur. Umur enam puluh, malu sekali."),
                o(2, 2, "Jukung itu seperti orang. Bocornya sedikit, didiamkan, lama-lama tenggelam."),
                o(3, 4, "Kai ini kebanyakan tahu rahasia orang. Iwak saja yang kada mau bilang apa-apa ke Kai."),
                o(5, 6, "Darman tadi ke sini. Bawa mangga. Katanya upah menambal jukung, telat empat puluh tahun."),
                ]
            },
        ),
        warga(
            GALUH,
            (15.95, 20.9),
            [(1, WHITE), (6, c(0x5E9A92)), (14, c(0x453634))],
            const {
                &[
                o(0, 6, "Hasil kebunmu bagus. Kalau banyak, jual sebelum layu."),
                o(0, 1, "Ikam {nama}, kan? Nanti kita bapander, aku lagi menghitung kembalian."),
                o(1, 4, "Subuh di pasar terapung dulu ramai sekali. Sekarang jukungnya tinggal sedikit."),
                o(3, 6, "Dua Saudara kelihatan gagah sekarang. Jukungku jadi minder."),
                o(4, 4, "Kalau capek, duduk saja di titian. Aku kada akan mendorong. Mungkin."),
                o(6, 6, "Pasar terapung buka jam enam sampai jam sembilan. Haji Darman sudah punya pelanggan tetap, coba."),
                ]
            },
        ),
        warga(
            DARMAN,
            (22.3, 8.6),
            [(3, WHITE), (7, c(0xF7EEDB)), (17, c(0xF7EEDB))],
            const {
                &[
                o(0, 1, "Ada perlu apa? Kalau kada ada, aku sibuk."),
                o(1, 3, "Rumah ini peninggalan kakekku. Kayu ulin semua, sudah lebih seratus tahun."),
                o(2, 3, "Kebunmu mulai hidup lagi. Kelihatan dari sini."),
                o(4, 4, "Aku masih membaca buku itu. Baru sampai tahun ketiga."),
                o(4, 4, "Makan yang benar, Nak. Uang bisa dicari, badan kada ada gantinya."),
                o(5, 6, "Orang bank kemarin datang lagi. Kusuguhi kopi. Suratnya sudah di lemariku, rumah ini kada ke mana-mana."),
                o(5, 6, "Mengayuhmu masih miring ke kiri. Jangan diperbaiki."),
                ]
            },
        ),
    ]
}
