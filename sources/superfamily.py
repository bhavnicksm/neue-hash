"""Superfamily derivation for Neue Code: Sans, Serif, and Pixel (ELSH axis).

All voices share identical vertical metrics (CAP=720, XH=528, ASC=758, DESC=-210)
so mixing UI Sans, editorial Serif, IDE Mono, and Pixel display badges never
shifts line height or baselines.
"""
import math
import numpy as np
from geometry import (
    ADV, ASC, CAP, DESC, K_SWISS, UPM, XH,
    Shape, U, pixel_cell, rect,
)
from glyphs import build_master_glyphs

# Proportional width scale factors relative to 560-unit Mono cell
PROP_SCALE = {
    'space': 0.48,
    'i': 0.44, 'l': 0.44, 'I': 0.48, 'j': 0.48, 'f': 0.56, 't': 0.62, 'r': 0.64,
    'period': 0.46, 'comma': 0.46, 'colon': 0.48, 'semicolon': 0.48,
    'exclam': 0.48, 'bar': 0.46, 'quotesingle': 0.42, 'quotedbl': 0.62,
    'parenleft': 0.56, 'parenright': 0.56, 'bracketleft': 0.56, 'bracketright': 0.56,
    'braceleft': 0.62, 'braceright': 0.62, 'hyphen': 0.68,
    'M': 1.24, 'W': 1.32, 'm': 1.26, 'w': 1.22, 'O': 1.06, 'Q': 1.06, 'G': 1.04,
    'A': 1.04, 'H': 1.04, 'N': 1.04, 'U': 1.02, 'V': 1.02, 'D': 1.04, 'R': 1.00,
    'at': 1.22, 'percent': 1.18, 'ampersand': 1.06,
}

# Target proportional sidebearing per glyph class
NARROW_GLYPHS = {'i', 'l', 'I', 'j', 'period', 'comma', 'colon', 'semicolon', 'exclam', 'bar', 'quotesingle'}


def build_sans_glyphs(v, h):
    """Derive proportional Neue Code Sans from the shared Mono master skeleton."""
    mono = build_master_glyphs(v, h)
    out = {}
    for name, (adv, shape) in mono.items():
        if name.startswith(('arrow_', 'fat_arrow', 'equal_equal', 'strict_', 'not_equal',
                            'less_equal', 'greater_equal', 'colon_colon', 'pipe_greater',
                            'plus_plus', 'hyphen_hyphen', 'period_period', 'ellipsis_lig',
                            'bar_bar', 'slash_slash', 'LIG.')):
            continue
        if len(shape) == 0:
            out[name] = (int(round(ADV * PROP_SCALE.get(name, 0.50))), shape)
            continue

        x0, y0, x1, y1 = shape.bbox()
        w = max(1.0, x1 - x0)
        scale = PROP_SCALE.get(name, 0.94 if name.islower() else 0.98)

        # Gentle optical width scaling (keeps stems uniform while opening M/W/m/w and tightening narrow glyphs)
        if scale > 1.05:
            s_shape = shape.scale_x(min(1.22, scale), cx=(x0 + x1) * 0.5)
        elif scale < 0.70 and name in ('f', 't', 'r'):
            s_shape = shape.scale_x(0.84, cx=(x0 + x1) * 0.5)
        else:
            s_shape = shape

        nx0, _, nx1, _ = s_shape.bbox()
        nw = nx1 - nx0
        sb = 44.0 if name in NARROW_GLYPHS else (52.0 if name.islower() else 58.0)
        shifted = s_shape.translate(sb - nx0, 0.0)
        new_adv = int(round(nw + sb * 2.0))
        out[name] = (max(200, new_adv), shifted)
    return out


# Vertical serif placement specs: (top_left, top_right, bot_left, bot_right)
SERIF_CAP_STEMS = {'B', 'D', 'E', 'F', 'H', 'K', 'L', 'M', 'N', 'P', 'R', 'T', 'U', 'X', 'Y'}
SERIF_LC_STEMS = {'b', 'd', 'h', 'k', 'm', 'n', 'p', 'q', 'r', 'u'}


