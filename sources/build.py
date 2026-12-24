"""Compile the Neue Code Superfamily + Pixel into Variable TrueType (.ttf + .woff2).

Outputs 4 variable fonts sharing identical vertical metrics:
  1. NeueCode-Mono[wght].woff2   (wght 300-700, 560 UPM cell, full IDE calt ligatures)
  2. NeueCode-Sans[wght].woff2   (wght 300-700, proportional Swiss squircle + soft terminals)
  3. NeueCode-Serif[wght].woff2  (wght 300-700, editorial contrast + soft serifs)
  4. NeueCode-Pixel[ELSH].woff2  (ELSH 0-100: Square -> Circle -> Grid -> Diamond)
"""
import os
import shutil
import sys
import tempfile
import numpy as np
from fontTools.cu2qu import curves_to_quadratic
from fontTools.designspaceLib import AxisDescriptor, DesignSpaceDocument, InstanceDescriptor, SourceDescriptor
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.otlLib.builder import buildStatTable
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.varLib import build as build_variable

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from geometry import ASC, CAP, DESC, UPM, XH, reverse_contour, signed_area
from glyphs import build_master_glyphs
from superfamily import build_pixel_grid_cache, build_pixel_master, build_sans_glyphs, build_serif_glyphs

LINE_ASC, LINE_DESC = 940, -260
VERSION = "2.000"

# Weight masters: (weight, vertical_stem, horizontal_bar, style_name)
# ~12% optical contrast (Helvetica evenness, DNA #7)
MASTERS = [
    (300, 56.0, 49.0, "Light"),
    (400, 78.0, 69.0, "Regular"),
    (700, 132.0, 114.0, "Bold"),
]

# Pixel ELSH masters: (elsh_value, style_name)
PIXEL_MASTERS = [
    (0, "Square"),
    (33, "Circle"),
    (66, "Grid"),
    (100, "Diamond"),
]

# Unicode mapping for ASCII 32..126
ASCII_MAP = {
    32: 'space', 33: 'exclam', 34: 'quotedbl', 35: 'numbersign', 36: 'dollar',
    37: 'percent', 38: 'ampersand', 39: 'quotesingle', 40: 'parenleft', 41: 'parenright',
    42: 'asterisk', 43: 'plus', 44: 'comma', 45: 'hyphen', 46: 'period', 47: 'slash',
    48: 'zero', 49: 'one', 50: 'two', 51: 'three', 52: 'four',
    53: 'five', 54: 'six', 55: 'seven', 56: 'eight', 57: 'nine',
    58: 'colon', 59: 'semicolon', 60: 'less', 61: 'equal', 62: 'greater',
    63: 'question', 64: 'at',
    91: 'bracketleft', 92: 'backslash', 93: 'bracketright', 94: 'asciicircum',
    95: 'underscore', 96: 'grave', 123: 'braceleft', 124: 'bar',
    125: 'braceright', 126: 'asciitilde',
}
for code in range(65, 91):
    ASCII_MAP[code] = chr(code)
for code in range(97, 123):
    ASCII_MAP[code] = chr(code)

# Full IDE ligature set (DNA #3) + slashed-zero alternate toggle (DNA #4)
FEA_MONO = """
languagesystem DFLT dflt;
languagesystem latn dflt;

feature zero {
    sub zero by zero.slash;
} zero;

feature calt {
    sub exclam equal equal by strict_not_equal;
    sub equal equal equal by strict_equal;
    sub less hyphen greater by arrow_both;
    sub period period period by ellipsis_lig;
    sub exclam equal by not_equal;
    sub equal equal by equal_equal;
    sub hyphen greater by arrow_right;
    sub less hyphen by arrow_left;
    sub equal greater by fat_arrow_right;
    sub less equal by less_equal;
    sub greater equal by greater_equal;
    sub colon colon by colon_colon;
    sub bar greater by pipe_greater;
    sub plus plus by plus_plus;
    sub hyphen hyphen by hyphen_hyphen;
    sub period period by period_period;
    sub bar bar by bar_bar;
    sub slash slash by slash_slash;
} calt;
"""


