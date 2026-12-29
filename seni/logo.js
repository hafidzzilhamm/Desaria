// Logo DESARIA. Huruf digambar tangan seperti pahatan papan ulin,
// A terakhir beratap Bubungan Tinggi, garis bawah berbentuk jukung.
const { warna } = require('./dasar');
const HURUF = [
  [0, 'M0,2L48,0L73,25L71,76L46,101L-1,99ZM25,22L25,79L38,77L47,66L48,35L38,23Z'],
  [84, 'M1,0L60,-2L55,23L26,22L25,39L50,37L47,60L25,60L25,78L59,75L62,100L0,101Z'],
  [153, 'M18,-1L63,1L58,27L31,22L25,29L29,37L55,45L68,60L65,85L49,101L4,100L6,74L33,79L41,75L42,68L36,62L11,53L-1,38L2,15Z'],
  [228, 'M27,1L53,-1L81,100L55,101L50,81L30,82L25,100L-2,99ZM40,29L32,61L47,60Z'],
  [317, 'M0,0L47,-1L66,16L65,43L52,56L73,99L45,101L30,65L25,65L25,100L-1,101ZM25,21L25,45L38,44L42,38L42,26L37,20Z'],
  [398, 'M0,1L26,-1L25,100L-1,101Z'],
  // Atap curam, tritis melebar, dua tiang, satu lantai
  [434, 'M43,-66L50,-52L57,-66L62,-61L56,-42L73,8L104,34L95,43L79,38L85,100L60,101L57,79L43,79L40,100L15,99L21,38L5,43L-4,34L27,8L44,-42L38,-61ZM50,4L43,33L43,58L57,58L57,33Z'],
];
const JUKUNG = 'M-22,112C60,136 420,140 560,102C540,136 470,151 268,152C90,152 8,138 -22,112Z';
const RIAK = 'M96,166q60,8 130,7M258,175q70,1 118,-6';
const huruf = (isi, extra = '') => HURUF.map(([x, d]) => `<path transform="translate(${x})" d="${d}" fill="${isi}" fill-rule="evenodd" ${extra}/>`).join('');
const kotak = 'viewBox="-40 -84 620 276" width="620" height="276"';
const svg = (isi, k = kotak) => `<svg xmlns="http://www.w3.org/2000/svg" ${k}>${isi}</svg>`;

// Versi utama di atas latar terang
const utama = () => svg(huruf(warna.ulin) + `<path d="${JUKUNG}" fill="${warna.bata}"/><path d="${RIAK}" fill="none" stroke="${warna.sungai}" stroke-width="5" stroke-linecap="round"/>`);
const satuWarna = (c = '#000000') => svg(huruf(c) + `<path d="${JUKUNG}" fill="${c}"/>`);
// Versi untuk di atas gambar permainan: papan timbul
function permainan() {
  const tepi = `stroke="${warna.ulin}" stroke-width="13" stroke-linejoin="round"`;
  const j = (isi, e = '') => `<path d="${JUKUNG}" fill="${isi}" ${e}/>`;
  return svg(`<g transform="translate(0,7)">${huruf(warna.ulin, tepi)}${j(warna.ulin, tepi)}</g>${huruf(warna.ulin, tepi)}${j(warna.ulin, tepi)}`
    + `<g transform="translate(0,3)">${huruf('#C9A36B')}</g>${huruf(warna.beras)}${j(warna.bata)}<path d="M-6,119C80,137 420,140 545,112" fill="none" stroke="${warna.kunyit}" stroke-width="4" stroke-linecap="round"/>`);
}
// Ikon: hanya huruf A beratap
const ikon = () => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256"><rect width="256" height="256" fill="${warna.kunyit}"/><g transform="translate(50,94) scale(1.18)"><g transform="translate(16,0)"><path d="${HURUF[6][1]}" fill="${warna.ulin}" fill-rule="evenodd"/></g></g><path d="M22,212C80,226 176,226 234,206C214,236 176,242 128,242C76,242 40,236 22,212Z" fill="${warna.bata}"/></svg>`;
// Android memotong ikon menjadi bulat, jadi gambarnya dikecilkan ke tengah
const ikonAman = () => ikon().replace(/(<rect[^>]*>)(.*)<\/svg>/, '$1<g transform="translate(38,34) scale(.7)">$2</g></svg>');
module.exports = { utama, satuWarna, permainan, ikon, ikonAman };
