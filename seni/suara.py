"""Membuat semua bunyi dan musik ke web/suara/. Butuh numpy dan ffmpeg.

Musiknya memakai petikan senar (meniru panting), suling, babun, dan gong.
"""
import os
import subprocess
import tempfile
import wave

import numpy as np

SR = 44100
TUJUAN = os.path.join(os.path.dirname(__file__), '..', 'web', 'suara')
acak = np.random.default_rng(7)

NADA = {'C': 0, 'C#': 1, 'D': 2, 'D#': 3, 'E': 4, 'F': 5, 'F#': 6, 'G': 7, 'G#': 8, 'A': 9, 'Bb': 10, 'B': 11}
hz = lambda s: 440.0 * 2 ** ((NADA[s[:-1]] + 12 * (int(s[-1]) + 1) - 69) / 12)
waktu = lambda d: np.arange(int(d * SR)) / SR
turun = lambda t, laju: np.exp(-t * laju)
desis = lambda n: acak.uniform(-1, 1, n)


def saring(x, bawah=0, atas=SR / 2):
    """Penyaring halus lewat FFT."""
    f = np.fft.rfftfreq(len(x), 1 / SR)
    g = 1 / (1 + (f / atas) ** 4)
    if bawah:
        g *= 1 - 1 / (1 + (f / bawah) ** 4)
    return np.fft.irfft(np.fft.rfft(x) * g, len(x))


def pudar(x, masuk=0.002, keluar=0.02):
    x = x.copy()
    a, b = int(masuk * SR), int(keluar * SR)
    x[:a] *= np.linspace(0, 1, a)
    x[-b:] *= np.linspace(1, 0, b)
    return x


def petik(f, lama=1.6, cerah=0.5, letak=0.18):
    """Senar dipetik (Karplus-Strong). `letak` posisi jari di senar."""
    n = max(8, round(SR / f))
    s = saring(np.tile(desis(n), 3), atas=2500 + 9000 * cerah)[n:2 * n]
    s -= np.roll(s, int(n * letak))
    kali = int(lama * SR / n) + 2
    redam = 0.5 ** (1 / (f * 0.42))  # separuh kerasnya tiap 0,42 detik
    keluar = np.empty((kali, n))
    campur = 0.5 + 0.4 * cerah
    for i in range(kali):
        keluar[i] = s
        s = redam * (campur * s + (1 - campur) * np.roll(s, 1))
    y = keluar.ravel()
    # Panjang gelombang dibulatkan dan penyaringnya menunda sedikit, jadi nadanya dibetulkan di sini
    x = np.arange(int(lama * SR)) * (f * (n + 1 - campur) / SR)
    y = np.interp(x, np.arange(len(y)), y)
    return pudar(y / np.abs(y).max(), 0.001, 0.08)


def panting(f, lama=1.6, cerah=0.5):
    """Dua senar yang sedikit beda, seperti senar rangkap."""
    a, b = petik(f, lama, cerah), petik(f * 1.0025, lama, cerah)
    b = np.concatenate([np.zeros(int(0.007 * SR)), b])[:len(a)]
    return 0.6 * a + 0.4 * b


def suling(f, lama):
    t = waktu(lama)
    getar = 1 + 0.006 * np.sin(2 * np.pi * 5.1 * t) * np.clip((t - 0.25) * 3, 0, 1)
    getar *= 1 - 0.02 * turun(t, 28)  # masuk sedikit dari bawah
    fase = 2 * np.pi * np.cumsum(f * getar) / SR
    y = np.sin(fase) + 0.22 * np.sin(2 * fase + 0.4) + 0.08 * np.sin(3 * fase)
    napas = saring(desis(len(t)), f * 0.8, f * 3.5)
    napas *= 0.10 + 0.25 * turun(t, 22)
    return pudar((y * 0.75 + napas) * (1 - 0.15 * np.cos(2 * np.pi * 5.1 * t)), 0.06, min(0.18, lama * 0.3))


