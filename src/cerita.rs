//! Naskah: cerita utama, permintaan warga, dan syarat tiap langkahnya.
//! Langkah baru ditambah di akhir: nomornya dipakai di simpanan pemain.

use crate::barang::Barang::{self, *};
use crate::warga::{DARMAN, GALUH, IMAH, USUP};

/// Siapa yang bicara di satu baris adegan.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Siapa {
    Narasi,
    Aku,
    Buku, // tulisan Abah
    Warga(usize),
    Lukis(usize), // narasi, sekaligus membuka lukisan sampai adegan selesai atau `Kembali`
    Kembali,      // narasi, lukisan ditutup
}
use Siapa::*;

pub type Baris = (Siapa, &'static str);

pub const PULANG: usize = 0;
pub const KENANGAN: usize = 1;
pub const PASAR: usize = 2;
const BUKU: usize = 3;
const BESOK: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tempat {
    Rumah,
    Jukung,
}

/// Kegiatan yang dihitung.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hal {
    Tanam,
    Panen,
    Ikan,
    Tidur,
}

pub type Isi = &'static [(Barang, u32)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tugas {
    Mulai, // adegannya langsung berjalan
    Bicara(usize),
    BicaraMalam(usize),
    Periksa(Tempat),
    Antar(Isi, usize),
    Bayar(u32, usize),
    Kumpul(u32), // uang di tangan, tidak diambil
    Hitung(Hal, u32),
}
use Tugas::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hadiah {
    Uang(u32),
    Barang(Barang, u32),
    Jukung,     // jukung Abah sudah ditambal
    Joran,      // senar lebih sabar
    Sasirangan, // pilihan baju baru
}

pub struct Langkah {
    pub bab: usize,
    pub tujuan: &'static str,
    pub tugas: Tugas,
    /// Jawaban warga kalau yang diminta belum lengkap.
    pub belum: &'static str,
    pub adegan: &'static [Baris],
    pub hadiah: &'static [Hadiah],
}

const fn langkah(bab: usize, tujuan: &'static str, tugas: Tugas, adegan: &'static [Baris]) -> Langkah {
    Langkah { bab, tujuan, tugas, belum: "", adegan, hadiah: &[] }
}
impl Langkah {
    const fn belum(mut self, kata: &'static str) -> Self {
        self.belum = kata;
        self
    }
    const fn hadiah(mut self, h: &'static [Hadiah]) -> Self {
        self.hadiah = h;
        self
    }
}

pub const BAB: [&str; 6] =
    ["Pulang", "Buku di Bawah Bantal", "Jukung yang Bocor", "Lima Belas Tahun", "Besok Saja", "Dua Saudara"];

pub const UTANG: u32 = 1_500_000;

