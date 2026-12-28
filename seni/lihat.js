// Pratinjau cepat: node seni/lihat.js keluar.png nama...
const { chromium } = require('playwright');
const fs = require('fs');
const semua = { ...require('./bangunan') };
for (const f of ['alam', 'ikon', 'orang']) if (fs.existsSync(`${__dirname}/${f}.js`)) Object.assign(semua, require('./' + f).sprite);
(async () => {
  const [keluar, ...nama] = process.argv.slice(2);
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 1500, height: 900 } });
  const h = fs.readFileSync(__dirname + '/../aset/huruf.ttf').toString('base64');
  await p.setContent(`<style>@font-face{font-family:Averia;src:url(data:font/ttf;base64,${h})}body{margin:10px;background:#7C9444}svg{margin:8px;vertical-align:bottom}</style>` + (nama.length ? nama : Object.keys(semua)).map((x) => semua[x]().svg().isi).join(''));
  await p.evaluate(() => document.fonts.load('12px Averia'));
  await p.screenshot({ path: keluar, fullPage: true }); await b.close();
})();
