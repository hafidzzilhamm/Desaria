"""Musik dan bunyi trailer, memakai alat musik dari ../suara.py. Waktunya menurut susunan.js.

Pemakaian: python3 musik.py <folder klip> <hasil.wav>
"""
import json
import os
import subprocess
import sys

import numpy as np

SINI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(SINI, '..'))
from suara import SR, KUNCI, babun, desis, gong, hz, panting, pudar, ruang, saring, suling, turun, waktu  # noqa: E402

KLIP, HASIL = sys.argv[1:3]
SUSUNAN = json.loads(subprocess.check_output(['node', os.path.join(SINI, 'susunan.js')]))
K, PANJANG = SUSUNAN['KETUK'], SUSUNAN['PANJANG']
acak = np.random.default_rng(5)
campuran = {n: np.zeros((int((PANJANG * K + 3) * SR), 2)) for n in ['nada', 'pukul', 'alas', 'bunyi']}


def taruh(jalur, detik, y, keras, geser=0.0):
    """geser -1 = kiri, 1 = kanan"""
    i = max(0, int(detik * SR))
    y = y[:len(campuran[jalur]) - i]
    for kanal, k in enumerate([np.cos((geser + 1) * np.pi / 4), np.sin((geser + 1) * np.pi / 4)]):
        campuran[jalur][i:i + len(y), kanal] += y * keras * k * 1.414


ketuk = lambda k: k * K + acak.uniform(-0.004, 0.004)


def lagu(awal, isi, cara):
    for bagian in isi.split():
        nada, lama = bagian.split(':')
        if nada != '-':
            cara(awal, hz(nada), float(lama))
        awal += float(lama)


def alas(awal, lama, kunci, keras, masuk=1.0, keluar=1.2):
    """Nada panjang yang tebal, seperti alat gesek dari jauh."""
    t = waktu(lama * K + keluar)
    for i, n in enumerate(KUNCI[kunci].split()):
        for geser, e in [(-0.7, -0.0022), (0.7, 0.0022)]:
            f = hz(n) * (2 if hz(n) < 120 else 1) * (1 + e)
            y = sum(np.sin(2 * np.pi * f * h * t + i + h) / h ** 1.7 for h in range(1, 6))
            y *= 1 + 0.12 * np.sin(2 * np.pi * (0.23 + 0.05 * i) * t)
            taruh('alas', awal * K, pudar(y, masuk, keluar), keras, geser)


def hentak(f=48, lama=1.8):
    """Pukulan besar yang dalam."""
    t = waktu(lama)
    y = np.sin(2 * np.pi * np.cumsum(f * (1 + 1.6 * turun(t, 26))) / SR) * turun(t, 2.6)
    return pudar(np.tanh(1.6 * y) + 0.35 * saring(desis(len(t)), 80, 900) * turun(t, 9), 0.001, 0.3)


def naik(lama):
    """Desir yang makin keras sebelum hentakan."""
    t = waktu(lama)
    y = saring(desis(len(t)), 500, 5200) * (t / lama) ** 2.6
    return pudar(y, 0.05, 0.015)


marakas = lambda: pudar(saring(desis(int(0.07 * SR)), 3800, 9000) * turun(waktu(0.07), 55), 0.004, 0.01)
petikan = lambda keras, cerah=0.6, geser=0.0: lambda k, f, d: taruh('nada', ketuk(k), panting(f, max(0.9, d * K * 1.4), cerah), keras, geser)
tiupan = lambda keras, geser=0.0: lambda k, f, d: taruh('nada', ketuk(k), suling(f, d * K * 0.97), keras, geser)

# ---- Pembuka: hujan, nada panjang, suling sendirian
for awal, lama, kunci in [(0, 8, 'Dm'), (8, 4, 'Bb'), (12, 4, 'Gm'), (16, 4, 'Dm'), (20, 4, 'Bb'), (24, 4, 'C')]:
    alas(awal, lama, kunci, 0.05 + 0.012 * (awal >= 20), 1.4 if awal == 0 else 0.7)
