// Merakit semua gambar ke folder aset/ dan seni/logo/. Jalankan: node seni/bangun.js
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const akar = path.join(__dirname, '..'), aset = path.join(akar, 'aset');
const peta = require('./peta'), orang = require('./orang'), logo = require('./logo'), { LEBAR, TINGGI, lukisan } = require('./lukisan');
const sprite = { ...require('./bangunan'), ...require('./alam').sprite, ...require('./ikon').sprite, ...require('./ternak').sprite, ...require('./masakan').sprite };
const huruf = fs.readFileSync(path.join(aset, 'huruf.ttf')).toString('base64');

(async () => {
  const b = await chromium.launch();
  async function foto(isi, w, h, skala, berkas, klip) {
    const p = await b.newPage({ viewport: { width: Math.ceil(w), height: Math.ceil(h) }, deviceScaleFactor: skala });
    await p.setContent(`<style>@font-face{font-family:Averia;src:url(data:font/ttf;base64,${huruf})}body{margin:0;background:none}svg{display:block;position:absolute}</style>${isi}`);
    await p.evaluate(() => document.fonts.load('12px Averia'));
    for (const [k, nama] of klip || [[null, berkas]]) await p.screenshot({ path: nama, omitBackground: true, clip: k || { x: 0, y: 0, width: w, height: h } });
    await p.close();
  }
  // Atlas: susun dari yang paling tinggi, baris demi baris. Skala 2x.
  const L = 1200, S = 2, semua = Object.entries(sprite).map(([nama, f]) => ({ nama, ...f().svg() })).sort((a, c) => c.h - a.h);
  let x = 2, y = 2, baris = 0, isi = '', teks = '';
  for (const s of semua) {
    if (x + s.w + 2 > L) { x = 2; y += baris + 3; baris = 0; }
    isi += `<div style="position:absolute;left:${x}px;top:${y}px">${s.isi}</div>`;
    teks += `${s.nama} ${x * S} ${y * S} ${s.w * S} ${s.h * S} ${Math.round(s.ax * S)} ${Math.round(s.ay * S)}\n`;
    x += s.w + 3; baris = Math.max(baris, s.h);
  }
  y += baris + 2;
  await foto(isi, L, y, S, path.join(aset, 'benda.png'));
  fs.writeFileSync(path.join(aset, 'benda.txt'), teks);

  const o = orang.lembar();
  await foto(o.isi, o.w, o.h, 3, path.join(aset, 'orang.png'));
  await foto(logo.permainan(), 620, 276, 2, path.join(aset, 'logo.png'));

  // Tanah dibagi 4 supaya muat di batas tekstur HP
  const W = peta.LEBAR / 2, H = peta.TINGGI / 2;
  await foto(peta.tanah(), peta.LEBAR, peta.TINGGI, 1.5, null, [0, 1, 2, 3].map((i) => [{ x: (i % 2) * W, y: (i >> 1) * H, width: W, height: H }, path.join(aset, `tanah${i}.png`)]));

  // Ikan ukuran besar untuk papan tangkapan, urutannya sama dengan IKAN di src/barang.rs
  const jenis = ['seluang', 'sapat', 'papuyu', 'haruan', 'baung', 'patin', 'sandal', 'kain', 'plastik', 'botol', 'sampah', 'tapah'];
  const ikan = jenis.map((nama, i) => `<div style="position:absolute;left:${(i % 4) * 56}px;top:${(i >> 2) * 40}px">${sprite[nama]().svg().isi}</div>`).join('');
  await foto(ikan, 224, 120, 8, path.join(aset, 'ikan.png'));

  // Peta kecil: bagian kampung yang ada isinya, tanpa pohon dalam kampung supaya jalannya kelihatan.
  // Ukurannya sama dengan WILAYAH di src/tampilan.rs
  const W2 = { x: -1120, y: 120, w: 2240, h: 1280 };
  const isiPeta = peta.BENDA.filter(([nama, x, y]) => sprite[nama] && !(/karet|rindang|kelapa|semak|rambutan|pisang|rumbia/.test(nama) && peta.dalam(x, y)))
    .sort((a, c) => a[1] + a[2] - c[1] - c[2]).map(([nama, x, y]) => {
      const g = sprite[nama]().svg(), [sx, sy] = [(x - y) * 48 + peta.LEBAR / 2, (x + y) * 24];
      return `<div style="position:absolute;left:${sx - g.ax}px;top:${sy - g.ay}px">${g.isi}</div>`;
    }).join('');
  await foto(peta.tanah() + isiPeta, peta.LEBAR, peta.TINGGI, 0.5, null, [[{ x: W2.x + peta.LEBAR / 2, y: W2.y, width: W2.w, height: W2.h }, path.join(aset, 'peta.png')]]);

  // Lukisan cerita
  for (const [i, f] of lukisan.entries()) await foto(f(), LEBAR, TINGGI, 0.8, path.join(aset, `lukisan${i}.png`));

  const urut = peta.BENDA.map(([nama, px, py, t]) => { const q = t || [0, 0, 0, 0]; return [nama, px, py, ...q]; });
  fs.writeFileSync(path.join(aset, 'letak.txt'), urut.map((u) => u.map((v) => (typeof v === 'number' ? +v.toFixed(2) : v)).join(' ')).join('\n') + '\n');
  fs.writeFileSync(path.join(aset, 'lampu.txt'), peta.LAMPU.map((v) => v.join(' ')).join('\n') + '\n');
  fs.writeFileSync(path.join(aset, 'pijakan.txt'), peta.petak().join('\n') + '\n');

  const dl = path.join(__dirname, 'logo');
  fs.writeFileSync(path.join(dl, 'logo.svg'), logo.utama());
  fs.writeFileSync(path.join(dl, 'logo-hitam.svg'), logo.satuWarna());
  fs.writeFileSync(path.join(dl, 'logo-putih.svg'), logo.satuWarna('#FFFFFF'));
  fs.writeFileSync(path.join(dl, 'logo-permainan.svg'), logo.permainan());
  fs.writeFileSync(path.join(dl, 'ikon.svg'), logo.ikon());
  await foto(logo.ikon(), 256, 256, 1, path.join(dl, 'ikon.png'));
  await foto(logo.ikon(), 256, 256, 2, path.join(dl, 'ikon-besar.png'));
  await foto(logo.ikonAman(), 256, 256, 2, path.join(dl, 'ikon-aman.png'));
  await b.close();
  // Kurangi jumlah warna supaya unduhan ringan di HP (butuh Python + Pillow)
  execFileSync('python3', [path.join(__dirname, 'kecilkan.py'), aset], { stdio: 'inherit' });
  console.log('atlas', L * S, 'x', y * S, '- benda', urut.length);
})();
