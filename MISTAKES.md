# Mistakes log

Every way the Neue Hash font and site went wrong, what caused it, and what now guards against it.
Updated each time feedback comes in. Newest entries at the bottom of each section.

## Process

| # | What went wrong | Cause | Guard now |
|---|---|---|---|
| P1 | Pushed site changes without UI testing; a misaligned baseline grid shipped. | Checked files, not the rendered page. | Recorded desktop + mobile UI test before every push. |
| P2 | Judged glyph quality by eye on whole-letter screenshots and called glyphs clean that were not. | A 3-unit step is under a pixel at that size. | `tools/check.sh`: outline linter, step detector, thickness and outlier checks, zoomed join sheets. |
| P3 | Linter thresholds were tuned to stop false alarms and so hid real 2-4 unit steps (`e`, `y`, `t`). | Ignored everything under ~4 units. | Separate step detector (`tools/find_steps.py`) for short offset edges. |
| P4 | Only letters and digits were checked; `@ & * #` and other symbols shipped malformed or unchecked. | Check scope was A-Z a-z 0-9. | All 94 printable characters are linted and shown in the site inspector. |
| P5 | Only Mono was linted; Sans and Serif inherited defects unseen. | Assumed shared engine meant shared quality. | Steps, outliers and thickness run on Mono, Sans and Serif. |
| P6 | Fixed glyphs one at a time as they were reported instead of fixing the class. | Treated each report as an isolated bug. | For each report, find every glyph built the same way and fix all of them; add a detector. |
| P7 | Tested only in Chrome on Linux; a macOS rendering notch on `i` was invisible to every check. | Single test platform. | Overlap flag set on all glyphs; still no macOS test in the loop (open). |
| P8 | Replied "good eye" to defect reports instead of owning that the checks had missed them. | - | Say what was missed and why. |
| P9 | Copied a section layout from another foundry's site. | Borrowed a reference too literally. | Site sections and logo are original; nothing copied. |
| P10 | Exposed internal design-decision names ("Swiss Squircle", "Soft Cut") in public copy. | Working vocabulary leaked into the page. | Public copy describes the font, not how it was made. |

## Engine and construction

| # | What went wrong | Cause | Guard now |
|---|---|---|---|
| E1 | Variable weight did nothing in the browser. | `gvar.sharedTuplesOffset` was 0, so Chrome dropped the table. | Fixed in `ttf.rs`; UI test moves the weight slider. |
| E2 | Pixel glyphs rendered as garbage. | Bitmap rows were flattened into one string in the Rust port. | Fixed in `pixel.rs`. |
| E3 | Every curve looked faceted / jagged. | Cubic-to-quadratic conversion broke tangent continuity; points snapped to a 1000-unit grid. | C1 conversion; 4x finer output grid. |
| E4 | Corners and stroke ends were small bulges. | Fillet construction. | Flat cut with two exact rounded corners. |
| E5 | Steps and notches wherever two pieces meet. | Glyphs are separate overlapping pieces (stem + curve + bar) with curves drawn thinner than stems. | Pieces share exact edges; step detector. Root construction is still piecewise (open). |
| E6 | Proportional `m` was the mono `m` stretched sideways, which fattened stems and closed Bold counters. | `scale_x` used to derive Sans widths. | Sans/Serif `m` drawn at its own width with unscaled stems. Other stretched glyphs (`M W w @ %`) not yet redrawn (open). |
| E7 | Serif is the Sans with slab rectangles attached; slabs were sized from the nominal stem, not the glyph's real stems. | Serifs added from the bounding box only. | `m` fixed; Serif still needs its own drawing pass (open). |
| E8 | Vertical metrics: ascender letters `b d f h k l` rose to 758, above the 720 cap height, and round overshoot was 14 top and bottom. Changed on request to follow the JetBrains Mono approach. | Ascender = cap height 720; overshoot 10. Old values: `ASC = 758`, `OV = 14`. The `i`/`j` dots still sit above cap height (768 at Regular). |

## Glyphs