def suara_hewan(potongan, dengung, lebar):
    """Suara hewan dari potongan (mulai, lama, nada awal, nada puncak, nada akhir, keras).

    `dengung` frekuensi rongga mulutnya, yang membedakan ayam dari itik.
    """
    serak = np.random.default_rng(3)  # sendiri, supaya rekaman lain tidak ikut berubah
    y = np.zeros(int((potongan[-1][0] + potongan[-1][1] + 0.05) * SR))
    for mulai, lama, a, b, z, keras in potongan:
        t = waktu(lama)
        f = np.interp(t / lama, [0, 0.3, 1], [a, b, z]) * (1 + 0.012 * np.sin(2 * np.pi * 34 * t))
        fase = np.cumsum(f) / SR
        kasar = 2 * (fase % 1) - 1 + 0.12 * serak.uniform(-1, 1, len(t))
        frek = np.fft.rfftfreq(len(t), 1 / SR)
        rongga = sum(g / (1 + ((frek - c) / lebar) ** 2) for c, g in dengung)
        s = np.fft.irfft(np.fft.rfft(kasar) * rongga, len(t))
        s *= np.interp(t / lama, [0, 0.12, 0.6, 1], [0, 1, 0.7, 0])
        i = int(mulai * SR)
        y[i:i + len(t)] += s / np.abs(s).max() * keras
    return y


def minyak(lama):
    """Minyak panas: desis halus dan letupan kecil di atasnya."""
    r, t = np.random.default_rng(11), waktu(lama)
    y = saring(r.uniform(-1, 1, len(t)), 2200, 8500) * (0.5 + 0.5 * turun(t, 3))
    for _ in range(55):
        i, m = int(r.uniform(0, lama - 0.05) * SR), waktu(0.03)
        y[i:i + len(m)] += saring(r.uniform(-1, 1, len(m)), 900, 5000) * turun(m, 190) * r.uniform(0.6, 2.4)
    return pudar(y, 0.03, 0.5)


def gong(f, lama=4.0):
    t = waktu(lama)
    y = sum(k * np.sin(2 * np.pi * f * r * t + p) * turun(t, l) for r, k, l, p in [
        (1, 1, 0.9, 0), (1.006, 0.6, 0.9, 1), (2.01, 0.45, 1.5, 0), (2.74, 0.3, 2.2, 2), (3.9, 0.16, 3.4, 0), (5.3, 0.08, 5, 1)])
    return pudar(y / np.abs(y).max(), 0.006, 0.3)


def babun(dalam=True):
    t = waktu(0.38 if dalam else 0.16)
    f = (78 + 60 * turun(t, 40)) if dalam else (230 + 120 * turun(t, 60))
    y = np.sin(2 * np.pi * np.cumsum(f) / SR) * turun(t, 11 if dalam else 30)
    return pudar(y + saring(desis(len(t)), 300, 2600) * turun(t, 90) * (0.35 if dalam else 0.8), 0.001, 0.03)


def ruang(x, lama=1.1, kadar=0.2):
    """Gema ruangan kecil."""
    t = waktu(lama)
    ir = saring(desis(len(t)), 200, 4200) * turun(t, 5.5)
    ir /= np.sqrt((ir ** 2).sum())
    n = len(x) + len(ir)
    gema = np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(ir, n), n)
    return np.concatenate([x, np.zeros(len(ir))]) + kadar * gema


class Lembar:
    """Tempat menaruh nada menurut ketukan."""

    def __init__(self, tempo, ketukan):
        self.k = 60 / tempo
        self.y = np.zeros(int((ketukan * self.k + 4) * SR))

    def taruh(self, ketukan, bunyi, keras, goyang=0.008):
        i = max(0, int((ketukan * self.k + acak.uniform(-goyang, goyang)) * SR))
        b = bunyi[:len(self.y) - i]
        self.y[i:i + len(b)] += b * keras


KUNCI = {'F': 'F2 C3 F3 A3', 'C': 'C3 G3 C4 E3', 'Dm': 'D3 A3 D4 F3', 'Am': 'A2 E3 A3 C4', 'Bb': 'Bb2 F3 Bb3 D3', 'Gm': 'G2 D3 G3 Bb3'}


def main_lagu(lembar, awal, lagu, cara):
    """`lagu`: 'A4:1 C5:.5 -:2', tanda - berarti diam."""
    for bagian in lagu.split():
        nada, lama = bagian.split(':')
        if nada != '-':
            cara(lembar, awal, hz(nada), float(lama))
        awal += float(lama)
    return awal


