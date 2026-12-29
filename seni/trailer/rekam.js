// Merekam adegan trailer langsung dari game, bingkai demi bingkai. Jam game diatur dari sini,
// jadi hasilnya selalu mulus walaupun komputernya lambat.
// Pemakaian: node rekam.js <folder rakitan uji> <folder hasil> <adegan...>
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const adegan = require('./adegan');
const [, , RAKITAN, HASIL, ...pilihan] = process.argv;
const JENIS = { html: 'text/html', js: 'text/javascript', wasm: 'application/wasm', svg: 'image/svg+xml' };

// Dijalankan di halaman sebelum game dimuat
function siapkan() {
  let jam = 1.7e12;
  const antre = [];
  Date.now = () => jam;
  window.requestAnimationFrame = (f) => antre.push(f);
  window.cancelAnimationFrame = () => {};
  // Tamu untuk adegan main bareng. Di game bentuk datanya sama, datangnya lewat internet
  window.tamu = null;
  const catatan = [];
  let bingkai = 0, nama = null, tiap = null, laju = 1;
  const langkah = () => { jam += (1000 / 60) * laju; for (const f of antre.splice(0)) f(jam); };
  const kanvas = () => document.querySelector('canvas');
  const R = window.R = {
    langkah,
    get g() { return wasm_exports; },
    mulai(n) { nama = n; bingkai = 0; catatan.length = 0; },
    /** Kecepatan waktu di dalam game. 1 = biasa. */
    laju(n) { laju = n; },
    /** f(t, bingkai) dipanggil sebelum tiap bingkai. t dalam detik video. */
    tiap(f) { tiap = f; },
    async maju(n) {
      for (let i = 0; i < n; i++) {
        tiap?.(bingkai / 60, bingkai);
        langkah();
        if (nama === null) { if (i % 20 === 0) await new Promise((ya) => setTimeout(ya)); continue; }
        const isi = await new Promise((ya) => kanvas().toBlob(ya, 'image/jpeg', 0.96));
        await fetch(`/bingkai/${nama}/${String(bingkai++).padStart(4, '0')}.jpg`, { method: 'POST', body: isi });
      }
    },
    async detik(d) { await R.maju(Math.round(d * 60)); },
    tekan(kode) { kanvas().onkeydown({ code: kode, preventDefault() {}, stopPropagation() {} }); },
    lepas(kode) { kanvas().onkeyup({ code: kode, preventDefault() {}, stopPropagation() {} }); },
    async ketuk(kode) { R.tekan(kode); await R.maju(2); R.lepas(kode); },
    klik(x, y) { const e = { button: 0, clientX: x, clientY: y, target: kanvas(), preventDefault() {}, stopPropagation() {} }; kanvas().onmousemove(e); kanvas().onmousedown(e); },
    angkat(x, y) { kanvas().onmouseup({ button: 0, clientX: x, clientY: y, target: kanvas(), preventDefault() {}, stopPropagation() {} }); },
    catatan,
    halus: (t) => { t = Math.min(1, Math.max(0, t)); return t * t * (3 - 2 * t); },
    antara: (a, b, t) => a + (b - a) * t,
  };
  document.addEventListener('DOMContentLoaded', () => {
    window.suara.bunyi = (n, nada = 1, kuat = 1) => { if (nama !== null) catatan.push([+(bingkai / 60).toFixed(3), n, +nada.toFixed(3), +kuat.toFixed(2)]); };
    const asli = window.bareng.keadaan;
    window.bareng.keadaan = () => (window.tamu ? JSON.stringify({ nyala: true, kode: 'HULU5', orang: window.tamu }) : asli());
    window.bareng.kabar = () => {};
  });
}

(async () => {
  const srv = http.createServer((q, r) => {
    const alamat = q.url.split('?')[0];
    if (q.method === 'POST') {
      const isi = [];
      q.on('data', (d) => isi.push(d)).on('end', () => { fs.writeFileSync(path.join(HASIL, alamat.replace('/bingkai/', '')), Buffer.concat(isi)); r.end(); });
      return;
    }
    const f = path.join(RAKITAN, alamat === '/' ? 'index.html' : alamat);
    if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
    r.writeHead(200, { 'content-type': JENIS[f.split('.').pop()] || 'application/octet-stream' });
    r.end(fs.readFileSync(f));
  }).listen(0);
  const alamat = `http://localhost:${srv.address().port}/`;
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  for (const nama of pilihan) {
    const mulai = Date.now();
    const folder = path.join(HASIL, nama);
    fs.rmSync(folder, { recursive: true, force: true });
    fs.mkdirSync(folder, { recursive: true });
    const p = await b.newPage({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 2 });
    p.on('pageerror', (e) => console.log(nama, 'GALAT', e.message));
    await p.addInitScript(siapkan);
    await p.goto(alamat);
    await p.waitForFunction(() => { R.langkah(); return document.querySelector('#muat.selesai'); }, null, { polling: 30 });
    // Langsung masuk ke kampung: pemain baru, lalu ceritanya dilompati
    await p.evaluate(async () => {
      R.klik(480, 480); await R.maju(3); R.angkat(480, 480); await R.maju(20);
      const atas = (540 - 352 * 1.2) / 2, nama = [(960 - 366 * 1.2) / 2 + 228 * 1.2, atas + 33 * 1.2], k = [480, atas + 313 * 1.2];
      R.klik(...nama); await R.maju(3); R.angkat(...nama);
      document.querySelector('#nama').value = 'Rahma'; document.querySelector('#form-nama .utama').click(); await R.maju(5);
      R.klik(...k); await R.maju(3); R.angkat(...k); await R.maju(10);
      R.g.uji_langkah(28); await R.maju(5);
      R.g.uji_menit(600); R.g.uji_polos(2); await R.maju(30);
    });
    const keadaan = await p.evaluate(() => R.g.uji_keadaan());
    if (keadaan !== 1) console.log(nama, 'belum masuk kampung, keadaan', keadaan);
    await p.evaluate(`(${adegan[nama]})(${JSON.stringify(nama)})`);
    fs.writeFileSync(path.join(HASIL, nama + '.json'), JSON.stringify(await p.evaluate(() => R.catatan)));
    console.log(nama, fs.readdirSync(folder).length, 'bingkai', ((Date.now() - mulai) / 1000).toFixed(0), 'detik');
    await p.close();
  }
  await b.close();
  srv.close();
})().catch((e) => { console.log('GAGAL', e.message); process.exit(1); });
