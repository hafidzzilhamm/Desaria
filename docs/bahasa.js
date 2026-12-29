// Bahasa untuk halaman dan kertas isian. Teks di dalam game diterjemahkan di src/inggris.rs.
(() => {
  const KAMUS = {
    'Menuju kampung...': 'On the way to the village...',
    'Game gagal dimuat. Coba muat ulang halaman ini.': 'The game could not load. Try reloading this page.',
    'Siapa namamu?': 'What is your name?',
    'Huruf, angka, spasi, atau tanda hubung': 'Letters, numbers, spaces, or hyphens',
    'Simpan': 'Save',
    'Batal': 'Cancel',
    'Main bareng': 'Play together',
    'Buka kampungmu lalu bagikan kodenya, atau masuk ke kampung teman. Paling banyak 8 orang.':
      "Open your village and share the code, or join a friend's village. Up to 8 people.",
    'Buka kampungku': 'Open my village',
    'Punya kode dari teman?': 'Got a code from a friend?',
    'Masuk': 'Join',
    'Kode kampung': 'Village code',
    'Salin tautan': 'Copy link',
    'Keluar': 'Leave',
    'Sambungannya langsung antar perangkat, jadi alamat internetmu bisa terlihat oleh teman sekampung. Mainlah dengan orang yang kamu kenal.':
      'Devices connect directly to each other, so the others in the village may see your internet address. Play with people you know.',
    'Tutup': 'Close',
    'Kampungmu terbuka. Bagikan kodenya ke teman.': 'Your village is open. Share the code with a friend.',
    'Kamu sudah masuk. Tutup kertas ini dan cari temanmu.': 'You are in. Close this note and find your friend.',
    'Kampung dengan kode itu tidak ada, atau sudah ditutup.': 'There is no village with that code, or it has closed.',
    'Browser ini belum mendukung main bareng.': 'This browser does not support playing together.',
    'Menyambung...': 'Connecting...',
    'Gagal memuat. Periksa internetmu.': 'Could not load. Check your internet.',
    'Tidak tersambung. Coba lagi, atau pakai Wi-Fi yang sama.': 'Could not connect. Try again, or use the same Wi-Fi.',
    'Tidak tersambung. Periksa internetmu.': 'Could not connect. Check your internet.',
    'Kampungnya sudah penuh.': 'That village is full.',
    'Tuan rumah menutup kampungnya.': 'The host closed the village.',
    'Temanmu mengajak main bareng. Tekan Masuk.': 'Your friend invited you to play. Press Join.',
    'Tuan rumah sudah lama tidak menjawab.': 'The host has stopped responding.',
    'Kamu main sendiri lagi.': 'You are playing alone again.',
    'Tautan disalin. Kirim ke temanmu.': 'Link copied. Send it to your friend.',
    'Kodenya 5 huruf atau angka.': 'The code is 5 letters or numbers.',
  };
  let inggris = false;
  const alih = (teks) => (inggris && KAMUS[teks]) || teks;

  // Teks aslinya diingat supaya bisa bolak-balik
  const asal = [], judul = [...document.querySelectorAll('#kertas [title]')].map((e) => [e, e.title]);
  const jalan = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (jalan.nextNode()) {
    const n = jalan.currentNode;
    if (n.data.trim() && !n.parentElement.closest('script')) asal.push([n, n.data]);
  }

  /** `setelan` adalah teks JSON pengaturan yang disimpan game. */
  function pasang(setelan) {
    try { inggris = Boolean(JSON.parse(setelan).inggris); } catch { inggris = false; }
    document.documentElement.lang = inggris ? 'en' : 'id';
    for (const [n, teks] of asal) n.data = teks.replace(teks.trim(), alih(teks.trim()));
    for (const [e, teks] of judul) e.title = alih(teks);
  }
  window.bahasa = { alih, pasang };
})();
