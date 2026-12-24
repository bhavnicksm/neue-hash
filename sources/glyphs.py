"""Neue Code — Swiss Neo-Grotesque (Helvetica-inspired) monospace glyphs.

All glyphs are built from parametric cubic Beziers with fixed point topology
across Light (300), Regular (400), and Bold (700) masters.
"""
import math
from geometry import (
    ADV, ASC, CAP, DESC, K_SWISS, OV, XH,
    Shape, U, blob, cubic_stroke, diag, poly, rect, ring, seg_stroke,
)


def _right_bowl(x_stem_l, x_right, y0, y1, v, h):
    """D / B / P / R bowl attached to a vertical stem on the left."""
    cy = (y0 + y1) * 0.5
    ry = (y1 - y0) * 0.5 - h * 0.5
    x_mid = x_stem_l + (x_right - x_stem_l) * 0.44
    rx = x_right - v * 0.5
    return cubic_stroke(
        [
            (x_stem_l + v * 0.35, y1 - h * 0.5, 1, 0),
            (x_mid, y1 - h * 0.5, 1, 0),
            (rx, cy, 0, -1),
            (x_mid, y0 + h * 0.5, -1, 0),
            (x_stem_l + v * 0.35, y0 + h * 0.5, -1, 0),
        ],
        v, h, k=K_SWISS,
    )


def _arch_n(xL, xR, y_bot, y_top, v, h):
    """Swiss Neo-Grotesque lowercase arch (used by n, h, m)."""
    cx = (xL + xR) * 0.5 + v * 0.08
    y_peak = y_top + OV - h * 0.5
    y_join = y_top - (y_top - y_bot) * 0.34
    shoulder_y = y_top - (y_top - y_bot) * 0.36
    arc = cubic_stroke(
        [
            (xL + v * 0.5, y_join, 0.12, 1),
            (cx, y_peak, 1, 0),
            (xR - v * 0.5, shoulder_y, 0, -1),
        ],
        v * 0.96, h * 0.96, k=K_SWISS,
    )
    stem = rect(xR - v, y_bot, xR, shoulder_y + 6)
    return U(arc, stem)


def _s_spine(xL, xR, y0, y1, v, h):
    """Classic Helvetica S / s with strictly horizontal terminals (cut0=0, cut1=0)."""
    cx = (xL + xR) * 0.5
    height = y1 - y0
    y_mid = y0 + height * 0.52
    x_in_l = xL + v * 0.52
    x_in_r = xR - v * 0.52
    y_top = y1 + OV - h * 0.5
    y_bot = y0 - OV + h * 0.5

    return cubic_stroke(
        [
            (x_in_r - 12, y1 - height * 0.20, -0.12, 1),
            (cx, y_top, -1, 0),
            (x_in_l + 6, y_mid + height * 0.23, 0, -1),
            (cx, y_mid, 1, -0.22),
            (x_in_r, y_mid - height * 0.25, 0, -1),
            (cx, y_bot, -1, 0),
            (x_in_l, y0 + height * 0.21, -0.12, 1),
        ],
        v * 0.96, h * 0.96, k=0.58, cut0=0, cut1=0,
    )


