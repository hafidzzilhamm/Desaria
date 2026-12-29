// Halaman studi kasus: ganti bahasa, menyusun rumah, tiga gambar main bareng, dan demo memancing.
const el = (id) => document.getElementById(id);
const inggris = () => document.documentElement.lang === 'en';
const kata = (id, en) => (inggris() ? en : id);

// ---- Bahasa ----
{
  const pasang = (en) => {
    document.documentElement.lang = en ? 'en' : 'id';
    document.title = kata('Studi kasus DESARIA', 'DESARIA case study');
  };
  pasang(new URLSearchParams(location.search).has('en'));
  el('bahasa').addEventListener('click', () => {
    pasang(!inggris());
    history.replaceState(null, '', location.pathname + (inggris() ? '?en' : '') + location.hash);
  });
}

// ---- Rumah disusun satu bentuk demi satu bentuk ----
fetch('rumah.svg').then((r) => r.text()).then((isi) => {
  const svg = new DOMParser().parseFromString(isi, 'image/svg+xml').documentElement;
  const bentuk = [...svg.querySelectorAll('path, circle, ellipse, rect')];
  svg.id = 'rumah';
  svg.setAttribute('role', 'img');
  svg.setAttribute('aria-label', 'Rumah Abah');
  el('tempat-rumah').replaceChildren(svg);
  const geser = el('geser');
  geser.max = geser.value = el('banyak').textContent = bentuk.length;
  const atur = () => {
    el('ke').textContent = geser.value;
    bentuk.forEach((b, i) => { b.style.display = i < geser.value ? '' : 'none'; });
  };
  geser.addEventListener('input', atur);
  atur();
}).catch(() => { el('geser').disabled = true; });

// ---- Tiga langkah main bareng ----
{
  const orang = (nama, x, y) => `<image href="${nama}.svg" x="${x - 26}" y="${y - 42}" width="52" height="84"/>`;
  const garis = (x1, y1, x2, y2, putus) => `<path d="M${x1},${y1}L${x2},${y2}" stroke="${putus ? '#B5532F' : '#3F7470'}" stroke-width="${putus ? 3 : 5}" ${putus ? 'stroke-dasharray="7 7"' : ''} fill="none"/>`;
  const papan = (x, y, l, t, isi, c = '#F4E6C8') => `<rect x="${x - l / 2}" y="${y - t / 2}" width="${l}" height="${t}" fill="${c}" stroke="#4A2F24" stroke-width="3"/><text x="${x}" y="${y + 5}">${isi}</text>`;
  const LANGKAH = [
    ['Buka kampung, dapat kode', 'Open the village, get a code',
      'Tuan rumah mendaftar ke PeerJS, layanan umum yang tugasnya cuma mempertemukan orang.', 'The host registers with PeerJS, a public service that only introduces people to each other.',
      garis(90, 130, 90, 45, true) + papan(90, 38, 96, 34, 'PeerJS') + orang('tuan', 90, 160) + papan(210, 160, 104, 40, 'HULU5', '#E3A32B')],
    ['Teman memasukkan kodenya', 'A friend enters the code',
      'PeerJS mencarikan pemilik kode itu dan menukar alamat keduanya.', 'PeerJS finds the owner of that code and swaps their addresses.',
      garis(90, 130, 150, 45, true) + garis(230, 130, 170, 45, true) + papan(160, 38, 96, 34, 'PeerJS') + orang('tuan', 90, 160) + orang('tamu1', 230, 160)],
    ['Tersambung langsung', 'Connected directly',
      'Sejak itu kabarnya lewat tuan rumah, yang meneruskannya ke semua tamu. Paling banyak delapan orang.', 'From then on, updates go through the host, who passes them on to every guest. Up to eight people.',
      garis(160, 60, 60, 160) + garis(160, 60, 160, 160) + garis(160, 60, 260, 160) + orang('tuan', 160, 55) + orang('tamu1', 55, 155) + orang('tamu2', 160, 165) + orang('tamu3', 265, 155)],
  ];
  el('langkah').innerHTML = LANGKAH.map(([a, b, c, d, isi]) => `<figure><svg viewBox="0 0 320 215" aria-hidden="true">${isi}</svg><figcaption><h3><span lang="id">${a}</span><span lang="en">${b}</span></h3><p style="margin-top:6px"><span lang="id">${c}</span><span lang="en">${d}</span></p></figcaption></figure>`).join('');
}

