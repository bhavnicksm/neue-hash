//! Pure-Rust single-contour cubic Bezier & micro-fillet geometry core for Neue Hash.
//!
//! Every glyph primitive emits deterministic contour & segment topology across
//! all variable-font masters (wght 300/400/700, ELSH 0/33/66/100) so TrueType
//! `gvar` interpolation is exact with zero point mismatches.

use std::ops::{Add, Mul, Sub};

pub const UPM: f64 = 1000.0;
/// Output grid: glyphs are designed on 1000 units and written on a 4x finer grid,
/// so integer rounding cannot bend tangents or flatten small corner radii.
pub const GRID: f64 = 4.0;
/// Cubics with a shorter chord than this (corner fillets) become one quadratic.
const FILLET_CHORD_MAX: f64 = 8.0;
pub const ADV: f64 = 560.0;
pub const CAP: f64 = 720.0;
pub const XH: f64 = 528.0;
pub const ASC: f64 = CAP;
pub const DESC: f64 = -210.0;
pub const LINE_ASC: i16 = 940;
pub const LINE_DESC: i16 = -260;
pub const OV: f64 = 10.0;
pub const K_SWISS: f64 = 0.595;
pub const FILLET_R: f64 = 3.8; // Whisper-soft ~5% micro-fillet (clean edges, zero pill look)

#[derive(Clone, Copy, Debug, Default)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    #[inline]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    #[inline]
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    #[inline]
    pub fn unit(self) -> Self {
        let l = self.len();
        if l < 1e-9 {
            Self::new(1.0, 0.0)
        } else {
            Self::new(self.x / l, self.y / l)
        }
    }
    #[inline]
    pub fn perp(self) -> Self {
        Self::new(-self.y, self.x)
    }
    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }
    #[inline]
    pub fn cross(self, o: Self) -> f64 {
        self.x * o.y - self.y * o.x
    }
    #[inline]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        Self::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
}

impl Add for Pt {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Pt {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f64> for Pt {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
}

#[inline]
pub fn pt(x: f64, y: f64) -> Pt {
    Pt::new(x, y)
}

/// Exact intersection of line (p1 + t*d1) and line (p2 + u*d2).
pub fn intersect(p1: Pt, d1: Pt, p2: Pt, d2: Pt) -> Pt {
    let den = d1.cross(d2);
    if den.abs() < 1e-6 {
        return p1.lerp(p2, 0.5);
    }
    let t = (p2 - p1).cross(d2) / den;
    p1 + d1 * t
}

#[derive(Clone, Copy, Debug)]
pub enum Seg {
    Line(Pt),
    Cubic(Pt, Pt, Pt),
}

#[derive(Clone, Debug)]
pub struct Contour {
    pub start: Pt,
    pub segs: Vec<Seg>,
    pub is_hole: bool,
}

impl Contour {
    pub fn signed_area(&self) -> f64 {
        let mut pts = vec![self.start];
        let mut cur = self.start;
        for &s in &self.segs {
            match s {
                Seg::Line(p) => {
                    pts.push(p);
                    cur = p;
                }
                Seg::Cubic(c1, c2, p3) => {
                    for k in 1..=8 {
                        let t = k as f64 / 8.0;
                        let u = 1.0 - t;
                        let q = cur * (u * u * u)
                            + c1 * (3.0 * u * u * t)
                            + c2 * (3.0 * u * t * t)
                            + p3 * (t * t * t);
                        pts.push(q);
                    }
                    cur = p3;
                }
            }
        }
        let mut area = 0.0;
        let n = pts.len();
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            area += a.x * b.y - b.x * a.y;
        }
        0.5 * area
    }

    pub fn reversed(&self) -> Self {
        let mut cur = self.start;
        let mut items = Vec::with_capacity(self.segs.len() + 1);
        for &s in &self.segs {
            match s {
                Seg::Line(p) => {
                    items.push((cur, Seg::Line(p)));
                    cur = p;
                }
                Seg::Cubic(c1, c2, p3) => {
                    items.push((cur, Seg::Cubic(c1, c2, p3)));
                    cur = p3;
                }
            }
        }
        if (cur - self.start).len() > 1e-3 {
            items.push((cur, Seg::Line(self.start)));
            cur = self.start;
        }
        let mut segs = Vec::with_capacity(items.len());
        for (p0, s) in items.into_iter().rev() {
            match s {
                Seg::Line(_) => segs.push(Seg::Line(p0)),
                Seg::Cubic(c1, c2, _) => segs.push(Seg::Cubic(c2, c1, p0)),
            }
        }
        Self {
            start: cur,
            segs,
            is_hole: self.is_hole,
        }
    }

