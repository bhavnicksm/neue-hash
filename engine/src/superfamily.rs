//! Superfamily derivation in pure Rust: Sans, Serif, and Pixel (ELSH 0..100).

use crate::bezier::*;
use crate::glyphs::{build_master_glyphs, m_shape, GlyphMap};
use crate::pixel::{bitmap_to_cells, PIXEL_CELL, PIXEL_GLYPHS};
use std::collections::BTreeMap;

fn prop_scale(name: &str) -> f64 {
    match name {
        "space" => 0.48,
        "i" | "l" => 0.44,
        "I" | "j" | "colon" | "semicolon" | "exclam" => 0.48,
        "f" | "parenleft" | "parenright" | "bracketleft" | "bracketright" => 0.56,
        "t" | "quotedbl" | "braceleft" | "braceright" => 0.62,
        "r" => 0.64,
        "period" | "comma" | "bar" => 0.46,
        "quotesingle" => 0.42,
        "hyphen" => 0.68,
        "M" => 1.24,
        "W" => 1.32,
        "m" => 1.26,
        "w" | "at" => 1.22,
        "O" | "Q" | "ampersand" => 1.06,
        "G" | "A" | "H" | "N" | "D" => 1.04,
        "U" | "V" => 1.02,
        "R" => 1.00,
        "percent" => 1.18,
        s if s.len() == 1 && s.chars().next().unwrap().is_ascii_lowercase() => 0.94,
        _ => 0.98,
    }
}

fn is_narrow(name: &str) -> bool {
    matches!(
        name,
        "i" | "l" | "I" | "j" | "period" | "comma" | "colon" | "semicolon" | "exclam" | "bar" | "quotesingle"
    )
}

fn is_ligature(name: &str) -> bool {
    name.starts_with("arrow_")
        || name.starts_with("fat_arrow")
        || name.starts_with("equal_equal")
        || name.starts_with("strict_")
        || name.starts_with("not_equal")
        || name.starts_with("less_equal")
        || name.starts_with("greater_equal")
        || name.starts_with("colon_colon")
        || name.starts_with("pipe_greater")
        || name.starts_with("plus_plus")
        || name.starts_with("hyphen_hyphen")
        || name.starts_with("period_period")
        || name.starts_with("ellipsis_lig")
        || name.starts_with("bar_bar")
        || name.starts_with("slash_slash")
        || name.starts_with("LIG.")
}

/// Stem width and counter width of the proportional lowercase m.
fn sans_m_metrics(v: f64) -> (f64, f64) {
    (v * 0.96, 170.0 - (v - 78.0) * 0.9)
}

pub fn build_sans_glyphs(v: f64, h: f64) -> GlyphMap {
    let mono = build_master_glyphs(v, h);
    let mut out = BTreeMap::new();
    for (name, (_adv, shape)) in mono {
        if is_ligature(&name) {
            continue;
        }
        if shape.is_empty() {
            out.insert(name.clone(), ((ADV * prop_scale(&name)).round(), shape));
            continue;
        }
        let (x0, _, x1, _) = shape.bbox();
        let scale = prop_scale(&name);
        let s_shape = if name == "m" {
            // drawn at its own width: stretching the mono m fattens stems and closes the Bold counters
            let (sw, counter) = sans_m_metrics(v);
            m_shape(0.0, sw * 3.0 + counter * 2.0, sw, h * 0.92)
        } else if scale > 1.05 {
            shape.scale_x(scale.min(1.22), (x0 + x1) * 0.5)
        } else if scale < 0.70 && matches!(name.as_str(), "f" | "t" | "r") {
            shape.scale_x(0.84, (x0 + x1) * 0.5)
        } else {
            shape
        };
        let (nx0, _, nx1, _) = s_shape.bbox();
        let nw = nx1 - nx0;
        let sb = if is_narrow(&name) {
            44.0
        } else if name.len() == 1 && name.chars().next().unwrap().is_ascii_lowercase() {
            52.0
        } else {
            58.0
        };
        let shifted = s_shape.translate(sb - nx0, 0.0);
        let new_adv = (nw + sb * 2.0).round().max(200.0);
        out.insert(name, (new_adv, shifted));
    }
    out
}

