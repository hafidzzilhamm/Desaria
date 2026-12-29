// Ikon barang, ikan, dan tanaman kebun tiap tahap.
const { warna, terang, teduh, campur, n, Kanvas } = require('./dasar');
const U = warna.ulin, hijau = '#5F7F3B', hijauTua = '#48683C', hijauMuda = '#8FA047';
const p = (d, isi, tebal = 1.6, extra = '') => `<path d="${d}" fill="${isi}" stroke="${tebal ? U : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`;
const g = (d, w = U, tebal = 1.3, op = 1) => `<path d="${d}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`;
// Kotak 48x40 dengan titik tengah di 0,0
const kotak = (isi, b = [-28, -20, 28, 20]) => () => { const k = new Kanvas(); k.b = b; k.mentah(isi); return k; };

// Ikan menghadap kiri. l = setengah panjang, t = setengah tinggi
function ikan({ l, t, c, perut = warna.beras, motif = '', ekor = 'bulat', sirip = teduh(c, 0.25), atas, kumis }) {
  const b = l * 0.62;
  let s = ekor === 'cagak' ? p(`M${b - 2},0L${l + 3},${-t * 0.95}Q${l - 3},0 ${l + 3},${t * 0.95}Z`, sirip) : p(`M${b - 2},-1.5Q${l},${-t * 0.8} ${l + 2},${-t * 0.45}Q${l + 4},0 ${l + 2},${t * 0.45}Q${l},${t * 0.8} ${b - 2},1.5Z`, sirip);
  s += atas || p(`M${-l * 0.35},${-t * 0.75}Q${-l * 0.1},${-t * 1.55} ${b * 0.75},${-t * 0.6}Z`, sirip);
  s += p(`M${-l * 0.05},${t * 0.75}Q${b * 0.4},${t * 1.5} ${b * 0.8},${t * 0.4}Z`, sirip);
  s += p(`M${-l},${t * 0.12}C${-l * 0.7},${-t * 1.05} ${b * 0.2},${-t * 1.25} ${b},${-t * 0.28}Q${b + 1.5},0 ${b},${t * 0.28}C${b * 0.2},${t * 1.25} ${-l * 0.7},${t * 1.05} ${-l},${t * 0.12}Z`, c);
  s += p(`M${-l + 1.6},${t * 0.25}C${-l * 0.6},${t * 0.95} ${b * 0.2},${t * 1.08} ${b - 1},${t * 0.22}C${b * 0.2},${t * 0.55} ${-l * 0.5},${t * 0.5} ${-l + 1.6},${t * 0.25}Z`, perut, 0, 'opacity=".75"');
  s += motif + g(`M${-l * 0.5},${-t * 0.62}Q${-l * 0.36},0 ${-l * 0.52},${t * 0.6}`, U, 1.2, 0.8) + p(`M${-l * 0.34},${t * 0.1}q5,-1.5 7,2q-4,2.5 -7,1z`, sirip, 1);
  s += `<circle cx="${n(-l * 0.72)}" cy="${n(-t * 0.18)}" r="2" fill="${warna.beras}" stroke="${U}" stroke-width="1"/><circle cx="${n(-l * 0.74)}" cy="${n(-t * 0.18)}" r=".9" fill="${U}"/>`;
  if (kumis) s += g(`M${-l + 1},${t * 0.3}q-3,2 -2,7M${-l + 3},${t * 0.45}q-1,4 1,7`, U, 1.1);
  return kotak(s);
}
const garisIkan = (xs, t, w, tebal = 2) => xs.map((x) => g(`M${x},${-t}q2,${t} 0,${t * 1.7}`, w, tebal, 0.65)).join('');
const corong = (extra) => kotak(p('M-17,-6H-10L0,-14V14L-10,6H-17Z', warna.kunyit, 2.2) + extra);
const jenisIkan = {
  seluang: ikan({ l: 14, t: 4, c: '#B9B78E', ekor: 'cagak', motif: g('M-6,-.5H7', '#6D7A5E', 1.6, 0.8) }),
  sapat: ikan({ l: 15, t: 9.5, c: '#A08F62', motif: garisIkan([-3, 2, 6], 6, '#5E5238', 1.7) + `<circle cx="1" cy="0" r="1.8" fill="${U}"/>` }),
  papuyu: ikan({ l: 17, t: 8, c: '#7C8350', perut: '#D9C27F', atas: p('M-8,-6L-6,-11L-3.5,-7.6L-1,-12L1.5,-7.6L4,-11L6,-6.4L9,-8L9,-4Z', '#566039') }),
  haruan: ikan({ l: 21, t: 6.4, c: '#5D5A45', atas: p('M-9,-5Q-6,-10 0,-9.4L10,-8Q13,-6 12,-3Z', '#46473A'), motif: [-7, -2, 3, 8].map((x) => p(`M${x},-4.8l3.6,0l-2.4,5l-2.6,-1z`, '#38392F', 0, 'opacity=".7"')).join('') }),
  baung: ikan({ l: 21, t: 6, c: '#8A7A5A', ekor: 'cagak', kumis: true, atas: p('M-7,-5L-4,-12L1,-5.6ZM7,-4Q10,-8 13,-2.6Z', '#66593F') }),
  tapah: ikan({ l: 25, t: 6.6, c: '#5F6B5A', perut: '#DCD6B8', ekor: 'cagak', kumis: true, atas: p('M-3,-6.4L0,-11L4,-6Z', '#454F45'), motif: p('M-4,6.6Q8,10 17,2.4L15,1.4Q6,6 -4,4.6Z', '#454F45', 1.2) }),
  patin: ikan({ l: 22, t: 7.6, c: '#7F989A', perut: '#F1EBDD', ekor: 'cagak', kumis: true, atas: p('M-6,-6.6L-3,-14L2,-7Z', '#5B7375') }),
};