    /// Ensure TrueType winding: outer = CW (area < 0), hole = CCW (area > 0).
    pub fn normalized_tt(&self) -> Self {
        let area = self.signed_area();
        let want_cw = !self.is_hole;
        if (want_cw && area > 0.0) || (!want_cw && area < 0.0) {
            self.reversed()
        } else {
            self.clone()
        }
    }

    pub fn translate(&self, dx: f64, dy: f64) -> Self {
        let d = pt(dx, dy);
        Self {
            start: self.start + d,
            segs: self
                .segs
                .iter()
                .map(|&s| match s {
                    Seg::Line(p) => Seg::Line(p + d),
                    Seg::Cubic(a, b, c) => Seg::Cubic(a + d, b + d, c + d),
                })
                .collect(),
            is_hole: self.is_hole,
        }
    }

    pub fn scale_x(&self, sx: f64, cx: f64) -> Self {
        let f = |p: Pt| pt(cx + (p.x - cx) * sx, p.y);
        Self {
            start: f(self.start),
            segs: self
                .segs
                .iter()
                .map(|&s| match s {
                    Seg::Line(p) => Seg::Line(f(p)),
                    Seg::Cubic(a, b, c) => Seg::Cubic(f(a), f(b), f(c)),
                })
                .collect(),
            is_hole: self.is_hole,
        }
    }

}

#[derive(Clone, Debug, Default)]
pub struct GlyphShape {
    pub contours: Vec<Contour>,
}

impl GlyphShape {
    pub fn empty() -> Self {
        Self { contours: vec![] }
    }
    pub fn single(c: Contour) -> Self {
        Self { contours: vec![c] }
    }
    pub fn merge(shapes: impl IntoIterator<Item = GlyphShape>) -> Self {
        let mut contours = Vec::new();
        for s in shapes {
            contours.extend(s.contours);
        }
        Self { contours }
    }
    pub fn is_empty(&self) -> bool {
        self.contours.is_empty()
    }
    pub fn bbox(&self) -> (f64, f64, f64, f64) {
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        let mut upd = |p: Pt| {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        };
        for c in &self.contours {
            upd(c.start);
            for &s in &c.segs {
                match s {
                    Seg::Line(p) => upd(p),
                    Seg::Cubic(a, b, p) => {
                        upd(a);
                        upd(b);
                        upd(p);
                    }
                }
            }
        }
        if !x0.is_finite() {
            (0.0, 0.0, 0.0, 0.0)
        } else {
            (x0, y0, x1, y1)
        }
    }
    pub fn translate(&self, dx: f64, dy: f64) -> Self {
        Self {
            contours: self.contours.iter().map(|c| c.translate(dx, dy)).collect(),
        }
    }
    pub fn scale_x(&self, sx: f64, cx: f64) -> Self {
        Self {
            contours: self.contours.iter().map(|c| c.scale_x(sx, cx)).collect(),
        }
    }
}

/// Build a closed polygon contour with whisper-soft micro-fillets on every corner.
/// Fixed topology: `2 * n` segments across all weight masters -> exact gvar interpolation.
pub fn fillet_poly(pts: &[Pt], r: f64, is_hole: bool) -> GlyphShape {
    let n = pts.len();
    assert!(n >= 3);
    let mut segs = Vec::with_capacity(n * 2);
    let mut first_in = pt(0.0, 0.0);

    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];
        let v_in = prev - curr;
        let v_out = next - curr;
        let l_in = v_in.len().max(1e-3);
        let l_out = v_out.len().max(1e-3);
        let d = r.min(l_in * 0.35).min(l_out * 0.35).max(0.5);
        let p_in = curr + v_in.unit() * d;
        let p_out = curr + v_out.unit() * d;
        let c1 = p_in.lerp(curr, 2.0 / 3.0);
        let c2 = p_out.lerp(curr, 2.0 / 3.0);
        if i == 0 {
            first_in = p_in;
        } else {
            segs.push(Seg::Line(p_in));
        }
        segs.push(Seg::Cubic(c1, c2, p_out));
    }
    segs.push(Seg::Line(first_in));
    GlyphShape::single(Contour {
        start: first_in,
        segs,
        is_hole,
    })
}

