import glob, sys
from PIL import Image

for f in sorted(glob.glob(sys.argv[1] + "/*.png")):
    gambar = Image.open(f)
    if any(n in f for n in ("tanah", "lukisan", "peta", "minimap")):
        gambar = gambar.convert("RGB").quantize(160, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    else:
        gambar = gambar.convert("RGBA").quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    gambar.save(f, optimize=True)
    if f.endswith("/peta.png"):
        # Versi kecil untuk minimap, supaya tidak pecah saat dikecilkan game
        kecil = gambar.convert("RGB").resize((364, 208), Image.Resampling.LANCZOS)
        kecil.quantize(160, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(f.replace("peta.png", "minimap.png"), optimize=True)
