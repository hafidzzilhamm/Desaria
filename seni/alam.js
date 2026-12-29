// Pohon, perahu, dan benda-benda di sekitar kampung.
const { warna, terang, teduh, campur, acak, iso, n, Kanvas } = require('./dasar');
const kayu = '#9A6B45', kayuTua = '#74503A';
const hijau = '#5F7F3B', hijauTua = '#48683C', hijauMuda = '#8FA047';

// Gumpalan daun: lingkaran bergelombang yang digabung jadi satu siluet
function gumpal(k, bulat, c, r, bintik = true) {
  const bentuk = (cx, cy, R, m) => {
    let d = '';
    for (let i = 0; i <= m; i++) {
      const a = (i / m) * Math.PI * 2, x = cx + Math.cos(a) * R, y = cy + Math.sin(a) * R * 0.86;
      d += i ? `A${n(R * 0.34)},${n(R * 0.34)} 0 0 1 ${n(x)},${n(y)}` : `M${n(x)},${n(y)}`;
    }
    return d + 'Z';
  };
  for (const [x, y, R] of bulat) k.lengkung(bentuk(x, y, R, 9), warna.ulin, [[x - R * 1.2, y - R * 1.1], [x + R * 1.2, y + R * 1.1]], { tebal: 3.4 });
  for (const [x, y, R] of bulat) k.lengkung(bentuk(x, y, R, 9), teduh(c, 0.3), [], { garis: null });
  for (const [x, y, R] of bulat) k.lengkung(bentuk(x - R * 0.13, y - R * 0.12, R * 0.84, 9), c, [], { garis: null });
  for (const [x, y, R] of bulat) k.lengkung(bentuk(x - R * 0.32, y - R * 0.32, R * 0.48, 8), terang(c, 0.28), [], { garis: null });
  if (!bintik) return;
  for (const [x, y, R] of bulat) for (let i = 0; i < R / 3.2; i++) {
    const a = r() * 6.28, q = R * (0.25 + r() * 0.55), px = x + Math.cos(a) * q, py = y + Math.sin(a) * q * 0.8;
    k.mentah(`<path d="M${n(px - 3)},${n(py)}q3,-3.4 6,0" fill="none" stroke="${warna.ulin}" stroke-width="1.1" stroke-linecap="round" opacity=".45"/>`);
  }
}
function batang(k, x0, y0, x1, y1, a, b, c = kayuTua) {
  k.lengkung(`M${x0 - a},${y0}Q${x0 - a * 0.3},${(y0 + y1) / 2} ${x1 - b},${y1}L${x1 + b},${y1}Q${x0 + a * 0.4},${(y0 + y1) / 2} ${x0 + a},${y0}Q${x0},${y0 + 4} ${x0 - a},${y0}Z`, c, [[x0 - a, y0 + 3], [x1 + b, y1]]);
  k.lengkung(`M${x0 + a * 0.2},${y0}Q${x0 + a * 0.1},${(y0 + y1) / 2} ${x1 + b * 0.3},${y1}L${x1 + b - 0.8},${y1}Q${x0 + a * 0.3},${(y0 + y1) / 2} ${x0 + a - 1},${y0}Z`, teduh(c), [], { garis: null, op: 0.7 });
}