// ---- Demo memancing, aturannya dari src/mancing.rs ----
{
  const KUAT = 0.7; // haruan
  const ATURAN = {
    3: { jari: 35, pas: 0.13, lumayan: 0.28, cepat: 0.5, nyawa: 3, muncul: 1.25 - KUAT * 0.3, jeda: 0.85 - KUAT * 0.27, banyak: 4 + Math.round(KUAT * 5), hijau: false },
    4: { jari: 50, pas: 0.2, lumayan: 0.4, cepat: 0.6, nyawa: 4, muncul: 1.4 - KUAT * 0.25, jeda: 1 - KUAT * 0.2, banyak: 4 + Math.round(KUAT * 4), hijau: true },
  };
  const NILAI = { pas: ['Pas!', 'Perfect!', '#A3D14F'], lumayan: ['Lumayan', 'Good', '#F4E6C8'], meleset: ['Meleset', 'Missed', '#E27A55'] };
  const panggung = el('panggung'), mulai = el('mulai'), hasil = el('hasil');
  let aturan = ATURAN[4], bulatan = [], nyawa = 0, awal = 0, jalan = 0, akhir = null;

  const tulisNyawa = () => { el('nyawa').innerHTML = Array.from({ length: aturan.nyawa }, (_, i) => `<i class="${i < nyawa ? '' : 'hilang'}"></i>`).join(''); };
  const giliran = () => bulatan.find((b) => !b.nilai);
  const buat = (nama, kelas) => Object.assign(document.createElement(nama), { className: kelas });

  function susun() {
    const kotak = [4];
    let saat = aturan.muncul + 0.15;
    bulatan = Array.from({ length: aturan.banyak }, (_, i) => {
      if (i) {
        // Tidak mengulang dua petak terakhir supaya bulatannya tidak bertumpuk
        const pilihan = [...Array(9).keys()].filter((k) => !kotak.slice(-2).includes(k));
        kotak.push(pilihan[Math.floor(Math.random() * pilihan.length)]);
        saat += aturan.jeda * (Math.random() < 0.25 ? 1.5 : 1);
      }
      return { x: (kotak[i] % 3) - 1, y: Math.floor(kotak[i] / 3) - 1, saat, nilai: null };
    });
  }
  function bersihkan() {
    cancelAnimationFrame(jalan);
    panggung.querySelectorAll('.bulat, .cincin, .nilai').forEach((e) => e.remove());
  }
  function tampilkan(b, i) {
    const l = panggung.clientWidth, t = panggung.clientHeight, r = aturan.jari * Math.min(1, Math.max(0.8, l / 560));
    const letak = { left: `${l / 2 + b.x * (l / 2 - r - 12)}px`, top: `${t / 2 + b.y * (t / 2 - r - 12)}px` };
    b.r = r;
    b.tombol = Object.assign(buat('button', 'bulat'), { type: 'button', textContent: i + 1 });
    b.cincin = buat('div', 'cincin');
    Object.assign(b.tombol.style, letak, { width: `${r * 2}px`, height: `${r * 2}px`, zIndex: 50 - i });
    Object.assign(b.cincin.style, letak, { zIndex: 60 });
    b.tombol.addEventListener('pointerdown', (e) => { e.preventDefault(); ketuk(b); });
    b.tombol.addEventListener('keydown', (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); if (!e.repeat) ketuk(giliran()); } });
    panggung.append(b.tombol, b.cincin);
  }
  function nilai(b, n) {
    b.nilai = n;
    const [a, c, warna] = NILAI[n], tanda = buat('div', 'nilai papan');
    tanda.textContent = kata(a, c);
    Object.assign(tanda.style, { left: b.tombol.style.left, top: b.tombol.style.top, background: warna, zIndex: 70 });
    b.tombol.remove(); b.cincin.remove();
    panggung.append(tanda);
    setTimeout(() => tanda.remove(), 450);
    if (n === 'meleset') { nyawa--; tulisNyawa(); }
    if (!nyawa || !giliran()) akhir = performance.now() + 450;
  }
  function ketuk(b) {
    if (!b || b !== giliran() || akhir) return;
    const j = Math.abs((performance.now() - awal) / 1000 - b.saat);
    if (j <= aturan.pas) nilai(b, 'pas');
    else if (j <= aturan.lumayan) nilai(b, 'lumayan');
    else if (j <= aturan.cepat) nilai(b, 'meleset'); // yang lebih awal lagi diabaikan
  }
  function maju() {
    const kini = performance.now(), umur = (kini - awal) / 1000;
    if (akhir) { if (kini > akhir) return selesai(); jalan = requestAnimationFrame(maju); return; }
    const g = giliran();
    bulatan.forEach((b, i) => {
      if (b.nilai || umur < b.saat - aturan.muncul) return;
      if (!b.tombol) tampilkan(b, i);
      const besar = b.r * 2 * (1 + 1.6 * Math.max(0, (b.saat - umur) / aturan.muncul));
      const saatnya = aturan.hijau && b === g && Math.abs(umur - b.saat) <= aturan.pas;
      b.cincin.style.width = b.cincin.style.height = `${besar}px`;
      b.cincin.style.borderColor = saatnya ? '#A3D14F' : '';
      b.tombol.classList.toggle('giliran', b === g);
      b.tombol.classList.toggle('kini', saatnya);
      if (b === g && document.activeElement !== b.tombol) b.tombol.focus({ preventScroll: true });
    });
    if (g && umur - g.saat > aturan.lumayan) nilai(g, 'meleset');
    jalan = requestAnimationFrame(maju);
  }
  function selesai() {
    const pas = bulatan.filter((b) => b.nilai === 'pas').length;
    bersihkan();
    hasil.textContent = nyawa
      ? kata(`Dapat haruan! ${pas} dari ${bulatan.length} ketukan pas`, `You caught a haruan! ${pas} of ${bulatan.length} taps were perfect`)
      : kata('Ikannya lepas', 'It got away');
    mulai.hidden = false;
    el('tarik').focus({ preventScroll: true });
  }
  function siap() { bersihkan(); nyawa = aturan.nyawa; tulisNyawa(); hasil.textContent = ''; mulai.hidden = false; }

  el('tarik').addEventListener('click', () => {
    siap(); susun(); mulai.hidden = true; akhir = null; awal = performance.now();
    jalan = requestAnimationFrame(maju);
  });
  el('versi').addEventListener('click', (e) => {
    const t = e.target.closest('[data-v]');
    if (!t) return;
    for (const b of el('versi').children) b.setAttribute('aria-pressed', b === t);
    aturan = ATURAN[t.dataset.v];
    siap();
  });
  siap();
}
