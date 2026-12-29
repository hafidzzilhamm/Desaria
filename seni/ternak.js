// Ayam kampung, itik Alabio, dan isi kandangnya. Hewannya menghadap kiri, titik 0,0 di kakinya.
const { warna, terang, teduh, campur, iso, n, Kanvas } = require('./dasar');
const U = warna.ulin, jingga = '#E08A2E';
const p = (d, isi, tebal = 1.5, extra = '') => `<path d="${d}" fill="${isi}" stroke="${tebal ? U : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`;
const g = (d, w = U, tebal = 1.3, op = 1) => `<path d="${d}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`;
const mata = (x, y) => `<circle cx="${x}" cy="${y}" r="1.7" fill="${warna.beras}" stroke="${U}" stroke-width=".9"/><circle cx="${n(x - 0.3)}" cy="${y}" r=".8" fill="${U}"/>`;

// Pose 0 berdiri, 1 melangkah, 2 mematuk. Kakinya tetap tegak walaupun badannya menunduk.
const hewan = (badan, tinggi, sudut) => (pose) => () => {
  const k = new Kanvas(); k.b = [-27, -36, 21, 3];
  const [a, b] = pose === 1 ? [-5, 6] : [-2, 3];
  for (const [x0, x1] of [[-1, a], [3, b]]) {
    const kaki = `M${x0},${-tinggi}L${x1},-1L${x1 - 4},0M${x1},-1L${x1 - 1.5},1`;
    k.mentah(g(kaki, U, 3.6) + g(kaki, jingga, 1.7));
  }
  k.mentah(pose === 2 ? `<g transform="rotate(${-sudut} 2 -9)">${badan}</g>` : badan);
  return k;
};
function ayam(c, ekor, leher) {
  let s = p('M7,-13C8,-24 13,-31 18,-27C21,-24 18,-20 19,-17C17,-12 12,-8 7,-9Z', ekor) + g('M10,-14Q11,-22 15,-25M12,-12Q14,-17 17,-19', terang(ekor, 0.4), 1.2, 0.8);
  s += p('M-9.6,-29.5C-11.6,-33 -8.4,-34 -7.6,-32C-7,-35 -3.8,-34.6 -4.4,-32C-2,-33.4 -1,-30.6 -3.4,-28.6Z', warna.bata, 1.2); // jengger
  s += p('M-11.6,-26C-12,-31 -4,-32 -3.4,-26C-3,-20.6 0,-17 5,-17C9,-17 11,-18 13,-20C14.6,-12 10,-5.4 2.4,-5.4C-6,-5.4 -11,-10.4 -10,-17C-9.6,-20 -11.2,-22 -11.6,-26Z', c);
  s += p('M-10.6,-26C-10.6,-30 -4.6,-30.6 -4.2,-26C-3.8,-21.4 -2,-18.6 1.6,-16.4L-1.4,-15.2L-3.6,-17L-5.6,-14.6L-7.4,-16.8L-9.4,-15.4C-8.8,-20 -10.4,-22 -10.6,-26Z', leher, 0);
  s += p('M-1.6,-14.6C3,-16.4 9.4,-14.6 10.4,-12.2C7.6,-7.4 0,-7 -1.6,-14.6Z', teduh(c, 0.26), 1.2) + g('M2,-12.4q2,2.6 5.4,1.4', U, 1, 0.55);
  s += p('M-11.4,-27.4L-16.4,-25L-11,-23.8Z', warna.kunyit, 1.1) + p('M-11,-23.6C-13.6,-21.6 -12,-18.6 -10.4,-19.4C-8.8,-20.4 -9,-22.6 -9.4,-23.8Z', warna.bata, 1);
  return s + mata(-8.2, -26.6);
}
// Itik Alabio: alis putih, paruh dan kaki kuning jingga
function itik() {
  const c = '#9C8466', tua = '#5E4A3A';
  let s = p('M-14,-26C-14.4,-32 -5.6,-32.6 -5.4,-26.4C-5.2,-20 -4,-15.4 3.6,-15.4C9,-15.4 12,-17.4 17,-20.4C17.6,-10.6 10,-4 1,-4C-7,-4 -11.4,-9 -10.4,-15.4C-10,-19.4 -13.6,-21.4 -14,-26Z', c);
  s += p('M-13.4,-26.6C-13,-31.4 -6,-31.8 -6,-26.6L-6.8,-26C-8.6,-28.4 -11,-28 -13.4,-26.6Z', tua, 0) + g('M-12.4,-27.6Q-9,-29.4 -6.4,-26.2', '#F7F0DE', 1.7);
  s += p('M-10,-15C-9.6,-9 -4,-5 2,-5C-2,-8 -6,-12 -6.6,-19Z', '#C9B48E', 0);
  s += p('M-1.4,-13.4C4,-15.4 11,-14.6 13.6,-13.2C10,-7 1,-5.8 -1.4,-13.4Z', tua, 1.2) + g('M4,-8.4Q8,-8.6 11,-11.4', '#3F7470', 2.4);
  s += [[-7.6, -11.6], [-4.4, -8.4], [-6.8, -15], [4, -5.8]].map(([x, y]) => g(`M${x},${y}q1.4,1.2 2.6,.2`, U, 1, 0.5)).join('');
  s += p('M-13.6,-26C-17,-25.6 -20,-24 -22,-22.4C-22.4,-20.6 -17,-20.8 -12.6,-22Z', warna.kunyit, 1.2) + g('M-20.6,-22.2Q-17,-22.8 -13.6,-23.4', U, 0.9, 0.6);
  return s + mata(-10.6, -25.4);
}
const telur = (x, y, c, s = 1) => `<g transform="translate(${x},${y}) scale(${s})">${p('M0,-8.5C4.4,-8.5 7,-1.6 7,1.6C7,5.6 4,8 0,8S-7,5.6 -7,1.6C-7,-1.6 -4.4,-8.5 0,-8.5Z', c)}${g('M-3.4,-1.6Q-2.8,-4.4 -1.2,-5.6', '#FFFFFF', 1.6, 0.75)}</g>`;
const cAyam = '#E3BE93', cItik = '#A9C6BB';