function pohonBuah(benih, buah) {
  const k = new Kanvas(), r = acak(benih);
  batang(k, 0, 0, 1, -46, 7, 5);
  const b = [[-24, -58, 20], [25, -56, 19], [0, -52, 20], [-14, -80, 21], [17, -79, 20], [1, -96, 17]].map(([x, y, R]) => [x + r() * 5 - 2, y + r() * 5 - 2, R + r() * 4]);
  gumpal(k, b, hijau, r);
  if (buah) for (let i = 0; i < 15; i++) {
    const [x, y, R] = b[i % 6], a = r() * 6.28, q = r() * R * 0.75;
    k.mentah(`<circle cx="${n(x + Math.cos(a) * q)}" cy="${n(y + Math.sin(a) * q * 0.8)}" r="3.4" fill="${buah}" stroke="${warna.ulin}" stroke-width="1.1"/>`);
  }
  return k;
}
function karet(benih) { // pohon karet: batang tinggi lurus, ada mangkuk sadap
  const k = new Kanvas(), r = acak(benih), t = 68 + r() * 18, m = r() * 8 - 4;
  batang(k, 0, 0, m, -t, 5, 3.6, '#8C7A62');
  k.mentah(`<path d="M-3,-22l6,4M-3,-26l6,4M-3,-30l6,4" stroke="${warna.beras}" stroke-width="1.3" stroke-linecap="round"/><path d="M-1,-17h6l-1,4h-4z" fill="${kayu}" stroke="${warna.ulin}" stroke-width="1"/>`);
  gumpal(k, [[m - 16, -t - 4, 16], [m + 16, -t - 6, 16], [m, -t - 2, 17], [m - 7, -t - 24, 17], [m + 9, -t - 30, 14]].map(([x, y, R]) => [x + r() * 4, y, R + r() * 4]), campur(hijauTua, hijau, r() * 0.8), r);
  return k;
}
function kelapa(benih) {
  const k = new Kanvas(), r = acak(benih), c = (r() - 0.3) * 40, t = 120 + r() * 18;
  const T = (u) => [c * u * u, -t * u];
  k.catat([[-8, 4], [c, -t]]);
  const tepi = (s) => Array.from({ length: 13 }, (_, i) => { const u = i / 12, [x, y] = T(u); return `${n(x + s * (3.2 + 4.5 * (1 - u) ** 4))},${n(y)}`; });
  k.mentah(`<path d="M${tepi(-1).join('L')}L${tepi(1).reverse().join('L')}Z" fill="#A08663" stroke="${warna.ulin}" stroke-width="1.6" stroke-linejoin="round"/>`);
  for (let i = 1; i < 15; i++) { const [x, y] = T(i / 15); k.mentah(`<path d="M${n(x - 3)},${n(y)}q3,2.6 6,0" fill="none" stroke="${warna.ulin}" stroke-width="1" opacity=".55"/>`); }
  const [cx, cy] = T(1);
  const pelepah = (sudut, p, w) => {
    const a = (sudut * Math.PI) / 180, ux = Math.cos(a), uy = Math.sin(a), m = 11, tl = [];
    for (let i = 0; i <= m; i++) { const u = i / m; tl.push([cx + ux * p * u, cy + uy * p * u * 0.8 + 30 * u * u]); }
    const atas = [], bawah = [];
    tl.forEach(([x, y], i) => {
      const u = i / m, L = 13 * Math.sin(Math.PI * (0.12 + u * 0.86));
      atas.push([x + ux * 3, y - L * 0.5]); bawah.push([x - ux * 1, y + L]); if (i < m) bawah.push([x + ux * p / m * 0.6, y + L * 0.35 + 2]);
    });
    k.bidang([...atas, ...bawah.reverse()], w, { tebal: 1.4 });
    k.mentah(`<path d="M${tl.map((q) => q.map(n).join(',')).join('L')}" fill="none" stroke="${campur(w, warna.beras, 0.35)}" stroke-width="1.4"/>`);
  };
  for (const [a, p] of [[-120, 40], [-62, 42]]) pelepah(a, p, hijauTua);
  for (const [a, p] of [[-165, 58], [-15, 58], [165, 46], [12, 46]]) pelepah(a + r() * 10 - 5, p, hijau);
  for (const [x, y] of [[-6, 6], [5, 7], [0, 2]]) k.mentah(`<circle cx="${n(cx + x)}" cy="${n(cy + y)}" r="5" fill="${campur(hijauMuda, warna.kunyit, 0.35)}" stroke="${warna.ulin}" stroke-width="1.3"/>`);
  for (const [a, p] of [[-145, 50], [-38, 52], [140, 34], [48, 32]]) pelepah(a + r() * 10 - 5, p, campur(hijau, hijauMuda, 0.6));
  return k;
}
function pisang(benih) {
  const k = new Kanvas(), r = acak(benih);
  const daun = (x, y, a, p, c) => {
    const ux = Math.cos(a), uy = Math.sin(a), e = [x + ux * p, y + uy * p + 14], m = [x + ux * p * 0.6, y + uy * p * 0.9 - 6], w = 15;
    const nx = -uy * w, ny = ux * w;
    k.lengkung(`M${n(x)},${n(y)}Q${n(m[0] + nx)},${n(m[1] + ny)} ${n(e[0])},${n(e[1])}Q${n(m[0] - nx)},${n(m[1] - ny)} ${n(x)},${n(y)}Z`, c, [[x, y], e, [m[0] + 10, m[1] - 10], [m[0] - 10, m[1] + 10]]);
    k.mentah(`<path d="M${n(x)},${n(y)}Q${n(m[0])},${n(m[1])} ${n(e[0])},${n(e[1])}" fill="none" stroke="${campur(c, warna.beras, 0.5)}" stroke-width="1.5"/>`);
  };
  const rumpun = (x, y, t) => {
    batang(k, x, y, x + 1, y - t, 5, 3.6, '#8D9A55');
    const a = [-2.7, -0.45, -2.15, -1.0, 2.95, 0.2, -1.6];
    a.forEach((s, i) => daun(x + 1, y - t + 2, s + r() * 0.3 - 0.15, 32 + r() * 8 - (i > 3 ? 6 : 0), [hijau, hijau, campur(hijau, hijauMuda, 0.5), campur(hijau, hijauMuda, 0.5), hijauTua, hijauTua, hijauMuda][i]));
  };
  rumpun(-15, -7, 34); rumpun(14, -4, 40); rumpun(-1, 2, 28);
  return k;
}
function semak(benih, bunga) {
  const k = new Kanvas(), r = acak(benih);
  const b = [[-11, -8, 10], [10, -7, 10], [0, -13, 12]];
  gumpal(k, b, campur(hijau, hijauMuda, r() * 0.6), r);
  if (bunga) for (let i = 0; i < 8; i++) k.mentah(`<circle cx="${n(r() * 34 - 17)}" cy="${n(-5 - r() * 17)}" r="2.6" fill="${bunga}" stroke="${warna.ulin}" stroke-width=".9"/>`);
  return k;
}
function rumbia(benih) { // rumpun rumbia dan rumput air di tepi sungai
  const k = new Kanvas(), r = acak(benih);
  for (let i = 0; i < 11; i++) {
    const x = (i - 5) * 4, t = 26 + r() * 22, m = x * 1.5 + r() * 12 - 6;
    k.lengkung(`M${n(x - 3.4)},0Q${n(x)},${n(-t * 0.6)} ${n(m)},${n(-t)}Q${n(x + 7)},${n(-t * 0.5)} ${n(x + 3.6)},0Z`, [hijauTua, hijau, hijauMuda][i % 3], [[x - 3, 0], [m, -t]], { tebal: 1.2 });
  }
  return k;
}