/// Sharp polygon (for inner holes or exact straight joins).
pub fn sharp_poly(pts: &[Pt], is_hole: bool) -> GlyphShape {
    assert!(pts.len() >= 3);
    let mut segs = Vec::with_capacity(pts.len());
    for &p in &pts[1..] {
        segs.push(Seg::Line(p));
    }
    segs.push(Seg::Line(pts[0]));
    GlyphShape::single(Contour {
        start: pts[0],
        segs,
        is_hole,
    })
}

/// Axis-aligned rectangle with whisper-soft micro-fillet.
pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> GlyphShape {
    let (xa, xb) = (x0.min(x1), x0.max(x1));
    let (ya, yb) = (y0.min(y1), y0.max(y1));
    fillet_poly(&[pt(xa, ya), pt(xb, ya), pt(xb, yb), pt(xa, yb)], FILLET_R, false)
}

/// Diagonal bar with horizontal top/bottom caps and whisper-soft micro-fillet.
pub fn diag(x0: f64, y0: f64, x1: f64, y1: f64, w: f64) -> GlyphShape {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = dx.hypot(dy).max(1e-3);
    let sin_a = (dy.abs() / len).max(0.42);
    let hw = (w * 0.5) / sin_a;
    fillet_poly(
        &[pt(x0 - hw, y0), pt(x0 + hw, y0), pt(x1 + hw, y1), pt(x1 - hw, y1)],
        FILLET_R,
        false,
    )
}

/// Straight segment stroke with perpendicular flat + micro-filleted caps.
pub fn seg_stroke(x0: f64, y0: f64, x1: f64, y1: f64, w: f64) -> GlyphShape {
    let d = pt(x1 - x0, y1 - y0).unit();
    let n = d.perp() * (w * 0.5);
    let a = pt(x0, y0);
    let b = pt(x1, y1);
    fillet_poly(&[a - n, b - n, b + n, a + n], FILLET_R, false)
}

/// Two straight strokes meeting at `tip`, as one contour with a single mitred point.
pub fn chevron(a: Pt, tip: Pt, b: Pt, w: f64) -> GlyphShape {
    let hw = w * 0.5;
    let d1 = (a - tip).unit();
    let d2 = (b - tip).unit();
    let mut n1 = d1.perp() * hw;
    let mut n2 = d2.perp() * hw;
    if n1.dot(d2) > 0.0 {
        n1 = n1 * -1.0;
    }
    if n2.dot(d1) > 0.0 {
        n2 = n2 * -1.0;
    }
    let outer = intersect(tip + n1, d1, tip + n2, d2);
    let inner = intersect(tip - n1, d1, tip - n2, d2);
    let mut pts = vec![outer, a + n1, a - n1, inner, b - n2, b + n2];
    let area: f64 = (0..pts.len())
        .map(|i| pts[i].cross(pts[(i + 1) % pts.len()]))
        .sum();
    if area < 0.0 {
        pts.reverse();
    }
    fillet_poly(&pts, FILLET_R, false)
}

/// 4-cubic Swiss superellipse blob filling [x0, x1] x [y0, y1].
pub fn blob(x0: f64, y0: f64, x1: f64, y1: f64, k: f64, is_hole: bool) -> GlyphShape {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let rx = (x1 - x0) * 0.5;
    let ry = (y1 - y0) * 0.5;
    GlyphShape::single(Contour {
        start: pt(x1, cy),
        segs: vec![
            Seg::Cubic(pt(x1, cy + k * ry), pt(cx + k * rx, y1), pt(cx, y1)),
            Seg::Cubic(pt(cx - k * rx, y1), pt(x0, cy + k * ry), pt(x0, cy)),
            Seg::Cubic(pt(x0, cy - k * ry), pt(cx - k * rx, y0), pt(cx, y0)),
            Seg::Cubic(pt(cx + k * rx, y0), pt(x1, cy - k * ry), pt(x1, cy)),
        ],
        is_hole,
    })
}

/// Closed Swiss squircle ring with exact vertical stem `v` and horizontal bar `h`.
pub fn ring(x0: f64, y0: f64, x1: f64, y1: f64, v: f64, h: f64, k: f64) -> GlyphShape {
    let ki = (k + 0.015).min(0.72);
    GlyphShape::merge([
        blob(x0, y0, x1, y1, k, false),
        blob(x0 + v, y0 + h, x1 - v, y1 - h, ki, true),
    ])
}

