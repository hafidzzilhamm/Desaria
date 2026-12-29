// Menyunting trailer: menyusun klip dan lukisan menurut susunan.js, menambah tulisan, lalu menyimpan tiap bingkai.
// Pemakaian: node sunting.js <folder klip> <folder bingkai> <bingkai awal> <bingkai akhir> [lompat]
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const { separuh } = require('../orang'), logo = require('../logo'), { lukisan, BATAS } = require('../lukisan');
const susunan = require('./susunan');
const [, , KLIP, HASIL, AWAL, AKHIR, LOMPAT = 1] = process.argv;
const huruf = fs.readFileSync(path.join(__dirname, '..', '..', 'aset', 'huruf.ttf')).toString('base64');

// Orang di jukung, sama seperti yang digambar game
const duduk = (x, y, kanan, lapis, baju, rambut) => `<g transform="translate(${x},${y + 72}) scale(${kanan ? -3.6 : 3.6},3.6)">${separuh(...lapis, baju, rambut)}</g>`;
const ORANG = {
  0: duduk(440, 522, false, [1, 5, 13], '#EDB24A', '#453634'),
  1: duduk(440, 522, true, [0, 5, 9], '#EDB24A', '#453634') + duduk(770, 522, false, [0, 4, 11], '#F7EEDB', '#453634'),
  2: '',
};
const FONT = `<style>@font-face{font-family:Averia;src:url(data:font/ttf;base64,${huruf})}</style>`;
const lapisan = lukisan.map((f, n) => {
  const s = f(), [kepala] = s.match(/^<svg[^>]*>/), bagian = s.slice(kepala.length, -6).split(BATAS);
  bagian[bagian.length - 1] += ORANG[n] || '';
  const besar = n > 2 ? 4 : 2.2; // buku didekati lebih rapat
  return bagian.map((b) => kepala.replace(/width="\d+" height="\d+"/, `width="${1200 * besar}" height="${900 * besar}"`) + (n > 2 ? FONT : '') + b + '</svg>');
});