| # | Glyph(s) | What went wrong | Status |
|---|---|---|---|
| G1 | `K k` | Odd junction step. | Fixed. |
| G2 | `2` | Glitch/kink mid-stroke. | Fixed. |
| G3 | `g` | Ear and neck detached from the bowl; ear read as an accent. | Fixed. |
| G4 | `#` | Stems leaned only ~3 degrees, so they stair-stepped at small sizes; merged in Bold. | Fixed. |
| G5 | `e` | Bowl and crossbar ended at different x, leaving a step. | Fixed. |
| G6 | `y` (also `v w x k Y`) | Step where the short arm meets the long diagonal. | Fixed. |
| G7 | `t f j` | Step where stem meets the curved foot/hook. | Fixed. |
| G8 | `a s` | Terminals cut before the curve finished its turn; looked chopped. | Fixed. |
| G9 | `@ & *` | Badly malformed; no check covered them. | Redrawn. |
| G10 | `i` (300) | Notch where serif meets stem on macOS; hidden in the inspector because it showed merged outlines. | Drawn as one piece; overlap flag set. Unconfirmed on macOS. |
| G11 | `^`, arrow and chevron ligatures | Two-pointed tips. | Single mitred contour; `lint_shared_tips.py`. |
| G12 | `\|>` `=>` | Corners poking past the bar; square stubs inside the arrowhead. | Fixed. |
| G13 | `h n u` | Arch apex skewed right (57% across at Regular, 62% at Bold; references 50-56%). | Fixed (52-54%). |
| G14 | Serif Bold `m` | Slabs filled the counters and joined the middle stem; right counter pinched; middle stem had no serif. | Fixed: three slabs sized to the real stems. |
| G15 | Bold `B c e 5 6` | Kinks or seams at Bold. | Open. |
| G16 | Mono Bold `m` | Counters very tight in the fixed cell. | Open. |
| G17 | `y` | Tail was a straight diagonal with a flat cut, stiff next to the curved `g` and `j`. A first fix (tail bent 16 degrees, thinned to 70%) was not what was wanted. | Fixed: tail turns into a short, slightly thinner foot on the descender line. |

## Website

| # | What went wrong | Status |
|---|---|---|
| W1 | Baseline grid in the four-voice section misaligned. | Fixed. |
| W2 | Descenders `g p q` clipped in the editable hero; zero toggle label inverted. | Fixed. |
| W3 | Compare page: landed at the bottom on mobile; overlay drawn before the reference font loaded. | Fixed. |
| W4 | No favicon; then a plain centred `#` that was a weak logo. | Replaced with the oversized cropped hash. |
| W5 | Hero guide lines at fixed percentages, so text hovered above the 0 line. | Placed from real font metrics. |
| W6 | Voice tabs had different font sizes (Serif 15px, Pixel 12px). | All 13px. |
| W7 | Compare was a red text link in the hero and muted text in the header; Download was outlined. | Compare outlined button, Download filled. |
| W8 | Hero caret was decoration only: a fake bar that vanished on click and handed over to the browser cursor. Its red ghost was twice as wide as the bar and it was taller than the caps. | One real caret at the insertion point; ghost same width. |
| W9 | Custom caret pinned to the right edge when the text was scrolled, sat 4px right of the insertion point, then overlapped the previous letter; a 6px bar cannot fit the 2-4px gaps between hero letters, and it crosses Serif slabs. | Hides when off-screen, centred in the gap, narrowed to 0.025em, snapped to device pixels, and shortened in Serif to sit between the slabs. Clear of every measured letter pair at 1280 and 390. |
| W10 | Glyph inspector showed the Mono outline whichever voice was selected, so Sans/Serif outlines could not be inspected. | Inspector loads a per-voice outline set. Pixel still falls back to Mono. |
| W11 | Composition sheet ("sharing one vertical grid"): the Serif headline floated about 2px above the red rhythm lines, because each block was nudged onto the grid with a hand-tuned pixel offset. Same class of error as W5. | Every text block in the sheet is seated on the lines from its real font size and line height, and re-seated on resize, edit and weight change. |
| W12 | Hero: a blank pixel row between the bottom of the letters and the 0 line. The line was placed from a computed baseline, not the rendered one, and not snapped to device pixels. In the font, `t` ended 0.75 units above the baseline. | Lines are placed from the measured baseline and snapped to device pixels so they touch the ink at 0, x-height and cap height; `t` now ends exactly at 0, like every other flat-bottomed glyph. In Pixel the guides follow the ink as ELSH changes, and its x-height label was wrong (500, real 490). Open: the `t` change trips a 1.6° kink flag at Mono Bold. |
| W13 | Inspector frame cut off the Bold `i`/`j` dots (801 units, frame ended at 800). | Frame extended to 840. |

Process addendum: P-push | Pushed and deployed the caret (v26) while the UI test still reported spacing failures, against the rule to test before pushing. | Push only after the latest test run passes or the user accepts the listed failures. |
