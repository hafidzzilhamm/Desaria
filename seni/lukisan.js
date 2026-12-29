// Lukisan cerita, dilihat dari samping. Orang di jukung utama digambar oleh game
// supaya tampilannya mengikuti pilihan pemain.
const { warna, campur, acak, n } = require('./dasar');
const { separuh } = require('./orang');
const BATAS = '<!--lapis-->'; // pemisah lapisan, dipakai trailer supaya tiap lapis bisa bergerak sendiri
const LEBAR = 1200, TINGGI = 900, U = warna.ulin;
const p = (d, isi, tebal = 4, garis = U) => `<path d="${d}" fill="${isi}" stroke="${tebal ? garis : 'none'}" stroke-width="${tebal}" stroke-linejoin="round" stroke-linecap="round"/>`;
const g = (d, w = U, tebal = 4, op = 1) => `<path d="${d}" fill="none" stroke="${w}" stroke-width="${tebal}" stroke-linecap="round" stroke-linejoin="round" opacity="${op}"/>`;

// Tepi bergelombang dari kiri ke kanan, ditutup sampai ke bawah
function lapis(y, tinggi, r, c, langkah = 150) {
  let d = `M-20,${y}`;
  for (let x = -20; x < LEBAR + langkah; x += langkah) d += `Q${n(x + langkah / 2)},${n(y - tinggi * (0.3 + r()))} ${x + langkah},${n(y + (r() - 0.5) * tinggi * 0.4)}`;
  return p(`${d}V${TINGGI + 20}H-20Z`, c, 0);
}
function langit(pita, r) {
  return `<rect width="${LEBAR}" height="${TINGGI}" fill="${pita[0]}"/>` + pita.slice(1).map((c, i) => lapis(90 + (i * 340) / (pita.length - 1), 26, r, c, 240)).join('');
}
const matahari = (x, y, R, c, halo) => [2.5, 1.75, 1.3].map((s, i) => `<circle cx="${x}" cy="${y}" r="${R * s}" fill="${halo}" opacity="${0.16 + i * 0.1}"/>`).join('') + `<circle cx="${x}" cy="${y}" r="${R}" fill="${c}"/>`;
const awan = (x, y, s, c) => p(`M${x - 90 * s},${y}Q${x - 70 * s},${y - 16 * s} ${x - 40 * s},${y - 14 * s}Q${x - 14 * s},${y - 34 * s} ${x + 20 * s},${y - 18 * s}Q${x + 60 * s},${y - 24 * s} ${x + 104 * s},${y}Z`, c, 0);
function nyiur(x, y, t, c, r) {
  const c0 = (r() - 0.5) * t * 0.35, px = x + c0, py = y - t;
  let s = g(`M${x},${y}Q${n(x + c0 * 0.2)},${n(y - t * 0.6)} ${n(px)},${n(py)}`, c, Math.max(4, t * 0.055));
  for (let i = 0; i < 9; i++) { const a = -Math.PI * (0.02 + i * 0.12), R = t * (0.36 + r() * 0.1), ex = px + Math.cos(a) * R, ey = py + Math.sin(a) * R * 0.75 + t * 0.12; s += p(`M${n(px)},${n(py)}Q${n((px + ex) / 2)},${n(Math.min(py, ey) - t * 0.14)} ${n(ex)},${n(ey)}Q${n((px + ex) / 2)},${n(Math.min(py, ey) - t * 0.02)} ${n(px)},${n(py)}Z`, c, 0); }
  return s;
}
function hutan(y, tinggi, c, r) {
  let s = lapis(y, tinggi, r, c, 74);
  for (let i = 0; i < 9; i++) s += nyiur(r() * LEBAR, y + 8, tinggi * (1.6 + r() * 1.1), c, r);
  return s;
}
// Rumah panggung di tepi air. `tinggi` untuk atap Bubungan Tinggi.
function rumah(x, y, s, c, atap, nyala, tinggi) {
  const q = (d, isi, t = 3) => p(d, isi, t);
  let o = '';
  for (let i = 0; i <= 4; i++) o += g(`M${x + (i * 34 - 68) * s},${y}V${y - 40 * s}`, U, 7 * s);
  o += q(`M${x - 78 * s},${y - 34 * s}H${x + 78 * s}V${y - 44 * s}H${x - 78 * s}Z`, campur(c, U, 0.35)) + q(`M${x - 66 * s},${y - 44 * s}H${x + 66 * s}V${y - 92 * s}H${x - 66 * s}Z`, c);
  for (const a of [-44, 26]) o += q(`M${x + a * s},${y - 56 * s}h${20 * s}v${-24 * s}h${-20 * s}Z`, nyala ? warna.kunyit : '#33403C', 2.4);
  o += q(`M${x - 10 * s},${y - 44 * s}v${-38 * s}h${20 * s}v${38 * s}Z`, campur(c, U, 0.5), 2.4);
  if (tinggi) {
    o += q(`M${x - 88 * s},${y - 84 * s}L${x - 34 * s},${y - 118 * s}H${x + 34 * s}L${x + 88 * s},${y - 84 * s}Z`, campur(atap, '#ffffff', 0.08)) + q(`M${x - 38 * s},${y - 112 * s}L${x - 5 * s},${y - 212 * s}H${x + 5 * s}L${x + 38 * s},${y - 112 * s}Z`, atap);
    o += g(`M${x - 5 * s},${y - 212 * s}l${-9 * s},${-18 * s}M${x + 5 * s},${y - 212 * s}l${9 * s},${-18 * s}`, warna.kunyit, 5 * s);
  } else o += q(`M${x - 84 * s},${y - 86 * s}L${x - 52 * s},${y - 134 * s}H${x + 52 * s}L${x + 84 * s},${y - 86 * s}Z`, atap) + g(`M${x - 66 * s},${y - 110 * s}H${x + 66 * s}`, U, 2, 0.4);
  return o;
}
function air(y, pita, kilau, r) {
  let s = pita.map((c, i) => (i ? lapis(y + (i * (TINGGI - y)) / pita.length, 12, r, c, 190) : `<rect y="${y}" width="${LEBAR}" height="${TINGGI - y}" fill="${c}"/>`)).join('');
  for (let i = 0; i < 90; i++) {
    const t = r() ** 1.4, yy = y + 8 + t * (TINGGI - y), w = 24 + t * 130 * r(), x = r() * LEBAR;
    s += p(`M${n(x - w)},${n(yy)}Q${n(x)},${n(yy - 3 - t * 5)} ${n(x + w)},${n(yy)}Q${n(x)},${n(yy + 3 + t * 5)} ${n(x - w)},${n(yy)}Z`, kilau[i % kilau.length], 0).replace('/>', ' opacity=".5"/>');
  }
  return s;
}
const pantulan = (x, y, w, t, c, op = 0.35) => Array.from({ length: 9 }, (_, i) => { const l = w * (1 - i * 0.075) * (i % 2 ? 0.8 : 1), yy = y + (i * t) / 9; return `<ellipse cx="${x + (i % 2 ? 9 : -7)}" cy="${yy}" rx="${l}" ry="${t / 24}" fill="${c}" opacity="${op}"/>`; }).join('');

