#!/usr/bin/env python3
"""Outline smoothness linter.

Reads a compiled font, unions overlapping contours (what the rasterizer shows),
and measures per glyph:
  kink    near-smooth joins that are not smooth (turn 1.5-30 deg)
  seam    kinks sitting on a point created by two overlapping contours crossing
  wobble  curvature sign flips where both sides bend at a 12-300 unit radius
  kjump   large curvature jumps at smooth curve-to-curve joins
  stub    slivers under 2 units left where overlapping contours cross

Usage: lint_outlines.py FONT [--wght N] [--ref FONT] [--chars STR] [--svg DIR] [--json FILE]
"""
import argparse, json, math, os, string, sys
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.varLib import instancer
import pathops

CHARS = string.ascii_uppercase + string.ascii_lowercase + string.digits
KINK_MIN, KINK_MAX = 1.5, 30.0
FILLET = 8.0


def sub(a, b): return (a[0] - b[0], a[1] - b[1])
def cross(a, b): return a[0] * b[1] - a[1] * b[0]
def dot(a, b): return a[0] * b[0] + a[1] * b[1]
def norm(a): return math.hypot(a[0], a[1])


def load(path, wght=None):
    f = TTFont(path)
    if "fvar" in f and wght is not None:
        tags = {a.axisTag for a in f["fvar"].axes}
        if "wght" in tags:
            f = instancer.instantiateVariableFont(f, {"wght": wght}, inplace=False)
    return f


def contours_from_ops(ops):
    """-> list of contours; contour = list of segments (p0, [ctrl...], p1)."""
    out, cur, start, pos = [], [], None, None
    for op, args in ops:
        if op == "moveTo":
            if cur: out.append(cur)
            cur, start, pos = [], args[0], args[0]
        elif op == "lineTo":
            if args[0] != pos: cur.append((pos, [], args[0]))
            pos = args[0]
        elif op == "qCurveTo":
            pts = list(args)
            if pts[-1] is None:  # all off-curve contour
                offs = pts[:-1]
                first = ((offs[-1][0] + offs[0][0]) / 2, (offs[-1][1] + offs[0][1]) / 2)
                start = pos = first
                pts = offs + [first]
            offs, end = pts[:-1], pts[-1]
            for i, c in enumerate(offs):
                e = end if i == len(offs) - 1 else ((c[0] + offs[i + 1][0]) / 2, (c[1] + offs[i + 1][1]) / 2)
                cur.append((pos, [c], e)); pos = e
            if not offs and end != pos:
                cur.append((pos, [], end)); pos = end
        elif op == "curveTo":
            cur.append((pos, [args[0], args[1]], args[2])); pos = args[2]
        elif op in ("closePath", "endPath"):
            if cur and start is not None and norm(sub(pos, start)) > 1e-6:
                cur.append((pos, [], start))
            if cur: out.append(cur)
            cur, start, pos = [], None, None
    if cur: out.append(cur)
    return out


def tangent(seg, at_end):
    pts = [seg[0]] + seg[1] + [seg[2]]
    if at_end: pts = pts[::-1]
    for p in pts[1:]:
        d = sub(p, pts[0])
        if norm(d) > 1e-6:
            n = norm(d)
            d = (d[0] / n, d[1] / n)
            return (-d[0], -d[1]) if at_end else d
    return (0.0, 0.0)


def curvature(seg, at_end):
    """Signed curvature at an end of a segment, in 1/units."""
    pts = [seg[0]] + seg[1] + [seg[2]]
    if len(pts) == 2: return 0.0
    if at_end: pts = pts[::-1]
    a, b = sub(pts[1], pts[0]), sub(pts[2], pts[1])
    la = norm(a)
    if la < 1e-6: return 0.0
    n = len(pts) - 1
    k = (n - 1) / n * cross(a, b) / la ** 3
    return -k if at_end else k


def seg_len(seg):
    pts = [seg[0]] + seg[1] + [seg[2]]
    return sum(norm(sub(pts[i + 1], pts[i])) for i in range(len(pts) - 1))