function halaman({ susunan, lapisan, logo }) {
  const { KETUK, PANJANG, gambar, teks, papan } = susunan;
  const ULIN = '#4A2F24', BERAS = '#F4E6C8', KUNYIT = '#E3A32B';
  const L = 1920, T = 1080, PITA = 132;
  const k = document.querySelector('canvas'), c = k.getContext('2d');
  const jepit = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), halus = (t) => { t = jepit(t); return t * t * (3 - 2 * t); }, antara = (a, b, t) => a + (b - a) * t;
  const lenting = (t) => { t = jepit(t); return 1 + 2.7 * (t - 1) ** 3 + 1.7 * (t - 1) ** 2; };
  const acak = (n) => { const x = Math.sin(n * 127.1 + 3.7) * 43758.5453; return x - Math.floor(x); };
  const lukis = {};
  const muatSvg = async (s) => { const i = new Image(); i.src = URL.createObjectURL(new Blob([s], { type: 'image/svg+xml' })); await i.decode(); const o = new OffscreenCanvas(i.width, i.height); o.getContext('2d').drawImage(i, 0, 0); return o.transferToImageBitmap(); };
  const foto = async (nama, n) => { for (; n >= 0; n--) { const r = await fetch(`/klip/${nama}/${String(n).padStart(4, '0')}.jpg`); if (r.ok) return createImageBitmap(await r.blob()); } throw Error('klip kosong ' + nama); };

  function gambarLukisan(g, t, maju) {
    const [x0, y0, z0, x1, y1, z1] = g.kamera, e = halus(maju) * 0.6 + maju * 0.4;
    const x = antara(x0, x1, e), y = antara(y0, y1, e), z = antara(z0, z1, e), semua = lukis[g.lukisan], n = semua.length;
    semua.forEach((b, i) => {
      // Lapis yang jauh bergerak lebih sedikit
      const d = n === 1 ? 1 : antara(0.45, 1.12, i / (n - 1)), zz = 1.6 * antara(Math.max(1, z0), z, d);
      let px = 600 + (x - 600) * d, py = antara(430, y, d), putar = 0;
      if (n > 1 && i === 2) px += Math.sin(t * 0.9) * 5;
      if (n > 1 && i >= 3 && !(g.lukisan === 0 && i === 3)) { py -= Math.sin(t * 1.7 + i) * 3; putar = Math.sin(t * 1.3 + i) * 0.004; }
      px = jepit(px, L / 2 / zz, 1200 - L / 2 / zz);
      c.save(); c.translate(L / 2, T / 2); c.scale(zz, zz); c.translate(-px, -py); c.translate(600, 520); c.rotate(putar); c.translate(-600, -520);
      c.drawImage(b, 0, 0, 1200, 900); c.restore();
    });
  }
  function hujan(t, a) {
    c.strokeStyle = `rgba(244,230,200,${a})`; c.lineWidth = 2; c.beginPath();
    for (let i = 0; i < 150; i++) { const v = 1100 + acak(i) * 700, y = (acak(i + 500) * 1300 + t * v) % 1300 - 100, x = acak(i + 900) * 2200 - 100 - y * 0.16, p = 26 + acak(i + 70) * 34; c.moveTo(x, y); c.lineTo(x - p * 0.16, y + p); }
    c.stroke();
  }
  function tulis(isi, x, y, besar, a, warna = BERAS) {
    c.globalAlpha = a; c.font = `${besar}px Averia`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.lineJoin = 'round';
    c.strokeStyle = ULIN; c.lineWidth = besar * 0.24; c.strokeText(isi, x, y); c.fillStyle = warna; c.fillText(isi, x, y); c.globalAlpha = 1;
  }
  function kotak(x, y, l, t) { c.fillStyle = ULIN; c.fillRect(x - 6, y - 6, l + 12, t + 18); c.fillStyle = BERAS; c.fillRect(x, y, l, t); c.fillStyle = KUNYIT; c.fillRect(x, y + t - 8, l, 8); }

  window.bingkai = async (n) => {
    const t = n / 60, b = n / Math.round(60 * KETUK);
    const g = gambar.find((s) => b < s.sampai - 1e-6) || gambar.at(-1), lama = (g.sampai - g.dari) * KETUK, tg = t - g.dari * KETUK, maju = tg / lama;
    c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.filter = 'none'; c.fillStyle = '#1D1411'; c.fillRect(0, 0, L, T);
    const main = b >= 28 && b < 76 || b >= 96 && b < 104;
    if (g.klip) {
      const f = await foto(g.klip, Math.round((g.awal + tg) * 60)), z = main ? 1 + 0.045 * (1 - jepit(tg / 0.22)) ** 3 : 1;
      const saring = [];
      if (g.terang) saring.push(`brightness(${g.terang}) contrast(1.12) saturate(1.15)`);
      if (g.penutup) { const d = halus((b - 104.6) / 3); if (d > 0) saring.push(`blur(${(d * 7).toFixed(2)}px)`); }
      if (saring.length) c.filter = saring.join(' ');
      const lebih = g.penutup ? 24 : 0;
      c.drawImage(f, L / 2 * (1 - z) - lebih, T / 2 * (1 - z) - lebih, L * z + lebih * 2, T * z + lebih * 2); c.filter = 'none'; f.close();
    } else gambarLukisan(g, t, maju);
    if (g.redup) { c.fillStyle = `rgba(29,20,17,${g.redup * halus(maju * 3)})`; c.fillRect(0, 0, L, T); }
    if (g.gerimis) hujan(t, 0.3 * (1 - halus((b - 9) / 3)));
    if (g.subuh) { // cahaya subuh yang makin terang
      const a = 1 - halus(maju) * 0.75, r = c.createLinearGradient(0, 0, L * 0.5, T);
      r.addColorStop(0, `rgba(255,205,130,${0.62 * a})`); r.addColorStop(1, `rgba(70,95,110,${0.55 * a})`);
      c.globalCompositeOperation = 'soft-light'; c.fillStyle = r; c.fillRect(0, 0, L, T);
      c.globalCompositeOperation = 'source-over'; c.fillStyle = r; c.globalAlpha = 0.42; c.fillRect(0, 0, L, T); c.globalAlpha = 1;
    }
    // Sudut yang sedikit gelap di bagian film
    if (!main && !g.penutup) { const r = c.createRadialGradient(L / 2, T / 2, 520, L / 2, T / 2, 1150); r.addColorStop(0, 'rgba(29,20,17,0)'); r.addColorStop(1, 'rgba(29,20,17,.55)'); c.fillStyle = r; c.fillRect(0, 0, L, T); }
    // Pergantian halus antar gambar di bagian film
    if (!main && !g.penutup) { const a = Math.max(1 - halus(tg / 0.45), g.sampai === 28 || g.sampai === 96 ? 0 : 1 - halus((lama - tg) / 0.45)); c.fillStyle = `rgba(29,20,17,${b < 1 ? 0 : a})`; c.fillRect(0, 0, L, T); }

    if (g.penutup) {
      const d = halus((b - 104.6) / 3);
      c.fillStyle = `rgba(40,25,18,${0.38 * d})`; c.fillRect(0, 0, L, T);
      const u = (b - 104) * KETUK, z = u < 0.4 ? antara(1.5, 1, 1 - (1 - jepit(u / 0.28)) ** 3) : 1 + (u - 0.4) * 0.004, w = 1120 * z, h = w * 276 / 620;
      c.globalAlpha = jepit(u / 0.1); c.drawImage(lukis.logo, L / 2 - w / 2, 400 - h / 2, w, h); c.globalAlpha = 1;
      const m = (awal) => halus((b - awal) / 1.6);
      tulis('Main gratis di browser, di HP atau PC', L / 2, 720 + 14 * (1 - m(107)), 56, m(107));
      const a = m(108.5); if (a > 0) { c.globalAlpha = a; c.font = '46px Averia'; const isi = 'hafidzzilhamm.github.io/Desaria', l = c.measureText(isi).width + 96; kotak(L / 2 - l / 2, 800, l, 96); c.fillStyle = ULIN; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(isi, L / 2, 844); c.globalAlpha = 1; }
      tulis('Dibuat oleh hafidzzilhamm', L / 2, 990, 34, m(110));
    }
    // Pita hitam atas bawah seperti film, terbuka waktu permainannya mulai
    const pita = PITA * Math.max(1 - halus((b - 28) / 0.9), halus((b - 76) / 1.2) * (1 - halus((b - 96) / 0.6)));
    if (pita > 0) { c.fillStyle = '#1D1411'; c.fillRect(0, 0, L, pita); c.fillRect(0, T - pita, L, pita); }
    for (const s of teks) if (b >= s.dari && b < s.sampai) {
      const a = halus((b - s.dari) / 1.2) * halus((s.sampai - b) / 0.9), besar = s.isi === 'Kenapa?';
      tulis(s.isi, L / 2, (besar ? 540 : 862) + 10 * (1 - halus((b - s.dari) / 1.5)), besar ? 96 : 54, a);
    }
    for (const s of papan) if (b >= s.dari && b < s.sampai) {
      c.font = '46px Averia'; const l = c.measureText(s.isi).width + 72, u = (b - s.dari) * KETUK, x = antara(-l - 40, 64, lenting(u / 0.42) - halus(1 - (s.sampai - b) * KETUK / 0.2));
      kotak(x, 64, l, 88); c.fillStyle = ULIN; c.textAlign = 'left'; c.textBaseline = 'middle'; c.fillText(s.isi, x + 36, 104);
    }
    // Kilatan pendek di dua hentakan besar
    for (const s of [28, 96, 104]) if (b >= s && b < s + 0.7) { c.fillStyle = `rgba(255,244,214,${0.75 * (1 - (b - s) / 0.7) ** 2})`; c.fillRect(0, 0, L, T); }
    const gelap = Math.max(1 - halus(b / 3), halus((b - (PANJANG - 3)) / 2.4));
    if (gelap > 0) { c.fillStyle = `rgba(16,11,9,${gelap})`; c.fillRect(0, 0, L, T); }
    const isi = await new Promise((ya) => k.toBlob(ya, 'image/jpeg', 0.96));
    await fetch(`/hasil/${String(n).padStart(5, '0')}.jpg`, { method: 'POST', body: isi });
  };
  window.siap = (async () => {
    await document.fonts.load('46px Averia');
    for (const [i, l] of lapisan.entries()) lukis[i] = await Promise.all(l.map(muatSvg));
    lukis.logo = await muatSvg(logo.replace('width="620" height="276"', 'width="1860" height="828"'));
  })();
}

