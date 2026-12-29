// Menyimpan semua berkas game di perangkat, supaya DESARIA bisa dimainkan tanpa internet.
// VERSI dan BERKAS diisi oleh bangun.sh.
const VERSI = 'desaria-1373421157';
const BERKAS = ['./', 'desaria.wasm?v=1373421157', 'gl.js?v=1373421157', 'bahasa.js?v=1373421157', 'bareng.js?v=1373421157', 'suara.js?v=1373421157', 'simpanan.js?v=1373421157', 'jembatan.js?v=1373421157', 'aplikasi.webmanifest', 'huruf.ttf', 'logo.svg', 'ikon.png', 'suara/ayam.wav', 'suara/burung1.wav', 'suara/burung2.wav', 'suara/burung3.wav', 'suara/colek.wav', 'suara/dapat.wav', 'suara/gigit.wav', 'suara/gong.wav', 'suara/goreng.wav', 'suara/guntur.wav', 'suara/hujan.mp3', 'suara/huruf.wav', 'suara/itik.wav', 'suara/jangkrik.wav', 'suara/kampung.mp3', 'suara/klik.wav', 'suara/kodok.wav', 'suara/koin.wav', 'suara/langkah.wav', 'suara/lempar.wav', 'suara/lepas.wav', 'suara/malam.mp3', 'suara/meleset.wav', 'suara/palu.wav', 'suara/panen.wav', 'suara/papan.wav', 'suara/petik.wav', 'suara/sapa.wav', 'suara/siram.wav', 'suara/sungai.mp3', 'suara/tanam.wav', 'suara/tidur.wav'];
const TUNGGU = 4000; // sesudah ini halaman dibuka dari simpanan

self.addEventListener('install', (e) => {
  const ambil = BERKAS.map((b) => new Request(b, { cache: 'no-cache' }));
  e.waitUntil(caches.open(VERSI).then((c) => c.addAll(ambil)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', (e) => {
  const lama = (n) => n.startsWith('desaria-') && n !== VERSI;
  e.waitUntil(caches.keys().then((semua) => Promise.all(semua.filter(lama).map((n) => caches.delete(n)))).then(() => self.clients.claim()));
});
self.addEventListener('fetch', (e) => {
  const u = new URL(e.request.url);
  // Halaman studi kasus dan alamat lain tidak diurus di sini
  if (e.request.method !== 'GET' || u.origin !== location.origin || u.pathname.includes('/studi/')) return;
  if (e.request.mode === 'navigate') return e.respondWith(halaman(e.request));
  e.respondWith(caches.match(e.request).then((ada) => ada || fetch(e.request)));
});

/** Halaman terbaru kalau ada internet, supaya versi baru langsung kelihatan. */
async function halaman(minta) {
  const simpanan = await caches.match('./');
  const jaringan = fetch(minta);
  if (!simpanan) return jaringan;
  const lambat = new Promise((ya) => setTimeout(ya, TUNGGU, simpanan));
  return Promise.race([jaringan.then((r) => (r.ok ? r : simpanan)), lambat]).catch(() => simpanan);
}
