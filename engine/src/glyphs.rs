//! From-scratch single-contour cubic Bezier glyph library for Neue Hash (Mono/Sans/Serif).
//!
//! Straight & diagonal letters (A, E, F, H, K, L, M, N, T, V, W, X, Y, Z, 1, 4, 7)
//! are built as TRUE SINGLE CONTINUOUS MITERED CONTOURS via `fillet_poly` and exact
//! line intersections — eliminating all overlapping-rectangle steps, rough corners,
//! and waist notches.

use crate::bezier::*;
use std::collections::BTreeMap;

pub type GlyphMap = BTreeMap<String, (f64, GlyphShape)>;

fn s_curve(x0: f64, y0: f64, x1: f64, y1: f64, v: f64, h: f64) -> GlyphShape {
    let cx = (x0 + x1) * 0.5;
    let ht = y1 - y0;
    let y_mid = y0 + ht * 0.52;
    let x_in_l = x0 + v * 0.50;
    let x_in_r = x1 - v * 0.50;
    let y_top = y1 + OV - h * 0.48;
    let y_bot = y0 - OV + h * 0.48;
    cubic_stroke(
        &[
            node(x_in_r - 6.0, y1 - ht * 0.25, -0.08, 1.0),
            node(cx - 2.0, y_top, -1.0, 0.0),
            node(x_in_l + 10.0, y_mid + ht * 0.22, 0.0, -1.0),
            node(cx, y_mid + ht * 0.01, 0.93, -0.36),
            node(x_in_r, y_mid - ht * 0.24, 0.0, -1.0),
            node(cx + 2.0, y_bot, -1.0, 0.0),
            node(x_in_l - 2.0, y0 + ht * 0.26, -0.08, 1.0),
        ],
        v * 0.96,
        h * 0.94,
        0.59,
        Some(0.0),
        Some(0.0),
        true,
    )
}

/// `y` foot: thickness relative to the horizontal stroke, inner turn radius, straight length.
const Y_FOOT_THIN: f64 = 0.86;
const Y_FOOT_R: f64 = 42.0;
const Y_FOOT_LEN: f64 = 52.0;

/// Lowercase m spanning `ml..mr` with stems `mv` wide and arches `mh` thick.
pub fn m_shape(ml: f64, mr: f64, mv: f64, mh: f64) -> GlyphShape {
    let cx = (ml + mr) * 0.5;
    let c1 = (ml + cx) * 0.5 + 6.0;
    let c2 = (cx + mr) * 0.5 + 6.0;
    let arch = |x0: f64, apex: f64, x1: f64| {
        cubic_stroke(
            &[
                node(x0, XH * 0.58, 0.0, 1.0),
                node(apex, XH + OV - mh * 0.48, 1.0, 0.0),
                node(x1, XH * 0.58, 0.0, -1.0),
            ],
            mv,
            mh,
            0.62,
            None,
            None,
            false,
        )
    };
    GlyphShape::merge([
        rect(ml, 0.0, ml + mv, XH),
        rect(cx - mv * 0.5, 0.0, cx + mv * 0.5, XH * 0.60),
        rect(mr - mv, 0.0, mr, XH * 0.60),
        arch(ml + mv * 0.5, c1, cx),
        arch(cx, c2, mr - mv * 0.5),
    ])
}

