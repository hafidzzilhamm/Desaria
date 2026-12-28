// Bangunan kampung. Muka rumah selalu menghadap sungai (sisi +y).
const { warna, terang, teduh, campur, iso, Kanvas } = require('./dasar');
const kayu = '#9A6B45', kayuTua = '#74503A', sirap = '#8A5138', sirapTua = '#6B4A3E';

function kolong(k, x0, y0, x1, y1, z) {
  k.poli([[x0, y0, z], [x1, y0, z], [x1, y0, 0], [x1, y1, 0], [x0, y1, 0], [x0, y1, z]], '#2F4F4E', { garis: null, op: 0.45 });
  const tiang = (x, y) => {
    k.poli([[x - 0.07, y, 0], [x + 0.07, y, 0], [x + 0.07, y, z], [x - 0.07, y, z]], terang(kayuTua, 0.15), { tebal: 1.2 });
    k.poli([[x + 0.07, y, 0], [x + 0.07, y - 0.12, 0], [x + 0.07, y - 0.12, z], [x + 0.07, y, z]], teduh(kayuTua), { tebal: 1.2 });
  };
  const nx = Math.round(x1 - x0), ny = Math.round(y1 - y0);
  for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) {
    if (i === nx || j === ny) tiang(x0 + 0.1 + ((x1 - x0 - 0.2) * i) / nx, y0 + 0.1 + ((y1 - y0 - 0.2) * j) / ny);
  }
}
function lantai(k, x0, y0, x1, y1, z, c = kayu) {
  k.balok(x0, y0, x1, y1, z - 0.12, z, c);
  for (let x = x0 + 0.25; x < x1 - 0.05; x += 0.25) k.garis([[x, y0, z], [x, y1, z]], warna.ulin, 0.8, 0.35);
}
// Lubang di sisi depan (y tetap) dan samping (x tetap)
const depan = (k, x0, x1, y, z0, z1, c, o) => k.poli([[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], c, o);
const samping = (k, x, y0, y1, z0, z1, c, o) => k.poli([[x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]], c, o);

function jendela(k, x, y, z, daun, w = 0.5, h = 0.55) {
  depan(k, x, x + w, y, z, z + h, '#33403C');
  depan(k, x + 0.06, x + w - 0.06, y, z + 0.06, z + h * 0.55, warna.kunyit, { garis: null, op: 0.55 });
  for (const [a, b] of [[x, x - 0.16], [x + w, x + w + 0.16]]) k.poli([[a, y, z], [b, y + 0.17, z], [b, y + 0.17, z + h], [a, y, z + h]], terang(daun, 0.1));
}
function jendelaSamping(k, x, y, z, w = 0.5, h = 0.55) {
  samping(k, x, y, y + w, z, z + h, '#2B3A38');
  for (let i = 1; i < 5; i++) k.garis([[x, y + (w * i) / 5, z], [x, y + (w * i) / 5, z + h]], campur(kayuTua, '#ffffff', 0.15), 1.2);
}
function pintu(k, x, y, z, c, w = 0.6, h = 1.05) {
  depan(k, x - 0.06, x + w + 0.06, y, z, z + h + 0.07, terang(warna.beras, 0));
  depan(k, x, x + w / 2, y, z, z + h, terang(c, 0.1));
  depan(k, x + w / 2, x + w, y, z, z + h, '#33403C');
  k.garis([[x + w / 4, y, z + 0.15], [x + w / 4, y, z + h - 0.15]], warna.ulin, 0.9, 0.5);
}
function pagarTeras(k, x0, y0, x1, y1, z, celah) {
  const t = 0.38, c = campur(kayu, warna.beras, 0.7);
  const ruas = (a, b) => {
    const p = Math.hypot(b[0] - a[0], b[1] - a[1]), m = Math.max(1, Math.round(p / 0.17));
    for (let i = 0; i <= m; i++) { const q = [a[0] + ((b[0] - a[0]) * i) / m, a[1] + ((b[1] - a[1]) * i) / m]; k.garis([[...q, z], [...q, z + t]], c, 1.7); }
    k.garis([[...a, z + t], [...b, z + t]], warna.ulin, 4.6); k.garis([[...a, z + t], [...b, z + t]], c, 2.4);
  };
  ruas([x1, y0], [x1, y1]);
  if (celah) { ruas([x0, y1], [celah[0], y1]); ruas([celah[1], y1], [x1, y1]); } else ruas([x0, y1], [x1, y1]);
}
function tangga(k, x0, x1, y, z) {
  const m = Math.round(z / 0.16);
  for (let i = m - 1; i >= 0; i--) {
    const y0 = y + ((m - 1 - i) * 0.19), h = (z * (i + 0.55)) / m;
    k.balok(x0, y0, x1, y0 + 0.17, h - 0.07, h, kayu);
  }
  k.garis([[x1, y, z], [x1, y + m * 0.19, 0]], warna.ulin, 3.4);
}
// Atap pelana melintang: bubungan sejajar muka rumah
function atapMelintang(k, x0, x1, y0, y1, z, puncak, c, o = {}) {
  const ox = o.ox ?? 0.25, oy = o.oy ?? 0.3, ym = (y0 + y1) / 2 + (o.geser || 0);
  const turun = (oy * (puncak - z)) / (y1 - ym);
  const a = [x0 - ox, y1 + oy, z - turun], b = [x1 + ox, y1 + oy, z - turun];
  k.poli([[x1 + ox, y0 - oy, z - turun], [x1 + ox, ym, puncak], [x0 - ox, ym, puncak], [x0 - ox, y0 - oy, z - turun]], teduh(c, 0.4));
  k.poli([[x1, y0, z], [x1, y1, z], [x1, ym, puncak - 0.08]], teduh(o.tampuk || kayu, 0.32));
  for (let i = 1; i < 8; i++) {
    const y = y0 + ((y1 - y0) * i) / 8, t = y < ym ? (y - y0) / (ym - y0) : (y1 - y) / (y1 - ym);
    k.garis([[x1, y, z], [x1, y, z + (puncak - z - 0.1) * t]], warna.ulin, 0.8, 0.4);
  }
  if (o.ukir) { // lubang angin di tampuk
    const zz = z + (puncak - z) * 0.35;
    k.poli([[x1, ym - 0.2, zz], [x1, ym, zz - 0.28], [x1, ym + 0.2, zz], [x1, ym, zz + 0.4]], warna.kunyit, { tebal: 1.2 });
  }
  k.sirap(a, b, [x1 + ox, ym, puncak], [x0 - ox, ym, puncak], terang(c, 0.12), o.baris || 6);
  // Papan lis di tepi tampuk, ujungnya bersilang di puncak
  const l = campur(kayu, warna.beras, o.lis ?? 0.3), e = 0.22 * (o.silang ?? 1), r = (puncak - z) / (y1 - ym);
  for (const s of [-1, 1]) {
    const bawah = s < 0 ? [x1 + ox, y0 - oy, z - turun] : [x1 + ox, y1 + oy, z - turun];
    const atas = [x1 + ox, ym - s * e * 0.7, puncak + e * Math.min(r, 1.8)];
    k.garis([bawah, [x1 + ox, ym, puncak], atas], warna.ulin, 5.6); k.garis([bawah, [x1 + ox, ym, puncak], atas], l, 2.8);
  }
  k.garis([[x0 - ox, ym, puncak], [x1 + ox, ym, puncak]], warna.ulin, 4);
  k.garis([[x0 - ox, ym, puncak], [x1 + ox, ym, puncak]], terang(c, 0.35), 1.8);
}
function tiangTeras(k, xs, y, z0, z1, c = kayu) {
  for (const x of xs) { k.garis([[x, y, z0], [x, y, z1]], warna.ulin, 6); k.garis([[x, y, z0], [x, y, z1]], terang(c, 0.2), 3.2); }
}

// Rumah panggung biasa. Ukuran l x d petak, termasuk teras 1 petak di depan.
function rumah({ l, d, cat, daun, atap, puncak = 3.1, tambal, emper, pot, lis }) {
  const k = new Kanvas(), z = 0.62, t = 1.95, yb = d - 1.45, yt = d - 0.45;
  kolong(k, 0, 0, l, yt, z);
  lantai(k, 0, 0, l, yt, z);
  k.dinding(0, 0, l, yb, z, t, cat);
  jendelaSamping(k, l, yb * 0.18, 1.12); if (yb > 2) jendelaSamping(k, l, yb * 0.62, 1.12);
  const p = l * 0.42;
  pintu(k, p, yb, z, daun);
  jendela(k, 0.4, yb, 1.1, daun); if (l - p > 1.9) jendela(k, l - 0.95, yb, 1.1, daun);
  // Bangku dan tempayan di teras
  k.balok(l - 1.05, yb + 0.1, l - 0.2, yb + 0.35, z + 0.2, z + 0.28, kayuTua);
  pagarTeras(k, 0.05, yb, l - 0.05, yt - 0.05, z, [p - 0.1, p + 0.7]);
  tangga(k, p - 0.05, p + 0.65, yt, z);
  if (pot) for (const x of [0.35, 0.8, l - 0.3]) { // pot bunga di tepi teras
    const [a, b] = iso(x, yt - 0.18, z);
    k.mentah(`<path d="M${a - 6},${b - 9}h12l-2,10h-8z" fill="${warna.bata}" stroke="${warna.ulin}" stroke-width="1.3"/><circle cx="${a - 4}" cy="${b - 13}" r="5" fill="${warna.daun}" stroke="${warna.ulin}" stroke-width="1.2"/><circle cx="${a + 4}" cy="${b - 14}" r="5.4" fill="${terang(warna.daun)}" stroke="${warna.ulin}" stroke-width="1.2"/><circle cx="${a}" cy="${b - 18}" r="2.4" fill="${warna.kunyit}"/><circle cx="${a + 5}" cy="${b - 12}" r="2" fill="${warna.beras}"/>`);
  }
  if (emper) tiangTeras(k, [0.08, l - 0.08], yt - 0.06, z, 1.95);
  if (emper) k.sirap([-0.25, yt + 0.1, 1.9], [l + 0.25, yt + 0.1, 1.9], [l + 0.25, yb - 0.02, 2.12], [-0.25, yb - 0.02, 2.12], terang(atap, 0.22), 3);
  atapMelintang(k, 0, l, 0, yb, t, puncak, atap, { oy: 0.22, ...(lis ? { lis: 0.75, ukir: true, silang: 1.7 } : {}) });
  if (lis) for (let x = -0.15; x < l + 0.15; x += 0.2) k.poli([[x - 0.1, yt + 0.1, 1.9], [x + 0.1, yt + 0.1, 1.9], [x, yt + 0.1, 1.78]], warna.kunyit, { tebal: 1 });
  if (tambal) for (const [x, u, w] of [[0.7, 0.35, 0.5], [2.3, 0.62, 0.42]]) { // seng tambalan, rumah lama
    const f = (xx, v) => [xx, yb - (yb / 2) * v, t + (puncak - t) * v];
    k.poli([f(x, u), f(x + w, u), f(x + w, u + 0.24), f(x, u + 0.24)], '#A9A48C', { tebal: 1.2 });
    for (let i = 1; i < 4; i++) k.garis([f(x + (w * i) / 4, u), f(x + (w * i) / 4, u + 0.24)], warna.ulin, 0.8, 0.5);
  }
  return k;
}

// Rumah Bubungan Tinggi milik Haji Darman: 7 x 6 petak
function bubunganTinggi() {
  const k = new Kanvas(), z = 0.95, t = 2.35, c = '#A8713F', at = '#7B4636', ac = warna.kunyit;
  const x0 = 1.3, x1 = 5.7, yb = 3.7, ys = 4.7, yt = 5.35;
  const lis = (a, b) => { k.garis([a, b], warna.ulin, 6); k.garis([a, b], ac, 3); };
  // Anjung kiri
  kolong(k, 0, 1.0, x0, 3.1, z); lantai(k, 0, 1.0, x0, 3.1, z);
  k.dinding(0, 1.0, x0, 3.1, z, 2.0, c); jendela(k, 0.35, 3.1, 1.3, warna.daun, 0.45, 0.5);
  k.poli([[-0.25, 3.35, 1.85], [x0, 3.35, 2.45], [x0, 0.8, 2.45], [-0.25, 0.8, 1.85]], terang(at, 0.35));
  for (let y = 1.2; y < 3.3; y += 0.4) k.garis([[-0.25, y, 1.85], [x0, y, 2.45]], warna.ulin, 0.9, 0.45);
  lis([-0.25, 3.35, 1.85], [x0, 3.35, 2.45]);
  // Badan rumah dan palatar
  kolong(k, x0, 0, x1, yt, z); lantai(k, x0, 0, x1, yt, z);
  k.dinding(x0, 0, x1, yb, z, t, c);
  // Anjung kanan
  kolong(k, x1, 1.0, 7, 3.1, z); lantai(k, x1, 1.0, 7, 3.1, z);
  k.dinding(x1, 1.0, 7, 3.1, z, 1.95, c); jendela(k, 6.1, 3.1, 1.25, warna.daun, 0.45, 0.5);
  jendelaSamping(k, 7, 1.35, 1.2, 0.5, 0.5); jendelaSamping(k, 7, 2.25, 1.2, 0.5, 0.5);
  k.poli([[x1, 3.1, 1.95], [7, 3.1, 1.95], [x1, 3.1, 2.5]], terang(c, 0.1));
  k.sirap([7.28, 3.35, 1.8], [7.28, 0.8, 1.8], [x1, 0.8, 2.5], [x1, 3.35, 2.5], teduh(at, 0.25), 4);
  lis([7.28, 3.35, 1.8], [x1, 3.35, 2.5]);
  // Muka
  pintu(k, 3.15, yb, z, warna.daun, 0.7, 1.15);
  jendela(k, 1.75, yb, 1.4, warna.daun, 0.55, 0.6); jendela(k, 4.55, yb, 1.4, warna.daun, 0.55, 0.6);
  pagarTeras(k, x0 + 0.05, yb, x1 - 0.05, yt - 0.05, z, [3.05, 3.95]);
  tangga(k, 3.02, 3.98, yt, z);
  tiangTeras(k, [x0 + 0.1, 2.95, 4.05, x1 - 0.1], ys + 0.25, z, 2.0, '#B98448');
  // Sindang langit: atap depan yang landai menjulur dari bubungan
  k.poli([[x1 + 0.2, yb, 2.0], [x1 + 0.2, ys + 0.6, 1.93], [x1 + 0.2, yb - 0.3, 2.75]], teduh(c, 0.4));
  k.sirap([x0 - 0.2, ys + 0.6, 1.93], [x1 + 0.2, ys + 0.6, 1.93], [x1 + 0.2, yb - 0.3, 2.78], [x0 - 0.2, yb - 0.3, 2.78], terang(at, 0.28), 4);
  // Pilis: papan ukir di tepi atap
  k.poli([[x0 - 0.2, ys + 0.6, 1.93], [x1 + 0.2, ys + 0.6, 1.93], [x1 + 0.2, ys + 0.6, 1.8], [x0 - 0.2, ys + 0.6, 1.8]], ac, { tebal: 1.2 });
  for (let x = x0; x < x1 + 0.2; x += 0.2) k.poli([[x - 0.1, ys + 0.6, 1.8], [x + 0.1, ys + 0.6, 1.8], [x, ys + 0.6, 1.7]], ac, { tebal: 1 });
  lis([x1 + 0.2, ys + 0.6, 1.93], [x1 + 0.2, yb - 0.3, 2.78]);
  // Bubungan tinggi
  atapMelintang(k, x0, x1, 0, yb - 0.15, t, 5.35, at, { ox: 0.22, oy: 0.12, baris: 12, silang: 1.9, lis: 0.1, tampuk: '#8E5F3B', ukir: true });
  // Jamang di ujung bubungan
  const ym = (yb - 0.15) / 2;
  k.poli([[x0 - 0.22, ym, 5.35], [x0 + 0.1, ym, 5.35], [x0 - 0.3, ym, 5.95]], ac, { tebal: 1.2 });
  return k;
}

// Warung Acil Imah: 3 x 3 petak
function warung() {
  const k = new Kanvas(), z = 0.2, cat = '#6E9C8E', t = 1.85;
  k.balok(0, 0, 3, 2.75, 0, z, '#8B8168');
  k.dinding(0, 0, 3, 1.75, z, t, cat);
  jendelaSamping(k, 3, 0.5, 1.0, 0.6, 0.5);
  depan(k, 0.18, 2.35, 1.75, 0.85, 1.65, '#2E3B38');
  // Isi rak
  const isi = [warna.bata, warna.kunyit, warna.beras, warna.daun, '#C9793F'];
  for (const zz of [0.9, 1.27]) for (let i = 0; i < 9; i++) {
    const x = 0.26 + i * 0.225, h = 0.15 + ((i * 7 + zz * 10) % 3) * 0.04;
    depan(k, x, x + 0.16, 1.75, zz, zz + h, isi[(i + (zz > 1 ? 2 : 0)) % 5], { tebal: 0.9 });
  }
  k.garis([[0.18, 1.75, 1.26], [2.35, 1.75, 1.26]], kayu, 2);
  // Renceng kopi digantung
  for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) depan(k, 0.4 + i * 0.5, 0.52 + i * 0.5, 1.76, 1.5 - j * 0.12, 1.6 - j * 0.12, [warna.bata, warna.kunyit][i % 2], { tebal: 0.8 });
  depan(k, 2.45, 2.92, 1.75, z, 1.5, terang(kayu, 0.1));
  // Meja dagang
  k.balok(0.1, 1.95, 2.3, 2.4, z + 0.52, z + 0.6, kayu);
  k.dinding(0.16, 2.0, 2.24, 2.34, z, z + 0.52, '#B98B52', 0.3);
  // Sayur dan buah di meja
  const buah = (x, y, c, r = 4.2) => { const [a, b] = iso(x, y, z + 0.68); k.mentah(`<circle cx="${a}" cy="${b}" r="${r}" fill="${c}" stroke="${warna.ulin}" stroke-width="1.1"/>`); };
  for (let i = 0; i < 4; i++) { buah(0.35 + i * 0.13, 2.08, warna.kunyit); buah(0.35 + i * 0.13, 2.24, warna.kunyit); }
  for (let i = 0; i < 4; i++) { buah(1.05 + i * 0.13, 2.08, warna.bata); buah(1.05 + i * 0.13, 2.24, warna.bata); }
  for (let i = 0; i < 3; i++) buah(1.75 + i * 0.16, 2.16, warna.daun, 5);
  tiangTeras(k, [0.06, 2.94], 2.42, z, 1.74);
  // Terpal bergaris
  for (let i = 0; i < 8; i++) {
    const a = -0.15 + (3.3 * i) / 8, b = a + 3.3 / 8, c = i % 2 ? warna.beras : warna.bata;
    k.poli([[a, 2.5, 1.72], [b, 2.5, 1.72], [b, 1.7, 1.98], [a, 1.7, 1.98]], c, { tebal: 1 });
    k.poli([[a, 2.5, 1.72], [b, 2.5, 1.72], [(a + b) / 2, 2.5, 1.56]], c, { tebal: 1 });
  }
  atapMelintang(k, 0, 3, 0, 1.75, t, 2.75, sirapTua, { oy: 0.15, ox: 0.15, baris: 5 });
  // Papan nama
  depan(k, 0.3, 2.7, 2.0, 2.02, 2.5, kayuTua);
  depan(k, 0.36, 2.64, 2.0, 2.08, 2.44, warna.beras, { tebal: 1 });
  const [tx, ty] = iso(1.5, 2.0, 2.17);
  k.mentah(`<text transform="matrix(1 .5 0 1 ${tx} ${ty})" font-family="Averia" font-size="11.5" textLength="100" text-anchor="middle" fill="${warna.ulin}">WARUNG ACIL IMAH</text>`);
  return k;
}

const rumahAyah = () => rumah({ l: 4, d: 4, cat: '#8E7358', daun: '#5F8577', atap: '#7C5442', tambal: true });
// Tahap perbaikan rumah: atap, lalu teras dan cat, lalu ukiran
const rumahAyah1 = () => rumah({ l: 4, d: 4, cat: '#8E7358', daun: '#5F8577', atap: '#8A5138' });
const rumahAyah2 = () => rumah({ l: 4, d: 4, cat: '#6E9C8E', daun: warna.beras, atap: '#8A5138', emper: true, pot: true });
const rumahAyah3 = () => rumah({ l: 4, d: 4, cat: '#5F9488', daun: warna.kunyit, atap: '#9A5638', emper: true, pot: true, lis: true });
const rumahKai = () => rumah({ l: 3, d: 4, cat: '#7E9A7A', daun: warna.beras, atap: sirap, puncak: 2.95, emper: true });
const rumahKuning = () => rumah({ l: 4, d: 4, cat: '#D9AE5E', daun: '#8C4A33', atap: sirapTua, puncak: 3.2 });
module.exports = { rumahAyah, rumahAyah1, rumahAyah2, rumahAyah3, rumahKai, rumahKuning, bubunganTinggi, warung };
