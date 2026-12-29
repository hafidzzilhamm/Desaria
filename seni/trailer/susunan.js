// Urutan trailer. Semua angka waktunya ketukan; satu ketukan 0,4 detik (150 bpm), satu birama 4 ketukan.
// `awal`: detik ke berapa klipnya mulai dipakai. `kamera`: x, y, perbesaran di awal lalu di akhir.
const KETUK = 0.4;
const PANJANG = 121;
const gambar = [
  { dari: 0, sampai: 12, lukisan: 0, kamera: [660, 360, 1.0, 560, 440, 1.32], gerimis: true },
  { dari: 12, sampai: 20, lukisan: 3, kamera: [430, 330, 1.45, 800, 372, 1.95] },
  { dari: 20, sampai: 28, klip: 'subuh', awal: 0.2, subuh: true },
  { dari: 28, sampai: 32, klip: 'jalan', awal: 0.2 },
  { dari: 32, sampai: 36, klip: 'titian', awal: 0.1 },
  { dari: 36, sampai: 40, klip: 'lempar', awal: 0 },
  // Bulatan mancing diacak game. Kalau direkam ulang, cocokkan `awal` dengan waktu 'petik' di tarik.json
  { dari: 40, sampai: 48, klip: 'tarik', awal: 4.083 },
  { dari: 48, sampai: 52, klip: 'dapat', awal: 0.1 },
  { dari: 52, sampai: 60, klip: 'kebun', awal: 0 },
  { dari: 60, sampai: 64, klip: 'warung', awal: 0 },
  { dari: 64, sampai: 68, klip: 'rumah', awal: 0 },
  { dari: 68, sampai: 76, klip: 'mabar', awal: 0.1 },
  { dari: 76, sampai: 84, lukisan: 1, kamera: [600, 400, 1.15, 600, 440, 1.5] },
  { dari: 84, sampai: 92, klip: 'darman', awal: 0.2, terang: 1.32 },
  { dari: 92, sampai: 96, lukisan: 4, kamera: [860, 300, 2.2, 850, 380, 2.45], redup: 0.42 },
  { dari: 96, sampai: 97, klip: 'hujan', awal: 0.2 },
  { dari: 97, sampai: 99, klip: 'rupa', awal: 0.2 },
  { dari: 99, sampai: 100, klip: 'malam', awal: 0.2 },
  { dari: 100, sampai: 102, lukisan: 2, kamera: [520, 420, 1.12, 640, 440, 1.3] },
  { dari: 102, sampai: 103, klip: 'album', awal: 0 },
  { dari: 103, sampai: 104, klip: 'mabar', awal: 2.9 },
  { dari: 104, sampai: 121, klip: 'penutup', awal: 0, penutup: true },
];
// Tulisan film di bawah layar
const teks = [
  { dari: 1.6, sampai: 6.4, isi: 'Abah meninggal di awal musim hujan.' },
  { dari: 7, sampai: 11.6, isi: 'Aku tidak sempat pulang.' },
  { dari: 12.8, sampai: 19.6, isi: 'Yang tersisa: sebuah buku, sepetak kebun, dan utang.' },
  { dari: 21.5, sampai: 27.4, isi: 'Jadi aku pulang.' },
  { dari: 76.8, sampai: 83.6, isi: 'Dulu Abah dan Haji Darman bersahabat.' },
  { dari: 84.8, sampai: 91.6, isi: 'Lalu lima belas tahun mereka tidak bertegur.' },
  { dari: 92.5, sampai: 95.7, isi: 'Kenapa?' },
];
// Papan nama di pojok selama permainan
const papan = [
  { dari: 28.5, sampai: 36, isi: 'Hidup di kampung tepi sungai' },
  { dari: 36.5, sampai: 45, isi: 'Mancing ikuti irama' },
  { dari: 52.25, sampai: 60, isi: 'Tanam, siram, panen' },
  { dari: 60.25, sampai: 64, isi: 'Jual ke warung' },
  { dari: 64.25, sampai: 68, isi: 'Perbaiki rumah Abah' },
  { dari: 68.5, sampai: 76, isi: 'Main bareng sampai 8 orang' },
];
module.exports = { KETUK, PANJANG, gambar, teks, papan };
if (require.main === module) console.log(JSON.stringify(module.exports));
