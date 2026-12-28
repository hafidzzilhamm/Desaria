// Pemutar bunyi. Browser baru mengizinkan suara setelah layar disentuh, jadi semuanya
// disiapkan pada sentuhan pertama. Pasangannya ada di src/suara.rs.
(() => {
  const KUNCI = 'desaria-suara';
  const BUNYI = ['langkah', 'papan', 'klik', 'huruf', 'lempar', 'colek', 'gigit', 'petik', 'meleset', 'dapat', 'lepas', 'tanam',
    'siram', 'panen', 'koin', 'palu', 'gong', 'tidur', 'sapa'];
  const ALAM = ['burung1', 'burung2', 'burung3', 'jangkrik', 'kodok', 'guntur'];
  const LAGU = [null, 'kampung', 'malam'];
  let ctx, utama, jalurMusik, air, hujan, pilihan = 0;
  try { pilihan = Number(localStorage.getItem(KUNCI)) || 0; } catch {}
  let suasana = { air: 0, malam: 0, hujan: 0, musik: 0 };
  let lagu = null; // { nomor, sumber, keras }
  let jedaLagu = 0, jedaAlam = 0, jedaGuntur = 0;
  const rekaman = {};

  const muat = (berkas) => fetch('suara/' + berkas).then((r) => { if (!r.ok) throw r.status; return r.arrayBuffer(); })
    .then((b) => new Promise((ya, tidak) => ctx.decodeAudioData(b, ya, tidak)));
  const jalur = (keras, tujuan) => { const g = ctx.createGain(); g.gain.value = keras; g.connect(tujuan); return g; };

  function siapkan() {
    if (ctx) {
      if (ctx.state !== 'running' && !document.hidden) ctx.resume().catch(() => {});
      return;
    }
    const Konteks = window.AudioContext || window.webkitAudioContext;
    if (!Konteks) return;
    ctx = new Konteks();
    ctx.resume().catch(() => {});
    const pembatas = ctx.createDynamicsCompressor();
    pembatas.connect(ctx.destination);
    utama = jalur(pilihan === 2 ? 0 : 0.9, pembatas);
    jalurMusik = jalur(pilihan === 0 ? 1 : 0, utama);
    for (const n of [...BUNYI, ...ALAM]) muat(n + '.wav').then((b) => { rekaman[n] = b; }).catch(() => {});

    // Suara sungai: desis yang disaring, kerasnya naik turun pelan
    const panjang = ctx.sampleRate * 4, b = ctx.createBuffer(1, panjang, ctx.sampleRate), d = b.getChannelData(0);
    for (let i = 0, a = 0; i < panjang; i++) { a = a * 0.97 + (Math.random() * 2 - 1) * 0.03; d[i] = a * 6; }
    for (let i = 0; i < 4000; i++) d[i] = d[i] * (i / 4000) + d[panjang - 4000 + i] * (1 - i / 4000);
    const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.loopEnd = 4 - 4000 / ctx.sampleRate;
    const saring = ctx.createBiquadFilter(); saring.type = 'bandpass'; saring.frequency.value = 520; saring.Q.value = 0.5;
    const ombak = ctx.createOscillator(), dalam = ctx.createGain(); ombak.frequency.value = 0.23; dalam.gain.value = 170;
    ombak.connect(dalam).connect(saring.frequency); ombak.start();
    air = jalur(0, utama);
    s.connect(saring).connect(air); s.start();

    // Hujan: desis yang lebih tajam, ditambah tik-tik tetesnya
    const bh = ctx.createBuffer(1, ctx.sampleRate * 3, ctx.sampleRate), h = bh.getChannelData(0);
    for (let i = 0; i < h.length; i++) h[i] = (Math.random() * 2 - 1) * (Math.random() < 0.004 ? 1 : 0.22);
    const sh = ctx.createBufferSource(); sh.buffer = bh; sh.loop = true;
    const tinggi = ctx.createBiquadFilter(), rendah = ctx.createBiquadFilter();
    tinggi.type = 'highpass'; tinggi.frequency.value = 500; rendah.type = 'lowpass'; rendah.frequency.value = 5200;
    hujan = jalur(0, utama);
    sh.connect(tinggi).connect(rendah).connect(hujan); sh.start();
  }

  function putar(nama, nada = 1, keras = 1, geser = 0) {
    if (!ctx || ctx.state !== 'running' || pilihan === 2 || !rekaman[nama]) return;
    const s = ctx.createBufferSource();
    s.buffer = rekaman[nama];
    s.playbackRate.value = nada;
    let tujuan = jalur(keras, utama);
    if (geser && ctx.createStereoPanner) { const p = ctx.createStereoPanner(); p.pan.value = geser; p.connect(tujuan); tujuan = p; }
    s.connect(tujuan);
    s.start();
  }

  function berhentiLagu(lama) {
    if (!lagu) return;
    const { sumber, keras } = lagu;
    lagu = null;
    keras.gain.setTargetAtTime(0, ctx.currentTime, lama / 3);
    sumber.onended = null;
    sumber.stop(ctx.currentTime + lama * 1.5);
  }

  function aturLagu() {
    const nomor = suasana.musik;
    if (lagu && lagu.nomor !== nomor) { berhentiLagu(2.5); jedaLagu = ctx.currentTime + 1.5; }
    if (lagu || !nomor || pilihan || ctx.currentTime < jedaLagu) return;
    const nama = LAGU[nomor];
    if (!rekaman[nama]) {
      if (rekaman[nama] === undefined) {
        rekaman[nama] = null; // sedang dimuat
        muat(nama + '.mp3').then((b) => { rekaman[nama] = b; }).catch(() => {});
      }
      return;
    }
    const sumber = ctx.createBufferSource(), keras = jalur(0.0001, jalurMusik);
    sumber.buffer = rekaman[nama];
    keras.gain.setTargetAtTime(0.42, ctx.currentTime, 0.5);
    sumber.connect(keras);
    sumber.start();
    lagu = { nomor, sumber, keras };
    // Diberi jeda supaya tidak membosankan; yang terdengar cuma sungai dan burung
    sumber.onended = () => { lagu = null; jedaLagu = ctx.currentTime + 14; };
  }

  function aturAlam() {
    if (suasana.hujan > 0.5) { // burung dan jangkrik berteduh, sesekali guntur di kejauhan
      if (!jedaGuntur) jedaGuntur = ctx.currentTime + 4 + Math.random() * 6;
      if (ctx.currentTime > jedaGuntur) {
        putar('guntur', 0.8 + Math.random() * 0.35, 0.35 + Math.random() * 0.35, Math.random() * 1.2 - 0.6);
        jedaGuntur = ctx.currentTime + 14 + Math.random() * 18;
      }
      return;
    }
    jedaGuntur = 0;
    if (ctx.currentTime < jedaAlam) return;
    const acak = Math.random(), geser = Math.random() * 1.6 - 0.8;
    if (suasana.malam > 0.5) {
      if (acak < 0.8) putar('jangkrik', 0.94 + Math.random() * 0.1, 0.5, geser); else putar('kodok', 0.8 + Math.random() * 0.4, 0.5, geser);
      jedaAlam = ctx.currentTime + 0.5 + Math.random() * 0.9;
    } else {
      putar('burung' + (1 + Math.floor(acak * 3)), 0.9 + Math.random() * 0.2, 0.25 + Math.random() * 0.3, geser);
      jedaAlam = ctx.currentTime + 3 + Math.random() * 6;
    }
  }

  for (const e of ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown']) addEventListener(e, siapkan, { capture: true, passive: true });
  document.addEventListener('visibilitychange', () => {
    if (ctx) (document.hidden ? ctx.suspend() : ctx.resume()).catch(() => {});
  });

  window.suara = {
    pilihan: () => pilihan,
    bunyi: putar,
    suasana(dekatAir, malam, lebat, musik) {
      suasana = { air: dekatAir, malam, hujan: lebat, musik };
      if (!ctx || ctx.state !== 'running') return;
      air.gain.setTargetAtTime(dekatAir * dekatAir * 0.32, ctx.currentTime, 0.6);
      hujan.gain.setTargetAtTime(lebat * 0.5, ctx.currentTime, 0.8);
      aturLagu();
      aturAlam();
    },
    atur(n) {
      pilihan = n;
      try { localStorage.setItem(KUNCI, n); } catch {}
      if (!ctx) return;
      utama.gain.setTargetAtTime(n === 2 ? 0 : 0.9, ctx.currentTime, 0.05);
      jalurMusik.gain.setTargetAtTime(n === 0 ? 1 : 0, ctx.currentTime, 0.1);
      if (n) { berhentiLagu(0.4); jedaLagu = 0; }
    },
  };
})();