(async () => {
  fs.mkdirSync(HASIL, { recursive: true });
  const srv = http.createServer((q, r) => {
    if (q.method === 'POST') { const isi = []; q.on('data', (d) => isi.push(d)).on('end', () => { fs.writeFileSync(path.join(HASIL, path.basename(q.url)), Buffer.concat(isi)); r.end(); }); return; }
    if (q.url === '/') { r.writeHead(200, { 'content-type': 'text/html' }); return r.end(`${FONT}<canvas width="1920" height="1080"></canvas>`); }
    const f = path.join(KLIP, q.url.replace('/klip/', ''));
    if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
    r.writeHead(200, { 'content-type': 'image/jpeg' }); r.end(fs.readFileSync(f));
  }).listen(0);
  const b = await chromium.launch(), p = await b.newPage();
  p.on('pageerror', (e) => console.log('GALAT', e.message));
  await p.goto(`http://localhost:${srv.address().port}/`);
  await p.evaluate(halaman, { susunan, lapisan, logo: logo.permainan() });
  await p.evaluate(() => window.siap);
  await p.evaluate(async ([a, z, l]) => { for (let n = a; n < z; n += l) await window.bingkai(n); }, [+AWAL, +AKHIR, +LOMPAT]);
  await b.close(); srv.close();
})().catch((e) => { console.log('GAGAL', e.message.slice(0, 600)); process.exit(1); });
