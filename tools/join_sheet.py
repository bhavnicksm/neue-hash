"""Zoomed contact sheet of every join/corner that is not a plain square stroke end.
usage: join_sheet.py FONT WGHT OUTDIR [chars]"""
import sys, math, os, io, string
from PIL import Image, ImageDraw, ImageFont
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
sys.path.insert(0, "tools")
from lint_outlines import load, analyse
from find_steps import tan, chord, S, CHARS

EM, WIN, TILE, COLS, ROWS = 2400, 150, 300, 6, 4

def joins(font, ch):
    out = []
    for c in analyse(font, ch)["uni"]:
        n = len(c); long = [i for i in range(n) if chord(c[i]) > 14]
        for k, i in enumerate(long):
            j = long[(k + 1) % len(long)]
            if len(long) < 2: continue
            ta, tb = tan(c[i], True), tan(c[j], False)
            cross = ta[0] * tb[1] - ta[1] * tb[0]
            ang = math.degrees(math.atan2(cross, ta[0] * tb[0] + ta[1] * tb[1]))
            if abs(ang) < 4: continue
            straight = not c[i][1] and not c[j][1]
            axis = all(min(abs(t[0]), abs(t[1])) < 0.02 for t in (ta, tb))
            if straight and axis and 80 < abs(ang) < 100: continue  # square end / square inner corner
            a, b = c[i][2], c[j][0]
            out.append(((a[0] + b[0]) / 2 / S, (a[1] + b[1]) / 2 / S))
    # merge near-duplicates
    kept = []
    for p in out:
        if all(math.hypot(p[0] - q[0], p[1] - q[1]) > WIN * 0.35 for q in kept): kept.append(p)
    return kept

if __name__ == "__main__":
    path, wght, outdir = sys.argv[1], int(sys.argv[2]), sys.argv[3]
    chars = sys.argv[4] if len(sys.argv) > 4 else CHARS
    os.makedirs(outdir, exist_ok=True)
    lf = load(path, wght)
    f = TTFont(path); f = instancer.instantiateVariableFont(f, {"wght": wght}, inplace=False)
    buf = io.BytesIO(); f.save(buf); buf.seek(0)
    pf = ImageFont.truetype(buf, EM); k = EM / 1000
    lab = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 20)
    tiles = []
    for ch in chars:
        if ord(ch) not in lf.getBestCmap(): continue
        js = joins(lf, ch)
        if not js: continue
        im = Image.new("L", (int(700 * k), int(1300 * k)), 255)
        base = 1000 * k
        ImageDraw.Draw(im).text((70 * k, base), ch, font=pf, fill=0, anchor="ls")
        for (x, y) in js:
            px, py = (70 + x) * k, base - y * k; h = WIN * k / 2
            t = im.crop((int(px - h), int(py - h), int(px + h), int(py + h))).resize((TILE, TILE), Image.LANCZOS)
            ImageDraw.Draw(t).text((6, 4), f"{ch} {round(x)},{round(y)}", font=lab, fill=120)
            tiles.append(t)
    per = COLS * ROWS
    for s in range(0, len(tiles), per):
        sheet = Image.new("L", (COLS * (TILE + 6), ROWS * (TILE + 6)), 200)
        for i, t in enumerate(tiles[s:s + per]):
            sheet.paste(t, ((i % COLS) * (TILE + 6), (i // COLS) * (TILE + 6)))
        sheet.save(f"{outdir}/joins_{wght}_{s // per:02d}.png")
    print(len(tiles), "joins,", math.ceil(len(tiles) / per), "sheets ->", outdir)