// Jukung dari samping. y adalah bibir perahu di tengah.
function jukung(x, y, l, c = '#8A5A3A', lis = warna.kunyit) {
  const h = l * 0.13;
  return pantulan(x, y + h * 1.12, l * 0.94, h * 1.5, '#23403F')
    + p(`M${x - l * 1.08},${y - h * 0.95}Q${x - l * 0.7},${y - h * 0.02} ${x},${y}Q${x + l * 0.7},${y - h * 0.02} ${x + l * 1.08},${y - h * 0.95}Q${x + l * 0.86},${y + h * 0.95} ${x + l * 0.52},${y + h * 1.12}H${x - l * 0.52}Q${x - l * 0.86},${y + h * 0.95} ${x - l * 1.08},${y - h * 0.95}Z`, c, 5)
    + g(`M${x - l * 1.03},${y - h * 0.66}Q${x - l * 0.7},${y + h * 0.26} ${x},${y + h * 0.28}Q${x + l * 0.7},${y + h * 0.26} ${x + l * 1.03},${y - h * 0.66}`, lis, 7)
    + g(`M${x - l * 0.82},${y + h * 0.42}Q${x},${y + h * 0.78} ${x + l * 0.82},${y + h * 0.42}`, U, 2.5, 0.45);
}
function muatan(x, y, l, isi, r) { // tumpukan dagangan di atas bibir perahu
  let s = '';
  isi.forEach((c, i) => {
    const bx = x + (i - (isi.length - 1) / 2) * l * 0.3, R = l * 0.05;
    for (const [a, b] of [[-1.5, 0], [0, 0], [1.5, 0], [-0.75, -1.4], [0.75, -1.4], [0, -2.7]]) s += `<circle cx="${n(bx + a * R)}" cy="${n(y - l * 0.055 + b * R)}" r="${n(R * (0.92 + r() * 0.16))}" fill="${c}" stroke="${U}" stroke-width="2.6"/>`;
    s += p(`M${n(bx - R * 3)},${n(y - l * 0.045)}H${n(bx + R * 3)}L${n(bx + R * 2.2)},${n(y + l * 0.05)}H${n(bx - R * 2.2)}Z`, '#C08D52', 3);
  });
  return s;
}
const tanggui = (x, y, s) => p(`M${x - 27 * s},${y}Q${x - 14 * s},${y - 15 * s} ${x},${y - 18 * s}Q${x + 14 * s},${y - 15 * s} ${x + 27 * s},${y}Q${x},${y + 7 * s} ${x - 27 * s},${y}Z`, '#D9B878', 1.8 * s) + g(`M${x},${y - 18 * s}L${x - 15 * s},${y + 2 * s}M${x},${y - 18 * s}L${x + 1 * s},${y + 3 * s}M${x},${y - 18 * s}L${x + 16 * s},${y + 2 * s}`, U, 0.9 * s, 0.5);
// Pedagang: orang separuh badan di jukungnya
function pedagang(x, y, s, lap, w, isi, r, balik) {
  const l = 74 * s;
  return `<g transform="translate(${x + (balik ? 30 : -30) * s},${y + 20 * s}) scale(${balik ? -s : s},${s})">${separuh(...lap, ...w)}</g>` + tanggui(x + (balik ? 30 : -30) * s, y - 38 * s, s)
    + muatan(x + (balik ? -14 : 14) * s, y, l, isi, r) + jukung(x, y, l, campur('#8A5A3A', U, r() * 0.35), [warna.kunyit, warna.beras, warna.bata][Math.floor(r() * 3)]);
}
const bungkus = (s) => `<svg xmlns="http://www.w3.org/2000/svg" width="${LEBAR}" height="${TINGGI}" viewBox="0 0 ${LEBAR} ${TINGGI}">${s}</svg>`;

