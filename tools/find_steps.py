"""Find small steps: two near-parallel long edges joined by a short run that offsets them sideways."""
import sys, math, string
sys.path.insert(0, "tools")
from lint_outlines import load, analyse

CHARS = string.ascii_letters + string.digits + "#+-=<>/\\|!?@$%^&*()[]{};:,.'\"~_`"
S = 4.0

def tan(seg, end):
    p0, c, p1 = seg
    pts = [p0, *c, p1]
    a, b = (pts[-2], pts[-1]) if end else (pts[0], pts[1])
    d = (b[0] - a[0], b[1] - a[1]); n = math.hypot(*d) or 1
    return d[0] / n, d[1] / n

def chord(s): return math.hypot(s[2][0] - s[0][0], s[2][1] - s[0][1]) / S

def steps(font, ch):
    out = []
    for c in analyse(font, ch)["uni"]:
        n = len(c)
        long = [i for i in range(n) if chord(c[i]) > 30]
        for k, i in enumerate(long):
            j = long[(k + 1) % len(long)]
            gap = (j - i - 1) % n
            if gap == 0 or len(long) < 2: continue
            run = sum(chord(c[(i + 1 + m) % n]) for m in range(gap))
            if run > 25: continue
            ta, tb = tan(c[i], True), tan(c[j], False)
            ang = math.degrees(math.acos(max(-1, min(1, ta[0] * tb[0] + ta[1] * tb[1]))))
            if ang > 15: continue
            a, b = c[i][2], c[j][0]
            off = abs((b[0] - a[0]) * ta[1] - (b[1] - a[1]) * ta[0]) / S
            if off > 0.5: out.append((round(a[0] / S), round(a[1] / S), round(off, 1), round(ang)))
    return out

if __name__ == "__main__":
    path = sys.argv[1]
    for w in (300, 400, 700):
        f = load(path, w)
        cmap = f.getBestCmap()
        for ch in CHARS:
            if ord(ch) not in cmap: continue
            try: r = steps(f, ch)
            except Exception as e: r = [("err", str(e)[:40])]
            if r: print(w, ch, r)
