#!/usr/bin/env python3
"""Render the linter's per-glyph SVG overlays into one PNG contact sheet.
Usage: lint_sheet.py SVG_DIR OUT.png [cols]"""
import glob, os, subprocess, sys
src, out = sys.argv[1], sys.argv[2]
cols = int(sys.argv[3]) if len(sys.argv) > 3 else 4
files = sorted(glob.glob(os.path.join(src, "*.svg")))
cell = 900
rows = (len(files) + cols - 1) // cols
html = "<body style='margin:0;display:grid;grid-template-columns:repeat(%d,%dpx)'>%s</body>" % (
    cols, cell, "".join("<img src='file://%s' width=%d height=%d>" % (os.path.abspath(f), cell, cell) for f in files))
page = os.path.join(src, "sheet.html")
open(page, "w").write(html)
chrome = os.environ.get("CHROME", os.path.expanduser("~/.local/bin/google-chrome"))
subprocess.run([chrome, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                "--window-size=%d,%d" % (cols * cell, rows * cell),
                "--screenshot=" + os.path.abspath(out), "file://" + os.path.abspath(page)],
               check=True, stderr=subprocess.DEVNULL)
print(out)