def build_master_glyphs(v, h):
    """Build dict of glyph_name -> (advance_width, Shape) for a weight master (v, h)."""
    # Balanced-to-condensed 560-unit monospace cell (DNA #6)
    xL, xR, cx = 56.0, 504.0, 280.0
    lxL, lxR = 64.0, 496.0
    # Subtle optical thinning on diagonals
    vd = v * 0.96
    vt = h * 1.02
    g = {}

    def put(name, shape, adv=ADV):
        g[name] = (adv, shape)

    # .notdef & space
    put('.notdef', ring(90, 40, 510, CAP - 40, h, h, k=0.75))
    put('space', Shape())
    put('LIG.spacer', Shape(), adv=0)

    # ==================== UPPERCASE A-Z ====================
    # A (flat Swiss apex)
    apex_half = v * 0.42
    cross_y = CAP * 0.30
    t_a = cross_y / CAP
    alx = (xL + vt * 0.5) + (cx - apex_half - (xL + vt * 0.5)) * t_a
    arx = (xR - v * 0.5) + (cx + apex_half - (xR - v * 0.5)) * t_a
    put('A', U(
        diag(xL + vt * 0.5, 0, cx - apex_half * 0.55, CAP, vt),
        diag(xR - v * 0.5, 0, cx + apex_half * 0.55, CAP, v),
        rect(cx - apex_half, CAP - h, cx + apex_half, CAP),
        rect(alx, cross_y - h * 0.5, arx, cross_y + h * 0.5),
    ))

    # B
    b_mid = CAP * 0.52
    put('B', U(
        rect(xL + 10, 0, xL + 10 + v, CAP),
        _right_bowl(xL + 10, xR - 18, b_mid - h * 0.48, CAP, v, h),
        _right_bowl(xL + 10, xR, 0, b_mid + h * 0.48, v, h),
    ))

    # C (strictly horizontal Swiss terminals)
    put('C', cubic_stroke(
        [
            (xR - v * 0.45, CAP * 0.77, -0.15, 1),
            (cx + 8, CAP + OV - h * 0.5, -1, 0),
            (xL + v * 0.5, CAP * 0.5, 0, -1),
            (cx + 8, -OV + h * 0.5, 1, 0),
            (xR - v * 0.45, CAP * 0.23, 0.15, 1),
        ],
        v, h, k=K_SWISS, cut0=0, cut1=0,
    ))

    # D
    put('D', U(
        rect(xL + 10, 0, xL + 10 + v, CAP),
        _right_bowl(xL + 10, xR, 0, CAP, v, h),
    ))

    # E
    put('E', U(
        rect(xL + 16, 0, xL + 16 + v, CAP),
        rect(xL + 16, CAP - h, xR - 8, CAP),
        rect(xL + 16, CAP * 0.52 - h * 0.5, xR - 46, CAP * 0.52 + h * 0.5),
        rect(xL + 16, 0, xR, h),
    ))

    # F
    put('F', U(
        rect(xL + 20, 0, xL + 20 + v, CAP),
        rect(xL + 20, CAP - h, xR - 6, CAP),
        rect(xL + 20, CAP * 0.50 - h * 0.5, xR - 50, CAP * 0.50 + h * 0.5),
    ))

    # G (Swiss horizontal top cut + clean spur)
    g_spur = CAP * 0.43
    put('G', U(
        cubic_stroke(
            [
                (xR - v * 0.48, CAP * 0.78, -0.16, 1),
                (cx + 6, CAP + OV - h * 0.5, -1, 0),
                (xL + v * 0.5, CAP * 0.5, 0, -1),
                (cx + 10, -OV + h * 0.5, 1, 0),
                (xR - v * 0.5, CAP * 0.24, 0, 1),
            ],
            v, h, k=K_SWISS, cut0=0,
        ),
        rect(xR - v, 0, xR, g_spur),
        rect(cx + 18, g_spur - h, xR, g_spur),
    ))

    # H
    put('H', U(
        rect(xL + 10, 0, xL + 10 + v, CAP),
        rect(xR - 10 - v, 0, xR - 10, CAP),
        rect(xL + 10, CAP * 0.51 - h * 0.5, xR - 10, CAP * 0.51 + h * 0.5),
    ))

    # I (clean Swiss serifed I for code clarity)
    put('I', U(
        rect(cx - v * 0.5, 0, cx + v * 0.5, CAP),
        rect(xL + 46, CAP - h, xR - 46, CAP),
        rect(xL + 46, 0, xR - 46, h),
    ))

    # J
    j_hook = CAP * 0.27
    put('J', U(
        rect(xR - 34 - v, j_hook, xR - 34, CAP),
        rect(xL + 60, CAP - h, xR - 34, CAP),
        cubic_stroke(
            [
                (xR - 34 - v * 0.5, j_hook + 8, 0, -1),
                (cx - 12, -OV + h * 0.5, -1, 0),
                (xL + 20 + v * 0.45, j_hook * 0.85, -0.05, 1),
            ],
            v, h, k=K_SWISS, cut1=0,
        ),
    ))

    # K
    k_join = CAP * 0.44
    put('K', U(
        rect(xL + 12, 0, xL + 12 + v, CAP),
        diag(xL + 12 + v * 0.7, k_join - 34, xR - vt * 0.45, CAP, vt),
        diag(xL + 12 + v * 0.7 + 72, k_join + 42, xR - v * 0.45, 0, v),
    ))

    # L
    put('L', U(
        rect(xL + 24, 0, xL + 24 + v, CAP),
        rect(xL + 24, 0, xR - 10, h),
    ))

    # M
    put('M', U(
        rect(xL - 6, 0, xL - 6 + v * 0.92, CAP),
        rect(xR + 6 - v * 0.92, 0, xR + 6, CAP),
        diag(xL - 6 + v * 0.5, CAP, cx, CAP * 0.14, v * 0.88),
        diag(xR + 6 - v * 0.5, CAP, cx, CAP * 0.14, vt * 0.88),
    ))

    # N
    put('N', U(
        rect(xL + 10, 0, xL + 10 + vt, CAP),
        rect(xR - 10 - vt, 0, xR - 10, CAP),
        diag(xL + 10 + vt * 0.5, CAP, xR - 10 - vt * 0.5, 0, v),
    ))

    # O
    put('O', ring(xL, -OV, xR, CAP + OV, v, h, k=K_SWISS))

    # P
    put('P', U(
        rect(xL + 14, 0, xL + 14 + v, CAP),
        _right_bowl(xL + 14, xR - 4, CAP * 0.42, CAP, v, h),
    ))

    # Q
    put('Q', U(
        ring(xL, -OV, xR, CAP + OV, v, h, k=K_SWISS),
        seg_stroke(cx + 38, CAP * 0.24, xR + 8, -56, h * 1.05),
    ))

    # R
    r_mid = CAP * 0.44
    put('R', U(
        rect(xL + 14, 0, xL + 14 + v, CAP),
        _right_bowl(xL + 14, xR - 12, r_mid, CAP, v, h),
        diag(cx + 16, r_mid + h * 0.4, xR - v * 0.4, 0, v),
    ))

    # S
    put('S', _s_spine(xL + 6, xR - 6, 0, CAP, v, h))

    # T
    put('T', U(
        rect(cx - v * 0.5, 0, cx + v * 0.5, CAP),
        rect(xL - 4, CAP - h, xR + 4, CAP),
    ))

    # U
    u_arc = CAP * 0.36
    put('U', U(
        rect(xL + 10, u_arc, xL + 10 + v, CAP),
        rect(xR - 10 - v, u_arc, xR - 10, CAP),
        cubic_stroke(
            [
                (xL + 10 + v * 0.5, u_arc + 6, 0, -1),
                (cx, -OV + h * 0.5, 1, 0),
                (xR - 10 - v * 0.5, u_arc + 6, 0, 1),
            ],
            v, h, k=K_SWISS,
        ),
    ))

    # V
    put('V', U(
        diag(xL + v * 0.5, CAP, cx - apex_half * 0.55, 0, v),
        diag(xR - vt * 0.5, CAP, cx + apex_half * 0.55, 0, vt),
        rect(cx - apex_half, 0, cx + apex_half, h),
    ))

    # W
    wL, wR = xL - 12, xR + 12
    q1 = wL + (wR - wL) * 0.25
    q3 = wL + (wR - wL) * 0.75
    put('W', U(
        diag(wL + v * 0.42, CAP, q1, 0, v * 0.88),
        diag(q1, 0, cx, CAP * 0.84, vt * 0.88),
        diag(cx, CAP * 0.84, q3, 0, v * 0.88),
        diag(q3, 0, wR - vt * 0.42, CAP, vt * 0.88),
    ))

    # X
    put('X', U(
        diag(xL + v * 0.5, CAP, xR - v * 0.5, 0, vd),
        diag(xR - vt * 0.5, CAP, xL + vt * 0.5, 0, vt),
    ))

    # Y
    y_join = CAP * 0.44
    put('Y', U(
        diag(xL + v * 0.45, CAP, cx, y_join, vd),
        diag(xR - vt * 0.45, CAP, cx, y_join, vt),
        rect(cx - v * 0.5, 0, cx + v * 0.5, y_join + 16),
    ))

    # Z
    put('Z', U(
        rect(xL + 6, CAP - h, xR - 6, CAP),
        diag(xR - 6 - v * 0.5, CAP - h * 0.4, xL + 6 + v * 0.5, h * 0.4, vd),
        rect(xL + 6, 0, xR - 6, h),
    ))

    # ==================== LOWERCASE a-z ====================
    # a (classic Helvetica double-story 'a' — smooth open teardrop counter)
    a_belly = XH * 0.55
    put('a', U(
        cubic_stroke(
            [
                (lxL + v * 0.45, XH * 0.77, 0.14, 1),
                (cx - 6, XH + OV - h * 0.5, 1, 0),
                (lxR - v * 0.5, XH * 0.65, 0, -1),
            ],
            v * 0.96, h * 0.96, k=K_SWISS, cut0=0,
        ),
        rect(lxR - v, 0, lxR, XH * 0.67),
        cubic_stroke(
            [
                (lxR - v * 0.48, a_belly + 18, -0.96, -0.28),
                (cx - 10, a_belly - 6, -1, 0),
                (lxL + v * 0.48, a_belly * 0.48, 0, -1),
                (cx - 6, -OV + h * 0.48, 1, 0),
                (lxR - v * 0.48, a_belly * 0.44, 0.55, 0.83),
            ],
            v * 0.92, h * 0.88, k=K_SWISS, rounded=False,
        ),
    ))

    # b
    put('b', U(
        rect(lxL, 0, lxL + v, ASC),
        ring(lxL + v * 0.25, -OV, lxR, XH + OV, v * 0.95, h * 0.95, k=K_SWISS),
    ))

    # c (strictly horizontal Swiss terminals)
    put('c', cubic_stroke(
        [
            (lxR - v * 0.42, XH * 0.76, -0.16, 1),
            (cx + 8, XH + OV - h * 0.5, -1, 0),
            (lxL + v * 0.5, XH * 0.5, 0, -1),
            (cx + 8, -OV + h * 0.5, 1, 0),
            (lxR - v * 0.42, XH * 0.24, 0.16, 1),
        ],
        v * 0.96, h * 0.96, k=K_SWISS, cut0=0, cut1=0,
    ))

    # d
    put('d', U(
        rect(lxR - v, 0, lxR, ASC),
        ring(lxL, -OV, lxR - v * 0.25, XH + OV, v * 0.95, h * 0.95, k=K_SWISS),
    ))

    # e (Helvetica horizontal bottom cut + crisp crossbar)
    put('e', U(
        cubic_stroke(
            [
                (lxR - v * 0.48, XH * 0.52, 0, 1),
                (cx, XH + OV - h * 0.5, -1, 0),
                (lxL + v * 0.5, XH * 0.5, 0, -1),
                (cx + 8, -OV + h * 0.5, 1, 0),
                (lxR - v * 0.42, XH * 0.22, 0.16, 1),
            ],
            v * 0.95, h * 0.95, k=K_SWISS, cut1=0,
        ),
        rect(lxL + v * 0.35, XH * 0.52 - h * 0.48, lxR, XH * 0.52 + h * 0.48),
    ))

    # f (clean architectural f)
    f_stem = cx - v * 0.55
    put('f', U(
        rect(f_stem, 0, f_stem + v, ASC - 130),
        cubic_stroke(
            [
                (f_stem + v * 0.5, ASC - 136, 0, 1),
                (f_stem + v * 0.5 + 115, ASC + OV * 0.5 - h * 0.5, 1, 0),
                (lxR - 20, ASC - h * 0.5, 1, 0),
            ],
            v, h, k=K_SWISS,
        ),
        rect(lxL + 40, XH - h, lxR - 30, XH),
    ))

    # g (double-story g — poised IBM Plex proportions, full x-height bowl + airy lower loop)
    g_top_y0 = XH * 0.34
    g_bot_y1 = XH * 0.17
    g_bw_v, g_bw_h = v * 0.88, h * 0.86
    g_ear_y = XH + OV * 0.55 - g_bw_h * 0.48
    put('g', U(
        # Upper Swiss squircle bowl (full x-height + overshoot, poised vertical ratio)
        ring(lxL + 34, g_top_y0, lxR - 46, XH + OV, g_bw_v, g_bw_h, k=K_SWISS),
        # Smooth connected ear emerging cleanly from upper-right shoulder of bowl
        cubic_stroke(
            [
                (lxR - 118, g_ear_y - 12, 0.90, 0.43),
                (lxR - 64, g_ear_y + 3, 1, 0),
                (lxR - 8, g_ear_y + 3, 1, 0),
            ],
            g_bw_v * 0.90, g_bw_h * 0.90, k=K_SWISS,
        ),
        # Lower airy squircle loop (balanced height, tight natural waist)
        ring(lxL + 14, DESC - OV * 0.7, lxR - 14, g_bot_y1, g_bw_v, g_bw_h, k=K_SWISS),
        # Seamless tangential link from bottom-left of upper bowl into top of lower loop
        cubic_stroke(
            [
                (lxL + 116, g_top_y0 + g_bw_h * 0.46, -0.88, -0.47),
                (lxL + 44, (g_top_y0 + g_bot_y1) * 0.50, 0, -1),
                (cx + 12, g_bot_y1 - g_bw_h * 0.46, 1, 0),
            ],
            g_bw_v * 0.90, g_bw_h * 0.90, k=K_SWISS, rounded=False,
        ),
    ))

    # h
    put('h', U(
        rect(lxL + 8, 0, lxL + 8 + v, ASC),
        _arch_n(lxL + 8, lxR - 8, 0, XH, v, h),
    ))

    # i (Swiss square dot + monospace bars)
    i_sx = cx - v * 0.5
    dot_s = v * 1.04
    put('i', U(
        rect(i_sx, 0, i_sx + v, XH),
        rect(lxL + 60, XH - h, i_sx + v * 0.5, XH),
        rect(lxL + 50, 0, lxR - 50, h),
        rect(cx - dot_s * 0.5, ASC - dot_s, cx + dot_s * 0.5, ASC),
    ))

    # j
    j_sx = cx + 10 - v * 0.5
    put('j', U(
        rect(j_sx, DESC + 110, j_sx + v, XH),
        rect(lxL + 70, XH - h, j_sx + v, XH),
        cubic_stroke(
            [
                (j_sx + v * 0.5, DESC + 116, 0, -1),
                (cx - 58, DESC - OV + h * 0.5, -1, 0),
                (lxL + 36, DESC + h * 0.65, -1, 0.1),
            ],
            v, h, k=K_SWISS,
        ),
        rect(j_sx + v * 0.5 - dot_s * 0.5, ASC - dot_s, j_sx + v * 0.5 + dot_s * 0.5, ASC),
    ))

    # k
    k_ly = XH * 0.44
    put('k', U(
        rect(lxL + 10, 0, lxL + 10 + v, ASC),
        diag(lxL + 10 + v * 0.7, k_ly - 24, lxR - 6 - vt * 0.45, XH, vt),
        diag(lxL + 10 + v * 0.7 + 58, k_ly + 36, lxR - v * 0.45, 0, v),
    ))

    # l (Swiss monospace l: horizontal top-left flag + full symmetric flat base bar)
    l_sx = cx - v * 0.5
    put('l', U(
        rect(l_sx, 0, l_sx + v, ASC),
        rect(lxL + 56, ASC - h, l_sx + v * 0.5, ASC),
        rect(lxL + 50, 0, lxR - 50, h),
    ))

    # m
    mL, mR = xL - 8, xR + 8
    vm = v * 0.88
    hm = h * 0.90
    mid_m = cx + vm * 0.45
    put('m', U(
        rect(mL, 0, mL + vm, XH),
        _arch_n(mL, mid_m, 0, XH, vm, hm),
        _arch_n(mid_m - vm, mR, 0, XH, vm, hm),
    ))

    # n
    put('n', U(
        rect(lxL + 8, 0, lxL + 8 + v, XH),
        _arch_n(lxL + 8, lxR - 8, 0, XH, v, h),
    ))

    # o
    put('o', ring(lxL, -OV, lxR, XH + OV, v * 0.96, h * 0.96, k=K_SWISS))

    # p
    put('p', U(
        rect(lxL, DESC, lxL + v, XH),
        ring(lxL + v * 0.25, -OV, lxR, XH + OV, v * 0.95, h * 0.95, k=K_SWISS),
    ))

    # q
    put('q', U(
        rect(lxR - v, DESC, lxR, XH),
        ring(lxL, -OV, lxR - v * 0.25, XH + OV, v * 0.95, h * 0.95, k=K_SWISS),
    ))

    # r (clean Swiss r with monospace stability)
    r_sx = lxL + 42
    put('r', U(
        rect(r_sx, 0, r_sx + v, XH),
        cubic_stroke(
            [
                (r_sx + v * 0.5, XH * 0.65, 0.1, 1),
                (cx + 42, XH + OV - h * 0.5, 1, 0),
                (lxR - 18, XH - h * 0.45, 1, -0.05),
            ],
            v, h, k=K_SWISS,
        ),
    ))

    # s (strictly horizontal Swiss terminals)
    put('s', _s_spine(lxL + 10, lxR - 10, 0, XH, v * 0.94, h * 0.94))

    # t (clean architectural t)
    t_sx = cx - v * 0.55
    put('t', U(
        rect(t_sx, 118, t_sx + v, min(ASC - 30, XH + 150)),
        cubic_stroke(
            [
                (t_sx + v * 0.5, 124, 0, -1),
                (t_sx + v * 0.5 + 105, -OV * 0.4 + h * 0.5, 1, 0),
                (lxR - 26, h * 0.5, 1, 0),
            ],
            v, h, k=K_SWISS,
        ),
        rect(lxL + 36, XH - h, lxR - 36, XH),
    ))

    # u
    u_peak = -OV + h * 0.5
    u_join = XH * 0.34
    put('u', U(
        rect(lxL + 8, u_join - 6, lxL + 8 + v, XH),
        rect(lxR - 8 - v, 0, lxR - 8, XH),
        cubic_stroke(
            [
                (lxL + 8 + v * 0.5, u_join, 0, -1),
                (cx - v * 0.08, u_peak, 1, 0),
                (lxR - 8 - v * 0.5, u_join, 0.12, 1),
            ],
            v * 0.96, h * 0.96, k=K_SWISS,
        ),
    ))

    # v
    v_apex = v * 0.38
    put('v', U(
        diag(lxL + v * 0.45, XH, cx - v_apex * 0.5, 0, v * 0.95),
        diag(lxR - vt * 0.45, XH, cx + v_apex * 0.5, 0, vt * 0.95),
        rect(cx - v_apex, 0, cx + v_apex, h),
    ))

    # w
    put('w', U(
        diag(wL + v * 0.4, XH, q1, 0, v * 0.86),
        diag(q1, 0, cx, XH * 0.85, vt * 0.86),
        diag(cx, XH * 0.85, q3, 0, v * 0.86),
        diag(q3, 0, wR - vt * 0.4, XH, vt * 0.86),
    ))

    # x
    put('x', U(
        diag(lxL + v * 0.45, XH, lxR - v * 0.45, 0, vd * 0.95),
        diag(lxR - vt * 0.45, XH, lxL + vt * 0.45, 0, vt * 0.95),
    ))

    # y (left arm terminates flush inside right diagonal — zero bottom nub)
    y_rx0, y_rx1 = lxR - vt * 0.45, lxL + 60
    y_join = 18.0
    y_t = (XH - y_join) / (XH - DESC)
    y_jx = y_rx0 + y_t * (y_rx1 - y_rx0)
    y_w = vt * 0.95
    put('y', U(
        diag(lxL + v * 0.45, XH, y_jx, y_join, y_w),
        diag(y_rx0, XH, y_rx1, DESC, y_w),
    ))

    # z
    put('z', U(
        rect(lxL + 6, XH - h, lxR - 6, XH),
        diag(lxR - 6 - v * 0.48, XH - h * 0.35, lxL + 6 + v * 0.48, h * 0.35, vd * 0.95),
        rect(lxL + 6, 0, lxR - 6, h),
    ))

    # ==================== DIGITS 0-9 ====================
    # 0 (Swiss oval + crisp center dot; zero.slash alternate via OpenType `zero`)
    dot_r = min(v * 0.56, 48.0)
    put('zero', U(
        ring(lxL, -OV, lxR, CAP + OV, v * 0.96, h * 0.96, k=K_SWISS),
        blob(cx - dot_r, CAP * 0.5 - dot_r, cx + dot_r, CAP * 0.5 + dot_r, k=0.56),
    ))
    put('zero.slash', U(
        ring(lxL, -OV, lxR, CAP + OV, v * 0.96, h * 0.96, k=K_SWISS),
        seg_stroke(lxL + v * 0.7, CAP * 0.16, lxR - v * 0.7, CAP * 0.84, h * 0.82),
    ))

    # 1
    one_sx = cx + 10 - v * 0.5
    put('one', U(
        rect(one_sx, 0, one_sx + v, CAP),
        seg_stroke(lxL + 42, CAP * 0.75, one_sx + v * 0.5, CAP - h * 0.45, h),
        rect(lxL + 36, 0, lxR - 26, h),
    ))

    # 2
    put('two', U(
        cubic_stroke(
            [
                (lxL + v * 0.48, CAP * 0.74, 0.08, 1),
                (cx, CAP + OV - h * 0.5, 1, 0),
                (lxR - v * 0.5, CAP * 0.75, 0, -1),
                (cx + 25, CAP * 0.43, -0.75, -0.66),
                (lxL + v * 0.45, h * 0.5, -0.6, -0.8),
            ],
            v * 0.96, h * 0.96, k=K_SWISS, cut0=0,
        ),
        rect(lxL, 0, lxR, h),
    ))

    # 3
    m3 = CAP * 0.53
    put('three', U(
        cubic_stroke(
            [
                (lxL + v * 0.45, CAP * 0.78, 0.1, 1),
                (cx, CAP + OV - h * 0.5, 1, 0),
                (lxR - 10 - v * 0.5, (CAP + m3) * 0.5, 0, -1),
                (cx - 26, m3, -1, 0),
            ],
            v * 0.95, h * 0.95, k=K_SWISS, cut0=0,
        ),
        cubic_stroke(
            [
                (cx - 26, m3, 1, 0),
                (lxR - v * 0.5, m3 * 0.5, 0, -1),
                (cx, -OV + h * 0.5, -1, 0),
                (lxL + v * 0.45, CAP * 0.22, -0.1, 1),
            ],
            v * 0.96, h * 0.96, k=K_SWISS, cut1=0,
        ),
    ))

    # 4
    bar4 = CAP * 0.28
    stem4 = lxR - 64 - v
    put('four', U(
        rect(stem4, 0, stem4 + v, CAP),
        diag(stem4 + v * 0.35, CAP, lxL + vt * 0.45, bar4, vt),
        rect(lxL, bar4 - h * 0.5, lxR, bar4 + h * 0.5),
    ))

    # 5
    m5 = CAP * 0.56
    put('five', U(
        rect(lxL + 18, CAP - h, lxR - 16, CAP),
        rect(lxL + 18, m5 - 8, lxL + 18 + v * 0.92, CAP),
        cubic_stroke(
            [
                (lxL + 18 + v * 0.45, m5 - 4, 0.85, 0.5),
                (cx + 8, m5 + 14, 1, 0),
                (lxR - v * 0.5, m5 * 0.5, 0, -1),
                (cx, -OV + h * 0.5, -1, 0),
                (lxL + v * 0.45, CAP * 0.21, -0.1, 1),
            ],
            v * 0.96, h * 0.96, k=K_SWISS, cut1=0,
        ),
    ))

    # 6
    b6 = CAP * 0.55
    put('six', U(
        ring(lxL, -OV, lxR, b6 + OV, v * 0.95, h * 0.95, k=K_SWISS),
        cubic_stroke(
            [
                (lxL + v * 0.48, b6 * 0.5, 0, 1),
                (cx + 12, CAP + OV - h * 0.5, 1, 0),
                (lxR - 14 - v * 0.45, CAP * 0.81, 0.14, -1),
            ],
            v * 0.95, h * 0.95, k=K_SWISS, cut1=0,
        ),
    ))

    # 7
    put('seven', U(
        rect(lxL, CAP - h, lxR, CAP),
        diag(lxR - v * 0.5, CAP - h * 0.35, lxL + (lxR - lxL) * 0.28, 0, v),
    ))

    # 8
    m8 = CAP * 0.52
    put('eight', U(
        ring(lxL + 14, m8 - h * 0.48, lxR - 14, CAP + OV, v * 0.92, h * 0.92, k=K_SWISS),
        ring(lxL, -OV, lxR, m8 + h * 0.48, v * 0.95, h * 0.95, k=K_SWISS),
    ))

    # 9
    b9 = CAP * 0.55
    put('nine', U(
        ring(lxL, CAP - b9 - OV, lxR, CAP + OV, v * 0.95, h * 0.95, k=K_SWISS),
        cubic_stroke(
            [
                (lxR - v * 0.48, CAP - b9 * 0.5, 0, -1),
                (cx - 12, -OV + h * 0.5, -1, 0),
                (lxL + 14 + v * 0.45, CAP * 0.19, -0.14, 1),
            ],
            v * 0.95, h * 0.95, k=K_SWISS, cut1=0,
        ),
    ))

    # ==================== PUNCTUATION & CODE OPERATORS ====================
    op_y = XH * 0.54  # Optically centered operator midline for code!
    p_dot = v * 1.15

    put('period', rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot))
    put('comma', U(
        rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot),
        seg_stroke(cx + p_dot * 0.22, p_dot * 0.25, cx - p_dot * 0.55, -p_dot * 1.05, h * 0.85),
    ))
    put('colon', U(
        rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot),
        rect(cx - p_dot * 0.5, XH * 0.72, cx + p_dot * 0.5, XH * 0.72 + p_dot),
    ))
    put('semicolon', U(
        rect(cx - p_dot * 0.5, XH * 0.72, cx + p_dot * 0.5, XH * 0.72 + p_dot),
        rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot),
        seg_stroke(cx + p_dot * 0.22, p_dot * 0.25, cx - p_dot * 0.55, -p_dot * 1.05, h * 0.85),
    ))
    put('exclam', U(
        rect(cx - v * 0.48, p_dot * 1.85, cx + v * 0.48, CAP),
        rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot),
    ))
    put('question', U(
        cubic_stroke(
            [
                (lxL + 22 + v * 0.45, CAP * 0.76, 0.08, 1),
                (cx, CAP + OV - h * 0.5, 1, 0),
                (lxR - 18 - v * 0.5, CAP * 0.76, 0, -1),
                (cx, CAP * 0.45, 0, -1),
                (cx, p_dot * 1.85, 0, -1),
            ],
            v * 0.94, h * 0.94, k=K_SWISS, cut0=0,
        ),
        rect(cx - p_dot * 0.5, 0, cx + p_dot * 0.5, p_dot),
    ))

    put('hyphen', rect(lxL + 26, op_y - h * 0.5, lxR - 26, op_y + h * 0.5))
    put('underscore', rect(xL - 12, DESC * 0.52 - h * 0.5, xR + 12, DESC * 0.52 + h * 0.5))
    put('plus', U(
        rect(lxL + 10, op_y - h * 0.5, lxR - 10, op_y + h * 0.5),
        rect(cx - h * 0.5, op_y - (lxR - lxL - 20) * 0.5, cx + h * 0.5, op_y + (lxR - lxL - 20) * 0.5),
    ))

    eq_gap = max(h * 2.35, 148.0)
    put('equal', U(
        rect(lxL + 8, op_y + eq_gap * 0.5 - h * 0.5, lxR - 8, op_y + eq_gap * 0.5 + h * 0.5),
        rect(lxL + 8, op_y - eq_gap * 0.5 - h * 0.5, lxR - 8, op_y - eq_gap * 0.5 + h * 0.5),
    ))
    put('less', U(
        seg_stroke(lxR - 20, op_y + 185, lxL + 24, op_y, h),
        seg_stroke(lxL + 24, op_y, lxR - 20, op_y - 185, h),
    ))
    put('greater', U(
        seg_stroke(lxL + 20, op_y + 185, lxR - 24, op_y, h),
        seg_stroke(lxR - 24, op_y, lxL + 20, op_y - 185, h),
    ))
    put('slash', seg_stroke(lxL + 30, DESC * 0.65, lxR - 30, ASC * 0.96, h * 0.96))
    put('backslash', seg_stroke(lxL + 30, ASC * 0.96, lxR - 30, DESC * 0.65, h * 0.96))
    put('bar', rect(cx - h * 0.5, DESC * 0.78, cx + h * 0.5, ASC * 0.98))

    # Brackets & parens (tall, crisp code brackets)
    by0, by1 = DESC * 0.75, ASC * 0.96
    bym = (by0 + by1) * 0.5
    put('parenleft', cubic_stroke(
        [
            (cx + 95, by1, -0.75, -0.66),
            (cx - 52, bym, 0, -1),
            (cx + 95, by0, 0.75, -0.66),
        ],
        v * 0.9, h * 0.9, k=K_SWISS,
    ))
    put('parenright', cubic_stroke(
        [
            (cx - 95, by1, 0.75, -0.66),
            (cx + 52, bym, 0, -1),
            (cx - 95, by0, -0.75, -0.66),
        ],
        v * 0.9, h * 0.9, k=K_SWISS,
    ))
    put('bracketleft', U(
        rect(cx - 75, by0, cx - 75 + h * 0.95, by1),
        rect(cx - 75, by1 - h * 0.9, cx + 100, by1),
        rect(cx - 75, by0, cx + 100, by0 + h * 0.9),
    ))
    put('bracketright', U(
        rect(cx + 75 - h * 0.95, by0, cx + 75, by1),
        rect(cx - 100, by1 - h * 0.9, cx + 75, by1),
        rect(cx - 100, by0, cx + 75, by0 + h * 0.9),
    ))
    put('braceleft', U(
        cubic_stroke(
            [
                (cx + 105, by1, -1, 0),
                (cx - 5, by1 - 120, 0, -1),
                (cx - 5, bym + 95, 0, -1),
                (cx - 115, bym, -1, 0),
            ],
            v * 0.88, h * 0.88, k=0.62,
        ),
        cubic_stroke(
            [
                (cx - 115, bym, 1, 0),
                (cx - 5, bym - 95, 0, -1),
                (cx - 5, by0 + 120, 0, -1),
                (cx + 105, by0, 1, 0),
            ],
            v * 0.88, h * 0.88, k=0.62,
        ),
    ))
    put('braceright', U(
        cubic_stroke(
            [
                (cx - 105, by1, 1, 0),
                (cx + 5, by1 - 120, 0, -1),
                (cx + 5, bym + 95, 0, -1),
                (cx + 115, bym, 1, 0),
            ],
            v * 0.88, h * 0.88, k=0.62,
        ),
        cubic_stroke(
            [
                (cx + 115, bym, -1, 0),
                (cx + 5, bym - 95, 0, -1),
                (cx + 5, by0 + 120, 0, -1),
                (cx - 105, by0, -1, 0),
            ],
            v * 0.88, h * 0.88, k=0.62,
        ),
    ))

    # Quotes & misc symbols
    qw = v * 0.82
    put('quotedbl', U(
        rect(cx - 95, CAP * 0.68, cx - 95 + qw, CAP),
        rect(cx + 95 - qw, CAP * 0.68, cx + 95, CAP),
    ))
    put('quotesingle', rect(cx - qw * 0.5, CAP * 0.68, cx + qw * 0.5, CAP))
    put('grave', seg_stroke(cx - 60, CAP, cx + 60, CAP * 0.72, h * 0.92))

    # *
    star_r = 165.0
    star_parts = []
    for k_i in range(3):
        a = k_i * math.pi / 3.0 + math.pi / 6.0
        star_parts.append(seg_stroke(
            cx - math.cos(a) * star_r, op_y - math.sin(a) * star_r,
            cx + math.cos(a) * star_r, op_y + math.sin(a) * star_r,
            h * 0.86,
        ))
    put('asterisk', U(*star_parts))

    # #
    put('numbersign', U(
        diag(cx - 95, 36, cx - 50, CAP - 20, h * 0.94),
        diag(cx + 50, 36, cx + 95, CAP - 20, h * 0.94),
        rect(lxL + 16, CAP * 0.63 - h * 0.45, lxR, CAP * 0.63 + h * 0.45),
        rect(lxL, CAP * 0.34 - h * 0.45, lxR - 16, CAP * 0.34 + h * 0.45),
    ))

    # $
    put('dollar', U(
        _s_spine(lxL + 8, lxR - 8, 18, CAP - 18, v * 0.92, h * 0.92),
        rect(cx - h * 0.44, -68, cx + h * 0.44, CAP + 68),
    ))

    # %
    pr = 112.0
    put('percent', U(
        ring(xL, CAP - pr * 2, xL + pr * 2, CAP, h * 0.84, h * 0.8, k=K_SWISS),
        ring(xR - pr * 2, 0, xR, pr * 2, h * 0.84, h * 0.8, k=K_SWISS),
        seg_stroke(xL + 26, 0, xR - 26, CAP, h * 0.86),
    ))

    # &
    put('ampersand', U(
        ring(cx - 125, CAP - 265, cx + 85, CAP + OV * 0.5, v * 0.86, h * 0.84, k=K_SWISS),
        cubic_stroke(
            [
                (cx - 30, CAP * 0.55, -0.8, -0.6),
                (lxL + v * 0.45, CAP * 0.25, 0, -1),
                (cx - 10, -OV + h * 0.5, 1, 0),
                (lxR - 26, CAP * 0.28, 0.35, 0.92),
            ],
            v * 0.92, h * 0.92, k=K_SWISS,
        ),
        diag(cx - 75, CAP * 0.54, lxR - v * 0.4, 0, v * 0.92),
    ))

    # @
    put('at', U(
        cubic_stroke(
            [
                (xR - 22, CAP * 0.16, -0.7, -0.7),
                (cx, -OV + h * 0.45, -1, 0),
                (xL + h * 0.45, CAP * 0.5, 0, 1),
                (cx, CAP + OV - h * 0.45, 1, 0),
                (xR - h * 0.45, CAP * 0.52, 0, -1),
                (xR - 86, CAP * 0.26, -1, 0),
            ],
            h * 0.94, h * 0.86, k=K_SWISS,
        ),
        ring(cx - 118, CAP * 0.28, cx + 92, CAP * 0.72, h * 0.88, h * 0.82, k=K_SWISS),
        rect(cx + 92 - h * 0.88, CAP * 0.26, cx + 92, CAP * 0.72),
    ))

    put('asciicircum', U(
        seg_stroke(lxL + 36, CAP * 0.66, cx, CAP, h * 0.95),
        seg_stroke(cx, CAP, lxR - 36, CAP * 0.66, h * 0.95),
    ))
    put('asciitilde', cubic_stroke(
        [
            (lxL + 10, op_y - 32, 0.55, 0.83),
            (cx - 95, op_y + 42, 1, 0),
            (cx + 95, op_y - 42, 1, 0),
            (lxR - 10, op_y + 32, 0.55, 0.83),
        ],
        h * 0.96, h * 0.96, k=0.58,
    ))

    # ==================== CODING LIGATURES (calt) ====================
    # -> (2 cells = 1200u)
    put('arrow_right', U(
        rect(lxL + 20, op_y - h * 0.5, ADV + lxR - 45, op_y + h * 0.5),
        seg_stroke(ADV + lxR - 230, op_y + 185, ADV + lxR - 26, op_y, h),
        seg_stroke(ADV + lxR - 230, op_y - 185, ADV + lxR - 26, op_y, h),
    ), adv=ADV * 2)

    # <- (2 cells = 1200u)
    put('arrow_left', U(
        rect(lxL + 45, op_y - h * 0.5, ADV + lxR - 20, op_y + h * 0.5),
        seg_stroke(lxL + 230, op_y + 185, lxL + 26, op_y, h),
        seg_stroke(lxL + 230, op_y - 185, lxL + 26, op_y, h),
    ), adv=ADV * 2)

    # => (2 cells = 1200u)
    put('fat_arrow_right', U(
        rect(lxL + 16, op_y + eq_gap * 0.48 - h * 0.48, ADV + lxR - 100, op_y + eq_gap * 0.48 + h * 0.48),
        rect(lxL + 16, op_y - eq_gap * 0.48 - h * 0.48, ADV + lxR - 100, op_y - eq_gap * 0.48 + h * 0.48),
        seg_stroke(ADV + lxR - 235, op_y + 205, ADV + lxR - 22, op_y, h),
        seg_stroke(ADV + lxR - 235, op_y - 205, ADV + lxR - 22, op_y, h),
    ), adv=ADV * 2)

    # == (2 cells)
    put('equal_equal', U(
        rect(lxL + 10, op_y + eq_gap * 0.5 - h * 0.5, ADV + lxR - 10, op_y + eq_gap * 0.5 + h * 0.5),
        rect(lxL + 10, op_y - eq_gap * 0.5 - h * 0.5, ADV + lxR - 10, op_y - eq_gap * 0.5 + h * 0.5),
    ), adv=ADV * 2)

    # === (3 cells)
    put('strict_equal', U(
        rect(lxL + 10, op_y + eq_gap * 0.86 - h * 0.46, ADV * 2 + lxR - 10, op_y + eq_gap * 0.86 + h * 0.46),
        rect(lxL + 10, op_y - h * 0.46, ADV * 2 + lxR - 10, op_y + h * 0.46),
        rect(lxL + 10, op_y - eq_gap * 0.86 - h * 0.46, ADV * 2 + lxR - 10, op_y - eq_gap * 0.86 + h * 0.46),
    ), adv=ADV * 3)

    # != (2 cells)
    put('not_equal', U(
        rect(lxL + 10, op_y + eq_gap * 0.5 - h * 0.5, ADV + lxR - 10, op_y + eq_gap * 0.5 + h * 0.5),
        rect(lxL + 10, op_y - eq_gap * 0.5 - h * 0.5, ADV + lxR - 10, op_y - eq_gap * 0.5 + h * 0.5),
        seg_stroke(ADV - 125, op_y - 235, ADV + 125, op_y + 235, h * 0.96),
    ), adv=ADV * 2)

    # !== (3 cells)
    put('strict_not_equal', U(
        rect(lxL + 10, op_y + eq_gap * 0.86 - h * 0.46, ADV * 2 + lxR - 10, op_y + eq_gap * 0.86 + h * 0.46),
        rect(lxL + 10, op_y - h * 0.46, ADV * 2 + lxR - 10, op_y + h * 0.46),
        rect(lxL + 10, op_y - eq_gap * 0.86 - h * 0.46, ADV * 2 + lxR - 10, op_y - eq_gap * 0.86 + h * 0.46),
        seg_stroke(ADV * 1.5 - 150, op_y - 255, ADV * 1.5 + 150, op_y + 255, h * 0.96),
    ), adv=ADV * 3)

    # <= (2 cells)
    put('less_equal', U(
        seg_stroke(ADV + lxR - 150, op_y + 215, lxL + 150, op_y + 52, h),
        seg_stroke(lxL + 150, op_y + 52, ADV + lxR - 150, op_y - 110, h),
        rect(lxL + 140, op_y - 210 - h * 0.5, ADV + lxR - 140, op_y - 210 + h * 0.5),
    ), adv=ADV * 2)

    # >= (2 cells)
    put('greater_equal', U(
        seg_stroke(lxL + 150, op_y + 215, ADV + lxR - 150, op_y + 52, h),
        seg_stroke(ADV + lxR - 150, op_y + 52, lxL + 150, op_y - 110, h),
        rect(lxL + 140, op_y - 210 - h * 0.5, ADV + lxR - 140, op_y - 210 + h * 0.5),
    ), adv=ADV * 2)

    # Full IDE ligatures (DNA #3)
    # :: (2 cells, tight optical spacing)
    c_r = min(v * 0.60, 52.0)
    c_x1, c_x2 = ADV * 0.68, ADV * 1.32
    put('colon_colon', U(
        blob(c_x1 - c_r, XH * 0.78 - c_r, c_x1 + c_r, XH * 0.78 + c_r, k=0.62),
        blob(c_x1 - c_r, XH * 0.22 - c_r, c_x1 + c_r, XH * 0.22 + c_r, k=0.62),
        blob(c_x2 - c_r, XH * 0.78 - c_r, c_x2 + c_r, XH * 0.78 + c_r, k=0.62),
        blob(c_x2 - c_r, XH * 0.22 - c_r, c_x2 + c_r, XH * 0.22 + c_r, k=0.62),
    ), adv=ADV * 2)

    # |> (pipe forward, 2 cells)
    put('pipe_greater', U(
        rect(lxL + 70, op_y - 235, lxL + 70 + h * 0.96, op_y + 235),
        seg_stroke(lxL + 70 + h * 0.5, op_y + 205, ADV + lxR - 70, op_y, h),
        seg_stroke(lxL + 70 + h * 0.5, op_y - 205, ADV + lxR - 70, op_y, h),
    ), adv=ADV * 2)

    # ++ (2 cells, joined horizontal bar)
    p_x1, p_x2 = ADV * 0.56, ADV * 1.44
    put('plus_plus', U(
        rect(lxL + 30, op_y - h * 0.48, ADV + lxR - 30, op_y + h * 0.48),
        rect(p_x1 - h * 0.48, op_y - 195, p_x1 + h * 0.48, op_y + 195),
        rect(p_x2 - h * 0.48, op_y - 195, p_x2 + h * 0.48, op_y + 195),
    ), adv=ADV * 2)

    # -- (2 cells, joined em-bar)
    put('hyphen_hyphen', U(
        rect(lxL + 20, op_y - h * 0.5, ADV + lxR - 20, op_y + h * 0.5),
    ), adv=ADV * 2)

    # .. (2 cells) and ... (3 cells)
    d_r = min(v * 0.62, 54.0)
    put('period_period', U(
        blob(ADV * 0.62 - d_r, 0, ADV * 0.62 + d_r, d_r * 2, k=0.62),
        blob(ADV * 1.38 - d_r, 0, ADV * 1.38 + d_r, d_r * 2, k=0.62),
    ), adv=ADV * 2)
    put('ellipsis_lig', U(
        blob(ADV * 0.65 - d_r, 0, ADV * 0.65 + d_r, d_r * 2, k=0.62),
        blob(ADV * 1.50 - d_r, 0, ADV * 1.50 + d_r, d_r * 2, k=0.62),
        blob(ADV * 2.35 - d_r, 0, ADV * 2.35 + d_r, d_r * 2, k=0.62),
    ), adv=ADV * 3)

    # || (2 cells, tight parallel bars)
    put('bar_bar', U(
        rect(ADV * 0.72 - h * 0.48, DESC + 20, ADV * 0.72 + h * 0.48, ASC - 10),
        rect(ADV * 1.28 - h * 0.48, DESC + 20, ADV * 1.28 + h * 0.48, ASC - 10),
    ), adv=ADV * 2)

    # // (2 cells, tight optical slashes)
    put('slash_slash', U(
        seg_stroke(lxL + 90, DESC + 40, ADV - 30, ASC - 10, h * 0.94),
        seg_stroke(ADV + 30, DESC + 40, ADV * 2 - lxL - 90, ASC - 10, h * 0.94),
    ), adv=ADV * 2)

    # <-> (3 cells, bidirectional arrow)
    put('arrow_both', U(
        rect(lxL + 45, op_y - h * 0.5, ADV * 2 + lxR - 45, op_y + h * 0.5),
        seg_stroke(lxL + 225, op_y + 185, lxL + 24, op_y, h),
        seg_stroke(lxL + 225, op_y - 185, lxL + 24, op_y, h),
        seg_stroke(ADV * 2 + lxR - 225, op_y + 185, ADV * 2 + lxR - 24, op_y, h),
        seg_stroke(ADV * 2 + lxR - 225, op_y - 185, ADV * 2 + lxR - 24, op_y, h),
    ), adv=ADV * 3)

    return g