def build_serif_glyphs(v, h):
    """Derive editorial Neue Code Serif with higher optical contrast + crisp soft serifs."""
    # Higher editorial contrast (thinner horizontals ~72% of vertical stem)
    base = build_sans_glyphs(v * 1.04, h * 0.78)
    out = {}
    sh = max(24.0, h * 0.42)   # Serif slab thickness
    sl = max(46.0, v * 0.68)   # Serif protrusion

    for name, (adv, shape) in base.items():
        if len(shape) == 0:
            out[name] = (adv, shape)
            continue
        x0, y0, x1, y1 = shape.bbox()
        extra = []
        # Add clean editorial foot & head serifs with fixed contour count across all weights
        if name in ('H', 'N', 'M', 'K'):
            extra.append(rect(x0 - sl * 0.55, 0, x0 + v + sl * 0.55, sh))
            extra.append(rect(x1 - v - sl * 0.55, 0, x1 + sl * 0.55, sh))
            extra.append(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP))
            extra.append(rect(x1 - v - sl * 0.55, CAP - sh, x1 + sl * 0.55, CAP))
        elif name == 'R':
            extra.append(rect(x0 - sl * 0.55, 0, x0 + v + sl * 0.55, sh))
            extra.append(rect(x1 - v - sl * 0.55, 0, x1 + sl * 0.55, sh))
            extra.append(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP))
        elif name == 'U':
            extra.append(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP))
            extra.append(rect(x1 - v - sl * 0.55, CAP - sh, x1 + sl * 0.55, CAP))
        elif name in ('B', 'D', 'E', 'F', 'L', 'P'):
            extra.append(rect(x0 - sl * 0.55, 0, x0 + v + sl * 0.55, sh))
            extra.append(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP))
        elif name in ('T', 'Y'):
            cx = (x0 + x1) * 0.5
            extra.append(rect(cx - v * 0.5 - sl * 0.7, 0, cx + v * 0.5 + sl * 0.7, sh))
        elif name in ('h', 'n', 'm'):
            extra.append(rect(x0 - sl * 0.45, 0, x0 + v + sl * 0.45, sh))
            extra.append(rect(x1 - v - sl * 0.45, 0, x1 + sl * 0.45, sh))
        elif name in ('p', 'q'):
            sx = x0 if name == 'p' else (x1 - v)
            extra.append(rect(sx - sl * 0.5, DESC, sx + v + sl * 0.5, DESC + sh))
        elif name in ('k', 'r', 'b', 'd'):
            sx = x0 if name != 'd' else (x1 - v)
            extra.append(rect(sx - sl * 0.45, 0, sx + v + sl * 0.45, sh))

        if extra:
            out[name] = (adv, U(shape, *extra))
        else:
            out[name] = (adv, shape)
    return out


def _sample_contour_poly(start, segs, steps=8):
    pts = [start]
    cur = start
    for g in segs:
        if len(g) == 3:
            p0 = np.array(cur, float)
            p1, p2, p3 = np.array(g[0], float), np.array(g[1], float), np.array(g[2], float)
            for k in range(1, steps + 1):
                t = k / steps
                u = 1.0 - t
                p = u**3 * p0 + 3 * u**2 * t * p1 + 3 * u * t**2 * p2 + t**3 * p3
                pts.append((float(p[0]), float(p[1])))
            cur = g[2]
        else:
            pts.append(g[0])
            cur = g[0]
    return pts


def _point_in_poly(x, y, poly_pts):
    inside = False
    n = len(poly_pts)
    j = n - 1
    for i in range(n):
        xi, yi = poly_pts[i]
        xj, yj = poly_pts[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / ((yj - yi) or 1e-9) + xi):
            inside = not inside
        j = i
    return inside


def _rasterize_shape_to_grid(shape, cols=7, cell=72.0, x_off=28.0, y_min=-216.0, y_max=792.0):
    """Sample a Neue Code vector glyph onto a crisp Swiss pixel grid.

    Returns list of (cx, cy) active pixel centers — identical across all ELSH
    masters so every pixel glyph interpolates cleanly along ELSH 0..100!
    """
    if len(shape) == 0:
        return []
    solids = []
    holes = []
    for start, segs, is_hole in shape:
        pts = _sample_contour_poly(start, segs, steps=7)
        if is_hole:
            holes.append(pts)
        else:
            solids.append(pts)

    active = []
    rows = int(round((y_max - y_min) / cell))
    for r in range(rows):
        cy = y_min + (r + 0.5) * cell
        for c in range(cols):
            cx = x_off + (c + 0.5) * cell
            in_solid = any(_point_in_poly(cx, cy, p) for p in solids)
            if in_solid and not any(_point_in_poly(cx, cy, h) for h in holes):
                active.append((cx, cy))
    return active


def build_pixel_grid_cache():
    """Return hand-crafted crisp pixel-grid centers for every Neue Hash Pixel glyph."""
    from pixel_bitmaps import PIXEL_GLYPHS, bitmap_to_cells
    grid = {}
    for name in PIXEL_GLYPHS:
        grid[name] = (ADV, bitmap_to_cells(name))
    return grid


def build_pixel_master(grid_cache, elsh):
    """Build a Neue Hash Pixel master for a given ELSH value (0, 33, 66, 100)."""
    from pixel_bitmaps import CELL
    out = {}
    for name, (adv, cells) in grid_cache.items():
        if not cells:
            out[name] = (adv, Shape())
        else:
            out[name] = (adv, U(*(pixel_cell(cx, cy, CELL, elsh) for cx, cy in cells)))
    return out
