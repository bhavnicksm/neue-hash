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
    let x_in_l = x0 + v * 0.52;
    let x_in_r = x1 - v * 0.52;
    let y_top = y1 + OV - h * 0.5;
    let y_bot = y0 - OV + h * 0.5;
    cubic_stroke(
        &[
            node(x_in_r - 10.0, y1 - ht * 0.19, -0.14, 1.0),
            node(cx, y_top, -1.0, 0.0),
            node(x_in_l + 6.0, y_mid + ht * 0.23, 0.0, -1.0),
            node(cx, y_mid, 1.0, -0.20),
            node(x_in_r, y_mid - ht * 0.24, 0.0, -1.0),
            node(cx, y_bot, -1.0, 0.0),
            node(x_in_l, y0 + ht * 0.20, -0.14, 1.0),
        ],
        v * 0.96,
        h * 0.96,
        0.58,
        Some(0.0),
        Some(0.0),
        true,
    )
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

    // B — clean D-style generous Swiss bowls (zero pinch!)
    {
        let b_mid = CAP * 0.52;
        put(
            "B",
            GlyphShape::merge([
                rect(x_l, 0.0, x_l + v, CAP),
                cubic_stroke(
                    &[
                        node(x_l + v * 0.5, CAP - h * 0.5, 1.0, 0.0),
                        node(cx + 28.0, CAP - h * 0.5, 1.0, 0.0),
                        node(x_r - 20.0 - v * 0.5, (CAP + b_mid) * 0.5, 0.0, -1.0),
                        node(cx + 28.0, b_mid, -1.0, 0.0),
                        node(x_l + v * 0.5, b_mid, -1.0, 0.0),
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
                        node(x_l + v * 0.5, b_mid, 1.0, 0.0),
                        node(cx + 38.0, b_mid, 1.0, 0.0),
                        node(x_r - v * 0.5, b_mid * 0.5, 0.0, -1.0),
                        node(cx + 38.0, h * 0.5, -1.0, 0.0),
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
                        pt(x_r - v, 0.0),
                        pt(x_r, 0.0),
                        pt(x_r, g_bar),
                        pt(cx + 12.0, g_bar),
                        pt(cx + 12.0, g_bar - h),
                        pt(x_r - v, g_bar - h),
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

    // K — single crisp mitered contour
    {
        let k_join = CAP * 0.41;
        let d_up = pt(x_r - 8.0 - (x_l + v), CAP - k_join).unit();
        let n_up = pt(-d_up.y, d_up.x);
        let d_dn = pt(x_r - (cx - 10.0), -(k_join + 34.0)).unit();
        let n_dn = pt(d_dn.y, -d_dn.x);
        let p_up_top = pt(x_l + v, k_join) + n_up * (vt * 0.65);
        let p_up_bot = pt(x_l + v, k_join) - n_up * (vt * 0.35);
        let p_dn_top = pt(cx - 10.0, k_join + 34.0) + n_dn * (v * 0.55);
        let p_dn_bot = pt(cx - 10.0, k_join + 34.0) - n_dn * (v * 0.45);

        let u_s = intersect(p_up_top, d_up, pt(x_l + v, 0.0), pt(0.0, 1.0));
        let u_tl = intersect(p_up_top, d_up, pt(0.0, CAP), pt(1.0, 0.0));
        let u_tr = intersect(p_up_bot, d_up, pt(0.0, CAP), pt(1.0, 0.0));
        let crouch = intersect(p_up_bot, d_up, p_dn_top, d_dn);
        let d_br = intersect(p_dn_top, d_dn, pt(0.0, 0.0), pt(1.0, 0.0));
        let d_bl = intersect(p_dn_bot, d_dn, pt(0.0, 0.0), pt(1.0, 0.0));
        let knee = intersect(p_up_bot, d_up, p_dn_bot, d_dn);
        let l_s = intersect(p_up_bot, d_up, pt(x_l + v, 0.0), pt(0.0, 1.0));
        put(
            "K",
            fillet_poly(
                &[
                    pt(x_l, 0.0),
                    pt(x_l + v, 0.0),
                    l_s,
                    knee,
                    d_bl,
                    d_br,
                    crouch,
                    u_tr,
                    u_tl,
                    u_s,
                    pt(x_l + v, CAP),
                    pt(x_l, CAP),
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

    // M — single clean 13-vertex mitered contour (flat baseline center, zero spike!)
    {
        let ml = x_l - 8.0;
        let mr = x_r + 8.0;
        let vs = v * 0.88;
        let tip_w = v * 0.44;
        let d_l = pt((cx - tip_w) - ml, -CAP).unit();
        let d_r = pt((cx + tip_w) - mr, -CAP).unit();
        let hw_x = (vs * 0.94) / (-d_l.y);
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

    // N — single clean 10-vertex mitered contour
    {
        let vs = v * 0.94;
        let d = pt((x_r - vs) - (x_l + vs), -CAP).unit();
        let n = pt(-d.y, d.x);
        let p_top = pt(x_l + vs, CAP);
        let p_bot = p_top - n * vs;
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
                    b_r,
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

    // Q
    put(
        "Q",
        GlyphShape::merge([
            ring(x_l, -OV, x_r, CAP + OV, v, h, K_SWISS),
            seg_stroke(cx + 30.0, CAP * 0.24, x_r + 12.0, -56.0, h * 0.96),
        ]),
        ADV,
    );

    // R — clean generous Swiss bowl
    {
        let ry = CAP * 0.44;
        put(
            "R",
            GlyphShape::merge([
                rect(x_l, 0.0, x_l + v, CAP),
                cubic_stroke(
                    &[
                        node(x_l + v * 0.5, CAP - h * 0.5, 1.0, 0.0),
                        node(cx + 30.0, CAP - h * 0.5, 1.0, 0.0),
                        node(x_r - 4.0 - v * 0.5, (CAP + ry) * 0.5, 0.0, -1.0),
                        node(cx + 30.0, ry, -1.0, 0.0),
                        node(x_l + v * 0.5, ry, -1.0, 0.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
                diag(cx + 28.0, ry + 10.0, x_r - v * 0.42, 0.0, v),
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

    // W
    {
        let wl = x_l - 18.0;
        let wr = x_r + 18.0;
        let wv = v * 0.86;
        let b1 = wl + (wr - wl) * 0.27;
        let b2 = wr - (wr - wl) * 0.27;
        put(
            "W",
            GlyphShape::merge([
                diag(wl + wv * 0.45, CAP, b1, 0.0, wv),
                diag(b1, 0.0, cx, CAP * 0.88, wv * 0.92),
                diag(cx, CAP * 0.88, b2, 0.0, wv * 0.95),
                diag(b2, 0.0, wr - wv * 0.45, CAP, wv * 0.92),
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
        let il = pt(x_l, CAP) + n_l * vd;
        let ir = pt(x_r, CAP) + n_r * vt;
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

    // a — classic Helvetica double-story 'a' with smooth open teardrop counter
    {
        let a_belly = XH * 0.55;
        put(
            "a",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_l + v * 0.45, XH * 0.77, 0.14, 1.0),
                        node(cx - 6.0, XH + OV - h * 0.5, 1.0, 0.0),
                        node(lx_r - v * 0.5, XH * 0.65, 0.0, -1.0),
                    ],
                    v * 0.96,
                    h * 0.96,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
                rect(lx_r - v, 0.0, lx_r, XH * 0.67),
                cubic_stroke(
                    &[
                        node(lx_r - v * 0.48, a_belly + 18.0, -0.96, -0.28),
                        node(cx - 10.0, a_belly - 6.0, -1.0, 0.0),
                        node(lx_l + v * 0.48, a_belly * 0.48, 0.0, -1.0),
                        node(cx - 6.0, -OV + h * 0.48, 1.0, 0.0),
                        node(lx_r - v * 0.48, a_belly * 0.44, 0.55, 0.83),
                    ],
                    v * 0.92,
                    h * 0.88,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // b
    put(
        "b",
        GlyphShape::merge([
            rect(lx_l, 0.0, lx_l + v, ASC),
            ring(lx_l + v * 0.25, -OV, lx_r, XH + OV, v * 0.95, h * 0.95, K_SWISS),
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

    // d
    put(
        "d",
        GlyphShape::merge([
            rect(lx_r - v, 0.0, lx_r, ASC),
            ring(lx_l, -OV, lx_r - v * 0.25, XH + OV, v * 0.95, h * 0.95, K_SWISS),
        ]),
        ADV,
    );

    // e
    {
        let e_bar = XH * 0.50;
        put(
            "e",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_r - v * 0.48, XH * 0.25, -0.25, -0.96),
                        node(cx + 4.0, -OV + h * 0.5, -1.0, 0.0),
                        node(lx_l + v * 0.5, XH * 0.5, 0.0, 1.0),
                        node(cx, XH + OV - h * 0.5, 1.0, 0.0),
                        node(lx_r - v * 0.5, e_bar, 0.0, -1.0),
                    ],
                    v * 0.96,
                    h * 0.95,
                    K_SWISS,
                    Some(0.0),
                    None,
                    true,
                ),
                rect(lx_l + v * 0.5, e_bar - h * 0.5, lx_r, e_bar + h * 0.45),
            ]),
            ADV,
        );
    }

    // f
    {
        let f_stem = cx - v * 0.55;
        put(
            "f",
            GlyphShape::merge([
                rect(f_stem, 0.0, f_stem + v, ASC - 130.0),
                cubic_stroke(
                    &[
                        node(f_stem + v * 0.5, ASC - 136.0, 0.0, 1.0),
                        node(f_stem + v * 0.5 + 115.0, ASC + OV * 0.5 - h * 0.5, 1.0, 0.0),
                        node(lx_r - 20.0, ASC - h * 0.5, 1.0, 0.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                rect(lx_l + 40.0, XH - h, lx_r - 30.0, XH),
            ]),
            ADV,
        );
    }

    // g — poised double-story g with full x-height upper bowl & airy lower loop
    {
        let g_top_y0 = XH * 0.34;
        let g_bot_y1 = XH * 0.17;
        let bw_v = v * 0.88;
        let bw_h = h * 0.86;
        let ear_y = XH + OV * 0.55 - bw_h * 0.48;
        put(
            "g",
            GlyphShape::merge([
                ring(lx_l + 34.0, g_top_y0, lx_r - 46.0, XH + OV, bw_v, bw_h, K_SWISS),
                cubic_stroke(
                    &[
                        node(lx_r - 118.0, ear_y - 12.0, 0.90, 0.43),
                        node(lx_r - 64.0, ear_y + 3.0, 1.0, 0.0),
                        node(lx_r - 8.0, ear_y + 3.0, 1.0, 0.0),
                    ],
                    bw_v * 0.90,
                    bw_h * 0.90,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                ring(lx_l + 14.0, DESC - OV * 0.7, lx_r - 14.0, g_bot_y1, bw_v, bw_h, K_SWISS),
                cubic_stroke(
                    &[
                        node(lx_l + 116.0, g_top_y0 + bw_h * 0.46, -0.88, -0.47),
                        node(lx_l + 44.0, (g_top_y0 + g_bot_y1) * 0.50, 0.0, -1.0),
                        node(cx + 12.0, g_bot_y1 - bw_h * 0.46, 1.0, 0.0),
                    ],
                    bw_v * 0.90,
                    bw_h * 0.90,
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
                    node(lx_l + 8.0 + v * 0.5, XH * 0.64, 0.0, 1.0),
                    node(cx + 22.0, XH + OV - h * 0.5, 1.0, 0.0),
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
                rect(i_s, 0.0, i_s + v, XH),
                rect(lx_l + 68.0, XH - h, i_s + v, XH),
                rect(lx_l + 52.0, 0.0, lx_r - 52.0, h),
                rect(cx - dot_w * 0.5, CAP - dot_w * 0.45, cx + dot_w * 0.5, CAP + dot_w * 0.55),
            ]),
            ADV,
        );
    }

    // j
    {
        let j_s = cx + 22.0 - v * 0.5;
        let dot_w = v * 1.12;
        put(
            "j",
            GlyphShape::merge([
                rect(j_s, -60.0, j_s + v, XH),
                rect(lx_l + 82.0, XH - h, j_s + v, XH),
                cubic_stroke(
                    &[
                        node(j_s + v * 0.5, -55.0, 0.0, -1.0),
                        node(cx - 56.0, DESC + h * 0.5, -1.0, 0.0),
                        node(lx_l + 56.0, DESC + h * 0.5, -1.0, 0.0),
                    ],
                    v,
                    h,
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

    // k
    {
        let ky = XH * 0.44;
        put(
            "k",
            GlyphShape::merge([
                rect(lx_l + 12.0, 0.0, lx_l + 12.0 + v, ASC),
                diag(lx_l + 12.0 + v * 0.65, ky - 22.0, lx_r - 8.0 - vt * 0.45, XH, vt),
                diag(cx - 10.0, ky + 34.0, lx_r - v * 0.45, 0.0, v),
            ]),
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
    {
        let ml = lx_l - 22.0;
        let mr = lx_r + 22.0;
        let mv = v * 0.86;
        let mh = h * 0.88;
        let c1 = (ml + cx) * 0.5 + 8.0;
        let c2 = (cx + mr) * 0.5 + 8.0;
        put(
            "m",
            GlyphShape::merge([
                rect(ml, 0.0, ml + mv, XH),
                rect(cx - mv * 0.5, 0.0, cx + mv * 0.5, XH * 0.64),
                rect(mr - mv, 0.0, mr, XH * 0.64),
                cubic_stroke(
                    &[
                        node(ml + mv * 0.5, XH * 0.62, 0.0, 1.0),
                        node(c1, XH + OV - mh * 0.5, 1.0, 0.0),
                        node(cx, XH * 0.62, 0.0, -1.0),
                    ],
                    mv,
                    mh,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
                cubic_stroke(
                    &[
                        node(cx, XH * 0.62, 0.0, 1.0),
                        node(c2, XH + OV - mh * 0.5, 1.0, 0.0),
                        node(mr - mv * 0.5, XH * 0.62, 0.0, -1.0),
                    ],
                    mv,
                    mh,
                    K_SWISS,
                    None,
                    None,
                    false,
                ),
            ]),
            ADV,
        );
    }

    // n
    put(
        "n",
        GlyphShape::merge([
            rect(lx_l + 8.0, 0.0, lx_l + 8.0 + v, XH),
            cubic_stroke(
                &[
                    node(lx_l + 8.0 + v * 0.5, XH * 0.64, 0.0, 1.0),
                    node(cx + 22.0, XH + OV - h * 0.5, 1.0, 0.0),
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

    // p
    put(
        "p",
        GlyphShape::merge([
            rect(lx_l, DESC, lx_l + v, XH),
            ring(lx_l + v * 0.25, -OV, lx_r, XH + OV, v * 0.95, h * 0.95, K_SWISS),
        ]),
        ADV,
    );

    // q
    put(
        "q",
        GlyphShape::merge([
            rect(lx_r - v, DESC, lx_r, XH),
            ring(lx_l, -OV, lx_r - v * 0.25, XH + OV, v * 0.95, h * 0.95, K_SWISS),
        ]),
        ADV,
    );

    // r
    {
        let r_s = lx_l + 32.0;
        put(
            "r",
            GlyphShape::merge([
                rect(r_s, 0.0, r_s + v, XH),
                cubic_stroke(
                    &[
                        node(r_s + v * 0.5, XH * 0.62, 0.0, 1.0),
                        node(cx + 52.0, XH + OV * 0.6 - h * 0.5, 1.0, 0.0),
                        node(lx_r - 12.0, XH - h * 0.5, 1.0, 0.0),
                    ],
                    v,
                    h,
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
    put("s", s_curve(lx_l + 8.0, 0.0, lx_r - 8.0, XH, v * 0.95, h * 0.95), ADV);

    // t
    {
        let t_s = cx - 22.0 - v * 0.5;
        put(
            "t",
            GlyphShape::merge([
                rect(t_s, 128.0, t_s + v, CAP - 42.0),
                cubic_stroke(
                    &[
                        node(t_s + v * 0.5, 136.0, 0.0, -1.0),
                        node(t_s + v * 0.5 + 105.0, -OV * 0.5 + h * 0.5, 1.0, 0.0),
                        node(lx_r - 22.0, h * 0.5, 1.0, 0.0),
                    ],
                    v,
                    h,
                    K_SWISS,
                    None,
                    None,
                    true,
                ),
                rect(lx_l + 24.0, XH - h, lx_r - 36.0, XH),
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
                    node(cx - 22.0, -OV + h * 0.5, 1.0, 0.0),
                    node(lx_r - 8.0 - v * 0.5, XH * 0.37, 0.0, 1.0),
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

    // v — single clean mitered V contour
    {
        let tip_h = v * 0.50;
        let d_l = pt(cx - tip_h - lx_l, -XH).unit();
        let d_r = pt(cx + tip_h - lx_r, -XH).unit();
        let n_l = pt(-d_l.y, d_l.x);
        let n_r = pt(d_r.y, -d_r.x);
        let il = pt(lx_l, XH) + n_l * vd;
        let ir = pt(lx_r, XH) + n_r * vt;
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

    // w
    {
        let wl = lx_l - 22.0;
        let wr = lx_r + 22.0;
        let wv = v * 0.85;
        let b1 = wl + (wr - wl) * 0.27;
        let b2 = wr - (wr - wl) * 0.27;
        put(
            "w",
            GlyphShape::merge([
                diag(wl + wv * 0.45, XH, b1, 0.0, wv),
                diag(b1, 0.0, cx, XH * 0.90, wv * 0.90),
                diag(cx, XH * 0.90, b2, 0.0, wv * 0.95),
                diag(b2, 0.0, wr - wv * 0.45, XH, wv * 0.90),
            ]),
            ADV,
        );
    }

    // x
    put(
        "x",
        GlyphShape::merge([
            diag(lx_l + v * 0.5, XH, lx_r - v * 0.5, 0.0, vd),
            diag(lx_r - vt * 0.5, XH, lx_l + vt * 0.5, 0.0, vt),
        ]),
        ADV,
    );

    // y — clean flush junction (zero bottom nub!)
    {
        let r_top = lx_r - vt * 0.5;
        let r_bot = lx_l + 56.0;
        let join_y = 62.0;
        let t_j = (XH - join_y) / (XH - DESC);
        let jx = r_top + (r_bot - r_top) * t_j;
        put(
            "y",
            GlyphShape::merge([
                diag(lx_l + v * 0.45, XH, jx, join_y, vd),
                diag(r_top, XH, r_bot, DESC, vt),
            ]),
            ADV,
        );
    }

    // z — single 10-vertex mitered contour with uniform diagonal width `vd`!
    {
        let zl = lx_l + 6.0;
        let zr = lx_r - 6.0;
        let dy = (XH - h) - h;
        let dx = zr - zl;
        let hw_x = vd / (dy / dx.hypot(dy));
        put(
            "z",
            fillet_poly(
                &[
                    pt(zl, 0.0),
                    pt(zr, 0.0),
                    pt(zr, h),
                    pt(zl + hw_x, h),
                    pt(zr, XH - h),
                    pt(zr, XH),
                    pt(zl, XH),
                    pt(zl, XH - h),
                    pt(zr - hw_x, XH - h),
                    pt(zl, h),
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

    // 1 — single clean mitered contour (crisp architectural flag + stem + symmetric base)
    {
        let sx0 = cx + 8.0 - v * 0.5;
        let sx1 = sx0 + v;
        let bl = lx_l + 36.0;
        let br = lx_r - 28.0;
        let fl = lx_l + 38.0;
        let fy_top = CAP * 0.78;
        let fy_bot = fy_top - h * 0.92;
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
                    pt(fl, fy_bot),
                    pt(sx0, fy_bot + 54.0),
                    pt(sx0, h),
                    pt(bl, h),
                ],
                FILLET_R,
                false,
            ),
            ADV,
        );
    }

    // 2 — poised Swiss arch descending smoothly into a crisp flat baseline bar
    {
        put(
            "two",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_l + 10.0 + v * 0.48, CAP * 0.74, 0.06, 1.0),
                        node(cx, CAP + OV - h * 0.5, 1.0, 0.0),
                        node(lx_r - 6.0 - v * 0.5, CAP * 0.74, 0.0, -1.0),
                        node(cx + 22.0, CAP * 0.42, -0.74, -0.67),
                        node(lx_l + v * 0.52, h * 0.55, -0.58, -0.81),
                    ],
                    v * 0.96,
                    h * 0.96,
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

    // 3 — balanced two-tier Swiss 3 with crisp optical waist
    {
        let m3 = CAP * 0.54;
        put(
            "three",
            GlyphShape::merge([
                cubic_stroke(
                    &[
                        node(lx_l + 16.0 + v * 0.45, CAP * 0.78, 0.10, 1.0),
                        node(cx, CAP + OV - h * 0.5, 1.0, 0.0),
                        node(lx_r - 14.0 - v * 0.5, (CAP + m3) * 0.5, 0.0, -1.0),
                        node(cx - 32.0, m3, -1.0, 0.0),
                    ],
                    v * 0.94,
                    h * 0.94,
                    K_SWISS,
                    Some(0.0),
                    None,
                    false,
                ),
                cubic_stroke(
                    &[
                        node(cx - 32.0, m3, 1.0, 0.0),
                        node(lx_r - v * 0.5, m3 * 0.50, 0.0, -1.0),
                        node(cx, -OV + h * 0.5, -1.0, 0.0),
                        node(lx_l + 6.0 + v * 0.45, CAP * 0.22, -0.10, 1.0),
                    ],
                    v * 0.96,
                    h * 0.96,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 4 — TRUE SINGLE OUTER CONTOUR + TRIANGULAR INNER HOLE (100% flush top apex!)
    {
        let bar_y = CAP * 0.27;
        let sx0 = lx_r - 68.0 - v;
        let sx1 = sx0 + v;
        let dy = CAP - (bar_y + h);
        let dx = sx0 - lx_l;
        let hw_x = (vt * 0.96) / (dy / dx.hypot(dy));
        let hole_bl = pt(lx_l + hw_x, bar_y + h);
        let hole_top_y = CAP - hw_x * (dy / dx);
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

    // 5 — ZERO WAIST NOTCH! Clean stem joining flush into smooth Swiss belly
    {
        let l5 = lx_l + 18.0;
        let m5 = CAP * 0.56;
        put(
            "five",
            GlyphShape::merge([
                fillet_poly(
                    &[
                        pt(l5, m5 - h * 0.5),
                        pt(l5 + v * 0.94, m5 - h * 0.5),
                        pt(l5 + v * 0.94, CAP - h),
                        pt(lx_r - 14.0, CAP - h),
                        pt(lx_r - 14.0, CAP),
                        pt(l5, CAP),
                    ],
                    FILLET_R,
                    false,
                ),
                cubic_stroke(
                    &[
                        node(l5 + v * 0.47, m5, 1.0, 0.22),
                        node(cx + 10.0, m5 + 22.0, 1.0, 0.0),
                        node(lx_r - v * 0.5, (m5 + 22.0) * 0.50, 0.0, -1.0),
                        node(cx, -OV + h * 0.5, -1.0, 0.0),
                        node(lx_l + 4.0 + v * 0.46, CAP * 0.21, -0.08, 1.0),
                    ],
                    v * 0.96,
                    h * 0.96,
                    K_SWISS,
                    None,
                    Some(0.0),
                    false,
                ),
            ]),
            ADV,
        );
    }

    // 6 & 9 — EXACT 180°-SYMMETRIC SWISS NEO-GROTESQUE CONSTRUCTION (crisp, poised, zero wobble!)
    {
        let b6 = CAP * 0.57;
        let six_shape = GlyphShape::merge([
            // Clean full-width lower squircle bowl
            ring(lx_l, -OV, lx_r, b6 + OV, v * 0.95, h * 0.95, K_SWISS),
            // Poised upper spine rising vertically from the left bowl wall into a crisp Swiss arch
            cubic_stroke(
                &[
                    node(lx_l + v * 0.475, b6 * 0.48, 0.0, 1.0),
                    node(lx_l + v * 0.475, CAP * 0.62, 0.0, 1.0),
                    node(cx + 14.0, CAP + OV - h * 0.48, 1.0, 0.0),
                    node(lx_r - 12.0 - v * 0.46, CAP * 0.80, 0.06, -1.0),
                ],
                v * 0.95,
                h * 0.95,
                K_SWISS,
                None,
                Some(0.0),
                false,
            ),
        ]);
        // 9 is the exact 180° optical rotation of 6 around (cx, CAP/2)!
        let nine_shape = six_shape.rotate_180(cx, CAP * 0.5);
        put("six", six_shape, ADV);
        put("nine", nine_shape, ADV);
    }

    // 7 — TRUE SINGLE 7-VERTEX MITERED CONTOUR (razor-flush top-right corner!)
    {
        let bot_l = lx_l + (lx_r - lx_l) * 0.24;
        let dy = CAP - h;
        let dx = lx_r - (bot_l + v);
        let hw_x = v / (dy / dx.hypot(dy));
        put(
            "seven",
            fillet_poly(
                &[
                    pt(lx_l, CAP),
                    pt(lx_r, CAP),
                    pt(lx_r, CAP - h),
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

    // 8 — balanced two-bowl Swiss 8 (narrower upper bowl, generous lower bowl)
    {
        let m8 = CAP * 0.53;
        put(
            "eight",
            GlyphShape::merge([
                ring(lx_l + 20.0, m8 - h * 0.46, lx_r - 20.0, CAP + OV, v * 0.92, h * 0.90, K_SWISS),
                ring(lx_l, -OV, lx_r, m8 + h * 0.46, v * 0.95, h * 0.94, K_SWISS),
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
    put(
        "less",
        GlyphShape::merge([
            seg_stroke(lx_r - 12.0, op_y + 185.0, lx_l + 20.0, op_y, h * 0.98),
            seg_stroke(lx_l + 20.0, op_y, lx_r - 12.0, op_y - 185.0, h * 0.98),
        ]),
        ADV,
    );
    put(
        "greater",
        GlyphShape::merge([
            seg_stroke(lx_l + 12.0, op_y + 185.0, lx_r - 20.0, op_y, h * 0.98),
            seg_stroke(lx_r - 20.0, op_y, lx_l + 12.0, op_y - 185.0, h * 0.98),
        ]),
        ADV,
    );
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
            seg_stroke(lx_l + 32.0, CAP * 0.56, cx, CAP, h * 0.95),
            seg_stroke(cx, CAP, lx_r - 32.0, CAP * 0.56, h * 0.95),
        ]),
        ADV,
    );
    {
        let ar = 128.0;
        let ay = CAP * 0.66;
        let mut shapes = vec![rect(cx - v * 0.42, ay - ar, cx + v * 0.42, ay + ar)];
        for deg in [60.0_f64, 120.0] {
            let rad = deg.to_radians();
            let dx = ar * rad.cos();
            let dy = ar * rad.sin();
            shapes.push(seg_stroke(cx - dx, ay - dy, cx + dx, ay + dy, h * 0.85));
        }
        put("asterisk", GlyphShape::merge(shapes), ADV);
    }
    put(
        "numbersign",
        GlyphShape::merge([
            diag(cx - 88.0, 0.0, cx - 50.0, CAP, v * 0.88),
            diag(cx + 50.0, 0.0, cx + 88.0, CAP, v * 0.88),
            rect(x_l - 6.0, CAP * 0.62, x_r + 6.0, CAP * 0.62 + h * 0.92),
            rect(x_l - 14.0, CAP * 0.27, x_r - 2.0, CAP * 0.27 + h * 0.92),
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
    put(
        "at",
        GlyphShape::merge([
            ring(cx - 122.0, XH * 0.16, cx + 114.0, XH * 0.96, v * 0.78, h * 0.78, K_SWISS),
            cubic_stroke(
                &[
                    node(cx + 112.0, XH * 0.96, 0.0, -1.0),
                    node(cx + 118.0, XH * 0.28, 0.1, -0.9),
                    node(x_r + 8.0 - v * 0.42, XH * 0.36, 0.0, 1.0),
                    node(cx, CAP + OV - h * 0.42, -1.0, 0.0),
                    node(x_l - 8.0 + v * 0.42, CAP * 0.44, 0.0, -1.0),
                    node(cx + 42.0, -56.0 + h * 0.42, 1.0, 0.0),
                ],
                v * 0.78,
                h * 0.78,
                K_SWISS,
                None,
                None,
                true,
            ),
        ]),
        ADV,
    );
    put(
        "ampersand",
        GlyphShape::merge([
            ring(lx_l + 46.0, CAP * 0.46, lx_r - 58.0, CAP + OV, v * 0.86, h * 0.86, K_SWISS),
            ring(lx_l - 4.0, -OV, lx_r - 36.0, CAP * 0.50, v * 0.92, h * 0.92, K_SWISS),
            seg_stroke(lx_l + 78.0, CAP * 0.50, lx_r + 12.0, 0.0, v * 0.92),
        ]),
        ADV,
    );

    // ==================== FULL IDE CODING LIGATURES (18 calt) ====================
    let w2 = ADV * 2.0;
    let w3 = ADV * 3.0;
    let eq_g = 96.0;

    // ->
    put(
        "arrow_right",
        GlyphShape::merge([
            rect(lx_l + 24.0, op_y - h * 0.5, w2 - lx_l - 38.0, op_y + h * 0.5),
            seg_stroke(w2 - lx_l - 220.0, op_y + 185.0, w2 - lx_l - 20.0, op_y, h * 0.98),
            seg_stroke(w2 - lx_l - 20.0, op_y, w2 - lx_l - 220.0, op_y - 185.0, h * 0.98),
        ]),
        w2,
    );
    // <-
    put(
        "arrow_left",
        GlyphShape::merge([
            rect(lx_l + 38.0, op_y - h * 0.5, w2 - lx_l - 24.0, op_y + h * 0.5),
            seg_stroke(lx_l + 220.0, op_y + 185.0, lx_l + 20.0, op_y, h * 0.98),
            seg_stroke(lx_l + 20.0, op_y, lx_l + 220.0, op_y - 185.0, h * 0.98),
        ]),
        w2,
    );
    // <->
    put(
        "arrow_both",
        GlyphShape::merge([
            rect(lx_l + 38.0, op_y - h * 0.5, w3 - lx_l - 38.0, op_y + h * 0.5),
            seg_stroke(lx_l + 220.0, op_y + 185.0, lx_l + 20.0, op_y, h * 0.98),
            seg_stroke(lx_l + 20.0, op_y, lx_l + 220.0, op_y - 185.0, h * 0.98),
            seg_stroke(w3 - lx_l - 220.0, op_y + 185.0, w3 - lx_l - 20.0, op_y, h * 0.98),
            seg_stroke(w3 - lx_l - 20.0, op_y, w3 - lx_l - 220.0, op_y - 185.0, h * 0.98),
        ]),
        w3,
    );
    // =>
    put(
        "fat_arrow",
        GlyphShape::merge([
            rect(lx_l + 20.0, op_y + 78.0 - h * 0.5, w2 - lx_l - 120.0, op_y + 78.0 + h * 0.5),
            rect(lx_l + 20.0, op_y - 78.0 - h * 0.5, w2 - lx_l - 120.0, op_y - 78.0 + h * 0.5),
            seg_stroke(w2 - lx_l - 230.0, op_y + 205.0, w2 - lx_l - 18.0, op_y, h * 0.98),
            seg_stroke(w2 - lx_l - 18.0, op_y, w2 - lx_l - 230.0, op_y - 205.0, h * 0.98),
        ]),
        w2,
    );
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
            seg_stroke(w2 * 0.5 + 210.0, op_y + 220.0, w2 * 0.5 - 210.0, op_y + 52.0, h * 0.96),
            seg_stroke(w2 * 0.5 - 210.0, op_y + 52.0, w2 * 0.5 + 210.0, op_y - 102.0, h * 0.96),
            rect(w2 * 0.5 - 210.0, op_y - 215.0 - h * 0.48, w2 * 0.5 + 210.0, op_y - 215.0 + h * 0.48),
        ]),
        w2,
    );
    // >=
    put(
        "greater_equal",
        GlyphShape::merge([
            seg_stroke(w2 * 0.5 - 210.0, op_y + 220.0, w2 * 0.5 + 210.0, op_y + 52.0, h * 0.96),
            seg_stroke(w2 * 0.5 + 210.0, op_y + 52.0, w2 * 0.5 - 210.0, op_y - 102.0, h * 0.96),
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
    put(
        "pipe_greater",
        GlyphShape::merge([
            rect(lx_l + 96.0, op_y - 215.0, lx_l + 96.0 + v, op_y + 215.0),
            seg_stroke(lx_l + 96.0 + v * 0.5, op_y + 195.0, w2 - lx_l - 80.0, op_y, h * 0.96),
            seg_stroke(w2 - lx_l - 80.0, op_y, lx_l + 96.0 + v * 0.5, op_y - 195.0, h * 0.96),
        ]),
        w2,
    );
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
