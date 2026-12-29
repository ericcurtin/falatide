# SPDX-License-Identifier: Apache-2.0
"""The badges: six painted tiles that are one picture of the bay, two wide and three high. A is the shore, B the harbour, C the
heights in the evening light."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from glaze import BLUE, COBALT, CORAL, GREEN, LEAF, OCHRE, PALE, PLUM, ROSE, SAND, TERRA, WHITE, Painter, box, curve, oval, rgb  # noqa: E402

LEVELS = ["A1", "A2", "B1", "B2", "C1", "C2"]
DUSK, DEEPSEA, STONE, CREAM, LAMP = "#3F4FA6", "#1D6FA8", "#CFC6B8", "#FBEBC8", "#FFD24A"


def sky(p):
    y0 = 2.06
    p.wash(box(-0.1, y0, 2.1, 3.1), OCHRE, deep=0.75, pool=0, fade=((0, y0), (0, 2.62), 0.0))
    y = (p.h - np.arange(p.h)) / p.s
    red = 0.80 * np.exp(-((y - 2.42) / np.where(y < 2.42, 0.17, 0.20)) ** 2) * (y > y0)
    p.ink += (red[:, None] * (1 + 0.1 * p.grain))[..., None] * -np.log(rgb(CORAL))
    p.wash(box(-0.1, 2.40, 2.1, 3.1), DUSK, deep=1.05, pool=0, over=False, fade=((0, 2.92), (0, 2.41), 0.0))
    # The sun goes down behind the hill of the town.
    p.wash(oval(1.165, 2.505, 0.205), OCHRE, deep=0.9, pool=0.5)
    p.wash(oval(1.165, 2.505, 0.205), CORAL, deep=0.25, pool=1.4, over=False)
    for r in (0.255, 0.305):
        p.line(oval(1.165, 2.505, r), 0.006, OCHRE, deep=0.8, closed=True, smooth=False)
    for x, y, long, c in ((0.18, 2.55, 0.30, ROSE), (0.84, 2.62, 0.34, ROSE), (0.13, 2.38, 0.22, OCHRE), (0.86, 2.24, 0.20, CORAL), (1.70, 2.88, 0.40, ROSE), (0.90, 2.90, 0.3, PALE)):
        for k in range(3):
            dx, dy = p.rng.uniform(-0.05, 0.05), 0.022 * k
            p.line([(x - long / 2 + dx, y + dy), (x + dx, y + dy + 0.012), (x + long / 2 + dx, y + dy)], 0.014, c, deep=0.55, taper=1)
    for x, y, r in ((0.12, 2.86, 0.022), (0.33, 2.93, 0.014), (0.90, 2.80, 0.016), (1.22, 2.90, 0.026), (1.05, 2.72, 0.012), (1.86, 2.76, 0.018), (0.72, 2.94, 0.012), (1.45, 2.95, 0.013)):
        star = np.array([(x + (r if k % 2 == 0 else r * 0.36) * np.sin(k * np.pi / 4), y + (r if k % 2 == 0 else r * 0.36) * np.cos(k * np.pi / 4)) for k in range(8)])
        p.wash(star, "#FFF6C8", deep=0.6, pool=0)


def sea(p):
    top = 2.12
    p.wash(box(-0.1, 0.25, 2.1, top), DEEPSEA, deep=0.95, pool=0, fade=((0, 2.2), (0, 0.62), 0.42))
    p.wash(box(-0.1, 0.25, 2.1, 1.7), GREEN, deep=0.75, pool=0, over=False, fade=((0, 0.62), (0, 1.75), 0.0))
    p.line([(-0.05, top), (1.0, top)], 0.007, COBALT, taper=0, smooth=False)
    # The evening lies on the water, then rows of short waves that grow as they come nearer.
    for k in range(26):
        y = 2.095 - 0.0165 * k
        half = 0.05 + 0.006 * k
        x = 0.99 - 0.006 * k + p.rng.uniform(-0.05, 0.05)
        p.line([(x - half, y), (x, y - 0.004), (x + half, y)], 0.009, LAMP, deep=0.9, taper=1, over=True)
    for y in np.arange(2.06, 0.42, -0.062):
        near = (2.1 - y) / 1.4
        for x in np.arange(-0.05 + p.rng.uniform(0, 0.12), 2.05, 0.17 + 0.10 * near):
            if p.rng.random() < 0.36:
                continue
            a = (0.030 + 0.045 * near) * p.rng.uniform(0.7, 1.3)
            b = 0.010 + 0.018 * near
            yy = y + p.rng.uniform(-0.012, 0.012)
            p.line([(x - a, yy), (x - a / 2, yy + b), (x, yy), (x + a / 2, yy + b), (x + a, yy)], 0.006 + 0.004 * near, COBALT, deep=0.55, taper=0.9)


def beach(p):
    edge = [(-0.1, 0.80), (0.2, 0.84), (0.45, 0.79), (0.75, 0.70), (1.0, 0.56), (1.25, 0.43), (1.5, 0.35), (1.8, 0.31), (2.1, 0.33)]
    wet = curve([(x, y + 0.055) for x, y in edge])
    p.wash(np.vstack([wet, [(2.1, -0.1), (-0.1, -0.1)]]), "#E9F4F2", deep=0.9, pool=0.4, up=0.10, round_=0.02)
    p.line(wet, 0.010, BLUE, deep=0.8, taper=0)
    dry = curve(edge)
    p.wash(np.vstack([dry, [(2.1, -0.1), (-0.1, -0.1)]]), SAND, deep=1.05, pool=0.9, up=0.12, round_=0.03)
    p.wash(np.vstack([dry, [(2.1, -0.1), (-0.1, -0.1)]]), OCHRE, deep=0.40, pool=0, over=False, fade=((0, -0.1), (0, 0.8), 0.0))
    p.line([(x, y - 0.035) for x, y in edge], 0.006, TERRA, deep=0.5, taper=0.3)
    for _ in range(150):
        x, y = p.rng.uniform(0, 2), p.rng.uniform(0, 0.75)
        if y < np.interp(x, *zip(*edge)) - 0.07:
            p.wash(oval(x, y, p.rng.uniform(0.003, 0.007), n=8), TERRA, deep=0.55, pool=0, over=False)
    for k, (x, y) in enumerate(((0.40, 0.055), (0.50, 0.095), (0.58, 0.045), (1.55, 0.225), (1.64, 0.265))):
        p.wash(oval(x, y, 0.034, 0.020, 0.35 * (-1) ** k), TERRA, deep=0.38, pool=0.6, over=False)


def shell(p, x, y, r, turn=0.0, colour=CORAL, light=CREAM, ribs=9, ink=COBALT, up=1.0):
    """A scallop, its hinge below."""
    c, s = np.cos(turn), np.sin(turn)
    at = lambda q: np.stack([x + np.asarray(q)[:, 0] * c - np.asarray(q)[:, 1] * s, y + np.asarray(q)[:, 0] * s + np.asarray(q)[:, 1] * c], 1)
    low, wide = -0.82 * r, np.radians(72)
    ang = np.linspace(-wide, wide, ribs + 1)
    long = lambda a: r * (1.86 - 0.60 * (abs(a) / wide) ** 2.2)
    ears = [at([(-0.40 * r, low - 0.10 * r), (0.40 * r, low - 0.10 * r), (0.30 * r, low + 0.30 * r), (-0.30 * r, low + 0.30 * r)])]
    p.wash(ears[0], colour, deep=0.8, up=0.35 * up, round_=0.03 * r / 0.33)
    p.line(ears[0], 0.030 * r, ink, smooth=False, closed=True)
    for k in range(-3, 4):
        p.line(at([(0.085 * r * k, low - 0.09 * r), (0.075 * r * k, low + 0.05 * r)]), 0.012 * r, ink, deep=0.7)
    lobes, rim = [], []
    for a, b in zip(ang, ang[1:]):
        t = np.linspace(a, b, 12)
        k = (t - (a + b) / 2) / ((b - a) / 2)
        l = np.array([long(v) for v in t]) * (1 + 0.055 * np.sqrt(np.clip(1 - k ** 2, 0, 1)))
        arc = np.stack([np.sin(t) * l, low + np.cos(t) * l], 1)
        lobes.append(at(np.vstack([[(0, low)], arc])))
        rim.append(arc)
    whole = at(np.vstack([[(0, low)]] + rim))
    p.wash(whole, light, deep=0.9, pool=0.6, up=0.55 * up, round_=0.10 * r / 0.33)
    top, foot = at([(0, low + 1.8 * r)])[0], at([(0, low + 0.25 * r)])[0]
    for i, lobe in enumerate(lobes):
        p.wash(lobe, colour, deep=1.0 if i % 2 == 0 else 0.72, pool=1.0, over=False, fade=(top, foot, 0.12), up=0.0)
        k, there = p.mask(lobe)
        from scipy.ndimage import gaussian_filter
        p.height[there] += 0.75 * up * gaussian_filter(k, 0.055 * r * p.s) * k
    # Rings of growth.
    for f, d in ((0.52, 0.45), (0.70, 0.6), (0.86, 0.75)):
        t = np.linspace(-wide * 0.96, wide * 0.96, 60)
        l = np.array([long(v) for v in t]) * f
        p.line(at(np.stack([np.sin(t) * l, low + np.cos(t) * l], 1)), 0.035 * r, colour, deep=d, taper=0.9, smooth=False)
    for a in ang[1:-1]:
        p.line(at([(np.sin(a) * v, low + np.cos(a) * v) for v in np.array([0.20 * r, 0.6 * r, 1.1 * r, long(a) * 0.99])]), 0.026 * r, ink, deep=0.95, taper=0.8)
    p.line(whole, 0.040 * r, ink, smooth=False, closed=True)


def star_fish(p, x, y, r, turn, colour=OCHRE):
    pts = []
    for k in range(10):
        a = turn + k * np.pi / 5
        q = r if k % 2 == 0 else r * 0.42
        pts.append((x + q * np.sin(a), y + q * np.cos(a)))
    form = curve(pts, closed=True, n=8)
    p.drawn(form, colour, 0.011, up=0.7, round_=0.03, pool=0.9)
    for k in range(5):
        a = turn + k * 2 * np.pi / 5
        for q in (0.25, 0.45, 0.65):
            p.wash(oval(x + r * q * np.sin(a), y + r * q * np.cos(a), 0.008, n=10), CORAL, deep=0.9, pool=0, over=False)


def a1(p):
    p.wash(oval(0.53, 0.20, 0.30, 0.055), TERRA, deep=0.42, pool=0.2, soft=0.012, over=False)
    shell(p, 0.50, 0.485, 0.315, turn=0.16)
    star_fish(p, 0.862, 0.330, 0.098, 0.3)
    # A small one for company, and a wisp of weed.
    shell(p, 0.215, 0.120, 0.062, turn=-0.4, colour=BLUE, light="#EAF1FA", ribs=6, up=0.6)
    for k in range(3):
        p.line([(0.06 + 0.03 * k, 0.25), (0.08 + 0.03 * k, 0.29), (0.06 + 0.045 * k, 0.33 + 0.02 * k)], 0.011, LEAF, deep=0.9, taper=1)


def a2(p):
    """A boat that waits at the edge of the water."""
    p.wash(oval(1.52, 0.335, 0.41, 0.045), COBALT, deep=0.5, pool=0.2, soft=0.012, over=False)
    rail = curve([(1.075, 0.755), (1.22, 0.640), (1.42, 0.590), (1.62, 0.592), (1.80, 0.640), (1.925, 0.715)])
    keel = curve([(1.925, 0.715), (1.89, 0.52), (1.80, 0.385), (1.55, 0.330), (1.33, 0.345), (1.19, 0.44), (1.075, 0.755)])
    far = curve([(1.075, 0.755), (1.30, 0.735), (1.55, 0.725), (1.78, 0.735), (1.925, 0.715)])
    p.drawn(np.vstack([rail, far[::-1]]), TERRA, 0.011, deep=0.95, pool=0.8, up=0.2)
    for x in (1.33, 1.50, 1.67):
        p.drawn(np.array([(x - 0.028, 0.62), (x + 0.028, 0.618), (x + 0.040, 0.722), (x - 0.020, 0.724)]), CREAM, 0.007, deep=1)
    hull = np.vstack([rail, keel])
    p.drawn(hull, GREEN, 0.014, pool=0.9, up=0.9, round_=0.07)
    band = lambda a, b: np.vstack([rail - [0, a], (rail - [0, b])[::-1]])
    p.wash(band(0.0, 0.050), CORAL, inside=hull, pool=0.8)
    p.wash(band(0.050, 0.098), OCHRE, inside=hull, pool=0.8)
    for d in (0.050, 0.098):
        p.line((rail - [0, d])[3:-3], 0.007, taper=0)
    p.line(curve([(1.17, 0.50), (1.33, 0.425), (1.58, 0.405), (1.84, 0.47)]), 0.007, deep=0.7)
    p.line(rail, 0.018, taper=0)
    # The eye that finds the way home.
    p.drawn(oval(1.225, 0.515, 0.046, 0.034, -0.5), "#FFFFFF", 0.008, deep=0.2, up=0.15)
    p.wash(oval(1.220, 0.513, 0.018), COBALT, pool=0)
    # An oar, and a bottle with a letter on the sand.
    oar = curve([(1.36, 0.70), (1.60, 0.80), (1.86, 0.905)])
    p.drawn(np.vstack([oar + [-0.004, 0.010], oar[::-1] + [0.004, -0.010]]), TERRA, 0.007, up=0.3)
    p.drawn(oval(1.905, 0.925, 0.062, 0.024, 0.40), OCHRE, 0.007, up=0.3)
    bottle = curve([(1.52, 0.115), (1.55, 0.170), (1.72, 0.185), (1.78, 0.165), (1.845, 0.165), (1.850, 0.130), (1.785, 0.122), (1.73, 0.085), (1.56, 0.075)], closed=True, n=8)
    bottle -= [0.42, -0.025]
    p.drawn(bottle, "#BFE3DC", 0.010, pool=1.5, up=0.6, round_=0.03)
    p.drawn(np.array([(1.575, 0.100), (1.70, 0.112), (1.695, 0.160), (1.572, 0.148)]) - [0.42, -0.025], CREAM, 0.006)
    p.drawn(np.array([(1.845, 0.128), (1.885, 0.131), (1.882, 0.168), (1.842, 0.166)]) - [0.42, -0.025], TERRA, 0.007, up=0.4)


def gull(p, x, y, r, ink=COBALT):
    p.line([(x - r, y + 0.28 * r), (x - 0.5 * r, y + 0.42 * r), (x, y), (x + 0.5 * r, y + 0.46 * r), (x + r, y + 0.22 * r)], 0.16 * r, "#FFFFFF", deep=0.1, taper=1, over=True)
    p.line([(x - r, y + 0.30 * r), (x - 0.5 * r, y + 0.47 * r), (x, y + 0.02 * r), (x + 0.5 * r, y + 0.51 * r), (x + r, y + 0.25 * r)], 0.10 * r, ink, taper=1)


def b1(p):
    """A boat under sail in the middle of the bay."""
    p.move(0.93, (0.5, 1.5), (0.470, 1.530))
    for k in range(4):
        w = 0.33 - 0.05 * k
        p.line([(0.5 - w, 1.105 - 0.030 * k), (0.5, 1.093 - 0.030 * k), (0.5 + w, 1.105 - 0.030 * k)], 0.014, "#F4FBFA", deep=0.1, taper=1, over=True)
    p.move(0.93, (0.5, 1.5), (0.470, 1.530))
    main = np.vstack([curve([(0.535, 1.945), (0.70, 1.72), (0.80, 1.50), (0.855, 1.305)]), curve([(0.855, 1.305), (0.70, 1.275), (0.535, 1.300)])])
    jib = np.vstack([curve([(0.488, 1.890), (0.34, 1.62), (0.165, 1.330)]), curve([(0.165, 1.330), (0.33, 1.300), (0.488, 1.335)])])
    p.drawn(main, CREAM, 0.012, pool=0.7, up=0.9, round_=0.09)
    for a, b in ((1.42, 1.52), (1.62, 1.72), (1.82, 1.99)):
        p.wash(np.array([(0.4, a), (0.95, a - 0.05), (0.95, b - 0.05), (0.4, b)]), CORAL, inside=main, pool=0.7, deep=0.95, over=False)
    p.line(main, 0.012, smooth=False, closed=True)
    p.drawn(jib, OCHRE, 0.012, pool=0.9, up=0.8, round_=0.07)
    p.wash(oval(0.385, 1.475, 0.052), CORAL, pool=0.5)
    p.line(oval(0.385, 1.475, 0.052), 0.007, smooth=False, closed=True)
    p.line([(0.512, 1.985), (0.512, 1.26)], 0.018, PLUM, smooth=False, taper=0, up=0.4)
    p.drawn(np.array([(0.512, 1.985), (0.60, 1.962), (0.512, 1.935)]), GREEN, 0.006)
    rail = curve([(0.145, 1.285), (0.32, 1.235), (0.52, 1.222), (0.74, 1.235), (0.875, 1.262)])
    hull = np.vstack([rail, curve([(0.875, 1.262), (0.815, 1.145), (0.70, 1.098), (0.40, 1.098), (0.26, 1.140), (0.145, 1.285)])])
    p.drawn(hull, BLUE, 0.014, pool=0.8, up=0.9, round_=0.05)
    p.wash(np.vstack([rail, (rail - [0, 0.036])[::-1]]), "#FFFFFF", deep=0.1, inside=hull)
    p.line(rail - [0, 0.036], 0.007)
    p.line(rail, 0.016, taper=0)
    for x in (0.34, 0.48, 0.62):
        p.drawn(oval(x, 1.163, 0.017), OCHRE, 0.006)
    p.move()
    gull(p, 0.165, 1.82, 0.085)
    gull(p, 0.865, 1.90, 0.055)


def house(p, x0, x1, y0, y1, wall, roof=TERRA, lit=False, windows=2, floors=2, small=1.0, door=True, line=0.009):
    w = x1 - x0
    p.drawn(box(x0, y0, x1, y1), wall, line, deep=0.95, pool=0.8, up=0.35, round_=0.03 * small)
    p.drawn(np.array([(x0 - 0.05 * w, y1), (x1 + 0.05 * w, y1), (x1 - 0.06 * w, y1 + 0.30 * w * small), (x0 + 0.06 * w, y1 + 0.30 * w * small)]), roof, line, pool=0.9, up=0.55, round_=0.02)
    for k in np.linspace(0.08, 0.92, 7)[1:-1]:
        p.line([(x0 + k * w, y1 + 0.02 * w), (x0 + (0.5 + (k - 0.5) * 0.86) * w, y1 + 0.27 * w * small)], line * 0.55, smooth=False, deep=0.7)
    h = (y1 - y0) / floors
    for f in range(floors):
        for i in range(windows):
            cx, cy = x0 + w * (i + 1) / (windows + 1), y0 + h * (f + 0.52)
            a, b = 0.085 * w, 0.24 * h
            if f == 0 and door and i == windows // 2:
                p.drawn(np.vstack([box(cx - a * 1.1, y0, cx + a * 1.1, cy)[[3, 0, 1, 2]], oval(cx, cy, a * 1.1, n=10, start=0, end=np.pi)]), GREEN if not lit else PLUM, line * 0.8, pool=0.8)
                continue
            p.drawn(box(cx - a, cy - b, cx + a, cy + b), LAMP if lit else "#CFE3F4", line * 0.75, deep=1.05, pool=0.3)
            p.line([(cx, cy - b), (cx, cy + b)], line * 0.5, smooth=False)
            if not lit:
                for s in (-1, 1):
                    p.drawn(box(cx + s * a if s > 0 else cx - 1.75 * a, cy - b, cx + 1.75 * a if s > 0 else cx - a, cy + b), GREEN, line * 0.6, pool=0.8)


def quay(p):
    """The land on the right: the wall of the harbour, and the hill behind it."""
    hill = curve([(1.02, 1.05), (0.985, 1.28), (1.025, 1.50), (0.965, 1.72), (0.930, 1.93), (1.00, 2.10), (1.10, 2.20), (1.25, 2.31), (1.45, 2.42), (1.62, 2.44), (1.85, 2.36), (2.1, 2.28)])
    land = np.vstack([hill, [(2.1, 1.0), (1.02, 1.0)]])
    p.line(hill - [0.014, 0], 0.022, "#F4FBFA", deep=0.1, taper=0, over=True)
    p.wash(land, LEAF, deep=0.85, pool=0.8, up=0.35, round_=0.05)
    p.wash(land, DUSK, deep=0.55, pool=0, over=False, fade=((0, 2.45), (0, 1.9), 0.1))
    p.line(hill, 0.010, taper=0)
    # The way up, from the harbour to the church.
    road = curve([(2.10, 1.70), (1.93, 1.795), (1.72, 1.850), (1.640, 1.930), (1.655, 2.030), (1.640, 2.130), (1.560, 2.30), (1.55, 2.40)])
    p.line(road, 0.062, "#FFFFFF", deep=0.1, taper=0.25, over=True)
    p.line(road, 0.062, SAND, deep=1.0, taper=0.25)
    for k, (x, y) in enumerate(((1.09, 1.80), (1.225, 1.865), (1.42, 1.925), (1.865, 1.885), (1.09, 1.905))):
        r = 0.034 + 0.005 * (k % 3)
        p.drawn(curve([(x, y + 1.8 * r), (x + 0.75 * r, y + r), (x + 0.6 * r, y), (x - 0.6 * r, y), (x - 0.75 * r, y + r)], closed=True, n=6), GREEN if k % 2 else LEAF, 0.007, up=0.6, pool=0.9)
    wall = np.vstack([curve([(1.015, 1.062), (1.3, 1.056), (1.7, 1.054), (2.1, 1.056)]), [(2.1, 0.955), (1.03, 0.955)]])
    p.drawn(wall, STONE, 0.011, pool=0.9, up=0.5, round_=0.03)
    for y, n, off in ((1.006, 9, 0.04),):
        p.line([(1.02, y), (1.5, y - 0.004), (2.05, y)], 0.005, deep=0.55, taper=0)
        for x in np.linspace(1.08, 2.0, n) + off:
            p.line([(x, y), (x + 0.002, y + 0.05)], 0.005, deep=0.55, smooth=False, taper=0)


def b2(p):
    """The houses of the harbour, and the tram that comes down its street."""
    foot = 1.210
    house(p, 1.040, 1.300, foot, 1.675, ROSE, windows=2, floors=2)
    house(p, 1.325, 1.650, foot, 1.840, "#EAF1FA", windows=2, floors=3, door=False)
    for i in range(8):
        for j in range(2):
            p.wash(oval(1.325 + 0.0406 * (i + 0.5), 1.590 + 0.0406 * (j + 0.5), 0.0175, n=4), BLUE, pool=0.2)
    house(p, 1.675, 1.965, foot, 1.640, OCHRE, windows=2, floors=2)
    # The street, paved, and the two rails in it.
    street = np.array([(1.02, 1.055), (2.10, 1.055), (2.10, foot + 0.012), (1.02, foot + 0.012)])
    p.wash(street, "#E2D9C8", deep=1.0, pool=0.4, up=0.25, round_=0.02)
    for _ in range(46):
        x, y = p.rng.uniform(1.04, 2.0), p.rng.uniform(1.07, foot)
        p.line([(x - 0.016, y), (x, y + 0.007), (x + 0.018, y - 0.002)], 0.005, COBALT, deep=0.45, taper=1)
    p.line([(1.02, foot + 0.012), (1.5, foot + 0.010), (2.10, foot + 0.012)], 0.008, taper=0)
    for near, far in ((1.165, 1.290), (1.445, 1.490)):
        for wide, colour, deep in ((0.034, "#59606E", 1.0), (0.013, "#F6F7F8", 0.6)):
            a, b = wide / 2, wide / 2 * 0.7
            p.wash(np.array([(near - a, 1.056), (near + a, 1.056), (far + b, foot), (far - b, foot)]), colour, deep=deep, pool=0)
    p.line([(1.015, 1.058), (1.5, 1.055), (2.10, 1.056)], 0.011, taper=0)
    # The wire, and little flags from house to house.
    p.line([(1.02, 1.792), (1.5, 1.776), (2.10, 1.792)], 0.006, taper=0)
    rope = curve([(1.06, 1.735), (1.25, 1.692), (1.45, 1.697), (1.70, 1.692), (1.95, 1.735)])
    p.line(rope, 0.005, taper=0)
    for k, t in enumerate(np.linspace(0.04, 0.96, 13)):
        x, y = rope[int(t * (len(rope) - 1))]
        p.drawn(np.array([(x - 0.022, y), (x + 0.022, y), (x, y - 0.052)]), (CORAL, OCHRE, GREEN, BLUE)[k % 4], 0.004)
    p.move(1.0, (0, 0), (0, 0.040))
    tram(p)
    p.move()


def tram(p):
    """The one of the harbour: from before and a little from its side."""
    p.wash(np.array([(1.20, 1.105), (1.53, 1.100), (1.76, 1.160), (1.60, 1.185), (1.24, 1.170)]), COBALT, deep=0.55, pool=0, soft=0.008, over=False)
    x0, x1, x2 = 1.215, 1.525, 1.745
    # Something on the side: along from 0 to 1, up from the skirt.
    side = lambda q: np.array([(x1 + (x2 - x1) * a, 1.150 + 0.030 * a + b * (1 - 0.13 * a)) for a, b in q])
    # Small wheels, half hidden behind the skirt, on the rail.
    for a in (0.20, 0.72):
        c = side([(a, -0.010)])[0]
        p.drawn(oval(c[0], c[1], 0.019, 0.026), "#59606E", 0.007, pool=0.5)
    p.drawn(side([(0, 0), (1, 0), (1, 0.200), (0, 0.200)]), "#DE9A12", 0.011, pool=0.6, up=0.7, round_=0.03)
    p.drawn(side([(0, 0.200), (1, 0.200), (1, 0.405), (0, 0.405)]), "#EADBB4", 0.011, pool=0.6, up=0.7, round_=0.03)
    p.drawn(side([(0, 0.188), (1, 0.188), (1, 0.216), (0, 0.216)]), CORAL, 0.007)
    for a in (0.08, 0.38, 0.68):
        p.drawn(side([(a, 0.245), (a + 0.23, 0.245), (a + 0.23, 0.375), (a, 0.375)]), "#A9CFE4", 0.008, pool=0.8)
    # The roof in two steps, and the pole up to the wire.
    p.drawn(np.array([(x0 - 0.018, 1.548), (x1 + 0.012, 1.548), (x2 + 0.020, 1.522), (x2 + 0.014, 1.552), (x1 + 0.004, 1.588), (x0 - 0.006, 1.588)]), CREAM, 0.011, up=0.8, pool=0.5)
    p.drawn(np.array([(x0 + 0.055, 1.588), (x1 - 0.030, 1.588), (x2 - 0.035, 1.562), (x2 - 0.045, 1.588), (x1 - 0.040, 1.618), (x0 + 0.065, 1.618)]), OCHRE, 0.010, up=0.8, pool=0.6)
    p.line([(1.500, 1.612), (1.690, 1.738)], 0.012, taper=0, smooth=False, up=0.3)
    p.drawn(oval(1.692, 1.740, 0.013), PLUM, 0.005)
    # Its face.
    low = curve([(x0, 1.345), (x0, 1.170), (x0 + 0.020, 1.148), (x1 - 0.020, 1.148), (x1, 1.170), (x1, 1.345)], n=6)
    p.drawn(low, OCHRE, 0.013, pool=0.8, up=1.0, round_=0.04)
    p.drawn(box(x0, 1.340, x1, 1.552), CREAM, 0.013, pool=0.6, up=1.0, round_=0.04)
    p.drawn(box(x0 - 0.004, 1.330, x1 + 0.004, 1.358), CORAL, 0.008, pool=0.3)
    m = (x0 + x1) / 2
    for a, b in ((-0.133, -0.057), (-0.042, 0.042), (0.057, 0.133)):
        p.drawn(box(m + a, 1.383, m + b, 1.495), "#BFDDF2", 0.009, pool=0.9)
        p.line([(m + a + 0.016, 1.405), (m + a + 0.044, 1.470)], 0.008, "#FFFFFF", deep=0.1, over=True)
    p.drawn(box(m - 0.080, 1.512, m + 0.080, 1.572), COBALT, 0.008, pool=0.3, up=0.6)
    p.wash(box(m - 0.062, 1.527, m + 0.062, 1.558), CREAM, deep=0.6)
    p.drawn(oval(m, 1.252, 0.047), "#FFFFFF", 0.011, deep=0.2, up=0.9)
    p.drawn(oval(m, 1.252, 0.030), "#FFE48A", 0.007, pool=0.8)
    for x in (m - 0.112, m + 0.112):
        p.drawn(oval(x, 1.232, 0.016), CORAL, 0.006, up=0.4)
    p.drawn(np.array([(x0 + 0.015, 1.112), (x1 - 0.015, 1.112), (x1 - 0.010, 1.156), (x0 + 0.010, 1.156)]), CORAL, 0.010, pool=0.7, up=0.8)


def c1(p):
    """The lighthouse on its rock, and its light over the bay."""
    y, x = np.mgrid[0:p.h, 0:p.w]
    x, y = x / p.s - 0.5, (p.h - y) / p.s - 2.715
    for turn, long, wide in ((0.10, 1.05, 0.20), (np.pi + 0.06, 0.80, 0.18)):
        u, v = x * np.cos(turn) + y * np.sin(turn), -x * np.sin(turn) + y * np.cos(turn)
        light = np.clip(1 - np.abs(v) / np.maximum(wide * u + 0.012, 1e-6), 0, 1) ** 0.5 * (u > 0) * np.clip(1 - u / long, 0, 1) ** 0.8
        p.ink = p.ink * (1 - 0.92 * light[..., None]) + 0.45 * light[..., None] * -np.log(rgb("#FFEFA0"))
    rock = curve([(-0.05, 2.055), (0.08, 2.115), (0.17, 2.200), (0.30, 2.255), (0.45, 2.290), (0.62, 2.280), (0.74, 2.215), (0.86, 2.125), (0.93, 2.055), (0.70, 2.020), (0.40, 2.012), (0.10, 2.022)], closed=True, n=8)
    p.drawn(rock, "#9C8FA6", 0.012, pool=1.0, up=0.9, round_=0.06)
    p.wash(curve([(0.13, 2.17), (0.30, 2.255), (0.45, 2.290), (0.62, 2.280), (0.74, 2.215), (0.60, 2.225), (0.40, 2.235)], closed=True, n=8), LEAF, pool=0.8)
    for q in ([(0.20, 2.17), (0.27, 2.11), (0.25, 2.05)], [(0.44, 2.21), (0.48, 2.13), (0.45, 2.04)], [(0.68, 2.19), (0.66, 2.12), (0.72, 2.05)]):
        p.line(q, 0.009, deep=0.8, taper=1)
    p.line([(0.02, 2.028), (0.25, 2.005), (0.50, 1.998), (0.78, 2.006), (0.97, 2.032)], 0.014, "#F4FBFA", deep=0.1, over=True, taper=0.6)
    lo, hi, y0, y1 = 0.112, 0.074, 2.262, 2.650
    at = lambda f: lo + (hi - lo) * f
    tower = np.array([(0.5 - lo, y0), (0.5 + lo, y0), (0.5 + hi, y1), (0.5 - hi, y1)])
    p.drawn(tower, "#FFFFFF", 0.013, deep=0.2, up=1.0, round_=0.07)
    for a, b in ((0.17, 0.36), (0.55, 0.74)):
        ya, yb = y0 + (y1 - y0) * a, y0 + (y1 - y0) * b
        p.drawn(np.array([(0.5 - at(a), ya), (0.5 + at(a), ya), (0.5 + at(b), yb), (0.5 - at(b), yb)]), CORAL, 0.009, pool=0.9)
    p.wash(np.array([(0.5 + 0.35 * lo, y0), (0.5 + lo, y0), (0.5 + hi, y1), (0.5 + 0.35 * hi, y1)]), COBALT, deep=0.22, pool=0, over=False)
    p.drawn(np.vstack([box(0.472, 2.262, 0.528, 2.310)[[3, 0, 1, 2]], oval(0.5, 2.310, 0.028, n=10, end=np.pi)]), GREEN, 0.008)
    p.drawn(oval(0.5, 2.452, 0.018, 0.026), LAMP, 0.007)
    p.drawn(box(0.385, 2.645, 0.615, 2.672), PLUM, 0.008, up=0.5)
    p.drawn(box(0.440, 2.672, 0.560, 2.765), LAMP, 0.010, pool=0.2, up=0.4)
    p.wash(oval(0.5, 2.715, 0.030), "#FFFDF0", deep=0.4, pool=0)
    for x in (0.470, 0.530):
        p.line([(x, 2.672), (x, 2.765)], 0.006, smooth=False, taper=0)
    p.drawn(np.vstack([[(0.425, 2.765), (0.575, 2.765)], oval(0.5, 2.765, 0.075, 0.075, n=16, end=np.pi)]), CORAL, 0.011, up=0.8)
    p.drawn(oval(0.5, 2.856, 0.014), OCHRE, 0.006)
    gull(p, 0.155, 2.46, 0.060)
    gull(p, 0.800, 2.42, 0.045)


def c2(p):
    """The whole town goes up the hill, and its windows are lit."""
    def tree(x, y, r):
        p.drawn(curve([(x, y + 2.3 * r), (x + 0.60 * r, y + r), (x + 0.48 * r, y), (x - 0.48 * r, y), (x - 0.60 * r, y + r)], closed=True, n=6), LEAF, 0.008, up=0.6, pool=0.9)

    # The church on the top, with a fish for the wind.
    p.drawn(box(1.420, 2.340, 1.660, 2.560), CREAM, 0.012, pool=0.8, up=0.5)
    p.drawn(np.array([(1.400, 2.560), (1.680, 2.560), (1.540, 2.668)]), TERRA, 0.012, up=0.5)
    p.drawn(box(1.660, 2.340, 1.790, 2.725), CREAM, 0.012, pool=0.8, up=0.7)
    p.drawn(np.vstack([[(1.648, 2.725), (1.802, 2.725)], oval(1.725, 2.725, 0.077, 0.098, n=16, end=np.pi)]), BLUE, 0.012, up=0.9)
    p.line([(1.725, 2.820), (1.725, 2.885)], 0.009, taper=0, smooth=False)
    fish = np.array([(1.672, 2.878), (1.712, 2.898), (1.755, 2.880), (1.782, 2.900), (1.782, 2.856), (1.755, 2.874), (1.712, 2.857)])
    p.drawn(curve(fish, closed=True, n=6), OCHRE, 0.007)
    p.drawn(np.vstack([box(1.697, 2.605, 1.753, 2.660)[[3, 0, 1, 2]], oval(1.725, 2.660, 0.028, n=10, end=np.pi)]), LAMP, 0.008, pool=0.2)
    p.drawn(oval(1.540, 2.595, 0.026), LAMP, 0.008, pool=0.2)
    for x in (1.478, 1.602):
        p.drawn(np.vstack([box(x - 0.020, 2.420, x + 0.020, 2.490)[[3, 0, 1, 2]], oval(x, 2.490, 0.020, n=10, end=np.pi)]), LAMP, 0.007, pool=0.2)
    tree(1.900, 2.400, 0.050)
    # Three rows of houses, the nearest in front.
    for x, y, w, h, wall in (
        (1.215, 2.265, 0.250, 0.185, ROSE), (1.880, 2.265, 0.235, 0.185, OCHRE), (1.545, 2.165, 0.270, 0.180, "#D9C3DE"),
        (1.335, 2.105, 0.265, 0.190, "#C9D6EE"), (1.780, 2.100, 0.255, 0.190, ROSE),
        (1.165, 2.015, 0.270, 0.195, OCHRE), (1.495, 2.010, 0.250, 0.185, ROSE)):
        house(p, x - w / 2, x + w / 2, y, y + h, wall, lit=True, windows=2, floors=1 if h < 0.18 else 2, line=0.0085)
    tree(1.055, 2.225, 0.044)
    tree(1.670, 2.045, 0.040)
    tree(1.955, 2.225, 0.044)


FONT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../generated/fonts/falatide-bold.ttf")


def plate(p, x, y, words, high=0.098, font=FONT):
    """A little sign with the level, always in the same corner."""
    a, b = 0.125, 0.082
    form = curve([(x - a, y - 0.6 * b), (x - a, y + 0.6 * b), (x - 0.78 * a, y + b), (x + 0.78 * a, y + b), (x + a, y + 0.6 * b), (x + a, y - 0.6 * b), (x + 0.78 * a, y - b), (x - 0.78 * a, y - b)], closed=True, n=8)
    p.drawn(form, "#FFFFFF", 0.013, deep=0.1, up=0.9, round_=0.02)
    p.text(words, font, x, y, high, up=0.15)


# The colour and the pattern of each language that is learned, so that nobody needs the colour to tell them apart.
FRAMES = {"pt": ("#2450B8", "waves"), "br": ("#148A5B", "leaves"), "es": ("#D9482F", "stars"), "en": ("#6A3C86", "rope")}


def frame(lang, wide, high, edge=0.17, scale=800, seed=9):
    """A border of glazed tiles around something so large."""
    colour, pattern = FRAMES[lang]
    p = Painter(wide + 2 * edge, high + 2 * edge, scale, seed)
    p.wash(box(-0.1, -0.1, p.wide + 0.1, p.high + 0.1), colour, deep=1.0, pool=0, up=0.0)
    for d, w in ((0.016, 0.012), (edge - 0.016, 0.012)):
        p.line(box(d, d, p.wide - d, p.high - d), w, "#FFFFFF", deep=0.05, smooth=False, closed=True, over=True, taper=0)
    light = dict(colour="#FFF7E0", deep=0.6, pool=0.3, up=0.6, round_=0.012)
    for side, long in ((0, wide + edge), (1, high + edge), (2, wide + edge), (3, high + edge)):
        n = max(round(long / 0.155), 1)
        c = [(edge / 2, edge / 2), (p.wide - edge / 2, edge / 2), (p.wide - edge / 2, p.high - edge / 2), (edge / 2, p.high - edge / 2)][side]
        u = np.array([(1, 0), (0, 1), (-1, 0), (0, -1)][side], float)
        v = np.array([-u[1], u[0]])
        put = lambda q: np.asarray(c) + np.asarray(q, float)[:, :1] * u + np.asarray(q, float)[:, 1:] * v
        step = long / n
        for k in range(n):
            m = (k + 0.5) * step
            if pattern == "waves":
                p.line(put([(m - 0.55 * step, -0.030), (m - 0.25 * step, -0.022), (m, 0.028), (m + 0.22 * step, 0.030), (m + 0.26 * step, 0.004), (m + 0.10 * step, 0.000)]), 0.019, "#FFF7E0", deep=0.6, taper=0.5, over=True, up=0.5)
            elif pattern == "leaves":
                for s in (-1, 1):
                    p.wash(put(curve([(m - 0.34 * step, 0.004 * s), (m, 0.044 * s), (m + 0.40 * step, 0.038 * s), (m + 0.12 * step, 0.012 * s)], closed=True, n=6)), **light)
            elif pattern == "stars":
                r = 0.043
                p.wash(put([((r if i % 2 == 0 else 0.62 * r) * np.sin(i * np.pi / 8) + m, (r if i % 2 == 0 else 0.62 * r) * np.cos(i * np.pi / 8)) for i in range(16)]), **light)
                p.wash(put(oval(m, 0, 0.013, n=12)), OCHRE, pool=0)
            else:
                p.wash(put(curve([(m - 0.50 * step, -0.032), (m - 0.18 * step, -0.030), (m + 0.50 * step, 0.032), (m + 0.18 * step, 0.030)], closed=True, n=6)), **light)
        if pattern == "leaves":
            p.line(put([(0.03, 0), (long - 0.03, 0)]), 0.008, "#FFF7E0", deep=0.6, taper=0, smooth=False, over=True)
    return p


def bay(scale=800, seed=5, plates=True, font=FONT):
    p = Painter(2, 3, scale, seed)
    sky(p)
    sea(p)
    quay(p)
    c1(p)
    c2(p)
    b2(p)
    b1(p)
    beach(p)
    a2(p)
    a1(p)
    for k, name in enumerate(LEVELS if plates else []):
        plate(p, k % 2 + 0.845, k // 2 + 0.115, name, font=font)
    return p


def ring(p, x, y, r0, r1, lang, start, end):
    """A part of a round border, in the colour and the pattern of a language."""
    colour, pattern = FRAMES[lang]
    t = np.linspace(start, end, 90)
    arc = lambda r, u: np.stack([x + r * np.cos(u), y + r * np.sin(u)], 1)
    p.wash(np.vstack([arc(r1, t), arc(r0, t[::-1])]), colour, pool=0.4, up=0.5, round_=0.03)
    m, w = (r0 + r1) / 2, (r1 - r0) / 0.17
    n = round((end - start) * m / (0.155 * w))
    for k in range(n):
        a = start + (end - start) * (k + 0.5) / n
        c, s = np.cos(a), np.sin(a)
        put = lambda q: np.stack([x + (m + np.asarray(q)[:, 1] * w) * c - np.asarray(q)[:, 0] * w * s, y + (m + np.asarray(q)[:, 1] * w) * s + np.asarray(q)[:, 0] * w * c], 1)
        if pattern == "waves":
            p.line(put([(-0.085, -0.030), (-0.039, -0.022), (0, 0.028), (0.034, 0.030), (0.040, 0.004), (0.015, 0.0)]), 0.019 * w, "#FFF7E0", deep=0.6, taper=0.5, over=True, up=0.5)
        else:
            for q in (-1, 1):
                p.wash(put(curve([(-0.053, 0.004 * q), (0, 0.044 * q), (0.062, 0.038 * q), (0.019, 0.012 * q)], closed=True, n=6)), "#FFF7E0", deep=0.6, pool=0.3, up=0.6, round_=0.012)
    for r in (r0, r1):
        p.line(arc(r, t), 0.012, taper=0, smooth=False)


def knot(learned, scale=600):
    """Two shells of two shores, for a course from one kind of Portuguese to the other. The one that is learned is in its colours."""
    p = Painter(2.4, 2.4, scale, 3)
    c = 1.2
    p.wash(oval(c, c, 0.95, n=120), GREEN, deep=0.75, pool=0.3, fade=((0, 0.3), (0, 1.45), 0.10))
    p.wash(oval(c, c, 0.95, n=120), ROSE, deep=0.75, pool=0, over=False, fade=((0, 2.2), (0, 1.25), 0.0))
    for y in np.arange(0.36, 1.30, 0.105):
        half = np.sqrt(max(0.90 ** 2 - (y - c) ** 2, 0))
        for x in np.arange(c - half + 0.10 * (round(y * 100) % 2 + 1), c + half - 0.08, 0.235):
            p.line([(x - 0.07, y), (x - 0.035, y + 0.026), (x, y), (x + 0.035, y + 0.026), (x + 0.07, y)], 0.009, BLUE, deep=0.55, taper=0.9)
    ring(p, c, c, 0.95, 1.16, "pt", np.pi / 2, 3 * np.pi / 2)
    ring(p, c, c, 0.95, 1.16, "br", -np.pi / 2, np.pi / 2)
    for lang, x, turn, ribs in (("pt", 0.745, 0.42, 9), ("br", 1.655, -0.42, 6)):
        mine = lang == learned
        p.wash(oval(x, 1.10, 0.30, 0.06), COBALT, deep=0.25, pool=0, soft=0.02, over=False)
        shell(p, x, 1.40, 0.335 if mine else 0.265, turn, FRAMES[lang][0] if mine else "#E4DCCB", "#FFF6DF" if mine else "#FFFDF6", ribs)
    return p


def sign(words, wide, high=0.17, scale=800, font=FONT, colour=COBALT, below=None):
    """A narrow tile with words on it."""
    p = Painter(wide, high, scale, 4)
    p.wash(box(-0.1, -0.1, wide + 0.1, high + 0.1), "#FFFFFF", deep=0.05, pool=0)
    p.line(box(0.014, 0.014, wide - 0.014, high - 0.014), 0.010, colour, smooth=False, closed=True, taper=0)
    p.text(words, font, wide / 2, high * (0.5 if below is None else 0.64), high * (0.50 if below is None else 0.36), up=0.2)
    if below:
        p.text(below, font, wide / 2, high * 0.27, high * 0.21, up=0.1)
    return p


def bare(p, seed=8):
    """The same picture before it is there: plaster, and on it only what a painter draws first, in red earth."""
    q = Painter(p.wide, p.high, p.s, seed)
    wall = np.array([0.80, 0.745, 0.665]) * (1 + 0.035 * q.grain[..., None])
    a = (np.clip(p.lines, 0, 1) * np.clip(0.80 + 0.16 * q.noise(30), 0, 1))[..., None]
    return np.clip(wall * (1 - a) + np.array([0.60, 0.27, 0.18]) * a, 0, 1)


def save(p, path):
    from PIL import Image
    Image.fromarray((p.picture() * 255).astype(np.uint8)).save(path + ".png")
    from scipy.ndimage import gaussian_filter
    Image.fromarray((np.clip(gaussian_filter(p.height, 0.0032 * p.s) / 1.6, 0, 1) * 65535).astype(np.uint16)).save(path + "-height.png")
    Image.fromarray((np.clip(p.lines, 0, 1) * 255).astype(np.uint8)).save(path + "-lines.png")


def rope(p, middle, colour, wide=0.040):
    """A twisted rope over the picture: `middle` is a line of (x, y, height), in units of its thickness for the height."""
    from scipy.ndimage import gaussian_filter
    q = np.asarray(middle, float)
    c = np.stack([curve(np.stack([q[:, k], q[:, k]], 1), n=40)[:, 0] for k in range(3)], 1)
    way = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c[:, :2], axis=0), axis=1))]
    u = np.linspace(0, way[-1], int(way[-1] * p.s * 2.5))
    c = np.stack([np.interp(u, way, c[:, k]) for k in range(3)], 1)
    d = np.gradient(c[:, :2], axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    side = np.linspace(-1, 1, int(wide * 2 * p.s * 2.2))
    x = c[:, :1] - d[:, 1:] * side * wide
    y = c[:, 1:2] + d[:, :1] * side * wide
    # Round, and three strands that go around each other.
    twist = np.abs(np.sin(u[:, None] / wide * 0.95 + side * 1.25))
    up = np.sqrt(1 - side ** 2) * 0.75 + 0.30 * twist ** 0.7 + c[:, 2:]
    ink = np.where((np.abs(side) > 0.86) | (twist < 0.20), 1.0, 0.0)
    return np.stack([x.ravel(), y.ravel(), up.ravel(), ink.ravel()], 1), rgb(colour)


def tie(p, x, y, k=0.40):
    """The knot between the two shells. Where one rope is over the other the higher one is seen."""
    from scipy.ndimage import gaussian_filter
    ends = [(-1.12, 1.18, 0.1), (-1.22, 0.72, 0.0)]
    one = ends + [(-0.95, 0.22, 0.3), (-0.50, 0.13, 1.0), (0.0, 0.27, -1.0), (0.40, 0.34, 0.4), (0.62, 0.0, 1.2), (0.40, -0.34, 0.4), (0.0, -0.27, -1.0), (-0.50, -0.13, 1.0), (-1.0, -0.24, 0.3), (-1.35, -0.52, 0.0), (-1.62, -0.42, 0.0)]
    two = ends + [(-0.95, 0.22, -0.1), (-0.50, 0.13, -1.0), (0.0, 0.27, 1.0), (0.40, 0.34, -0.2), (0.62, 0.0, -1.0), (0.40, -0.34, -0.2), (0.0, -0.27, 1.0), (-0.50, -0.13, -1.0), (-1.0, -0.24, -0.1), (-1.35, -0.52, 0.0), (-1.62, -0.42, 0.0)]
    top = np.full((p.h, p.w), -9.0)
    paint = np.zeros((p.h, p.w, 3))
    for line, s, colour in ((one, 1, FRAMES["pt"][0]), (two, -1, FRAMES["br"][0])):
        dots, c = rope(p, [(x + s * k * a, y + k * b, 0.9 * h) for a, b, h in line], colour)
        col = np.clip((dots[:, 0] * p.s).astype(int), 0, p.w - 1)
        row = np.clip((p.h - dots[:, 1] * p.s).astype(int), 0, p.h - 1)
        order = np.argsort(dots[:, 2])
        col, row, up, ink = col[order], row[order], dots[order, 2], dots[order, 3]
        # Later ones win, and these are the higher ones.
        mine = np.full((p.h, p.w), -9.0)
        mine[row, col] = up
        dark = np.zeros((p.h, p.w))
        dark[row, col] = ink
        see = mine > top
        top = np.where(see, mine, top)
        shade = (0.72 + 0.28 * np.clip(mine, 0, 1.2) / 1.2)[..., None]
        paint = np.where(see[..., None], (c * (1 - dark[..., None]) + rgb(COBALT) * dark[..., None]) * np.where(dark[..., None] > 0, 1, shade), paint)
    on = (top > -8).astype(np.float32)
    soft = gaussian_filter(np.roll(on, (round(0.02 * p.s), round(0.02 * p.s)), (0, 1)), 0.018 * p.s) * (1 - on)
    p.ink += (soft * 0.55)[..., None] * -np.log(rgb(COBALT))
    share = gaussian_filter(on, 0.7)[..., None]
    p.ink = p.ink * (1 - share) + share * -np.log(np.clip(paint / WHITE, 0.02, 1))
    p.height = np.where(on > 0, np.maximum(p.height, 0.62 + 0.42 * np.clip(top + 0.9, 0, 3)), p.height)
    edge = gaussian_filter(on, 0.006 * p.s)
    p.lines = np.maximum(p.lines * (1 - on), np.clip(1 - np.abs(edge - 0.5) * 3.2, 0, 1) * 0.9)


def pattern(lang, corner, side=128):
    """One cell of a border, that goes on at both ends, or what is in the corner. White is cream, and high."""
    p = Painter(1, 1, side * 4, 2)
    white = dict(colour="#000000", pool=0, deep=1.0)
    p.grain[:] = 0
    v = lambda q: np.asarray(q, float) * [1, 1] + [0.5, 0.5]
    kind = FRAMES[lang][1]
    for m in (-1, 0, 1) if kind == "leaves" and not corner else (0,):
        at = lambda q: v(q) + [m, 0]
        if corner:
            if kind == "waves":
                t = np.linspace(0.6, 9.2, 60)
                r = 0.035 + 0.026 * t
                p.line(at(np.stack([r * np.cos(t), r * np.sin(t)], 1)), 0.105, "#000000", deep=1, taper=0.3, smooth=False)
            elif kind == "leaves":
                for k in range(4):
                    a = np.pi / 4 + k * np.pi / 2
                    u, w = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
                    p.wash(at(curve([0.05 * u, 0.20 * u + 0.11 * w, 0.40 * u, 0.20 * u - 0.11 * w], closed=True)), **white)
            elif kind == "stars":
                p.wash(at([((0.34 if i % 2 == 0 else 0.20) * np.sin(i * np.pi / 8), (0.34 if i % 2 == 0 else 0.20) * np.cos(i * np.pi / 8)) for i in range(16)]), **white)
                p.wash(at(oval(0, 0, 0.09)), "#FFFFFF", pool=0, deep=0.01)
            else:
                p.wash(at(oval(0, 0, 0.31)), **white)
                p.wash(at(oval(0, 0, 0.19)), "#FFFFFF", pool=0, deep=0.01)
                p.wash(at(oval(0, 0, 0.09)), **white)
        elif kind == "waves":
            p.line(at([(-0.46, -0.20), (-0.24, -0.16), (0.0, 0.17), (0.23, 0.20), (0.31, 0.02), (0.12, -0.01)]), 0.125, "#000000", deep=1, taper=0.4)
        elif kind == "leaves":
            for s in (-1, 1):
                p.wash(at(curve([(-0.36, 0.05 * s), (0.0, 0.29 * s), (0.42, 0.26 * s), (0.13, 0.09 * s)], closed=True)), **white)
            p.line(at([(-0.6, 0), (0.6, 0)]), 0.055, "#000000", deep=1, taper=0, smooth=False)
        elif kind == "stars":
            p.wash(at([((0.29 if i % 2 == 0 else 0.17) * np.sin(i * np.pi / 8), (0.29 if i % 2 == 0 else 0.17) * np.cos(i * np.pi / 8)) for i in range(16)]), **white)
            p.wash(at(oval(0, 0, 0.075)), "#FFFFFF", pool=0, deep=0.01)
        else:
            p.wash(at(curve([(-0.47, -0.22), (-0.18, -0.21), (0.47, 0.22), (0.18, 0.21)], closed=True)), **white)
    from scipy.ndimage import gaussian_filter
    ink = gaussian_filter(np.clip(p.ink[..., 0] / 3.0, 0, 1), side * 4 * 0.012)
    return ink.reshape(side, 4, side, 4).mean((1, 3))


def write(out, font, side=640, sheet=384, tiny=160, only=None):
    """The files of the game: a picture for each tile and plate with its height behind the colours, the drawings, the patterns."""
    from PIL import Image
    from scipy.ndimage import gaussian_filter, maximum_filter
    os.makedirs(out, exist_ok=True)
    byte = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    rows = [np.hstack([pattern(l, corner) for l in ("pt", "br", "es", "en")]) for corner in (False, True)]
    Image.fromarray(byte(np.vstack(rows))).save(out + "/badge-frames.png", optimize=True)
    if only == "frames":
        return
    big = 960
    p = bay(big, font=font)
    small = lambda a, w, h: np.stack([np.asarray(Image.fromarray(a[..., k].astype(np.float32)).resize((w, h), Image.LANCZOS)) for k in range(a.shape[-1])], -1)
    full = lambda q: np.concatenate([q.picture(), np.clip(gaussian_filter(q.height, 0.0035 * q.s) / 1.9, 0, 1)[..., None]], -1)
    whole = full(p)
    # Clear glass would lose its colour in some programs, so the height never is nothing.
    whole[..., 3] = 0.02 + 0.98 * whole[..., 3]
    # Three drawings lie over each other, one in each colour: a grey picture would take four times the memory of the game.
    drawings = np.zeros((sheet, 3 * sheet, 3))
    for n, level in enumerate(LEVELS):
        at = (slice((2 - n // 2) * big, (3 - n // 2) * big), slice(n % 2 * big, (n % 2 + 1) * big))
        Image.fromarray(byte(small(whole[at], side, side))).save(f"{out}/badge-{level.lower()}.png", optimize=True)
        drawings[:, n // 3 * sheet:(n // 3 + 1) * sheet, n % 3] = small(p.lines[at][..., None], sheet, sheet)[..., 0]
    Image.fromarray(byte(small(whole, 2 * tiny, 3 * tiny))).save(out + "/badge-small.png", optimize=True)
    for n, lang in enumerate(("br", "pt")):
        k = knot(lang, 420)
        tie(k, 1.2, 0.80)
        a = full(k)
        a[..., 3] = 0.02 + 0.98 * a[..., 3]
        # Without the empty corners: the plate ends 1.165 from its middle, and that is 0.4854 of its side.
        r = round(1.165 / 0.9708 * 420)
        m = k.h // 2
        cut = np.pad(a, ((24, 24), (24, 24), (0, 0)), mode="edge")[m + 24 - r:m + 24 + r, m + 24 - r:m + 24 + r]
        Image.fromarray(byte(small(cut, side, side))).save(f"{out}/badge-knot-{lang}.png", optimize=True)
        # The plate is seen smaller than a tile, so a painter draws it with a thicker brush.
        thick = gaussian_filter(maximum_filter(k.lines, 5), 0.8)
        cut = np.pad(thick, 24)[m + 24 - r:m + 24 + r, m + 24 - r:m + 24 + r]
        drawings[:, 2 * sheet:, n] = small(cut[..., None], sheet, sheet)[..., 0]
    Image.fromarray(byte(drawings)).save(out + "/badge-lines.png", optimize=True)


def in_the_quay(out, side=128):
    """The tiles in the face of the quay, eight across: the six levels and the two plates. Above glazed and below cut into stone, with
    the height in alpha. It is made from the finished pictures of `write`."""
    from PIL import Image
    from scipy.ndimage import gaussian_filter, map_coordinates, maximum_filter
    rng = np.random.default_rng(7)
    light = lambda a: np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    paint = lambda a: np.where(a <= 0.0031308, a * 12.92, 1.055 * np.clip(a, 0, None) ** (1 / 2.4) - 0.055)
    read = lambda name, form: np.asarray(Image.open(f"{out}/badge-{name}.png").convert(form), float) / 255

    def fewer(a, k):
        at = (np.arange(side) + 0.5) * k - 0.5
        return map_coordinates(a, np.meshgrid(at, at, indexing="ij"), order=1, mode="nearest")

    def glazed(name):
        a = read(name, "RGBA")
        k = a.shape[0] / side
        return np.dstack([fewer(gaussian_filter(c, k * 0.38), k) for c in (*np.moveaxis(light(a[..., :3]), 2, 0), a[..., 3])])

    lines = read("lines", "RGB")
    sheet = lines.shape[0]

    def carved(n):
        a = gaussian_filter(maximum_filter(lines[:, n // 3 * sheet:(n // 3 + 1) * sheet, n % 3], 4), 1.3)
        a = np.clip(fewer(a, sheet / side) * 1.2, 0, 1)
        grain = gaussian_filter(rng.normal(size=(side, side)), 1.2) * 3
        cloud = gaussian_filter(rng.normal(size=(side, side)), 9) * 18
        stone = light(np.array([186, 180, 163]) / 255) * (1 + 0.045 * grain + 0.05 * cloud)[..., None]
        groove = 0.42 * a[..., None]
        colour = stone * (1 - groove) + light(np.array([120, 84, 66]) / 255) * groove
        return np.dstack([colour, np.clip(0.62 + 0.03 * grain - 0.42 * a, 0, 1)])

    names = [level.lower() for level in LEVELS] + ["knot-br", "knot-pt"]
    all_ = np.vstack([np.hstack([glazed(n) for n in names]), np.hstack([carved(n) for n in range(8)])])
    all_[..., :3] = paint(np.clip(all_[..., :3], 0, 1))
    Image.fromarray((np.clip(all_, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out + "/quay-tiles.png", optimize=True)


if __name__ == "__main__":
    out, only = sys.argv[1] if len(sys.argv) > 1 else "generated/signs", sys.argv[3] if len(sys.argv) > 3 else None
    if only != "quay":
        write(out, sys.argv[2] if len(sys.argv) > 2 else FONT, only=only)
    if only in (None, "quay"):
        in_the_quay(out)
