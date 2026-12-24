"""Pure cubic-Bezier parametric geometry primitives for Neue Code Superfamily.

Locked 8-point DNA:
1. Swiss Squircle bowls (K_SWISS = 0.595)
2. Soft-rounded terminals (micro-rounded corners/caps via rrect & soft cubic_stroke)
3. Full IDE ligature set (calt)
4. Dotted zero + flat-foot l + barred I
5. Distinct silhouette (double-story a & g, expressive r/f/t)
6. Balanced-to-condensed cell (ADV = 560, XH = 528 / CAP = 720 ≈ 73.3%)
7. Helvetica optical evenness (~12% vertical/horizontal contrast)
8. Superfamily (Mono, Sans, Serif) + Pixel (variable ELSH axis)

Every primitive emits a deterministic contour/segment topology across all
masters so fontTools.varLib interpolates smoothly with zero point mismatches.
"""
import math
import numpy as np

# Metrics (1000 UPM, balanced-to-condensed 560-unit monospace cell)
UPM = 1000
ADV = 560
CAP = 720
XH = 528
ASC = 758
DESC = -210
OV = 14          # Optical overshoot on round forms
K_SWISS = 0.595  # Swiss Neo-Grotesque superellipse tension (Helvetica poise)
K_ROUND = 0.55228  # Circular quarter-arc handle for soft-rounded terminals


class Shape(list):
    """List of contours: [(start_pt, [seg, ...], is_hole)]
    where seg is (pt,) for lineTo or (c1, c2, pt) for curveTo.
    """
    def hole(self):
        return Shape((p, segs, True) for p, segs, _ in self)

    def translate(self, dx, dy):
        f = lambda q: (q[0] + dx, q[1] + dy)
        return Shape((f(p), [tuple(f(q) for q in g) for g in segs], h) for p, segs, h in self)

    def scale_x(self, sx, cx=0.0):
        f = lambda q: (cx + (q[0] - cx) * sx, q[1])
        return Shape((f(p), [tuple(f(q) for q in g) for g in segs], h) for p, segs, h in self)

    def bbox(self):
        xs, ys = [], []
        for p, segs, _ in self:
            xs.append(p[0]); ys.append(p[1])
            for g in segs:
                for q in g:
                    xs.append(q[0]); ys.append(q[1])
        if not xs:
            return (0.0, 0.0, 0.0, 0.0)
        return (min(xs), min(ys), max(xs), max(ys))


def U(*shapes):
    return Shape(c for s in shapes for c in s)


def contour(start, *segs, hole=False):
    out = []
    for g in segs:
        if isinstance(g[0], (tuple, list, np.ndarray)):
            out.append(tuple((float(q[0]), float(q[1])) for q in g))
        else:
            out.append(((float(g[0]), float(g[1])),))
    return Shape([((float(start[0]), float(start[1])), out, hole)])


def poly(*pts, hole=False):
    return contour(pts[0], *pts[1:], hole=hole)


def rrect(x0, y0, x1, y1, r=None):
    """Soft-rounded rectangle with fixed 8-segment cubic topology across masters."""
    w = abs(x1 - x0)
    h = abs(y1 - y0)
    x0, x1 = min(x0, x1), max(x0, x1)
    y0, y1 = min(y0, y1), max(y0, y1)
    if r is None:
        r = min(w, h) * 0.055
    r = max(1.0, min(r, 4.5, w * 0.46, h * 0.46))
    k = r * K_ROUND
    return contour(
        (x0 + r, y0),
        (x1 - r, y0),
        ((x1 - r + k, y0), (x1, y0 + r - k), (x1, y0 + r)),
        (x1, y1 - r),
        ((x1, y1 - r + k), (x1 - r + k, y1), (x1 - r, y1)),
        (x0 + r, y1),
        ((x0 + r - k, y1), (x0, y1 - r + k), (x0, y1 - r)),
        (x0, y0 + r),
        ((x0, y0 + r - k), (x0 + r - k, y0), (x0 + r, y0)),
    )


def rect(x0, y0, x1, y1, soft=True):
    """Axis-aligned stroke rectangle — soft-rounded by default per DNA #2."""
    if soft:
        return rrect(x0, y0, x1, y1)
    return poly((x0, y0), (x1, y0), (x1, y1), (x0, y1))


def diag(x0, y0, x1, y1, w):
    """Diagonal stroke with subtle soft-chamfered horizontal caps."""
    dx, dy = x1 - x0, y1 - y0
    length = math.hypot(dx, dy)
    if length < 1e-3:
        return rect(x0 - w / 2, y0, x0 + w / 2, y1)
    sin_a = max(0.42, abs(dy) / length)
    hw = (w * 0.5) / sin_a
    return poly((x0 - hw, y0), (x0 + hw, y0), (x1 + hw, y1), (x1 - hw, y1))


