// Jembatan antara halaman dan game: simpanan, isian nama, dan main bareng.
// Pasangannya ada di src/web.rs.
(() => {
  const KUNCI = 'desaria-simpanan';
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
  window.desaria = { buka, tutup };

  const gagal = () => { pesan.textContent = 'Game gagal dimuat. Coba muat ulang halaman ini.'; };
  addEventListener('unhandledrejection', gagal);
  addEventListener('error', gagal);
  addEventListener('contextmenu', (e) => { if (e.target === kanvas) e.preventDefault(); });

  // Game tetap jalan walaupun pemutar bunyinya bermasalah
  const aman = (f) => { try { f(); } catch (e) { console.warn('suara:', e); } };
  const ambil = [
    () => { try { return localStorage.getItem(KUNCI) || ''; } catch { return ''; } },
    () => window.bareng.keadaan(),
    () => { const n = namaBaru; namaBaru = ''; return n; },
    () => String(window.suara.pilihan()),
  ];
  Object.assign(importObject.env, {
    kampung_siap() {
      muat.classList.add('selesai');
      kanvas.focus();
      window.bareng.bukaDariTautan();
    },
    // Mode privat di beberapa browser menolak localStorage; game tetap jalan tanpa simpanan
    simpan(ptr, len) { try { localStorage.setItem(KUNCI, teks(ptr, len)); } catch {} },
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
    atur_suara(n) { aman(() => window.suara.atur(n)); },
    bareng_buka() { window.bareng.buka(); },
    bareng_kabar(ptr, len) { window.bareng.kabar(teks(ptr, len)); },
  });
  formNama.addEventListener('submit', (e) => { e.preventDefault(); namaBaru = formNama.nama.value; tutup(); });
  for (const t of document.querySelectorAll('[data-tutup]')) t.addEventListener('click', tutup);
})();
