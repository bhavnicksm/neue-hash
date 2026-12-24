#!/bin/sh
# Rebuild the fonts and lint Mono at all three weight masters.
cd "$(dirname "$0")/.." || exit 1
(cd engine && cargo run --release 2>&1 | grep -E "^(warning|error)" )
for w in 300 400 700; do
  echo "== wght $w"
  python3 tools/lint_outlines.py "fonts/NeueHash-Mono[wght].ttf" --wght $w --quiet --json /tmp/lint_$w.json 2>/dev/null
done
python3 tools/export_xray.py "fonts/NeueHash-Mono[wght].ttf" fonts/xray.json 2>/dev/null