def lagu_kampung():
    A = ('A4:1 C5:.5 A4:.5 G4:1 F4:1  G4:1.5 A4:.5 G4:2  F4:.5 G4:.5 A4:1 D5:1 C5:1  A4:1 G4:3 '
         'A4:1 C5:.5 A4:.5 G4:1 F4:1  G4:1.5 A4:.5 C5:2  D5:1 C5:.5 A4:.5 G4:1 A4:1  F4:4 ')
    B = ('D5:2 F5:1 D5:1  C5:2 A4:2  D5:1.5 C5:.5 A4:1 G4:1  G4:3 A4:.5 C5:.5 '
         'D5:2 F5:1 G5:1  F5:.5 D5:.5 C5:3  A4:1 C5:1 D5:1 C5:1  G4:4 ')
    kunci = 'F F ' + 'F C Dm C F C Bb F ' + 'Dm Am Bb C Dm Am Bb C ' + 'F C Dm C F C Bb F ' + 'F F'
    kunci = kunci.split()
    L = Lembar(88, len(kunci) * 4)
    for bar, k in enumerate(kunci):
        s = [hz(n) for n in KUNCI[k].split()]
        pola = [0, 1, 2, 1, 3, 1, 2, 1]
        for i, p in enumerate(pola if bar < len(kunci) - 1 else [0, 1, 2]):
            ayun = 0.06 if i % 2 else 0
            L.taruh(bar * 4 + i / 2 + ayun, panting(s[p], 1.4, 0.25), 0.20 + 0.10 * (i == 0) + 0.04 * (i == 4))
        if 2 <= bar < len(kunci) - 2:
            for ketuk, dalam, keras in [(0, True, .34), (1.5, False, .09), (2, True, .2), (2.5, False, .12), (3.5, False, .08)]:
                L.taruh(bar * 4 + ketuk, babun(dalam), keras)
        if bar in (2, 10, 18, 26):
            L.taruh(bar * 4, gong(hz('F2')), 0.22)
    dipetik = lambda keras: lambda l, k, f, d: l.taruh(k, panting(f, max(1.0, d * 0.9), 0.6), keras)
    ditiup = lambda keras: lambda l, k, f, d: l.taruh(k, suling(f, d * l.k * 0.96), keras)
    main_lagu(L, 8, A, dipetik(0.42))
    main_lagu(L, 40, B, ditiup(0.17))
    main_lagu(L, 72, A, dipetik(0.36))
    main_lagu(L, 72, A, ditiup(0.09))
    return ruang(L.y, 1.3, 0.16)


def lagu_malam():
    lagu = 'A4:3 G4:1  F4:4  G4:2 Bb4:1 A4:1  A4:4  D5:3 C5:1  A4:4  G4:1 F4:1 E4:2  D4:4 '
    kunci = ('Dm F Gm Am Dm F C Dm ' * 2 + 'Dm').split()
    L = Lembar(62, len(kunci) * 4)
    for bar, k in enumerate(kunci):
        s = [hz(n) for n in KUNCI[k].split()]
        for i, p in enumerate([0, 1, 2, 3]):
            L.taruh(bar * 4 + i * (1 if bar < 16 else 0.5), panting(s[p], 2.6, 0.12), 0.24 + 0.08 * (i == 0), 0.02)
        t = waktu(4 * L.k + 0.6)
        alas = sum(np.sin(2 * np.pi * f * (1 + e) * t) for f in s[:3] for e in (-0.0015, 0.0015))
        L.taruh(bar * 4, pudar(alas, 0.9, 1.0), 0.022, 0)
    main_lagu(L, 0, lagu, lambda l, k, f, d: l.taruh(k, suling(f, d * l.k * 0.97), 0.13))
    main_lagu(L, 32, lagu, lambda l, k, f, d: l.taruh(k, panting(f, 2.6, 0.4), 0.38, 0.015))
    L.taruh(0, gong(hz('D2'), 5), 0.16)
    L.taruh(32, gong(hz('D2'), 5), 0.16)
    return ruang(L.y, 1.9, 0.26)


