// Isi tiap adegan. Fungsinya dijalankan di halaman game, `R` berasal dari rekam.js.
// Letak dalam petak kampung, waktu dalam detik video. Satu ketukan musiknya 0,4 detik.
module.exports = {
  // Pandangan turun dari atas kampung waktu subuh
  subuh: async (nama) => {
    const { g, halus, antara } = R;
    g.uji_menit(5.6 * 60); g.uji_pindah(14.4, 17.6); g.uji_rupa(10011);
    await R.maju(20);
    R.tiap((t) => { const k = halus(t / 3.6); g.uji_kamera(antara(17.5, 14.6, k), antara(8.5, 17.4, k), antara(0.52, 1.02, k)); });
    R.mulai(nama);
    await R.detik(3.6);
  },
  // Berjalan di antara rumah Abah dan warung
  jalan: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_kamera(-1, 0, 1.4); g.uji_pindah(14.4, 11.6); await R.maju(3);
    R.tekan('KeyS'); R.tekan('KeyA'); await R.maju(24);
    R.mulai(nama);
    await R.detik(2);
  },
  // Turun ke titian, menuju jukung Abah
  titian: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_kamera(-1, 0, 1.3); g.uji_pindah(14.65, 20.9); await R.maju(3);
    R.tekan('KeyS'); R.tekan('KeyA'); await R.maju(18);
    R.mulai(nama);
    await R.detik(2);
  },
  // Melempar pancing, umpannya digigit
  lempar: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_ikan(0, 0.5); await R.maju(60); await R.ketuk('KeyE'); await R.maju(5);
    g.uji_pindah(14.65, 22.6); await R.maju(3); R.tekan('KeyS'); R.tekan('KeyA'); await R.maju(70); R.lepas('KeyS'); R.lepas('KeyA'); await R.maju(40);
    g.uji_polos(1);
    R.mulai(nama);
    await R.ketuk('KeyE'); await R.maju(46);
    g.uji_gigit(5); await R.maju(62);
  },
  // Mengetuk bulatan tepat waktu
  tarik: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_ikan(0, 0.5); await R.maju(60); await R.ketuk('KeyE'); await R.maju(5);
    g.uji_pindah(14.65, 22.6); await R.maju(3); R.tekan('KeyS'); R.tekan('KeyA'); await R.maju(70); R.lepas('KeyS'); R.lepas('KeyA'); await R.maju(40);
    g.uji_polos(1);
    await R.ketuk('KeyE'); await R.maju(40); g.uji_gigit(5); await R.maju(10);
    await R.ketuk('KeyE');
    R.mulai(nama);
    for (let i = 0; i < 560 && g.uji_keadaan() === 13; i++) {
      const tekan = g.uji_bulatan(2) <= 1 / 60;
      if (tekan) R.tekan('Space');
      await R.maju(1);
      if (tekan) R.lepas('Space');
    }
  },
  // Papan tangkapan
  dapat: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_kamera(-1, 0, 1.35); g.uji_pindah(14.65, 22.6); await R.maju(3); R.tekan('KeyS'); R.tekan('KeyA'); await R.maju(70); R.lepas('KeyS'); R.lepas('KeyA'); await R.maju(40);
    g.uji_polos(1); g.uji_ikan(5, 0.93); await R.maju(1);
    R.mulai(nama);
    await R.detik(2);
  },
  // Satu kebun penuh: tanam, tumbuh, siap, panen. Tiap tahap dua ketukan
  kebun: async (nama) => {
    const { g, antara } = R;
    g.uji_rupa(10011); g.uji_menit(16 * 60); g.uji_pindah(4.6, 16.9); await R.maju(10);
    R.tekan('KeyD'); await R.maju(2); R.lepas('KeyD');
    const urut = [];
    for (let k = 0; k < 6; k++) for (let b = 0; b < 3; b++) urut.push(b * 6 + k);
    R.tiap((t, n) => {
      g.uji_kamera(antara(4.6, 4.35, t / 3.4), antara(15.5, 15.2, t / 3.4), antara(1.2, 1.38, t / 3.4));
      for (const [awal, bagian] of [[0, 0], [48, 0.5], [96, 1], [144, -1]]) {
        const i = (n - awal) / 2;
        if (Number.isInteger(i) && i >= 0 && i < 18) g.uji_petak(urut[i], bagian < 0 ? -1 : Math.floor(urut[i] / 6), Math.max(bagian, 0) || (bagian < 0 ? 1 : 0));
      }
    });
    R.mulai(nama);
    await R.detik(3.5);
  },
  // Menjual di warung Acil Imah
  warung: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_beri(3); await R.maju(2); g.uji_pindah(18.2, 18.0); await R.maju(30);
    await R.ketuk('KeyE'); await R.maju(20); g.uji_polos(1);
    const s = 1.2, l = 5 * 106 + 26, t = 2 * 98 + 122, w = Math.min(s, 936 / l, 516 / t), x = (960 - l * w) / 2, y = (540 - t * w) / 2;
    const sel = (i) => [x + (16 + (i % 5) * 106 + 49) * w, y + (62 + Math.floor(i / 5) * 98 + 45) * w];
    const tekan = { 24: sel(5), 48: sel(4), 72: sel(3) };
    let kini = null;
    R.tiap((_, n) => { if (kini) { R.angkat(...kini); kini = null; } if (tekan[n]) { kini = tekan[n]; R.klik(...kini); } });
    R.mulai(nama);
    await R.detik(1.9);
  },
  // Rumah Abah diperbaiki tiga tahap
  rumah: async (nama) => {
    const { g, antara } = R;
    g.uji_rupa(10011); g.uji_pindah(9.2, 18.4); await R.maju(20);
    R.tiap((t, n) => { g.uji_kamera(antara(9.0, 8.9, t / 2), antara(16.4, 16.2, t / 2), antara(1.12, 1.22, t / 2)); if (n > 0 && n % 24 === 0 && n <= 72) g.uji_rumah(n / 24); });
    R.mulai(nama);
    await R.detik(1.9);
  },
  // Delapan orang berkumpul di simpang warung
  mabar: async (nama) => {
    const { g, halus, antara } = R;
    g.uji_rupa(10011); g.uji_menit(9.5 * 60); g.uji_rumah(3); g.uji_pindah(14.5, 19.2); g.uji_polos(1);
    const teman = [
      ['Udin', [0, 1, 0, 1, 2], [9.2, 19.6], [12.9, 19.6], 0.0, 3],
      ['Aluh', [1, 3, 0, 3, 4], [14.0, 13.6], [14.2, 17.3], 0.1, 1],
      ['Amat', [0, 2, 0, 0, 3], [20.0, 19.6], [16.4, 19.5], 0.2, 0],
      ['Diang', [1, 2, 1, 4, 2], [18.6, 20.9], [14.85, 21.15], 0.0, 0],
      ['Iyan', [0, 0, 2, 2, 4], [9.4, 21.2], [12.9, 20.9], 0.1, 0],
      ['Siti', [1, 1, 0, 2, 0], [8.6, 19.8], [11.8, 20.0], 0.25, 0],
      ['Anang', [0, 3, 3, 3, 1], [15.4, 13.9], [15.6, 17.9], 0.2, 2],
    ];
    const atur = (t) => {
      window.tamu = teman.map(([n, r, a, z, tunda, sapa], i) => {
        const k = Math.min(1, Math.max(0, (t - tunda) / 1.3)), x = antara(a[0], z[0], k), y = antara(a[1], z[1], k);
        const dx = k < 1 ? z[0] - a[0] : 14.5 - z[0], dy = k < 1 ? z[1] - a[1] : 19.3 - z[1];
        const h = (dx - dy > 0 ? 1 : 0) | (dx + dy < -0.3 ? 2 : 0) | (k > 0 && k < 1 ? 4 : 0);
        return { i: 'p' + i, n, r, x, y, h, s: t > 1.4 + i * 0.2 ? sapa : 0 };
      });
    };
    atur(-2); await R.maju(30);
    R.tiap((t) => { atur(t); g.uji_kamera(antara(14.4, 14.2, halus(t / 3.4)), antara(18.8, 18.6, halus(t / 3.4)), antara(1.45, 1.15, halus(t / 3.4))); });
    R.mulai(nama);
    await R.detik(3.5);
  },
  // Haji Darman sendirian di depan rumahnya, malam dan hujan
  darman: async (nama) => {
    const { g, antara } = R;
    g.uji_menit(18.5 * 60); g.uji_pindah(4, 21); await R.maju(3); g.uji_hujan(); await R.maju(420);
    R.tiap((t) => g.uji_kamera(antara(20.9, 21.8, t / 3.6), antara(8.0, 8.3, t / 3.6), antara(1.0, 1.5, t / 3.6)));
    await R.maju(1);
    R.mulai(nama);
    await R.detik(3.6);
  },
  // Kebun kehujanan di siang hari
  hujan: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_pindah(11.0, 19.6); g.uji_hujan(); await R.maju(420);
    R.tekan('KeyD'); R.tekan('KeyS'); await R.maju(20);
    R.mulai(nama);
    await R.detik(0.8);
  },
  // Kai Usup di ujung titian malam-malam
  malam: async (nama) => {
    const { g } = R;
    g.uji_rupa(10011); g.uji_menit(19.6 * 60); g.uji_pindah(22.6, 19.8); await R.maju(4);
    R.tekan('KeyD'); R.tekan('KeyS'); await R.maju(20);
    R.mulai(nama);
    await R.detik(0.8);
  },
  // Berganti rambut dan baju
  rupa: async (nama) => {
    const { g } = R;
    g.uji_pindah(9.1, 18.3); await R.maju(20); await R.ketuk('KeyE'); await R.maju(10);
    const s = 1.2, y = (540 - 264 * s) / 2 + (60 + 65 + 27) * s;
    R.klik(480, y); await R.maju(3); R.angkat(480, y); await R.maju(10);
    const pilihan = [10011, 12040, 1002, 13133, 2034, 11023, 13342, 3120];
    R.tiap((_, n) => { if (n % 12 === 0) g.uji_rupa(pilihan[(n / 12) % 8]); });
    R.mulai(nama);
    await R.detik(1.6);
  },
  album: async (nama) => {
    const { g } = R;
    for (const [n, b] of [[0, 0.8], [1, 0.6], [2, 0.7], [3, 0.8], [4, 0.75], [5, 0.93]]) { g.uji_ikan(n, b); await R.maju(50); await R.ketuk('KeyE'); await R.maju(4); }
    g.uji_polos(1); await R.ketuk('KeyI'); await R.maju(3);
    R.mulai(nama);
    await R.detik(0.8);
  },
  // Latar penutup: kampung di sore hari, pandangan menjauh pelan
  penutup: async (nama) => {
    const { g, antara } = R;
    g.uji_menit(16.9 * 60); g.uji_rumah(3); g.uji_pindah(14.4, 17.9); g.uji_rupa(10011); await R.maju(20);
    R.tiap((t) => { const k = 1 - Math.exp(-t / 3.2); g.uji_kamera(antara(14.6, 15.6, k), antara(18.2, 16.6, k), antara(0.86, 0.66, k)); });
    R.mulai(nama);
    await R.detik(8.2);
  },
};