function jukung(muatan, keadaan) { // sejajar sumbu y
  const k = new Kanvas(), c = keadaan === 'bocor' ? '#6B5B48' : keadaan === 'baru' ? '#A5683E' : '#8A5A3A';
  const p = (s, g) => Array.from({ length: 15 }, (_, i) => { const u = i / 14 * 2 - 1; return iso(s * 0.42 * (1 - Math.abs(u) ** 2.6), u * 1.7, g + 0.34 * Math.abs(u) ** 3); });
  k.bidang([...p(-1, 0.12), ...p(1, 0.12).reverse()], teduh(kayuTua, 0.3));
  for (const y of [-0.9, 0, 0.9]) k.poli([[-0.34, y - 0.12, 0.1], [0.34, y - 0.12, 0.1], [0.34, y + 0.12, 0.1], [-0.34, y + 0.12, 0.1]], terang(kayu), { tebal: 1.2 });
  k.bidang([...p(1, 0.14), ...Array.from({ length: 15 }, (_, i) => { const u = 1 - i / 14 * 2; return iso(0.3 * (1 - Math.abs(u) ** 2.6), u * 1.55, -0.1 + 0.3 * Math.abs(u) ** 3); })], teduh(c, 0.2));
  k.bidang([...p(1, 0.14), ...p(1, 0.08).reverse()], keadaan === 'bocor' ? '#8C8A62' : warna.kunyit, { tebal: 1 });
  if (keadaan === 'bocor') { // air menggenang, lumut, dan haluan yang pecah
    k.poli([[-0.26, 0.2, 0.1], [0.26, 0.2, 0.1], [0.2, 1.15, 0.16], [-0.2, 1.15, 0.16]], warna.sungai, { tebal: 1 });
    for (const [x, y] of [[0.36, -0.7], [0.4, 0.3], [0.37, 0.65], [0.3, -1.1]]) { const [a, b] = iso(x, y, 0.1); k.mentah(`<ellipse cx="${n(a)}" cy="${n(b)}" rx="5" ry="3" fill="${warna.daun}" stroke="${warna.ulin}" stroke-width=".9"/>`); }
    k.garis([[0.3, 1.05, 0.2], [0.24, 1.2, 0.08], [0.32, 1.25, 0.0]], warna.ulin, 2.6);
    return k;
  }
  if (muatan) {
    const bakul = (x, y, w) => { const [a, b] = iso(x, y, 0.16); k.lengkung(`M${n(a - 12)},${n(b - 5)}L${n(a - 9)},${n(b + 5)}Q${n(a)},${n(b + 9)} ${n(a + 9)},${n(b + 5)}L${n(a + 12)},${n(b - 5)}Z`, '#C08D52', [[a - 13, b - 14], [a + 13, b + 9]]);
      for (const [i, j] of [[-7, -5], [0, -4], [7, -5], [-4, -10], [4, -10]]) k.mentah(`<circle cx="${n(a + i)}" cy="${n(b + j)}" r="4.4" fill="${w}" stroke="${warna.ulin}" stroke-width="1.1"/>`); };
    bakul(0, -0.45, warna.bata); bakul(0, 0.45, warna.kunyit);
  } else k.garis([[-0.25, -1.1, 0.25], [0.3, 1.0, 0.28]], warna.ulin, 4.4), k.garis([[-0.25, -1.1, 0.25], [0.3, 1.0, 0.28]], terang(kayu), 2.2);
  return k;
}
// Jukung Abah yang bisa didayung ke segala arah. `arah` 0 sampai 7, tiap langkah 22,5 derajat dari sumbu x.
// Lapis belakang digambar di bawah pendayungnya, lapis depan menutupi kakinya.
function jukungDayung(arah, depan) {
  const k = new Kanvas(), a = arah * Math.PI / 8, [c, s] = [Math.cos(a), Math.sin(a)], c0 = '#A5683E', T = 48;
  const ke = (u, v) => [u * c - v * s, u * s + v * c]; // u sepanjang jukung, v ke samping
  const bibir = (l, w, g, naik) => Array.from({ length: T }, (_, i) => { // keliling jukung, runcing di dua ujung
    const t = i / T * 2 * Math.PI, u = Math.cos(t), v = Math.sign(Math.sin(t)) * (1 - Math.abs(u) ** 2.6);
    return [...ke(u * l, v * w), g + naik * Math.abs(u) ** 3];
  });
  const atas = bibir(1.7, 0.42, 0.14, 0.34), lis = bibir(1.7, 0.42, 0.07, 0.34), bawah = bibir(1.67, 0.32, -0.1, 0.44), t2 = (p) => p.map((q) => iso(...q));
  if (!depan) {
    k.bidang(t2(atas), teduh(kayuTua, 0.3));
    k.poli([[-1.35, 0.07], [1.35, 0.07], [1.35, -0.07], [-1.35, -0.07]].map(([u, v]) => [...ke(u, v), 0.1]), teduh(kayuTua, 0.12), { garis: null });
    for (const [u, w] of [[-0.9, 0.27], [0, 0.35], [0.9, 0.27]]) k.poli([[u - 0.13, -w], [u + 0.13, -w], [u + 0.13, w], [u - 0.13, w]].map(([x, y]) => [...ke(x, y), 0.12]), terang(kayu), { tebal: 1.2 });
    return k;
  }
  // Hanya sisi yang menghadap penonton: di sana dinding luarnya jatuh ke bawah layar
  const luar = Array.from({ length: T }, (_, i) => { const p = atas[(i + T - 1) % T], q = atas[(i + 1) % T]; return (q[1] - p[1]) - (q[0] - p[0]) > 0.4 * Math.hypot(q[0] - p[0], q[1] - p[1]); });
  const mulai = luar.findIndex((v, i) => v && !luar[(i + T - 1) % T]), urut = [];
  for (let i = -1; i <= T; i++) { const j = (mulai + i + T) % T; urut.push(j); if (i >= 0 && !luar[j]) break; }
  const sisi = (p, q) => [...urut.map((j) => p[j]), ...urut.map((j) => q[j]).reverse()];
  k.bidang(t2(sisi(atas, bawah)), teduh(c0, 0.12));
  k.bidang(t2(sisi(atas, lis)), warna.kunyit, { tebal: 1 });
  return k;
}
function jemuran() { // kain sasirangan dijemur, sejajar sumbu x
  const k = new Kanvas(), p = 2.6;
  for (const x of [0, p]) { k.garis([[x, 0, 0], [x, 0, 1.25]], warna.ulin, 5); k.garis([[x, 0, 0], [x, 0, 1.25]], kayu, 2.6); }
  k.garis([[0, 0, 1.18], [p / 2, 0, 1.1], [p, 0, 1.18]], warna.ulin, 1.4);
  const kain = (x, w, h, c, m) => {
    const a = iso(x, 0, 1.14), b = iso(x + w, 0, 1.13), g = h * 48;
    k.lengkung(`M${a.map(n)}L${b.map(n)}l2,${n(g)}q${n(-w * 12)},-6 ${n(-w * 25)},${n(-w * 12 + 2)}t${n(-w * 23 - 3)},${n(-w * 12)}Z`, c, [a, [b[0] + 3, b[1] + g]]);
    const kolom = Math.floor((w * 48) / 11);
    for (let i = 0; i < kolom; i++) { // motif bergelombang khas jumputan
      const px = a[0] + 6 + i * 11, py = a[1] + (px - a[0]) * 0.5 + 6; let d = `M${n(px)},${n(py)}`;
      for (let j = 0; j < Math.floor((g - 12) / 6); j++) d += `l${j % 2 ? -3.6 : 3.6},6`;
      k.mentah(`<path d="${d}" fill="none" stroke="${m}" stroke-width="1.7" stroke-dasharray="3 1.7"/>`);
    }
  };
  kain(0.2, 0.95, 0.62, warna.kunyit, warna.bata); kain(1.25, 0.5, 0.45, warna.beras, warna.sungai); kain(1.85, 0.6, 0.7, warna.sungai, warna.beras);
  return k;
}
function tempayan() {
  const k = new Kanvas();
  k.lengkung('M-9,0C-16,-6 -16,-19 -8,-23L-9,-27H9L8,-23C16,-19 16,-6 9,0Q0,4 -9,0Z', '#A8613F', [[-16, 3], [16, -29]]);
  k.lengkung('M3,1C10,-5 11,-18 5,-23L8,-23C16,-19 16,-6 9,0Z', teduh('#A8613F'), [], { garis: null, op: 0.7 });
  k.mentah(`<ellipse cx="0" cy="-27" rx="9" ry="3.6" fill="${warna.sungai}" stroke="${warna.ulin}" stroke-width="1.6"/><path d="M-13,-15q13,5 26,0" fill="none" stroke="${warna.kunyit}" stroke-width="2"/>`);
  return k;
}
function pagar(sumbu, m, tinggi = 1) { // pagar bambu m petak
  const k = new Kanvas(), c = '#B59A5C', q = (u, z) => (sumbu === 'x' ? [u, 0, z] : [0, u, z]);
  for (const z of [0.2 * tinggi, 0.42 * tinggi]) { k.garis([q(0, z), q(m, z)], warna.ulin, 4); k.garis([q(0, z), q(m, z)], c, 2); }
  for (let i = 0; i <= m * 3; i++) { const u = i / 3, t = (0.55 + ((i * 5) % 3) * 0.04) * tinggi; k.garis([q(u, 0), q(u, t)], warna.ulin, 4.6); k.garis([q(u, 0), q(u, t)], terang(c, 0.2), 2.5); }
  return k;
}
function paraPara() { // jemuran ikan asin
  const k = new Kanvas();
  for (const [x, y] of [[0.05, 0.05], [1.45, 0.05], [0.05, 0.95], [1.45, 0.95]]) { k.garis([[x, y, 0], [x, y, 0.55]], warna.ulin, 4.6); k.garis([[x, y, 0], [x, y, 0.55]], kayu, 2.4); }
  k.balok(0, 0, 1.5, 1, 0.55, 0.6, '#C2A05E');
  for (let i = 1; i < 10; i++) k.garis([[i * 0.15, 0, 0.6], [i * 0.15, 1, 0.6]], warna.ulin, 0.8, 0.4);
  for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) { const [x, y] = iso(0.25 + i * 0.33, 0.22 + j * 0.29, 0.62); k.mentah(`<path d="M${n(x - 8)},${n(y + 2)}q8,-7 14,-2l4,-3v7l-4,-2q-6,4 -14,0z" fill="${campur(warna.beras, warna.sungai, 0.25)}" stroke="${warna.ulin}" stroke-width="1"/>`); }
  return k;
}
function papanNama() {
  const k = new Kanvas();
  for (const x of [0.12, 1.28]) { k.garis([[x, 0, 0], [x, 0, 1.05]], warna.ulin, 6); k.garis([[x, 0, 0], [x, 0, 1.05]], kayu, 3.2); }
  k.poli([[0, 0.04, 0.5], [1.4, 0.04, 0.5], [1.4, 0.04, 0.98], [0, 0.04, 0.98]], kayuTua);
  const [x, y] = iso(0.7, 0.04, 0.65);
  k.mentah(`<text transform="matrix(1 .5 0 1 ${x} ${y})" font-family="Averia" font-size="14" textLength="56" text-anchor="middle" fill="${warna.beras}">DESARIA</text>`);
  return k;
}