def sambung(*bagian):
    """(mulai detik, bunyi, keras)"""
    y = np.zeros(max(int(m * SR) + len(b) for m, b, _ in bagian))
    for m, b, k in bagian:
        i = int(m * SR)
        y[i:i + len(b)] += b * k
    return y


def cemplung(besar=1.0, lama=0.5):
    """Benda jatuh ke air: percikan lalu gelembung yang nadanya naik."""
    t = waktu(lama)
    percik = saring(desis(len(t)), 500, 5200 / besar) * turun(t, 13) * np.clip(t * 90, 0, 1)
    f = 260 / besar + 900 / besar * np.clip(t - 0.05, 0, None)
    gelembung = np.sin(2 * np.pi * np.cumsum(f) / SR) * turun(np.abs(t - 0.09), 24)
    return pudar(percik * 0.8 + gelembung * 0.6, 0.001, 0.05)


def ketukan(f, lama, laju, kasar, bawah, atas):
    t = waktu(lama)
    y = np.sin(2 * np.pi * f * t) * turun(t, laju) + kasar * saring(desis(len(t)), bawah, atas) * turun(t, laju * 1.6)
    return pudar(y, 0.001, lama * 0.3)


def burung(nada):
    """Kicau dari potongan (mulai, lama, frekuensi awal, frekuensi akhir)."""
    b = []
    for mulai, lama, a, z in nada:
        t = waktu(lama)
        f = np.linspace(a, z, len(t)) + 60 * np.sin(2 * np.pi * 38 * t)
        b.append((mulai, pudar(np.sin(2 * np.pi * np.cumsum(f) / SR) * np.sin(np.pi * t / lama), 0.004, 0.01), 1))
    return ruang(sambung(*b), 0.7, 0.35)


def jangkrik():
    t = waktu(0.055)
    detik = np.sin(2 * np.pi * 4300 * t) * np.sin(np.pi * t / 0.055) ** 2
    return sambung(*[(0.075 * i, detik, k) for i, k in enumerate([0.5, 0.9, 1, 0.8])])


def guntur():
    """Gemuruh jauh: beberapa gelombang desis rendah yang bertumpuk."""
    khusus = np.random.default_rng(3)  # acak sendiri supaya bunyi lain tidak ikut berubah
    t = waktu(3.6)
    y = np.zeros(len(t))
    for mulai, laju, keras in [(0, 1.6, 1), (0.35, 2.4, 0.8), (0.9, 1.5, 0.7), (1.5, 1.8, 0.4)]:
        u = np.clip(t - mulai, 0, None)
        y += saring(khusus.uniform(-1, 1, len(t)), 45, 420) * np.clip(u * 7, 0, 1) * np.exp(-u * laju) * keras
    return pudar(y, 0.05, 0.6)


def kodok():
    t = waktu(0.22)
    y = np.sin(2 * np.pi * np.cumsum(np.linspace(190, 250, len(t))) / SR)
    y = np.tanh(3 * y) * (0.5 + 0.5 * np.sin(2 * np.pi * 42 * t)) * np.sin(np.pi * t / 0.22)
    return ruang(sambung((0, saring(y, 120, 1400), 1), (0.3, saring(y, 120, 1400), 0.7)), 0.6, 0.3)


def sebar(n, butir, rapat, r):
    """Menaruh banyak bunyi pendek di waktu acak. Ujungnya menyambung ke awal, jadi bisa diputar berulang."""
    y = np.zeros(n)
    for i in r.integers(0, n, int(rapat * n / SR)):
        b = butir()
        ujung = (i + np.arange(len(b))) % n
        y[ujung] += b
    return y


def tetes(r, f, lama, naik):
    """Satu gelembung atau tetes: nada pendek yang sedikit naik."""
    t = waktu(lama)
    y = np.sin(2 * np.pi * np.cumsum(f * (1 + naik * t / lama)) / SR) * np.exp(-t * 5 / lama)
    y[:60] *= np.linspace(0, 1, 60)
    return y * r.uniform(0.15, 1) ** 2


def alun(n, r, dalam, putaran=(1, 2, 3, 5)):
    """Naik turun pelan yang pas berulang."""
    t = np.arange(n) / n
    return 1 + dalam * sum(np.sin(2 * np.pi * (k * t + r.uniform())) for k in putaran) / len(putaran)