pub fn cubic_between(a: Pt, ta: Pt, b: Pt, tb: Pt, k: f64) -> Seg {
    let ta = ta.unit();
    let tb = tb.unit();
    let den = ta.cross(tb);
    if den.abs() > 0.05 {
        let s = (b - a).cross(tb) / den;
        let ix = a + ta * s;
        let u = (b - ix).dot(tb);
        if s > 0.0 && u > 0.0 {
            return Seg::Cubic(a + (ix - a) * k, b - (b - ix) * k, b);
        }
    }
    let d = (b - a).len() * (k * 0.56);
    Seg::Cubic(a + ta * d, b - tb * d, b)
}

/// Flat stroke terminal from `a` to `b` with a filleted corner at each end.
/// `out` is the stroke direction leaving the terminal.
fn cap(segs: &mut Vec<Seg>, a: Pt, b: Pt, out: Pt) {
    let across = (b - a).unit();
    let d = FILLET_R.min((b - a).len() * 0.2);
    let ca = a + out * d;
    let cb = b + out * d;
    let a1 = ca + across * d;
    let b0 = cb - across * d;
    segs.push(Seg::Cubic(a.lerp(ca, 2.0 / 3.0), a1.lerp(ca, 2.0 / 3.0), a1));
    segs.push(Seg::Line(b0));
    segs.push(Seg::Cubic(b0.lerp(cb, 2.0 / 3.0), b.lerp(cb, 2.0 / 3.0), b));
}

#[derive(Clone, Copy)]
pub struct StrokeNode {
    pub x: f64,
    pub y: f64,
    pub tx: f64,
    pub ty: f64,
    pub ws: f64,
}

#[inline]
pub fn node(x: f64, y: f64, tx: f64, ty: f64) -> StrokeNode {
    StrokeNode { x, y, tx, ty, ws: 1.0 }
}

#[inline]
pub fn node_w(x: f64, y: f64, tx: f64, ty: f64, ws: f64) -> StrokeNode {
    StrokeNode { x, y, tx, ty, ws }
}

/// Modulated cubic-Bezier stroke along smooth tangent nodes.
/// `cut0`/`cut1` optionally specify terminal cut angle in degrees (0 = horizontal).
pub fn cubic_stroke(
    nodes: &[StrokeNode],
    v: f64,
    h: f64,
    k: f64,
    cut0: Option<f64>,
    cut1: Option<f64>,
    micro_cap: bool,
) -> GlyphShape {
    let m = nodes.len();
    let mut left = Vec::with_capacity(m);
    let mut right = Vec::with_capacity(m);
    let mut tans = Vec::with_capacity(m);
    let mut hws = Vec::with_capacity(m);

    for (i, n) in nodes.iter().enumerate() {
        let u = pt(n.tx, n.ty).unit();
        let hw = 0.5 * n.ws * (v * u.y).hypot(h * u.x);
        let cut = if i == 0 {
            cut0
        } else if i == m - 1 {
            cut1
        } else {
            None
        };
        let off = if let Some(deg) = cut {
            let rad = deg.to_radians();
            let c = pt(rad.cos(), rad.sin());
            let cr = u.cross(c);
            if cr.abs() < 0.25 {
                u.perp() * hw
            } else {
                c * (hw / cr)
            }
        } else {
            u.perp() * hw
        };
        let p = pt(n.x, n.y);
        left.push(p + off);
        right.push(p - off);
        tans.push(u);
        hws.push(hw);
    }

    let mut segs = Vec::with_capacity(m * 2);
    for i in 0..m - 1 {
        segs.push(cubic_between(left[i], tans[i], left[i + 1], tans[i + 1], k));
    }

    if micro_cap {
        cap(&mut segs, left[m - 1], right[m - 1], tans[m - 1]);
    } else {
        segs.push(Seg::Line(right[m - 1]));
    }

    for i in (1..m).rev() {
        segs.push(cubic_between(
            right[i],
            tans[i] * -1.0,
            right[i - 1],
            tans[i - 1] * -1.0,
            k,
        ));
    }

    if micro_cap {
        cap(&mut segs, right[0], left[0], tans[0] * -1.0);
    } else {
        segs.push(Seg::Line(left[0]));
    }

    GlyphShape::single(Contour {
        start: left[0],
        segs,
        is_hole: false,
    })
}

