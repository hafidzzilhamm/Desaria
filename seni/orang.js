// Tokoh digambar per lapisan: badan (warna tetap), baju dan rambut (abu-abu, diwarnai di game).
// Dua arah saja: menghadap kiri-bawah dan kiri-atas. Arah kanan tinggal dicerminkan.
const { warna, Kanvas } = require('./dasar');
const kulit = '#C98F63', kulitTeduh = '#A97050', celana = '#5E5348', celanaTeduh = '#483F3A';
const L = 48, T = 84, CX = 24, CY = 76;
const g = (d, isi, tebal = 1.6) => `<path d="${d}" fill="${isi}" stroke="${tebal ? warna.ulin : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round"/>`;

// Posisi kaki dan ayunan tangan untuk tiap pose
const POSE = [
  { ki: [-5, 0], ka: [5, -1.5], t: 0 },
  { ki: [-9, 1.5], ka: [6.5, -5], t: 1 },
  { ki: [-2, -4.5], ka: [1.5, 1.5], t: -1 },
];
function kaki([x, y], pangkal, belakang) {
  const arah = belakang ? -1 : 1;
  return g(`M${pangkal - 4.2},-20L${x - 3.6},${y - 4}L${x + 3.6},${y - 4}L${pangkal + 4.2},-20Z`, pangkal > 0 ? celanaTeduh : celana)
    + g(`M${x - 5.2 * (arah > 0 ? 1 : 0.7)},${y + 0.6}q-1,-5 3,-5h4.6q2.6,3 1.6,5z`, pangkal > 0 ? kulitTeduh : kulit, 1.4);
}
const lengan = (sx, a, warnaKulit) => g(`M${sx - 3},-34Q${sx - 4 - a},-26 ${sx - 2.6 - a * 4},-19.5a2.9,2.9 0 0 0 5.6,0Q${sx + 3 - a * 2},-27 ${sx + 3},-34Z`, warnaKulit);

