// Jembatan antara halaman dan game: simpanan, isian nama, dan main bareng.
// Pasangannya ada di src/web.rs.
(() => {
  const KUNCI = 'desaria-simpanan', KUNCI_SETELAN = 'desaria-setelan';
  const kanvas = document.getElementById('glcanvas');
  const muat = document.getElementById('muat'), pesan = document.getElementById('pesan');
  const kertas = document.getElementById('kertas'), formNama = document.getElementById('form-nama');
  let namaBaru = '';

  const teks = (ptr, len) => new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
  const tutup = () => { kertas.hidden = true; kanvas.focus(); };
  // Kalau halaman mengambil alih, kanvas tidak pernah tahu tombolnya dilepas.
  // Tanpa ini tokoh terus berjalan atau klik berikutnya tidak terbaca.
  function lepasSemua() {
    kanvas.dispatchEvent(new MouseEvent('mouseup', { button: 0 }));
    for (const code of ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowLeft', 'ArrowDown', 'ArrowRight', 'KeyE', 'KeyM', 'Space', 'Enter']) {
      kanvas.dispatchEvent(new KeyboardEvent('keyup', { code }));
    }
  }
  addEventListener('blur', () => wasm_exports && lepasSemua());
  function buka(isi) {
    setTimeout(lepasSemua); // ditunda karena buka() dipanggil dari dalam game
    for (const f of kertas.children) f.hidden = f !== isi;
    kertas.hidden = false;
  }

  const gagal = () => { pesan.textContent = bahasa.alih('Game gagal dimuat. Coba muat ulang halaman ini.'); };
  addEventListener('unhandledrejection', gagal);
  addEventListener('error', gagal);
  addEventListener('contextmenu', (e) => { if (e.target === kanvas) e.preventDefault(); });

  // Game tetap jalan walaupun pemutar bunyinya bermasalah
  const aman = (f) => { try { f(); } catch (e) { console.warn('suara:', e); } };
  // Mode privat di beberapa browser menolak localStorage; game tetap jalan tanpa simpanan
  const baca = (kunci) => { try { return localStorage.getItem(kunci) || ''; } catch { return ''; } };
  const tulis = (kunci, isi) => { try { localStorage.setItem(kunci, isi); return true; } catch { return false; } };

  let simpananKini = '', berhenti = false;
  window.desaria = {
    buka,
    tutup,
    bacaSimpanan: () => simpananKini || baca(KUNCI),
    /** Memakai simpanan dari kode. Yang lama disisihkan, lalu halamannya dimuat ulang. */
    gantiSimpanan(isi) {
      tulis(KUNCI + '-lama', baca(KUNCI));
      berhenti = tulis(KUNCI, isi); // supaya tidak tertimpa simpan otomatis sebelum halamannya dimuat ulang
      if (berhenti) location.reload();
    },
  };

  bahasa.pasang(baca(KUNCI_SETELAN));

  const akar = document.documentElement;
  const mintaPenuh = akar.requestFullscreen || akar.webkitRequestFullscreen;
  const bisaPenuh = Boolean(mintaPenuh && (document.fullscreenEnabled || document.webkitFullscreenEnabled));
  const layarPenuh = () => document.fullscreenElement || document.webkitFullscreenElement;
  function gantiLayarPenuh() {
    if (layarPenuh()) return (document.exitFullscreen || document.webkitExitFullscreen).call(document);
    const masuk = () => Promise.resolve(mintaPenuh.call(akar)).catch(() => {});
    // Di HP browser baru mengizinkan setelah jarinya diangkat
    if (navigator.userActivation && !navigator.userActivation.isActive) addEventListener('touchend', masuk, { once: true, capture: true });
    else masuk();
  }

  const ambil = [
    () => baca(KUNCI),
    () => window.bareng.keadaan(),
    () => { const n = namaBaru; namaBaru = ''; return n; },
    // Pilihan suara dari versi lama: 1 = tanpa musik, 2 = senyap
    () => baca(KUNCI_SETELAN) || { 1: '{"musik":0}', 2: '{"musik":0,"efek":0,"alam":0}' }[baca('desaria-suara')] || '',
    () => (bisaPenuh ? (layarPenuh() ? '1' : '0') : ''),
    () => (window.simpanan.bisaPasang() ? '1' : ''),
  ];
  Object.assign(importObject.env, {
    kampung_siap() {
      muat.classList.add('selesai');
      kanvas.focus();
      window.bareng.bukaDariTautan();
    },
    simpan(ptr, len) {
      if (berhenti) return;
      simpananKini = teks(ptr, len);
      tulis(KUNCI, simpananKini);
    },
    simpan_setelan(ptr, len) { const s = teks(ptr, len); tulis(KUNCI_SETELAN, s); bahasa.pasang(s); },
    ganti_layar_penuh: gantiLayarPenuh,
    ambil(jenis, ptr, muatan) {
      const isi = new TextEncoder().encode(ambil[jenis]());
      if (isi.length > muatan) return 0;
      new Uint8Array(wasm_memory.buffer, ptr, isi.length).set(isi);
      return isi.length;
    },
    minta_nama(ptr, len) {
      formNama.nama.value = teks(ptr, len);
      buka(formNama);
      formNama.nama.focus();
    },
    bunyi(ptr, len, nada, keras) { aman(() => window.suara.bunyi(teks(ptr, len), nada, keras)); },
    suasana(air, malam, hujan, musik) { aman(() => window.suara.suasana(air, malam, hujan, musik)); },
    atur_suara(musik, efek, alam) { aman(() => window.suara.atur(musik, efek, alam)); },
    simpanan_buka() { window.simpanan.buka(); },
    pasang_game() { window.simpanan.pasang(); },
    bareng_buka() { window.bareng.buka(); },
    bareng_kabar(ptr, len) { window.bareng.kabar(teks(ptr, len)); },
  });
  formNama.addEventListener('submit', (e) => { e.preventDefault(); namaBaru = formNama.nama.value; tutup(); });
  for (const t of document.querySelectorAll('[data-tutup]')) t.addEventListener('click', tutup);
})();