def _compatible_tt_glyphs(shapes, glyph_name):
    """Convert same-topology cubic shapes across all masters to compatible TrueType glyphs."""
    pens = [TTGlyphPen(None) for _ in shapes]
    n_contours = {len(s) for s in shapes}
    if len(n_contours) != 1:
        raise ValueError(f"{glyph_name}: contour count mismatch {n_contours}")

    for contour_tuple in zip(*shapes):
        normalized = []
        for start, segs, is_hole in contour_tuple:
            area = signed_area(start, segs)
            need_ccw = is_hole
            if (need_ccw and area < 0) or (not need_ccw and area > 0):
                start, segs = reverse_contour(start, segs)
            normalized.append((start, segs))

        seg_lens = {len(segs) for _, segs in normalized}
        if len(seg_lens) != 1:
            raise ValueError(f"{glyph_name}: segment count mismatch {seg_lens}")

        cur = [np.array(start, float) for start, _ in normalized]
        closed = all(
            np.allclose(segs[-1][-1], start, atol=0.5)
            for start, segs in normalized
        )

        for pen, (start, _) in zip(pens, normalized):
            pen.moveTo((round(start[0]), round(start[1])))

        n_segs = len(normalized[0][1])
        for i in range(n_segs):
            gs = [segs[i] for _, segs in normalized]
            is_last = i == n_segs - 1
            if len(gs[0]) == 3:
                cubics = []
                for c, g, (st, _) in zip(cur, gs, normalized):
                    end_pt = tuple(st) if (is_last and closed) else tuple(g[2])
                    cubics.append([tuple(c), tuple(g[0]), tuple(g[1]), end_pt])
                quads = curves_to_quadratic(cubics, [0.9] * len(cubics))
                for pen, q in zip(pens, quads):
                    pen.qCurveTo(*[(round(px), round(py)) for px, py in q[1:]])
            elif not (is_last and closed):
                for pen, g in zip(pens, gs):
                    pen.lineTo((round(g[0][0]), round(g[0][1])))
            cur = [np.array(g[-1], float) for g in gs]

        for pen in pens:
            pen.closePath()

    return [pen.glyph() for pen in pens]


def _compile_variable_family(
    out_dir,
    family_name,
    file_prefix,
    master_specs,
    master_maps,
    axis_tag,
    axis_name,
    axis_min,
    axis_default,
    axis_max,
    instances,
    is_mono=False,
    fea_code=None,
):
    glyph_order = list(master_maps[0].keys())
    cmap = {cp: gname for cp, gname in ASCII_MAP.items() if gname in master_maps[0]}

    tt_glyphs_per_master = [{} for _ in master_specs]
    metrics_per_master = [{} for _ in master_specs]

    for name in glyph_order:
        shapes = [m[name][1] for m in master_maps]
        advs = [m[name][0] for m in master_maps]
        tt_glyphs = _compatible_tt_glyphs(shapes, f"{file_prefix}:{name}")
        for idx, (tt_g, adv) in enumerate(zip(tt_glyphs, advs)):
            tt_glyphs_per_master[idx][name] = tt_g
            tt_g.recalcBounds(None)
            lsb = getattr(tt_g, 'xMin', 0) if tt_g.numberOfContours > 0 else 0
            metrics_per_master[idx][name] = (int(adv), int(lsb))

    with tempfile.TemporaryDirectory() as tmpdir:
        ds = DesignSpaceDocument()
        ds.addAxis(AxisDescriptor(
            tag=axis_tag,
            name=axis_name,
            minimum=axis_min,
            default=axis_default,
            maximum=axis_max,
        ))
        for val, label in instances:
            ds.addInstance(InstanceDescriptor(
                familyName=family_name,
                styleName=label,
                location={axis_name: val},
            ))

        for idx, (axis_val, style) in enumerate(master_specs):
            fb = FontBuilder(UPM, isTTF=True)
            fb.setupGlyphOrder(glyph_order)
            fb.setupCharacterMap(cmap)
            fb.setupGlyf(tt_glyphs_per_master[idx])
            fb.setupHorizontalMetrics(metrics_per_master[idx])
            fb.setupHorizontalHeader(ascent=LINE_ASC, descent=LINE_DESC)
            fb.setupNameTable({
                "familyName": family_name,
                "styleName": style,
                "uniqueFontIdentifier": f"{VERSION};NHSH;{file_prefix}-{style}",
                "fullName": f"{family_name} {style}",
                "version": f"Version {VERSION}",
                "psName": f"{file_prefix}-{style}",
                "copyright": "Copyright 2026 MinHash / Neue Hash Authors. SIL Open Font License 1.1.",
            })
            wght_class = int(axis_val) if axis_tag == "wght" else 400
            is_bold = (axis_tag == "wght" and axis_val >= 700)
            fb.setupOS2(
                sTypoAscender=LINE_ASC,
                sTypoDescender=LINE_DESC,
                sTypoLineGap=0,
                usWinAscent=LINE_ASC,
                usWinDescent=abs(LINE_DESC),
                sxHeight=XH,
                sCapHeight=CAP,
                usWeightClass=wght_class,
                fsSelection=(1 << 5) if is_bold else ((1 << 6) if wght_class == 400 else 0),
                panose={
                    "bFamilyType": 2, "bSerifStyle": 11, "bWeight": 5,
                    "bProportion": 9 if is_mono else 3,
                    "bContrast": 2, "bStrokeVariation": 2, "bArmStyle": 3,
                    "bLetterForm": 2, "bMidline": 2, "bXHeight": 4,
                },
            )
            if is_bold:
                fb.font["head"].macStyle |= 1
            fb.setupPost(isFixedPitch=1 if is_mono else 0, underlinePosition=-100, underlineThickness=60)
            fb.setupMaxp()
            if fea_code:
                addOpenTypeFeaturesFromString(fb.font, fea_code)

            m_path = os.path.join(tmpdir, f"{file_prefix}-{style}.ttf")
            fb.font.save(m_path)
            ds.addSource(SourceDescriptor(
                path=m_path,
                familyName=family_name,
                styleName=style,
                location={axis_name: axis_val},
            ))

        vf, _, _ = build_variable(ds)
        buildStatTable(vf, [{
            "tag": axis_tag,
            "name": axis_name,
            "values": [
                {"value": val, "name": label, **({"flags": 0x2} if val == axis_default else {})}
                for val, label in instances
            ],
        }])

        vf_ttf = os.path.join(out_dir, f"{file_prefix}[{axis_tag}].ttf")
        vf_woff2 = os.path.join(out_dir, f"{file_prefix}[{axis_tag}].woff2")
        vf.save(vf_ttf)
        vf.flavor = "woff2"
        vf.save(vf_woff2)
        print(f"Built {family_name:<16} ({len(glyph_order):>3} glyphs) -> {os.path.basename(vf_woff2)} ({os.path.getsize(vf_woff2):,} B)")
        return vf_ttf, vf_woff2


