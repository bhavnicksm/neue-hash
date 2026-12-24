//! 100% Pure-Rust OpenType TrueType Variable Font binary compiler.
//!
//! Emits spec-compliant variable `.ttf` binaries with:
//!   head, hhea, maxp, OS/2, hmtx, cmap (format 4), name, post (format 2),
//!   loca (32-bit), glyf, fvar, gvar (full multi-stop master deltas), and GSUB (calt + zero).

use crate::bezier::{contour_to_tt_points, GlyphShape, GRID, LINE_ASC, LINE_DESC, UPM};
use crate::glyphs::GlyphMap;
use std::collections::BTreeMap;

/// Design-unit metric on the output grid.
fn g(v: i16) -> i16 { (v as f64 * GRID).round() as i16 }

#[derive(Default)]
struct Buf(Vec<u8>);

impl Buf {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn u16(&mut self, v: u16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    fn i16(&mut self, v: i16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    fn i32(&mut self, v: i32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    fn fixed(&mut self, v: f64) { self.i32((v * 65536.0).round() as i32); }
    fn f2dot14(&mut self, v: f64) { self.i16((v * 16384.0).round().clamp(-32768.0, 32767.0) as i16); }
    fn tag(&mut self, s: &str) { self.0.extend_from_slice(&s.as_bytes()[..4]); }
    fn bytes(&mut self, b: &[u8]) { self.0.extend_from_slice(b); }
    fn pad4(&mut self) { while self.0.len() % 4 != 0 { self.0.push(0); } }
    fn len(&self) -> usize { self.0.len() }
}

pub struct AxisSpec {
    pub tag: &'static str,
    pub name: &'static str,
    pub min: f64,
    pub default: f64,
    pub max: f64,
}

pub struct Master {
    /// Normalized coordinate in [-1.0, 1.0] (0.0 = default master).
    pub norm: f64,
    /// Optional intermediate region (start, end) in [-1.0, 1.0].
    pub region: Option<(f64, f64)>,
    pub glyphs: GlyphMap,
}

pub struct FontSpec<'a> {
    pub family: &'a str,
    pub ps_name: &'a str,
    pub is_fixed_pitch: bool,
    pub axis: AxisSpec,
    pub default_master: GlyphMap,
    pub delta_masters: Vec<Master>,
    pub include_ligatures: bool,
}

pub fn ascii_glyph_name(cp: u32) -> &'static str {
    match cp {
        0x20 => "space", 0x21 => "exclam", 0x22 => "quotedbl", 0x23 => "numbersign",
        0x24 => "dollar", 0x25 => "percent", 0x26 => "ampersand", 0x27 => "quotesingle",
        0x28 => "parenleft", 0x29 => "parenright", 0x2A => "asterisk", 0x2B => "plus",
        0x2C => "comma", 0x2D => "hyphen", 0x2E => "period", 0x2F => "slash",
        0x30 => "zero", 0x31 => "one", 0x32 => "two", 0x33 => "three",
        0x34 => "four", 0x35 => "five", 0x36 => "six", 0x37 => "seven",
        0x38 => "eight", 0x39 => "nine", 0x3A => "colon", 0x3B => "semicolon",
        0x3C => "less", 0x3D => "equal", 0x3E => "greater", 0x3F => "question",
        0x40 => "at", 0x5B => "bracketleft", 0x5C => "backslash", 0x5D => "bracketright",
        0x5E => "asciicircum", 0x5F => "underscore", 0x60 => "grave",
        0x7B => "braceleft", 0x7C => "bar", 0x7D => "braceright", 0x7E => "asciitilde",
        _ => "",
    }
}

struct CompiledGlyph {
    contours: Vec<Vec<(i16, i16, bool)>>,
    adv: u16,
    lsb: i16,
    bbox: [i16; 4],
}

fn compile_shape(adv: f64, shape: &GlyphShape) -> CompiledGlyph {
    let contours: Vec<Vec<(i16, i16, bool)>> = shape
        .contours
        .iter()
        .map(contour_to_tt_points)
        .filter(|pts| pts.len() >= 3)
        .collect();
    if contours.is_empty() {
        return CompiledGlyph {
            contours,
            adv: (adv * GRID).round().max(0.0) as u16,
            lsb: 0,
            bbox: [0, 0, 0, 0],
        };
    }
    let (mut x0, mut y0, mut x1, mut y1) = (i16::MAX, i16::MAX, i16::MIN, i16::MIN);
    for c in &contours {
        for &(x, y, _) in c {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    CompiledGlyph {
        contours,
        adv: (adv * GRID).round().max(0.0) as u16,
        lsb: x0,
        bbox: [x0, y0, x1, y1],
    }
}

fn encode_glyf_entry(cg: &CompiledGlyph) -> Vec<u8> {
    if cg.contours.is_empty() {
        return vec![];
    }
    let mut b = Buf::default();
    b.i16(cg.contours.len() as i16);
    b.i16(cg.bbox[0]);
    b.i16(cg.bbox[1]);
    b.i16(cg.bbox[2]);
    b.i16(cg.bbox[3]);

    let mut total = 0u16;
    for c in &cg.contours {
        total += c.len() as u16;
        b.u16(total - 1);
    }
    b.u16(0); // instructionLength

    let mut flags = Vec::new();
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let (mut px, mut py) = (0i16, 0i16);

    let mut first = true;
    for c in &cg.contours {
        for &(x, y, on) in c {
            let dx = x - px;
            let dy = y - py;
            px = x;
            py = y;
            let mut f = if on { 0x01u8 } else { 0x00u8 };
            if first {
                f |= 0x40; // OVERLAP_SIMPLE: contours overlap, fill with non-zero winding
                first = false;
            }
            if dx == 0 {
                f |= 0x10;
            } else if (-255..=255).contains(&dx) {
                f |= 0x02 | if dx > 0 { 0x10 } else { 0x00 };
                xs.push(dx.unsigned_abs() as u8);
            } else {
                xs.extend_from_slice(&dx.to_be_bytes());
            }
            if dy == 0 {
                f |= 0x20;
            } else if (-255..=255).contains(&dy) {
                f |= 0x04 | if dy > 0 { 0x20 } else { 0x00 };
                ys.push(dy.unsigned_abs() as u8);
            } else {
                ys.extend_from_slice(&dy.to_be_bytes());
            }
            flags.push(f);
        }
    }
    b.bytes(&flags);
    b.bytes(&xs);
    b.bytes(&ys);
    b.pad4();
    b.0
}

fn encode_packed_deltas(deltas: &[i16]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    let n = deltas.len();
    while i < n {
        if deltas[i] == 0 {
            let mut run = 0;
            while i + run < n && deltas[i + run] == 0 && run < 64 {
                run += 1;
            }
            out.push(0x80 | ((run - 1) as u8));
            i += run;
        } else if (-128..=127).contains(&deltas[i]) {
            let mut run = 0;
            while i + run < n && deltas[i + run] != 0 && (-128..=127).contains(&deltas[i + run]) && run < 64 {
                run += 1;
            }
            out.push((run - 1) as u8);
            for k in 0..run {
                out.push(deltas[i + k] as i8 as u8);
            }
            i += run;
        } else {
            let mut run = 0;
            while i + run < n && !(-128..=127).contains(&deltas[i + run]) && run < 64 {
                run += 1;
            }
            out.push(0x40 | ((run - 1) as u8));
            for k in 0..run {
                out.extend_from_slice(&deltas[i + k].to_be_bytes());
            }
            i += run;
        }
    }
    out
}

fn build_gvar(
    order: &[String],
    default_compiled: &[CompiledGlyph],
    masters: &[Master],
) -> Vec<u8> {
    let mut glyph_var_blocks: Vec<Vec<u8>> = Vec::with_capacity(order.len());
    for (gid, name) in order.iter().enumerate() {
        let base = &default_compiled[gid];
        let base_pts: Vec<(i16, i16)> = base
            .contours
            .iter()
            .flat_map(|c| c.iter().map(|&(x, y, _)| (x, y)))
            .collect();
        let mut tuple_headers: Vec<(u16, f64, Option<(f64, f64)>, Vec<u8>)> = Vec::new();

        for m in masters {
            let Some((m_adv, m_shape)) = m.glyphs.get(name) else { continue };
            let mc = compile_shape(*m_adv, m_shape);
            let m_pts: Vec<(i16, i16)> = mc
                .contours
                .iter()
                .flat_map(|c| c.iter().map(|&(x, y, _)| (x, y)))
                .collect();
            if m_pts.len() != base_pts.len() {
                continue;
            }
            // Append 4 phantom points: (0,0), (adv,0), (0,asc), (0,desc)
            let mut dx = Vec::with_capacity(base_pts.len() + 4);
            let mut dy = Vec::with_capacity(base_pts.len() + 4);
            for (bp, mp) in base_pts.iter().zip(m_pts.iter()) {
                dx.push(mp.0 - bp.0);
                dy.push(mp.1 - bp.1);
            }
            dx.push(0);
            dy.push(0);
            dx.push(mc.adv as i16 - base.adv as i16);
            dy.push(0);
            dx.push(0);
            dy.push(0);
            dx.push(0);
            dy.push(0);

            if dx.iter().all(|&v| v == 0) && dy.iter().all(|&v| v == 0) {
                continue;
            }
            let mut ser = Vec::new();
            ser.push(0x00); // all points
            ser.extend_from_slice(&encode_packed_deltas(&dx));
            ser.extend_from_slice(&encode_packed_deltas(&dy));
            tuple_headers.push((ser.len() as u16, m.norm, m.region, ser));
        }

        if tuple_headers.is_empty() {
            glyph_var_blocks.push(vec![]);
            continue;
        }
        let mut hdr = Buf::default();
        let mut data = Buf::default();
        for &(sz, peak, reg, ref ser) in &tuple_headers {
            hdr.u16(sz);
            let mut idx = 0x8000u16 | 0x2000u16; // EMBEDDED_PEAK_TUPLE | PRIVATE_POINT_NUMBERS
            if reg.is_some() {
                idx |= 0x4000; // INTERMEDIATE_REGION
            }
            hdr.u16(idx);
            hdr.f2dot14(peak);
            if let Some((s, e)) = reg {
                hdr.f2dot14(s);
                hdr.f2dot14(e);
            }
            data.bytes(ser);
        }
        let mut blk = Buf::default();
        blk.u16(tuple_headers.len() as u16);
        blk.u16((4 + hdr.len()) as u16);
        blk.bytes(&hdr.0);
        blk.bytes(&data.0);
        while blk.len() % 2 != 0 {
            blk.u8(0);
        }
        glyph_var_blocks.push(blk.0);
    }

    let mut offsets = Vec::with_capacity(order.len() + 1);
    let mut blob = Vec::new();
    for blk in &glyph_var_blocks {
        offsets.push(blob.len() as u32);
        blob.extend_from_slice(blk);
    }
    offsets.push(blob.len() as u32);

    let mut b = Buf::default();
    b.u16(1); // major
    b.u16(0); // minor
    b.u16(1); // axisCount
    b.u16(0); // sharedTupleCount
    let data_off = 20 + (order.len() + 1) * 4;
    b.u32(data_off as u32); // sharedTuplesOffset (must be >= header end for OTS!)
    b.u16(order.len() as u16);
    b.u16(1); // flags: 32-bit offsets
    b.u32(data_off as u32);
    for off in offsets {
        b.u32(off);
    }
    b.bytes(&blob);
    b.0
}

fn build_cmap(gid_map: &BTreeMap<String, u16>) -> Vec<u8> {
    let mut pairs: Vec<(u16, u16)> = Vec::new();
    for cp in 0x20u32..=0x7Eu32 {
        let ch = char::from_u32(cp).unwrap();
        let name = if ch.is_ascii_alphabetic() {
            ch.to_string()
        } else {
            ascii_glyph_name(cp).to_string()
        };
        if let Some(&gid) = gid_map.get(&name) {
            pairs.push((cp as u16, gid));
        }
    }
    pairs.sort_by_key(|&(c, _)| c);

    // One segment per char + terminator 0xFFFF (simple, 100% spec-valid Format 4)
    let seg_count = (pairs.len() + 1) as u16;
    let seg_x2 = seg_count * 2;
    let mut search_range = 2u16;
    let mut entry_selector = 0u16;
    while search_range * 2 <= seg_x2 {
        search_range *= 2;
        entry_selector += 1;
    }
    let range_shift = seg_x2 - search_range;

    let mut sub = Buf::default();
    sub.u16(4); // format
    let sub_len = 16 + seg_count * 8;
    sub.u16(sub_len);
    sub.u16(0); // language
    sub.u16(seg_x2);
    sub.u16(search_range);
    sub.u16(entry_selector);
    sub.u16(range_shift);
    for &(c, _) in &pairs { sub.u16(c); }
    sub.u16(0xFFFF);
    sub.u16(0); // reservedPad
    for &(c, _) in &pairs { sub.u16(c); }
    sub.u16(0xFFFF);
    for &(c, g) in &pairs { sub.i16(g.wrapping_sub(c) as i16); }
    sub.i16(1);
    for _ in 0..seg_count { sub.u16(0); }

    let mut b = Buf::default();
    b.u16(0); // version
    b.u16(1); // numTables
    b.u16(3); // platformID Windows
    b.u16(1); // encodingID Unicode BMP
    b.u32(12); // offset
    b.bytes(&sub.0);
    b.0
}

fn build_name(family: &str, ps_name: &str, axis_name: &str) -> Vec<u8> {
    let entries: Vec<(u16, String)> = vec![
        (1, family.to_string()),
        (2, "Regular".to_string()),
        (3, format!("NeueHash-{ps_name}-0.200")),
        (4, format!("{family} Regular")),
        (5, "Version 0.200".to_string()),
        (6, ps_name.to_string()),
        (16, family.to_string()),
        (17, "Regular".to_string()),
        (256, axis_name.to_string()),
    ];
    let mut str_blob = Vec::new();
    let mut recs = Vec::new();
    for (id, s) in &entries {
        let off = str_blob.len() as u16;
        for u in s.encode_utf16() {
            str_blob.extend_from_slice(&u.to_be_bytes());
        }
        let len = (str_blob.len() as u16) - off;
        recs.push((*id, len, off));
    }
    let mut b = Buf::default();
    b.u16(0); // format
    b.u16(recs.len() as u16);
    b.u16((6 + recs.len() * 12) as u16);
    for (id, len, off) in recs {
        b.u16(3); // Windows
        b.u16(1); // Unicode BMP
        b.u16(0x0409); // en-US
        b.u16(id);
        b.u16(len);
        b.u16(off);
    }
    b.bytes(&str_blob);
    b.0
}

fn build_post(order: &[String], is_fixed_pitch: bool) -> Vec<u8> {
    let mut b = Buf::default();
    b.u32(0x0002_0000); // format 2.0
    b.fixed(0.0); // italicAngle
    b.i16(g(-100)); // underlinePosition
    b.i16(g(50)); // underlineThickness
    b.u32(if is_fixed_pitch { 1 } else { 0 });
    b.u32(0); b.u32(0); b.u32(0); b.u32(0);
    b.u16(order.len() as u16);
    let mut pascal = Vec::new();
    for (i, name) in order.iter().enumerate() {
        b.u16(258 + i as u16);
        let bytes = name.as_bytes();
        pascal.push(bytes.len().min(255) as u8);
        pascal.extend_from_slice(&bytes[..bytes.len().min(255)]);
    }
    b.bytes(&pascal);
    b.0
}

fn build_fvar(axis: &AxisSpec) -> Vec<u8> {
    let mut b = Buf::default();
    b.u16(1); // major
    b.u16(0); // minor
    b.u16(16); // axesArrayOffset
    b.u16(2); // reserved
    b.u16(1); // axisCount
    b.u16(20); // axisSize
    b.u16(0); // instanceCount
    b.u16(8); // instanceSize
    b.tag(axis.tag);
    b.fixed(axis.min);
    b.fixed(axis.default);
    b.fixed(axis.max);
    b.u16(0); // flags
    b.u16(256); // axisNameID
    b.0
}

/// Build GSUB v1.0 with `calt` (18 IDE ligatures via LookupType 4) + `zero` (LookupType 1).
fn build_gsub(gid_map: &BTreeMap<String, u16>) -> Vec<u8> {
    let lig_defs: &[(&[&str], &str)] = &[
        (&["exclam", "equal", "equal"], "strict_not_equal"),
        (&["equal", "equal", "equal"], "strict_equal"),
        (&["less", "hyphen", "greater"], "arrow_both"),
        (&["period", "period", "period"], "ellipsis_lig"),
        (&["hyphen", "greater"], "arrow_right"),
        (&["less", "hyphen"], "arrow_left"),
        (&["equal", "greater"], "fat_arrow"),
        (&["exclam", "equal"], "not_equal"),
        (&["equal", "equal"], "equal_equal"),
        (&["less", "equal"], "less_equal"),
        (&["greater", "equal"], "greater_equal"),
        (&["colon", "colon"], "colon_colon"),
        (&["bar", "greater"], "pipe_greater"),
        (&["plus", "plus"], "plus_plus"),
        (&["hyphen", "hyphen"], "hyphen_hyphen"),
        (&["period", "period"], "period_period"),
        (&["bar", "bar"], "bar_bar"),
        (&["slash", "slash"], "slash_slash"),
    ];

    // Group ligatures by first glyph ID (sorted by first GID, longest sequence first within each set)
    let mut sets: BTreeMap<u16, Vec<(Vec<u16>, u16)>> = BTreeMap::new();
    for &(seq, target) in lig_defs {
        let Some(&t_gid) = gid_map.get(target) else { continue };
        let gids: Option<Vec<u16>> = seq.iter().map(|&n| gid_map.get(n).copied()).collect();
        if let Some(gids) = gids {
            sets.entry(gids[0]).or_default().push((gids[1..].to_vec(), t_gid));
        }
    }

    // Lookup 0: Type 4 LigatureSubstFormat1
    let first_gids: Vec<u16> = sets.keys().copied().collect();
    let mut cov0 = Buf::default();
    cov0.u16(1); // CoverageFormat1
    cov0.u16(first_gids.len() as u16);
    for &g in &first_gids { cov0.u16(g); }

    let mut ligset_bytes: Vec<Vec<u8>> = Vec::new();
    for &fg in &first_gids {
        let list = &sets[&fg];
        let mut ls = Buf::default();
        ls.u16(list.len() as u16);
        let mut lig_blobs: Vec<Vec<u8>> = Vec::new();
        for (rest, tgt) in list {
            let mut lb = Buf::default();
            lb.u16(*tgt);
            lb.u16((rest.len() + 1) as u16);
            for &g in rest { lb.u16(g); }
            lig_blobs.push(lb.0);
        }
        let mut off = 2 + list.len() * 2;
        for lb in &lig_blobs {
            ls.u16(off as u16);
            off += lb.len();
        }
        for lb in lig_blobs { ls.bytes(&lb); }
        ligset_bytes.push(ls.0);
    }

    let mut sub0 = Buf::default();
    sub0.u16(1); // substFormat 1
    let cov0_off = 6 + first_gids.len() * 2;
    sub0.u16(cov0_off as u16);
    sub0.u16(first_gids.len() as u16);
    let mut cur_off = cov0_off + cov0.len();
    for ls in &ligset_bytes {
        sub0.u16(cur_off as u16);
        cur_off += ls.len();
    }
    sub0.bytes(&cov0.0);
    for ls in ligset_bytes { sub0.bytes(&ls); }

    let mut lkp0 = Buf::default();
    lkp0.u16(4); // LookupType 4 (Ligature)
    lkp0.u16(0); // lookupFlag
    lkp0.u16(1); // subTableCount
    lkp0.u16(8); // subtableOffset
    lkp0.bytes(&sub0.0);

    // Lookup 1: Type 1 SingleSubstFormat2 (zero -> zero.slash)
    let g_zero = *gid_map.get("zero").unwrap_or(&0);
    let g_zslash = *gid_map.get("zero.slash").unwrap_or(&g_zero);
    let mut sub1 = Buf::default();
    sub1.u16(2); // SingleSubstFormat2
    sub1.u16(8); // coverageOffset
    sub1.u16(1); // glyphCount
    sub1.u16(g_zslash);
    sub1.u16(1); // CoverageFormat1
    sub1.u16(1);
    sub1.u16(g_zero);

    let mut lkp1 = Buf::default();
    lkp1.u16(1); // LookupType 1 (Single)
    lkp1.u16(0);
    lkp1.u16(1);
    lkp1.u16(8);
    lkp1.bytes(&sub1.0);

    // ScriptList (DFLT -> dflt -> features 0, 1)
    let mut script_list = Buf::default();
    script_list.u16(1); // scriptCount
    script_list.tag("DFLT");
    script_list.u16(8); // scriptOffset
    // Script table at offset 8:
    script_list.u16(4); // defaultLangSysOffset
    script_list.u16(0); // langSysCount
    // LangSys at offset 12:
    script_list.u16(0); // lookupOrder
    script_list.u16(0xFFFF); // requiredFeatureIndex
    script_list.u16(2); // featureIndexCount
    script_list.u16(0); // calt
    script_list.u16(1); // zero

    // FeatureList (calt -> lookup 0, zero -> lookup 1)
    let mut feat_list = Buf::default();
    feat_list.u16(2);
    feat_list.tag("calt"); feat_list.u16(14);
    feat_list.tag("zero"); feat_list.u16(20);
    // Feature 0 at 14:
    feat_list.u16(0); feat_list.u16(1); feat_list.u16(0);
    // Feature 1 at 20:
    feat_list.u16(0); feat_list.u16(1); feat_list.u16(1);

    // LookupList
    let mut lkp_list = Buf::default();
    lkp_list.u16(2);
    lkp_list.u16(6);
    lkp_list.u16((6 + lkp0.len()) as u16);
    lkp_list.bytes(&lkp0.0);
    lkp_list.bytes(&lkp1.0);

    let mut b = Buf::default();
    b.u16(1); b.u16(0); // GSUB 1.0
    let s_off = 10u16;
    let f_off = s_off + script_list.len() as u16;
    let l_off = f_off + feat_list.len() as u16;
    b.u16(s_off);
    b.u16(f_off);
    b.u16(l_off);
    b.bytes(&script_list.0);
    b.bytes(&feat_list.0);
    b.bytes(&lkp_list.0);
    b.0
}

fn table_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0;
    while i < data.len() {
        let mut chunk = [0u8; 4];
        for k in 0..4 {
            if i + k < data.len() {
                chunk[k] = data[i + k];
            }
        }
        sum = sum.wrapping_add(u32::from_be_bytes(chunk));
        i += 4;
    }
    sum
}

pub fn build_variable_ttf(spec: FontSpec) -> Vec<u8> {
    let mut order: Vec<String> = vec![".notdef".to_string(), "space".to_string()];
    for name in spec.default_master.keys() {
        if name != ".notdef" && name != "space" {
            order.push(name.clone());
        }
    }
    let gid_map: BTreeMap<String, u16> = order
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), i as u16))
        .collect();

    let mut compiled = Vec::with_capacity(order.len());
    let mut glyf = Vec::new();
    let mut loca = Buf::default();
    let mut hmtx = Buf::default();
    let (mut max_pts, mut max_contours, mut max_adv) = (0u16, 0u16, 0u16);
    let (mut gx0, mut gy0, mut gx1, mut gy1) = (0i16, 0i16, 0i16, 0i16);

    for name in &order {
        let (adv, shape) = &spec.default_master[name];
        let cg = compile_shape(*adv, shape);
        let pts: u16 = cg.contours.iter().map(|c| c.len() as u16).sum();
        max_pts = max_pts.max(pts);
        max_contours = max_contours.max(cg.contours.len() as u16);
        max_adv = max_adv.max(cg.adv);
        if !cg.contours.is_empty() {
            gx0 = gx0.min(cg.bbox[0]);
            gy0 = gy0.min(cg.bbox[1]);
            gx1 = gx1.max(cg.bbox[2]);
            gy1 = gy1.max(cg.bbox[3]);
        }
        loca.u32(glyf.len() as u32);
        glyf.extend_from_slice(&encode_glyf_entry(&cg));
        hmtx.u16(cg.adv);
        hmtx.i16(cg.lsb);
        compiled.push(cg);
    }
    loca.u32(glyf.len() as u32);

    // head (54 bytes)
    let mut head = Buf::default();
    head.u32(0x0001_0000); // version
    head.fixed(0.2); // fontRevision
    head.u32(0); // checkSumAdjustment (patched at end)
    head.u32(0x5F0F_3CF5); // magicNumber
    head.u16(0x000B); // flags
    head.u16((UPM * GRID) as u16);
    head.u32(0); head.u32(0); // created
    head.u32(0); head.u32(0); // modified
    head.i16(gx0); head.i16(gy0); head.i16(gx1); head.i16(gy1);
    head.u16(0); // macStyle
    head.u16(8); // lowestRecPPEM
    head.i16(2); // fontDirectionHint
    head.i16(1); // indexToLocFormat = 32-bit
    head.i16(0); // glyphDataFormat

    // hhea (36 bytes)
    let mut hhea = Buf::default();
    hhea.u32(0x0001_0000);
    hhea.i16(g(LINE_ASC));
    hhea.i16(g(LINE_DESC));
    hhea.i16(0); // lineGap
    hhea.u16(max_adv);
    hhea.i16(gx0);
    hhea.i16(0);
    hhea.i16(gx1);
    hhea.i16(1); hhea.i16(0); hhea.i16(0);
    hhea.i16(0); hhea.i16(0); hhea.i16(0); hhea.i16(0);
    hhea.i16(0);
    hhea.u16(order.len() as u16);

    // maxp (32 bytes: 4-byte version + 14 u16 fields)
    let mut maxp = Buf::default();
    maxp.u32(0x0001_0000);
    maxp.u16(order.len() as u16);
    maxp.u16(max_pts);
    maxp.u16(max_contours);
    maxp.u16(0); maxp.u16(0);
    maxp.u16(2); maxp.u16(0); maxp.u16(0); maxp.u16(0); maxp.u16(0); maxp.u16(0); maxp.u16(0); maxp.u16(0); maxp.u16(0);

    // OS/2 v4 (96 bytes)
    let mut os2 = Buf::default();
    os2.u16(4); // version
    os2.i16(g(560)); // xAvgCharWidth
    os2.u16(400); // usWeightClass
    os2.u16(5); // usWidthClass
    os2.u16(0); // fsType (Installable)
    os2.i16(g(650)); os2.i16(g(600)); os2.i16(0); os2.i16(g(75));
    os2.i16(g(650)); os2.i16(g(600)); os2.i16(0); os2.i16(g(350));
    os2.i16(g(50)); os2.i16(g(300));
    os2.i16(0); // sFamilyClass
    os2.bytes(&[2, 11, 5, if spec.is_fixed_pitch { 9 } else { 3 }, 2, 2, 3, 2, 2, 4]); // PANOSE
    os2.u32(1); os2.u32(0); os2.u32(0); os2.u32(0); // ulUnicodeRange
    os2.tag("HASH"); // achVendID
    os2.u16(0x00C0); // fsSelection: REGULAR | USE_TYPO_METRICS
    os2.u16(0x0020); os2.u16(0x007E);
    os2.i16(g(LINE_ASC)); os2.i16(g(LINE_DESC)); os2.i16(0);
    os2.u16(g(LINE_ASC) as u16); os2.u16(g(-LINE_DESC) as u16);
    os2.u32(1); os2.u32(0); // ulCodePageRange
    os2.i16(g(528)); // sxHeight
    os2.i16(g(720)); // sCapHeight
    os2.u16(0); os2.u16(0x0020); os2.u16(3);

    let mut tables: BTreeMap<&'static str, Vec<u8>> = BTreeMap::new();
    tables.insert("OS/2", os2.0);
    tables.insert("cmap", build_cmap(&gid_map));
    tables.insert("fvar", build_fvar(&spec.axis));
    tables.insert("glyf", glyf);
    tables.insert("gvar", build_gvar(&order, &compiled, &spec.delta_masters));
    tables.insert("head", head.0);
    tables.insert("hhea", hhea.0);
    tables.insert("hmtx", hmtx.0);
    tables.insert("loca", loca.0);
    tables.insert("maxp", maxp.0);
    tables.insert("name", build_name(spec.family, spec.ps_name, spec.axis.name));
    tables.insert("post", build_post(&order, spec.is_fixed_pitch));
    if spec.include_ligatures {
        tables.insert("GSUB", build_gsub(&gid_map));
    }

    // Assemble SFNT container
    let num_tables = tables.len() as u16;
    let mut sr = 16u16;
    let mut es = 0u16;
    while sr * 2 <= num_tables * 16 {
        sr *= 2;
        es += 1;
    }
    let rs = num_tables * 16 - sr;

    let mut sfnt = Buf::default();
    sfnt.u32(0x0001_0000);
    sfnt.u16(num_tables);
    sfnt.u16(sr);
    sfnt.u16(es);
    sfnt.u16(rs);

    let mut offset = 12 + tables.len() * 16;
    let mut head_offset = 0usize;
    let mut ordered_data = Vec::new();
    for (tag, data) in tables {
        let len = data.len() as u32;
        let csum = table_checksum(&data);
        if tag == "head" {
            head_offset = offset;
        }
        sfnt.tag(tag);
        sfnt.u32(csum);
        sfnt.u32(offset as u32);
        sfnt.u32(len);
        let padded_len = (data.len() + 3) & !3;
        offset += padded_len;
        ordered_data.push(data);
    }
    for data in ordered_data {
        sfnt.bytes(&data);
        sfnt.pad4();
    }

    let full_sum = table_checksum(&sfnt.0);
    let adj = 0xB1B0_AFBAu32.wrapping_sub(full_sum);
    sfnt.0[head_offset + 8..head_offset + 12].copy_from_slice(&adj.to_be_bytes());
    sfnt.0
}
