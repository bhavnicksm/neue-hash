#!/bin/sh
# Rebuild the fonts and lint Mono at all three weight masters.
cd "$(dirname "$0")/.." || exit 1
(cd engine && cargo run --release 2>&1 | grep -E "^(warning|error)" )
for w in 300 400 700; do
  echo "== wght $w"
  python3 tools/lint_outlines.py "fonts/NeueHash-Mono[wght].ttf" --wght $w --quiet --json /tmp/lint_$w.json 2>/dev/null
done
python3 tools/export_xray.py "fonts/NeueHash-Mono[wght].ttf" fonts/xray.json 2>/dev/null
python3 tools/export_xray.py "fonts/NeueHash-Sans[wght].ttf" fonts/xray-sans.json 2>/dev/null
python3 tools/export_xray.py "fonts/NeueHash-Serif[wght].ttf" fonts/xray-serif.json 2>/dev/null

# short offset steps, shape outliers and thickness clots, all three voices
for voice in Mono Sans Serif; do
  f="fonts/NeueHash-$voice[wght].ttf"
  echo "== $voice steps"; python3 tools/find_steps.py "$f" 2>/dev/null
  for w in 300 400 700; do
    echo "== $voice $w outliers / thickness"
    python3 tools/outliers.py "$f" $w 2>/dev/null | grep OUTLIER
    python3 tools/thickness.py "$f" $w 2>/dev/null | tail -n +2
  done
done
echo "== shared tips"; python3 tools/lint_shared_tips.py engine/src/glyphs.rs
