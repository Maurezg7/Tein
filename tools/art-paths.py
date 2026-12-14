#!/usr/bin/env python3
"""Generates ui/art-paths.slint: the vector shapes of the theme artworks.

Run `python3 tools/art-paths.py` after editing a shape. Output is deterministic.
Every shape names its viewbox; art.slint sizes each Path to keep that aspect ratio.
"""

import math
import random
import re
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "ui" / "art-paths.slint"


def n(v):
    s = f"{v:.1f}"
    if s.endswith(".0"):
        s = s[:-2]
    return "0" if s == "-0" else s


def pt(x, y):
    return f"{n(x)} {n(y)}"


def poly(points, close=True):
    head, *rest = points
    d = "M" + pt(*head) + "".join("L" + pt(*p) for p in rest)
    return d + ("Z" if close else "")


def mirror_x(d, width):
    """Mirrors absolute "x y" pairs of a path made only of M, L, Q and Z commands."""
    return re.sub(r"(-?[0-9.]+) (-?[0-9.]+)", lambda m: f"{n(width - float(m.group(1)))} {m.group(2)}", d)


def circle(cx, cy, r):
    return f"M{pt(cx - r, cy)}a{n(r)} {n(r)} 0 1 0 {n(2 * r)} 0a{n(r)} {n(r)} 0 1 0 {n(-2 * r)} 0Z"


def rect(x, y, w, h):
    return f"M{pt(x, y)}h{n(w)}v{n(h)}h{n(-w)}Z"


def star5(cx, cy, R, r, rot=-90):
    pts = []
    for i in range(10):
        a = math.radians(rot + i * 36)
        rad = R if i % 2 == 0 else r
        pts.append((cx + rad * math.cos(a), cy + rad * math.sin(a)))
    return poly(pts)


def sparkle(cx, cy, r):
    k = r * 0.22
    return (f"M{pt(cx, cy - r)}Q{pt(cx + k, cy - k)} {pt(cx + r, cy)}Q{pt(cx + k, cy + k)} {pt(cx, cy + r)}"
            f"Q{pt(cx - k, cy + k)} {pt(cx - r, cy)}Q{pt(cx - k, cy - k)} {pt(cx, cy - r)}Z")


def smooth(points, close_bottom=None):
    """Catmull-Rom through points as cubic Beziers; optionally closed down to y=close_bottom."""
    d = "M" + pt(*points[0])
    for i in range(len(points) - 1):
        p0 = points[max(i - 1, 0)]
        p1, p2 = points[i], points[i + 1]
        p3 = points[min(i + 2, len(points) - 1)]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += "C" + pt(*c1) + " " + pt(*c2) + " " + pt(*p2)
    if close_bottom is not None:
        d += f"L{pt(points[-1][0], close_bottom)}L{pt(points[0][0], close_bottom)}Z"
    return d


def wave(width, base, amp, length, phase, bottom, steps=None):
    steps = steps or int(width / (length / 4)) + 2
    pts = []
    for i in range(steps + 1):
        x = -20 + (width + 40) * i / steps
        pts.append((x, base + amp * math.sin(2 * math.pi * x / length + phase)
                    + amp * 0.35 * math.sin(2 * math.pi * x / (length * 0.47) + phase * 1.7)))
    return smooth(pts, bottom)


shapes = {}


def shape(name, viewbox, d, note=""):
    shapes[name] = (viewbox, d, note)


# --- Sun with the synthwave slits, viewbox 100x100 -------------------------------------
def striped_sun():
    r = cx = cy = 50
    bands = [(-1, 0.12), (0.18, 0.31), (0.38, 0.49), (0.57, 0.66), (0.75, 0.81), (0.9, 0.94)]
    out = []
    for a, b in bands:
        y2 = cy + b * r
        dx2 = math.sqrt(max(r * r - (y2 - cy) ** 2, 0))
        if a < 0:
            out.append(f"M{pt(cx - dx2, y2)}A50 50 0 1 1 {pt(cx + dx2, y2)}Z")
            continue
        y1 = cy + a * r
        dx1 = math.sqrt(max(r * r - (y1 - cy) ** 2, 0))
        out.append(f"M{pt(cx - dx1, y1)}A50 50 0 0 0 {pt(cx - dx2, y2)}L{pt(cx + dx2, y2)}"
                   f"A50 50 0 0 0 {pt(cx + dx1, y1)}Z")
    return "".join(out)


shape("sun-slits", "100x100", striped_sun(), "synthwave sun")


# --- Perspective floor grid, viewbox 1000x400 (horizon at the top) -----------------------
def floor_grid():
    d = []
    for k in range(1, 15):
        y = 400 * (k / 14) ** 2.1
        d.append(f"M-600 {n(y)}H1600")
    for i in range(-16, 17):
        d.append(f"M{n(500 + i * 9)} 0L{n(500 + i * 150)} 400")
    return "".join(d)


shape("floor-grid", "1000x400", floor_grid(), "stroke")


def checker_floor():
    rows = [400 * (k / 12) ** 2.1 for k in range(13)]
    d = []
    for r in range(12):
        y1, y2 = rows[r], rows[r + 1]
        t1, t2 = y1 / 400, y2 / 400
        for i in range(-14, 14):
            if (i + r) % 2:
                continue
            xa1, xb1 = 500 + i * (9 + 141 * t1), 500 + (i + 1) * (9 + 141 * t1)
            xa2, xb2 = 500 + i * (9 + 141 * t2), 500 + (i + 1) * (9 + 141 * t2)
            d.append(poly([(xa1, y1), (xb1, y1), (xb2, y2), (xa2, y2)]))
    return "".join(d)


shape("checker-floor", "1000x400", checker_floor(), "fill")


# --- Mountains, viewbox 1000x300 ---------------------------------------------------------
def ridge(seed, lo, hi, step=42, peaks=()):
    rnd = random.Random(seed)
    pts = [(-10, 300), (-10, rnd.uniform(lo, hi))]
    x = -10
    while x < 1010:
        x += rnd.uniform(step * 0.6, step * 1.4)
        y = rnd.uniform(lo, hi)
        for px, py, w in peaks:
            if abs(x - px) < w:
                y = min(y, py + abs(x - px) / w * (hi - py) * 0.9)
        pts.append((x, y))
    pts.append((1010, 300))
    return poly(pts)


shape("ridge-far", "1000x300", ridge(3, 120, 230, 38, [(240, 40, 140), (760, 70, 160)]))
shape("ridge-near", "1000x300", ridge(11, 190, 265, 30, [(520, 130, 120)]))


# --- Stars: viewbox 1000x1000, drawn in a square that covers the scene ---------------------
def stars(seed, count, rmin, rmax, top=1.0):
    rnd = random.Random(seed)
    return "".join(circle(rnd.uniform(0, 1000), rnd.uniform(0, 1000) * top, rnd.uniform(rmin, rmax))
                   for _ in range(count))


shape("stars", "1000x1000", stars(7, 110, 0.8, 2.4, 0.75))
shape("stars-big", "1000x1000", stars(19, 14, 2.6, 4.2, 0.6))


def pixel_stars(seed, count):
    rnd = random.Random(seed)
    d = []
    for _ in range(count):
        x, y, s = rnd.uniform(0, 1000), rnd.uniform(0, 800), rnd.choice([3, 3, 4, 6])
        d.append(rect(round(x / 3) * 3, round(y / 3) * 3, s, s))
        if s == 6:
            d.append(rect(x - 6, y + 1.5, 18, 3))
            d.append(rect(x + 1.5, y - 6, 3, 18))
    return "".join(d)


shape("pixel-stars", "1000x1000", pixel_stars(23, 70))


# --- Spider web from the top-right corner, viewbox 1000x1000 ------------------------------
def web():
    ax, ay = 1000, 0
    angles = [math.radians(a) for a in range(92, 182, 9)]
    d = [f"M{ax} {ay}L{pt(ax + 1500 * math.cos(a), ay + 1500 * math.sin(a))}" for a in angles]
    for r in [70, 140, 220, 310, 410, 520, 640, 770, 910, 1060]:
        p = [(ax + r * math.cos(a), ay + r * math.sin(a)) for a in angles]
        s = "M" + pt(*p[0])
        for i in range(len(p) - 1):
            mx, my = (p[i][0] + p[i + 1][0]) / 2, (p[i][1] + p[i + 1][1]) / 2
            cx, cy = ax + (mx - ax) * 0.86, ay + (my - ay) * 0.86
            s += "Q" + pt(cx, cy) + " " + pt(*p[i + 1])
        d.append(s)
    return "".join(d)


