// Kode simpanan untuk pindah HP, dan memasang game di layar utama.
// Kodenya simpanan yang dipadatkan. "D1" memakai gzip, "D0" tanpa pemadatan untuk browser lama.
(() => {
  const el = (id) => document.getElementById(id);
  const formKode = el('form-simpanan'), formPasang = el('form-pasang');
  const info = el('info-simpanan'), masukan = el('kode-masuk'), pakai = el('pakai-kode');
  let kode = '', siap = null; // siap: simpanan dari kode yang sudah dibaca, menunggu ditekan sekali lagi

  // ---- Kode ----
  const alir = (isi, lewat) => new Response(new Blob([isi]).stream().pipeThrough(lewat)).arrayBuffer();
  const keTeks = (bait) => btoa(Array.from(new Uint8Array(bait), (b) => String.fromCharCode(b)).join('')).replace(/=+$/, '');
  const keBait = (teks) => Uint8Array.from(atob(teks), (c) => c.charCodeAt(0));

  async function kemas(simpanan) {
    if (window.CompressionStream) return 'D1' + keTeks(await alir(simpanan, new CompressionStream('gzip')));
    return 'D0' + keTeks(new TextEncoder().encode(simpanan));
  }
  /** Menghasilkan teks simpanan, atau null kalau kodenya bukan dari DESARIA atau tidak utuh. */
  async function buka(teks) {
    const t = teks.replace(/\s/g, '');
    try {
      const bait = keBait(t.slice(2));
      const isi = t.startsWith('D1') ? await alir(bait, new DecompressionStream('gzip')) : t.startsWith('D0') ? bait : null;
      const simpanan = new TextDecoder().decode(isi), s = JSON.parse(simpanan);
      return typeof s.nama === 'string' && s.dunia.petak.length === 18 && s.dunia.hari > 0 ? simpanan : null;
    } catch { return null; }
  }
  const tulis = (teks) => { info.textContent = teks; };
  function batal() {
    siap = null;
    pakai.textContent = bahasa.alih('Pakai kode ini');
  }

  async function bukaKode() {
    const simpanan = desaria.bacaSimpanan();
    masukan.value = '';
    tulis('');
    batal();
    el('punya-simpanan').hidden = !simpanan;
    el('kirim-kode').hidden = !navigator.share;
    kode = '';
    desaria.buka(formKode);
    if (simpanan) el('kode-simpanan').value = kode = await kemas(simpanan);
  }
  el('salin-kode').addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(kode); } catch { el('kode-simpanan').select(); document.execCommand('copy'); }
    tulis(bahasa.alih('Kode disalin. Tempel di catatan atau kirim ke dirimu sendiri.'));
  });
  el('kirim-kode').addEventListener('click', () => navigator.share({ text: kode }).catch(() => {}));
  masukan.addEventListener('input', () => { batal(); tulis(''); });
  formKode.addEventListener('submit', async (e) => {
    e.preventDefault();
    if (siap) return desaria.gantiSimpanan(siap);
    const simpanan = await buka(masukan.value);
    if (!simpanan) return tulis(bahasa.alih('Kodenya tidak utuh. Salin lagi dari awal sampai akhir.'));
    const { nama, dunia } = JSON.parse(simpanan);
    tulis(bahasa.alih('Simpanan {nama}, hari ke-{hari}.').replace('{nama}', nama).replace('{hari}', dunia.hari)
      + (desaria.bacaSimpanan() ? ' ' + bahasa.alih('Simpanan di perangkat ini akan diganti.') : ''));
    siap = simpanan;
    pakai.textContent = bahasa.alih('Ya, pakai');
  });

  // ---- Pasang ----
  let ajakan = null; // dari Chrome dan Edge, dipakai untuk membuka jendela pasangnya
  addEventListener('beforeinstallprompt', (e) => { e.preventDefault(); ajakan = e; });
  addEventListener('appinstalled', () => { ajakan = null; });
  const terpasang = () => navigator.standalone || ['standalone', 'fullscreen'].some((m) => matchMedia(`(display-mode: ${m})`).matches && !document.fullscreenElement);
  const iphone = /iPhone|iPad|iPod/.test(navigator.userAgent) || (/Mac/.test(navigator.platform) && navigator.maxTouchPoints > 1);
  function pasang() {
    if (ajakan) { ajakan.prompt(); ajakan = null; return; }
    desaria.buka(formPasang);
  }
  el('salin-dulu').addEventListener('click', bukaKode);

  window.simpanan = { buka: bukaKode, pasang, bisaPasang: () => !terpasang() && Boolean(ajakan || iphone) };

  // Berkas game disimpan di perangkat supaya bisa dibuka tanpa internet
  if (navigator.serviceWorker && window.DESARIA_LURING !== false) {
    addEventListener('load', () => navigator.serviceWorker.register('pekerja.js').then((r) => r.update()).catch(() => {}));
  }
  // Minta browser tidak membuang simpanan waktu memorinya penuh
  if (terpasang()) navigator.storage?.persist?.().catch(() => {});
})();
