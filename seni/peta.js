// Isi kampung: sungai, jalan, titian, dan letak semua benda.
// Dari sini juga dihitung bagian mana yang boleh diinjak.
const { warna, terang, teduh, campur, acak, iso, n, Kanvas } = require('./dasar');
const UKURAN = 32, SEL = 4; // 32x32 petak, tiap petak dibagi 4x4 sel tabrakan
const tepiDekat = (x) => 22 + 0.55 * Math.sin(x * 0.42) + 0.3 * Math.sin(x * 1.1 + 1);
const tepiJauh = (x) => 29.6 + 0.5 * Math.sin(x * 0.3 + 2) + 0.25 * Math.sin(x * 0.9);

const JALAN = [
  { lebar: 1.5, titik: [[-4, 19.6], [1, 20.2], [5, 19.7], [9, 20.1], [13, 19.8], [18, 20.1], [23, 19.7], [27, 20.2], [31, 19.9], [36, 20.3]] },
  { lebar: 1.4, titik: [[14.4, 20], [14.2, 16.5], [14.7, 13], [14.3, 9.8], [14.6, 6], [14.3, 3]] },
  { lebar: 1.4, titik: [[3.5, 9.8], [8, 10.2], [14.3, 9.8], [20, 10.1], [25, 9.7], [29, 10]] },
  { lebar: 1, titik: [[9.1, 17.6], [9, 20]] }, { lebar: 1, titik: [[23.9, 17.6], [24, 20]] },
  { lebar: 1, titik: [[8, 7.8], [8, 10]] }, { lebar: 1.1, titik: [[21, 8.7], [21, 10]] }, { lebar: 1.1, titik: [[18.4, 18], [18.4, 20]] },
];
// Titian kayu di atas air: [x0, y0, x1, y1]
const TITIAN = [[13.9, 20.9, 14.9, 26.2], [12.6, 25.2, 16.6, 26.2], [24.6, 20.9, 25.4, 24]];
const KEBUN = [2.6, 13.2, 5.6, 16.9];
const KANDANG = [2.6, 17.5, 5.6, 19]; // sama dengan KANDANG di src/ternak.rs

// [gambar, x, y, telapak x0,y0,x1,y1 relatif (boleh kosong), tinggi bayangan]
const BENDA = [
  ['rumahAyah', 7.4, 13.4, [0, 0, 4, 3.6], 2.6], ['warung', 17, 14.8, [0, 0, 3, 2.75], 2.3],
  ['rumahKai', 22.6, 13.4, [0, 0, 3, 3.6], 2.5], ['rumahKuning', 6.3, 3.6, [0, 0, 4, 3.6], 2.6],
  ['bubunganTinggi', 17.5, 2.4, [0, 0, 7, 5.4], 4.2],
  ['jukungAyah', 15.6, 23.2, [-0.42, -1.7, 0.42, 1.7]], ['jukungDagang', 13.1, 23.0, [-0.42, -1.7, 0.42, 1.7]], ['jukung', 26.1, 22.9, [-0.42, -1.7, 0.42, 1.7]],
  ['jemuran', 10.8, 6.4, [0, -0.1, 2.6, 0.1], 0.9], ['tempayan', 11.8, 16.4, [-0.3, -0.3, 0.3, 0.3], 0.4], ['tempayan', 11.9, 15.7, [-0.3, -0.3, 0.3, 0.3], 0.4],
  ['tempayan', 26, 16.7, [-0.3, -0.3, 0.3, 0.3], 0.4], ['paraPara', 26.4, 14.4, [0, 0, 1.5, 1], 0.5],
  ['pagarX', 2.6, 13, [0, -0.1, 3, 0.1], 0.3], ['pagarY', 2.4, 13.1, [-0.1, 0, 0.1, 3], 0.3], ['pagarX', 2.4, 17.4, [0, -0.1, 3, 0.1], 0.3],
  ['kandang', 2.75, 17.5, [0, 0, 1, 0.68], 0.9], ['sarang0', 4.25, 17.85, [-0.2, -0.1, 0.2, 0.1]], ['palungan0', 4.68, 17.7, [0, 0, 0.8, 0.3], 0.15],
  ['kandangSamping', 2.6, 17.5, [-0.13, 0, 0.13, 1.5], 0.2], ['kandangDepan', 2.6, 19, [0, -0.13, 3, 0.13], 0.2], ['kandangSamping', 5.6, 17.5, [-0.13, 0, 0.13, 1.5], 0.2],
  ['papanNama', 12.2, 18.4, [0, -0.1, 1.4, 0.1], 0.5],
];
const pohon = (nama, x, y, r = 0.28, t = 1.6) => BENDA.push([nama, x, y, [-r, -r, r, r], t]);
for (const [x, y] of [[3, 21.3], [22.2, 21.4], [28.6, 21.2], [16.2, 13.1], [27.4, 7.4]]) pohon(x % 2 > 1 ? 'kelapa1' : 'kelapa2', x, y, 0.22, 1.2);
for (const [x, y] of [[2.6, 11.7], [3.9, 11.9], [12.7, 5.2], [28.3, 16.6], [28.2, 12.4], [5, 4.6]]) pohon('pisang', x, y, 0.35, 0.9);
for (const [x, y] of [[12.3, 13.2], [20.9, 12.3], [26.3, 4.2]]) pohon('rambutan', x, y, 0.32, 1.9);
for (const [x, y] of [[4.3, 7.4], [16, 5.2], [25.3, 11.9]]) pohon('rindang', x, y, 0.32, 1.9);
for (const [m, x, y] of [[2, 12, 17.3], [3, 7.1, 17.2], [2, 16.4, 17.4], [3, 20.6, 17.2], [1, 21.9, 16.6], [2, 17.4, 8.3], [3, 24.7, 8.2], [1, 10.8, 3.9], [3, 5.8, 7.9], [2, 11.2, 8.4], [1, 6.4, 11.6], [1, 18.5, 11.6], [2, 23.2, 11.5], [1, 29.2, 18.3]]) pohon('semak' + m, x, y, 0.3, 0.4);