pub fn build_serif_glyphs(v: f64, h: f64) -> GlyphMap {
    let base = build_sans_glyphs(v * 1.04, h * 0.78);
    let mut out = BTreeMap::new();
    let sh = (h * 0.42).max(24.0);
    let sl = (v * 0.68).max(46.0);

    for (name, (adv, shape)) in base {
        if shape.is_empty() {
            out.insert(name, (adv, shape));
            continue;
        }
        let (x0, _, x1, _) = shape.bbox();
        let mut extra: Vec<GlyphShape> = Vec::new();
        match name.as_str() {
            "H" | "N" | "M" | "K" => {
                extra.push(rect(x0 - sl * 0.55, 0.0, x0 + v + sl * 0.55, sh));
                extra.push(rect(x1 - v - sl * 0.55, 0.0, x1 + sl * 0.55, sh));
                extra.push(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP));
                extra.push(rect(x1 - v - sl * 0.55, CAP - sh, x1 + sl * 0.55, CAP));
            }
            "R" => {
                extra.push(rect(x0 - sl * 0.55, 0.0, x0 + v + sl * 0.55, sh));
                extra.push(rect(x1 - v - sl * 0.55, 0.0, x1 + sl * 0.55, sh));
                extra.push(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP));
            }
            "U" => {
                extra.push(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP));
                extra.push(rect(x1 - v - sl * 0.55, CAP - sh, x1 + sl * 0.55, CAP));
            }
            "B" | "D" | "E" | "F" | "L" | "P" => {
                extra.push(rect(x0 - sl * 0.55, 0.0, x0 + v + sl * 0.55, sh));
                extra.push(rect(x0 - sl * 0.55, CAP - sh, x0 + v + sl * 0.55, CAP));
            }
            "T" | "Y" => {
                let cx = (x0 + x1) * 0.5;
                extra.push(rect(cx - v * 0.5 - sl * 0.7, 0.0, cx + v * 0.5 + sl * 0.7, sh));
            }
            "m" => {
                // one slab per stem, short enough to leave the counters open
                let (sw, counter) = sans_m_metrics(v * 1.04);
                let o = (sl * 0.45).min(counter * 0.26);
                for sx in [x0, (x0 + x1 - sw) * 0.5, x1 - sw] {
                    extra.push(rect(sx - o, 0.0, sx + sw + o, sh));
                }
            }
            "h" | "n" => {
                extra.push(rect(x0 - sl * 0.45, 0.0, x0 + v + sl * 0.45, sh));
                extra.push(rect(x1 - v - sl * 0.45, 0.0, x1 + sl * 0.45, sh));
            }
            "p" | "q" => {
                let sx = if name == "p" { x0 } else { x1 - v };
                extra.push(rect(sx - sl * 0.5, DESC, sx + v + sl * 0.5, DESC + sh));
            }
            "k" | "r" | "b" | "d" => {
                let sx = if name != "d" { x0 } else { x1 - v };
                extra.push(rect(sx - sl * 0.45, 0.0, sx + v + sl * 0.45, sh));
            }
            _ => {}
        }
        if extra.is_empty() {
            out.insert(name, (adv, shape));
        } else {
            let mut all = vec![shape];
            all.extend(extra);
            let merged = GlyphShape::merge(all);
            // serifs must not eat the side bearings
            let (bx0, _, bx1, _) = merged.bbox();
            let min_sb = 30.0;
            let shift = (min_sb - bx0).max(0.0);
            let grow = (bx1 + shift + min_sb - adv).max(0.0);
            out.insert(name, (adv + grow, merged.translate(shift, 0.0)));
        }
    }
    out
}

pub fn build_pixel_master(elsh: f64) -> GlyphMap {
    let mut out = BTreeMap::new();
    out.insert(".notdef".to_string(), (ADV, ring(90.0, 40.0, 470.0, CAP - 40.0, 69.0, 69.0, 0.75)));
    for &(name, _, _) in PIXEL_GLYPHS {
        let cells = bitmap_to_cells(name);
        if cells.is_empty() {
            out.insert(name.to_string(), (ADV, GlyphShape::empty()));
        } else {
            let shapes: Vec<GlyphShape> = cells
                .into_iter()
                .map(|(cx, cy)| pixel_cell(cx, cy, PIXEL_CELL, elsh))
                .collect();
            out.insert(name.to_string(), (ADV, GlyphShape::merge(shapes)));
        }
    }
    out
}
