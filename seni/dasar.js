// Palet, proyeksi isometrik, dan alat gambar dasar.
const warna = {
  kunyit: '#E3A32B', bata: '#B5532F', ulin: '#4A2F24',
  daun: '#6F8A3C', sungai: '#3F7470', beras: '#F4E6C8',
};
const GARIS = 1.6;

function campur(a, b, t) {
  const h = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  const [p, q] = [h(a), h(b)];
  return '#' + p.map((v, i) => Math.round(v + (q[i] - v) * t).toString(16).padStart(2, '0')).join('');
}
// Matahari sore dari kiri: sisi kiri kena kunyit, sisi kanan kena hijau sungai.
const terang = (c, t = 0.22) => campur(c, '#FFDf94'.toUpperCase(), t);
const teduh = (c, t = 0.38) => campur(c, '#2F4F4E', t);

// Angka acak yang selalu sama tiap dijalankan.
function acak(benih) {
  let s = benih;
  return () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// 1 petak = 96x48. x ke kanan bawah, y ke kiri bawah, z ke atas.
const iso = (x, y, z = 0) => [(x - y) * 48, (x + y) * 24 - z * 48];
const n = (v) => Math.round(v * 10) / 10;

class Kanvas {
  constructor() { this.isi = []; this.b = [1e9, 1e9, -1e9, -1e9]; }
  catat(pts, r = 2) {
    for (const [x, y] of pts) {
      this.b = [Math.min(this.b[0], x - r), Math.min(this.b[1], y - r), Math.max(this.b[2], x + r), Math.max(this.b[3], y + r)];
    }
  }
  // Bidang dari titik layar
  bidang(pts, isi, o = {}) {
    this.catat(pts);
    this.isi.push(`<path d="M${pts.map((p) => p.map(n).join(',')).join('L')}Z" fill="${isi}" ${o.op ? `opacity="${o.op}"` : ''} stroke="${o.garis === null ? 'none' : o.garis || warna.ulin}" stroke-width="${o.tebal || GARIS}" stroke-linejoin="round"/>`);
  }
  // Bidang dari titik dunia
  poli(pts, isi, o) { this.bidang(pts.map((p) => iso(...p)), isi, o); }
  garis(pts, w = warna.ulin, tebal = GARIS, op = 1) {
    const q = pts.map((p) => iso(...p));
    this.catat(q, tebal);
    this.isi.push(`<path d="M${q.map((p) => p.map(n).join(',')).join('L')}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`);
  }
  lengkung(d, isi, batas, o = {}) {
    this.catat(batas);
    this.isi.push(`<path d="${d}" fill="${isi}" stroke="${o.garis === null ? 'none' : o.garis || warna.ulin}" stroke-width="${o.tebal || GARIS}" stroke-linejoin="round" stroke-linecap="round" ${o.op ? `opacity="${o.op}"` : ''}/>`);
  }
  mentah(s) { this.isi.push(s); }

  // Dua sisi dinding yang kelihatan, dengan garis papan
  dinding(x0, y0, x1, y1, z0, z1, c, papan = 0.25) {
    this.poli([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], terang(c));
    this.poli([[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]], teduh(c));
    if (!papan) return;
    for (let x = x0 + papan; x < x1 - 0.05; x += papan) this.garis([[x, y1, z0], [x, y1, z1]], warna.ulin, 0.8, 0.35);
    for (let y = y0 + papan; y < y1 - 0.05; y += papan) this.garis([[x1, y, z0], [x1, y, z1]], warna.ulin, 0.8, 0.4);
  }
  // Balok lengkap dengan sisi atas
  balok(x0, y0, x1, y1, z0, z1, c) {
    this.dinding(x0, y0, x1, y1, z0, z1, c, 0);
    this.poli([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], terang(c, 0.4));
  }
  // Atap sirap: a-b tepi bawah, d-c tepi atas
  sirap(a, b, c, d, isi, baris = 6) {
    this.poli([a, b, c, d], isi);
    const L = (p, q, t) => p.map((v, i) => v + (q[i] - v) * t);
    const lebar = Math.hypot(...a.map((v, i) => v - b[i]));
    const kolom = Math.max(2, Math.round(lebar * 3.2));
    for (let r = 0; r < baris; r++) {
      const [k0, k1] = [L(a, d, r / baris), L(b, c, r / baris)];
      const [k2, k3] = [L(a, d, (r + 1) / baris), L(b, c, (r + 1) / baris)];
      if (r) this.garis([k0, k1], warna.ulin, 1, 0.5);
      for (let i = 0; i < kolom; i++) {
        const t = (i + (r % 2 ? 0.5 : 0.98)) / kolom;
        if (t < 0.99) this.garis([L(k0, k1, t), L(k2, k3, t)], warna.ulin, 0.8, 0.28);
      }
    }
  }
  besar(s) { this.isi = [`<g transform="scale(${s})">`, ...this.isi, '</g>']; this.b = this.b.map((v) => v * s); return this; }
  svg() {
    const [x0, y0, x1, y1] = this.b.map((v, i) => (i < 2 ? Math.floor(v) : Math.ceil(v)));
    return { w: x1 - x0, h: y1 - y0, ax: -x0, ay: -y0, isi: `<svg xmlns="http://www.w3.org/2000/svg" width="${x1 - x0}" height="${y1 - y0}" viewBox="${x0} ${y0} ${x1 - x0} ${y1 - y0}">${this.isi.join('')}</svg>` };
  }
}
module.exports = { warna, campur, terang, teduh, acak, iso, n, Kanvas };
