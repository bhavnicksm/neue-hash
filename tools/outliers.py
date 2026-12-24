"""Flag glyphs whose overall shape is unlike every well-made reference font.

Measures only: each glyph is rasterised at the same cap height, and a weight-tolerant
shape distance (symmetric chamfer) is taken to each reference. A glyph is an outlier when
it is further from its nearest reference than the references are from each other.
"""
import sys, string, io
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

REFS = [
    "/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
]
CHARS = string.ascii_letters + string.digits + "#&@$%!?()[]{}<>/\\|*+-=~^_`'\".,:;"
N, CAPPX = 320, 150

def pil_font(path, wght=None):
    f = TTFont(path)
    if "fvar" in f and wght is not None:
        f = instancer.instantiateVariableFont(f, {"wght": wght}, inplace=False)
    buf = io.BytesIO(); f.save(buf); buf.seek(0)
    probe = ImageFont.truetype(buf, 400)
    l, t, r, b = probe.getbbox("H")
    buf.seek(0)
    return ImageFont.truetype(buf, round(400 * CAPPX / (b - t)))

def raster(font, ch):
    im = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(im)
    adv = font.getlength(ch)
    hb = font.getbbox("H")
    d.text(((N - adv) / 2, 230 - hb[3]), ch, font=font, fill=255)
    return np.asarray(im) > 127

def chamfer(a, b):
    if not a.any() or not b.any(): return 99.0
    da, db = distance_transform_edt(~a), distance_transform_edt(~b)
    # 95th percentile: sensitive to a stray limb, tolerant of stroke weight
    return max(np.percentile(db[a], 95), np.percentile(da[b], 95))

if __name__ == "__main__":
    path = sys.argv[1]; wght = int(sys.argv[2]) if len(sys.argv) > 2 else 400
    ours = pil_font(path, wght); refs = [pil_font(r) for r in REFS]
    rows = []
    for ch in CHARS:
        o = raster(ours, ch); rs = [raster(r, ch) for r in refs]
        near = min(chamfer(o, r) for r in rs)
        spread = max(min(chamfer(rs[i], rs[j]) for j in range(len(rs)) if j != i) for i in range(len(rs)))
        rows.append((near / max(spread, 4.0), near, spread, ch))
    rows.sort(reverse=True)
    print("glyph  ratio  ours->nearest  refs-spread   (ratio > 1.5 = outlier)")
    for ratio, near, spread, ch in rows:
        if ratio > 1.2: print(f"  {ch}    {ratio:5.2f}   {near:6.1f}        {spread:6.1f}{'   OUTLIER' if ratio > 1.5 else ''}")