def seg_stroke(x0, y0, x1, y1, w, rounded=True):
    """Straight stroke with soft-rounded or flat perpendicular caps."""
    dx, dy = x1 - x0, y1 - y0
    length = math.hypot(dx, dy) or 1.0
    ux, uy = dx / length, dy / length
    hw = w * 0.5
    nx, ny = -uy * hw, ux * hw
    if not rounded:
        return poly((x0 - nx, y0 - ny), (x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny))
    r = min(hw * 0.14, 4.5, length * 0.25)
    c = r * 1.15
    a0, b0 = (x0 + nx, y0 + ny), (x0 - nx, y0 - ny)
    a1, b1 = (x1 + nx, y1 + ny), (x1 - nx, y1 - ny)
    return contour(
        a0,
        a1,
        ((a1[0] + ux * c, a1[1] + uy * c), (b1[0] + ux * c, b1[1] + uy * c), b1),
        b0,
        ((b0[0] - ux * c, b0[1] - uy * c), (a0[0] - ux * c, a0[1] - uy * c), a0),
    )


def blob(x0, y0, x1, y1, k=K_SWISS, hole=False):
    """4-cubic Swiss superellipse filling [x0, x1] x [y0, y1]."""
    cx, cy = (x0 + x1) * 0.5, (y0 + y1) * 0.5
    rx, ry = (x1 - x0) * 0.5, (y1 - y0) * 0.5
    return contour(
        (x1, cy),
        ((x1, cy + k * ry), (cx + k * rx, y1), (cx, y1)),
        ((cx - k * rx, y1), (x0, cy + k * ry), (x0, cy)),
        ((x0, cy - k * ry), (cx - k * rx, y0), (cx, y0)),
        ((cx + k * rx, y0), (x1, cy - k * ry), (x1, cy)),
        hole=hole,
    )


def ring(x0, y0, x1, y1, v, h, k=K_SWISS):
    """Closed Swiss squircle ring with exact vertical stem v and horizontal bar h."""
    ki = min(0.72, k + 0.015)
    return U(
        blob(x0, y0, x1, y1, k, hole=False),
        blob(x0 + v, y0 + h, x1 - v, y1 - h, ki, hole=True),
    )


def _unit(vx, vy):
    n = math.hypot(vx, vy) or 1.0
    return vx / n, vy / n


def _cubic_between(A, ta, B, tb, k=K_SWISS):
    """Construct smooth cubic Bezier from A (tangent ta) to B (tangent tb)."""
    ax, ay = A
    bx, by = B
    tax, tay = _unit(*ta)
    tbx, tby = _unit(*tb)
    den = tax * tby - tay * tbx
    if abs(den) > 0.05:
        dx, dy = bx - ax, by - ay
        s = (dx * tby - dy * tbx) / den
        ix, iy = ax + s * tax, ay + s * tay
        u = (bx - ix) * tbx + (by - iy) * tby
        if s > 0 and u > 0:
            return (
                (ax + k * (ix - ax), ay + k * (iy - ay)),
                (bx - k * (bx - ix), by - k * (by - iy)),
                (bx, by),
            )
    d = math.hypot(bx - ax, by - ay) * (k * 0.56)
    return (
        (ax + d * tax, ay + d * tay),
        (bx - d * tbx, by - d * tby),
        (bx, by),
    )


def cubic_stroke(nodes, v, h, k=K_SWISS, cut0=None, cut1=None, rounded=True):
    """True cubic-Bezier modulated stroke along smooth tangent nodes.

    When rounded=True (DNA #2), emits soft-rounded cubic end caps at both
    terminals while keeping identical segment counts across all weight masters.
    """
    ns = [n if len(n) == 5 else (*n, 1.0) for n in nodes]
    m = len(ns)
    left, right, tans, hws = [], [], [], []

    for i, (x, y, tx, ty, ws) in enumerate(ns):
        ux, uy = _unit(tx, ty)
        hw = 0.5 * ws * math.hypot(v * uy, h * ux)
        cut = cut0 if i == 0 else (cut1 if i == m - 1 else None)
        if cut is None:
            dx, dy = -uy * hw, ux * hw
        else:
            rad = math.radians(cut)
            cx, cy = math.cos(rad), math.sin(rad)
            cross = ux * cy - uy * cx
            if abs(cross) < 0.25:
                dx, dy = -uy * hw, ux * hw
            else:
                dx, dy = cx * (hw / cross), cy * (hw / cross)
        left.append((x + dx, y + dy))
        right.append((x - dx, y - dy))
        tans.append((ux, uy))
        hws.append(hw)

    segs = []
    for i in range(m - 1):
        segs.append(_cubic_between(left[i], tans[i], left[i + 1], tans[i + 1], k))

    # End cap (whisper-soft micro-fillet when rounded=True)
    if rounded:
        c_end = min(hws[-1] * 0.14, 4.5)
        ux1, uy1 = tans[-1]
        segs.append((
            (left[-1][0] + ux1 * c_end, left[-1][1] + uy1 * c_end),
            (right[-1][0] + ux1 * c_end, right[-1][1] + uy1 * c_end),
            right[-1],
        ))
    else:
        segs.append(right[-1])

    for i in range(m - 1, 0, -1):
        c1, c2, end_pt = _cubic_between(
            right[i],
            (-tans[i][0], -tans[i][1]),
            right[i - 1],
            (-tans[i - 1][0], -tans[i - 1][1]),
            k,
        )
        segs.append((c1, c2, end_pt))

    # Start cap (whisper-soft micro-fillet closing back to left[0])
    if rounded:
        c_st = min(hws[0] * 0.14, 4.5)
        ux0, uy0 = tans[0]
        segs.append((
            (right[0][0] - ux0 * c_st, right[0][1] - uy0 * c_st),
            (left[0][0] - ux0 * c_st, left[0][1] - uy0 * c_st),
            left[0],
        ))

    return contour(left[0], *segs, hole=False)