const buahCabai = (x, y, s = 1, c = warna.bata) => `<g transform="translate(${x},${y}) scale(${s})">${p('M-4,-8C4,-8 6,0 2,7Q0,11 -5,13C-2,7 -4,3 -5,-2Q-7,-7 -4,-8Z', c)}${p('M-4.5,-7.5Q-2,-10.5 1.4,-7.4Q-1,-5.4 -4.5,-7.5Z', hijau, 1.2)}${g('M-1.6,-9q.4,-3 3,-4', U, 1.8)}${g('M1.6,-3q1.4,3 -.6,7', terang(c, 0.6), 1.3, 0.8)}</g>`;
const buahTerong = (x, y, s = 1) => `<g transform="translate(${x},${y}) scale(${s})">${p('M-3.4,-8C-2,-10 3,-10 4,-7C5,-2 9,2 8,8C7,14 -4,15 -6,8C-7,3 -4,-2 -3.4,-8Z', '#6E4A68')}${p('M-4.4,-6L-2,-11H2.6L5,-5.4L2.4,-7L.4,-4L-1.8,-7Z', hijau, 1.2)}${g('M.4,-11v-3', U, 2)}${g('M-2.6,2q-2,4 -.6,7', '#B58FA0', 1.6, 0.9)}</g>`;
const buahJagung = (x, y, s = 1) => { let b = ''; for (let i = 0; i < 5; i++) b += g(`M-4,${-9 + i * 4}q4,2 8,0`, '#A8721B', 1, 0.7); return `<g transform="translate(${x},${y}) scale(${s})">${p('M0,-15C6,-13 6.6,0 4.4,9H-4.4C-6.6,0 -6,-13 0,-15Z', warna.kunyit)}${b}${g('M-1.4,-14V6M2,-14V6', '#A8721B', 1, 0.7)}${p('M0,14C-9,12 -11,2 -8,-5C-5,0 -2,6 0,14Z', hijauMuda)}${p('M0,14C9,12 11,2 8,-5C5,0 2,6 0,14Z', hijau)}</g>`; };