pub static LANGKAH: [Langkah; 28] = [
    // ---- Prolog ----
    langkah(0, "", Mulai, &[
        (Lukis(PULANG), "Abah meninggal di awal musim hujan. Aku tidak sempat pulang."),
        (Lukis(PULANG), "Kubilang pada diri sendiri, pekerjaan di kota belum bisa ditinggal. Minggu depan saja. Bulan depan saja."),
        (Lukis(PULANG), "Lalu datang surat dari Acil Imah, yang punya warung di kampung."),
        (Warga(IMAH), "\"{nama}, rumah abahmu handak diambil orang. Amun masih ada yang ikam sayang di sini, bulik lah.\""),
        (Lukis(PULANG), "Dua hari naik bus, satu malam naik kelotok. Subuh itu aku melihat kampungku lagi."),
        (Lukis(PULANG), "DESARIA. Lebih kecil dari yang kuingat."),
    ]),
    langkah(0, "Temui Acil Imah di warung", Bicara(IMAH), &[
        (Warga(IMAH), "Astaga. {nama}? Ikam {nama}, kan?"),
        (Aku, "Inggih, Cil. Ulun pulang."),
        (Warga(IMAH), "Kurus banar ikam. Acil kira surat itu kada sampai."),
        (Aku, "Siapa yang mau mengambil rumah Abah, Cil?"),
        (Warga(IMAH), "Haji Darman. Abahmu punya utang ke sidin, satu juta setengah. Rumah itu jaminannya."),
        (Aku, "Haji Darman? Bukannya sidin teman Abah dari kecil?"),
        (Warga(IMAH), "Dulu. Sudah lima belas tahun mereka kada betagur. Lewat pun saling memutar jalan."),
        (Aku, "Kenapa?"),
        (Warga(IMAH), "Itu yang sekampung ini kada ada yang tahu. Atau kada ada yang mau bilang."),
        (Warga(IMAH), "Ini kunci rumahmu. Masuklah dulu. Kamarnya kada pernah Acil ubah."),
    ]),
    langkah(0, "Masuk ke rumah Abah", Periksa(Tempat::Rumah), &[
        (Narasi, "Pintunya masih seret di tempat yang sama."),
        (Narasi, "Di dinding ada foto kami bertiga: Abah, Uma, dan aku yang masih ompong."),
        (Narasi, "Kasur Abah terlipat rapi. Ada yang mengganjal di bawah bantalnya. Buku tulis, sampulnya cokelat."),
        (Lukis(BUKU), "Tulisan Abah. Miring ke kanan, seperti orang yang selalu buru-buru."),
        (Buku, "Hujan dari subuh. Cabai batal dipanen. Anakku belum nelepon. Mungkin sibuk. Tidak apa-apa."),
        (Aku, "..."),
        (Buku, "Kalau buku ini sampai ke anakku, kebunnya jangan dibiarkan mati. Mulai dari cabai. Cabai tidak banyak maunya."),
        (Kembali, "Di antara halamannya terselip empat bungkus bibit."),
    ])
    .hadiah(&[Hadiah::Barang(BibitCabai, 4)]),
    // ---- Bab 1 ----
    langkah(1, "Tanam 4 bibit di kebun samping rumah", Hitung(Hal::Tanam, 4), &[
        (Buku, "Siram sekali sesudah menanam, jangan lebih. Sisanya urusan Tuhan dan ayam tetangga."),
        (Aku, "Baru halaman ketiga, Abah sudah melucu."),
        (Buku, "Kalau uang habis, cari Kai Usup di titian timur. Bawa joran. Jangan bawa keluhan."),
    ]),
    langkah(1, "Temui Kai Usup di titian timur", Bicara(USUP), &[
        (Warga(USUP), "Berdiri di titian saja caranya sama persis. Ikam anaknya Idris."),
        (Aku, "Inggih, Kai. Kai masih ingat ulun?"),
        (Warga(USUP), "Ikam yang dulu melepas semua umpan Kai karena kasihan. Mana bisa lupa."),
        (Warga(USUP), "Joran di tanganmu itu joran abahmu. Kai yang meraut bambunya."),
        (Warga(USUP), "Dengar. Iwak itu menarik ada iramanya. Tunggu bulatannya hijau, baru ketuk. Jangan buru-buru."),
        (Warga(USUP), "Abahmu perlu tiga bulan buat paham itu. Coba lima ekor, Kai lihat dari sini."),
    ]),
    langkah(1, "Tangkap 5 ikan", Hitung(Hal::Ikan, 5), &[
        (Warga(USUP), "Lima! Kada ada yang ikam lepas karena kasihan?"),
        (Aku, "Kali ini ulun lapar, Kai."),
        (Warga(USUP), "Nah. Itu baru orang kampung. Jual ke Imah, bilang dari Kai, biar ditambahi."),
        (Narasi, "Kai Usup menyelipkan selembar uang ke bakulku sebelum aku sempat menolak."),
    ])
    .hadiah(&[Hadiah::Uang(20_000)]),
    langkah(1, "Siram kebun, tunggu tumbuh, lalu panen 4 petak", Hitung(Hal::Panen, 4), &[
        (Narasi, "Kebun yang tadinya cuma tanah keras, sekarang ada isinya. Tanganku lecet semua."),
        (Buku, "Panen pertama selalu gasan tetangga. Bukan karena baik. Supaya ada yang ingat kita masih hidup."),
        (Aku, "Lima cabai buat Acil Imah kalau begitu."),
    ]),
    langkah(1, "Antar panen pertama ke Acil Imah", Antar(&[(Cabai, 5)], IMAH), &[
        (Warga(IMAH), "Cabai? Buat Acil?"),
        (Aku, "Kata Abah, panen pertama gasan tetangga."),
        (Warga(IMAH), "..."),
        (Warga(IMAH), "Tiap musim, {nama}. Lima belas tahun sidin mengantar cabai ke meja ini. Disuruh bayar kada mau, disuruh duduk pun kada mau."),
        (Warga(IMAH), "Sudah. Mata Acil pedas kena cabai. Ini, bawa pulang bibitnya."),
        (Warga(IMAH), "Ada satu lagi. Haji Darman tahu ikam sudah datang. Temui sidin sebelum sidin yang menemui ikam."),
    ])
    .belum("Bawakan Acil cabai pertama dari kebunmu, nah.")
    .hadiah(&[Hadiah::Barang(BibitTerong, 3), Hadiah::Barang(BibitJagung, 3)]),
    langkah(1, "Temui Haji Darman di rumah Bubungan Tinggi", Bicara(DARMAN), &[
        (Warga(DARMAN), "Jadi ini anaknya. Mukamu muka uma-mu. Caramu menatap orang, itu Idris."),
        (Aku, "Ulun datang soal utang Abah, Pak Haji."),
        (Warga(DARMAN), "Satu juta setengah. Lunas akhir musim ini. Kada bisa mundur."),
        (Aku, "Kenapa harus akhir musim? Abah baru tiga bulan..."),
        (Warga(DARMAN), "Karena aku bilang begitu."),
        (Narasi, "Tangannya masuk ke saku baju, seperti menyembunyikan sesuatu. Selembar surat, sudah lecek."),
        (Warga(DARMAN), "Bawa dulu seratus lima puluh ribu. Buktikan ikam datang bukan cuma buat menengok kubur."),
    ]),
    langkah(1, "Bayar cicilan pertama ke Haji Darman", Bayar(150_000, DARMAN), &[
        (Narasi, "Haji Darman menghitungnya dua kali. Pelan. Bibirnya ikut bergerak."),
        (Warga(DARMAN), "Pas."),
        (Warga(DARMAN), "Lima belas tahun abahmu kada pernah naik ke rumah ini. Kalau perlu lewat, sidin memutar lewat kebun karet."),
        (Aku, "Mungkin Abah malu, Pak Haji."),
        (Warga(DARMAN), "Malu."),
        (Warga(DARMAN), "Yang harusnya malu itu bukan sidin."),
        (Aku, "Maksud Pian?"),
        (Warga(DARMAN), "Sudah sore. Pulanglah."),
    ])
    .belum("Seratus lima puluh ribu dulu. Baru kita bicara lagi."),
    // ---- Bab 2 ----
    langkah(2, "Temui Galuh di dekat titian", Bicara(GALUH), &[
        (Warga(GALUH), "{nama}! Pulang kada bilang-bilang. Aku tahunya dari Acil Imah, coba."),
        (Aku, "Galuh? Yang dulu mendorong aku dari titian ini?"),
        (Warga(GALUH), "Ikam yang terpeleset. Aku cuma kebetulan ada di belakang."),
        (Warga(GALUH), "Dengar-dengar ikam perlu uang. Ikut aku ke pasar terapung. Jualan di sana lebih laku, jangan bilang Acil."),
        (Aku, "Aku kada punya jukung."),
        (Warga(GALUH), "Punya. Itu, yang tenggelam separuh di sebelah titian. Jukung abahmu."),
        (Warga(GALUH), "Tiap sore sidin duduk di situ. Kada mancing, kada apa. Duduk saja, memandang jukung bocor."),
    ]),
    langkah(2, "Periksa jukung Abah di ujung titian", Periksa(Tempat::Jukung), &[
        (Narasi, "Airnya setinggi betis. Haluannya pecah, lumutnya tebal."),
        (Narasi, "Kugosok bagian dalamnya dengan ujung baju. Ada tulisan yang diukir pakai pisau."),
        (Narasi, "DUA SAUDARA. Di bawahnya dua nama, hurufnya besar kecil seperti tulisan anak-anak."),
        (Narasi, "Idris. Darman."),
        (Aku, "Abah anak tunggal."),
        (Aku, "Kai Usup pasti tahu. Semua jukung di sungai ini lewat tangan Kai."),
    ]),
    langkah(2, "Tanya Kai Usup soal jukung itu", Bicara(USUP), &[
        (Warga(USUP), "Dua Saudara. Sudah lama kada ada yang menyebut nama itu."),
        (Lukis(KENANGAN), "\"Mereka dua belas tahun waktu datang ke Kai. Minta diajari membuat jukung. Upahnya mangga curian.\""),
        (Lukis(KENANGAN), "\"Tiap subuh mereka ke pasar terapung. Idris yang mengayuh, Darman yang menawar. Darman itu mulutnya manis.\""),
        (Lukis(KENANGAN), "\"Orang pasar menyangka mereka bersaudara. Lama-lama mereka sendiri percaya.\""),
        (Kembali, "Kai Usup diam agak lama. Pelampungnya bergerak, tapi tidak ia sentak."),
        (Warga(USUP), "Bisa Kai tambal. Tapi badan tuha ini perlu makan dulu. Papuyu bakar lawan terong. Sudah lama kada makan itu."),
    ]),
    langkah(2, "Bawakan Kai Usup bahan makan siang", Antar(&[(Papuyu, 3), (Terong, 3)], USUP), &[
        (Warga(USUP), "Nah, ini. Papuyu bakar jangan dimakan sendirian, durinya dendam."),
        (Narasi, "Kami makan di titian. Kai bercerita soal banjir, soal buaya, soal nenekku yang galak. Soal Abah, tidak."),
        (Aku, "Kai tahu kenapa mereka berhenti betagur?"),
        (Warga(USUP), "Kai tahu cara menambal jukung."),
        (Warga(USUP), "Papan ulin lawan dempulnya seratus dua puluh ribu. Bawa uangnya, besok Kai mulai."),
    ])
    .belum("Papuyu tiga, terong tiga. Perut kosong kada bisa memaku lurus."),
    langkah(2, "Beri Kai Usup uang papan ulin", Bayar(120_000, USUP), &[
        (Warga(USUP), "Cukup. Tidurlah yang nyenyak. Kalau dengar suara palu subuh-subuh, itu bukan hantu."),
        (Aku, "Kai kada perlu dibantu?"),
        (Warga(USUP), "Ikam pernah membantu Kai sekali. Umpan Kai habis semua."),
    ])
    .belum("Papan ulin kada bisa ditawar pakai senyum. Seratus dua puluh ribu."),
    langkah(2, "Tidur di rumah, tunggu besok", Hitung(Hal::Tidur, 1), &[
        (Narasi, "Tok. Tok. Tok. Suara palu dari arah sungai, sebelum ayam berkokok."),
        (Aku, "Orang setua itu, tenaganya dari mana."),
    ])
    .hadiah(&[Hadiah::Jukung]),
    langkah(2, "Temui Kai Usup, jukungnya sudah jadi", Bicara(USUP), &[
        (Warga(USUP), "Lihat sana. Seperti baru lahir."),
        (Warga(USUP), "Tapi waktu haluannya Kai bongkar, ada ini di dalam. Dipaku rapat dari dalam. Abahmu yang memaku, Kai kenal pakunya."),
        (Narasi, "Kaleng biskuit berkarat. Isinya uang receh dan lembaran lusuh, diikat karet gelang satu-satu."),
        (Narasi, "Di tutupnya ada secarik kertas dengan tulisan miring ke kanan. \"Gasan Darman.\""),
        (Aku, "Dua ratus ribu. Abah menabung buat membayar."),
        (Warga(USUP), "Menabung bisa. Mengantarnya ke rumah itu, rupanya yang kada bisa."),
    ])
    .hadiah(&[Hadiah::Uang(200_000)]),
    // ---- Bab 3 ----
    langkah(3, "Antar isi kaleng ke Haji Darman", Bayar(200_000, DARMAN), &[
        (Aku, "Ini dari Abah, Pak Haji. Disimpan di haluan Dua Saudara."),
        (Narasi, "Haji Darman tidak menghitung uangnya. Ia memegang kalengnya."),
        (Warga(DARMAN), "Kaleng ini punya istriku. Dulu isinya kue, diantar gasan uma-mu waktu sakit."),
        (Aku, "Uma?"),
        (Warga(DARMAN), "Idris kada pernah bilang? Utang itu uang berobat uma-mu ke Banjarmasin."),
        (Warga(DARMAN), "Aku yang mencarikan uangnya. Aku terlambat dua hari. Uma-mu kada tertolong."),
        (Narasi, "Suara jangkrik terdengar jelas sekali."),
        (Warga(DARMAN), "Sejak itu abahmu kada mau menatap mukaku. Aku paham. Aku pun begitu, tiap bercermin."),
        (Warga(DARMAN), "Pulanglah, Nak. Hari ini aku kada sanggup bapander."),
    ])
    .belum("Apa itu di tanganmu? Kaleng?"),
    langkah(3, "Baca lagi buku Abah di rumah", Periksa(Tempat::Rumah), &[
        (Narasi, "Kubuka halaman yang dulu kulewati. Yang tulisannya paling rapat."),
        (Lukis(BESOK), "Lima belas tahun lalu, tujuh hari sesudah Uma dikubur."),
        (Buku, "Darman kada salah. Jalan ke kota putus kena banjir. Baru hari ini aku diberi tahu."),
        (Buku, "Padahal aku sudah meneriaki sidin di depan orang banyak. Kubilang uangnya terlambat karena sidin pelit."),
        (Buku, "Hari ini aku melihat Darman di jalan. Aku belok ke kebun karet. Besok aku minta maaf."),
        (Buku, "Besok saja."),
        (Buku, "Besok."),
        (Lukis(BESOK), "Halaman sesudahnya sama. Sesudahnya lagi sama. Lima belas tahun, isinya satu kata itu."),
        (Aku, "Dua-duanya merasa bersalah. Dua-duanya mengira yang lain marah."),
    ]),
    langkah(3, "Tanya Acil Imah tentang Haji Darman", Bicara(IMAH), &[
        (Aku, "Cil, dari mana Haji Darman dapat uang sebanyak itu waktu Uma sakit?"),
        (Warga(IMAH), "Nah, itu. Waktu itu sidin belum haji, belum punya apa-apa. Rumah besar, isinya kosong."),
        (Warga(IMAH), "Belakangan ini ada orang berkemeja bolak-balik ke rumah sidin. Orang bank, kata si Galuh."),
        (Aku, "Bank?"),
        (Warga(IMAH), "Acil cuma jual kopi, {nama}. Tapi Kai Usup itu dulu kawan bapaknya Darman. Tanya sidin."),
        (Warga(IMAH), "Malam saja. Kai itu kalau siang mulutnya terkunci."),
    ]),
    langkah(3, "Temui Kai Usup setelah gelap", BicaraMalam(USUP), &[
        (Warga(USUP), "Duduk. Malam-malam begini baung lagi lapar. Orang juga lebih jujur."),
        (Aku, "Kai, rumah Haji Darman itu ada apa dengan bank?"),
        (Warga(USUP), "..."),
        (Warga(USUP), "Kai sudah janji kada bercerita. Tapi yang satu sudah mati, yang satu keras kepala. Janji itu kada ada gunanya lagi."),
        (Warga(USUP), "Rumah Bubungan Tinggi itu digadaikan. Lima belas tahun lalu. Uangnya gasan berobat uma-mu."),
        (Aku, "Rumah kakeknya? Yang seratus tahun itu?"),
        (Warga(USUP), "Tiap tahun sidin membayar bunganya saja. Akhir musim ini jatuh tempo. Kada lunas, dilelang."),
        (Aku, "Jadi akhir musim itu bukan maunya sidin."),
        (Warga(USUP), "Abahmu kada pernah tahu. Darman pesan ke Kai: jangan bilang Idris, nanti sidin tambah susah."),
        (Warga(USUP), "Dua orang itu, {nama}. Saling menjaga sampai saling kada bicara."),
    ])
    .belum("Siang begini Kai cuma mau bapander soal iwak. Datang lagi kalau sudah gelap."),
    // ---- Bab 4 ----
    langkah(4, "Bawa buku Abah ke Haji Darman", Bicara(DARMAN), &[
        (Aku, "Pak Haji, ini tulisan Abah. Pian harus membacanya sendiri."),
        (Narasi, "Ia membaca berdiri. Lalu mencari kursi."),
        (Warga(DARMAN), "Besok saja."),
        (Warga(DARMAN), "Besok."),
        (Warga(DARMAN), "Bodoh. Bungul banar."),
        (Narasi, "Aku tidak tahu yang mana yang ia maksud. Mungkin ia juga tidak."),
        (Aku, "Ulun tahu soal rumah ini, Pak Haji. Soal bank."),
        (Warga(DARMAN), "Usup..."),
        (Aku, "Ulun kada mau bilang besok. Ulun lunasi sebelum akhir musim. Gasan rumah Abah, gasan rumah Pian juga."),
        (Warga(DARMAN), "Sisanya satu juta seratus lima puluh ribu. Ikam kada akan sanggup sendirian."),
        (Aku, "Ulun coba dulu."),
    ]),
    langkah(4, "Kumpulkan dagangan untuk Galuh", Antar(&[(Jagung, 6), (Baung, 2)], GALUH), &[
        (Warga(GALUH), "Jagung enam, baung dua. Rebutan ibu-ibu nanti ini."),
        (Aku, "Berapa bagianmu?"),
        (Warga(GALUH), "Kada ada. Jangan melihat aku begitu, nanti aku berubah pikiran."),
        (Warga(GALUH), "Sini kubilang satu hal. Ikam pergi dulu itu, aku marah. Bertahun-tahun. Terus kupikir, ya sudah, nanti saja kubilang kalau ikam pulang."),
        (Aku, "Maaf, Luh."),
        (Warga(GALUH), "Nah. Begitu saja, kan? Gampang. Kenapa orang tua-tua itu perlu lima belas tahun."),
        (Narasi, "Sorenya Galuh kembali dengan jukung kosong dan amplop yang tebal."),
    ])
    .belum("Bawakan jagung enam lawan baung dua. Kujualkan di pasar terapung. Baung keluarnya malam, ingat.")
    .hadiah(&[Hadiah::Uang(180_000)]),
    langkah(4, "Kumpulkan Rp600.000", Kumpul(600_000), &[
        (Narasi, "Enam ratus ribu. Kuhitung tiga kali di lantai rumah, seperti Abah menghitung recehnya."),
        (Narasi, "Masih kurang lima ratus lima puluh ribu. Di kalender, akhir musim tinggal dua kotak lagi."),
        (Aku, "Ikam kada akan sanggup sendirian. Pak Haji benar."),
        (Narasi, "Ada yang mengetuk pintu. Tidak ada orang. Cuma secarik kertas bungkus kopi di anak tangga."),
        (Warga(IMAH), "\"Ke warung habis magrib. Jangan makan dulu.\""),
    ]),
    langkah(4, "Datang ke Acil Imah setelah gelap, sebelum jam 21.00", BicaraMalam(IMAH), &[
        (Narasi, "Meja depan warung penuh piring. Kai Usup dan Galuh sudah duduk. Tidak ada yang mulai makan."),
        (Warga(IMAH), "Duduk. Acil mau menghitung cabai."),
        (Aku, "Cabai?"),
        (Warga(IMAH), "Lima belas tahun abahmu mengantar cabai dan kada mau dibayar. Acil catat semuanya. Ini uangnya, dua ratus lima puluh ribu."),
        (Warga(USUP), "Ini seratus dua puluh ribu. Uang papan ulin."),
        (Aku, "Tapi papannya kan Kai beli."),
        (Warga(USUP), "Papannya sudah Kai punya dari dulu. Disimpan gasan jukung itu. Kai cuma menunggu ada yang minta ditambalkan."),
        (Warga(GALUH), "Aku seratus delapan puluh. Tabungan mesin jukung. Mengayuh juga bagus gasan lengan."),
        (Aku, "Ulun kada bisa menerima ini."),
        (Warga(IMAH), "Abahmu juga bilang begitu, tiap kali ada yang handak menolong. Lihat jadinya."),
        (Warga(IMAH), "Ini bukan utang. Kalau ikam kembalikan, Acil naikkan harga pisang goreng."),
        (Narasi, "Aku mau bilang terima kasih. Yang keluar cuma tangis. Galuh menyodorkan sambal, katanya biar ada alasan."),
    ])
    .belum("Habis magrib, {nama}. Warungnya masih ramai. Jangan makan dulu.")
    .hadiah(&[Hadiah::Uang(550_000)]),
    langkah(4, "Lunasi utang Abah", Bayar(1_150_000, DARMAN), &[
        (Narasi, "Uangnya macam-macam. Ada yang bau ikan, ada yang bau kopi, ada yang masih diikat karet."),
        (Warga(DARMAN), "Ini bukan uang satu orang."),
        (Aku, "Bukan, Pak Haji."),
        (Narasi, "Ia mencoba menghitung. Di hitungan kedua ia berhenti dan mengusap matanya."),
        (Warga(DARMAN), "Malam terakhir Idris, aku ke rumahmu. Lampunya masih menyala. Aku sudah berdiri di anak tangga."),
        (Warga(DARMAN), "Kudengar sidin batuk. Kupikir, kasihan, biar istirahat. Besok saja."),
        (Narasi, "Lama sekali tidak ada yang bicara."),
        (Aku, "Besok subuh ada pasar terapung. Dua Saudara sudah kuat dinaiki berdua."),
        (Warga(DARMAN), "Aku ini sudah tuha."),
        (Aku, "Abah yang mengayuh, Pian yang menawar. Itu kata Kai. Ulun bisa mengayuh."),
        (Warga(DARMAN), "Jam berapa?"),
        (Aku, "Bukan besok saja, kan, Pak Haji?"),
        (Warga(DARMAN), "Bukan. Besok subuh. Jangan terlambat."),
    ])
    .belum("Satu juta seratus lima puluh ribu. Jangan memaksakan diri, Nak."),
    // ---- Bab 5 ----
    langkah(5, "Tidur di rumah. Subuh nanti berangkat", Hitung(Hal::Tidur, 1), &[
        (Narasi, "Aku bangun sebelum suara azan. Di luar masih gelap, dan ada yang batuk-batuk di bawah tangga."),
        (Warga(DARMAN), "Kubilang jangan terlambat."),
        (Narasi, "Bajunya disetrika. Di tangannya ada tanggui tua, talinya sudah diganti baru."),
    ]),
    langkah(5, "Naik ke Dua Saudara di ujung titian", Periksa(Tempat::Jukung), &[
        (Lukis(PASAR), "Kabutnya tipis. Satu per satu jukung keluar dari anak sungai, seperti yang diceritakan Kai."),
        (Warga(GALUH), "{nama}! Sebelah sini! Jangan dekat-dekat Acil Nurul, sidin menyenggol!"),
        (Warga(DARMAN), "Jagung manis! Baru dipetik, masih ada embunnya! Bukan, Bu, itu bukan air sungai!"),
        (Lukis(PASAR), "Mulutnya memang manis. Dagangan kami habis sebelum matahari lewat di atas pohon kelapa."),
        (Warga(DARMAN), "Dulu Idris duduk di situ. Persis di tempatmu. Mengayuhnya miring ke kiri, kada pernah lurus."),
        (Aku, "Ulun juga miring ke kiri, Pak Haji."),
        (Warga(DARMAN), "Aku tahu. Dari tadi kita berputar-putar."),
        (Lukis(PASAR), "Ia tertawa sampai pecinya hampir jatuh. Lalu berhenti, dan memandang air."),
        (Warga(DARMAN), "Maaf, Dris. Terlambat lagi."),
        (Lukis(PASAR), "Kurasa Abah akan menjawab: kada apa-apa. Jalannya memang banjir."),
        (Lukis(PASAR), "Malamnya kubuka buku Abah, di halaman terakhir yang masih kosong."),
        (Lukis(PASAR), "Kutulis: \"Hari ini.\""),
    ]),
];