lagu(2, 'A4:3 G4:1 F4:4 D4:2  F4:1.5 G4:.5 A4:4', tiupan(0.17, -0.15))
lagu(12, 'D4:1 F4:1 A4:1 G4:1  F4:1 D4:1 E4:1 D4:1', petikan(0.30, 0.35, 0.25))
lagu(12, 'G2:4 D3:4', petikan(0.30, 0.2))
lagu(20, 'F4:1 G4:1 Bb4:1 D5:1  C5:.5 D5:.5 E5:.5 F5:.5 G5:.5 A5:.5 Bb5:.5 C6:.5', petikan(0.30, 0.5, 0.2))
lagu(20, 'Bb4:4 C5:3.6', tiupan(0.15, -0.2))
taruh('pukul', 24.5 * K, naik(3.4 * K), 0.34)
for i in range(14):  # babun merapat menuju hentakan
    taruh('pukul', (24.5 + i * 0.25) * K, babun(i % 4 == 0), 0.05 + 0.02 * i, 0.2 * (-1) ** i)


def irama(awal, birama, penuh=True):
    for b in range(birama):
        m = awal + b * 4
        for k, dalam, keras in [(0, True, .62), (1, False, .24), (1.5, False, .14), (2, True, .46), (2.5, True, .2), (3, False, .28), (3.5, False, .16)]:
            taruh('pukul', ketuk(m + k), babun(dalam), keras, 0 if dalam else 0.3)
        for i in range(8 if penuh else 4):
            taruh('pukul', ketuk(m + i * (0.5 if penuh else 1)), marakas(), 0.10 + 0.06 * (i % 2), -0.4)


def iringan(awal, kunci):
    """Petikan delapanan dan nada rendah."""
    for b, nama in enumerate(kunci.split()):
        s = [hz(n) for n in KUNCI[nama].split()]
        for i, p in enumerate([0, 2, 1, 2, 3, 2, 1, 2]):
            taruh('nada', ketuk(awal + b * 4 + i / 2), panting(s[p] * (2 if p else 1), 0.8, 0.45), 0.12 + 0.05 * (i % 4 == 0), -0.45)
        for k, keras in [(0, .46), (1.5, .26), (2, .34)]:
            taruh('nada', ketuk(awal + b * 4 + k), panting(s[0] / (1 if s[0] < 90 else 2), 0.9, 0.3), keras)
        alas(awal + b * 4, 4, nama, 0.024, 0.15, 0.3)


# ---- Permainan: lagu kampung dengan tempo cepat
A = ('A4:1 C5:.5 A4:.5 G4:1 F4:1  G4:1.5 A4:.5 G4:2  F4:.5 G4:.5 A4:1 D5:1 C5:1  A4:1 G4:3 '
     'A4:1 C5:.5 A4:.5 G4:1 F4:1  G4:1.5 A4:.5 C5:2  D5:1 C5:.5 A4:.5 G4:1 A4:1  F4:3 A4:.5 C5:.5 ')
