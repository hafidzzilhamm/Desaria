// Ikon masakan dan tungku untuk memasak.
const { warna, terang, teduh, campur, n, Kanvas } = require('./dasar');
const { sprite: ikon } = require('./ikon');
const U = warna.ulin, daun = '#5F7F3B';
const p = (d, isi, tebal = 1.5, extra = '') => `<path d="${d}" fill="${isi}" stroke="${tebal ? U : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`;
const g = (d, w = U, tebal = 1.3, op = 1) => `<path d="${d}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`;
const kotak = (isi, b = [-28, -20, 28, 20]) => () => { const k = new Kanvas(); k.b = b; k.mentah(isi); return k; };
const isiIkon = (nama) => ikon[nama]().isi.join('');
const taruh = (nama, x, y, s = 1, a = 0) => `<g transform="translate(${x},${y}) rotate(${a}) scale(${s})">${isiIkon(nama)}</g>`;
const piring = (lis = warna.sungai) => `<ellipse cx="0" cy="7" rx="22" ry="10.5" fill="${warna.beras}" stroke="${U}" stroke-width="1.8"/><ellipse cx="0" cy="6" rx="16.5" ry="7" fill="#FFF7E4" stroke="${lis}" stroke-width="1.6"/>`;
const alasDaun = p('M-24,9C-16,-5 10,-9 25,-2C18,13 -8,19 -24,9Z', daun) + g('M-22,8.4C-8,8 10,4 23,-1.6', campur(daun, warna.beras, 0.5), 1.4) + g('M-12,8l-4,4M-2,6.6l-3,7M8,4.4l-1,7M-8,7.6l1,-7M4,5l3,-8M13,2.6l3,-5', U, 0.8, 0.4);
const ikanGoreng = (x, y, s, a, c) => `<g transform="translate(${x},${y}) rotate(${a}) scale(${s})">${p('M8,0L16,-5Q13,0 16,5Z', teduh(c, 0.2), 1.6)}${p('M-14,.6C-9,-6 4,-6.4 10,0C4,6.4 -9,6 -14,.6Z', c, 1.6)}${g('M-3,-3.4l2,6.4M2,-3.6l2,6.4', U, 1.3, 0.6)}<circle cx="-9.4" cy="-.6" r="1.3" fill="${U}"/></g>`;
const cabaiIris = (xy) => xy.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="2" fill="${warna.bata}" stroke="${U}" stroke-width=".9"/>`).join('');
const uap = (xs) => xs.map(([x, y]) => g(`M${x},${y}q-3,-3 0,-6t0,-6`, '#FFFFFF', 2, 0.75)).join('');

function tungku() { // tungku tanah liat dengan wajan, titik 0,0 di tengah wajan
  const k = new Kanvas(), tanah = '#B4704A'; k.b = [-62, -26, 62, 62];
  k.mentah(p('M-40,8H40L46,56Q0,66 -46,56Z', tanah, 2) + p('M12,8H40L46,56Q34,60 20,61Z', teduh(tanah, 0.3), 0) + p('M-20,59V38C-20,20 20,20 20,38V59Q0,62 -20,59Z', '#3A2620', 2) + g('M-40,8H40L46,56Q0,66 -46,56Z', U, 2));
  k.mentah(p('M-16,57L10,50L13,54L-12,61ZM16,57L-10,50L-13,54L12,61Z', '#8A5A3A', 1.4));
  k.mentah(g('M-46,-4C-58,-10 -60,4 -47,4M46,-4C58,-10 60,4 47,4', U, 6) + g('M-46,-4C-58,-10 -60,4 -47,4M46,-4C58,-10 60,4 47,4', '#7C857F', 3));
  k.mentah(p('M-48,-2C-44,24 44,24 48,-2Z', '#59625E', 2) + p('M14,16C34,12 45,6 48,-2H30Q26,10 14,16Z', '#434B48', 0));
  k.mentah(`<ellipse cx="0" cy="-2" rx="48" ry="17" fill="#7C857F" stroke="${U}" stroke-width="2"/><ellipse cx="0" cy="-.6" rx="42" ry="13.4" fill="#39413F"/><ellipse cx="0" cy="1.6" rx="35" ry="9.6" fill="#C98A2C" opacity=".75"/>`);
  return k;
}
const sprite = {
  jagungBakar: kotak(alasDaun + `<g transform="rotate(-62) translate(-2,2)">${g('M0,12V24', U, 5)}${g('M0,12V24', '#D9BC7C', 2.6)}</g>` + taruh('jagung', 0, 0, 1.05, -62) + `<g transform="rotate(-62)">${g('M-3,-11l2,3M2,-7l2,3M-3,-1l2,3M1,4l2,2M-1,-5l1,1', '#5A3420', 2.6, 0.85)}</g>`),
  seluangGoreng: kotak(piring() + ikanGoreng(-1, 0, 0.92, -8, '#C98A3C') + ikanGoreng(-4, 6, 0.92, 4, '#DBA04A') + ikanGoreng(2, 11, 0.86, -3, '#C98A3C') + p('M9,-3l6,-4l1,5z', '#B8C95A', 1.1)),
  telurDadar: kotak(piring(warna.bata) + p('M-16,6C-15,-6 13,-8 16,3C15,11 -12,14 -16,6Z', '#EDB93E') + p('M-16,6C-10,1 10,-2 16,3C15,11 -12,14 -16,6Z', '#D9962C', 1.3) + g('M-9,8q3,-2 6,0M3,6q3,-2 6,0', '#8E5A1E', 1.6, 0.8) + cabaiIris([[-5, 0], [3, -2], [9, 1.4]]) + g('M-1,3l3,-1M-10,3l2,-1', daun, 2)),
  telurAsin: kotak(piring() + [[-8, 3, -14], [8, 5, 12]].map(([x, y, a]) => `<g transform="translate(${x},${y}) rotate(${a})"><ellipse rx="9.4" ry="7.4" fill="#A9C6BB" stroke="${U}" stroke-width="1.5"/><ellipse cx="0" cy="-.6" rx="7.4" ry="5.6" fill="#FFFDF3"/><circle cx="0" cy="-.6" r="3.9" fill="#E07A24" stroke="#A8501A" stroke-width="1"/><circle cx="-1.2" cy="-1.8" r="1" fill="#F7C27A"/></g>`).join('')),
  papuyuBaubar: kotak(alasDaun + `<g transform="translate(1,1) scale(1.12)">${isiIkon('papuyu')}</g>` + g('M-7,-4l4,9M-1,-5l4,10M5,-5l3,8', '#3A2620', 2.4, 0.75) + cabaiIris([[-13, 10], [15, 6], [18, 2]])),
  ganganHaruan: kotak(p('M-22,1C-20,17 -9,18 0,18S20,17 22,1Z', warna.sungai, 1.8) + g('M-19,8Q0,15 19,8', warna.beras, 1.8, 0.8) + `<ellipse cx="0" cy="1" rx="22" ry="8" fill="${warna.beras}" stroke="${U}" stroke-width="1.8"/><ellipse cx="0" cy="1.4" rx="18.4" ry="5.8" fill="#E2A83A"/>` + p('M-12,2C-11,-7 1,-8 3,1Q-4,5 -12,2Z', '#5D5A45', 1.4) + p('M-9.6,1.4C-8.6,-4 -1,-4.6 0.6,0.8Q-4,3 -9.6,1.4Z', '#F1E6D0', 0.9) + p('M5,2C5,-4 13,-4.6 14,1Q10,4 5,2Z', '#6E4A68', 1.3) + p('M6.8,1.4C7.2,-1.8 11.6,-2 12.4,.8Q9.6,2.6 6.8,1.4Z', '#E6DDB4', 0) + cabaiIris([[3, 4]]) + uap([[-6, -9], [5, -8]]), [-28, -24, 28, 20]),
  masak: kotak(g('M-15,0C-24,-4 -25,6 -15,6M15,0C24,-4 25,6 15,6', U, 4.4) + g('M-15,0C-24,-4 -25,6 -15,6M15,0C24,-4 25,6 15,6', '#7C857F', 2) + p('M-17,-1C-15,17 15,17 17,-1Z', '#59625E', 1.8) + `<ellipse cx="0" cy="-1" rx="17" ry="5.6" fill="#7C857F" stroke="${U}" stroke-width="1.8"/><ellipse cx="0" cy="-.6" rx="13" ry="3.6" fill="${warna.kunyit}"/>` + uap([[-6, -7], [0, -9], [6, -7]]), [-28, -24, 28, 20]),
  tungku,
};
module.exports = { sprite };
