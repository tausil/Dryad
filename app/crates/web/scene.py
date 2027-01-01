"""Draws scene.html, the sky behind the map: python scene.py

Plain geometry only. Colours are CSS classes in style.css, so the same drawing works by day and night.
Parts that move while the page loads are separate layers, which keeps the motion smooth.
"""
import math
import random
from pathlib import Path

W, H = 1440, 900
out = []
rnd = random.Random(7)


def add(s):
    out.append(s)


def n(v):
    return f"{v:.1f}".rstrip("0").rstrip(".")


def poly(points, cls):
    add(f'<path class="{cls}" d="M{"L".join(f"{n(x)} {n(y)}" for x, y in points)}Z"/>')


def onto(quad):
    """Map a unit square onto a four-sided face, in perspective."""
    (x0, y0), (x1, y1), (x2, y2), (x3, y3) = quad
    dx1, dx2, sx = x1 - x2, x3 - x2, x0 - x1 + x2 - x3
    dy1, dy2, sy = y1 - y2, y3 - y2, y0 - y1 + y2 - y3
    d = dx1 * dy2 - dx2 * dy1
    g, h = (sx * dy2 - dx2 * sy) / d, (dx1 * sy - sx * dy1) / d
    a, b = x1 - x0 + g * x1, x3 - x0 + h * x3
    e, f = y1 - y0 + g * y1, y3 - y0 + h * y3
    return lambda u, v: ((a * u + b * v + x0) / (g * u + h * v + 1), (e * u + f * v + y0) / (g * u + h * v + 1))


def face(quad, cls, rows, cols, top=.1, bottom=.96, panes=3, glass="glass"):
    at = onto(quad)
    poly(quad, cls)
    step = (bottom - top) / rows
    for r in range(rows):
        for c in range(cols):
            u0, u1 = (c + .1) / cols, (c + .9) / cols
            v0, v1 = top + r * step, top + (r + .66) * step
            poly([at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)], glass + (" lit" if rnd.random() < .3 else ""))
            bars = "".join("M%s %sL%s %s" % (*map(n, at(u0 + (u1 - u0) * k / panes, v0)), *map(n, at(u0 + (u1 - u0) * k / panes, v1)))
                           for k in range(1, panes))
            add(f'<path class="bar-line" d="{bars}"/>')


def cloud(x, y, size, cls="cloud"):
    """Round puffs on a flat base."""
    puffs = [(-1.5, -.1, .55), (-.8, -.45, .75), (.1, -.75, 1), (1, -.4, .8), (1.75, -.08, .5)]
    add(f'<g class="{cls}">' + "".join(
        f'<circle cx="{n(x + a * size)}" cy="{n(y + b * size)}" r="{n(r * size)}"/>' for a, b, r in puffs)
        + f'<rect x="{n(x - 2.05 * size)}" y="{n(y - .5 * size)}" width="{n(4.3 * size)}" height="{n(.95 * size)}" rx="{n(.45 * size)}"/></g>')


def tree(x, y, size):
    add(f'<path class="trunk" d="M{x} {y + size * 1.6}V{n(y + size * .2)}M{x} {n(y + size * .8)}L{n(x - size * .45)} {n(y + size * .2)}'
        f'M{x} {n(y + size * .6)}L{n(x + size * .42)} {n(y + size * .1)}"/>')
    for cls, dy, k in (("leaf-low", .14, 1), ("leaf", 0, .96), ("leaf-top", -.3, .6)):
        pts = []
        for i in range(26):
            a = i / 26 * math.tau
            r = size * k * (1 + .07 * (i % 2) + rnd.uniform(-.04, .05))
            pts.append((x + r * math.cos(a) * 1.05, y + size * dy + r * math.sin(a) * .78))
        mid = [((p[0] + q[0]) / 2, (p[1] + q[1]) / 2) for p, q in zip(pts, pts[1:] + pts[:1])]
        d = f"M{n(mid[-1][0])} {n(mid[-1][1])}" + "".join(f"Q{n(p[0])} {n(p[1])} {n(m[0])} {n(m[1])}" for p, m in zip(pts, mid))
        add(f'<path class="{cls}" d="{d}Z"/>')


def turbine(x, y, size):
    add(f'<path class="steel" d="M{n(x - size * .035)} {y}L{n(x - size * .07)} {H}H{n(x + size * .07)}L{n(x + size * .035)} {y}Z"/>')
    blade = f"M0 0C{n(size * .09)} {n(-size * .12)} {n(size * .07)} {n(-size * .3)} 0 {n(-size)}C{n(-size * .03)} {n(-size * .5)} {n(-size * .05)} {n(-size * .2)} 0 0Z"
    add(f'<g transform="translate({x} {y})"><g class="blades">' + "".join(
        f'<path class="blade" transform="rotate({a})" d="{blade}"/>' for a in (20, 140, 260))
        + f'</g><circle class="blade" r="{n(size * .055)}"/></g>')