B = 'D5:2 F5:1 G5:1  F5:.5 D5:.5 C5:3  A4:1 C5:1 D5:1 F5:1  G5:3.5 '
irama(28, 12)
iringan(28, 'F C Dm C F C Bb F Dm Am Bb C')
lagu(28, A + B, petikan(0.56, 0.75, 0.12))
lagu(44, ' '.join(A.split()[len(A.split()) // 2:]), tiupan(0.10, -0.25))
lagu(60, B, tiupan(0.16, -0.25))

# ---- Yang belum selesai: tenang lagi
for awal, lama, kunci in [(76, 4, 'Dm'), (80, 4, 'Gm'), (84, 4, 'Bb'), (88, 4, 'Am'), (92, 3, 'Dm')]:
    alas(awal, lama, kunci, 0.062, 0.5)
lagu(77, 'D5:2 C5:1 A4:3 Bb4:1  A4:2 F4:1 G4:1 E4:3', tiupan(0.18, -0.1))
lagu(76, 'D3:4 G2:4 Bb2:4 A2:4 D3:3', petikan(0.36, 0.2))
lagu(78, 'A3:1 D4:1 - :0'.replace('- :0', '-:2') + ' G3:1 D4:1 -:2 F3:1 Bb3:1 -:2 E3:1 C4:1', petikan(0.2, 0.25, 0.3))
taruh('pukul', 92 * K, hentak(41, 1.6), 0.5)
taruh('pukul', 93.4 * K, naik(2.6 * K), 0.42)
for i in range(8):
    taruh('pukul', (94 + i * 0.25) * K, babun(i % 2 == 0), 0.12 + 0.05 * i, 0.2 * (-1) ** i)

# ---- Puncak dan logo
irama(96, 2)
iringan(96, 'Bb C')
lagu(96, 'D5:.5 F5:.5 D5:.5 C5:.5 D5:.5 F5:.5 G5:1  G5:.5 A5:.5 G5:.5 E5:.5 C5:.5 D5:.5 E5:.5 G5:.5', petikan(0.46, 0.8, 0.12))
lagu(96, 'D5:2 F5:2 G5:2 E5:1.9', tiupan(0.16, -0.25))
for i in range(8):
    taruh('pukul', (96 + i) * K, hentak(55, 0.5), 0.26)
alas(104, 10, 'F', 0.055, 0.05, 2.6)
lagu(104, 'F2:8 F2:6', petikan(0.5, 0.35))
lagu(104, 'A5:1 C6:.5 A5:.5 G5:1 F5:3  A4:1 C5:.5 A4:.5 G4:1 F4:5', petikan(0.36, 0.55, 0.15))
lagu(106, 'C5:2 A4:2 -:2 A4:1.5 G4:.5 F4:5', tiupan(0.13, -0.25))
for k, kunci in [(110, 'Bb'), (112, 'C'), (114, 'F')]:
    for i, n in enumerate(KUNCI[kunci].split()):
        taruh('nada', ketuk(k + i * 0.25), panting(hz(n), 2.4, 0.3), 0.2, -0.2 + 0.15 * i)
for k, keras in [(28, 0.62), (76, 0.3), (104, 0.75)]:
    taruh('pukul', k * K, gong(hz('F2'), 5.0), keras * 0.6)
    taruh('pukul', k * K, hentak(44, 2.2), keras)

# ---- Bunyi dari permainannya
WAV = {}


def bunyi(nama, detik, keras=0.5, nada=1.0, geser=0.0):
    if nama not in WAV:
        isi = subprocess.check_output(['ffmpeg', '-v', 'error', '-i', os.path.join(SINI, '..', '..', 'web', 'suara', nama), '-f', 'f32le', '-ac', '1', '-ar', str(SR), '-'])
        WAV[nama] = np.frombuffer(isi, '<f4').astype(float)
    y = WAV[nama]
    if nada != 1:
        y = np.interp(np.arange(0, len(y) - 1, nada), np.arange(len(y)), y)
    taruh('bunyi', detik, y, keras, geser)


KERAS = {'langkah': .55, 'papan': .75, 'petik': 1.0, 'dapat': .8, 'koin': .9, 'lempar': .9, 'gigit': .8, 'klik': .3}
for g in SUSUNAN['gambar']:
    if 'klip' not in g or g['dari'] >= 96:
        continue
    for t, nama, nada, kuat in json.load(open(os.path.join(KLIP, g['klip'] + '.json'))):
        t += g['dari'] * K - g['awal']
        if g['dari'] * K - 0.02 <= t < g['sampai'] * K + 0.01 and nama in KERAS:
            # Petikan mancing dinaikkan dari D ke F supaya cocok dengan lagunya
            bunyi(nama + '.wav', t, KERAS[nama] * kuat, nada * (1.1892 if nama == 'petik' else 1))
bunyi('gigit.wav', 38 * K, 0.8)
bunyi('dapat.wav', 48 * K, 0.8)
for k, nama, keras in [(52, 'tanam', .5), (54, 'siram', .5), (56, 'sapa', .4), (58, 'panen', .6)]:
    for i in range(6):
        bunyi(nama + '.wav', k * K + i * 0.1, keras * (0.75 if i else 1), 1 + 0.06 * i if nama in ('sapa', 'panen') else 1, -0.5 + 0.2 * i)
for k in (65, 66, 67):
    bunyi('palu.wav', k * K, 0.65)
for i in range(4):
    bunyi('sapa.wav', (68 - 0.25) * K + 1.4 + i * 0.2, 0.45, [1, 1.12, 0.9, 1.26][i], -0.5 + 0.35 * i)
for d, nama, geser in [(8.4, 'burung1', -.6), (9.3, 'burung3', .5), (10.2, 'burung2', -.2), (12.6, 'burung1', .6), (14.2, 'burung3', -.5), (43.5, 'burung2', .5), (45.6, 'burung1', -.5)]:
    bunyi(nama + '.wav', d, 0.5, 1, geser)
bunyi('guntur.wav', 84.1 * K, 0.85, 0.85, -0.2)


def terus(nama, awal, sampai, keras, masuk, keluar):
    isi = subprocess.check_output(['ffmpeg', '-v', 'error', '-i', os.path.join(SINI, '..', '..', 'web', 'suara', nama), '-t', str((sampai - awal) * K), '-f', 'f32le', '-ac', '2', '-ar', str(SR), '-'])
    y = np.frombuffer(isi, '<f4').reshape(-1, 2).astype(float)
    i = int(awal * K * SR)
    for kanal in (0, 1):
        campuran['bunyi'][i:i + len(y), kanal] += pudar(y[:, kanal], masuk, keluar) * keras


terus('hujan.mp3', 0, 14, 0.42, 1.2, 1.6)
terus('sungai.mp3', 20, 38, 0.30, 1.0, 1.0)
terus('hujan.mp3', 83.5, 97.5, 0.50, 0.3, 0.6)
terus('sungai.mp3', 104, 121, 0.22, 1.0, 2.0)

# ---- Campur
gema = lambda y, lama, kadar: np.stack([ruang(y[:, i], lama, kadar)[:len(y)] for i in (0, 1)], 1)
bagian = {'nada': gema(campuran['nada'], 1.5, 0.17), 'alas': gema(campuran['alas'], 2.0, 0.3), 'pukul': gema(campuran['pukul'], 1.0, 0.10) * 0.72, 'bunyi': campuran['bunyi'] * 0.95}
RUAS = [(0, 12), (12, 20), (20, 28), (28, 52), (52, 76), (76, 92), (92, 96), (96, 104), (104, 121)]
db = lambda x, a, b: 20 * np.log10(np.sqrt((x[int(a * K * SR):int(b * K * SR)] ** 2).mean()) + 1e-9)
for a, b in RUAS:
    print(f'ketukan {a:3}-{b:3}: ' + '  '.join(f'{n} {db(y, a, b):6.1f}' for n, y in bagian.items()))
semua = sum(bagian.values())
# Bagian film lebih pelan supaya bagian permainannya terasa meledak
semua *= np.interp(np.arange(len(semua)) / SR / K, [0, 20, 27.9, 28, 75.9, 76.1, 95.9, 96, 121], [.5, .5, .72, 1, 1, .62, .72, 1, 1])[:, None]
semua = np.stack([saring(semua[:, i], 32, 13500) for i in (0, 1)], 1)
n = int(PANJANG * K * SR)
semua = semua[:n]
semua[-int(1.6 * SR):] *= np.linspace(1, 0, int(1.6 * SR))[:, None] ** 1.5
semua = np.tanh(semua / np.percentile(np.abs(semua), 99.7) * 0.7)
import wave  # noqa: E402

with wave.open(HASIL, 'wb') as w:
    w.setnchannels(2)
    w.setsampwidth(2)
    w.setframerate(SR)
    w.writeframes((semua / np.abs(semua).max() * 0.88 * 32767).astype('<i2').tobytes())
for a, b in RUAS:
    print(f'ketukan {a:3}-{b:3}: {db(semua, a, b):6.1f} dB')