def analyse(font, ch):
    gs = font.getGlyphSet()
    name = font.getBestCmap().get(ord(ch))
    if name is None: return None
    rec = DecomposingRecordingPen(gs)
    gs[name].draw(rec)
    raw = contours_from_ops(rec.value)
    raw_nodes = {(round(s[0][0], 1), round(s[0][1], 1)) for c in raw for s in c}

    path = pathops.Path()
    gs[name].draw(pathops.PathPen(path, glyphSet=gs))
    path.simplify(fix_winding=True, keep_starting_points=False)
    rec2 = DecomposingRecordingPen(gs)
    path.draw(rec2)
    uni = contours_from_ops(rec2.value)

    upm = font["head"].unitsPerEm
    sc = 1000.0 / upm
    res = dict(char=ch, raw_contours=len(raw), contours=len(uni), nodes=0,
               kink=0, seam=0, wobble=0, kjump=0, stub=0, issues=[], uni=uni)
    for c in uni:
        n = len(c)
        res["nodes"] += n
        for i in range(n):
            a, b = c[i - 1], c[i]
            p = b[0]
            ta, tb = tangent(a, True), tangent(b, False)
            ang = math.degrees(math.atan2(cross(ta, tb), dot(ta, tb)))
            la, lb = seg_len(a) * sc, seg_len(b) * sc
            is_new = (round(p[0], 1), round(p[1], 1)) not in raw_nodes
            # a join next to a segment under FILLET units is the entry of a rounded corner
            fillet = min(la, lb) < FILLET
            if KINK_MIN <= abs(ang) < KINK_MAX and not fillet:
                kind = "seam" if is_new else "kink"
                res[kind] += 1
                res["issues"].append((kind, p, round(ang, 1)))
            elif abs(ang) < KINK_MIN and a[1] and b[1] and not fillet:
                ka, kb = curvature(a, True) / sc, curvature(b, False) / sc
                big = max(abs(ka), abs(kb))
                if big > 1 / 600:
                    # a flip is a wobble only when both sides bend visibly; a gentle flip is
                    # an S inflection and a very tight side is a rounded corner
                    if ka * kb < 0 and 1 / 300 < min(abs(ka), abs(kb)) and big < 1 / 12:
                        res["wobble"] += 1
                        res["issues"].append(("wobble", p, round(1 / ka), round(1 / kb)))
                    elif abs(ka - kb) / big > 0.6 and min(la, lb) > 12:
                        res["kjump"] += 1
                        res["issues"].append(("kjump", p, round(abs(ka - kb) / big, 2)))
            if lb < 2.0 and la >= FILLET and abs(ang) >= KINK_MIN and is_new:
                res["stub"] += 1
                res["issues"].append(("stub", p, round(lb, 2)))
    return res


COLS = ("kink", "seam", "wobble", "kjump", "stub")
COLOR = dict(kink="#e11d1d", seam="#d400d4", wobble="#ff8a00", kjump="#0a7cff", stub="#00a35c")


