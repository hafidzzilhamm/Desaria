// Tokoh digambar per lapisan: badan (warna tetap), baju dan rambut (abu-abu, diwarnai di game).
// Dua arah saja: menghadap kiri-bawah dan kiri-atas. Arah kanan tinggal dicerminkan.
const { warna, Kanvas } = require('./dasar');
const kulit = '#C98F63', kulitTeduh = '#A97050', celana = '#5E5348', celanaTeduh = '#483F3A';
const L = 48, T = 84, CX = 24, CY = 76;
const PUTIH = '#F6F1E8', TEDUH = '#C9C4BD', HELAI = '#F2EEE8', HELAI2 = '#BDB7B0'; // dikali warna pilihan
const g = (d, isi, tebal = 1.6) => `<path d="${d}" fill="${isi}" stroke="${tebal ? warna.ulin : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round"/>`;
const garis = (d, w = warna.ulin, tebal = 1.1) => `<path d="${d}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round"/>`;

// Posisi kaki dan ayunan tangan untuk tiap pose
const POSE = [
  { ki: [-5, 0], ka: [5, -1.5], t: 0 },
  { ki: [-9, 1.5], ka: [6.5, -5], t: 1 },
  { ki: [-2, -4.5], ka: [1.5, 1.5], t: -1 },
];
function kaki([x, y], pangkal, belakang) {
  return g(`M${pangkal - 4.2},-20L${x - 3.6},${y - 4}L${x + 3.6},${y - 4}L${pangkal + 4.2},-20Z`, pangkal > 0 ? celanaTeduh : celana)
    + g(`M${x - 5.2 * (belakang ? 0.7 : 1)},${y + 0.6}q-1,-5 3,-5h4.6q2.6,3 1.6,5z`, pangkal > 0 ? kulitTeduh : kulit, 1.4);
}
const lengan = (sx, a, w) => g(`M${sx - 3},-34Q${sx - 4 - a},-26 ${sx - 2.6 - a * 4},-19.5a2.9,2.9 0 0 0 5.6,0Q${sx + 3 - a * 2},-27 ${sx + 3},-34Z`, w);

const badan = (jenis) => (p, belakang) => {
  const q = POSE[p], uban = '#E9E3D6';
  let s = kaki(q.ka, 4, belakang) + kaki(q.ki, -4, belakang) + lengan(9.5, -q.t, kulitTeduh) + lengan(-9.5, q.t, kulit);
  s += g('M-4.5,-41h8v9h-8z', kulitTeduh);
  s += g('M-11.5,-50C-12,-60 -7,-64 0,-64C7.5,-64 12,-59 11.5,-50C11,-42 6,-38 -1,-38C-7,-38 -11,-43 -11.5,-50Z', kulit);
  if (belakang) return s + g('M10.6,-51q3.4,-1 3,2.4t-3.8,2.2z', kulitTeduh, 1.3);
  s += g('M8,-61C13,-57 12.5,-43 5,-39.5C8.5,-46 9,-54 8,-61Z', kulitTeduh, 0);
  s += g('M8.8,-51.5q4,-1.6 3.8,2t-4.4,3z', kulit, 1.3);
  s += `<ellipse cx="-7.4" cy="-49.5" rx="1.5" ry="2.2" fill="${warna.ulin}"/><ellipse cx="1.4" cy="-49" rx="1.6" ry="2.3" fill="${warna.ulin}"/>`;
  if (jenis === 'cewek') s += garis('M-9,-51l-1.6,-1.2M3.2,-51l1.8,-1.4', warna.ulin, 1.2);
  if (jenis === 'kakek') { // alis dan janggut putih
    s += garis('M-9.8,-53.4q1.8,-1.6 3.8,-.4M-.8,-53.2q2.2,-1.5 4.4,.2', uban, 2) + g('M-9,-44.4Q-3,-46.4 4.6,-44.4Q4.6,-34.6 -2.6,-33.4Q-8.4,-36 -9,-44.4Z', uban, 1.3) + garis('M-5,-42.4q2,1.3 4.4,.2');
  } else {
    s += garis('M-9.6,-53.6q1.8,-1.4 3.6,-.4M-.6,-53.4q2,-1.3 4,.2', warna.ulin, 1.2) + garis('M-5.4,-42.6q2.2,1.7 4.8,.3', warna.ulin, 1.2);
    if (jenis === 'bapak') s += g('M-8,-44.6Q-3.4,-47.4 2.4,-44.4Q-2.6,-42.8 -8,-44.6Z', '#4A3B35', 1);
  }
  s += garis('M-4,-48q-1.6,2 .3,2.4', warna.ulin, 1.2);
  return s + `<ellipse cx="4.4" cy="-45.4" rx="2.1" ry="1.3" fill="${warna.bata}" opacity="${jenis === 'cewek' ? 0.5 : 0.35}"/>`;
};

