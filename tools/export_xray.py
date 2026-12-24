#!/usr/bin/env python3
"""Export merged glyph outlines for the site's outline view.

Usage: python3 tools/export_xray.py FONT OUT.json
Output: {"upm": 1000, "weights": [...], "glyphs": {ch: {wght: [contour, ...]}}}
contour = [x0, y0, n, x, y, ..., n, x, y, ...] with n = 1 line, 2 quadratic, 3 cubic.
"""
import json, sys
from lint_outlines import load, analyse

CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#@&$%*+-=<>/\\|~^_!?()[]{}.,:;'\"`"
WEIGHTS = [300, 400, 700]


def main():
    src, out = sys.argv[1], sys.argv[2]
    glyphs = {ch: {} for ch in CHARS}
    for w in WEIGHTS:
        font = load(src, w)
        s = 1000 / font["head"].unitsPerEm
        r = lambda v: round(v * s * 4) / 4
        for ch in CHARS:
            cs = []
            for c in analyse(font, ch)["uni"]:
                flat = [r(c[0][0][0]), r(c[0][0][1])]
                for seg in c:
                    pts = seg[1] + [seg[2]]
                    flat.append(len(pts))
                    for p in pts: flat += [r(p[0]), r(p[1])]
                cs.append(flat)
            glyphs[ch][str(w)] = cs
    json.dump({"upm": 1000, "weights": WEIGHTS, "glyphs": glyphs}, open(out, "w"), separators=(",", ":"))


if __name__ == "__main__":
    main()