// Tanaman: titik 0,0 menempel di tanah
const daun = (a, b, c, l = 1) => `M0,0Q${n(a * 1.4 * l)},${n(b * 0.3)} ${a},${b}Q${n(a * 0.2)},${n(b * 1.02)} 0,0Z|${c}`;
const rimbun = (y, d) => `<g transform="translate(0,${y})">${d.map((x) => { const [a, c] = x.split('|'); return p(a, c, 1.2); }).join('')}</g>`;
const tanaman = (isi, t) => () => { const k = new Kanvas(); k.b = [-22, -t, 22, 5]; k.mentah(isi); return k; };
const semakBuah = (buah) => g('M0,1V-18', U, 4) + g('M0,1V-18', hijau, 2) + rimbun(-3, [daun(-16, -9, hijauTua), daun(16, -9, hijauTua)]) + rimbun(-11, [daun(-15, -11, hijau), daun(15, -11, hijau)]) + rimbun(-17, [daun(-9, -13, hijauMuda), daun(9, -13, hijauMuda), daun(0, -16, hijauMuda)]) + buah;
const batangJagung = (t, buah) => g(`M0,1V${-t}`, U, 5) + g(`M0,1V${-t}`, hijauMuda, 2.8) + rimbun(-4, [daun(-17, -6, hijauTua, 0.7), daun(17, -9, hijauTua, 0.7)]) + rimbun(-t * 0.42, [daun(-16, -9, hijau, 0.7), daun(16, -8, hijau, 0.7)]) + rimbun(-t * 0.75, [daun(-12, -12, hijauMuda, 0.7), daun(12, -12, hijauMuda, 0.7)]) + buah;

