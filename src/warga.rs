//! Warga kampung: tempat berdiri, tampilan, dan obrolannya.

use crate::pemain::Pemain;
use crate::rupa::Lapisan;
use macroquad::prelude::*;

pub struct Warga {
    pub nama: &'static str,
    pub sosok: Pemain,
    pulang: f32, // jam masuk rumah
    /// Obrolan pertama untuk perkenalan, sisanya bergantian.
    obrolan: &'static [&'static [&'static str]],
}

impl Warga {
    pub fn ada(&self, menit: f32) -> bool {
        menit < self.pulang * 60.0
    }

    pub fn kata(&self, sudah_berapa_kali: u32, nama: &str) -> Vec<String> {
        let n = sudah_berapa_kali as usize;
        let pilih = if n == 0 { 0 } else { 1 + (n - 1) % (self.obrolan.len() - 1) };
        self.obrolan[pilih].iter().map(|k| k.replace("{nama}", nama)).collect()
    }
}

pub const JAM_WARUNG_TUTUP: f32 = 21.0;

pub fn semua() -> Vec<Warga> {
    let warga = |nama, (x, y): (f32, f32), kanan: bool, pulang, lapisan: Lapisan, obrolan| {
        let mut sosok = Pemain::baru(vec2(x, y), lapisan);
        sosok.atur_arah(kanan, false);
        Warga { nama, sosok, pulang, obrolan }
    };
    let c = Color::from_hex;
    vec![
        warga(
            "Acil Imah",
            (19.6, 17.25),
            false,
            JAM_WARUNG_TUTUP,
            [(1, WHITE), (8, c(0xCF6A42)), (16, c(0xEDB24A))],
            &[
                &[
                    "Astaga, {nama}! Sudah besar ikam sekarang. Acil hampir tidak kenal.",
                    "Abahmu dulu tiap pagi ngopi di sini. Sepi warung ini sejak beliau tiada.",
                    "Kalau perlu bibit atau mau jual iwak, ke meja depan saja.",
                ],
                &["Pisang goreng baru diangkat. Makan dulu, jangan kerja dengan perut kosong."],
                &["Haji Darman tadi lewat, mukanya kusut. Jangan bilang Acil yang cerita, nah."],
                &["Cabai lagi dicari orang. Tanam yang rajin, {nama}."],
            ],
        ),
        warga(
            "Kai Usup",
            (25.1, 23.65),
            false,
            99.0,
            [(2, WHITE), (4, c(0x93AD58)), (17, c(0x5A4A44))],
            &[
                &[
                    "Oh, ikam anaknya. Caramu memegang joran sama persis dengan abahmu.",
                    "Tahan senarnya, tapi rasakan. Kalau iwaknya berontak, lapas satumat. Jangan diadu kuat.",
                ],
                &["Baung itu keluarnya malam. Siang hari paling-paling dapat seluang."],
                &["Makin tegang senarnya, makin cepat iwaknya terangkat. Makin gampang putus juga."],
                &["Patin besar pernah menarik Kai sampai tercebur. Umur enam puluh, malu sekali."],
            ],
        ),
        warga(
            "Galuh",
            (15.95, 20.9),
            false,
            21.0,
            [(1, WHITE), (6, c(0x5E9A92)), (14, c(0x453634))],
            &[
                &[
                    "{nama}! Bulik jua ikam akhirnya.",
                    "Titian ini masih sama, kan? Dulu ikam jatuh dari sini, menangis sampai magrib.",
                    "Aku sekarang jualan di pasar terapung tiap subuh. Nanti kalau jukung abahmu sudah beres, ikut ya.",
                ],
                &["Jukung abahmu itu yang di sebelahku ini. Bocornya di haluan."],
                &["Hasil kebunmu bagus. Kalau banyak, jual ke Acil sebelum layu."],
                &["Subuh di pasar terapung dulu ramai sekali. Sekarang jukungnya tinggal sedikit."],
            ],
        ),
        warga(
            "Haji Darman",
            (22.3, 8.6),
            false,
            21.0,
            [(3, WHITE), (7, c(0xF7EEDB)), (17, c(0xF7EEDB))],
            &[
                &[
                    "Assalamualaikum, {nama}. Aku Darman. Aku dan abahmu berteman sejak kecil.",
                    "Beliau punya utang padaku. Rumah itu jaminannya.",
                    "Tapi hari ini bukan waktunya bicara uang. Istirahatlah dulu.",
                ],
                &["Rumah ini peninggalan kakekku. Kayu ulin semua, sudah lebih seratus tahun."],
                &["Kebunmu mulai hidup lagi. Abahmu pasti senang."],
            ],
        ),
    ]
}