def svg(res, font, path):
    upm = font["head"].unitsPerEm
    S, pad = 900, 60
    k = (S - 2 * pad) / (upm * 1.15)
    def T(p): return (pad + p[0] * k, S - pad - (p[1] + 0.25 * upm) * k)
    d, comb, dots = [], [], []
    for c in res["uni"]:
        x, y = T(c[0][0]); d.append(f"M{x:.2f} {y:.2f}")
        for s in c:
            pts = [T(q) for q in s[1] + [s[2]]]
            cmd = {1: "L", 2: "Q", 3: "C"}[len(pts)]
            d.append(cmd + " ".join(f"{q[0]:.2f} {q[1]:.2f}" for q in pts))
            x, y = T(s[0]); dots.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="2" fill="#000"/>')
            if s[1]:  # curvature comb
                P = [s[0]] + s[1] + [s[2]]
                for j in range(13):
                    t = j / 12
                    Q = P
                    while len(Q) > 2:
                        Q = [((1 - t) * Q[i][0] + t * Q[i + 1][0], (1 - t) * Q[i][1] + t * Q[i + 1][1]) for i in range(len(Q) - 1)]
                    tan = sub(Q[1], Q[0]); ln = norm(tan)
                    if ln < 1e-6: continue
                    pt = ((1 - t) * Q[0][0] + t * Q[1][0], (1 - t) * Q[0][1] + t * Q[1][1])
                    n = len(P) - 1
                    if n == 2:
                        d1 = (2 * ((1 - t) * (P[1][0] - P[0][0]) + t * (P[2][0] - P[1][0])), 2 * ((1 - t) * (P[1][1] - P[0][1]) + t * (P[2][1] - P[1][1])))
                        d2 = (2 * (P[2][0] - 2 * P[1][0] + P[0][0]), 2 * (P[2][1] - 2 * P[1][1] + P[0][1]))
                    else:
                        a = [sub(P[i + 1], P[i]) for i in range(3)]
                        d1 = tuple(3 * ((1 - t) ** 2 * a[0][i] + 2 * (1 - t) * t * a[1][i] + t * t * a[2][i]) for i in (0, 1))
                        d2 = tuple(6 * ((1 - t) * (a[1][i] - a[0][i]) + t * (a[2][i] - a[1][i])) for i in (0, 1))
                    l1 = norm(d1)
                    if l1 < 1e-6: continue
                    kap = cross(d1, d2) / l1 ** 3
                    L = max(-90, min(90, kap * upm * upm * 0.012))
                    nx, ny = d1[1] / l1, -d1[0] / l1
                    a0, a1 = T(pt), T((pt[0] + nx * L, pt[1] + ny * L))
                    comb.append(f'<line x1="{a0[0]:.1f}" y1="{a0[1]:.1f}" x2="{a1[0]:.1f}" y2="{a1[1]:.1f}"/>')
        d.append("Z")
    marks = []
    for it in res["issues"]:
        x, y = T(it[1])
        marks.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="9" fill="none" stroke="{COLOR[it[0]]}" stroke-width="2.5"/>'
                     f'<text x="{x + 12:.1f}" y="{y - 8:.1f}" font-size="13" fill="{COLOR[it[0]]}">{it[0]} {it[2]}</text>')
    legend = " ".join(f'<tspan fill="{COLOR[c]}">{c}={res[c]}</tspan>' for c in COLS)
    open(path, "w").write(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{S}" height="{S}" font-family="monospace">'
        f'<rect width="{S}" height="{S}" fill="#fff"/>'
        f'<path d="{" ".join(d)}" fill="#00000018" stroke="#000" stroke-width="1" fill-rule="nonzero"/>'
        f'<g stroke="#0a7cff66" stroke-width="1">{"".join(comb)}</g>{"".join(dots)}{"".join(marks)}'
        f'<text x="16" y="26" font-size="16">{res["char"]}  {legend}</text></svg>')


def run(path, wght, chars, svg_dir=None):
    font = load(path, wght)
    rows = []
    for ch in chars:
        r = analyse(font, ch)
        if r is None: continue
        if svg_dir:
            os.makedirs(svg_dir, exist_ok=True)
            svg(r, font, os.path.join(svg_dir, f"{ord(ch):04x}_{ch if ch.isalnum() else 'x'}{'_uc' if ch.isupper() else ''}.svg"))
        rows.append(r)
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("font"); ap.add_argument("--wght", type=float, default=400)
    ap.add_argument("--ref"); ap.add_argument("--chars", default=CHARS)
    ap.add_argument("--svg"); ap.add_argument("--json"); ap.add_argument("--quiet", action="store_true")
    a = ap.parse_args()
    rows = run(a.font, a.wght, a.chars, a.svg)
    ref = {r["char"]: r for r in run(a.ref, a.wght, a.chars)} if a.ref else {}
    tot = {c: sum(r[c] for r in rows) for c in COLS}
    if not a.quiet:
        print(f"{'ch':<3}{'cont':>9}" + "".join(f"{c:>8}" for c in COLS) + ("   | ref " + " ".join(COLS) if ref else ""))
        for r in rows:
            line = f"{r['char']:<3}{r['raw_contours']:>4}->{r['contours']:<3}" + "".join(f"{r[c]:>8}" for c in COLS)
            if r["char"] in ref:
                line += "   | " + " ".join(f"{ref[r['char']][c]:>5}" for c in COLS)
            print(line)
    print("TOTAL    " + "".join(f"{tot[c]:>8}" for c in COLS))
    if ref:
        print("REF      " + "".join(f"{sum(r[c] for r in ref.values()):>8}" for c in COLS))
    bad = [r["char"] for r in rows if r["kink"] + r["seam"] + r["wobble"]]
    print("glyphs with kink/seam/wobble:", len(bad), "".join(bad))
    if a.json:
        json.dump([{k: v for k, v in r.items() if k != "uni"} for r in rows], open(a.json, "w"))


if __name__ == "__main__":
    main()