const sprite = {
  rambutan: () => pohonBuah(3, warna.bata).besar(1.3), rindang: () => pohonBuah(11).besar(1.35), karet1: () => karet(1).besar(1.3), karet2: () => karet(5).besar(1.3), karet3: () => karet(9).besar(1.3),
  kelapa1: () => kelapa(2).besar(1.2), kelapa2: () => kelapa(8).besar(1.2), pisang: () => pisang(4).besar(1.35), semak1: () => semak(1).besar(1.2), semak2: () => semak(6, warna.kunyit), semak3: () => semak(8, warna.bata),
  rumbia1: () => rumbia(2), rumbia2: () => rumbia(7), jukung: () => jukung(false), jukungDagang: () => jukung(true), jukungAyah: () => jukung(false, 'bocor'), jukungBaru: () => jukung(false, 'baru'), jemuran, tempayan,
  // Arah 0, 1, dan 7 dicerminkan game dari 4, 3, dan 5
  ...Object.fromEntries([2, 3, 4, 5, 6].flatMap((i) => [[`jukungBawah${i}`, () => jukungDayung(i, false)], [`jukungAtas${i}`, () => jukungDayung(i, true)]])),
  pagarX: () => pagar('x', 3), pagarY: () => pagar('y', 3), kandangDepan: () => pagar('x', 3, 0.66), kandangSamping: () => pagar('y', 1.5, 0.66), paraPara, papanNama,
};
module.exports = { sprite };
