"""Stroke-thickness profile: flag clots (ink much thicker than the stem) and slivers/tapers
(ink much thinner than the stem), relative to the same measurement on reference fonts."""
import sys
import numpy as np
from scipy.ndimage import distance_transform_edt, maximum_filter
sys.path.insert(0, "tools")
from outliers import pil_font, raster, REFS, CHARS

def profile(font, ch, stem):
    a = raster(font, ch)
    if not a.any(): return 0.0, 0.0
    e = distance_transform_edt(a)
    ridge = (e >= maximum_filter(e, 3) - 1e-9) & a & (e >= 1.0)
    t = 2 * e[ridge] / stem
    if t.size == 0: return 0.0, 0.0
    return float(np.percentile(t, 98)), float((t < 0.5).mean())

def stem_of(font):
    a = raster(font, "l"); e = distance_transform_edt(a)
    ridge = (e >= maximum_filter(e, 3) - 1e-9) & a
    return float(np.median(2 * e[ridge]))

if __name__ == "__main__":
    path = sys.argv[1]; wght = int(sys.argv[2]) if len(sys.argv) > 2 else 400
    ours = pil_font(path, wght); refs = [pil_font(r) for r in REFS]
    so = stem_of(ours); sr = [stem_of(r) for r in refs]
    print("glyph  clot(ours/refmax)  sliver%(ours/refmax)")
    for ch in CHARS:
        c, s = profile(ours, ch, so)
        rc, rs = zip(*[profile(r, ch, st) for r, st in zip(refs, sr)])
        fc = c > max(rc) * 1.2 + 0.1; fs = s > max(rs) + 0.06
        if fc or fs:
            print(f"  {ch}    {c:4.2f}/{max(rc):4.2f}{' CLOT' if fc else '     '}    {100*s:4.1f}/{100*max(rs):4.1f}{' SLIVER' if fs else ''}")