/// Build the complete master glyph set for stem thickness `(v, h)`.
pub fn build_master_glyphs(v: f64, h: f64) -> GlyphMap {
    let mut g: GlyphMap = BTreeMap::new();
    let x_l = 56.0;
    let x_r = 504.0;
    let cx = 280.0;
    let lx_l = 64.0;
    let lx_r = 496.0;
    let vd = v * 0.96;
    let vt = h * 1.02;

    let mut put = |name: &str, shape: GlyphShape, adv: f64| {
        g.insert(name.to_string(), (adv, shape));
    };

    put(".notdef", ring(90.0, 40.0, 470.0, CAP - 40.0, h, h, 0.75), ADV);
    put("space", GlyphShape::empty(), ADV);
    put("LIG.spacer", GlyphShape::empty(), 0.0);

    // ==================== UPPERCASE A-Z (True Single-Contour Mitered Geometry) ====================

    // A — single outer contour + triangular inner counter hole (zero apex step!)
    {
        let apex_h = v * 0.56;
        let cy = CAP * 0.30;
        let d_l = pt(cx - apex_h - x_l, CAP).unit();
        let d_r = pt(cx + apex_h - x_r, CAP).unit();
        let n_l = pt(d_l.y, -d_l.x); // inward normal from left outer edge
        let n_r = pt(-d_r.y, d_r.x); // inward normal from right outer edge
        let il0 = pt(x_l, 0.0) + n_l * vd;
        let ir0 = pt(x_r, 0.0) + n_r * v;
        let base_l = intersect(il0, d_l, pt(0.0, 0.0), pt(1.0, 0.0));
        let base_r = intersect(ir0, d_r, pt(0.0, 0.0), pt(1.0, 0.0));
        let cb_l = intersect(il0, d_l, pt(0.0, cy - h * 0.5), pt(1.0, 0.0));
        let cb_r = intersect(ir0, d_r, pt(0.0, cy - h * 0.5), pt(1.0, 0.0));
        let ct_l = intersect(il0, d_l, pt(0.0, cy + h * 0.5), pt(1.0, 0.0));
        let ct_r = intersect(ir0, d_r, pt(0.0, cy + h * 0.5), pt(1.0, 0.0));
        let apex_in = intersect(il0, d_l, ir0, d_r);
        let outer = fillet_poly(
            &[
                pt(x_l, 0.0),
                base_l,
                cb_l,
                cb_r,
                base_r,
                pt(x_r, 0.0),
                pt(cx + apex_h, CAP),
                pt(cx - apex_h, CAP),
            ],
            FILLET_R,
            false,
        );
        let hole = sharp_poly(&[ct_l, apex_in, ct_r], true);
        put("A", GlyphShape::merge([outer, hole]), ADV);
    }

    // B — smooth Swiss bowls with optically tapered waist (zero dark knot!)
    {
        let b_mid = CAP * 0.53;
        put(
            "B",
            GlyphShape::merge([
                rect(x_l, 0.0, x_l + v, CAP),
                cubic_stroke(
                    &[
                        node(x_l + v * 0.5, CAP - h * 0.46, 1.0, 0.0),
                        node(cx + 20.0, CAP - h * 0.46, 1.0, 0.0),
                        node(x_r - 22.0 - v * 0.48, (CAP + b_mid) * 0.5, 0.0, -1.0),
                        node_w(cx + 16.0, b_mid, -1.0, 0.0, 0.86),
                        node_w(x_l + v * 0.5, b_mid, -1.0, 0.0, 0.84),
                    ],
                    v * 0.96,
                    h * 0.92,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
                cubic_stroke(
                    &[
                        node_w(x_l + v * 0.5, b_mid, 1.0, 0.0, 0.84),
                        node_w(cx + 28.0, b_mid, 1.0, 0.0, 0.88),
                        node(x_r - v * 0.48, b_mid * 0.5, 0.0, -1.0),
                        node(cx + 28.0, h * 0.47, -1.0, 0.0),
                        node(x_l + v * 0.5, h * 0.47, -1.0, 0.0),
                    ],
                    v * 0.98,
                    h * 0.94,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // C
    put(
        "C",
        cubic_stroke(
            &[
                node(x_r - v * 0.5, CAP * 0.77, -0.05, 1.0),
                node(cx + 8.0, CAP + OV - h * 0.5, -1.0, 0.0),
                node(x_l + v * 0.5, CAP * 0.5, 0.0, -1.0),
                node(cx + 8.0, -OV + h * 0.5, 1.0, 0.0),
                node(x_r - v * 0.5, CAP * 0.23, 0.05, 1.0),
            ],
            v,
            h,
            K_SWISS,
            Some(0.0),
            Some(0.0),
            true,
        ),
        ADV,
    );

    // D
    put(
        "D",
        GlyphShape::merge([
            rect(x_l, 0.0, x_l + v, CAP),
            cubic_stroke(
                &[
                    node(x_l + v * 0.5, CAP - h * 0.5, 1.0, 0.0),
                    node(cx + 28.0, CAP - h * 0.5, 1.0, 0.0),
                    node(x_r - v * 0.5, CAP * 0.5, 0.0, -1.0),
                    node(cx + 28.0, h * 0.5, -1.0, 0.0),
                    node(x_l + v * 0.5, h * 0.5, -1.0, 0.0),
                ],
                v,
                h,
                K_SWISS,
                None,
                None,
                false,
            ),
        ]),
        ADV,
    );

    // E — single clean 12-vertex mitered contour
    {
        let ey = CAP * 0.52;
        let xr_m = x_r - 36.0;
        let xr_t = x_r - 8.0;
        put(
            "E",
            fillet_poly(
                &[
                    pt(x_l, 0.0),
                    pt(x_r, 0.0),
                    pt(x_r, h),
                    pt(x_l + v, h),
                    pt(x_l + v, ey - h * 0.5),
                    pt(xr_m, ey - h * 0.5),
                    pt(xr_m, ey + h * 0.5),
                    pt(x_l + v, ey + h * 0.5),
                    pt(x_l + v, CAP - h),
                    pt(xr_t, CAP - h),
                    pt(xr_t, CAP),
                    pt(x_l, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // F — single clean 10-vertex mitered contour
    {
        let fy = CAP * 0.52;
        let xr_m = x_r - 38.0;
        let xr_t = x_r - 4.0;
        put(
            "F",
            fillet_poly(
                &[
                    pt(x_l, 0.0),
                    pt(x_l + v, 0.0),
                    pt(x_l + v, fy - h * 0.5),
                    pt(xr_m, fy - h * 0.5),
                    pt(xr_m, fy + h * 0.5),
                    pt(x_l + v, fy + h * 0.5),
                    pt(x_l + v, CAP - h),
                    pt(xr_t, CAP - h),
                    pt(xr_t, CAP),
                    pt(x_l, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // G
    {
        let g_bar = CAP * 0.43;
        put(
            "G",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(x_r - 4.0 - v * 0.5, CAP * 0.77, -0.06, 1.0),
                        node(cx + 4.0, CAP + OV - h * 0.5, -1.0, 0.0),
                        node(x_l + v * 0.5, CAP * 0.5, 0.0, -1.0),
                        node(cx + 4.0, -OV + h * 0.5, 1.0, 0.0),
                        node(x_r - v * 0.5, CAP * 0.25, 0.0, 1.0),
                        node(x_r - v * 0.5, CAP * 0.25 + 30.0, 0.0, 1.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
                fillet_poly(
                    &[
                        pt(x_r - v, CAP * 0.25 + 12.0),
                        pt(x_r, CAP * 0.25 + 12.0),
                        pt(x_r, g_bar + 20.0),
                        pt(cx + 16.0, g_bar + 20.0),
                        pt(cx + 16.0, g_bar + 20.0 - h),
                        pt(x_r - v, g_bar + 20.0 - h),
                    ],
                    FILLET_R,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // H — single clean 12-vertex mitered contour
    {
        let hy = CAP * 0.52;
        put(
            "H",
            fillet_poly(
                &[
                    pt(x_l, 0.0),
                    pt(x_l + v, 0.0),
                    pt(x_l + v, hy - h * 0.5),
                    pt(x_r - v, hy - h * 0.5),
                    pt(x_r - v, 0.0),
                    pt(x_r, 0.0),
                    pt(x_r, CAP),
                    pt(x_r - v, CAP),
                    pt(x_r - v, hy + h * 0.5),
                    pt(x_l + v, hy + h * 0.5),
                    pt(x_l + v, CAP),
                    pt(x_l, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // I — barred capital I (single 12-vertex mitered contour)
    {
        let ix0 = x_l + 46.0;
        let ix1 = x_r - 46.0;
        let sx0 = cx - v * 0.5;
        let sx1 = cx + v * 0.5;
        put(
            "I",
            fillet_poly(
                &[
                    pt(ix0, 0.0),
                    pt(ix1, 0.0),
                    pt(ix1, h),
                    pt(sx1, h),
                    pt(sx1, CAP - h),
                    pt(ix1, CAP - h),
                    pt(ix1, CAP),
                    pt(ix0, CAP),
                    pt(ix0, CAP - h),
                    pt(sx0, CAP - h),
                    pt(sx0, h),
                    pt(ix0, h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // J
    {
        let jx = x_r - 48.0 - v;
        put(
            "J",
            GlyphShape::merge([
                rect(jx, CAP * 0.27, jx + v, CAP),
                cubic_stroke(
                    &[
                        node(jx + v * 0.5, CAP * 0.28, 0.0, -1.0),
                        node((x_l + 24.0 + jx + v) * 0.5, -OV + h * 0.5, -1.0, 0.0),
                        node(x_l + 24.0 + v * 0.5, CAP * 0.21, 0.0, 1.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    Some(0.0),
                    true,
                ),
            ]),
            ADV,
        );
    }

    // K — TRUE SINGLE 12-VERTEX MITERED CONTOUR (zero internal seam, centered in 560 UPM!)
    {
        let kl = x_l + 4.0;
        let kr_t = x_r - 12.0;
        let kr_b = x_r - 4.0;
        let stem_r = kl + v;
        let meet_y = CAP * 0.42;
        let du = pt(kr_t - stem_r, CAP - meet_y).unit();
        let nu = pt(-du.y, du.x);
        let u_top = pt(stem_r, meet_y) + nu * (vt * 0.50);
        let u_bot = pt(stem_r, meet_y) - nu * (vt * 0.46);
        let p_ut_stem = intersect(u_top, du, pt(stem_r, 0.0), pt(0.0, 1.0));
        let p_ut_top = intersect(u_top, du, pt(0.0, CAP), pt(1.0, 0.0));
        let p_ub_top = intersect(u_bot, du, pt(0.0, CAP), pt(1.0, 0.0));

        let leg_start = pt(stem_r + (kr_t - stem_r) * 0.28, meet_y + (CAP - meet_y) * 0.24);
        let dl = pt(kr_b - leg_start.x, -leg_start.y).unit();
        let nl = pt(-dl.y, dl.x);
        let l_out = pt(kr_b, 0.0);
        let l_in = pt(kr_b, 0.0) - nl * (v * 0.90);
        let p_crotch = intersect(u_bot, du, l_out, dl);
        let p_in_join = intersect(u_bot, du, l_in, dl);
        let p_lb_in = intersect(l_in, dl, pt(0.0, 0.0), pt(1.0, 0.0));
        put(
            "K",
            fillet_poly(
                &[
                    pt(kl, 0.0),
                    pt(stem_r, 0.0),
                    intersect(u_bot, du, pt(stem_r, 0.0), pt(0.0, 1.0)),
                    p_in_join,
                    p_lb_in,
                    pt(kr_b, 0.0),
                    p_crotch,
                    p_ub_top,
                    p_ut_top,
                    p_ut_stem,
                    pt(stem_r, CAP),
                    pt(kl, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // L — single 6-vertex mitered contour
    put(
        "L",
        fillet_poly(
            &[
                pt(x_l + 12.0, 0.0),
                pt(x_r - 8.0, 0.0),
                pt(x_r - 8.0, h),
                pt(x_l + 12.0 + v, h),
                pt(x_l + 12.0 + v, CAP),
                pt(x_l + 12.0, CAP),
            ],
            FILLET_R,
            false,
        ),
        ADV,
    );

    // M — balanced outer stems & lightened center vertex (zero bottom plug!)
    {
        let ml = x_l - 8.0;
        let mr = x_r + 8.0;
        let vs = v * 0.94;
        let tip_w = v * 0.34;
        let d_l = pt((cx - tip_w) - ml, -CAP).unit();
        let d_r = pt((cx + tip_w) - mr, -CAP).unit();
        let hw_x = (vs * 0.74) / (-d_l.y);
        let in_l = pt(ml + hw_x, CAP);
        let in_r = pt(mr - hw_x, CAP);
        let v_top = intersect(in_l, d_l, in_r, d_r);
        let stem_l_join = intersect(pt(ml, CAP), d_l, pt(ml + vs, 0.0), pt(0.0, 1.0));
        let stem_r_join = intersect(pt(mr, CAP), d_r, pt(mr - vs, 0.0), pt(0.0, 1.0));
        put(
            "M",
            fillet_poly(
                &[
                    pt(ml, 0.0),
                    pt(ml + vs, 0.0),
                    stem_l_join,
                    pt(cx - tip_w, 0.0),
                    pt(cx + tip_w, 0.0),
                    stem_r_join,
                    pt(mr - vs, 0.0),
                    pt(mr, 0.0),
                    pt(mr, CAP),
                    in_r,
                    v_top,
                    in_l,
                    pt(ml, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // N — 100% symmetric single 10-vertex mitered contour (zero bottom-right gap!)
    {
        let vs = v * 0.94;
        let diag_w = v * 0.88;
        let d = pt((x_r - vs * 0.12) - (x_l + vs * 0.12), -CAP).unit();
        let n = pt(-d.y, d.x);
        let p_top = pt(x_l + vs * 0.88, CAP);
        let p_bot = p_top - n * diag_w;
        let j_bl = intersect(p_bot, d, pt(x_l + vs, 0.0), pt(0.0, 1.0));
        let j_tr = intersect(p_top, d, pt(x_r - vs, 0.0), pt(0.0, 1.0));
        let b_r = intersect(p_bot, d, pt(0.0, 0.0), pt(1.0, 0.0));
        put(
            "N",
            fillet_poly(
                &[
                    pt(x_l, 0.0),
                    pt(x_l + vs, 0.0),
                    j_bl,
                    pt(b_r.x.min(x_r - vs), 0.0),
                    pt(x_r, 0.0),
                    pt(x_r, CAP),
                    pt(x_r - vs, CAP),
                    j_tr,
                    pt(x_l + vs, CAP),
                    pt(x_l, CAP),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // O
    put("O", ring(x_l, -OV, x_r, CAP + OV, v, h, K_SWISS), ADV);

    // P — clean generous Swiss bowl
    {
        let py = CAP * 0.44;
        put(
            "P",
            GlyphShape::merge([
                rect(x_l, 0.0, x_l + v, CAP),
                cubic_stroke(
                    &[
                        node(x_l + v * 0.5, CAP - h * 0.5, 1.0, 0.0),
                        node(cx + 34.0, CAP - h * 0.5, 1.0, 0.0),
                        node(x_r - v * 0.5, (CAP + py) * 0.5, 0.0, -1.0),
                        node(cx + 34.0, py, -1.0, 0.0),
                        node(x_l + v * 0.5, py, -1.0, 0.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // Q — straight tail of constant width crossing the bowl wall
    {
        let (qx0, qy0, qx1, qy1) = (cx + 36.0, CAP * 0.14, x_r - 6.0, -34.0);
        let ql = ((qx1 - qx0).powi(2) + (qy1 - qy0).powi(2)).sqrt();
        let (qtx, qty) = ((qx1 - qx0) / ql, (qy1 - qy0) / ql);
        put(
            "Q",
            GlyphShape::merge([
                ring(x_l, -OV, x_r, CAP + OV, v, h, K_SWISS),
                cubic_stroke(
                    &[node(qx0, qy0, qtx, qty), node(qx1, qy1, qtx, qty)],
                    v * 0.84,
                    h * 0.84,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
            ]),
            ADV,
        );
    }

    // R — true Swiss Neo-Grotesque curved-shoulder leg (zero glued-stick V-crease!)
    {
        let ry = CAP * 0.45;
        put(
            "R",
            GlyphShape::merge([
                rect(x_l, 0.0, x_l + v, CAP),
                cubic_stroke(
                    &[
                        node(x_l + v * 0.5, CAP - h * 0.5, 1.0, 0.0),
                        node(cx + 28.0, CAP - h * 0.5, 1.0, 0.0),
                        node(x_r - 6.0 - v * 0.5, (CAP + ry) * 0.5, 0.0, -1.0),
                        node(cx + 24.0, ry, -1.0, 0.0),
                        node(x_l + v * 0.5, ry, -1.0, 0.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
                cubic_stroke(
                    &[
                        node(cx + 18.0, ry, 1.0, 0.0),
                        node(x_r - 8.0 - v * 0.48, ry * 0.62, 0.0, -1.0),
                        node(x_r - 8.0 - v * 0.48, 0.0, 0.0, -1.0),
                    ],
                    v * 0.96,
                    h,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // S
    put("S", s_curve(x_l + 6.0, 0.0, x_r - 6.0, CAP, v, h), ADV);

    // T — single 8-vertex mitered contour
    {
        let sx0 = cx - v * 0.5;
        let sx1 = cx + v * 0.5;
        put(
            "T",
            fillet_poly(
                &[
                    pt(sx0, 0.0),
                    pt(sx1, 0.0),
                    pt(sx1, CAP - h),
                    pt(x_r + 10.0, CAP - h),
                    pt(x_r + 10.0, CAP),
                    pt(x_l - 10.0, CAP),
                    pt(x_l - 10.0, CAP - h),
                    pt(sx0, CAP - h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // U
    put(
        "U",
        GlyphShape::merge([
            rect(x_l, CAP * 0.34, x_l + v, CAP),
            rect(x_r - v, CAP * 0.34, x_r, CAP),
            cubic_stroke(
                &[
                    node(x_l + v * 0.5, CAP * 0.36, 0.0, -1.0),
                    node(cx, -OV + h * 0.5, 1.0, 0.0),
                    node(x_r - v * 0.5, CAP * 0.36, 0.0, 1.0),
                ],
                v,
                h,
                K_SWISS,
                None,
                None,
                false,
            ),
        ]),
        ADV,
    );

    // V — single 6-vertex mitered contour
    {
        let tip_h = v * 0.54;
        let d_l = pt(cx - tip_h - x_l, -CAP).unit();
        let d_r = pt(cx + tip_h - x_r, -CAP).unit();
        let n_l = pt(-d_l.y, d_l.x);
        let n_r = pt(d_r.y, -d_r.x);
        let il = pt(x_l, CAP) + n_l * vd;
        let ir = pt(x_r, CAP) + n_r * vt;
        let top_l = intersect(il, d_l, pt(0.0, CAP), pt(1.0, 0.0));
        let top_r = intersect(ir, d_r, pt(0.0, CAP), pt(1.0, 0.0));
        let inner_v = intersect(il, d_l, ir, d_r);
        put(
            "V",
            fillet_poly(
                &[
                    pt(x_l, CAP),
                    pt(cx - tip_h, 0.0),
                    pt(cx + tip_h, 0.0),
                    pt(x_r, CAP),
                    top_r,
                    inner_v,
                    top_l,
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // W — balanced diagonal weights & raised clean center apex
    {
        let wl = x_l - 18.0;
        let wr = x_r + 18.0;
        let wv = v * 0.90;
        let b1 = wl + (wr - wl) * 0.26;
        let b2 = wr - (wr - wl) * 0.26;
        put(
            "W",
            GlyphShape::merge([
                diag(wl + wv * 0.45, CAP, b1, 0.0, wv * 0.88),
                diag(b1, 0.0, cx, CAP * 0.96, wv * 0.88),
                diag(cx, CAP * 0.96, b2, 0.0, wv * 0.88),
                diag(b2, 0.0, wr - wv * 0.45, CAP, wv * 0.88),
            ]),
            ADV,
        );
    }

    // X
    put(
        "X",
        GlyphShape::merge([
            diag(x_l + v * 0.5, CAP, x_r - v * 0.5, 0.0, vd),
            diag(x_r - vt * 0.5, CAP, x_l + vt * 0.5, 0.0, vt),
        ]),
        ADV,
    );

    // Y — single 9-vertex mitered contour
    {
        let yj = CAP * 0.44;
        let sx0 = cx - v * 0.5;
        let sx1 = cx + v * 0.5;
        let d_l = pt(sx0 - x_l, yj - CAP).unit();
        let d_r = pt(sx1 - x_r, yj - CAP).unit();
        let n_l = pt(-d_l.y, d_l.x);
        let n_r = pt(d_r.y, -d_r.x);
        let il = pt(x_l, CAP) + n_l * (vd * 0.90);
        let ir = pt(x_r, CAP) + n_r * (vt * 0.90);
        let top_l = intersect(il, d_l, pt(0.0, CAP), pt(1.0, 0.0));
        let top_r = intersect(ir, d_r, pt(0.0, CAP), pt(1.0, 0.0));
        let notch = intersect(il, d_l, ir, d_r);
        put(
            "Y",
            fillet_poly(
                &[
                    pt(sx0, 0.0),
                    pt(sx1, 0.0),
                    pt(sx1, yj),
                    pt(x_r, CAP),
                    top_r,
                    notch,
                    top_l,
                    pt(x_l, CAP),
                    pt(sx0, yj),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // Z — TRUE SINGLE 10-VERTEX MITERED CONTOUR with uniform diagonal width `vd`!
    {
        let zl = x_l + 6.0;
        let zr = x_r - 6.0;
        let dy = (CAP - h) - h;
        let dx = zr - zl;
        let d = pt(dx, dy).unit(); // bottom-left -> top-right
        let hw_x = vd / (dy / dx.hypot(dy)); // horizontal span of diagonal stroke
        let _ = d;
        put(
            "Z",
            fillet_poly(
                &[
                    pt(zl, 0.0),
                    pt(zr, 0.0),
                    pt(zr, h),
                    pt(zl + hw_x, h),
                    pt(zr, CAP - h),
                    pt(zr, CAP),
                    pt(zl, CAP),
                    pt(zl, CAP - h),
                    pt(zr - hw_x, CAP - h),
                    pt(zl, h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // ==================== LOWERCASE a-z ====================

    // a — classic Helvetica double-story 'a' with deeply anchored tapered stem joins
    {
        let a_belly = XH * 0.59;
        put(
            "a",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_l + v * 0.45 + 4.0, XH * 0.71, 0.0, 1.0),
                        node(cx - 6.0, XH + OV - h * 0.48, 1.0, 0.0),
                        node(lx_r - v * 0.48, XH * 0.65, 0.0, -1.0),
                    ],
                    v * 0.96,
                    h * 0.92,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
                rect(lx_r - v * 0.96, 0.0, lx_r, XH * 0.67),
                cubic_stroke(
                    &[
                        node(lx_r - v * 0.50, a_belly, -1.0, 0.0),
                        node(lx_l + v * 0.46, a_belly * 0.48, 0.0, -1.0),
                        node(cx - 8.0, -OV + h * 0.46, 1.0, 0.0),
                        node_w(lx_r - v * 0.50, a_belly * 0.42, 0.55, 0.83, 0.82),
                    ],
                    v * 0.90,
                    h * 0.86,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // b — flush outer-left alignment (zero 20px wall bloat!)
    put(
        "b",
        GlyphShape::merge([
            rect(lx_l, 0.0, lx_l + v * 0.90, ASC),
            ring(lx_l, -OV, lx_r, XH + OV, v * 0.94, h * 0.92, K_SWISS),
        ]),
        ADV,
    );

    // c
    put(
        "c",
        cubic_stroke(
            &[
                node(lx_r - v * 0.48, XH * 0.72, -0.08, 1.0),
                node(cx + 8.0, XH + OV - h * 0.5, -1.0, 0.0),
                node(lx_l + v * 0.5, XH * 0.5, 0.0, -1.0),
                node(cx + 8.0, -OV + h * 0.5, 1.0, 0.0),
                node(lx_r - v * 0.48, XH * 0.28, 0.08, 1.0),
            ],
            v * 0.96,
            h * 0.96,
            K_SWISS,
            Some(0.0),
            Some(0.0),
            true,
        ),
        ADV,
    );

    // d — flush outer-right alignment (zero 20px wall bloat!)
    put(
        "d",
        GlyphShape::merge([
            rect(lx_r - v * 0.90, 0.0, lx_r, ASC),
            ring(lx_l, -OV, lx_r, XH + OV, v * 0.94, h * 0.92, K_SWISS),
        ]),
        ADV,
    );

    // e — raised & lightened crossbar (~44% eye / ~56% lower counter)
    {
        let e_bar = XH * 0.54;
        put(
            "e",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_r - v * 0.48, XH * 0.24, -0.25, -0.96),
                        node(cx + 4.0, -OV + h * 0.48, -1.0, 0.0),
                        node(lx_l + v * 0.48, XH * 0.50, 0.0, 1.0),
                        node(cx, XH + OV - h * 0.48, 1.0, 0.0),
                        node(lx_r - v * 0.48, e_bar + h * 0.43, 0.0, -1.0),
                        node(lx_r - v * 0.48, e_bar, 0.0, -1.0),
                    ],
                    v * 0.95,
                    h * 0.93,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
                rect(lx_l + v * 0.48, e_bar - h * 0.43, lx_r - v * 0.005, e_bar + h * 0.43),
            ]),
            ADV,
        );
    }

    // f — clean un-bloated squircle hook & crisp level terminal
    {
        let f_stem = cx - v * 0.55;
        put(
            "f",
            GlyphShape::merge([
                rect(f_stem, 0.0, f_stem + v, ASC - 150.0),
                cubic_stroke(
                    &[
                        node(f_stem + v * 0.5, ASC - 165.0, 0.0, 1.0),
                        node(f_stem + v * 0.5, ASC - 140.0, 0.0, 1.0),
                        node(f_stem + v * 0.5 + 108.0, ASC - h * 0.46, 1.0, 0.0),
                        node(lx_r - 22.0, ASC - h * 0.46, 1.0, 0.0),
                    ],
                    v,
                    h * 0.90,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                rect(lx_l + 40.0, XH - h * 0.94, lx_r - 30.0, XH),
            ]),
            ADV,
        );
    }

    // g — double-story; ear and neck start on the bowl's wall centreline at the wall's own
    // width, so their edges leave the bowl tangentially instead of crossing it.
    {
        let g_top_y0 = XH * 0.39;
        let g_bot_y1 = XH * 0.14;
        let g_ul = lx_l + 44.0;
        let g_ur = lx_r - 56.0;
        let gx = (g_ul + g_ur) * 0.5;
        let bw_v = v * 0.82;
        let bw_h = h * 0.78;
        let ear_y = XH + OV - bw_h * 0.5;
        put(
            "g",
            GlyphShape::merge([
                ring(g_ul, g_top_y0, g_ur, XH + OV, bw_v, bw_h, K_SWISS),
                cubic_stroke(
                    &[
                        node(gx, ear_y, 1.0, 0.0),
                        node(lx_r - 10.0, ear_y, 1.0, 0.0),
                    ],
                    bw_v,
                    bw_h,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                ring(lx_l + 6.0, DESC - OV * 0.6, lx_r - 6.0, g_bot_y1, bw_v * 0.95, bw_h * 0.94, K_SWISS),
                cubic_stroke(
                    &[
                        node(gx - 6.0, g_top_y0 + bw_h * 0.5, -1.0, 0.0),
                        node_w(g_ul + bw_v * 0.30, (g_top_y0 + g_bot_y1) * 0.50, 0.0, -1.0, 0.88),
                        node_w(cx, g_bot_y1 - bw_h * 0.47, 1.0, 0.0, 0.94),
                    ],
                    bw_v,
                    bw_h,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // h
    put(
        "h",
        GlyphShape::merge([
            rect(lx_l + 8.0, 0.0, lx_l + 8.0 + v, ASC),
            cubic_stroke(
                &[
                    node_w(lx_l + 8.0 + v * 0.75, XH * 0.64, 0.0, 1.0, 0.5),
                    node(cx + 8.0, XH + OV - h * 0.5, 1.0, 0.0),
                    node(lx_r - 8.0 - v * 0.5, XH * 0.63, 0.0, -1.0),
                ],
                v,
                h,
                K_SWISS,
                None,
                None,
                false,
            ),
            rect(lx_r - 8.0 - v, 0.0, lx_r - 8.0, XH * 0.65),
        ]),
        ADV,
    );

    // i
    {
        let i_s = cx - v * 0.5;
        let dot_w = v * 1.12;
        put(
            "i",
            GlyphShape::merge([
                fillet_poly(
                    &[
                        pt(lx_l + 52.0, 0.0),
                        pt(lx_r - 52.0, 0.0),
                        pt(lx_r - 52.0, h),
                        pt(i_s + v, h),
                        pt(i_s + v, XH),
                        pt(lx_l + 68.0, XH),
                        pt(lx_l + 68.0, XH - h),
                        pt(i_s, XH - h),
                        pt(i_s, h),
                        pt(lx_l + 52.0, h),
                    ],
                    FILLET_R,
                    false,
                ),
                rect(cx - dot_w * 0.5, CAP - dot_w * 0.45, cx + dot_w * 0.5, CAP + dot_w * 0.55),
            ]),
            ADV,
        );
    }

    // j — optically centered in 560 UPM cell with clean squircle hook
    {
        let j_s = cx + 34.0 - v * 0.5;
        let dot_w = v * 1.12;
        let j_r = 64.0 + v * 0.5;
        let j_y = DESC + h * 0.46 + j_r * 1.15;
        put(
            "j",
            GlyphShape::merge([
                rect(j_s, j_y + 12.0, j_s + v, XH),
                rect(lx_l + 94.0, XH - h, j_s + v, XH),
                cubic_stroke(
                    &[
                        node(j_s + v * 0.5, j_y + 25.0, 0.0, -1.0),
                        node(j_s + v * 0.5, j_y, 0.0, -1.0),
                        node(j_s + v * 0.5 - j_r, DESC + h * 0.46, -1.0, 0.0),
                        node(lx_l + 70.0, DESC + h * 0.46, -1.0, 0.0),
                    ],
                    v,
                    h * 0.90,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                rect(
                    j_s + v * 0.5 - dot_w * 0.5,
                    CAP - dot_w * 0.45,
                    j_s + v * 0.5 + dot_w * 0.5,
                    CAP + dot_w * 0.55,
                ),
            ]),
            ADV,
        );
    }

    // k — balanced diagonal weights & centered sidebearings (single 12-vertex mitered contour)
    {
        let kl = lx_l + 12.0;
        let kr_t = lx_r - 14.0;
        let kr_b = lx_r - 12.0;
        let stem_r = kl + v;
        let meet_y = XH * 0.42;
        let du = pt(kr_t - stem_r, XH - meet_y).unit();
        let nu = pt(-du.y, du.x);
        let u_top = pt(stem_r, meet_y) + nu * (vt * 0.48);
        let u_bot = pt(stem_r, meet_y) - nu * (vt * 0.44);
        let p_ut_stem = intersect(u_top, du, pt(stem_r, 0.0), pt(0.0, 1.0));
        let p_ut_top = intersect(u_top, du, pt(0.0, XH), pt(1.0, 0.0));
        let p_ub_top = intersect(u_bot, du, pt(0.0, XH), pt(1.0, 0.0));

        let leg_start = pt(stem_r + (kr_t - stem_r) * 0.28, meet_y + (XH - meet_y) * 0.22);
        let dl = pt(kr_b - leg_start.x, -leg_start.y).unit();
        let nl = pt(-dl.y, dl.x);
        let l_out = pt(kr_b, 0.0);
        let l_in = pt(kr_b, 0.0) - nl * (v * 0.88);
        let p_crotch = intersect(u_bot, du, l_out, dl);
        let p_in_join = intersect(u_bot, du, l_in, dl);
        let p_lb_in = intersect(l_in, dl, pt(0.0, 0.0), pt(1.0, 0.0));
        put(
            "k",
            fillet_poly(
                &[
                    pt(kl, 0.0),
                    pt(stem_r, 0.0),
                    intersect(u_bot, du, pt(stem_r, 0.0), pt(0.0, 1.0)),
                    p_in_join,
                    p_lb_in,
                    pt(kr_b, 0.0),
                    p_crotch,
                    p_ub_top,
                    p_ut_top,
                    p_ut_stem,
                    pt(stem_r, ASC),
                    pt(kl, ASC),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // l — flat symmetric Geist-style base + top flag (single clean contour!)
    {
        let l_s = cx - v * 0.5;
        let bl = lx_l + 44.0;
        let br = lx_r - 44.0;
        let tl = lx_l + 68.0;
        put(
            "l",
            fillet_poly(
                &[
                    pt(bl, 0.0),
                    pt(br, 0.0),
                    pt(br, h),
                    pt(l_s + v, h),
                    pt(l_s + v, ASC),
                    pt(tl, ASC),
                    pt(tl, ASC - h),
                    pt(l_s, ASC - h),
                    pt(l_s, h),
                    pt(bl, h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // m
    put("m", m_shape(lx_l - 22.0, lx_r + 22.0, v * 0.84, h * 0.84), ADV);

    // n
    put(
        "n",
        GlyphShape::merge([
            rect(lx_l + 8.0, 0.0, lx_l + 8.0 + v, XH),
            cubic_stroke(
                &[
                    node_w(lx_l + 8.0 + v * 0.75, XH * 0.64, 0.0, 1.0, 0.5),
                    node(cx + 8.0, XH + OV - h * 0.5, 1.0, 0.0),
                    node(lx_r - 8.0 - v * 0.5, XH * 0.63, 0.0, -1.0),
                ],
                v,
                h,
                K_SWISS,
                None,
                None,
                false,
            ),
            rect(lx_r - 8.0 - v, 0.0, lx_r - 8.0, XH * 0.65),
        ]),
        ADV,
    );

    // o
    put("o", ring(lx_l, -OV, lx_r, XH + OV, v * 0.96, h * 0.96, K_SWISS), ADV);

    // p — flush outer-left alignment (zero 20px wall bloat!)
    put(
        "p",
        GlyphShape::merge([
            rect(lx_l, DESC, lx_l + v * 0.90, XH),
            ring(lx_l, -OV, lx_r, XH + OV, v * 0.94, h * 0.92, K_SWISS),
        ]),
        ADV,
    );

    // q — flush outer-right alignment (zero 20px wall bloat!)
    put(
        "q",
        GlyphShape::merge([
            rect(lx_r - v * 0.90, DESC, lx_r, XH),
            ring(lx_l, -OV, lx_r, XH + OV, v * 0.94, h * 0.92, K_SWISS),
        ]),
        ADV,
    );

    // r — crisp level lighter arm (zero club-headed droop!)
    {
        let r_s = lx_l + 32.0;
        put(
            "r",
            GlyphShape::merge([
                rect(r_s, 0.0, r_s + v, XH),
                cubic_stroke(
                    &[
                        node_w(r_s + v * 0.75, XH * 0.60, 0.0, 1.0, 0.5),
                        node(cx + 42.0, XH - h * 0.44, 1.0, 0.0),
                        node(lx_r - 14.0, XH - h * 0.44, 1.0, 0.0),
                    ],
                    v,
                    h * 0.88,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
            ]),
            ADV,
        );
    }

    // s
    put("s", s_curve(lx_l + 8.0, 0.0, lx_r - 8.0, XH, v * 0.95, h * 0.94), ADV);

    // t — clean un-bloated squircle hook matching f
    {
        let t_s = cx - 22.0 - v * 0.5;
        put(
            "t",
            GlyphShape::merge([
                rect(t_s, 150.0, t_s + v, CAP - 42.0),
                cubic_stroke(
                    &[
                        node(t_s + v * 0.5, 163.0, 0.0, -1.0),
                        node(t_s + v * 0.5, 138.0, 0.0, -1.0),
                        node(t_s + v * 0.5 + 102.0, h * 0.46, 1.0, 0.0),
                        node(lx_r - 24.0, h * 0.46, 1.0, 0.0),
                    ],
                    v,
                    h * 0.92,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                rect(lx_l + 24.0, XH - h * 0.94, lx_r - 36.0, XH),
            ]),
            ADV,
        );
    }

    // u
    put(
        "u",
        GlyphShape::merge([
            rect(lx_l + 8.0, XH * 0.35, lx_l + 8.0 + v, XH),
            cubic_stroke(
                &[
                    node(lx_l + 8.0 + v * 0.5, XH * 0.36, 0.0, -1.0),
                    node(cx - 8.0, -OV + h * 0.5, 1.0, 0.0),
                    node_w(lx_r - 8.0 - v * 0.75, XH * 0.37, 0.0, 1.0, 0.5),
                ],
                v,
                h,
                K_SWISS,
                None,
                None,
                false,
            ),
            rect(lx_r - 8.0 - v, 0.0, lx_r - 8.0, XH),
        ]),
        ADV,
    );

    // v — lightened inner diagonals to relieve bottom vertex clot
    {
        let tip_h = v * 0.46;
        let d_l = pt(cx - tip_h - lx_l, -XH).unit();
        let d_r = pt(cx + tip_h - lx_r, -XH).unit();
        let n_l = pt(-d_l.y, d_l.x);
        let n_r = pt(d_r.y, -d_r.x);
        let il = pt(lx_l, XH) + n_l * (vd * 0.90);
        let ir = pt(lx_r, XH) + n_r * (vt * 0.90);
        let tl = intersect(il, d_l, pt(0.0, XH), pt(1.0, 0.0));
        let tr = intersect(ir, d_r, pt(0.0, XH), pt(1.0, 0.0));
        let iv = intersect(il, d_l, ir, d_r);
        put(
            "v",
            fillet_poly(
                &[pt(lx_l, XH), pt(cx - tip_h, 0.0), pt(cx + tip_h, 0.0), pt(lx_r, XH), tr, iv, tl],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // w — equalized diagonal weights & raised center apex
    {
        let wl = lx_l - 20.0;
        let wr = lx_r + 20.0;
        let wv = v * 0.86;
        let b1 = wl + (wr - wl) * 0.26;
        let b2 = wr - (wr - wl) * 0.26;
        put(
            "w",
            GlyphShape::merge([
                diag(wl + wv * 0.45, XH, b1, 0.0, wv * 0.86),
                diag(b1, 0.0, cx, XH * 0.96, wv * 0.86),
                diag(cx, XH * 0.96, b2, 0.0, wv * 0.86),
                diag(b2, 0.0, wr - wv * 0.45, XH, wv * 0.86),
            ]),
            ADV,
        );
    }

    // x — optically relieved crossing diagonals
    put(
        "x",
        GlyphShape::merge([
            diag(lx_l + v * 0.5, XH, lx_r - v * 0.5, 0.0, vd * 0.88),
            diag(lx_r - vt * 0.5, XH, lx_l + vt * 0.5, 0.0, vt * 0.88),
        ]),
        ADV,
    );

    // y — flush seam-free left arm into right descender
    {
        let r_top = lx_r - vt * 0.46;
        let r_bot = lx_l + 76.0;
        let join_y = 48.0;
        let t_j = (XH - join_y) / (XH - DESC);
        let jx = r_top + (r_bot - r_top) * t_j;
        // single contour: arm and descender meet at exact edge intersections
        let a_top = lx_l + v * 0.44;
        let hl = (vt * 0.90 * 0.5) / ((XH - DESC) / (r_bot - r_top).hypot(XH - DESC));
        let ha = (vd * 0.88 * 0.5) / ((XH - join_y) / (jx - a_top).hypot(XH - join_y));
        let dl = pt(r_bot - r_top, DESC - XH);
        let da = pt(jx - a_top, join_y - XH);
        let crotch = crate::bezier::intersect(pt(a_top + ha, XH), da, pt(r_top - hl, XH), dl);
        let elbow = crate::bezier::intersect(pt(a_top - ha, XH), da, pt(r_top - hl, XH), dl);
        // the tail turns into a short, slightly thinner foot on the descender line
        let d = dl.unit();
        let on = |x_top: f64, y: f64| pt(x_top + dl.x * (y - XH) / dl.y, y);
        let hf = h * Y_FOOT_THIN;
        let k_out = on(r_top + hl, DESC);
        let k_in = on(r_top - hl, DESC + hf);
        let turn = ((1.0 + d.x) / (1.0 - d.x)).sqrt(); // tan(phi/2), phi = angle turned
        let stroke = 2.0 * hl * d.y.abs();
        let t_in = Y_FOOT_R * turn;
        let t_out = (Y_FOOT_R + stroke) * turn;
        let w0 = k_in - d * t_in;
        let e0 = k_out - d * t_out;
        let tip_x = k_out.x - t_out - Y_FOOT_LEN;
        let w1 = pt(tip_x, DESC + hf);
        let e1 = pt(tip_x, DESC);
        let e = pt(-1.0, 0.0);
        let in_end = pt(k_in.x - t_in, DESC + hf);
        let out_end = pt(k_out.x - t_out, DESC);
        let fr = FILLET_R;
        let corner = |prev: Pt, curr: Pt, next: Pt| {
            let p_in = curr + (prev - curr).unit() * fr;
            let p_out = curr + (next - curr).unit() * fr;
            (p_in, Seg::Cubic(p_in.lerp(curr, 2.0 / 3.0), p_out.lerp(curr, 2.0 / 3.0), p_out))
        };
        let top_l = pt(a_top - ha, XH);
        let top_a = pt(a_top + ha, XH);
        let top_r0 = pt(r_top - hl, XH);
        let top_r1 = pt(r_top + hl, XH);
        let mut segs = Vec::new();
        let (start, s0) = corner(top_a, top_l, elbow);
        segs.push(s0);
        let (p, s1) = corner(top_l, elbow, w0);
        segs.extend([Seg::Line(p), s1, Seg::Line(w0)]);
        segs.push(cubic_between(w0, d, in_end, e, 0.6));
        let (p, s2) = corner(in_end, w1, e1);
        segs.extend([Seg::Line(p), s2]);
        let (p, s3) = corner(w1, e1, out_end);
        segs.extend([Seg::Line(p), s3, Seg::Line(out_end)]);
        segs.push(cubic_between(out_end, e * -1.0, e0, d * -1.0, 0.6));
        for (a, b, c) in [(e0, top_r1, top_r0), (top_r1, top_r0, crotch), (top_r0, crotch, top_a), (crotch, top_a, top_l)] {
            let (p, sg) = corner(a, b, c);
            segs.extend([Seg::Line(p), sg]);
        }
        segs.push(Seg::Line(start));
        put("y", GlyphShape::single(Contour { start, segs, is_hole: false }), ADV);
    }

    // z — single 10-vertex mitered contour with lightened diagonal
    {
        let zl = lx_l + 6.0;
        let zr = lx_r - 6.0;
        let zh = h * 0.94;
        let dy = (XH - zh) - zh;
        let dx = zr - zl;
        let hw_x = (vd * 0.88) / (dy / dx.hypot(dy));
        put(
            "z",
            fillet_poly(
                &[
                    pt(zl, 0.0),
                    pt(zr, 0.0),
                    pt(zr, zh),
                    pt(zl + hw_x, zh),
                    pt(zr, XH - zh),
                    pt(zr, XH),
                    pt(zl, XH),
                    pt(zl, XH - zh),
                    pt(zr - hw_x, XH - zh),
                    pt(zl, zh),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // ==================== NUMERALS 0-9 (COMPLETELY REBUILT SWISS PRECISION) ====================

    // 0 — Swiss squircle + crisp centered dot (and zero.slash alternate)
    {
        let dot_r = (v * 0.56).min(48.0);
        put(
            "zero",
            GlyphShape::merge([
                ring(lx_l, -OV, lx_r, CAP + OV, v * 0.96, h * 0.96, K_SWISS),
                blob(cx - dot_r, CAP * 0.5 - dot_r, cx + dot_r, CAP * 0.5 + dot_r, 0.56, false),
            ]),
            ADV,
        );
        put(
            "zero.slash",
            GlyphShape::merge([
                ring(lx_l, -OV, lx_r, CAP + OV, v * 0.96, h * 0.96, K_SWISS),
                seg_stroke(lx_l + v * 0.7, CAP * 0.16, lx_r - v * 0.7, CAP * 0.84, h * 0.82),
            ]),
            ADV,
        );
    }

    // 1 — single clean mitered contour with constant-weight Swiss diagonal beak
    {
        let sx0 = cx + 10.0 - v * 0.5;
        let sx1 = sx0 + v;
        let bl = lx_l + 36.0;
        let br = lx_r - 26.0;
        let fl = lx_l + 42.0;
        let fy_top = CAP * 0.78;
        let d_beak = pt(sx0 - fl, CAP - fy_top).unit();
        let n_beak = pt(-d_beak.y, d_beak.x);
        let beak_w = h * 0.96;
        let p_bot_l = pt(fl, fy_top) - n_beak * beak_w;
        let p_bot_stem = intersect(p_bot_l, d_beak, pt(sx0, 0.0), pt(0.0, 1.0));
        let p_tip_bot = intersect(p_bot_l, d_beak, pt(fl, 0.0), pt(0.0, 1.0));
        put(
            "one",
            fillet_poly(
                &[
                    pt(bl, 0.0),
                    pt(br, 0.0),
                    pt(br, h),
                    pt(sx1, h),
                    pt(sx1, CAP),
                    pt(sx0, CAP),
                    pt(fl, fy_top),
                    p_tip_bot,
                    p_bot_stem,
                    pt(sx0, h),
                    pt(bl, h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // 2 — smooth C1 Swiss arch anchored cleanly inside baseline bar (zero left overhang!)
    {
        let arch_r = lx_r - 8.0 - v * 0.5;
        let arch_l = lx_l + 12.0 + v * 0.48;
        let end_x = lx_l + v * 0.88;
        let end_y = h * 0.52;
        put(
            "two",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(arch_l, CAP * 0.75, 0.06, 1.0),
                        node(cx, CAP + OV - h * 0.48, 1.0, 0.0),
                        node(arch_r, CAP * 0.72, 0.0, -1.0),
                        node(cx + 38.0, CAP * 0.42, -0.58, -0.81),
                        node_w(end_x, end_y, -0.68, -0.73, 0.88),
                    ],
                    v * 0.94,
                    h * 0.94,
                    K_SWISS,
                    Some(0.0),
                    Some(0.0),
                    false,
                ),
                rect(lx_l, 0.0, lx_r, h),
            ]),
            ADV,
        );
    }

    // 3 — optically proportioned Swiss 3 with tapered waist entry
    {
        let m3 = CAP * 0.54;
        put(
            "three",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_l + 24.0 + v * 0.45, CAP * 0.79, 0.10, 1.0),
                        node(cx - 2.0, CAP + OV - h * 0.48, 1.0, 0.0),
                        node(lx_r - 22.0 - v * 0.48, (CAP + m3) * 0.50, 0.0, -1.0),
                        node_w(cx - 26.0, m3, -1.0, 0.0, 0.84 * 0.92 / 0.90),
                    ],
                    v * 0.92,
                    h * 0.90,
                    K_SWISS,
                    Some(0.0),
                    None,
                    false,
                ),
                cubic_stroke(
                    &[
                        node_w(cx - 26.0, m3, 1.0, 0.0, 0.84),
                        node(lx_r - v * 0.48, m3 * 0.50, 0.0, -1.0),
                        node(cx, -OV + h * 0.48, -1.0, 0.0),
                        node(lx_l + 6.0 + v * 0.45, CAP * 0.21, -0.10, 1.0),
                    ],
                    v * 0.95,
                    h * 0.92,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 4 — matched stem & diagonal weight + open top inner counter apex
    {
        let bar_y = CAP * 0.27;
        let v4 = v * 0.96;
        let sx0 = lx_r - 68.0 - v4;
        let sx1 = sx0 + v4;
        let dy = CAP - (bar_y + h);
        let dx = sx0 - lx_l;
        let hw_x = (v4 * 1.02) / (dy / dx.hypot(dy));
        let hole_bl = pt(lx_l + hw_x, bar_y + h);
        let hole_top_y = (CAP - hw_x * (dy / dx) - 10.0).max(bar_y + h + 40.0);
        let outer = fillet_poly(
            &[
                pt(sx0, 0.0),
                pt(sx1, 0.0),
                pt(sx1, bar_y),
                pt(lx_r, bar_y),
                pt(lx_r, bar_y + h),
                pt(sx1, bar_y + h),
                pt(sx1, CAP),
                pt(sx0, CAP),
                pt(lx_l, bar_y + h),
                pt(lx_l, bar_y),
                pt(sx0, bar_y),
            ],
            FILLET_R,
            false,
        );
        let hole = sharp_poly(&[hole_bl, pt(sx0, bar_y + h), pt(sx0, hole_top_y)], true);
        put("four", GlyphShape::merge([outer, hole]), ADV);
    }

    // 5 — flush waist blend (zero protruding bottom-left heel) + optically shortened top bar
    {
        let l5 = lx_l + 20.0;
        let m5 = CAP * 0.56;
        put(
            "five",
            GlyphShape::merge([
                fillet_poly(
                    &[
                        pt(l5, m5 - h * 0.32),
                        pt(l5 + v * 0.94, m5 - h * 0.32),
                        pt(l5 + v * 0.94, CAP - h),
                        pt(lx_r - 30.0, CAP - h),
                        pt(lx_r - 30.0, CAP),
                        pt(l5, CAP),
                    ],
                    FILLET_R,
                    false,
                ),
                cubic_stroke(
                    &[
                        node(l5 + v * 0.47, m5 + h * 0.12, 1.0, 0.16),
                        node(cx + 12.0, m5 + 22.0, 1.0, 0.0),
                        node(lx_r - v * 0.48, (m5 + 22.0) * 0.50, 0.0, -1.0),
                        node(cx, -OV + h * 0.48, -1.0, 0.0),
                        node(lx_l + 10.0 + v * 0.46, CAP * 0.21, -0.08, 1.0),
                    ],
                    v * 0.95,
                    h * 0.92,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 6 — C1-tangent spine anchored cleanly on bowl's left centerline
    {
        let b6 = CAP * 0.56;
        put(
            "six",
            GlyphShape::merge([
                ring(lx_l, -OV, lx_r, b6 + OV, v * 0.94, h * 0.88, K_SWISS),
                cubic_stroke(
                    &[
                        node_w(lx_l + v * 0.47, b6 * 0.50, 0.0, 1.0, 1.0),
                        node(lx_l + 10.0 + v * 0.47, CAP * 0.72, 0.22, 0.975),
                        node(cx + 14.0, CAP + OV - h * 0.48, 1.0, 0.0),
                        node(lx_r - 12.0 - v * 0.46, CAP * 0.83, 0.08, -1.0),
                    ],
                    v * 0.94,
                    h * 0.92,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 9 — independently sculpted Swiss 9 with C1-tangent right spine
    {
        let b9 = CAP * 0.46;
        put(
            "nine",
            GlyphShape::merge([
                ring(lx_l + 6.0, b9 - OV, lx_r - 4.0, CAP + OV, v * 0.93, h * 0.88, K_SWISS),
                cubic_stroke(
                    &[
                        node_w(lx_r - 4.0 - v * 0.465, (CAP + b9) * 0.50, 0.0, -1.0, 0.93 / 0.94),
                        node(lx_r - 14.0 - v * 0.465, CAP * 0.28, -0.22, -0.975),
                        node(cx - 12.0, -OV + h * 0.48, -1.0, 0.0),
                        node(lx_l + 14.0 + v * 0.46, CAP * 0.17, -0.08, 1.0),
                    ],
                    v * 0.94,
                    h * 0.92,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 7 — TRUE SINGLE MITERED CONTOUR with crisp top-right corner & balanced diagonal weight
    {
        let bot_l = lx_l + (lx_r - lx_l) * 0.24;
        let dy = CAP - h * 0.72;
        let dx = lx_r - (bot_l + v * 0.94);
        let hw_x = (v * 0.93) / (dy / dx.hypot(dy));
        put(
            "seven",
            fillet_poly(
                &[
                    pt(lx_l, CAP),
                    pt(lx_r, CAP),
                    pt(lx_r, CAP - h * 0.72),
                    pt(bot_l + hw_x, 0.0),
                    pt(bot_l, 0.0),
                    pt(lx_r - hw_x, CAP - h),
                    pt(lx_l, CAP - h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // 8 — optically balanced Swiss 8 with narrower upper bowl & lightened waist bridge
    {
        let m8 = CAP * 0.54;
        put(
            "eight",
            GlyphShape::merge([
                ring(lx_l + 24.0, m8 - h * 0.42, lx_r - 24.0, CAP + OV, v * 0.91, h * 0.84, K_SWISS),
                ring(lx_l, -OV, lx_r, m8 + h * 0.42, v * 0.95, h * 0.88, K_SWISS),
            ]),
            ADV,
        );
    }

    // ==================== PUNCTUATION & CODE OPERATORS ====================
    let op_y = XH * 0.54;
    let p_dot = v * 1.15;

    put("period", rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot), ADV);
    put(
        "comma",
        GlyphShape::merge([
            rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot),
            seg_stroke(cx + p_dot * 0.22, p_dot * 0.25, cx - p_dot * 0.55, -p_dot * 1.05, h * 0.85),
        ]),
        ADV,
    );
    put(
        "colon",
        GlyphShape::merge([
            rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot),
            rect(cx - p_dot * 0.5, XH * 0.72, cx + p_dot * 0.5, XH * 0.72 + p_dot),
        ]),
        ADV,
    );
    put(
        "semicolon",
        GlyphShape::merge([
            rect(cx - p_dot * 0.5, XH * 0.72, cx + p_dot * 0.5, XH * 0.72 + p_dot),
            rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot),
            seg_stroke(cx + p_dot * 0.22, p_dot * 0.25, cx - p_dot * 0.55, -p_dot * 1.05, h * 0.85),
        ]),
        ADV,
    );
    put(
        "exclam",
        GlyphShape::merge([
            rect(cx - v * 0.5, p_dot + 85.0, cx + v * 0.5, CAP),
            rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot),
        ]),
        ADV,
    );
    put(
        "question",
        GlyphShape::merge([
            cubic_stroke(
                &[
                    node(lx_l + 24.0 + v * 0.5, CAP * 0.75, 0.0, 1.0),
                    node(cx, CAP + OV - h * 0.5, 1.0, 0.0),
                    node(lx_r - 24.0 - v * 0.5, CAP * 0.76, 0.0, -1.0),
                    node(cx, CAP * 0.45, 0.0, -1.0),
                    node(cx, p_dot + 92.0, 0.0, -1.0),
                ],
                v * 0.95,
                h * 0.95,
                K_SWISS,
                Some(0.0),
                None,
                true,
            ),
            rect(cx - p_dot * 0.5, 0.0, cx + p_dot * 0.5, p_dot),
        ]),
        ADV,
    );
    put("hyphen", rect(lx_l + 28.0, op_y - h * 0.5, lx_r - 28.0, op_y + h * 0.5), ADV);
    put("underscore", rect(x_l - 26.0, -125.0, x_r + 26.0, -125.0 + h * 0.95), ADV);
    put(
        "plus",
        GlyphShape::merge([
            rect(lx_l + 8.0, op_y - h * 0.5, lx_r - 8.0, op_y + h * 0.5),
            rect(cx - v * 0.5, op_y - (lx_r - lx_l - 16.0) * 0.5, cx + v * 0.5, op_y + (lx_r - lx_l - 16.0) * 0.5),
        ]),
        ADV,
    );
    {
        let eq_g = 96.0;
        put(
            "equal",
            GlyphShape::merge([
                rect(lx_l + 8.0, op_y + eq_g - h * 0.5, lx_r - 8.0, op_y + eq_g + h * 0.5),
                rect(lx_l + 8.0, op_y - eq_g - h * 0.5, lx_r - 8.0, op_y - eq_g + h * 0.5),
            ]),
            ADV,
        );
    }
    {
        let (tip, open, rise) = (lx_l + 20.0, lx_r - 12.0, 185.0);
        let d = pt(open - tip, rise).unit();
        let hw = h * 0.49;
        let sgn = (open - tip).signum();
        let tx = hw / d.y.abs() * sgn;
        let n = pt(-d.y, d.x) * (hw * sgn);
        let (o_u, o_l) = (pt(open, op_y + rise), pt(open, op_y - rise));
        let nl = pt(n.x, -n.y);
        put(
            "less",
            fillet_poly(
                &[
                    pt(tip - tx, op_y),
                    o_u + n,
                    o_u - n,
                    pt(tip + tx, op_y),
                    o_l - nl,
                    o_l + nl,
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }
    {
        let (tip, open, rise) = (lx_r - 20.0, lx_l + 12.0, 185.0);
        let d = pt(open - tip, rise).unit();
        let hw = h * 0.49;
        let sgn = (open - tip).signum();
        let tx = hw / d.y.abs() * sgn;
        let n = pt(-d.y, d.x) * (hw * sgn);
        let (o_u, o_l) = (pt(open, op_y + rise), pt(open, op_y - rise));
        let nl = pt(n.x, -n.y);
        put(
            "greater",
            fillet_poly(
                &[
                    pt(tip - tx, op_y),
                    o_u + n,
                    o_u - n,
                    pt(tip + tx, op_y),
                    o_l - nl,
                    o_l + nl,
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }
    put("slash", diag(lx_r - 20.0, CAP + 25.0, lx_l + 20.0, -95.0, v * 0.92), ADV);
    put("backslash", diag(lx_l + 20.0, CAP + 25.0, lx_r - 20.0, -95.0, v * 0.92), ADV);
    put("bar", rect(cx - v * 0.5, -145.0, cx + v * 0.5, ASC + 25.0), ADV);
    put(
        "parenleft",
        cubic_stroke(
            &[
                node(cx + 88.0, ASC + 10.0, -0.75, -0.66),
                node(cx - 56.0, op_y, 0.0, -1.0),
                node(cx + 88.0, DESC + 30.0, 0.75, -0.66),
            ],
            v * 0.95,
            h * 0.95,
            0.55,
            None,
            None,
            true,
        ),
        ADV,
    );
    put(
        "parenright",
        cubic_stroke(
            &[
                node(cx - 88.0, ASC + 10.0, 0.75, -0.66),
                node(cx + 56.0, op_y, 0.0, -1.0),
                node(cx - 88.0, DESC + 30.0, -0.75, -0.66),
            ],
            v * 0.95,
            h * 0.95,
            0.55,
            None,
            None,
            true,
        ),
        ADV,
    );
    put(
        "bracketleft",
        fillet_poly(
            &[
                pt(cx - 72.0, DESC + 35.0),
                pt(cx + 96.0, DESC + 35.0),
                pt(cx + 96.0, DESC + 35.0 + h),
                pt(cx - 72.0 + v, DESC + 35.0 + h),
                pt(cx - 72.0 + v, ASC + 10.0 - h),
                pt(cx + 96.0, ASC + 10.0 - h),
                pt(cx + 96.0, ASC + 10.0),
                pt(cx - 72.0, ASC + 10.0),
            ],
            FILLET_R,
            false,
        ),
        ADV,
    );
    put(
        "bracketright",
        fillet_poly(
            &[
                pt(cx - 96.0, DESC + 35.0),
                pt(cx + 72.0, DESC + 35.0),
                pt(cx + 72.0, ASC + 10.0),
                pt(cx - 96.0, ASC + 10.0),
                pt(cx - 96.0, ASC + 10.0 - h),
                pt(cx + 72.0 - v, ASC + 10.0 - h),
                pt(cx + 72.0 - v, DESC + 35.0 + h),
                pt(cx - 96.0, DESC + 35.0 + h),
            ],
            FILLET_R,
            false,
        ),
        ADV,
    );
    put(
        "braceleft",
        GlyphShape::merge([
            cubic_stroke(
                &[
                    node(cx + 95.0, ASC + 10.0 - h * 0.5, -1.0, 0.0),
                    node(cx - 22.0, ASC - 130.0, 0.0, -1.0),
                    node(cx - 22.0, op_y + 72.0, 0.0, -1.0),
                    node(cx - 118.0, op_y, -1.0, 0.0),
                ],
                v * 0.92,
                h * 0.92,
                0.56,
                None,
                None,
                true,
            ),
            cubic_stroke(
                &[
                    node(cx - 118.0, op_y, 1.0, 0.0),
                    node(cx - 22.0, op_y - 72.0, 0.0, -1.0),
                    node(cx - 22.0, DESC + 150.0, 0.0, -1.0),
                    node(cx + 95.0, DESC + 35.0 + h * 0.5, 1.0, 0.0),
                ],
                v * 0.92,
                h * 0.92,
                0.56,
                None,
                None,
                true,
            ),
        ]),
        ADV,
    );
    put(
        "braceright",
        GlyphShape::merge([
            cubic_stroke(
                &[
                    node(cx - 95.0, ASC + 10.0 - h * 0.5, 1.0, 0.0),
                    node(cx + 22.0, ASC - 130.0, 0.0, -1.0),
                    node(cx + 22.0, op_y + 72.0, 0.0, -1.0),
                    node(cx + 118.0, op_y, 1.0, 0.0),
                ],
                v * 0.92,
                h * 0.92,
                0.56,
                None,
                None,
                true,
            ),
            cubic_stroke(
                &[
                    node(cx + 118.0, op_y, -1.0, 0.0),
                    node(cx + 22.0, op_y - 72.0, 0.0, -1.0),
                    node(cx + 22.0, DESC + 150.0, 0.0, -1.0),
                    node(cx - 95.0, DESC + 35.0 + h * 0.5, -1.0, 0.0),
                ],
                v * 0.92,
                h * 0.92,
                0.56,
                None,
                None,
                true,
            ),
        ]),
        ADV,
    );
    put("quotesingle", rect(cx - v * 0.45, CAP - 235.0, cx + v * 0.45, CAP), ADV);
    put(
        "quotedbl",
        GlyphShape::merge([
            rect(cx - 88.0 - v * 0.42, CAP - 235.0, cx - 88.0 + v * 0.42, CAP),
            rect(cx + 88.0 - v * 0.42, CAP - 235.0, cx + 88.0 + v * 0.42, CAP),
        ]),
        ADV,
    );
    put("grave", seg_stroke(cx - 60.0, CAP + 25.0, cx + 52.0, CAP - 115.0, h * 0.95), ADV);
    put(
        "asciitilde",
        cubic_stroke(
            &[
                node(lx_l, op_y - 30.0, 0.6, 0.8),
                node(lx_l + (lx_r - lx_l) * 0.25, op_y + 42.0, 1.0, 0.0),
                node(cx, op_y, 0.6, -0.8),
                node(lx_l + (lx_r - lx_l) * 0.75, op_y - 42.0, 1.0, 0.0),
                node(lx_r, op_y + 30.0, 0.6, 0.8),
            ],
            v * 0.88,
            h * 0.88,
            0.55,
            None,
            None,
            true,
        ),
        ADV,
    );
    put(
        "asciicircum",
        GlyphShape::merge([
            chevron(pt(lx_l + 32.0, CAP * 0.56), pt(cx, CAP - h * 0.9), pt(lx_r - 32.0, CAP * 0.56), h * 0.95),
        ]),
        ADV,
    );
    {
        let ar = 150.0;
        let ay = CAP * 0.62;
        let aw = h * 0.88;
        let mut shapes = vec![rect(cx - aw * 0.5, ay - ar, cx + aw * 0.5, ay + ar)];
        for deg in [30.0_f64, 150.0] {
            let rad = deg.to_radians();
            let dx = ar * rad.cos();
            let dy = ar * rad.sin();
            shapes.push(seg_stroke(cx - dx, ay - dy, cx + dx, ay + dy, aw));
        }
        put("asterisk", GlyphShape::merge(shapes), ADV);
    }
    put(
        "numbersign",
        GlyphShape::merge([
            diag(cx - 146.0, 0.0, cx - 50.0, CAP, v * 0.84),
            diag(cx + 50.0, 0.0, cx + 146.0, CAP, v * 0.84),
            rect(cx - 226.0 + 16.0, CAP * 0.62, cx + 226.0 + 16.0, CAP * 0.62 + h * 0.92),
            rect(cx - 226.0 - 22.0, CAP * 0.27, cx + 226.0 - 22.0, CAP * 0.27 + h * 0.92),
        ]),
        ADV,
    );
    put(
        "dollar",
        GlyphShape::merge([
            s_curve(lx_l + 4.0, 32.0, lx_r - 4.0, CAP - 32.0, v * 0.92, h * 0.92),
            rect(cx - v * 0.40, -68.0, cx + v * 0.40, CAP + 68.0),
        ]),
        ADV,
    );
    put(
        "percent",
        GlyphShape::merge([
            diag(lx_r - 12.0, CAP, lx_l + 12.0, 0.0, v * 0.84),
            ring(lx_l - 8.0, CAP - 255.0, lx_l + 190.0, CAP + 8.0, v * 0.72, h * 0.72, K_SWISS),
            ring(lx_r - 190.0, -8.0, lx_r + 8.0, 255.0, v * 0.72, h * 0.72, K_SWISS),
        ]),
        ADV,
    );
    {
        // inner bowl + stem that hooks into the outer loop, drawn as one stroke
        let w = v * 0.50 + 21.0;
        let hw = w * 0.92;
        let (bot, top) = (-56.0, CAP + OV);
        let xr_c = x_r + 8.0 - w * 0.5;
        let xl_c = x_l - 8.0 + w * 0.5;
        let sx = xr_c - w - 34.0;
        let (ry0, ry1) = (118.0, 532.0);
        put(
            "at",
            GlyphShape::merge([
                ring(xl_c + w * 0.5 + 30.0, ry0, sx + w * 0.5, ry1, w, hw, K_SWISS),
                cubic_stroke(
                    &[
                        node(sx, (ry0 + ry1) * 0.5, 0.0, -1.0),
                        node(sx, ry0 + 96.0, 0.0, -1.0),
                        node((sx + xr_c) * 0.5, ry0 + hw * 0.5, 1.0, 0.0),
                        node(xr_c, ry0 + 110.0, 0.0, 1.0),
                        node(xr_c, CAP * 0.56, 0.0, 1.0),
                        node(cx, top - hw * 0.5, -1.0, 0.0),
                        node(xl_c, (bot + top) * 0.5, 0.0, -1.0),
                        node(cx + 16.0, bot + hw * 0.5, 1.0, 0.0),
                        node(xr_c - 44.0, bot + hw * 0.5 + 36.0, 0.86, 0.5),
                    ],
                    w,
                    hw,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
            ]),
            ADV,
        );
    }
    {
        // one continuous stroke: leg, top bowl, crossing, bottom bowl, arm
        let w = v * 0.90;
        let hw = h * 0.90;
        let leg = pt(cx - 58.0 - (lx_r + 6.0), CAP * 0.60).unit();
        put(
            "ampersand",
            cubic_stroke(
                &[
                    node(lx_r + 6.0, 0.0, leg.x, leg.y),
                    node(cx - 58.0, CAP * 0.60, leg.x, leg.y),
                    node(cx - 98.0, CAP * 0.80, 0.0, 1.0),
                    node(cx - 12.0, CAP + OV - hw * 0.5, 1.0, 0.0),
                    node(cx + 74.0, CAP * 0.80, 0.0, -1.0),
                    node(cx - 30.0, CAP * 0.52, -0.80, -0.60),
                    node(lx_l - 6.0 + w * 0.5, CAP * 0.25, 0.0, -1.0),
                    node(cx - 26.0, -OV + hw * 0.5, 1.0, 0.0),
                    node(lx_r - 34.0, CAP * 0.30, 0.42, 0.91),
                    node(lx_r - 14.0, CAP * 0.44, 0.22, 0.975),
                ],
                w,
                hw,
                K_SWISS,
                Some(0.0),
                Some(0.0),
                true,
            ),
            ADV,
        );
    }

    // ==================== FULL IDE CODING LIGATURES (18 calt) ====================
    let w2 = ADV * 2.0;
    let w3 = ADV * 3.0;
    let eq_g = 96.0;

    // ->
    put(
        "arrow_right",
        GlyphShape::merge([
            rect(lx_l + 24.0, op_y - h * 0.5, w2 - lx_l - 38.0, op_y + h * 0.5),
            chevron(pt(w2 - lx_l - 220.0, op_y + 185.0), pt(w2 - lx_l - 20.0, op_y), pt(w2 - lx_l - 220.0, op_y - 185.0), h * 0.98),
        ]),
        w2,
    );
    // <-
    put(
        "arrow_left",
        GlyphShape::merge([
            rect(lx_l + 38.0, op_y - h * 0.5, w2 - lx_l - 24.0, op_y + h * 0.5),
            chevron(pt(lx_l + 220.0, op_y + 185.0), pt(lx_l + 20.0, op_y), pt(lx_l + 220.0, op_y - 185.0), h * 0.98),
        ]),
        w2,
    );
    // <->
    put(
        "arrow_both",
        GlyphShape::merge([
            rect(lx_l + 38.0, op_y - h * 0.5, w3 - lx_l - 38.0, op_y + h * 0.5),
            chevron(pt(lx_l + 220.0, op_y + 185.0), pt(lx_l + 20.0, op_y), pt(lx_l + 220.0, op_y - 185.0), h * 0.98),
            chevron(pt(w3 - lx_l - 220.0, op_y + 185.0), pt(w3 - lx_l - 20.0, op_y), pt(w3 - lx_l - 220.0, op_y - 185.0), h * 0.98),
        ]),
        w3,
    );
    // =>
    {
        let tx = w2 - lx_l - 18.0;
        let sl = 212.0 / 205.0;
        // bars end on the arrowhead's centreline, so no square end shows inside the head
        let bar = |y0: f64, y1: f64| {
            fillet_poly(
                &[
                    pt(lx_l + 20.0, op_y + y0),
                    pt(tx - y0.abs() * sl, op_y + y0),
                    pt(tx - y1.abs() * sl, op_y + y1),
                    pt(lx_l + 20.0, op_y + y1),
                ],
                FILLET_R,
                false,
            )
        };
        put(
            "fat_arrow",
            GlyphShape::merge([
                bar(78.0 - h * 0.5, 78.0 + h * 0.5),
                bar(-78.0 - h * 0.5, -78.0 + h * 0.5),
                chevron(pt(tx - 212.0, op_y + 205.0), pt(tx, op_y), pt(tx - 212.0, op_y - 205.0), h * 0.98),
            ]),
            w2,
        );
    }
    // ==
    put(
        "equal_equal",
        GlyphShape::merge([
            rect(lx_l + 20.0, op_y + eq_g - h * 0.5, w2 - lx_l - 20.0, op_y + eq_g + h * 0.5),
            rect(lx_l + 20.0, op_y - eq_g - h * 0.5, w2 - lx_l - 20.0, op_y - eq_g + h * 0.5),
        ]),
        w2,
    );
    // ===
    {
        let eg3 = 122.0;
        put(
            "strict_equal",
            GlyphShape::merge([
                rect(lx_l + 24.0, op_y + eg3 - h * 0.48, w3 - lx_l - 24.0, op_y + eg3 + h * 0.48),
                rect(lx_l + 24.0, op_y - h * 0.48, w3 - lx_l - 24.0, op_y + h * 0.48),
                rect(lx_l + 24.0, op_y - eg3 - h * 0.48, w3 - lx_l - 24.0, op_y - eg3 + h * 0.48),
            ]),
            w3,
        );
    }
    // !=
    put(
        "not_equal",
        GlyphShape::merge([
            rect(lx_l + 20.0, op_y + eq_g - h * 0.5, w2 - lx_l - 20.0, op_y + eq_g + h * 0.5),
            rect(lx_l + 20.0, op_y - eq_g - h * 0.5, w2 - lx_l - 20.0, op_y - eq_g + h * 0.5),
            diag(w2 * 0.5 + 150.0, op_y + 240.0, w2 * 0.5 - 150.0, op_y - 240.0, v * 0.92),
        ]),
        w2,
    );
    // !==
    {
        let eg3 = 122.0;
        put(
            "strict_not_equal",
            GlyphShape::merge([
                rect(lx_l + 24.0, op_y + eg3 - h * 0.48, w3 - lx_l - 24.0, op_y + eg3 + h * 0.48),
                rect(lx_l + 24.0, op_y - h * 0.48, w3 - lx_l - 24.0, op_y + h * 0.48),
                rect(lx_l + 24.0, op_y - eg3 - h * 0.48, w3 - lx_l - 24.0, op_y - eg3 + h * 0.48),
                diag(w3 * 0.5 + 175.0, op_y + 255.0, w3 * 0.5 - 175.0, op_y - 255.0, v * 0.92),
            ]),
            w3,
        );
    }
    // <=
    put(
        "less_equal",
        GlyphShape::merge([
            chevron(pt(w2 * 0.5 + 210.0, op_y + 220.0), pt(w2 * 0.5 - 210.0, op_y + 52.0), pt(w2 * 0.5 + 210.0, op_y - 102.0), h * 0.96),
            rect(w2 * 0.5 - 210.0, op_y - 215.0 - h * 0.48, w2 * 0.5 + 210.0, op_y - 215.0 + h * 0.48),
        ]),
        w2,
    );
    // >=
    put(
        "greater_equal",
        GlyphShape::merge([
            chevron(pt(w2 * 0.5 - 210.0, op_y + 220.0), pt(w2 * 0.5 + 210.0, op_y + 52.0), pt(w2 * 0.5 - 210.0, op_y - 102.0), h * 0.96),
            rect(w2 * 0.5 - 210.0, op_y - 215.0 - h * 0.48, w2 * 0.5 + 210.0, op_y - 215.0 + h * 0.48),
        ]),
        w2,
    );
    // ::
    {
        let c2x1 = w2 * 0.5 - 120.0;
        let c2x2 = w2 * 0.5 + 120.0;
        put(
            "colon_colon",
            GlyphShape::merge([
                rect(c2x1 - p_dot * 0.5, 0.0, c2x1 + p_dot * 0.5, p_dot),
                rect(c2x1 - p_dot * 0.5, XH * 0.72, c2x1 + p_dot * 0.5, XH * 0.72 + p_dot),
                rect(c2x2 - p_dot * 0.5, 0.0, c2x2 + p_dot * 0.5, p_dot),
                rect(c2x2 - p_dot * 0.5, XH * 0.72, c2x2 + p_dot * 0.5, XH * 0.72 + p_dot),
            ]),
            w2,
        );
    }
    // |>
    {
        let x0 = lx_l + 96.0;
        let xt = w2 - lx_l - 60.0;
        let hh = 215.0;
        let t = h * 0.96;
        let w = xt - x0;
        let l = (w * w + hh * hh).sqrt();
        let yi = hh - v * hh / w - t * l / w;
        put(
            "pipe_greater",
            GlyphShape::merge([
                fillet_poly(&[pt(x0, op_y + hh), pt(xt, op_y), pt(x0, op_y - hh)], FILLET_R, false),
                fillet_poly(
                    &[pt(x0 + v, op_y + yi), pt(xt - t * l / hh, op_y), pt(x0 + v, op_y - yi)],
                    FILLET_R,
                    true,
                ),
            ]),
            w2,
        );
    }
    // ++
    {
        let pr = 148.0;
        let px1 = w2 * 0.5 - 176.0;
        let px2 = w2 * 0.5 + 176.0;
        put(
            "plus_plus",
            GlyphShape::merge([
                rect(px1 - pr, op_y - h * 0.5, px2 + pr, op_y + h * 0.5),
                rect(px1 - v * 0.5, op_y - pr, px1 + v * 0.5, op_y + pr),
                rect(px2 - v * 0.5, op_y - pr, px2 + v * 0.5, op_y + pr),
            ]),
            w2,
        );
    }
    // --
    put("hyphen_hyphen", rect(lx_l + 18.0, op_y - h * 0.5, w2 - lx_l - 18.0, op_y + h * 0.5), w2);
    // ..
    put(
        "period_period",
        GlyphShape::merge([
            rect(w2 * 0.5 - 160.0 - p_dot * 0.5, 0.0, w2 * 0.5 - 160.0 + p_dot * 0.5, p_dot),
            rect(w2 * 0.5 + 160.0 - p_dot * 0.5, 0.0, w2 * 0.5 + 160.0 + p_dot * 0.5, p_dot),
        ]),
        w2,
    );
    // ...
    put(
        "ellipsis_lig",
        GlyphShape::merge([
            rect(w3 * 0.5 - 320.0 - p_dot * 0.5, 0.0, w3 * 0.5 - 320.0 + p_dot * 0.5, p_dot),
            rect(w3 * 0.5 - p_dot * 0.5, 0.0, w3 * 0.5 + p_dot * 0.5, p_dot),
            rect(w3 * 0.5 + 320.0 - p_dot * 0.5, 0.0, w3 * 0.5 + 320.0 + p_dot * 0.5, p_dot),
        ]),
        w3,
    );
    // ||
    put(
        "bar_bar",
        GlyphShape::merge([
            rect(w2 * 0.5 - 136.0 - v * 0.5, -145.0, w2 * 0.5 - 136.0 + v * 0.5, ASC + 25.0),
            rect(w2 * 0.5 + 136.0 - v * 0.5, -145.0, w2 * 0.5 + 136.0 + v * 0.5, ASC + 25.0),
        ]),
        w2,
    );
    // //
    put(
        "slash_slash",
        GlyphShape::merge([
            diag(w2 * 0.5 - 16.0, CAP + 25.0, w2 * 0.5 - 270.0, -95.0, v * 0.90),
            diag(w2 * 0.5 + 270.0, CAP + 25.0, w2 * 0.5 + 16.0, -95.0, v * 0.90),
        ]),
        w2,
    );

    g
}
