// Main bareng lewat WebRTC (PeerJS). Yang membuka kampung menjadi pusat:
// tamu mengirim kabar ke dia, dia menyebarkannya ke semua. Tidak ada server game.
(() => {
  const AWALAN = 'desaria-', HURUF = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
  const PALING_BANYAK = 8, BATAS_DIAM = 30000, BATAS_SAMBUNG = 15000, BATAS_TUAN = 20000;
  const el = (id) => document.getElementById(id);
  const form = el('form-bareng'), info = el('info-bareng'), masukan = el('kode');
  let peer = null, pusat = null, kode = '', nyala = false, tuan = false, jam = 0, kabarTuan = 0;
  const tamu = new Map();    // khusus tuan rumah: id -> { sambungan, kabar, waktu }
  let orang = [];            // kabar semua orang selain kita

  const angka = (v, a, b) => (Number.isFinite(v) ? Math.min(b, Math.max(a, v)) : a);
  // Data dari orang lain tidak dipercaya: hanya kolom yang dikenal, dengan batas
  function bersih(k, id) {
    if (!k || typeof k !== 'object') return null;
    return {
      i: String(id).slice(0, 60), n: String(k.n ?? '').slice(0, 12),
      r: Array.isArray(k.r) ? k.r.slice(0, 5).map((v) => Math.floor(angka(v, 0, 255))) : [],
      x: angka(k.x, 0, 32), y: angka(k.y, 0, 32), h: Math.floor(angka(k.h, 0, 7)), s: Math.floor(angka(k.s, 0, 9)), p: Math.floor(angka(k.p, 0, 8)),
      l: Array.isArray(k.l) ? k.l.slice(0, 4).map((v) => Math.floor(angka(v, 0, 4294967295))) : [], // lomba mancing
    };
  }

  function tampil(tulisan = '') {
    info.textContent = bahasa.alih(tulisan);
    form.dataset.nyala = nyala;
    el('kode-kampung').textContent = kode;
  }
  function putus(tulisan) {
    clearTimeout(jam);
    const p = peer;
    peer = pusat = null; nyala = tuan = false; kode = ''; orang = []; tamu.clear();
    if (p) p.destroy();
    form.classList.remove('sibuk');
    tampil(tulisan);
  }
  function tersambung(k) {
    clearTimeout(jam);
    kode = k; nyala = true; kabarTuan = Date.now();
    form.classList.remove('sibuk');
    tampil(tuan ? 'Kampungmu terbuka. Bagikan kodenya ke teman.' : 'Kamu sudah masuk. Tutup kertas ini dan cari temanmu.');
  }
  const GALAT = {
    'peer-unavailable': 'Kampung dengan kode itu tidak ada, atau sudah ditutup.',
    'browser-incompatible': 'Browser ini belum mendukung main bareng.',
  };

  let pustaka = null;
  const siapkan = () => (pustaka ??= new Promise((ok, tidak) => {
    const s = document.createElement('script');
    s.src = 'peerjs.min.js'; s.onload = ok;
    s.onerror = () => { pustaka = null; tidak(); };
    document.head.append(s);
  }));

  async function sambung(sebagaiTuan, kodeTujuan) {
    putus('Menyambung...');
    form.classList.add('sibuk');
    try { await siapkan(); } catch { return putus('Gagal memuat. Periksa internetmu.'); }
    tuan = sebagaiTuan;
    const p = peer = new Peer(tuan ? AWALAN + kodeTujuan : undefined, window.DESARIA_PERANTARA);
    jam = setTimeout(() => peer === p && putus('Tidak tersambung. Coba lagi, atau pakai Wi-Fi yang sama.'), BATAS_SAMBUNG);
    p.on('error', (e) => {
      if (peer !== p) return;
      // Kode kebetulan sama dengan kampung lain
      if (e.type === 'unavailable-id') return sambung(true, buatKode());
      // Perantara putus tidak mengganggu yang sudah tersambung
      if (!nyala) putus(GALAT[e.type] || 'Tidak tersambung. Periksa internetmu.');
    });
    p.on('disconnected', () => { if (peer === p && nyala && tuan) setTimeout(() => peer === p && !p.destroyed && p.reconnect(), 3000); });
    p.on('open', () => {
      if (peer !== p) return;
      if (tuan) return tersambung(kodeTujuan);
      const c = pusat = p.connect(AWALAN + kodeTujuan, { serialization: 'json' });
      c.on('open', () => peer === p && tersambung(kodeTujuan));
      c.on('data', (d) => {
        if (peer !== p) return;
        if (d?.penuh) return putus('Kampungnya sudah penuh.');
        kabarTuan = Date.now();
        if (Array.isArray(d?.orang)) orang = d.orang.slice(0, PALING_BANYAK).map((k) => bersih(k, k?.i)).filter((k) => k && k.i !== p.id);
      });
      c.on('close', () => peer === p && putus('Tuan rumah menutup kampungnya.'));
    });
    if (tuan) p.on('connection', (c) => {
      c.on('open', () => {
        if (tamu.size >= PALING_BANYAK - 1) { c.send({ penuh: true }); return setTimeout(() => c.close(), 500); }
        tamu.set(c.peer, { sambungan: c, kabar: null, waktu: Date.now() });
      });
      c.on('data', (d) => {
        const t = tamu.get(c.peer), k = t && bersih(d, c.peer);
        if (k) { t.kabar = k; t.waktu = Date.now(); }
      });
      c.on('close', () => tamu.delete(c.peer));
    });
  }
  const buatKode = () => Array.from(crypto.getRandomValues(new Uint8Array(5)), (v) => HURUF[v % HURUF.length]).join('');

  window.bareng = {
    buka() { tampil(info.textContent); desaria.buka(form); },
    bukaDariTautan() {
      const k = new URLSearchParams(location.search).get('kampung');
      if (k) { masukan.value = k.slice(0, 5).toUpperCase(); tampil('Temanmu mengajak main bareng. Tekan Masuk.'); desaria.buka(form); }
    },
    keadaan: () => JSON.stringify({ nyala, kode, orang }),
    /** Dipanggil game beberapa kali per detik dengan keadaan tokoh kita. */
    kabar(isi) {
      if (!nyala) return;
      const aku = JSON.parse(isi);
      if (!tuan) {
        if (Date.now() - kabarTuan > BATAS_TUAN) return putus('Tuan rumah sudah lama tidak menjawab.');
        return void (pusat?.open && pusat.send(aku));
      }
      for (const [id, t] of tamu) if (Date.now() - t.waktu > BATAS_DIAM) { t.sambungan.close(); tamu.delete(id); }
      orang = [...tamu.values()].map((t) => t.kabar).filter(Boolean);
      const semua = { orang: [bersih(aku, peer.id), ...orang] };
      for (const t of tamu.values()) if (t.sambungan.open) t.sambungan.send(semua);
    },
  };
  el('buka-kampung').addEventListener('click', () => sambung(true, buatKode()));
  el('keluar-kampung').addEventListener('click', () => putus('Kamu main sendiri lagi.'));
  el('salin-tautan').addEventListener('click', async () => {
    const t = `${location.origin}${location.pathname}?kampung=${kode}`;
    try { await navigator.clipboard.writeText(t); tampil('Tautan disalin. Kirim ke temanmu.'); } catch { tampil(t); }
  });
  // Pamit supaya yang lain langsung tahu, tidak menunggu sambungan habis waktu
  addEventListener('pagehide', () => peer && putus('Kamu main sendiri lagi.'));
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    const k = masukan.value.trim().toUpperCase();
    if (/^[A-Z0-9]{5}$/.test(k)) sambung(false, k); else tampil('Kodenya 5 huruf atau angka.');
  });
})();