pub struct Permintaan {
    pub nama: &'static str,
    pub warga: usize,
    pub mulai: usize, // muncul sejak bab ini
    pub butuh: Isi,
    pub minta: &'static [Baris],
    pub belum: &'static str,
    pub selesai: &'static [Baris],
    pub hadiah: Hadiah,
}

/// Permintaan sampingan warga. Nomornya dipakai di simpanan pemain.
pub static PERMINTAAN: [Permintaan; 4] = [
    Permintaan {
        nama: "Sandal Galuh",
        warga: GALUH,
        mulai: 1,
        butuh: &[(Sandal, 1)],
        minta: &[
            (Warga(GALUH), "Kalau mancing nanti, tolong lihat-lihat sandalku. Hanyut sebelah minggu lalu."),
            (Aku, "Cuma sebelah?"),
            (Warga(GALUH), "Yang sebelahnya masih kupakai. Jangan dilihat."),
        ],
        belum: "Sandalku belum ketemu? Yang talinya hijau. Kakiku sudah belang sebelah.",
        selesai: &[
            (Warga(GALUH), "Sandalku! Kena pancing? Astaga, bau sekali."),
            (Warga(GALUH), "Ini kukasih bibit jagung. Kada usah bilang siapa-siapa soal sandal ini."),
        ],
        hadiah: Hadiah::Barang(BibitJagung, 6),
    },
    Permintaan {
        nama: "Sambal Acil Imah",
        warga: IMAH,
        mulai: 2,
        butuh: &[(Cabai, 6), (Terong, 4)],
        minta: &[
            (Warga(IMAH), "Besok ada yang pesan nasi bungkus empat puluh. Cabai Acil tinggal tangkainya."),
            (Warga(IMAH), "Cabai enam, terong empat. Acil bayar lebih mahal dari biasanya, tapi jangan jadi kebiasaan."),
        ],
        belum: "Cabai enam lawan terong empat, {nama}. Nasi bungkus tanpa sambal itu namanya nasi sedih.",
        selesai: &[
            (Warga(IMAH), "Nah, ini baru cabai. Dicium saja sudah bersin."),
            (Warga(IMAH), "Ini bayarannya. Sambalnya Acil sisihkan satu cobek, ambil kalau berani."),
        ],
        hadiah: Hadiah::Uang(110_000),
    },
    Permintaan {
        nama: "Baung tengah malam",
        warga: USUP,
        mulai: 2,
        butuh: &[(Baung, 3)],
        minta: &[
            (Warga(USUP), "Kai punya joran bambu kuning, sudah dua puluh tahun kada dipakai. Terlalu bagus gasan iwak kecil."),
            (Warga(USUP), "Bawakan Kai tiga ekor baung. Kalau bisa, joran itu ikam yang pegang."),
        ],
        belum: "Baung tiga ekor. Tunggu gelap, jangan berisik, jangan banyak pikiran.",
        selesai: &[
            (Warga(USUP), "Tiga! Dan jarimu masih lengkap. Baung itu patilnya jahat."),
            (Warga(USUP), "Ini jorannya. Lentur, senarnya kada gampang putus. Jangan dipakai menjolok mangga."),
        ],
        hadiah: Hadiah::Joran,
    },
    Permintaan {
        nama: "Selamatan di Bubungan Tinggi",
        warga: DARMAN,
        mulai: 4,
        butuh: &[(Patin, 1), (Jagung, 5), (Terong, 5)],
        minta: &[
            (Warga(DARMAN), "Aku mau mengadakan selamatan gasan Idris. Kecil saja. Harusnya tiga bulan lalu."),
            (Aku, "Pian perlu apa, Pak Haji?"),
            (Warga(DARMAN), "Patin satu, jagung lima, terong lima. Sidin suka patin asam manis. Aku masih ingat."),
        ],
        belum: "Patin satu, jagung lima, terong lima. Kada usah buru-buru. Tapi jangan ditunda juga.",
        selesai: &[
            (Narasi, "Selamatannya jadi tidak kecil. Sekampung datang, tikarnya sampai ke halaman."),
            (Warga(DARMAN), "Istriku menjahit ini waktu ikam masih dalam perut uma-mu. Sasirangan, motif naga balimbur."),
            (Warga(DARMAN), "Mestinya kuberikan waktu ikam lahir. Kebanyakan hal memang kuberikan terlambat."),
        ],
        hadiah: Hadiah::Sasirangan,
    },
];