// Kebun karet mengelilingi kampung sampai ke luar layar
const luar = (x, y) => x < 1.7 || y < 1.7 || x > 30.3;
{
  const r = acak(77);
  for (let i = -20; i < 52; i++) for (let j = -20; j < 52; j++) {
    const x = i * 1.35 + r() * 0.7, y = j * 1.35 + r() * 0.7, [sx, sy] = iso(x, y);
    if (Math.abs(sx) > 1620 || sy < -60 || sy > 1700) continue;
    const m = 1 + Math.floor(r() * 3), pilih = r();
    if (y > tepiJauh(x) + 0.7) pohon(pilih < 0.45 ? 'karet' + m : pilih < 0.7 ? 'rindang' : pilih < 0.85 ? 'kelapa' + (m > 1 ? 1 : 2) : 'semak' + m, x, y);
    else if (luar(x, y) && y < tepiDekat(x) - 0.6 && !(Math.abs(y - 20) < 1.2 && x > -4 && x < 36)) pohon(pilih < 0.8 ? 'karet' + m : 'semak' + m, x, y);
  }
  for (let x = -8; x < 42; x += 0.75 + r() * 0.9) {
    if (!TITIAN.some((t) => x > t[0] - 0.7 && x < t[2] + 0.7)) BENDA.push(['rumbia' + (1 + Math.floor(r() * 2)), x, tepiDekat(x) + 0.25 + r() * 0.2]);
    BENDA.push(['rumbia' + (1 + Math.floor(r() * 2)), x + 0.3, tepiJauh(x) - 0.1]);
  }
}
for (let i = 0; i < 3; i++) for (let j = 0; j < 6; j++) BENDA.push(['petak', 3.08 + i * 1, 13.6 + j * 0.58]); // diisi tanaman oleh game

// Jendela yang menyala malam hari: [x, y, z, besar]
const LAMPU = [
  [8.05, 15.95, 1.35, 1], [10.7, 15.95, 1.35, 1], [18.3, 17.0, 1.2, 1.7], [23.2, 15.95, 1.35, 1],
  [6.95, 6.15, 1.35, 1], [9.6, 6.15, 1.35, 1], [19.5, 7.2, 1.7, 1.2], [22.3, 7.2, 1.7, 1.2], [23.8, 5.5, 1.5, 0.8],
];

// Sel tabrakan: '.' boleh diinjak, '~' air, '#' terhalang
function sel(x, y) {
  if (TITIAN.some((t) => x > t[0] && x < t[2] && y > t[1] && y < t[3])) return '.';
  if (y > tepiDekat(x) - 0.25 && y < tepiJauh(x)) return '~';
  if (luar(x, y) || y >= tepiJauh(x)) return '#';
  return BENDA.some(([, bx, by, t]) => t && x > bx + t[0] && x < bx + t[2] && y > by + t[1] && y < by + t[3]) ? '#' : '.';
}
const petak = () => Array.from({ length: UKURAN * SEL }, (_, j) => Array.from({ length: UKURAN * SEL }, (_, i) => sel((i + 0.5) / SEL, (j + 0.5) / SEL)).join(''));