function pulang() {
  const r = acak(12), y = 430;
  let s = langit(['#35565A', '#4F7270', '#7E9484', '#C2A878', '#E9BC72'], r) + matahari(820, 392, 44, '#FBE3A4', '#F3C56C') + awan(300, 190, 1.5, '#6D8780') + awan(930, 150, 1.1, '#5F7C79') + awan(610, 262, 1.2, '#B7A67E') + BATAS;
  s += hutan(y, 60, '#8E9A72', r) + hutan(y + 6, 44, '#5F7D66', r) + BATAS;
  s += air(y, ['#D9B374', '#A5A67E', '#6E9384', '#4B7A74', '#3A6462'], ['#F6DC9C', '#8FB0A0', '#345A5A'], r) + pantulan(820, y + 14, 74, 190, '#FBE3A4', 0.5) + BATAS;
  s += rumah(170, y + 26, 0.86, '#6E7F68', '#5C4640', true) + rumah(345, y + 22, 0.98, '#8B6A4A', '#6B4A3E', true, true) + rumah(1050, y + 28, 0.95, '#7A6A55', '#5C4640', true) + nyiur(80, y + 22, 230, '#3E5A48', r) + nyiur(480, y + 14, 180, '#4A6A52', r) + nyiur(1150, y + 24, 250, '#3E5A48', r) + BATAS;
  // Kelotok: perahu bermotor beratap
  const x = 600, b = 520;
  s += p(`M${x + 6},${b - 128}H${x + 262}L${x + 280},${b - 108}H${x - 12}Z`, '#6E9C8E', 5);
  for (const a of [14, 96, 178, 256]) s += g(`M${x + a},${b - 106}V${b + 6}`, U, 12) + g(`M${x + a},${b - 106}V${b + 6}`, '#B98B52', 6);
  s += p(`M${x + 20},${b - 104}H${x + 250}V${b - 84}Q${x + 135},${b - 66} ${x + 20},${b - 84}Z`, warna.bata, 3) + muatan(x + 176, b, 190, ['#93AD58', warna.kunyit, warna.bata], r);
  s += jukung(x, b, 350, '#7C5442', warna.beras);
  return bungkus(s);
}
function kenangan() {
  const r = acak(31), y = 436;
  let s = langit(['#C98A52', '#D9A05E', '#E8BA76', '#F1D08F', '#F7E0AC'], r) + matahari(600, 400, 92, '#FFF1C6', '#FBD98E') + awan(250, 170, 1.7, '#DDA766') + awan(960, 220, 1.4, '#E3B574') + BATAS;
  s += hutan(y, 54, '#C79A5E', r) + hutan(y + 6, 36, '#A67B4C', r) + rumah(1030, y + 24, 0.9, '#A97B4E', '#7E553B', false, true) + nyiur(140, y + 18, 250, '#8A6440', r) + nyiur(210, y + 22, 190, '#936C45', r) + BATAS;
  s += air(y, ['#F3D595', '#DDB472', '#C1955A', '#A37A4B', '#8A6440'], ['#FFF0C2', '#E8BE7C', '#8A6440'], r) + pantulan(600, y + 10, 120, 80, '#FFF6D8', 0.55) + BATAS;
  for (const [x, yy, k] of [[250, 474, 0.42], [900, 468, 0.36], [420, 462, 0.28]]) s += jukung(x, yy, 190 * k * 1.3, '#8A6440', '#E8BE7C');
  s += BATAS;
  s += muatan(600, 520, 200, ['#D6A24C', '#C98A52'], r) + jukung(600, 520, 330, '#B9834E', '#FBE3A4');
  return bungkus(s);
}
function pasar() {
  const r = acak(58), y = 392, kulitBaju = ['#CF6A42', '#EDB24A', '#5E9A92', '#93AD58', '#F7EEDB'];
  let s = langit(['#6E8F8C', '#A7A98A', '#E0B777', '#F0BE6C', '#F6D28A'], r) + matahari(330, 330, 62, '#FFF0C0', '#F9CF7C') + awan(820, 130, 1.8, '#C7AE80') + awan(480, 200, 1.2, '#D9B57C') + awan(1060, 230, 1.3, '#E6BE80') + BATAS;
  s += hutan(y, 58, '#93A070', r) + hutan(y + 6, 40, '#66845A', r) + rumah(1010, y + 24, 1, '#A8713F', '#7B4636', false, true) + rumah(820, y + 18, 0.72, '#7E9A7A', '#8A5138') + rumah(130, y + 20, 0.8, '#D9AE5E', '#6B4A3E') + nyiur(1130, y + 22, 230, '#4F6E4C', r) + nyiur(700, y + 14, 170, '#5A7A54', r) + BATAS;
  s += air(y, ['#F0C47A', '#C2AC7C', '#86A088', '#568680', '#3F7470'], ['#FBE3A4', '#A9C2AE', '#37605F'], r) + pantulan(330, y + 12, 100, 210, '#FFF0C0', 0.5) + BATAS;
  const lap = [[1, 8, 16], [0, 4, 9], [1, 6, 16], [2, 6, 17], [1, 8, 15], [0, 6, 11], [1, 5, 16]], buah = [[warna.bata, warna.kunyit], ['#93AD58', warna.bata], ['#F0C84E', '#93AD58'], ['#8C5A78', warna.kunyit]];
  const letak = [[480, 432, 0.62], [690, 436, 0.66], [250, 446, 0.72], [900, 450, 0.78], [1120, 486, 1.05], [70, 500, 1.1], [1040, 610, 1.5], [165, 620, 1.55]];
  letak.forEach(([x, yy, k], i) => { s += pedagang(x, yy, k, lap[i % lap.length], [kulitBaju[(i * 2) % 5], kulitBaju[(i + 1) % 5]], buah[i % 4], r, i % 2); if (i === 5) s += BATAS; });
  s += BATAS;
  s += muatan(600, 530, 210, ['#F0C84E', '#93AD58'], r) + jukung(600, 530, 350, '#9A6540', warna.kunyit);
  return bungkus(s);
}
// Buku tulis Abah di lantai papan, diterangi lampu
function buku(kiri, kanan) {
  const r = acak(9);
  let s = `<rect width="${LEBAR}" height="${TINGGI}" fill="#6B4733"/>`;
  for (let i = 0; i < 8; i++) { s += p(`M0,${i * 116}H${LEBAR}V${i * 116 + 112}H0Z`, campur('#7D5338', U, r() * 0.35), 4); for (let j = 0; j < 5; j++) { const x = r() * LEBAR, yy = i * 116 + 14 + r() * 84; s += g(`M${n(x)},${n(yy)}q${n(60 + r() * 90)},${n((r() - 0.5) * 14)} ${n(170 + r() * 160)},0`, U, 2.4, 0.35); } }
  s += `<ellipse cx="600" cy="360" rx="620" ry="430" fill="#E3A32B" opacity=".14"/><ellipse cx="600" cy="350" rx="430" ry="300" fill="#FFE2A0" opacity=".16"/>`;
  s += `<g transform="rotate(-2 600 360)">` + p('M206,140H994V588H206Z', '#5C3B2C', 6) + p('M222,150Q420,122 598,156V572Q420,540 222,570Z', '#F1E3C2', 4) + p('M978,150Q780,122 602,156V572Q780,540 978,570Z', '#F7ECD0', 4) + `<path d="M560,146Q600,160 640,146V566Q600,580 560,566Z" fill="${U}" opacity=".12"/>`;
  const baris = (x, isi) => { for (let i = 0; i < 9; i++) s += g(`M${x},${190 + i * 41}Q${x + 150},${184 + i * 41} ${x + 312},${192 + i * 41}`, '#8FB0A0', 1.6, 0.8); isi.forEach((t, i) => { s += `<text x="${x + 8 + ((i * 37) % 11)}" y="${183 + i * 41}" font-family="Averia" font-size="25" fill="#35454F" transform="rotate(${(i % 3) - 1} ${x} ${183 + i * 41})">${t}</text>`; }); };
  baris(250, kiri); baris(636, kanan);
  s += '</g>' + p('M1010,470L1150,440L1172,560L1034,590Z', '#EFE3C6', 4) + p('M1024,484L1140,459L1156,536L1040,560Z', '#B99464', 2.4) + [[1062, 512, 1], [1112, 502, 1], [1088, 522, 0.7]].map(([x, yy, k]) => p(`M${x - 17 * k},${yy + 32 * k}q${2 * k},${-22 * k} ${17 * k},${-22 * k}t${17 * k},${19 * k}z`, '#7A5A42', 2) + `<circle cx="${x}" cy="${yy}" r="${10 * k}" fill="#E9CFA0" stroke="${U}" stroke-width="2"/>`).join('') + g('M60,520L176,330', U, 18) + g('M60,520L176,330', warna.kunyit, 10) + g('M52,533L62,517', U, 10);
  return bungkus(s);
}
const lukisan = [pulang, kenangan, pasar,
  () => buku(['Hujan dari subuh.', 'Cabai batal dipanen.', '', 'Anakku belum nelepon.', 'Mungkin sibuk.', 'Tidak apa-apa.'], ['Bibit cabai, 6 bungkus', 'Bayar Acil Imah', 'Tambal atap', '', 'Kalau buku ini sampai', 'ke anakku, kebunnya', 'jangan dibiarkan mati.']),
  () => buku(['Hari ini aku melihat', 'Darman di jalan.', 'Aku belok ke kebun karet.', '', 'Besok aku minta maaf.', '', 'Besok saja.', 'Besok.'], ['Besok.', 'Besok.', 'Besok.', 'Besok.', 'Besok.', 'Besok.', 'Besok.', 'Besok.', 'Besok.'])];
module.exports = { LEBAR, TINGGI, BATAS, lukisan };