def hujan_lembut(lama=16):
    """Hujan dari balik jendela: desisnya hangat, tetesnya halus, tidak ada nada tajam. Dua telinga dibuat beda."""
    r = np.random.default_rng(11)
    n = lama * SR
    f = np.fft.rfftfreq(n, 1 / SR)
    lengkung = 1 / np.sqrt(1 + (f / 420) ** 2) / (1 + (f / 3800) ** 4) * (1 - 1 / (1 + (f / 140) ** 4))
    atap = sebar(n, lambda: tetes(r, r.uniform(260, 520), r.uniform(0.03, 0.06), 0.1), 5, r)
    kanal = []
    for _ in range(2):
        alas = np.fft.irfft(np.fft.rfft(r.normal(size=n)) * lengkung, n)
        alas = alas / alas.std() * alun(n, r, 0.12)
        halus = sebar(n, lambda: tetes(r, r.uniform(700, 1900), r.uniform(0.008, 0.02), 0), 55, r)
        kanal.append(saring(alas + 3.5 * halus + 3.5 * atap, 100, 4600))
    return np.stack(kanal, 1)


def sungai(lama=16):
    """Gemericik di kaki titian: gelembung kecil dan riak rendah, tanpa desis."""
    r = np.random.default_rng(12)
    n = lama * SR
    gelombang = np.clip(alun(n, r, 1.6), 0.05, None)
    kanal = []
    kecil = sebar(n, lambda: tetes(r, r.uniform(380, 950), r.uniform(0.03, 0.08), r.uniform(0.1, 0.5)), 9, r)
    for _ in range(2):
        besar = sebar(n, lambda: tetes(r, r.uniform(190, 380), r.uniform(0.07, 0.15), r.uniform(0.1, 0.4)), 2.5, r)
        kanal.append(saring((kecil + 1.3 * besar) * gelombang, 120, 1800))
    return np.stack(kanal, 1)


