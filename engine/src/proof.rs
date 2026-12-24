//! Built-in high-res `tiny-skia` proof-sheet renderer for visual glyph-by-glyph auditing.

use crate::bezier::*;
use crate::glyphs::GlyphMap;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

pub fn render_proof_sheet(glyphs: &GlyphMap, names: &[&str], cols: usize, out_path: &str) {
    let cell_w = 180u32;
    let cell_h = 220u32;
    let rows = (names.len() + cols - 1) / cols;
    let img_w = cols as u32 * cell_w;
    let img_h = rows as u32 * cell_h;

    let mut pixmap = Pixmap::new(img_w, img_h).expect("pixmap");
    pixmap.fill(Color::WHITE);

    let mut grid_paint = Paint::default();
    grid_paint.set_color_rgba8(230, 230, 230, 255);
    let mut base_paint = Paint::default();
    base_paint.set_color_rgba8(255, 60, 60, 120);
    let mut ink_paint = Paint::default();
    ink_paint.set_color_rgba8(0, 0, 0, 255);
    ink_paint.anti_alias = true;

    let scale = 0.145f32; // 1000 UPM -> 145px tall

    for (idx, &name) in names.iter().enumerate() {
        let col = (idx % cols) as f32;
        let row = (idx / cols) as f32;
        let ox = col * cell_w as f32;
        let oy = row * cell_h as f32;
        let base_y = oy + 168.0;

        // Cell border + baseline/x-height/cap guides
        let mut gp = PathBuilder::new();
        gp.move_to(ox, oy);
        gp.line_to(ox + cell_w as f32, oy);
        gp.move_to(ox, oy);
        gp.line_to(ox, oy + cell_h as f32);
        if let Some(path) = gp.finish() {
            pixmap.stroke_path(&path, &grid_paint, &Stroke::default(), Transform::identity(), None);
        }

        let mut bp = PathBuilder::new();
        for &metric in &[0.0f32, XH as f32, CAP as f32] {
            let y = base_y - metric * scale;
            bp.move_to(ox + 8.0, y);
            bp.line_to(ox + cell_w as f32 - 8.0, y);
        }
        if let Some(path) = bp.finish() {
            pixmap.stroke_path(&path, &base_paint, &Stroke::default(), Transform::identity(), None);
        }

        let Some((adv, shape)) = glyphs.get(name) else { continue };
        if shape.is_empty() {
            continue;
        }
        let x_pad = ox + (cell_w as f32 - (*adv as f32) * scale) * 0.5;
        let mut pb = PathBuilder::new();
        for c in &shape.contours {
            let c = c.normalized_tt();
            let tx = |x: f64| x_pad + (x as f32) * scale;
            let ty = |y: f64| base_y - (y as f32) * scale;
            pb.move_to(tx(c.start.x), ty(c.start.y));
            for &s in &c.segs {
                match s {
                    Seg::Line(p) => pb.line_to(tx(p.x), ty(p.y)),
                    Seg::Cubic(a, b, p) => pb.cubic_to(tx(a.x), ty(a.y), tx(b.x), ty(b.y), tx(p.x), ty(p.y)),
                }
            }
            pb.close();
        }
        if let Some(path) = pb.finish() {
            pixmap.fill_path(&path, &ink_paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    pixmap.save_png(out_path).expect("save proof png");
}