// ---- Baju ----
const lenganPendek = (sx, t, c) => g(`M${sx - 3.4},-35Q${sx - 5.4 - t},-30 ${sx - 4.8 - t * 1.6},-26.5L${sx + 3.6 - t * 1.6},-26Q${sx + 4.4},-31 ${sx + 3.4},-35Z`, c);
const lenganPanjang = (sx, t, c) => g(`M${sx - 3.4},-35Q${sx - 5 - t},-28 ${sx - 4 - t * 3.6},-21.6L${sx + 4 - t * 3.6},-21.4Q${sx + 4.4 - t},-29 ${sx + 3.4},-35Z`, c);
function tubuh(belakang, bawah, leher = 'v') {
  const atas = belakang ? 'M-9.5,-36.5Q-5,-39.4 0,-38.6Q5,-39 9.5,-36' : leher === 'v' ? 'M-9.5,-36.5Q-7.4,-37.8 -5.4,-38Q-1.6,-32.6 3,-38Q6,-38 9.5,-36' : 'M-9.5,-36.5Q-7,-38.6 -5.4,-39Q-1.6,-36.6 3.4,-39Q6,-38.4 9.5,-36';
  return bawah === 'pinggang'
    ? g(`${atas}Q10.6,-26 9.4,-17.5Q0,-14.6 -9.4,-17.5Q-10.6,-27 -9.5,-36.5Z`, PUTIH) + g('M4.6,-37.2L9,-35.6Q10,-26 8.8,-18L4,-16.8Q6.4,-27 4.6,-37.2Z', TEDUH, 0)
    : g(`${atas}Q10.8,-22 11,-10.5Q0,-7.4 -11,-10.5Q-10.8,-24 -9.5,-36.5Z`, PUTIH) + g('M4.6,-37.2L9,-35.6Q10.2,-22 10.2,-11L5,-9.8Q7,-24 4.6,-37.2Z', TEDUH, 0);
}
const baju = {
  kaus: (p, b) => lenganPendek(9.2, -POSE[p].t, TEDUH) + tubuh(b, 'pinggang') + lenganPendek(-9.2, POSE[p].t, PUTIH),
  garis: (p, b) => lenganPendek(9.2, -POSE[p].t, TEDUH) + tubuh(b, 'pinggang') + ['-31.6', '-26.6', '-21.6'].map((y) => garis(`M-9.6,${y}q9.6,2.6 19,0`, '#8F8A84', 2.4)).join('') + lenganPendek(-9.2, POSE[p].t, PUTIH),
  kemeja: (p, b) => lenganPendek(9.2, -POSE[p].t, TEDUH) + tubuh(b, 'pinggang')
    + (b ? garis('M-7,-32q7,2.4 14,0') : g('M-6.6,-38.4L-1.8,-33L-5.4,-31.6L-8.6,-36.6Z', PUTIH, 1.2) + g('M4,-38.4L-1.8,-33L2.4,-31.6L6.4,-36.8Z', PUTIH, 1.2) + garis('M-1.8,-33V-16.4') + [-29, -25, -21].map((y) => `<circle cx="-.2" cy="${y}" r=".8" fill="${warna.ulin}"/>`).join('') + garis('M3,-28h4.4v4h-4.4z', warna.ulin, 1))
    + lenganPendek(-9.2, POSE[p].t, PUTIH),
  koko: (p, b) => lenganPanjang(9.2, -POSE[p].t, TEDUH) + tubuh(b, 'panjang', 'tegak') + (b ? '' : garis('M-1.4,-37.4V-26') + garis('M-4,-36.6V-25.4h5.4V-36.6', '#8F8A84', 1.3)) + garis('M-10.6,-13.4q10.6,3 21.2,0', '#8F8A84', 1.3) + lenganPanjang(-9.2, POSE[p].t, PUTIH),
  kurung: (p, b) => { // baju kurung dan rok panjang, roknya ikut melangkah
    const t = POSE[p].t;
    return g(`M-9.6,-20L${-10.6 - t * 1.4},-4Q0,-1.4 ${10.6 + t * 1.2},-5L9.6,-20Z`, TEDUH) + garis(`M-3,-10L${-3.6 - t},-3.4M4,-10L${4.6 + t},-4`, '#8F8A84', 1.2)
      + lenganPanjang(9.2, -t, TEDUH) + tubuh(b, 'panjang', 'tegak') + [[-6, -29], [0, -24], [-5, -17], [5, -31], [5, -19]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="1.3" fill="#8F8A84"/>`).join('') + lenganPanjang(-9.2, t, PUTIH);
  },
};

// Sasirangan: garis naga balimbur dan titik jumputan
baju.sasirangan = (p, b) => {
  const t = POSE[p].t, pola = '#7E7368', isi = '#FFFFFF';
  return lenganPanjang(9.2, -t, TEDUH) + tubuh(b, 'panjang', 'tegak')
    + [-6.4, 0.2, 6.6].map((x) => garis(`M${x},-35q-3,3 0,6t0,6t0,6t0,5.4`, pola, 2.6) + garis(`M${x},-35q-3,3 0,6t0,6t0,6t0,5.4`, isi, 1)).join('')
    + [[-3.2, -31], [-3.2, -24], [-3.2, -17], [3.4, -29], [3.4, -22], [3.4, -15]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="1.2" fill="${pola}"/>`).join('')
    + garis('M-10.6,-13.4q10.6,3 21.2,0', pola, 2) + lenganPanjang(-9.2, t, PUTIH) + garis(`M${-12.6 - t * 2},-28.4q3,1.4 6,.6M${-12.8 - t * 3},-24.6q3,1.4 6.4,.6`, pola, 1.6);
};

// ---- Rambut ----
const batokBelakang = (bawah) => g(`M-12.6,-49C-14.5,-62 -7,-68.6 1,-68C10,-67.6 14.6,-60 12.4,-49${bawah}Z`, HELAI) + g('M8,-65C14,-59 13.4,-51 11.6,-47L8,-48.4C10.4,-54 10,-60 8,-65Z', HELAI2, 0);
const poniSamping = 'M-12.4,-49C-15,-62 -8,-69 1,-68.6C11,-68.2 15,-60 12.6,-49L9.6,-47L9.4,-54C4,-55 -1,-58 -3,-61C-5,-57 -8.6,-54.6 -10.6,-53.6L-10.8,-48Z';
const helaiSisi = (y) => g(`M-12.6,-52Q-15,-44 -12.6,${y}Q-9.6,${y + 2} -9.4,${y - 3}Q-11.2,-44 -10.4,-52Z`, HELAI, 1.4) + g(`M9.6,-52Q9.4,-44 9.4,${y - 1}Q12,${y + 2} 14,${y - 2}Q15.4,-44 12.8,-53Z`, HELAI2, 1.4);
const rambut = {
  pendek: (p, b) => b ? batokBelakang('L10.4,-45.4L7.6,-47L5,-42.6L1,-44.4L-3,-42.2L-6,-44.6L-9.6,-43.4') + garis('M-1,-63q-3,3 -2,7M4,-61q1,3 -.4,6')
    : g('M-12.4,-51C-15,-62 -8,-69 1,-68.6C11,-68.2 15,-60 12.6,-50.5L10.2,-48L9,-52.6L6.6,-56.8L2.4,-54.4L1.2,-58L-3.6,-54.2L-5,-57.6L-9.6,-54L-10.6,-50Z', HELAI) + g('M7,-66C13.6,-61.6 13.4,-54 12,-50.6L10.4,-49L9.4,-53.4L7.4,-57.4C9.4,-60 8.8,-63 7,-66Z', HELAI2, 0) + garis('M-5,-64.6q-3,1.6 -3.6,5M1.6,-65q-1.6,2 -1.4,4.4'),
  belah: (p, b) => b ? batokBelakang('Q9,-43 0,-43.4Q-9,-43 -12.6,-49') + garis('M0,-67q-1.6,6 -1,12M-6,-60q-1,4 -.4,8M6,-60q1,4 0,8')
    : g('M-12.4,-50C-15,-62 -8,-69 1,-68.6C11,-68.2 15,-60 12.6,-50L10,-48.4C10.4,-55 6,-60.6 -2,-61.6C-6,-60 -10,-56 -10.8,-49.6Z', HELAI) + g('M7,-66C13.6,-61.6 13.4,-54 12,-50.6L10.4,-49C10.4,-56 8.6,-59 6,-61Z', HELAI2, 0) + garis('M-2,-61.6Q-2.6,-65 .4,-68'),
  ikal: (p, b) => { const o = b ? [[-9, -52], [-3, -49], [4, -49], [10, -52], [-11, -58], [11, -59], [-7, -65], [0, -67], [7, -65], [0, -58], [-5, -57], [5, -57]] : [[-11, -55], [11, -53], [-11, -60], [11.5, -59], [-7, -65.5], [0, -67.5], [7, -65.5], [-6, -59.4], [0.6, -60.6], [6.6, -59.4]];
    return o.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="5.4" fill="${warna.ulin}"/>`).join('') + o.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="4.2" fill="${x > 6 ? HELAI2 : HELAI}"/>`).join('') + o.map(([x, y], i) => i % 2 ? '' : garis(`M${x - 2},${y}q2,-2.6 4,0`, warna.ulin, 1)).join(''); },
  cepak: (p, b) => b ? batokBelakang('Q9,-46.4 0,-46.6Q-9,-46.4 -12.6,-49') : g('M-11.8,-54C-13.4,-62 -7,-67.4 1,-67C10,-66.6 13.6,-60 12,-52L10.2,-54.4Q9,-59.4 2,-60Q-6,-60.6 -10,-56.6Z', HELAI) + g('M7,-64.8C12.6,-61 12.6,-56 11.8,-53L10.2,-54.6Q9.8,-58 7.4,-59.4Z', HELAI2, 0),
  bob: (p, b) => b ? batokBelakang('Q14,-40 11,-39.4Q0,-37.6 -11,-39.4Q-14,-40 -12.6,-49') + garis('M-4,-62q-2,8 -1,18M4,-62q2,8 1,18') : helaiSisi(-41) + g(poniSamping, HELAI) + garis('M-3,-61q-1,-3 1,-6'),
  kuncir: (p, b) => b ? batokBelakang('Q9,-44 0,-44Q-9,-44 -12.6,-49') + g('M-3.6,-58Q-8,-46 -4,-33Q0,-29 4,-33Q8,-46 3.6,-58Z', HELAI) + g('M-4.4,-59.6h8.8v4h-8.8z', warna.kunyit, 1.3) + garis('M-1,-52q-1,8 0,16M2.4,-52q.6,7 0,13')
    : g('M9,-62Q19,-62 18,-48Q17.6,-41 14,-38.6Q14.6,-48 9.6,-54Z', HELAI2) + g(poniSamping.replace('L9.6,-47L9.4,-54', 'L10.4,-50L9.4,-54'), HELAI) + g('M9.4,-62.6l3.8,2.8l-2.6,4.6l-3,-3z', warna.kunyit, 1.2),
  panjang: (p, b) => b ? batokBelakang('Q15,-34 11,-27.4Q0,-24.6 -11,-27.4Q-15,-34 -12.6,-49') + garis('M-5,-60q-2,14 -1,30M5,-60q2,14 1,30M0,-58v26') : helaiSisi(-29) + g(poniSamping, HELAI) + garis('M-3,-61q-1,-3 1,-6'),
  kerudung: (p, b) => b ? g('M-13,-50C-15,-63 -8,-69.6 .6,-69.4C10,-69.2 15,-62 13,-50Q13.6,-38 12.4,-31Q0,-25.4 -12.4,-31Q-13.6,-40 -13,-50Z', HELAI) + garis('M0,-60q-5,14 -7,30M3,-56q4,12 5,26', '#8F8A84', 1.4)
    : `<path fill-rule="evenodd" d="M-13,-50C-15,-63 -8,-69.6 .6,-69.4C10,-69.2 15,-62 13,-50Q13.6,-38 12.4,-31Q2,-25 -11.4,-30.6Q-13.8,-40 -13,-50ZM-10.4,-50C-10.8,-58 -6,-60.8 -1,-60.6C6,-60.4 8.6,-56 8,-49C7.4,-42.6 3.4,-39.6 -2,-39.6C-7,-39.6 -10,-43.4 -10.4,-50Z" fill="${HELAI}" stroke="${warna.ulin}" stroke-width="1.6" stroke-linejoin="round"/>` + g('M8.4,-65C14,-60 12.6,-46 12.4,-42Q12.8,-36 11.6,-32L7,-30.2Q9,-38 8,-44Q10.4,-54 8.4,-65Z', HELAI2, 0) + garis('M-7,-38Q-1,-34 7,-37M-5,-34q5,3 10,1', '#8F8A84', 1.4),
  peci: (p, b) => (b ? g('M-11.8,-52Q-12,-47 -9.6,-45Q0,-42.6 9.6,-45Q12,-47 11.8,-52Z', '#CFC8BD') : g('M9,-55L12,-55.6Q12.8,-49 10.6,-47.6Z', '#CFC8BD', 1.2)) + g('M-12.6,-55.4L-10.4,-67.6Q0,-71.4 10.4,-67.6L12.8,-55.4Q0,-59.6 -12.6,-55.4Z', HELAI) + g('M6,-69L10.2,-67.4L12.4,-56L7.6,-57.4Z', HELAI2, 0),
};