const sprite = {
  ...jenisIkan,
  sandal: kotak(`<g transform="rotate(-24)">${p('M-17,-3C-18,-10 -7,-9 0,-6.4S16,-10 18,-1S6,7 0,5.4S-16,6 -17,-3Z', warna.sungai)}${p('M-15,-2.6C-15.6,-7.4 -7,-7 0,-4.4S14.6,-7.6 16,-1S6,4.6 0,3.4S-14.4,3 -15,-2.6Z', '#D8BE8C', 1)}${g('M-9,-1.6Q0,-9 7,-6.6M-9,-1.6Q-2,6 6,4', U, 4.4)}${g('M-9,-1.6Q0,-9 7,-6.6M-9,-1.6Q-2,6 6,4', warna.bata, 2.4)}</g>`),
  kain: kotak(p('M-21,-12Q-16,-17 -10.5,-13T0,-13T10.5,-13T21,-12L18.6,10Q14,6 9.4,10T0,10T-9.4,10T-18.6,10Z', warna.bata) + p('M10.5,-13Q16,-17 21,-12L18.6,10Q14,6 9.4,10Z', teduh(warna.bata, 0.22), 0) + g('M-18.6,-5l4.6,-4l4.7,4l4.7,-4l4.6,4l4.7,-4l4.7,4l4.6,-4l4.6,4', warna.kunyit, 2.2) + g('M-17.8,3l4.5,-4l4.4,4l4.5,-4l4.4,4l4.5,-4l4.4,4l4.5,-4l4.4,4', warna.beras, 1.8) + g('M-10.5,-12L-9.4,9M0,-12V9M10.5,-12L9.4,9', U, 1.2, 0.5) + g('M-21,-12Q-16,-17 -10.5,-13T0,-13T10.5,-13T21,-12L18.6,10Q14,6 9.4,10T0,10T-9.4,10T-18.6,10Z', U, 1.6) + p('M-14,13q2.4,3.2 0,4.8q-2.8,-1.2 0,-4.8zM5,14q2.4,3.2 0,4.8q-2.8,-1.2 0,-4.8z', '#9CC4C0', 1)),
  plastik: kotak(p('M-11,-5C-16,4 -16,13 -11,16Q0,19.5 11,16C16,13 16,4 11,-5L10,-17Q7.6,-19 5.4,-17L4,-7Q0,-3 -4,-7L-5.4,-17Q-7.6,-19 -10,-17Z', '#E4E8DF') + p('M4,17.4Q9,17 11,16C16,13 16,4 11,-5L10,-17Q8.4,-18.2 7.6,-17.8Q8,-6 10,2Q11,12 4,17.4Z', '#C3CDC6', 0) + g('M-11,-5C-16,4 -16,13 -11,16Q0,19.5 11,16C16,13 16,4 11,-5L10,-17Q7.6,-19 5.4,-17', U, 1.6) + g('M-8,1Q-9,8 -7,13M-2.6,1Q-3,9 -2,15M3,1Q4,9 3,14', warna.bata, 2.2) + g('M-9.4,-6Q-7,-3 -4,-7M9.4,-6Q7,-3 4,-7M-12,8l4,2M12,6l-4,3', U, 1.1, 0.6)),
  botol: kotak(`<g transform="rotate(52)">${p('M-7,-3Q-7,-8 -3,-11V-17H3V-11Q7,-8 7,-3V17Q7,20 4,20H-4Q-7,20 -7,17Z', '#7FA98C')}${p('M3,-11Q7,-8 7,-3V17Q7,20 4,20H1Q4,14 3.4,4T1,-11Z', '#5F8A70', 0)}${p('M-7,1H7V11H-7Z', warna.beras, 1.3)}${g('M-4,4.4H4M-4,7.6H2', U, 1.1, 0.6)}${p('M-4,-21H4V-16H-4Z', warna.bata, 1.4)}${g('M-4.4,-4V-1.6M-4.4,13.6V16', '#F4F1E2', 1.6)}</g>`),
  sampah: kotak(g('M-19,10Q-12,2 -7,9T5,12T19,9', U, 5) + g('M-19,10Q-12,2 -7,9T5,12T19,9', hijau, 2.8) + `<g transform="rotate(-14)">${p('M-9,-9V11Q0,16 9,11V-9Z', '#B3AC9A')}${p('M3,13.4Q7,12.6 9,11V-9H3Z', '#8E8877', 0)}${p('M-9,-1Q-5,-3 -3,1T-5,8Q-8,9 -9,7ZM4,3q4,-2 5,1v5q-4,1 -5,-6z', '#A9643A', 0)}${g('M-9,-4Q0,1 9,-4M-9,5.6Q0,10.6 9,5.6', U, 1.1, 0.6)}${g('M-9,-9V11Q0,16 9,11V-9', U, 1.6)}<ellipse cx="0" cy="-9" rx="9" ry="3.6" fill="#5B5145" stroke="${U}" stroke-width="1.6"/>${p('M-8.6,-10Q-13,-20 -4,-20.6Q4,-20 3,-12Q-3,-13.6 -8.6,-10Z', '#CFC9B8')}</g>` + g('M-16,12Q-6,18 2,14T17,14', U, 4.4) + g('M-16,12Q-6,18 2,14T17,14', hijauMuda, 2.4) + p('M12,8q6,-6 8,-1q-3,5 -8,1z', hijau, 1.2)),
  cabai: kotak(buahCabai(-5, 0, 1.15, campur(warna.bata, '#ffffff', 0.05)) + buahCabai(7, 1, 1.05)),
  terong: kotak(buahTerong(-1, 1, 1.15)), jagung: kotak(buahJagung(0, 1, 1.1)),
  bibitCabai: kotak(bungkusIsi(buahCabai)), bibitTerong: kotak(bungkusIsi(buahTerong)), bibitJagung: kotak(bungkusIsi(buahJagung)),
  bakul: kotak(g('M-13,-3C-12,-19 12,-19 13,-3', U, 5) + g('M-13,-3C-12,-19 12,-19 13,-3', '#C08D52', 2.6) + p('M-17,-4H17L13,15Q0,19 -13,15Z', '#C08D52') + g('M-15,2H15M-14.4,8H14.4', U, 1.1, 0.6) + g('M-9,-4L-7,16M-3,-4L-2,17M3,-4L2,17M9,-4L7,16', U, 1.1, 0.5) + p('M-18.5,-6H18.5V-2H-18.5Z', warna.kunyit)),
  gembor: kotak(g('M8,-8C20,-10 20,8 9,8', U, 4.8) + g('M8,-8C20,-10 20,8 9,8', '#6E9C8E', 2.4) + p('M-8,4L-20,-9L-17,-11L-8,-3Z', '#6E9C8E') + p('M-22.5,-7L-16,-14L-14,-11L-20.5,-4.6Z', warna.kunyit, 1.3) + p('M-9,-8H10L11,12Q0,16 -10,12Z', warna.sungai) + p('M-9,-8H10L10.4,-4H-9.2Z', '#6E9C8E', 1.2)),
  joran: kotak(g('M-14,17L15,-16', U, 5) + g('M-14,17L15,-16', '#C2A05E', 2.6) + g('M15,-16Q18,-6 14,3', U, 1.2) + `<circle cx="14" cy="6" r="3.6" fill="${warna.bata}" stroke="${U}" stroke-width="1.4"/>`),
  bantal: kotak(p('M-17,-7Q0,-12 17,-7Q20,1 17,10Q0,14 -17,10Q-20,1 -17,-7Z', warna.beras) + p('M-9,-9.4Q0,-10.6 9,-9.4L9,12Q0,13 -9,12Z', warna.sungai, 1.2) + g('M-5,-6l3,4l-3,4l3,4l-3,3M4,-6l3,4l-3,4l3,4l-3,3', warna.beras, 1.5)),
  pisangGoreng: kotak(p('M-19,8Q0,15 19,8Q14,17 0,17T-19,8Z', warna.beras) + p('M-15,8C-17,-2 -8,-9 -3,-8C-7,-3 -5,4 1,8Z', '#D08E3A') + p('M-5,8C-7,-3 3,-12 9,-10C5,-4 5,3 11,8Z', warna.kunyit) + p('M6,8C5,0 12,-6 17,-4C15,0 15,4 17,8Z', '#D08E3A') + g('M-11,2l1,2M0,-1l1.4,2M4,-5l1,2M10,2l1,2', '#8E5A1E', 1.6)),
  esTeh: kotak(p('M-9,-13H10L7.6,16H-6.6Z', '#E8DFC9') + p('M-8.2,-6H9.2L7.2,14.6H-6.2Z', '#B5642F', 0) + p('M-5,-5l5,-1l1,5l-5,1zM2,0l5,-2l1,5l-5,2z', '#E9C79A', 1) + g('M3,-12L8,-19', U, 4) + g('M3,-12L8,-19', warna.bata, 2) + g('M-9,-13H10L7.6,16H-6.6Z')),
  uang: kotak(p('M-18,-8L15,-13L18,7L-15,12Z', '#8FA070') + p('M-14,-5L12,-9L14,4L-12,8Z', '#B9C08F', 1) + `<circle cx="0" cy="-.5" r="4.4" fill="${warna.beras}" stroke="${U}" stroke-width="1.2"/>` + `<circle cx="12" cy="10" r="6" fill="${warna.kunyit}" stroke="${U}" stroke-width="1.5"/>`),
  bareng: kotak([[-8, 0, warna.sungai], [8, 2, warna.bata]].map(([x, y, c]) => p(`M${x - 9},${y + 15}C${x - 9},${y + 1} ${x + 9},${y + 1} ${x + 9},${y + 15}Z`, c) + `<circle cx="${x}" cy="${y - 6}" r="7" fill="#C98F63" stroke="${U}" stroke-width="1.6"/>` + p(`M${x - 7.4},${y - 6}C${x - 8},${y - 16} ${x + 8},${y - 16} ${x + 7.4},${y - 6}Q${x},${y - 10} ${x - 7.4},${y - 6}Z`, '#5A4238', 1.3)).join('')),
  bicara: kotak(p('M-17,-13H17V7H-2L-10,15V7H-17Z', warna.beras) + g('M-10,-6H10M-10,0H4', U, 2.2)),
  rumah: kotak(p('M-13,-2H13V15H-13Z', '#6E9C8E') + p('M-19,0L-9,-15H9L19,0Z', warna.bata) + p('M-4,15V4H4V15Z', warna.beras, 1.3) + g('M-14,-7H14', U, 1.1, 0.5)),
  palu: kotak(g('M-12,15L6,-6', U, 7) + g('M-12,15L6,-6', '#C2905A', 4) + p('M-4,-12L6,-17L17,-5L12,2L7,-3L3,-2Z', '#8C9A92')),
  baju: kotak(p('M-8,-14Q0,-8 8,-14L18,-7L13,2L10,0V15H-10V0L-13,2L-18,-7Z', warna.sungai) + g('M-5,-6q-3,3 0,6t0,6t0,6M5,-6q-3,3 0,6t0,6t0,6', warna.beras, 1.8)),
  buku: kotak(p('M-15,-15H11Q15,-15 15,-11V16H-11Q-15,16 -15,12Z', '#8A5A3A') + p('M-11,-11H12V11H-11Z', warna.beras, 1.3) + g('M-7,-6H8M-7,-1H8M-7,4H3', U, 1.6)),
  suara: corong(g('M6,-7Q11,0 6,7', U, 2.6) + g('M11,-12Q19,0 11,12', U, 2.6)),
  nada: kotak(g('M-6,10V-12L11,-15V6', U, 3.4) + g('M-6,-8L11,-11', U, 4) + `<ellipse cx="-10" cy="11" rx="5.6" ry="4.4" fill="${warna.bata}" stroke="${U}" stroke-width="2"/><ellipse cx="7" cy="7" rx="5.6" ry="4.4" fill="${warna.bata}" stroke="${U}" stroke-width="2"/>`),
  alam: kotak(p('M-14,12C-16,-6 -2,-15 15,-14C16,3 6,15 -14,12Z', hijau, 2) + g('M-17,16Q-6,4 9,-8M-6,5.5V-3M1,-1.5H9', U, 1.8)),
  roda: kotak([0, 45, 90, 135].map((a) => `<rect x="-4" y="-17" width="8" height="34" rx="1.5" fill="${warna.kunyit}" stroke="${U}" stroke-width="2" transform="rotate(${a})"/>`).join('') + `<circle r="11.5" fill="${warna.kunyit}" stroke="${U}" stroke-width="2"/>` + [0, 45, 90, 135].map((a) => `<rect x="-3" y="-15" width="6" height="30" fill="${warna.kunyit}" transform="rotate(${a})"/>`).join('') + `<circle r="5" fill="${warna.beras}" stroke="${U}" stroke-width="2"/>`),
  peta: kotak(p('M-17,-11L-6,-15L6,-11L17,-15V11L6,15L-6,11L-17,15Z', warna.beras, 2) + p('M-17,3Q-8,-3 0,4T17,1V11L6,15L-6,11L-17,15Z', warna.sungai, 0) + g('M-17,-11L-6,-15L6,-11L17,-15V11L6,15L-6,11L-17,15ZM-6,-15V11M6,-11V15', U, 1.6)),
  layar: kotak(g('M-16,-5V-13H-7M7,-13H16V-5M16,5V13H7M-7,13H-16V5', U, 3.4) + p('M-8,-6H8V6H-8Z', warna.sungai, 1.8)),
  jukungKecil: kotak(p('M-20,-5Q-10,3 0,3T20,-5Q15,13 8,13H-8Q-15,13 -20,-5Z', '#9A6540') + g('M-18,0Q0,12 18,0', warna.kunyit, 2) + g('M6,-15L-4,8', U, 3)),
  pelampung: () => { const k = new Kanvas(); k.b = [-7, -14, 7, 5]; k.mentah(g('M0,-6V-12', U, 2.4) + p('M-4.6,0A4.6,5 0 0 1 4.6,0Z', warna.bata, 1.3) + p('M-4.6,0A4.6,3.4 0 0 0 4.6,0Z', warna.beras, 1.3)); return k; },
  tunas: tanaman(rimbun(0, [daun(-8, -8, hijau), daun(8, -8, hijau), daun(0, -10, hijauMuda)]), 14),
  cabai2: tanaman(rimbun(-3, [daun(-13, -8, hijauTua), daun(13, -8, hijauTua), daun(-8, -14, hijau), daun(8, -14, hijau), daun(0, -17, hijauMuda)]), 26),
  cabai3: tanaman(semakBuah(buahCabai(-9, -11, 0.62) + buahCabai(8, -15, 0.62) + buahCabai(1, -7, 0.62)), 38),
  terong2: tanaman(rimbun(-3, [daun(-16, -5, hijauTua, 1.2), daun(16, -5, hijauTua, 1.2), daun(-10, -14, hijau, 1.3), daun(10, -14, hijau, 1.3), daun(0, -15, hijauMuda)]), 26),
  terong3: tanaman(semakBuah(buahTerong(-8, -9, 0.72) + buahTerong(8, -11, 0.72)), 38),
  jagung2: tanaman(batangJagung(26, ''), 44),
  jagung3: tanaman(batangJagung(44, buahJagung(6, -21, 0.62) + g('M0,-44l-5,-9M0,-44l0,-12M0,-44l5,-9', U, 3.6) + g('M0,-44l-5,-9M0,-44l0,-12M0,-44l5,-9', warna.kunyit, 1.8)), 62),
};
function bungkusIsi(buah) {
  return p('M-11,-13L-8,-15.5L-5,-13L-2,-15.5L1,-13L4,-15.5L7,-13L10,-15.5L11,-13V16H-11Z', '#D8BE8C') + p('M-11,-9H11V-6H-11Z', warna.sungai, 1.1) + buah(0, 5, 0.62);
}
module.exports = { sprite };