def build_all(out_dir):
    os.makedirs(out_dir, exist_ok=True)
    wght_specs = [(w, s) for w, _, _, s in MASTERS]
    wght_instances = [(300, "Light"), (400, "Regular"), (500, "Medium"), (600, "SemiBold"), (700, "Bold")]

    # 1. Neue Hash Mono (560 UPM, soft-rounded Swiss squircle, full IDE ligatures)
    mono_maps = [build_master_glyphs(v, h) for _, v, h, _ in MASTERS]
    mono_ttf, mono_woff2 = _compile_variable_family(
        out_dir, "Neue Hash Mono", "NeueHash-Mono", wght_specs, mono_maps,
        "wght", "Weight", 300, 400, 700, wght_instances, is_mono=True, fea_code=FEA_MONO,
    )
    shutil.copyfile(mono_ttf, os.path.join(out_dir, "NeueHash[wght].ttf"))
    shutil.copyfile(mono_woff2, os.path.join(out_dir, "NeueHash[wght].woff2"))

    # 2. Neue Hash Sans (proportional, matched vertical metrics)
    sans_maps = [build_sans_glyphs(v, h) for _, v, h, _ in MASTERS]
    _compile_variable_family(
        out_dir, "Neue Hash Sans", "NeueHash-Sans", wght_specs, sans_maps,
        "wght", "Weight", 300, 400, 700, wght_instances, is_mono=False,
    )

    # 3. Neue Hash Serif (editorial contrast + soft serifs, matched vertical metrics)
    serif_maps = [build_serif_glyphs(v, h) for _, v, h, _ in MASTERS]
    _compile_variable_family(
        out_dir, "Neue Hash Serif", "NeueHash-Serif", wght_specs, serif_maps,
        "wght", "Weight", 300, 400, 700, wght_instances, is_mono=False,
    )

    # 4. Neue Hash Pixel (variable ELSH axis: Square -> Circle -> Grid -> Diamond)
    grid_cache = build_pixel_grid_cache()
    pixel_maps = [build_pixel_master(grid_cache, elsh) for elsh, _ in PIXEL_MASTERS]
    _compile_variable_family(
        out_dir, "Neue Hash Pixel", "NeueHash-Pixel", PIXEL_MASTERS, pixel_maps,
        "ELSH", "Element Shape", 0, 0, 100, PIXEL_MASTERS, is_mono=True,
    )


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    build_all(os.path.join(root, "fonts"))