// Urutan ini dipakai src/rupa.rs sebagai nomor lapisan
const LAPISAN = [badan('cowok'), badan('cewek'), badan('kakek'), badan('bapak'),
  baju.kaus, baju.garis, baju.kemeja, baju.koko, baju.kurung,
  rambut.pendek, rambut.belah, rambut.ikal, rambut.cepak, rambut.bob, rambut.kuncir, rambut.panjang, rambut.kerudung, rambut.peci, baju.sasirangan];
const BARIS = 9;
// Kolom = pose 0-2 depan lalu 0-2 belakang. Tiap 9 lapisan pindah ke blok kolom berikutnya.
function lembar() {
  let s = '';
  LAPISAN.forEach((f, n) => { for (let i = 0; i < 6; i++) s += `<g transform="translate(${(i + 6 * Math.floor(n / BARIS)) * L + CX},${(n % BARIS) * T + CY})">${f(i % 3, i > 2)}</g>`; });
  const w = L * 6 * Math.ceil(LAPISAN.length / BARIS), h = T * BARIS;
  return { w, h, isi: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${s}</svg>` };
}
// Contoh jadi untuk pratinjau
const kali = (s, c) => s.replaceAll(PUTIH, c).replaceAll(HELAI, c).replaceAll(TEDUH, c).replaceAll(HELAI2, c);
// Badan dari pinggang ke atas, untuk orang yang duduk di jukung
const separuh = (a, b, c, w1, w2) => `<svg x="-24" y="-76" width="48" height="56" viewBox="0 0 48 56" overflow="hidden"><g transform="translate(${CX},${CY})">${LAPISAN[a](0, false)}${kali(LAPISAN[b](0, false), w1)}${kali(LAPISAN[c](0, false), w2)}</g></svg>`;
function contoh() {
  const k = new Kanvas(), o = [[0, 4, 9], [0, 6, 10], [0, 7, 11], [0, 5, 12], [1, 4, 13], [1, 6, 14], [1, 8, 15], [1, 8, 16], [2, 4, 17], [3, 7, 17], [0, 18, 9], [1, 18, 14]];
  k.b = [0, 0, L * 12, T * 3];
  o.forEach(([a, b, c], i) => [[0, false], [1, false], [1, true]].forEach(([p, blk], j) => k.mentah(`<g transform="translate(${i * L + CX},${j * T + CY})">${LAPISAN[a](p, blk)}${kali(LAPISAN[b](p, blk), [warna.bata, warna.kunyit, '#5E8F88', '#8CA653'][i % 4])}${kali(LAPISAN[c](p, blk), i === 7 ? warna.kunyit : i > 7 && i < 10 ? '#EEE6D6' : '#5A4238')}</g>`)));
  return k.besar(3);
}
module.exports = { lembar, separuh, LAPISAN, kali, L, T, CX, CY, sprite: { orang: contoh } };
