#!/usr/bin/env python3
"""Flag two seg_stroke() calls that share an endpoint: each has its own square cap,
so the shared tip renders as two points. Use chevron() for those."""
import re, sys
src = open(sys.argv[1] if len(sys.argv) > 1 else "engine/src/glyphs.rs").read().split("\n")
def args(a):
    r, d, cur = [], 0, ""
    for ch in a:
        d += ch == "("; d -= ch == ")"
        if ch == "," and d == 0: r.append(cur.strip()); cur = ""
        else: cur += ch
    return r + [cur.strip()]
calls = []
for n, line in enumerate(src, 1):
    m = re.search(r"seg_stroke\((.*)\)", line)
    if m:
        a = args(m.group(1))
        if len(a) >= 5: calls.append((n, (a[0], a[1]), (a[2], a[3])))
bad = 0
for i, (n1, a1, b1) in enumerate(calls):
    for n2, a2, b2 in calls[i + 1:]:
        if n2 - n1 < 12 and {a1, b1} & {a2, b2}:
            print(f"shared tip: lines {n1} and {n2}"); bad += 1
print("shared seg_stroke tips:", bad)
sys.exit(1 if bad else 0)