function badan(p, belakang) {
  const q = POSE[p];
  let s = kaki(q.ka, 4, belakang) + kaki(q.ki, -4, belakang);
  s += lengan(9.5, -q.t, kulitTeduh) + lengan(-9.5, q.t, kulit);
  s += g('M-4.5,-41h8v9h-8z', kulitTeduh);
  s += g('M-11.5,-50C-12,-60 -7,-64 0,-64C7.5,-64 12,-59 11.5,-50C11,-42 6,-38 -1,-38C-7,-38 -11,-43 -11.5,-50Z', kulit);
  if (belakang) return s + g('M10.6,-51q3.4,-1 3,2.4t-3.8,2.2z', kulitTeduh, 1.3);
  s += g('M8,-61C13,-57 12.5,-43 5,-39.5C8.5,-46 9,-54 8,-61Z', kulitTeduh, 0);
  s += g('M8.8,-51.5q4,-1.6 3.8,2t-4.4,3z', kulit, 1.3);
  s += `<ellipse cx="-7.4" cy="-49.5" rx="1.5" ry="2.2" fill="${warna.ulin}"/><ellipse cx="1.4" cy="-49" rx="1.6" ry="2.3" fill="${warna.ulin}"/>`;
  s += `<path d="M-9.6,-53.6q1.8,-1.4 3.6,-.4M-.6,-53.4q2,-1.3 4,.2M-4,-48q-1.6,2 .3,2.4M-5.4,-42.6q2.2,1.7 4.8,.3" fill="none" stroke="${warna.ulin}" stroke-width="1.2" stroke-linecap="round"/>`;
  return s + `<ellipse cx="4.4" cy="-45.4" rx="2.1" ry="1.3" fill="${warna.bata}" opacity=".35"/>`;
}
function kaus(p, belakang) {
  const a = POSE[p].t, putih = '#F6F1E8', teduh = '#C9C4BD';
  const lenganBaju = (sx, t, c) => g(`M${sx - 3.4},-35Q${sx - 5.4 - t},-30 ${sx - 4.8 - t * 1.6},-26.5L${sx + 3.6 - t * 1.6},-26Q${sx + 4.4},-31 ${sx + 3.4},-35Z`, c);
  let s = lenganBaju(9.2, -a, teduh);
  s += g('M-9.5,-36.5Q-7.4,-37.8 -5.4,-38Q-1.6,-32.6 3,-38Q6,-38 9.5,-36Q10.6,-26 9.4,-17.5Q0,-14.6 -9.4,-17.5Q-10.6,-27 -9.5,-36.5Z', putih);
  s += g('M4.6,-37.8L9,-35.6Q10,-26 8.8,-18L4,-16.8Q6.4,-27 4.6,-37.8Z', teduh, 0);
  if (belakang) s += g('M-6,-37.6Q0,-39.4 4,-37.8L2.6,-33Q-2,-32 -5,-33.4Z', putih, 0) + g('M-5.4,-37.8q4.4,2.2 8.6,0', 'none', 1.2);
  return s + lenganBaju(-9.2, a, putih);
}
function rambutPendek(p, belakang) {
  const c = '#F2EEE8', t = '#BDB7B0';
  if (belakang) return g('M-12.6,-49C-14.5,-62 -7,-68.6 1,-68C10,-67.6 14.6,-60 12.4,-49L10.4,-45.4L7.6,-47L5,-42.6L1,-44.4L-3,-42.2L-6,-44.6L-9.6,-43.4Z', c)
    + g('M8,-65C14,-59 13.4,-51 11.6,-47L8,-48.4C10.4,-54 10,-60 8,-65Z', t, 0) + g('M-1,-63q-3,3 -2,7M4,-61q1,3 -.4,6', 'none', 1.1);
  return g('M-12.4,-51C-15,-62 -8,-69 1,-68.6C11,-68.2 15,-60 12.6,-50.5L10.2,-48L9,-52.6L6.6,-56.8L2.4,-54.4L1.2,-58L-3.6,-54.2L-5,-57.6L-9.6,-54L-10.6,-50Z', c)
    + g('M7,-66C13.6,-61.6 13.4,-54 12,-50.6L10.4,-49L9.4,-53.4L7.4,-57.4C9.4,-60 8.8,-63 7,-66Z', t, 0) + g('M-5,-64.6q-3,1.6 -3.6,5M1.6,-65q-1.6,2 -1.4,4.4', 'none', 1.1);
}
const LAPISAN = { badan, baju: kaus, rambut: rambutPendek };
// Satu lembar: kolom = pose 0-2 depan lalu 0-2 belakang, baris = lapisan
function lembar() {
  let s = '';
  Object.values(LAPISAN).forEach((f, b) => { for (let i = 0; i < 6; i++) s += `<g transform="translate(${i * L + CX},${b * T + CY})">${f(i % 3, i > 2)}</g>`; });
  return { w: L * 6, h: T * 3, isi: `<svg xmlns="http://www.w3.org/2000/svg" width="${L * 6}" height="${T * 3}">${s}</svg>` };
}
// Contoh jadi untuk pratinjau
function contoh() {
  const k = new Kanvas(); k.b = [0, 0, L * 6, T];
  for (let i = 0; i < 6; i++) k.mentah(`<g transform="translate(${i * L + CX},${CY})">${badan(i % 3, i > 2)}<g style="mix-blend-mode:multiply">${kaus(i % 3, i > 2).replaceAll('#F6F1E8', warna.bata).replaceAll('#C9C4BD', '#8A4430')}</g>${rambutPendek(0, i > 2).replaceAll('#F2EEE8', '#4a3a33').replaceAll('#BDB7B0', '#33292a')}</g>`);
  return k.besar(3);
}
module.exports = { lembar, L, T, CX, CY, sprite: { orang: contoh } };