// Gambar tanah: satu lukisan utuh, bukan ubin berulang
const LEBAR = 3072, TINGGI = 1536;
function tanah() {
  const r = acak(5), s = [], rumput = warna.daun;
  const T = (p) => p.map((q) => iso(...q).map(n).join(','));
  const mulus = (pts) => { // garis mulus Catmull-Rom
    const q = pts.map((p) => iso(...p)); let d = `M${q[0].map(n)}`;
    for (let i = 0; i < q.length - 1; i++) { const [a, b, c, e] = [q[i - 1] || q[i], q[i], q[i + 1], q[i + 2] || q[i + 1]]; d += `C${n(b[0] + (c[0] - a[0]) / 6)},${n(b[1] + (c[1] - a[1]) / 6)} ${n(c[0] - (e[0] - b[0]) / 6)},${n(c[1] - (e[1] - b[1]) / 6)} ${c.map(n)}`; }
    return d;
  };
  const acakTitik = () => { const sx = r() * LEBAR - LEBAR / 2, sy = r() * TINGGI; return [sx, sy, (sx / 48 + sy / 24) / 2, (sy / 24 - sx / 48) / 2]; };
  s.push(`<rect x="${-LEBAR / 2}" y="0" width="${LEBAR}" height="${TINGGI}" fill="${rumput}"/>`);
  for (let i = 0; i < 260; i++) { // bercak rumput terang dan gelap
    const [x, y] = acakTitik(), R = 25 + r() * 75;
    s.push(`<path d="M${n(x - R)},${n(y)}C${n(x - R)},${n(y - R * 0.5)} ${n(x + R * 0.4)},${n(y - R * 0.6)} ${n(x + R)},${n(y - R * 0.1)}S${n(x + R * 0.3)},${n(y + R * 0.5)} ${n(x - R * 0.2)},${n(y + R * 0.42)}S${n(x - R)},${n(y + R * 0.3)} ${n(x - R)},${n(y)}Z" fill="${i % 3 ? campur(rumput, warna.kunyit, 0.13) : campur(rumput, warna.sungai, 0.16)}"/>`);
  }
  // Jalan tanah
  const jalur = JALAN.map((j) => ({ d: mulus(j.titik), w: j.lebar * 48 }));
  const debu = '#C99F63';
  // Garis dilukis di ruang petak supaya lebarnya ikut miring
  const strokeJalan = (w, tambah, geser = 0) => jalur.forEach((j) => s.push(`<path d="${j.d}" transform="translate(0,${geser})" fill="none" stroke="${w}" stroke-width="${n(j.w * 1.0 + tambah)}" stroke-linecap="round" stroke-linejoin="round"/>`));
  strokeJalan(campur(rumput, warna.ulin, 0.35), 9); strokeJalan(campur(debu, warna.ulin, 0.22), 3); strokeJalan(debu, -5, 2); strokeJalan(terang(debu, 0.3), -34, 3);
  const diJalan = (x, y) => JALAN.some((j) => j.titik.some((b, i) => { if (!i) return false; const a = j.titik[i - 1], dx = b[0] - a[0], dy = b[1] - a[1], t = Math.max(0, Math.min(1, ((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy))); return Math.hypot(x - a[0] - dx * t, y - a[1] - dy * t) < j.lebar * 0.62; }));
  const kebun = (x, y) => x > KEBUN[0] - 0.2 && x < KEBUN[2] + 0.2 && y > KEBUN[1] - 0.2 && y < KEBUN[3] + 0.3;
  // Bedengan
  for (let i = 0; i < 3; i++) {
    const x = KEBUN[0] + 0.05 + i, b = (a, z) => T([[x + a, KEBUN[1] + a, z], [x + 0.85 - a, KEBUN[1] + a, z], [x + 0.85 - a, KEBUN[3] - a, z], [x + a, KEBUN[3] - a, z]]).join('L');
    s.push(`<path d="M${b(0, 0)}Z" fill="#5B3B2A" stroke="${warna.ulin}" stroke-width="1.6" stroke-linejoin="round"/><path d="M${b(0.08, 0.1)}Z" fill="#7D5338" stroke="${warna.ulin}" stroke-width="1" stroke-linejoin="round"/>`);
    for (let y = KEBUN[1] + 0.35; y < KEBUN[3] - 0.2; y += 0.29) s.push(`<path d="M${T([[x + 0.14, y, 0.1], [x + 0.71, y, 0.1]]).join('L')}" stroke="${warna.ulin}" stroke-width="1.4" opacity=".4" stroke-linecap="round"/>`);
  }
  // Lantai kandang: tanah, jerami, dan kubangan itik
  const dalamKandang = (x, y) => x > KANDANG[0] - 0.1 && x < KANDANG[2] + 0.1 && y > KANDANG[1] - 0.1 && y < KANDANG[3] + 0.1;
  {
    const [a, b, c, d] = KANDANG, tepi = []; // tepinya bergelombang
    for (const [x0, y0, x1, y1] of [[a, b, c, b], [c, b, c, d], [c, d, a, d], [a, d, a, b]]) for (let t = 0; t < 1; t += 0.125) tepi.push([x0 + (x1 - x0) * t + r() * 0.12 - 0.06, y0 + (y1 - y0) * t + r() * 0.12 - 0.06]);
    s.push(`<path d="${mulus([...tepi, tepi[0]])}Z" fill="#B58C58" stroke="${campur(rumput, warna.ulin, 0.4)}" stroke-width="2.4"/>`);
    for (let i = 0; i < 90; i++) { const [px, py] = iso(a + 0.15 + r() * (c - a - 0.3), b + 0.1 + r() * (d - b - 0.2)), l = r() * 8 - 4; s.push(`<path d="M${n(px - 4)},${n(py - l / 2)}L${n(px + 4)},${n(py + l / 2)}" stroke="${r() < 0.6 ? '#DDBB72' : '#8E6B47'}" stroke-width="1.6" stroke-linecap="round"/>`); }
    const [kx, ky] = iso(3.15, 18.62);
    s.push(`<ellipse cx="${n(kx)}" cy="${n(ky)}" rx="27" ry="12.5" fill="#7D5A3C"/><ellipse cx="${n(kx)}" cy="${n(ky + 0.8)}" rx="23" ry="10" fill="${campur(warna.sungai, '#A9B07A', 0.3)}"/><path d="M${n(kx - 12)},${n(ky - 2)}q6,-2 12,0M${n(kx + 1)},${n(ky + 4)}q5,-1.6 10,0" fill="none" stroke="${warna.beras}" stroke-width="1.5" stroke-linecap="round" opacity=".6"/>`);
  }
  // Rumput, bunga, kerikil
  for (let i = 0; i < 5200; i++) {
    const [sx, sy, x, y] = acakTitik(); if (y > tepiDekat(x) - 0.35 && y < tepiJauh(x) + 0.3 || kebun(x, y) || dalamKandang(x, y)) continue;
    if (diJalan(x, y)) { if (r() < 0.45) s.push(`<ellipse cx="${n(sx)}" cy="${n(sy)}" rx="${n(1.5 + r() * 2.5)}" ry="1.4" fill="${r() < 0.5 ? '#A87F4E' : '#E4C58C'}"/>`); continue; }
    if (r() < 0.05) { const w = r() < 0.5 ? warna.beras : warna.kunyit; for (let j = 0; j < 3; j++) s.push(`<circle cx="${n(sx + r() * 16)}" cy="${n(sy + r() * 8)}" r="1.9" fill="${w}"/>`); continue; }
    const c = r() < 0.6 ? campur(rumput, warna.sungai, 0.38) : campur(rumput, warna.beras, 0.3);
    s.push(`<path d="M${n(sx - 3)},${n(sy - 4)}L${n(sx - 1)},${n(sy)}M${n(sx)},${n(sy - 6)}V${n(sy)}M${n(sx + 4)},${n(sy - 4)}L${n(sx + 1)},${n(sy)}" stroke="${c}" stroke-width="1.5" stroke-linecap="round"/>`);
  }
  // Sungai: lumpur tepi, air dangkal, air dalam
  const pita = (a, b) => { const p = []; for (let x = -10; x <= 44; x += 0.4) p.push([x, tepiDekat(x) + a]); for (let x = 44; x >= -10; x -= 0.4) p.push([x, tepiJauh(x) - b]); return `M${T(p).join('L')}Z`; };
  s.push(`<path d="${pita(-0.42, -0.35)}" fill="#8E6B47" stroke="${campur(rumput, warna.ulin, 0.5)}" stroke-width="3"/>`);
  s.push(`<path d="${pita(-0.12, 0.05)}" fill="${warna.ulin}"/><path d="${pita(0.02, 0.05)}" fill="${campur(warna.sungai, '#A9B07A', 0.42)}"/>`);
  s.push(`<path d="${pita(0.5, 0.4)}" fill="${campur(warna.sungai, '#A9B07A', 0.2)}"/><path d="${pita(1.3, 1)}" fill="${warna.sungai}"/><path d="${pita(2.9, 2.4)}" fill="${campur(warna.sungai, '#24484A', 0.28)}"/>`);
  // Pantulan langit sore
  for (let i = 0; i < 150; i++) { const x = r() * 52 - 9, y = tepiDekat(x) + 0.9 + r() * 6, p = 0.4 + r() * 1.3; s.push(`<path d="${mulus([[x, y], [x + p / 2, y + 0.05], [x + p, y]])}" fill="none" stroke="${r() < 0.35 ? warna.kunyit : '#8FB0A0'}" stroke-width="${n(1.4 + r() * 1.6)}" stroke-linecap="round" opacity="${n(0.25 + r() * 0.3)}"/>`); }
  // Titian
  const k = new Kanvas();
  for (const [x0, y0, x1, y1] of TITIAN) k.poli([[x0 + 0.3, y0 + 0.5, 0], [x1 + 0.35, y0 + 0.5, 0], [x1 + 0.35, y1 + 0.35, 0], [x0 + 0.3, y1 + 0.35, 0]], '#1F3E40', { garis: null, op: 0.45 });
  for (const [x0, y0, x1, y1] of TITIAN) {
    const datar = x1 - x0 > y1 - y0;
    for (const q of datar ? [x0 + 0.15, (x0 + x1) / 2, x1 - 0.1] : [y0 + 1.6, y0 + 3, y1 - 0.15]) for (const m of datar ? [0, 1] : [0, 1]) { const [px, py] = datar ? [q, m ? y1 : y0] : [m ? x1 : x0, q]; k.garis([[px, py, -0.35], [px, py, 0.02]], warna.ulin, 7); k.garis([[px, py, -0.35], [px, py, 0.02]], '#74503A', 4); }
    k.balok(x0, y0, x1, y1, -0.1, 0, '#A87B50');
    const [a, b] = datar ? [x0, x1] : [y0, y1];
    for (let u = a + 0.2, i = 0; u < b - 0.05; u += 0.2, i++) {
      if (i % 4 === 1) k.poli(datar ? [[u, y0, 0], [u + 0.2, y0, 0], [u + 0.2, y1, 0], [u, y1, 0]] : [[x0, u, 0], [x1, u, 0], [x1, u + 0.2, 0], [x0, u + 0.2, 0]], '#A9794C', { garis: null });
      k.garis(datar ? [[u, y0, 0], [u, y1, 0]] : [[x0, u, 0], [x1, u, 0]], warna.ulin, 1.1, 0.6);
    }
  }
  s.push(k.isi.join(''));
  // Bayangan jatuh ke kanan layar
  const bayang = [];
  for (const [, x, y, t, h] of BENDA) {
    if (!t || !h) continue;
    const g = h * 0.42, [a, b, c, d] = [x + t[0], y + t[1], x + t[2], y + t[3]];
    if (t[2] - t[0] < 0.9 && t[3] - t[1] < 0.9) { const [sx, sy] = iso(x + g * 0.4, y - g * 0.4); bayang.push(`<ellipse cx="${n(sx)}" cy="${n(sy)}" rx="${n(12 + h * 20)}" ry="${n(5 + h * 7)}"/>`); }
    else bayang.push(`<path d="M${T([[a, b], [a + g, b - g], [c + g, b - g], [c + g, d - g], [c, d], [a, d]]).join('L')}Z"/>`);
  }
  s.push(`<g fill="#2F4F4E" opacity=".34">${bayang.join('')}</g>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${LEBAR}" height="${TINGGI}" viewBox="${-LEBAR / 2} 0 ${LEBAR} ${TINGGI}">${s.join('')}</svg>`;
}
const dalam = (x, y) => !luar(x, y) && y < tepiJauh(x);
module.exports = { dalam, UKURAN, SEL, LEBAR, TINGGI, BENDA, LAMPU, petak, tanah };