p = lambda nada, lama=1.2, cerah=0.5: panting(hz(nada), lama, cerah)
# nama: (bunyi, puncak)
BUNYI = {
    'langkah': (ketukan(150, 0.09, 60, 2.6, 380, 2400), 0.34),
    'papan': (ketukan(185, 0.13, 42, 0.5, 300, 2400), 0.36),
    'klik': (ketukan(520, 0.06, 90, 0.3, 800, 5000), 0.35),
    'huruf': (ketukan(330, 0.045, 80, 0.12, 600, 2500), 0.22),
    'lempar': (sambung((0, cemplung(1.1), 1)), 0.55),
    'colek': (cemplung(0.55, 0.22), 0.3),
    'gigit': (sambung((0, cemplung(1.5, 0.6), 0.8), (0.0, p('A5', 0.7, 0.8), 0.7), (0.09, p('D6', 0.8, 0.8), 0.7)), 0.75),
    'petik': (p('D4', 1.1, 0.75), 0.7),
    'meleset': (sambung((0, ketukan(120, 0.2, 22, 0.8, 150, 900), 1), (0, p('D3', 0.3, 0.05), 0.4)), 0.55),
    'dapat': (ruang(sambung(*[(0.085 * i, p(n, 1.5, 0.7), 0.7) for i, n in enumerate(['D4', 'F4', 'A4', 'D5', 'F5'])], (0.1, cemplung(1.6, 0.7), 0.5)), 0.8, 0.2), 0.8),
    'lepas': (sambung((0, p('A4', 0.35, 0.3), 0.8), (0.12, p('F4', 0.4, 0.2), 0.8), (0.26, p('D4', 0.8, 0.15), 0.8), (0.3, cemplung(1.3, 0.5), 0.4)), 0.6),
    'tanam': (sambung((0, ketukan(130, 0.12, 38, 3, 350, 2600), 1), (0.13, ketukan(160, 0.1, 45, 2.5, 400, 2200), 0.6)), 0.5),
    'siram': (pudar(saring(desis(int(0.7 * SR)), 1400, 6500) * (0.6 + 0.4 * np.abs(saring(desis(int(0.7 * SR)), 0, 30)) / 0.03).clip(0, 1.4), 0.08, 0.4), 0.3),
    'panen': (sambung((0, ketukan(240, 0.1, 40, 1.4, 700, 4000), 0.8), (0.07, p('A4', 0.7, 0.6), 0.6), (0.14, p('D5', 0.9, 0.6), 0.6)), 0.6),
    'koin': (sambung(*[(m, sum(np.sin(2 * np.pi * f * waktu(0.4)) * turun(waktu(0.4), l) for f, l in [(2637 * r, 14), (4188 * r, 20), (6320 * r, 30)]), k) for m, r, k in [(0, 1, 0.6), (0.07, 1.335, 0.8)]]), 0.32),
    'palu': (sambung(*[(m, ketukan(210, 0.14, 38, 1.0, 400, 3600), k) for m, k in [(0, 0.8), (0.24, 0.9), (0.48, 1)]]), 0.6),
    'gong': (ruang(gong(hz('D3'), 3.0), 1.2, 0.2), 0.7),
    'tidur': (ruang(sambung(*[(0.3 * i, p(n, 1.8, 0.2), 0.7) for i, n in enumerate(['A4', 'F4', 'E4', 'D4'])]), 1.4, 0.35), 0.5),
    'sapa': (sambung((0, p('F5', 0.4, 0.5), 0.7), (0.08, p('A5', 0.6, 0.5), 0.8)), 0.45),
    'ayam': (suara_hewan([(0, .08, 380, 470, 400, .6), (.19, .08, 390, 480, 400, .65), (.4, .09, 400, 500, 410, .75), (.56, .26, 430, 690, 520, 1)], [(950, 1), (2100, .5), (3300, .2)], 320), 0.34),
    'itik': (suara_hewan([(0, .17, 300, 330, 235, 1), (.25, .15, 290, 320, 230, .8), (.46, .13, 280, 305, 225, .6)], [(1250, 1), (2500, .75), (3700, .3)], 380), 0.32),
    'goreng': (minyak(1.6), 0.26),
    'burung1': (burung([(0, .09, 3100, 3900), (.13, .09, 3900, 3300), (.27, .16, 3000, 4200), (.5, .1, 3900, 3100)]), 0.3),
    'burung2': (burung([(0, .22, 2100, 2500), (.3, .34, 2500, 1900)]), 0.3),
    'burung3': (burung([(.09 * i, .06, 4600 - 90 * i, 4000 - 60 * i) for i in range(7)]), 0.22),
    'jangkrik': (jangkrik(), 0.2),
    'kodok': (kodok(), 0.3),
    'guntur': (guntur(), 0.6),
}


def tulis(berkas, y, sr):
    with wave.open(berkas, 'wb') as w:
        w.setnchannels(1 if y.ndim == 1 else 2)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes((np.clip(y, -1, 1) * 32767).astype('<i2').tobytes())


def tulis_mp3(nama, y, laju):
    with tempfile.NamedTemporaryFile(suffix='.wav') as f:
        tulis(f.name, y, SR)
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', f.name, '-b:a', laju, os.path.join(TUJUAN, nama + '.mp3')], check=True)


def main():
    os.makedirs(TUJUAN, exist_ok=True)
    for nama, (y, puncak) in BUNYI.items():
        y = saring(y, 30, 9500)[::2]
        y = pudar(y / np.abs(y).max() * puncak, 0, 0.005)
        diam = np.nonzero(np.abs(y) > 0.002)[0][-1] + 200  # ekor yang tidak terdengar dibuang
        tulis(os.path.join(TUJUAN, nama + '.wav'), y[:diam], SR // 2)
    for nama, y in [('kampung', lagu_kampung()), ('malam', lagu_malam())]:
        y = saring(y, 35, 12000)
        y = np.tanh(y / np.abs(y).max() * 1.5) / np.tanh(1.5) * 0.8
        tulis_mp3(nama, pudar(y, 0.01, 1.5), '72k')
    # Diputar berulang tanpa henti. Dilebihkan 2 detik karena mp3 menambah jeda di ujungnya
    for nama, y in [('hujan', hujan_lembut()), ('sungai', sungai())]:
        y = np.concatenate([y, y[:2 * SR]])
        tulis_mp3(nama, y / np.abs(y).max() * 0.8, '80k')


if __name__ == '__main__':
    main()