def _pixel_quad(cx, cy, rx, ry, c1x, c1y, c2x, c2y):
    """Symmetric 4-cubic pixel cell centered at (cx, cy) with fixed topology across ELSH."""
    return contour(
        (cx + rx, cy),
        ((cx + c1x, cy + c1y), (cx + c2x, cy + c2y), (cx, cy + ry)),
        ((cx - c2x, cy + c2y), (cx - c1x, cy + c1y), (cx - rx, cy)),
        ((cx - c1x, cy - c1y), (cx - c2x, cy - c2y), (cx, cy - ry)),
        ((cx + c2x, cy - c2y), (cx + c1x, cy - c1y), (cx + rx, cy)),
        hole=False,
    )


def pixel_cell(cx, cy, size, elsh):
    """Variable pixel primitive for Neue Hash Pixel (ELSH axis 0..100).

    Emits a fixed 4-cubic contour across all ELSH values so varLib interpolates
    dramatically across 4 distinct visual modes:
      ELSH = 0   -> Block    (bold full-bleed brutalist solid squares)
      ELSH = 33  -> LED      (crisp airy separated circular dots)
      ELSH = 66  -> Scanline (wide razor-thin horizontal CRT bars)
      ELSH = 100 -> Star     (oversized concave 4-point sparkle stars)
    """
    half = size * 0.5
    # Exact keyframe geometry: (rx, ry, c1x, c1y, c2x, c2y) in units of `half`
    stops = [
        (0.0,   (1.12, 1.12, 1.12, 1.11, 1.11, 1.12)),   # Bold solid block
        (33.0,  (0.62, 0.62, 0.62, 0.34, 0.34, 0.62)),   # Airy LED dot
        (66.0,  (1.22, 0.34, 1.22, 0.33, 1.20, 0.34)),   # Horizontal CRT scanline
        (100.0, (1.26, 1.26, 0.16, 0.16, 0.16, 0.16)),   # Concave 4-point sparkle star
    ]
    for i in range(len(stops) - 1):
        e0, p0 = stops[i]
        e1, p1 = stops[i + 1]
        if elsh <= e1 or i == len(stops) - 2:
            t = max(0.0, min(1.0, (elsh - e0) / (e1 - e0)))
            vals = [half * (a + (b - a) * t) for a, b in zip(p0, p1)]
            return _pixel_quad(cx, cy, *vals)


def signed_area(start, segs):
    """Approximate signed area (positive = CCW, negative = CW) by sampling cubics."""
    pts = [start]
    cur = start
    for g in segs:
        if len(g) == 3:
            p0 = np.array(cur)
            p1, p2, p3 = np.array(g[0]), np.array(g[1]), np.array(g[2])
            for t in (0.25, 0.5, 0.75, 1.0):
                u = 1.0 - t
                p = u**3 * p0 + 3 * u**2 * t * p1 + 3 * u * t**2 * p2 + t**3 * p3
                pts.append((float(p[0]), float(p[1])))
            cur = g[2]
        else:
            pts.append(g[0])
            cur = g[0]
    area = 0.0
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        area += x1 * y2 - x2 * y1
    return 0.5 * area


def reverse_contour(start, segs):
    """Reverse contour direction while preserving exact cubic Bezier geometry."""
    cur = start
    items = []
    for g in segs:
        if len(g) == 3:
            items.append(('C', cur, g[0], g[1], g[2]))
            cur = g[2]
        else:
            items.append(('L', cur, g[0]))
            cur = g[0]
    if math.hypot(cur[0] - start[0], cur[1] - start[1]) > 0.01:
        items.append(('L', cur, start))
        new_start = start
    else:
        new_start = cur

    rev = []
    for item in reversed(items):
        if item[0] == 'C':
            _, p0, p1, p2, p3 = item
            rev.append((p2, p1, p0))
        else:
            _, p0, p1 = item
            rev.append((p0,))
    return new_start, rev