/// Dramatic 4-stop Pixel primitive for Neue Hash Pixel (ELSH 0..100):
///   0   -> Block        (bold full-bleed brutalist solid squares)
///   33  -> LED Dot      (crisp airy separated circular dots)
///   66  -> CRT Scanline (wide horizontal scanline bars)
///   100 -> Sparkle Star (oversized concave 4-point sparkle stars)
pub fn pixel_cell(cx: f64, cy: f64, size: f64, elsh: f64) -> GlyphShape {
    let half = size * 0.5;
    let stops: [(f64, [f64; 6]); 4] = [
        (0.0, [1.12, 1.12, 1.12, 1.11, 1.11, 1.12]),
        (33.0, [0.62, 0.62, 0.62, 0.34, 0.34, 0.62]),
        (66.0, [1.22, 0.34, 1.22, 0.33, 1.20, 0.34]),
        (100.0, [1.26, 1.26, 0.16, 0.16, 0.16, 0.16]),
    ];
    let mut vals = [0.0; 6];
    for i in 0..stops.len() - 1 {
        let (e0, p0) = stops[i];
        let (e1, p1) = stops[i + 1];
        if elsh <= e1 || i == stops.len() - 2 {
            let t = ((elsh - e0) / (e1 - e0)).clamp(0.0, 1.0);
            for j in 0..6 {
                vals[j] = half * (p0[j] + (p1[j] - p0[j]) * t);
            }
            break;
        }
    }
    let [rx, ry, c1x, c1y, c2x, c2y] = vals;
    GlyphShape::single(Contour {
        start: pt(cx + rx, cy),
        segs: vec![
            Seg::Cubic(pt(cx + c1x, cy + c1y), pt(cx + c2x, cy + c2y), pt(cx, cy + ry)),
            Seg::Cubic(pt(cx - c2x, cy + c2y), pt(cx - c1x, cy + c1y), pt(cx - rx, cy)),
            Seg::Cubic(pt(cx - c1x, cy - c1y), pt(cx - c2x, cy - c2y), pt(cx, cy - ry)),
            Seg::Cubic(pt(cx + c2x, cy - c2y), pt(cx + c1x, cy - c1y), pt(cx + rx, cy)),
        ],
        is_hole: false,
    })
}

/// Convert a contour to TrueType quadratic points `(x, y, on_curve)` on the output grid.
/// Fillet-sized cubics become one quadratic whose control is the corner itself; every
/// other cubic is split in half and each half written as two quadratics sharing an
/// implied on-curve midpoint. Point count depends only on topology, so masters match.
pub fn contour_to_tt_points(c: &Contour) -> Vec<(i16, i16, bool)> {
    let c = c.normalized_tt();
    let mut pts: Vec<(i16, i16, bool)> = Vec::new();
    let push = |pts: &mut Vec<(i16, i16, bool)>, p: Pt, on: bool| {
        pts.push(((p.x * GRID).round() as i16, (p.y * GRID).round() as i16, on));
    };
    let emit_half = |pts: &mut Vec<(i16, i16, bool)>, p0: Pt, c1: Pt, c2: Pt, p3: Pt| {
        push(pts, p0.lerp(c1, 0.75), false);
        push(pts, p3.lerp(c2, 0.75), false);
    };
    let mut cur = c.start;
    push(&mut pts, cur, true);
    let n = c.segs.len();
    for (idx, &s) in c.segs.iter().enumerate() {
        let is_last = idx == n - 1;
        let end = match s {
            Seg::Line(p) => p,
            Seg::Cubic(c1, c2, p3) => {
                if (p3 - cur).len() < FILLET_CHORD_MAX {
                    let (ta, tb) = (c1 - cur, c2 - p3);
                    let den = ta.cross(tb);
                    let ctrl = if den.abs() > 1e-9 {
                        cur + ta * ((p3 - cur).cross(tb) / den)
                    } else {
                        c1.lerp(c2, 0.5)
                    };
                    push(&mut pts, ctrl, false);
                } else {
                    let m01 = cur.lerp(c1, 0.5);
                    let m12 = c1.lerp(c2, 0.5);
                    let m23 = c2.lerp(p3, 0.5);
                    let m012 = m01.lerp(m12, 0.5);
                    let m123 = m12.lerp(m23, 0.5);
                    let mid = m012.lerp(m123, 0.5);
                    emit_half(&mut pts, cur, m01, m012, mid);
                    push(&mut pts, mid, true);
                    emit_half(&mut pts, mid, m123, m23, p3);
                }
                p3
            }
        };
        if !is_last {
            push(&mut pts, end, true);
        }
        cur = end;
    }
    pts
}