/// Pesanan harian. Berganti tiap hari dan hangus kalau tidak diantar.
#[derive(Debug)]
pub struct Pesanan {
    pub warga: usize,
    pub barang: Barang,
    pub jumlah: u32,
    pub minta: &'static str,
    pub selesai: &'static str,
}
const fn pesanan(warga: usize, barang: Barang, jumlah: u32, minta: &'static str, selesai: &'static str) -> Pesanan {
    Pesanan { warga, barang, jumlah, minta, selesai }
}
impl Pesanan {
    /// Dua kali harga warung.
    pub fn bayaran(&self) -> u32 {
        self.barang.harga() * self.jumlah * 2
    }
}

pub const BAB_PESANAN: usize = 2; // bab pertama yang ada pesanannya
/// Warganya berurutan supaya bergiliran.
pub static PESANAN: [Pesanan; 16] = [
    pesanan(IMAH, Cabai, 5, "Cabai Acil habis lagi. Lima saja, sambalnya sudah ditunggu orang.", "Pedasnya pas. Besok-besok jangan kaget kalau Acil minta lagi."),
    pesanan(USUP, Seluang, 4, "Kai handak menggoreng seluang. Empat ekor, yang kecil saja, biar renyah.", "Nah, ini. Nanti tulangnya pun habis."),
    pesanan(GALUH, Jagung, 4, "Ada yang pesan jagung di pasar, aku kehabisan. Empat saja.", "Pas empat. Ikam lebih tepat waktu daripada jukungku."),
    pesanan(DARMAN, Haruan, 1, "Haruan satu, gasan ketupat Kandangan. Kubayar lebih, jadi jangan ditawar.", "Segar. Hitung dulu uangnya, baru pergi."),
    pesanan(IMAH, Terong, 5, "Terong lima, gasan sayur bening. Yang ungunya mengkilap, nah.", "Mulus semua. Pelanggan Acil pasti minta tambah."),
    pesanan(USUP, Papuyu, 2, "Perut Kai minta papuyu bakar. Dua ekor, satu gasan besok.", "Masih bergerak. Awas, yang ini bisa jalan sendiri pulang ke sungai."),
    pesanan(GALUH, Sapat, 4, "Sapat empat ekor, mau kujadikan ikan asin. Harganya nanti naik tiga kali.", "Besok kujemur. Jangan bilang siapa-siapa soal harganya."),
    pesanan(DARMAN, Jagung, 3, "Jagung tiga. Aku bosan makan nasi.", "Manis. Tanah kebunmu bagus."),
    pesanan(IMAH, Papuyu, 3, "Papuyu tiga, gasan teman nasi kuning. Pelanggan Acil cerewet.", "Acil bayar sekarang, sebelum lupa. Kalau lupa, ingatkan."),
    pesanan(USUP, Cabai, 3, "Sambal Kai habis. Cabai tiga, asal jangan yang manis.", "Kai cium dulu. Hachi! Nah, yang ini benar."),
    pesanan(GALUH, Terong, 4, "Terong empat. Ibu-ibu di pasar menanyakan dari kemarin.", "Lihat saja, sebentar lagi habis. Tarima kasih, {nama}."),
    pesanan(DARMAN, Sapat, 3, "Sapat tiga ekor. Istriku yang minta, jadi jangan sampai lupa.", "Bagus. Istriku titip salam."),
    pesanan(IMAH, TelurDadar, 2, "Ada tamu jauh di warung, minta telur dadar dua piring. Kompor Acil lagi penuh.", "Harum. Tamunya sudah menunggu dari tadi, nah."),
    pesanan(USUP, PapuyuBaubar, 1, "Papuyu baubar sepiring, yang ada cabainya. Kai sudah malas menyalakan api.", "Nah, ini baru makan. Abahmu dulu bakarannya sama persis."),
    pesanan(GALUH, TelurAsin, 2, "Telur asin dua piring, bekalku mendayung ke pasar besok subuh.", "Kuningnya sampai jingga begini. Itikmu pasti makannya banyak."),
    pesanan(DARMAN, GanganHaruan, 1, "Gangan haruan semangkuk. Istriku bilang masakanmu enak. Aku mau membuktikan.", "Benar kata istriku. Jangan bilang ke orangnya aku mengaku."),
];

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn naskah_muat_di_kotak_obrolan() {
        let utama = LANGKAH.iter().flat_map(|l| l.adegan);
        let samping = PERMINTAAN.iter().flat_map(|p| p.minta.iter().chain(p.selesai));
        let belum = LANGKAH.iter().map(|l| l.belum).chain(PERMINTAAN.iter().map(|p| p.belum));
        let harian = PESANAN.iter().flat_map(|p| [p.minta, p.selesai]);
        for t in utama.chain(samping).map(|b| b.1).chain(belum).chain(harian) {
            assert!(t.chars().count() <= 145, "terlalu panjang: {t}");
            assert!(t.is_ascii(), "huruf ini belum tentu ada: {t}");
        }
    }

    #[test]
    fn urutan_bab_dan_utang_cocok() {
        assert!(LANGKAH.windows(2).all(|l| l[1].bab == l[0].bab || l[1].bab == l[0].bab + 1));
        assert_eq!(LANGKAH.last().unwrap().bab, BAB.len() - 1);
        let bayar: u32 = LANGKAH.iter().map(|l| if let Bayar(n, DARMAN) = l.tugas { n } else { 0 }).sum();
        assert_eq!(bayar, UTANG);
        for l in &LANGKAH {
            let perlu = matches!(l.tugas, Antar(..) | Bayar(..) | BicaraMalam(_));
            assert_eq!(perlu, !l.belum.is_empty(), "{}", l.tujuan);
        }
    }
}