function kandang() { // kandang panggung kecil beratap rumbia
  const k = new Kanvas(), kayu = '#A5744A';
  for (const [x, y] of [[0.08, 0.08], [0.92, 0.08], [0.08, 0.6], [0.92, 0.6]]) { k.garis([[x, y, 0], [x, y, 0.32]], U, 6); k.garis([[x, y, 0], [x, y, 0.32]], '#74503A', 3.4); }
  k.dinding(0, 0, 1, 0.68, 0.3, 0.86, kayu, 0.17);
  k.poli([[0.34, 0.68, 0.32], [0.68, 0.68, 0.32], [0.68, 0.68, 0.7], [0.34, 0.68, 0.7]], '#3A2620', { tebal: 1.3 });
  k.poli([[0.36, 0.68, 0.34], [0.66, 0.68, 0.34], [0.72, 1.0, 0], [0.42, 1.0, 0]], terang(kayu, 0.35), { tebal: 1.3 }); // titian naik
  for (const t of [0.25, 0.5, 0.75]) k.garis([[0.36 + 0.06 * t, 0.68 + 0.32 * t, 0.34 * (1 - t)], [0.66 + 0.06 * t, 0.68 + 0.32 * t, 0.34 * (1 - t)]], U, 1.3, 0.7);
  k.poli([[1.12, -0.12, 0.8], [1.12, 0.34, 1.26], [1.12, 0.8, 0.8]], teduh('#C2A05E', 0.3));
  k.sirap([-0.12, 0.82, 0.78], [1.14, 0.82, 0.78], [1.14, 0.34, 1.28], [-0.12, 0.34, 1.28], '#C2A05E', 4);
  k.garis([[-0.12, 0.34, 1.28], [1.14, 0.34, 1.28]], U, 4.6); k.garis([[-0.12, 0.34, 1.28], [1.14, 0.34, 1.28]], '#D9BC7C', 2.4);
  return k;
}
function sarang(isi) {
  const k = new Kanvas(), jerami = '#D9B35F';
  k.lengkung('M-19,-3C-20,-10 -8,-11 0,-10.6S20,-10 19,-3C17,5 -17,5 -19,-3Z', teduh(jerami, 0.2), [[-21, -13], [21, 5]]);
  if (isi) k.mentah(telur(-7, -9, cAyam, 0.72) + telur(7, -9, cItik, 0.72) + telur(0, -7, cAyam, 0.72));
  k.b[1] = -19;
  k.mentah(p('M-19,-3C-14,2.6 14,2.6 19,-3C17,5 -17,5 -19,-3Z', jerami) + g('M-14,-1l5,2.6M-7,2.6l5,-2M1,2.4l6,-1.6M9,2l5,-3M-17,-5l-4,-2M16,-5l5,-2', U, 1.1, 0.6));
  return k;
}
function palungan(isi) { // tempat pakan dari kayu, sejajar sumbu x
  const k = new Kanvas(), c = '#9A6B45';
  k.balok(0, 0, 0.8, 0.3, 0, 0.17, c);
  k.poli([[0.06, 0.05, 0.17], [0.74, 0.05, 0.17], [0.74, 0.25, 0.17], [0.06, 0.25, 0.17]], isi ? warna.kunyit : '#5B3B2A', { tebal: 1.1 });
  if (isi) for (let i = 0; i < 9; i++) { const [x, y] = iso(0.13 + (i % 5) * 0.14, 0.1 + (i % 3) * 0.05, 0.18); k.mentah(`<circle cx="${n(x)}" cy="${n(y)}" r="1.5" fill="${i % 2 ? '#F0D28A' : '#A8721B'}"/>`); }
  return k;
}
const kotak = (isi) => () => { const k = new Kanvas(); k.b = [-28, -20, 28, 20]; k.mentah(isi); return k; };
const dedak = p('M-14,-6C-17,4 -17,12 -13,16Q0,19 13,16C17,12 17,4 14,-6Z', '#C9A873') + p('M-14,-6Q0,-13 14,-6Q0,0 -14,-6Z', '#E9CF94') + [[-6, -7], [0, -8.6], [6, -6.6], [-1, -5]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="1.2" fill="#A8721B"/>`).join('') + g('M-9,2V11M-3,3.4V13M3,3.4V13M9,2V11', U, 1.1, 0.4) + g('M-13,6H13', warna.bata, 2);

const poseAyam = [['ayamA', ayam('#B9773A', '#3F4A3E', '#D79A4B')], ['ayamB', ayam('#E9DCC0', '#8C8577', '#F6EEDB')], ['ayamC', ayam('#5A4640', '#2F3B38', '#8A5238')]];
const sprite = {
  ...Object.fromEntries(poseAyam.flatMap(([nama, b]) => [0, 1, 2].map((i) => [nama + i, hewan(b, 7, 62)(i)]))),
  ...Object.fromEntries([0, 1, 2].map((i) => [`itik${i}`, hewan(itik(), 5.5, 48)(i)])),
  kandang, sarang0: () => sarang(false), sarang1: () => sarang(true), palungan0: () => palungan(false), palungan1: () => palungan(true),
  telurAyam: kotak(telur(-7, 3, cAyam, 1.25) + telur(8, 4, terang(cAyam, 0.3), 1.15)),
  telurItik: kotak(telur(-7, 2, cItik, 1.4) + telur(8, 4, terang(cItik, 0.3), 1.25)),
  dedak: kotak(dedak),
  ayam: kotak(`<g transform="translate(-1,17)">${hewan(poseAyam[0][1], 7, 0)(0)().isi.join('')}</g>`), itik: kotak(`<g transform="translate(2,16)">${hewan(itik(), 5.5, 0)(0)().isi.join('')}</g>`),
};
module.exports = { sprite };
