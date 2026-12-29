// Gambar untuk halaman studi kasus di web/studi/. Jalankan: node seni/studi.js
const fs = require('fs'), path = require('path');
const { warna, Kanvas } = require('./dasar'), { rumahAyah3 } = require('./bangunan'), { sprite } = require('./alam');
const { LAPISAN, kali, L, T, CX, CY } = require('./orang');
const tulis = (nama, isi) => fs.writeFileSync(path.join(__dirname, '../web/studi', nama), isi);

tulis('rumah.svg', rumahAyah3().svg().isi);
tulis('jukung.svg', sprite.jukungBaru().svg().isi);

// Satu balok untuk tiap warna: sisi atas dan kiri kena matahari, sisi kanan teduh
for (const [nama, c] of Object.entries(warna)) {
  const k = new Kanvas();
  k.balok(0, 0, 1.5, 1.5, 0, 1, c);
  tulis(`${nama}.svg`, k.svg().isi);
}

const orang = (lapisan) => lapisan.map(([n, c]) => (c ? kali(LAPISAN[n](0, false), c) : LAPISAN[n](0, false))).join('');
const lembar = (daftar) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 6 ${L * daftar.length} ${T - 6}">${daftar.map((l, i) => `<g transform="translate(${i * L + CX},${CY})">${orang(l)}</g>`).join('')}</svg>`;
// Baju dan rambut disimpan abu-abu, lalu diwarnai di game
tulis('lapisan.svg', lembar([[[5]], [[14]], [[1], [5, warna.kunyit], [14, '#453634']], [[1], [5, '#8CA653'], [14, '#8A4A34']]]));
tulis('tuan.svg', lembar([[[1], [6, warna.bata], [14, '#5A4238']]]));
tulis('tamu1.svg', lembar([[[0], [4, warna.kunyit], [9, '#453634']]]));
tulis('tamu2.svg', lembar([[[1], [8, '#8CA653'], [16, warna.beras]]]));
tulis('tamu3.svg', lembar([[[0], [7, '#5E8F88'], [11, '#5A4238']]]));