def waves(top, bottom, count):
    d = ""
    for k in range(count):
        t = k / (count - 1)
        pts = [(x, (1 - t) * top(x) + t * bottom(x)) for x in range(-20, W + 60, 60)]
        d += "M" + "L".join(f"{x} {y:.0f}" for x, y in pts[:1])
        for (x0, y0), (x1, y1) in zip(pts[1:], pts[2:]):
            d += f"Q{x0} {y0:.0f} {n((x0 + x1) / 2)} {(y0 + y1) / 2:.0f}"
    add(f'<path class="wave" d="{d}"/>')


def layer(name):
    add(("</svg>\n" if len(out) > 1 else "")
        + f'<svg class="{name}" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMax slice">')


add('<div id="scene" aria-hidden="true">')
layer("air")
add('<defs><clipPath id="globe"><circle cx="1262" cy="128" r="190"/></clipPath>'
    '<linearGradient id="trail" x1="0" x2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff"/></linearGradient></defs>')
waves(lambda x: 150 + 70 * math.sin(x / 210 + .4), lambda x: 380 + 120 * math.sin(x / 290 + 2.4), 17)
waves(lambda x: 420 + 60 * math.sin(x / 260 + 1), lambda x: 560 + 90 * math.sin(x / 190 + 3.3), 11)

# Globe
add('<g clip-path="url(#globe)"><circle class="sea" cx="1262" cy="128" r="190"/>'
    '<path class="land" d="M1096 60c34-52 92-74 128-62 22 8 8 30 30 38 26 8 40 30 22 50-20 22-46 12-58 34-10 20 20 30 12 54-10 28-40 20-52 48-10 24-34 10-44-16-14-36-52-80-38-146z"/>'
    '<path class="land" d="M1322 30c40-20 110 0 140 60 24 60 6 120-30 150-26 18-44-2-46-34-2-26-28-30-44-48-20-24 4-44-10-70-12-22-36-46-10-58z"/>'
    '<path class="land" d="M1214 262c30-14 66-8 84 12 12 16-14 50-48 50s-62-46-36-62z"/>'
    '<path class="grid-line" d="M1262-62V318M1072 128H1452M1092 44q170 46 340 0M1092 212q170-46 340 0"/>'
    '<ellipse class="grid-line" cx="1262" cy="128" rx="92" ry="190"/><ellipse class="grid-line" cx="1262" cy="128" rx="156" ry="190"/></g>'
    '<circle class="rim" cx="1262" cy="128" r="190"/>')
# Loose shapes in the air
add('<path class="hex" d="M886 92l44 12 12 44-32 32-44-12-12-44z"/><circle class="bubble" cx="826" cy="74" r="46"/>'
    '<circle class="bubble" cx="980" cy="196" r="15"/><circle class="bubble" cx="1016" cy="170" r="8"/>')
# Plane and its trail
layer("plane")
add('<g transform="translate(610 150) rotate(-7)"><path d="M-760 5H-46V9H-760Z" fill="url(#trail)"/>'
    '<path class="jet" d="M52 7C50 2 42 0 32 0H10L-12-22H-22L-10 0H-32L-42-10H-50L-44 5C-44 11-38 14-30 14H-8L-20 34H-10L12 14H36C46 14 52 12 52 7Z"/></g>')

layer("clouds")
cloud(250, 640, 92, "cloud far")
cloud(900, 690, 84, "cloud far")
# Television tower
layer("ground")
add('<path class="steel" d="M425 196h4l3 92h-10zM410 360l8-76h18l8 76zM398 900l14-470h30l14 470z"/><circle class="steel" cx="427" cy="392" r="44"/>'
    '<path class="band" d="M384 384h86v16h-86z"/><circle class="steel" cx="427" cy="292" r="13"/>')
turbine(610, 452, 150)
turbine(742, 556, 104)
cloud(600, 868, 92)
cloud(60, 850, 130)

# The library, kept low and to the right so open sky sits behind the map
add('<g transform="translate(505 315) scale(.65)">')
face([(868, 356), (968, 318), (968, 560), (868, 560)], "wall", 3, 2, .14, .8, 2)
face([(968, 318), (1076, 362), (1076, 560), (968, 560)], "wall side", 3, 2, .14, .8, 2)
add('<path class="mast" d="M880 356V262M968 318V216M1064 358V268"/>')
add('<path class="rail" d="M890 314L968 286L1050 318"/>')
add('<text class="sign" transform="matrix(1 .407 0 1 980 312)">DRYAD</text>')
face([(770, 568), (968, 500), (968, 1010), (770, 960)], "wall", 5, 3)
face([(968, 500), (1470, 622), (1470, 960), (968, 1010)], "wall side", 5, 8)
add('<path class="rail" d="M766 556L968 486L1474 610"/>')
add('</g>')
tree(66, 800, 104)
tree(236, 842, 76)
tree(1130, 850, 92)
tree(1372, 826, 112)
add("</svg>\n</div>")
Path(__file__).with_name("scene.html").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
