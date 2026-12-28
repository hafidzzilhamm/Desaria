import glob, sys
from PIL import Image

for f in sorted(glob.glob(sys.argv[1] + "/*.png")):
    gambar = Image.open(f)
    if "tanah" in f or "lukisan" in f:
        gambar = gambar.convert("RGB").quantize(160, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    else:
        gambar = gambar.convert("RGBA").quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    gambar.save(f, optimize=True)