shape("web", "1000x1000", web(), "stroke")


def halftone(spacing=42, rmax=16):
    d = []
    for gy in range(0, 1000, spacing):
        for gx in range(0, 1000, spacing):
            x = gx + (spacing / 2 if (gy // spacing) % 2 else 0)
            t = 1 - math.hypot(x, 1000 - gy) / 1150
            r = rmax * t * t
            if r > 2.2:
                d.append(circle(x, gy, r))
    return "".join(d)


shape("halftone", "1000x1000", halftone(), "dots fading from the bottom-left corner")


# --- Snowflake, viewbox 100x100 -----------------------------------------------------------
def snowflake():
    d = []
    for k in range(6):
        a = math.radians(k * 60 - 90)
        ux, uy = math.cos(a), math.sin(a)
        d.append(f"M50 50L{pt(50 + 46 * ux, 50 + 46 * uy)}")
        for dist, ln in [(16, 12), (28, 10), (38, 6)]:
            bx, by = 50 + dist * ux, 50 + dist * uy
            for s in (-1, 1):
                b = a + s * math.radians(55)
                d.append(f"M{pt(bx, by)}L{pt(bx + ln * math.cos(b), by + ln * math.sin(b))}")
    return "".join(d)


shape("snowflake", "100x100", snowflake(), "stroke")


def shards():
    rnd = random.Random(5)
    lit, dark = [], []
    x = -20
    while x < 1020:
        w = rnd.uniform(40, 90)
        h = rnd.uniform(120, 330)
        lean = rnd.uniform(-25, 25)
        base = 400
        tip = (x + w / 2 + lean, base - h)
        lit.append(poly([(x, base), (x + w * 0.1, base - h * 0.55), tip, (x + w * 0.5 + lean * 0.4, base)]))
        dark.append(poly([(x + w * 0.5 + lean * 0.4, base), tip, (x + w * 0.92, base - h * 0.5), (x + w, base)]))
        x += w * rnd.uniform(0.55, 0.85)
    return "".join(lit), "".join(dark)


s_lit, s_dark = shards()
shape("shards-lit", "1000x400", s_lit)
shape("shards-dark", "1000x400", s_dark)


# --- HUD rings, viewbox 1000x1000 ----------------------------------------------------------
def arc(cx, cy, r, a0, a1):
    x0, y0 = cx + r * math.cos(math.radians(a0)), cy + r * math.sin(math.radians(a0))
    x1, y1 = cx + r * math.cos(math.radians(a1)), cy + r * math.sin(math.radians(a1))
    large = 1 if (a1 - a0) % 360 > 180 else 0
    return f"M{pt(x0, y0)}A{n(r)} {n(r)} 0 {large} 1 {pt(x1, y1)}"


def hud():
    d = [circle(500, 500, 480).replace("Z", ""), arc(500, 500, 420, -40, 70), arc(500, 500, 420, 100, 200),
         arc(500, 500, 420, 230, 300), arc(500, 500, 250, 200, 340), arc(500, 500, 250, 20, 160)]
    for k in range(90):
        a = math.radians(k * 4)
        r1 = 330 if k % 5 else 310
        d.append(f"M{pt(500 + r1 * math.cos(a), 500 + r1 * math.sin(a))}L{pt(500 + 350 * math.cos(a), 500 + 350 * math.sin(a))}")
    d += [circle(500, 500, 170).replace("Z", ""), "M500 20V140M500 860V980M20 500H140M860 500H980",
          poly([(500, 395), (590, 550), (410, 550)])]
    return "".join(d)


shape("hud", "1000x1000", hud(), "stroke")


def hexgrid(size=66):
    d = []
    h = size * math.sqrt(3)
    for row in range(-1, int(1000 / h) + 2):
        for col in range(-1, int(1000 / (size * 1.5)) + 2):
            cx = col * size * 1.5
            cy = row * h + (h / 2 if col % 2 else 0)
            pts = [(cx + size * math.cos(math.radians(60 * k)), cy + size * math.sin(math.radians(60 * k)))
                   for k in range(6)]
            d.append(poly(pts))
    return "".join(d)


shape("hexgrid", "1000x1000", hexgrid(), "stroke")


# --- Block world in side view, viewbox 1000x500 --------------------------------------------
def blocks():
    b = 50
    floor = 600
    heights = [5, 5, 6, 6, 6, 5, 4, 4, 5, 6, 7, 7, 6, 6, 5, 5, 6, 6, 5, 4, 4]
    grass, dirt, stone, edge = [], [], [], []
    for i, hgt in enumerate(heights):
        x = i * b - 25
        top = floor - hgt * b
        grass.append(rect(x, top, b, b * 0.32))
        dirt.append(rect(x, top + b * 0.32, b, b * 2.68))
        stone.append(rect(x, top + 3 * b, b, floor - top - 3 * b + 2))
        edge.append(rect(x, top, b, 3))
        for gx in range(4):
            if (i + gx) % 3 == 0:
                grass.append(rect(x + gx * 12.5, top + b * 0.32, 12.5, 7))
    trunk = rect(300 - 25 + 12, floor - 6 * b - 150, 26, 150) + rect(825 - 25 + 12, floor - 6 * b - 110, 26, 110)
    leaves = (rect(300 - 25 - 50, floor - 6 * b - 250, 150, 110) + rect(300 - 25 - 15, floor - 6 * b - 290, 80, 50)
              + rect(825 - 25 - 40, floor - 6 * b - 200, 130, 100))
    return "".join(grass), "".join(dirt), "".join(stone), "".join(edge), trunk, leaves


bg_, bd_, bs_, be_, bt_, bl_ = blocks()
shape("blocks-grass", "1000x600", bg_)
shape("blocks-dirt", "1000x600", bd_)
shape("blocks-stone", "1000x600", bs_)
shape("blocks-edge", "1000x600", be_)
shape("blocks-trunk", "1000x600", bt_)
shape("blocks-leaves", "1000x600", bl_)
shape("blocks-cloud", "1000x200", rect(40, 40, 220, 50) + rect(90, 0, 120, 40) + rect(560, 90, 260, 46) + rect(620, 50, 110, 40))


# --- Maze, viewbox 1000x1000 -----------------------------------------------------------------
def maze():
    rnd = random.Random(4)
    cols, rows = 9, 9
    cell = 1000 / cols
    seen = {(0, 0)}
    walls = {(c, r, d) for c in range(cols) for r in range(rows) for d in "ES"}
    stack = [(0, 0)]
    while stack:
        c, r = stack[-1]
        nb = [(c + dc, r + dr, w) for dc, dr, w in [(1, 0, "E"), (-1, 0, "W"), (0, 1, "S"), (0, -1, "N")]
              if 0 <= c + dc < cols and 0 <= r + dr < rows and (c + dc, r + dr) not in seen]
        if not nb:
            stack.pop()
            continue
        nc, nr, w = rnd.choice(nb)
        if w == "E":
            walls.discard((c, r, "E"))
        elif w == "W":
            walls.discard((nc, nr, "E"))
        elif w == "S":
            walls.discard((c, r, "S"))
        else:
            walls.discard((nc, nr, "S"))
        seen.add((nc, nr))
        stack.append((nc, nr))
    d = []
    for c, r, w in walls:
        x, y = c * cell, r * cell
        if w == "E" and c < cols - 1:
            d.append(f"M{pt(x + cell, y + 14)}V{n(y + cell - 14)}")
        if w == "S" and r < rows - 1:
            d.append(f"M{pt(x + 14, y + cell)}H{n(x + cell - 14)}")
    dots = []
    for c in range(cols):
        for r in range(rows):
            big = (c, r) in [(0, 0), (cols - 1, 0), (0, rows - 1), (cols - 1, rows - 1)]
            dots.append(circle((c + 0.5) * cell, (r + 0.5) * cell, 13 if big else 4.5))
    return "".join(sorted(d)), "".join(dots)


mz, mzd = maze()
shape("maze", "1000x1000", mz, "stroke")
shape("maze-dots", "1000x1000", mzd)


# --- Circuit board, viewbox 1000x1000 ---------------------------------------------------------
def circuit():
    rnd = random.Random(12)
    traces, pads = [], []
    for _ in range(26):
        x, y = rnd.randrange(0, 1000, 40), rnd.randrange(0, 1000, 40)
        d = f"M{pt(x, y)}"
        pads.append(circle(x, y, 9))
        dirx, diry = rnd.choice([(1, 0), (-1, 0), (0, 1), (0, -1)])
        for _ in range(rnd.randint(2, 4)):
            ln = rnd.choice([80, 120, 160, 200])
            x, y = x + dirx * ln, y + diry * ln
            d += f"L{pt(x, y)}"
            if rnd.random() < 0.7:
                ndx, ndy = rnd.choice([(dirx + diry, diry - dirx), (dirx - diry, diry + dirx)])
                ndx, ndy = max(-1, min(1, ndx)), max(-1, min(1, ndy))
                x, y = x + ndx * 40, y + ndy * 40
                d += f"L{pt(x, y)}"
                dirx, diry = rnd.choice([(ndx, 0), (0, ndy)]) if ndx and ndy else (ndx, ndy)
                if dirx == 0 and diry == 0:
                    dirx = 1
        traces.append(d)
        pads.append(circle(x, y, 11) + circle(x, y, 5).replace("a5 5 0 1 0", "a5 5 0 1 1"))
    chip = rect(560, 140, 230, 170)
    pins = "".join(rect(578 + k * 30, 120, 12, 20) + rect(578 + k * 30, 310, 12, 20) for k in range(7))
    pins += "".join(rect(540, 158 + k * 30, 20, 12) + rect(790, 158 + k * 30, 20, 12) for k in range(5))
    return "".join(traces), "".join(pads), chip, pins


ct, cp, cc, cpi = circuit()
shape("circuit-traces", "1000x1000", ct, "stroke")
shape("circuit-pads", "1000x1000", cp, "fill evenodd")
shape("circuit-chip", "1000x1000", cc)
shape("circuit-pins", "1000x1000", cpi)


# --- Clouds --------------------------------------------------------------------------------------
def cloud(cx, cy, s):
    d = [f"M{pt(cx - 110 * s, cy + 30 * s)}H{n(cx + 110 * s)}"
         f"a{n(30 * s)} {n(30 * s)} 0 0 0 0 {n(-60 * s)}H{n(cx - 110 * s)}a{n(30 * s)} {n(30 * s)} 0 0 0 0 {n(60 * s)}Z"]
    for dx, dy, r in [(-60, -15, 45), (0, -42, 62), (62, -20, 48), (-105, 5, 30), (108, 4, 30)]:
        d.append(circle(cx + dx * s, cy + dy * s, r * s))
    return "".join(d)


shape("clouds", "1000x500", cloud(200, 160, 1.0) + cloud(720, 110, 1.25) + cloud(520, 380, 0.8) + cloud(930, 330, 0.7),
      "puffy clouds, nonzero fill")
shape("clouds-low", "1000x300", cloud(120, 220, 1.4) + cloud(420, 250, 1.7) + cloud(760, 225, 1.5) + cloud(1000, 250, 1.3))


def pixel_cloud(x, y, s):
    u = 12 * s
    return (rect(x, y + u * 2, u * 12, u * 3) + rect(x + u * 2, y + u, u * 8, u) + rect(x + u * 4, y, u * 4, u)
            + rect(x + u, y + u * 1.5, u * 3, u))


shape("pixel-clouds", "1000x400", pixel_cloud(80, 60, 1.6) + pixel_cloud(600, 30, 1.2) + pixel_cloud(380, 230, 0.9))


def pixel_hills():
    """Stepped domes: stacked bands, the widest one lowest."""
    d = []
    for cx, top, w in [(160, 120, 360), (720, 60, 460)]:
        step = 24
        steps = int(w / 2 / step)
        for i in range(steps):
            y = 300 - (300 - top) * math.sin((i + 1) / steps * math.pi / 2)
            d.append(rect(cx - w / 2 + i * step, y, w - 2 * i * step, 300 - y))
    return "".join(d)


shape("pixel-hills", "1000x300", pixel_hills())


def bricks():
    d = []
    for row in range(4):
        off = 0 if row % 2 == 0 else 30
        for col in range(-1, 18):
            d.append(rect(col * 60 + off + 3, row * 30 + 3, 54, 24))
    return "".join(d)


shape("bricks", "1000x120", bricks())


# --- Castle on a cliff, viewbox 1000x400 ---------------------------------------------------------
def castle():
    cliff = [(-10, 400), (-10, 330), (120, 300), (260, 310), (380, 270), (430, 220), (610, 215), (660, 250),
             (760, 280), (900, 300), (1010, 290), (1010, 400)]
    d = [poly(cliff)]

    def tower(x, w, top, roof):
        s = rect(x, top, w, 230 - top)
        for k in range(int(w // 16)):
            s += rect(x + k * 16 + 2, top - 10, 9, 11)
        if roof:
            s += poly([(x - 6, top), (x + w / 2, top - roof), (x + w + 6, top)])
        return s

    d += [tower(450, 60, 120, 70), tower(520, 90, 80, 0), tower(560, 30, 40, 80), tower(615, 50, 140, 55),
          rect(440, 170, 240, 60)]
    d.append(f"M576 -42V40")
    windows = "".join(rect(x, y, 7, 12) for x, y in [(472, 150), (548, 110), (590, 120), (628, 170), (500, 190), (650, 195)])
    return "".join(d), windows


cs, cw = castle()
shape("castle", "1000x400", cs)
shape("castle-lights", "1000x400", cw)


# --- Palm trees, viewbox 400x600 (trunk base at the bottom centre) ------------------------------
def frond(x0, y0, ang, ln, droop, width):
    pts_l, pts_r = [], []
    for i in range(13):
        t = i / 12
        a = math.radians(ang) + droop * t * t
        x = x0 + math.cos(a) * ln * t
        y = y0 + math.sin(a) * ln * t + droop * 60 * t * t
        w = width * math.sin(math.pi * min(t * 1.15, 1)) * (1 - t * 0.6)
        nx, ny = -math.sin(a), math.cos(a)
        pts_l.append((x + nx * w, y + ny * w))
        pts_r.append((x - nx * w, y - ny * w))
    return poly(pts_l + pts_r[::-1])


def palm(lean):
    d = []
    pts_l, pts_r = [], []
    top = (200 + lean, 140)
    for i in range(11):
        t = i / 10
        x = 200 + lean * t * t
        y = 600 - (600 - top[1]) * t
        w = 16 - 7 * t
        pts_l.append((x - w, y))
        pts_r.append((x + w, y))
    d.append(poly(pts_l + pts_r[::-1]))
    tx, ty = top
    for ang, ln, droop in [(-160, 170, 1.0), (-130, 150, 0.8), (-95, 120, 0.5), (-60, 160, 0.9), (-25, 175, 1.1),
                           (5, 150, 1.3), (-185, 140, 1.4)]:
        d.append(frond(tx, ty, ang, ln, droop, 24))
    return "".join(d)


shape("palm", "400x600", palm(-40))
shape("palm-b", "400x600", palm(50))


# --- Dead tree, viewbox 400x600 -----------------------------------------------------------------
def tree():
    rnd = random.Random(9)
    out = []

    def branch(x, y, ang, ln, w, depth):
        x2 = x + math.cos(ang) * ln
        y2 = y + math.sin(ang) * ln
        nx, ny = -math.sin(ang), math.cos(ang)
        w2 = w * 0.62
        out.append(poly([(x + nx * w, y + ny * w), (x2 + nx * w2, y2 + ny * w2), (x2 - nx * w2, y2 - ny * w2),
                         (x - nx * w, y - ny * w)]))
        if depth == 0 or w2 < 0.8:
            return
        for da in (rnd.uniform(-0.75, -0.3), rnd.uniform(0.25, 0.7)):
            branch(x2, y2, ang + da, ln * rnd.uniform(0.62, 0.8), w2, depth - 1)
        if rnd.random() < 0.4:
            branch(x2, y2, ang + rnd.uniform(-0.15, 0.15), ln * 0.6, w2 * 0.8, depth - 1)

    branch(200, 600, -math.pi / 2 + 0.06, 170, 15, 5)
    return "".join(out)


shape("tree", "400x600", tree())


# --- Tentacles, viewbox 1000x500 (rising from the bottom) ----------------------------------------
def tentacle(x0, h, w0, curl, phase):
    left, right = [], []
    steps = 30
    for i in range(steps + 1):
        t = i / steps
        y = 500 - h * t
        x = x0 + curl * math.sin(t * 3.2 + phase) * t
        w = w0 * (1 - t) ** 1.2 + 1.2
        left.append((x - w, y))
        right.append((x + w, y))
    return poly(left + right[::-1])


shape("tentacles", "1000x500", tentacle(90, 430, 46, 90, 0.3) + tentacle(250, 300, 34, -70, 1.4)
      + tentacle(780, 360, 40, 80, 2.2) + tentacle(930, 460, 50, -90, 0.9) + tentacle(620, 210, 26, 50, 3.0))


def eye():
    return "M100 200Q500 -10 900 200Q500 410 100 200Z"


shape("eye", "1000x400", eye())


# --- Floating island, viewbox 400x300 -----------------------------------------------------------
def island():
    rnd = random.Random(2)
    top = "M20 90Q200 50 380 90Q395 110 370 118"
    rock = [(370, 118)]
    for i in range(1, 10):
        t = i / 10
        x = 370 - 340 * t
        y = 118 + 160 * math.sin(math.pi * t) ** 1.4 + rnd.uniform(-10, 10)
        rock.append((x, y))
    rock.append((30, 118))
    body = top + "".join("L" + pt(*p) for p in rock) + "Q5 110 20 90Z"
    grass = "M20 90Q200 50 380 90Q395 106 372 112Q200 84 28 112Q8 104 20 90Z"
    trees = circle(110, 50, 26) + circle(150, 40, 20) + circle(290, 55, 24) + rect(106, 60, 8, 22) + rect(286, 64, 8, 18)
    return body, grass, trees


ib, ig, it = island()
shape("island", "400x300", ib)
shape("island-grass", "400x300", ig)
shape("island-trees", "400x300", it)


# --- Crystals, viewbox 1000x500 (cluster from the bottom) ----------------------------------------
def crystals(seed, flip=False):
    rnd = random.Random(seed)
    lit, dark = [], []
    for cx, h, w, lean in [(80, 300, 120, -30), (180, 420, 150, 10), (275, 250, 100, 35), (720, 330, 130, -25),
                           (830, 460, 160, 5), (930, 280, 110, 30), (500, 160, 80, 0), (390, 200, 90, -15)]:
        h *= rnd.uniform(0.85, 1.05)
        base = 520
        tip = (cx + lean, base - h)
        shoulder = base - h * 0.78
        a = [(cx - w / 2, base), (cx - w / 2 + lean * 0.75, shoulder), tip, (cx + lean * 0.8, shoulder + 18), (cx, base)]
        b = [(cx, base), (cx + lean * 0.8, shoulder + 18), tip, (cx + w / 2 + lean * 0.75, shoulder), (cx + w / 2, base)]
        if flip:
            a = [(x, 500 - y) for x, y in a]
            b = [(x, 500 - y) for x, y in b]
        lit.append(poly(a))
        dark.append(poly(b))
    return "".join(lit), "".join(dark)


cl, cd = crystals(1)
shape("crystals-lit", "1000x500", cl)
shape("crystals-dark", "1000x500", cd)
cl2, cd2 = crystals(8, True)
shape("stalactites-lit", "1000x500", cl2)
shape("stalactites-dark", "1000x500", cd2)


# --- Block tower (one column, iso), viewbox 100x400 -----------------------------------------------
def tower_faces(length=2000):
    """Very long column: art.slint scales it uniformly and lets the screen edge cut it."""
    left = poly([(0, 25), (50, 50), (50, length), (0, length)])
    right = poly([(50, 50), (100, 25), (100, length), (50, length)])
    top = poly([(0, 25), (50, 0), (100, 25), (50, 50)])
    seams = "".join(f"M0 {n(25 + k * 50)}L50 {n(50 + k * 50)}L100 {n(25 + k * 50)}" for k in range(1, length // 50))
    return left, right, top, seams


tl, tr, tt, ts = tower_faces()
shape("tower-left", "100 wide, 2000 long", tl)
shape("tower-right", "100 wide, 2000 long", tr)
shape("tower-top", "100 wide, 2000 long", tt)
shape("tower-seams", "100 wide, 2000 long", ts, "stroke")


# --- Speed lines and lightning, viewbox 1000x1000 / 100x200 --------------------------------------
def speed_lines():
    rnd = random.Random(31)
    d = []
    for _ in range(46):
        y = rnd.uniform(0, 1000)
        x = rnd.uniform(-200, 900)
        ln = rnd.uniform(120, 520)
        th = rnd.uniform(1.5, 6)
        d.append(poly([(x, y), (x + ln, y - th / 2), (x + ln + 30, y), (x + ln, y + th / 2)]))
    return "".join(d)


shape("speed-lines", "1000x1000", speed_lines())
shape("bolt", "100x200", poly([(58, 0), (14, 110), (46, 110), (30, 200), (88, 76), (54, 76), (76, 0)]))


# --- Laurel branch, viewbox 400x400 (arc around the bottom-left) ---------------------------------
def laurel():
    d = []
    cx, cy, r = 400, 0, 330
    for k in range(10):
        a = math.radians(100 + k * 8)
        x, y = cx + r * math.cos(a), cy + r * math.sin(a)
        tang = a + math.pi / 2
        for side in (-1, 1):
            la = tang + side * 0.9
            lx, ly = x + math.cos(la) * 46, y + math.sin(la) * 46
            mx, my = (x + lx) / 2, (y + ly) / 2
            nx, ny = -math.sin(la) * 11, math.cos(la) * 11
            d.append(f"M{pt(x, y)}Q{pt(mx + nx, my + ny)} {pt(lx, ly)}Q{pt(mx - nx, my - ny)} {pt(x, y)}Z")
    return "".join(d)


shape("laurel", "400x400", laurel())
shape("laurel-r", "400x400", mirror_x(laurel(), 400), "mirror of laurel")
shape("star5", "100x100", star5(50, 52, 48, 19))
shape("stars5", "1000x1000", "".join(star5(x, y, s, s * 0.4) for x, y, s in
                                     [(120, 140, 26), (260, 330, 16), (80, 520, 20), (880, 120, 18), (930, 400, 12),
                                      (700, 260, 10), (380, 90, 12), (180, 760, 14), (840, 680, 22), (520, 520, 9)]))


def rays(cx, cy, count, spread=1.0):
    d = []
    for k in range(count):
        a0 = math.radians(k * 360 / count)
        a1 = math.radians(k * 360 / count + 180 / count * spread)
        d.append(poly([(cx, cy), (cx + 1600 * math.cos(a0), cy + 1600 * math.sin(a0)),
                       (cx + 1600 * math.cos(a1), cy + 1600 * math.sin(a1))]))
    return "".join(d)


shape("rays", "1000x1000", rays(500, 500, 24), "wedges around the centre")
def citrus(count=10, r0=46, r1=430, gap=2.6):
    d = []
    for k in range(count):
        a0, a1 = math.radians(k * 360 / count + gap), math.radians((k + 1) * 360 / count - gap)
        d.append(f"M{pt(500 + r0 * math.cos(a0), 500 + r0 * math.sin(a0))}"
                 f"L{pt(500 + r1 * math.cos(a0), 500 + r1 * math.sin(a0))}"
                 f"A{r1} {r1} 0 0 1 {pt(500 + r1 * math.cos(a1), 500 + r1 * math.sin(a1))}"
                 f"L{pt(500 + r0 * math.cos(a1), 500 + r0 * math.sin(a1))}Z")
    return "".join(d)


shape("citrus", "1000x1000", citrus(), "fruit segments inside a 440 radius")


# --- Cassette, viewbox 600x380 ------------------------------------------------------------------
def rrect(x, y, w, h, r):
    return (f"M{pt(x + r, y)}H{n(x + w - r)}A{n(r)} {n(r)} 0 0 1 {pt(x + w, y + r)}V{n(y + h - r)}"
            f"A{n(r)} {n(r)} 0 0 1 {pt(x + w - r, y + h)}H{n(x + r)}A{n(r)} {n(r)} 0 0 1 {pt(x, y + h - r)}"
            f"V{n(y + r)}A{n(r)} {n(r)} 0 0 1 {pt(x + r, y)}Z")


def cassette():
    body = rrect(0, 0, 600, 380, 26) + rrect(40, 30, 520, 230, 14)
    label = rrect(40, 30, 520, 230, 14)
    window = rrect(150, 120, 300, 90, 40)
    reels = circle(220, 165, 34) + circle(380, 165, 34)
    hubs = "".join(circle(cx + 18 * math.cos(math.radians(a)), 165 + 18 * math.sin(math.radians(a)), 6)
                   for cx in (220, 380) for a in range(0, 360, 60))
    bottom = poly([(110, 380), (150, 300), (450, 300), (490, 380)])
    screws = circle(30, 30, 9) + circle(570, 30, 9) + circle(30, 350, 9) + circle(570, 350, 9) + circle(300, 340, 9)
    lines = "M70 70H530M70 92H400"
    return body, label, window, reels, hubs, bottom, screws, lines


for name, d in zip(["tape-body", "tape-label", "tape-window", "tape-reels", "tape-hubs", "tape-bottom",
                    "tape-screws", "tape-lines"], cassette()):
    shape(name, "600x380", d, "body uses evenodd" if name == "tape-body" else "")


def tape_ribbon():
    return "M380 165C520 260 560 420 720 470S980 520 1000 640"


shape("tape-ribbon", "1000x700", tape_ribbon(), "stroke")
shape("notes", "1000x1000", "".join(
    f"M{pt(x, y)}v-{n(70 * s)}l{n(40 * s)} -{n(12 * s)}v{n(60 * s)}" + circle(x - 10 * s, y, 12 * s)
    + circle(x + 30 * s, y - 12 * s, 12 * s) for x, y, s in [(140, 260, 1.0), (820, 180, 0.8), (700, 640, 0.7)]),
      "stroke + fill")


# --- Paper collage, viewbox 1000x600 ------------------------------------------------------------
def rot(points, cx, cy, deg):
    a = math.radians(deg)
    return [(cx + (x - cx) * math.cos(a) - (y - cy) * math.sin(a), cy + (x - cx) * math.sin(a) + (y - cy) * math.cos(a))
            for x, y in points]


def collage():
    pieces = {"a": [], "b": [], "c": [], "d": []}
    def house(x, y, w, h, deg, key):
        pts = [(x, y + h), (x, y + h * 0.4), (x + w / 2, y), (x + w, y + h * 0.4), (x + w, y + h)]
        pieces[key].append(rot(pts, x + w / 2, y + h / 2, deg))
    def sheet(x, y, w, h, deg, key):
        pieces[key].append(rot([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], x + w / 2, y + h / 2, deg))
    house(40, 330, 170, 230, -4, "a")
    house(230, 280, 150, 280, 3, "b")
    sheet(400, 360, 180, 200, -2, "c")
    house(600, 300, 190, 260, 5, "a")
    sheet(800, 340, 170, 220, -6, "d")
    house(900, 260, 140, 300, 2, "b")
    sheet(120, 60, 220, 90, -8, "d")
    sheet(640, 90, 180, 70, 6, "c")
    shadow = "".join(poly([(x + 10, y + 12) for x, y in p]) for k in pieces for p in pieces[k])
    out = {k: "".join(poly(p) for p in v) for k, v in pieces.items()}
    windows = "".join(rect(x, y, 26, 30) for x, y in [(90, 430), (150, 430), (280, 380), (290, 460), (660, 400),
                                                     (730, 400), (700, 480), (940, 360), (950, 450)])
    return shadow, out, windows


ps, po, pw = collage()
shape("paper-shadow", "1000x600", ps)
for k, d in po.items():
    shape(f"paper-{k}", "1000x600", d)
shape("paper-windows", "1000x600", pw)
shape("paper-sun", "1000x600", circle(860, 110, 70))


# --- Ocean, dunes, hills, aurora ribbons ---------------------------------------------------------
shape("waves-1", "1000x400", wave(1000, 60, 14, 340, 0.4, 400))
shape("waves-2", "1000x400", wave(1000, 120, 18, 420, 1.9, 400))
shape("waves-3", "1000x400", wave(1000, 200, 22, 520, 3.1, 400))
shape("waves-4", "1000x400", wave(1000, 300, 26, 640, 4.4, 400))
shape("shimmer", "200x400", "".join(rect(100 - w / 2, y, w, 3) for y, w in
                                     [(10, 90), (34, 120), (60, 70), (88, 140), (118, 60), (150, 110), (186, 50),
                                      (224, 90), (266, 40), (310, 70), (356, 30)]))
shape("dunes-1", "1000x300", smooth([(-20, 120), (180, 70), (420, 130), (640, 60), (860, 110), (1020, 80)], 300))
shape("dunes-2", "1000x300", smooth([(-20, 190), (260, 140), (520, 200), (760, 150), (1020, 190)], 300))
shape("dunes-3", "1000x300", smooth([(-20, 250), (300, 215), (620, 262), (1020, 225)], 300))
shape("hill-back", "1000x300", smooth([(-20, 150), (240, 90), (520, 140), (800, 70), (1020, 120)], 300))
shape("hill-front", "1000x300", smooth([(-20, 230), (300, 120), (640, 180), (1020, 150)], 300))
shape("hill-shine", "1000x300", smooth([(40, 196), (300, 132), (600, 176)]), "stroke")
shape("aurora-1", "1000x400", smooth([(-20, 120), (200, 60), (420, 150), (640, 70), (860, 140), (1020, 90)])
      + "L1020 400" + "".join("") + "L-20 400Z")
shape("aurora-2", "1000x400", smooth([(-20, 200), (260, 120), (520, 210), (780, 110), (1020, 190)]) + "L1020 400L-20 400Z")
shape("swoosh", "1000x400", "M-20 330C220 250 420 380 620 300S900 160 1020 210", "stroke")
shape("bubble-gloss", "100x100", "M24 30Q34 14 54 12Q36 20 30 36Z", "highlight inside a bubble")
shape("light-rays", "1000x1000", "".join(poly([(500 + dx, -20), (500 + dx + 26, -20), (500 + dx * 4 + 160, 1020), (500 + dx * 4 - 40, 1020)])
                                           for dx in (-260, -150, -40, 80, 190)), "beams from the top")


def bloom():
    d = []
    for k in range(7):
        a = math.radians(k * 360 / 7 - 90)
        tip = (500 + 470 * math.cos(a), 500 + 470 * math.sin(a))
        left = (500 + 230 * math.cos(a - 0.55), 500 + 230 * math.sin(a - 0.55))
        right = (500 + 230 * math.cos(a + 0.55), 500 + 230 * math.sin(a + 0.55))
        d.append(f"M500 500Q{pt(*left)} {pt(*tip)}Q{pt(*right)} 500 500Z")
    return "".join(d)


shape("petals", "1000x1000", bloom())


def leaf_frond(x0, y0, ang, ln, curl, count, size):
    d = []
    for i in range(count + 1):
        t = i / count
        a = math.radians(ang) + curl * t
        x = x0 + math.cos(math.radians(ang)) * ln * t + math.cos(a) * curl * 40 * t
        y = y0 + math.sin(math.radians(ang)) * ln * t + math.sin(a) * curl * 40 * t
        s = size * (1 - t * 0.55)
        for side in (-1, 1):
            la = a + side * 1.0
            lx, ly = x + math.cos(la) * s, y + math.sin(la) * s
            mx, my = (x + lx) / 2, (y + ly) / 2
            nx, ny = -math.sin(la) * s * 0.22, math.cos(la) * s * 0.22
            d.append(f"M{pt(x, y)}Q{pt(mx + nx, my + ny)} {pt(lx, ly)}Q{pt(mx - nx, my - ny)} {pt(x, y)}Z")
    return "".join(d)


shape("fronds-left", "500x800", leaf_frond(-20, 80, 35, 420, 0.5, 11, 120) + leaf_frond(-20, 420, 5, 380, -0.3, 10, 100)
      + leaf_frond(-20, 700, -25, 300, 0.2, 8, 80))
shape("fronds-right", "500x800", leaf_frond(520, 160, 150, 400, -0.5, 11, 115) + leaf_frond(520, 520, 185, 360, 0.3, 9, 95))
shape("vines", "1000x400", "".join(f"M{n(x)} 0C{n(x - 20)} {n(h * 0.3)} {n(x + 20)} {n(h * 0.6)} {n(x)} {n(h)}"
                                    for x, h in [(140, 260), (330, 180), (610, 300), (860, 220)]), "stroke")


def ribs():
    """Arches of a biomechanical corridor, nested around the vanishing point."""
    d = []
    vx, vy = 500, 430
    def depth(k, count):
        return 0.06 + 0.94 * (1 - k / count) ** 1.8
    for k in range(11):
        s = depth(k, 10)
        base, half, top = vy + 600 * s, 640 * s, vy - 760 * s
        ctrl = base - (base - top) / 0.75
        d.append(f"M{pt(vx - half, base)}C{pt(vx - half, ctrl)} {pt(vx + half, ctrl)} {pt(vx + half, base)}")
    d.append(f"M{pt(vx - 30, vy + 40)}L-200 1000M{pt(vx + 30, vy + 40)}L1200 1000")
    spine = "".join(circle(vx, vy + 600 * depth(k, 13), 16 * depth(k, 13)) for k in range(13))
    return "".join(d), spine


rb, sp = ribs()
shape("ribs", "1000x1000", rb, "stroke")
shape("spine", "1000x1000", sp)


def cracks():
    rnd = random.Random(17)
    d = []
    for _ in range(9):
        x, y = rnd.uniform(0, 1000), rnd.uniform(40, 400)
        s = f"M{pt(x, y)}"
        for _ in range(rnd.randint(5, 9)):
            x += rnd.uniform(-70, 70)
            y += rnd.uniform(20, 70)
            s += f"L{pt(x, y)}"
        d.append(s)
    return "".join(d)


shape("cracks", "1000x600", cracks(), "stroke")
shape("volcano", "1000x300", poly([(-10, 300), (-10, 220), (160, 170), (300, 80), (360, 60), (420, 80), (520, 150),
                                    (640, 190), (760, 140), (860, 170), (1010, 120), (1010, 300)]))
shape("embers", "1000x1000", stars(41, 40, 1.5, 4.5))


def rocks():
    """Broken slabs with glowing fissures in the gaps between them."""
    rnd = random.Random(6)
    slabs, fissures = [], []
    x = -20
    while x < 1020:
        w = rnd.uniform(70, 160)
        top_l = rnd.uniform(40, 140)
        top_r = min(200, max(30, top_l + rnd.uniform(-50, 50)))
        mid = (top_l + top_r) / 2 + rnd.uniform(-30, 10)
        gap = rnd.uniform(5, 10)
        slabs.append(poly([(x + gap / 2, 300), (x + gap / 2 + rnd.uniform(0, 8), top_l), (x + w * 0.45, mid),
                           (x + w - gap / 2 - rnd.uniform(0, 8), top_r), (x + w - gap / 2, 300)]))
        fx = x + w
        fissures.append(f"M{pt(fx, top_r + 18)}L{pt(fx + 5, top_r + 70)}L{pt(fx - 4, 210)}L{pt(fx + 3, 300)}")
        x += w
    debris = "".join(poly([(cx, cy - s), (cx + s, cy), (cx + s * 0.3, cy + s * 0.9), (cx - s, cy + s * 0.2)])
                     for cx, cy, s in [(160, 120, 22), (420, 60, 14), (700, 140, 26), (880, 40, 12), (560, 220, 10)])
    return "".join(slabs), "".join(fissures), debris


rs_, rf_, rd_ = rocks()
shape("rock-slabs", "1000x300", rs_)
shape("rock-fissures", "1000x300", rf_, "stroke")
shape("rock-debris", "1000x300", rd_)


def flag_stripes():
    d = []
    for k in range(7):
        top = [(x, 60 + k * 70 + 24 * math.sin(x / 140 + k * 0.2)) for x in range(-20, 1041, 60)]
        bot = [(x, y + 35) for x, y in top][::-1]
        d.append(poly(top + bot))
    return "".join(d)


shape("flag", "1000x600", flag_stripes())


def skyline(seed, lo, hi, windows=None):
    rnd = random.Random(seed)
    lit = random.Random(seed + 1)
    pts = [(-10, 300)]
    x = -10
    while x < 1010:
        w = rnd.uniform(30, 80)
        h = rnd.uniform(lo, hi)
        pts += [(x, 300 - h), (x + w, 300 - h)]
        if rnd.random() < 0.2:
            pts.insert(-1, (x + w / 2 - 3, 300 - h - rnd.uniform(15, 40)))
            pts.insert(-1, (x + w / 2 + 3, 300 - h - rnd.uniform(15, 40)))
        if windows is not None:
            for wy in range(int(300 - h + 14), 296, 16):
                for wx in range(int(x + 7), int(x + w - 9), 12):
                    if lit.random() < 0.22:
                        windows.append(rect(wx, wy, 5, 7))
        x += w
    pts.append((1010, 300))
    return poly(pts)


sky_windows = []
shape("skyline", "1000x300", skyline(13, 60, 200, sky_windows))
shape("skyline-windows", "1000x300", "".join(sky_windows), "lights of skyline")
shape("skyline-far", "1000x300", skyline(27, 100, 240))


def gothic():
    pts = [(-10, 300)]
    x = -10
    rnd = random.Random(44)
    while x < 1010:
        w = rnd.uniform(40, 90)
        h = rnd.uniform(90, 220)
        pts += [(x, 300 - h)]
        if rnd.random() < 0.55:
            pts += [(x + w * 0.5, 300 - h - rnd.uniform(40, 90))]
        pts += [(x + w, 300 - h)]
        x += w
    pts.append((1010, 300))
    return poly(pts)


shape("gothic", "1000x300", gothic())
shape("beam", "1000x1000", poly([(470, 1000), (530, 1000), (900, -20), (600, -20)]))


def groovy():
    d = []
    for k, (r1, r2) in enumerate([(380, 470), (280, 370), (180, 270), (80, 170)]):
        d.append(f"M{pt(500 - r2, 500)}A{n(r2)} {n(r2)} 0 0 1 {pt(500 + r2, 500)}L{pt(500 + r1, 500)}"
                 f"A{n(r1)} {n(r1)} 0 0 0 {pt(500 - r1, 500)}Z")
    return d


for k, d in enumerate(groovy()):
    shape(f"groovy-{k}", "1000x500", d)

shape("sparkles", "1000x1000", "".join(sparkle(x, y, s) for x, y, s in
                                        [(140, 120, 26), (860, 90, 18), (720, 330, 12), (220, 420, 14), (520, 160, 9),
                                         (930, 520, 16), (60, 640, 10), (420, 760, 12)]))


def bunting_spectrum():
    rnd = random.Random(3)
    d, peaks = [], []
    bars = 28
    for i in range(bars):
        h = 40 + 260 * abs(math.sin(i * 0.55 + 0.4)) * rnd.uniform(0.55, 1.0)
        x = i * (1000 / bars) + 4
        w = 1000 / bars - 8
        d.append(rect(x, 300 - h, w, h))
        peaks.append(rect(x, 300 - h - 18, w, 6))
    mirror = "".join(rect(i * (1000 / bars) + 4, 0, 1000 / bars - 8, (40 + 260 * abs(math.sin(i * 0.55 + 0.4)) * 0.8) * 0.5)
                     for i in range(bars))
    return "".join(d), "".join(peaks), mirror


sb, spk, smr = bunting_spectrum()
shape("spectrum-mirror", "1000x300", smr, "reflection hanging from the top")
shape("spectrum", "1000x300", sb)
shape("spectrum-peaks", "1000x300", spk)
shape("lcd-grid", "1000x1000", "".join(f"M0 {k * 25}H1000" for k in range(41)) + "".join(f"M{k * 25} 0V1000" for k in range(41)),
      "stroke")
shape("scanlines", "100x1000", "".join(f"M0 {n(k * 4 + 0.5)}H100" for k in range(250)), "stroke")


def stitches():
    d = []
    for k in range(60):
        t0, t1 = k / 60, (k + 0.55) / 60
        def p(t):
            return (80 + 840 * t, 480 - 420 * (2 * t - 1) ** 2)
        a, b = p(t0), p(t1)
        d.append(f"M{pt(*a)}L{pt(*b)}")
    for y in (20, 34):
        for k in range(40):
            d.append(f"M{n(k * 26)} {y}h14")
    return "".join(d)


shape("stitches", "1000x500", stitches(), "stroke")
shape("pocket", "1000x500", poly([(40, 0)] + [(40 + 920 * k / 40, 500 - 470 * (2 * k / 40 - 1) ** 2) for k in range(41)]
                                 + [(960, 0)]), "panel under the stitches")
shape("twill", "1000x1000", "".join(f"M{k * 22 - 1000} 0L{k * 22} 1000" for k in range(92)), "stroke")


def towers64():
    cube_top = poly([(0, 25), (50, 0), (100, 25), (50, 50)])
    cube_l = poly([(0, 25), (50, 50), (50, 110), (0, 85)])
    cube_r = poly([(50, 50), (100, 25), (100, 85), (50, 110)])
    pyr_l = poly([(50, 0), (0, 90), (50, 110)])
    pyr_r = poly([(50, 0), (50, 110), (100, 90)])
    return cube_top, cube_l, cube_r, pyr_l, pyr_r


for name, d in zip(["cube-top", "cube-left", "cube-right", "pyramid-left", "pyramid-right"], towers64()):
    shape(name, "100x110", d)

shape("orb-arcs", "1000x1000", arc(500, 500, 300, 200, 340) + arc(500, 500, 360, 20, 150) + arc(500, 500, 420, 210, 260)
      + arc(500, 500, 250, 40, 120), "stroke")
shape("ring", "1000x1000", "M60 520A440 120 0 1 0 940 520A440 120 0 1 0 60 520Z", "stroke ellipse")
shape("ring-front", "1000x1000", "M60 520A440 120 0 0 0 940 520", "stroke, front half")


def tiles():
    return [rect(x, y, w, h) for x, y, w, h in [(560, 60, 200, 200), (780, 60, 160, 95), (780, 165, 160, 95),
                                                 (560, 280, 95, 95), (665, 280, 275, 95), (40, 640, 120, 120)]]


for k, d in enumerate(tiles()):
    shape(f"tile-{k}", "1000x1000", d)

shape("eclipse-flare", "1000x1000", poly([(500, 0), (508, 492), (1000, 500), (508, 508), (500, 1000), (492, 508), (0, 500), (492, 492)]))


def rain_columns(count=22):
    """Columns of the digital rain: position in the stage (0..1), size factor and glyphs."""
    rnd = random.Random(77)
    chars = "0123456789ABCDEFXZ#$%&*+=<>"
    cols = []
    for i in range(count):
        x = (i + rnd.uniform(-0.3, 0.3)) / count
        y = rnd.uniform(-0.25, 0.55)
        size = rnd.choice([0.7, 0.85, 1.0, 1.0, 1.25])
        tail = "".join(rnd.choice(chars) for _ in range(rnd.randint(3, 6)))
        body = "".join(rnd.choice(chars) for _ in range(rnd.randint(5, 11)))
        cols.append(f'{{ x: {x:.3f}, y: {y:.3f}, s: {size}, tail: "{tail}", body: "{body}", head: "{rnd.choice(chars)}" }}')
    return cols


# --- Elegant scenes (Elegantes family) -------------------------------------------------------
def curve(points):
    """Catmull-Rom segments through points, continuing a path that already stands on points[0]."""
    d = ""
    for i in range(len(points) - 1):
        p0 = points[max(i - 1, 0)]
        p1, p2 = points[i], points[i + 1]
        p3 = points[min(i + 2, len(points) - 1)]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += "C" + pt(*c1) + " " + pt(*c2) + " " + pt(*p2)
    return d


def coarse(d):
    """Rounds every number to a whole unit: plenty for organic shapes, and much less data."""
    return re.sub(r"-?[0-9]+\.[0-9]+", lambda m: n(round(float(m.group()))), d)


def ribbon(centre, widths):
    """Closed band of half-width widths[i] around a centre line: veins, branches, silk."""
    left, right = [], []
    for i, (x, y) in enumerate(centre):
        ax, ay = centre[max(i - 1, 0)]
        bx, by = centre[min(i + 1, len(centre) - 1)]
        tx, ty = bx - ax, by - ay
        ln = math.hypot(tx, ty) or 1
        nx, ny = -ty / ln, tx / ln
        left.append((x + nx * widths[i], y + ny * widths[i]))
        right.append((x - nx * widths[i], y - ny * widths[i]))
    right.reverse()
    return "M" + pt(*left[0]) + curve(left) + "L" + pt(*right[0]) + curve(right) + "Z"


# Art deco sunburst, viewbox 1000x500 with the centre at the middle of the bottom edge.
def deco_rays(count=30):
    d = []
    for k in range(count):
        a = math.pi + (k + 0.5) * math.pi / count
        w = math.pi / count * 0.34
        r = 500 if k % 2 == 0 else 420
        d.append(poly([(500, 500), (500 + r * math.cos(a - w), 500 + r * math.sin(a - w)),
                       (500 + r * math.cos(a + w), 500 + r * math.sin(a + w))]))
    return "".join(d)


def deco_arcs():
    d = [f"M{pt(500 - r, 500)}A{n(r)} {n(r)} 0 0 1 {pt(500 + r, 500)}" for r in (150, 182, 214, 466, 488)]
    # Short steps at the foot of the outer arches, as on a deco doorway.
    for s in (-1, 1):
        x = 500 + s * 488
        d.append(f"M{pt(x, 500)}V{n(470)}H{n(x - s * 22)}V{n(440)}")
    return "".join(d)


shape("deco-rays", "1000x500", deco_rays(), "sunburst, centre at the bottom middle")
shape("deco-arcs", "1000x500", deco_arcs(), "stroke")
shape("deco-core", "1000x500", "M380 500A120 120 0 0 1 620 500Z", "half sun")
shape("deco-lines", "1000x200", "".join(f"M{n(x)} 0V200" for x in range(12, 1000, 24)), "stroke")


# Marble: tapered veins that wander along a main direction, viewbox 1000x1000.
def veins(seed, count, wmin, wmax, length, spread=0.35, branches=0):
    rnd = random.Random(seed)
    d = []

    def vein(x, y, ang, ln, w):
        pts, a = [(x, y)], ang
        for _ in range(max(int(ln / 64), 3)):
            a += rnd.uniform(-spread, spread) + (ang - a) * 0.25
            x, y = x + 64 * math.cos(a), y + 64 * math.sin(a)
            pts.append((x, y))
        k, ph = rnd.uniform(4, 9), rnd.uniform(0, 6)
        last = len(pts) - 1
        widths = [w * max(math.sin(math.pi * i / last), 0) ** 0.5 * (0.7 + 0.3 * math.sin(i / last * k + ph)) + 0.4
                  for i in range(len(pts))]
        d.append(ribbon(pts, widths))
        return pts

    for _ in range(count):
        if rnd.random() < 0.5:
            x, y = rnd.uniform(-150, 600), -60
        else:
            x, y = -60, rnd.uniform(-150, 700)
        ang = math.radians(rnd.uniform(28, 62))
        pts = vein(x, y, ang, rnd.uniform(*length), rnd.uniform(wmin, wmax))
        for _ in range(branches):
            bx, by = pts[rnd.randrange(2, len(pts) - 2)]
            vein(bx, by, ang + rnd.choice((-1, 1)) * rnd.uniform(0.5, 0.9), rnd.uniform(150, 380), wmin * 0.7)
    return coarse("".join(d))


shape("marble-veins", "1000x1000", veins(5, 3, 3, 5.5, (1300, 1700), branches=2))
shape("marble-fine", "1000x1000", veins(17, 5, 0.9, 1.6, (500, 1000), spread=0.5))
shape("marble-gold", "1000x1000", veins(29, 2, 2, 3.2, (1100, 1500), spread=0.3, branches=1))


# Theatre: a velvet curtain drawn back by a tie at y 640, viewbox 300x1000 (left side).
DRAPE = "M0 0L300 0C300 280 168 520 112 640C152 760 230 900 264 1000L0 1000Z"


def drape_folds():
    d = []
    for x0 in (26, 70, 114, 158, 202, 246, 286):
        t = x0 / 300
        xt, xb = 14 + t * 90, 8 + t * 246
        d.append(f"M{pt(x0, 0)}C{pt(x0, 250)} {pt(xt + 24, 470)} {pt(xt, 640)}"
                 f"C{pt(xt + 8, 790)} {pt(xb, 900)} {pt(xb, 1000)}")
    return "".join(d)


def valance(count=5, trim=False):
    w = 1000 / count
    d = "M1000 40" if trim else "M0 0L1000 0L1000 40"
    for i in range(count, 0, -1):
        d += f"Q{pt((i - 0.5) * w, 150)} {pt((i - 1) * w, 40)}"
    return d if trim else d + "Z"


def tassels(count=5):
    w = 1000 / count
    return "".join(f"M{pt(i * w - 5, 40)}L{pt(i * w + 5, 40)}L{pt(i * w + 9, 96)}Q{pt(i * w, 112)} {pt(i * w - 9, 96)}Z"
                   for i in range(1, count))


shape("drape-left", "300x1000", DRAPE)
shape("drape-right", "300x1000", mirror_x(DRAPE, 300))
shape("drape-folds-left", "300x1000", drape_folds(), "stroke")
shape("drape-folds-right", "300x1000", mirror_x(drape_folds(), 300), "stroke")
shape("valance", "1000x150", valance())
shape("valance-trim", "1000x150", valance(trim=True), "stroke")
shape("tassels", "1000x150", tassels())
shape("spot-cone", "100x100", "M43 0L57 0L100 100L0 100Z")


# Silk: twisting satin bands across the stage, viewbox 1000x1000.
def silk(seed, y0, drift, amp, thick, turns=1.3):
    pts, ws = [], []
    for i in range(19):
        t = i / 18
        pts.append((-120 + 1240 * t, y0 + drift * t + amp * math.sin(t * math.pi * 1.7 + seed)))
        ws.append(thick * (0.18 + 0.82 * abs(math.sin(t * math.pi * turns + seed * 0.9))) + 2)
    return ribbon(pts, ws)


shape("silk-1", "1000x1000", coarse(silk(1, 80, 520, 110, 120)))
shape("silk-2", "1000x1000", coarse(silk(4, 260, 430, 90, 70, 1.6)))
shape("silk-3", "1000x1000", coarse(silk(7, -20, 700, 140, 38, 2.1)))


# Zen garden: ink mountains, a blossoming branch and falling petals.
def ink_ridge(seed, base, peaks, step=46):
    rnd = random.Random(seed)
    pts, x = [], -30.0
    while x <= 1030:
        y = base + rnd.uniform(-7, 7)
        for px, py, w in peaks:
            if abs(x - px) < w:
                y = min(y, base - (base - py) * (1 - abs(x - px) / w) ** 1.7)
        pts.append((x, y))
        x += step * rnd.uniform(0.7, 1.3)
    return smooth(pts, close_bottom=300)


def petal(cx, cy, s, deg):
    tip_a, tip_b, top, bot = rot([(cx - s, cy), (cx + s, cy), (cx, cy - s * 0.9), (cx, cy + s * 0.9)], cx, cy, deg)
    return f"M{pt(*tip_a)}Q{pt(*top)} {pt(*tip_b)}Q{pt(*bot)} {pt(*tip_a)}Z"


def blossom_branch():
    rnd = random.Random(41)
    wood, flowers, hearts = [], [], []
    limbs = [
        ([(-20, 40), (90, 70), (210, 92), (330, 128), (450, 150), (560, 190)], 14),
        ([(210, 92), (260, 40), (300, 12)], 6),
        ([(330, 128), (380, 200), (420, 250)], 6),
        ([(450, 150), (510, 120), (560, 112)], 5),
        ([(90, 70), (120, 140), (150, 180)], 5),
    ]
    for line, w in limbs:
        last = len(line) - 1
        wood.append(ribbon(line, [w * (1 - 0.75 * i / last) + 1 for i in range(len(line))]))
    for cx, cy, r in [(300, 12, 15), (420, 250, 16), (560, 112, 14), (560, 190, 15), (150, 180, 13),
                      (250, 60, 11), (385, 190, 12), (505, 140, 12), (470, 175, 10), (180, 104, 10),
                      (345, 150, 9), (125, 52, 9)]:
        a0 = rnd.uniform(0, 72)
        for k in range(5):
            a = math.radians(a0 + k * 72)
            flowers.append(circle(cx + r * 0.62 * math.cos(a), cy + r * 0.62 * math.sin(a), r * 0.58))
        hearts.append(circle(cx, cy, r * 0.28))
    return "".join(wood), "".join(flowers), "".join(hearts)


_wood, _flowers, _hearts = blossom_branch()
shape("ink-far", "1000x300", ink_ridge(5, 250, [(250, 60, 260), (640, 110, 220), (900, 90, 200)]))
shape("ink-mid", "1000x300", ink_ridge(9, 262, [(120, 120, 200), (470, 70, 240), (820, 150, 180)]))
shape("ink-near", "1000x300", ink_ridge(13, 270, [(360, 170, 260), (980, 150, 220)]))
shape("branch", "600x300", _wood, "blossom branch from the top-left corner")
shape("blossoms", "600x300", coarse(_flowers))
shape("blossom-hearts", "600x300", coarse(_hearts))
shape("falling-petals", "1000x1000", coarse("".join(
    petal(random.Random(i).uniform(0, 1000), random.Random(i + 99).uniform(0, 1000),
          random.Random(i + 7).uniform(5, 10), random.Random(i + 3).uniform(0, 180)) for i in range(22))))


# Gala: two champagne flutes touching, viewbox 600x600, with bubbles rising in the glasses.
def flute(foot_x, deg):
    def tf(pts):
        return rot([(foot_x + x, 560 + y - 452) for x, y in pts], foot_x, 560, deg)

    glass = tf([(-33, 0), (-36, 90), (-22, 200), (-8, 250), (-4, 262), (-4, 428), (-30, 430), (-56, 436),
                (-56, 444), (-56, 452), (56, 452), (56, 444), (56, 436), (30, 430), (4, 428), (4, 262),
                (8, 250), (22, 200), (36, 90), (33, 0)])
    g = glass
    outline = (f"M{pt(*g[0])}C{pt(*g[1])} {pt(*g[2])} {pt(*g[3])}L{pt(*g[4])}L{pt(*g[5])}"
               f"C{pt(*g[6])} {pt(*g[7])} {pt(*g[8])}C{pt(*g[9])} {pt(*g[10])} {pt(*g[11])}"
               f"C{pt(*g[12])} {pt(*g[13])} {pt(*g[14])}L{pt(*g[15])}L{pt(*g[16])}"
               f"C{pt(*g[17])} {pt(*g[18])} {pt(*g[19])}Z")
    w = tf([(-32, 62), (-33, 120), (-20, 205), (-8, 248), (8, 248), (20, 205), (33, 120), (32, 62)])
    wine = (f"M{pt(*w[0])}C{pt(*w[1])} {pt(*w[2])} {pt(*w[3])}L{pt(*w[4])}"
            f"C{pt(*w[5])} {pt(*w[6])} {pt(*w[7])}Z")
    rnd = random.Random(int(foot_x))
    fizz = "".join(circle(*tf([(rnd.uniform(-14, 14) * (1 - y / 300), y)])[0], rnd.uniform(1.4, 3))
                   for y in (rnd.uniform(80, 240) for _ in range(16)))
    return outline, wine, fizz


def rising(seed, columns):
    rnd = random.Random(seed)
    d = []
    for _ in range(columns):
        x, y, r = rnd.uniform(0, 1000), rnd.uniform(650, 1000), rnd.uniform(1.5, 2.5)
        top = rnd.uniform(150, 450)
        while y > top:
            d.append(circle(round(x + rnd.uniform(-3, 3)), round(y), round(r * 2) / 2))
            y -= 26 + r * 12
            r = min(r * 1.1, 7)
    return "".join(d)


_left, _right = flute(158, 14), flute(442, -14)
shape("flutes", "600x600", _left[0] + _right[0])
shape("flutes-wine", "600x600", _left[1] + _right[1])
shape("flutes-fizz", "600x600", _left[2] + _right[2])
shape("rising-bubbles", "1000x1000", rising(8, 9))


def render():
    lines = [
        "// Generated by tools/art-paths.py: edit the script and run it again, not this file.",
        "// Vector shapes of the theme artworks (art.slint). Each comment names the viewbox.",
        "",
        "export global Shapes {",
    ]
    for name, (vb, d, note) in shapes.items():
        lines.append(f"    // {vb}{' · ' + note if note else ''}")
        lines.append(f'    out property <string> {name}: "{d}";')
    lines.append("    // Digital rain columns (scene 7).")
    lines.append("    out property <[{x: float, y: float, s: float, tail: string, body: string, head: string}]> rain: [")
    lines += [f"        {c}," for c in rain_columns()]
    lines.append("    ];")
    lines.append("}")
    OUT.write_text("\n".join(lines) + "\n")
    total = sum(len(d) for _, d, _ in shapes.values())
    print(f"{len(shapes)} shapes, {total / 1024:.1f} KiB of path data -> {OUT}")


if __name__ == "__main__":
    render()
