# SPDX-License-Identifier: Apache-2.0
"""Furniture and small things of the rooms. Each stands at the origin of Geo.at with its foot at z = 0 and its front to -Y."""
import math

import numpy as np

from kit import BLUE, CHALK, CLAY, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, Geo, Mesh, lin, mix
from town import IRON, PANE, ROPE, STONE, flowers, smooth

DARKWOOD, PALEWOOD = mix(TIMBER, "#6B4630", 0.45), mix(TIMBER, SAND, 0.4)
STEEL = lin("#C3C6CE")


# ---- tables and seats --------------------------------------------------------------------------

def table(g, w, d, h, color=PALEWOOD, legs=None, r=0.03):
    legs = color if legs is None else legs
    g.box(-w / 2, w / 2, -d / 2, d / 2, h - 0.06, h, color, r=r, kind=WOOD, relief="woodx")
    g.box(-w / 2 + 0.07, w / 2 - 0.07, -d / 2 + 0.06, d / 2 - 0.06, h - 0.15, h - 0.055, legs, r=0.015, skip="+z", kind=WOOD, relief="woodx")
    for x in (-w / 2 + 0.1, w / 2 - 0.1):
        for y in (-d / 2 + 0.09, d / 2 - 0.09):
            g.tube([(x, y, h - 0.1), (x * 1.01, y * 1.01, 0)], [0.045, 0.032], legs, n=8, caps=False, kind=WOOD, relief="woodz")


def round_table(g, r, h, color=CHALK, foot=IRON, n=22):
    g.lathe([(0.0, h), (r * 0.9, h), (r, h - 0.012), (r, h - 0.035), (r * 0.94, h - 0.05), (0.04, h - 0.055)][::-1], color, n=n, caps=False, kind=GLAZE)
    g.lathe([(r * 0.5, 0), (r * 0.46, 0.03), (0.06, 0.07), (0.035, 0.14), (0.032, h - 0.12), (0.09, h - 0.05)], foot, n=12, caps=False, kind=METAL)


def chair(g, color=SEA, seat=PALEWOOD, h=0.46):
    for x in (-0.17, 0.17):
        g.tube([(x, -0.16, 0), (x * 0.96, -0.15, h)], 0.022, color, n=6, caps=False, kind=WOOD)
        g.tube([(x * 1.03, 0.19, 0), (x, 0.17, h), (x * 0.98, 0.21, h + 0.24), (x * 0.95, 0.25, h + 0.46)], [0.024, 0.023, 0.021, 0.02], color, n=6, kind=WOOD)
    g.box(-0.21, 0.21, -0.2, 0.2, h - 0.01, h + 0.035, seat, r=0.018, kind=WOOD, relief="woodx")
    for z in (0.2, 0.33, 0.45):
        g.box(-0.17, 0.17, 0.17 + z * 0.16, 0.2 + z * 0.16, h + z - 0.05, h + z + 0.02, color, r=0.012, kind=WOOD, relief="woodx")


def stool(g, h=0.62, color=CORAL, foot=IRON):
    g.lathe([(0.13, h - 0.03), (0.165, h - 0.015), (0.17, h + 0.02), (0.14, h + 0.05), (0, h + 0.055)], color, n=16, caps=False)
    for i in range(4):
        t = math.pi / 4 + i * math.pi / 2
        c, s = math.cos(t), math.sin(t)
        g.tube([(0.1 * c, 0.1 * s, h), (0.17 * c, 0.17 * s, 0)], 0.017, foot, n=6, caps=False, kind=METAL)
    g.tube([(0.145 * math.cos(t), 0.145 * math.sin(t), h * 0.36) for t in np.linspace(0, 2 * math.pi, 13)[:-1]], 0.012, foot, n=5, closed=True, kind=METAL)


def cushion(g, w, d, h, color, seed=1):
    """A soft square: a flattened lump with corners."""
    def side(sign):
        def fn(u, v):
            x, y = 2 * u - 1, 2 * v - 1
            puff = max(0.0, (1 - x * x)) ** 0.45 * max(0.0, (1 - y * y)) ** 0.45
            pinch = 1 - 0.06 * (1 - abs(x * y))
            return x * w / 2 * pinch, y * d / 2 * pinch, h / 2 + sign * h / 2 * puff
        return fn
    with g.welded():
        g.grid(side(1), 6, 6, color)
        g.grid(side(-1), 6, 6, color, flip=True)


def sofa(g, w, color, feet=DARKWOOD, seats=2):
    dark = mix(color, NAVY, 0.12)
    g.block(-w / 2, w / 2, -0.32, 0.34, 0.1, 0.36, dark, r=0.05, skip="-z")
    g.block(-w / 2, w / 2, 0.18, 0.4, 0.3, 0.86, color, r=0.09, div=(3, 1, 2), skip="-z")
    for s in (-1, 1):
        g.block(*sorted((s * w / 2, s * (w / 2 - 0.17))), -0.36, 0.34, 0.1, 0.58, color, r=0.075, skip="-z")
    n = (w - 0.36) / seats
    for i in range(seats):
        a = -w / 2 + 0.18 + n * i
        g.block(a + 0.006, a + n - 0.006, -0.36, 0.2, 0.33, 0.47, g.tint(color, 0.03), r=0.055, div=(2, 2, 1), skip="-z")
    for x in (-w / 2 + 0.1, w / 2 - 0.1):
        g.tube([(x, -0.26, 0), (x, -0.26, 0.12)], [0.022, 0.034], feet, n=7, caps=False, kind=WOOD)


# ---- on walls ----------------------------------------------------------------------------------

def shelf(g, x0, x1, z, depth=0.24, color=PALEWOOD, brackets=2):
    """A board on a wall at y = 0, its top at z."""
    g.box(x0, x1, -depth, 0, z - 0.04, z, color, r=0.012, skip="+y", kind=WOOD, relief="woodx")
    for i in range(brackets):
        x = x0 + (x1 - x0) * (i + 0.5) / brackets if brackets > 1 else (x0 + x1) / 2
        v = [(x + e * 0.014, -a, z - 0.035 - b) for e in (-1, 1) for a, b in ((0.004, 0), (depth * 0.8, 0), (depth * 0.74, 0.035), (depth * 0.3, 0.07), (0.05, 0.16), (0.004, 0.17))]
        dark = mix(color, "#6B4630", 0.35)
        for e, look in ((0, -1), (6, 1)):
            g.add(v, [[e, e + 1, e + 2, e + 3], [e, e + 3, e + 4, e + 5]], dark, kind=WOOD, relief="woodx", face=(look, 0, 0))
        g.add(v, [[k, k + 1, k + 7, k + 6] for k in range(1, 5)], dark, kind=WOOD, relief="woodx", face=(0, -0.7, -0.7))


def picture(g, x, z, w, h, frame=TIMBER, paint=SEA, motif=None, tilt=0.0, sheet=CHALK):
    """A framed picture. motif: "hill", "boat", "face", "sun", "cup" or none for plain colour."""
    with g.at(x, 0, z, ry=tilt):
        g.ring(w, h, 0.045, 0.045, frame, r=0.012, kind=WOOD, relief="woodz")
        flat = dict(axis=(0, 1, 0.001), face=(0, -1, 0))
        g.add([(-w / 2, -0.012, 0), (w / 2, -0.012, 0), (w / 2, -0.012, h), (-w / 2, -0.012, h)], [[0, 1, 2, 3]], sheet if motif else paint, **flat)
        y = -0.016
        if motif in ("hill", "boat", "sun"):
            g.add([(-w / 2, y, 0), (w / 2, y, 0), (w / 2, y, h * 0.4), (0, y, h * 0.46), (-w / 2, y, h * 0.36)], [[0, 1, 2, 3], [0, 3, 4]], paint, **flat)
        if motif in ("hill", "sun"):
            disc(g, w * 0.18, h * 0.68, min(w, h) * 0.14, y, SUNNY)
        if motif == "boat":
            g.add([(-w * 0.26, y - 0.004, h * 0.42), (w * 0.26, y - 0.004, h * 0.42), (w * 0.16, y - 0.004, h * 0.28), (-w * 0.16, y - 0.004, h * 0.28)], [[0, 1, 2, 3]], CORAL, **flat)
            g.add([(0, y - 0.004, h * 0.46), (w * 0.2, y - 0.004, h * 0.46), (0, y - 0.004, h * 0.84)], [[0, 1, 2]], CHALK if sheet is not CHALK else SUNNY, **flat)
        if motif == "face":
            g.add([(-w * 0.34, y, 0), (w * 0.34, y, 0), (w * 0.26, y, h * 0.27), (0, y, h * 0.36), (-w * 0.26, y, h * 0.27)], [[0, 1, 2, 3], [0, 3, 4]], paint, **flat)
            disc(g, 0, h * 0.6, min(w * 0.3, h * 0.27), y - 0.003, "#3B2622")
            disc(g, 0, h * 0.54, min(w * 0.25, h * 0.22), y - 0.006, g.rng.choice(("#EBB88F", "#B97B52", "#F2CBAA", "#875539", "#D39A6D")))
        if motif == "cup":
            g.add([(-w * 0.22, y, h * 0.62), (w * 0.22, y, h * 0.62), (w * 0.14, y, h * 0.3), (-w * 0.14, y, h * 0.3)], [[0, 1, 2, 3]], paint, **flat)


def disc(g, x, z, r, y, color, n=12, **kw):
    v = [(x + r * math.cos(t), y, z + r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, n + 1)[:-1]] + [(x, y - 0.001, z)]
    g.add(v, [[i, (i + 1) % n, n] for i in range(n)], color, axis=(0, 1, 0.001), face=(0, -1, 0), **kw)


def squiggles(g, x, z, w, h, rows, y=-0.012, color=CHALK, thick=0.008):
    """Lines of writing that nobody can read."""
    for i in range(rows):
        long = w * g.rng.uniform(0.55, 1.0)
        n = max(5, round(long / 0.03))
        zz = z + h * (1 - (i + 0.5) / rows)
        pts = [(x - w / 2 + long * k / n, zz + thick * 1.1 * math.sin(k * 1.9)) for k in range(n + 1)]
        v = [(a, y, b + s * thick / 2) for a, b in pts for s in (-1, 1)]
        g.add(v, [[2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1] for k in range(n)], color, axis=(0, 1, 0.001), face=(0, -1, 0))


# ---- small things ------------------------------------------------------------------------------

def bottle(g, h=0.3, color=LEAF, label=CHALK, n=9):
    r = h * 0.15
    g.lathe([(r * 0.9, 0), (r, h * 0.04), (r, h * 0.55), (r * 0.8, h * 0.66), (r * 0.36, h * 0.76), (r * 0.36, h * 0.96), (0, h * 0.97)], color, n=n, caps=False, kind=GLASS, relief="smooth")
    if label is not None:
        g.lathe([(r * 1.04, h * 0.16), (r * 1.04, h * 0.42)], label, n=n, caps=False)


def jar(g, h=0.17, color=SUNNY, lid=CORAL, n=9):
    r = h * 0.42
    g.lathe([(r * 0.9, 0), (r, h * 0.08), (r, h * 0.72), (r * 0.8, h * 0.8)], color, n=n, caps=False, kind=GLAZE, relief="smooth")
    g.lathe([(r * 0.86, h * 0.79), (r * 0.88, h * 0.95), (r * 0.7, h), (0, h * 1.01)], lid, n=n, caps=False)


def cup(g, r=0.055, color=CHALK, saucer=True, n=11, inside=None):
    if saucer:
        g.lathe([(r * 0.7, 0), (r * 1.6, 0.014), (r * 1.55, 0.02), (0, 0.012)], color, n=n, caps=False, kind=GLAZE)
    z = 0.014 if saucer else 0
    g.lathe([(r * 0.55, z), (r * 0.9, z + r * 0.5), (r, z + r * 1.35), (r * 0.9, z + r * 1.35), (r * 0.8, z + r * 1.1), (0, z + r * 1.1)], [color, color, color, color, inside if inside is not None else color], n=n, caps=False, kind=GLAZE)
    g.tube([(r * 0.92, 0, z + r * 1.05), (r * 1.5, 0, z + r * 1.0), (r * 1.45, 0, z + r * 0.5), (r * 0.85, 0, z + r * 0.45)], r * 0.13, color, n=5, caps=False, kind=GLAZE)


def plate(g, r=0.12, color=CHALK, rim=None, n=16):
    g.lathe([(r * 0.6, 0), (r, 0.018), (r * 0.98, 0.026), (r * 0.7, 0.012), (0, 0.012)], [color, color, rim if rim is not None else color, color], n=n, caps=False, kind=GLAZE)


def books(g, w, h=0.2, colors=(CORAL, SEA, SUNNY, BLUE, PLUM, CHALK), d=0.14):
    """A row of books from x = 0 to w, backs to the viewer."""
    x, r = 0.0, g.rng
    while x < w - 0.02:
        t = min(r.uniform(0.025, 0.05), w - x)
        k = h * r.uniform(0.75, 1)
        g.box(x + 0.001, x + t - 0.001, -d, 0, 0, k, g.tint(r.choice(colors), 0.06), r=0.006, skip="+y-z")
        x += t


def lamp_shade(g, r=0.17, color=SEA, inside=mix(SUNNY, CHALK, 0.6), cord=0.6):
    """Hangs from the origin on a cord of this length."""
    g.tube([(0, 0, 0), (0, 0, -cord)], 0.008, IRON, n=5, caps=False)
    z = -cord
    g.lathe([(r, z - 0.17), (r * 0.93, z - 0.1), (r * 0.55, z - 0.02), (0.03, z + 0.02), (0.025, z + 0.05), (0, z + 0.055)], color, n=18, caps=False, kind=GLAZE)
    g.lathe([(0.03, z - 0.02), (r * 0.52, z - 0.035), (r * 0.9, z - 0.11), (r * 0.97, z - 0.168)], inside, n=18, caps=False, glow=0.35)
    with g.at(0, 0, z - 0.12):
        g.blob(0.05, mix(SUNNY, CHALK, 0.7), rings=6, n=10, rough=0, kind=GLASS, glow=1.0)


def plant(g, s=1.0, color=TERRA, leaf=LEAF, n=8, tall=0.4):
    """Broad leaves out of a pot."""
    from town import pot
    pot(g, 0, 0, 0, s, "none", color)
    for i in range(n):
        t = 2 * math.pi * i / n + g.rng.uniform(-0.2, 0.2)
        k, up = g.rng.uniform(0.75, 1.1), g.rng.uniform(0.7, 1.1)
        c, q = math.cos(t), math.sin(t)
        pts = [(0.02, 0.18), (0.09 * k, 0.2 + tall * 0.45 * up), (0.2 * k, 0.2 + tall * 0.7 * up), (0.31 * k, 0.2 + tall * 0.6 * up)]
        wide = [0.012, 0.05, 0.06, 0.004]
        v = []
        for (a, z), w in zip(pts, wide):
            for e in (-1, 0, 1):
                v.append(((a * c - e * w * q) * s, (a * q + e * w * c) * s, (z - 0.02 * abs(e)) * s))
        f = [[3 * i_ + e, 3 * i_ + e + 1, 3 * i_ + e + 4, 3 * i_ + e + 3] for i_ in range(3) for e in (0, 1)]
        col = g.tint(mix(leaf, SEA, 0.12), 0.1)
        g.add(v, f, col, axis=(0, 0, 1), face=(0, 0, 1))
        g.add([(a, b, z - 0.006) for a, b, z in v], f, col * 0.75, axis=(0, 0, 1), face=(0, 0, -1))


def rug(g, w, d, colors=(CORAL, CHALK, SEA), n=7):
    for i in range(n):
        a = -w / 2 + w * i / n
        g.box(a, a + w / n, -d / 2, d / 2, 0.0, 0.022, g.tint(colors[i % len(colors)], 0.03), r=0.01, skip="-z")


def curtain(g, w, h, color, folds=5, gather=0.0):
    """Hangs from the origin downwards, w wide, in soft folds. gather: how far the lower end is pulled to +X."""
    def fn(u, v):
        k = 1 - gather * smooth(0.0, 0.75, v) * (1 - 0.25 * smooth(0.75, 1.0, v))
        return (w * (1 - (1 - u) * k) if gather else u * w), -0.035 - 0.03 * math.sin(u * folds * 2 * math.pi) * (0.5 + 0.5 * v), -h * v
    g.grid(fn, folds * 4, 5, color, flip=True, axis=(0, 1, 0))


def basket(g, r=0.16, h=0.14, color=mix(TIMBER, SUNNY, 0.35), handle=False):
    g.lathe([(r * 0.8, 0), (r * 0.93, h * 0.5), (r, h), (r * 1.05, h * 1.02), (r * 0.95, h * 1.05), (r * 0.85, h * 0.5), (0, h * 0.35)], color, n=14, caps=False, relief="cobble")
    if handle:
        g.tube([(r * math.cos(t), 0, h + r * 1.1 * math.sin(t)) for t in np.linspace(0, math.pi, 9)], 0.013, color, n=6, caps=False)


def loaf(g, long=0.24, color="#C98242"):
    g.blob((long / 2, long * 0.2, long * 0.19), g.tint(color, 0.05), rings=6, n=10, rough=0.05, relief="smooth")
    for k in (-0.5, 0, 0.5):
        g.tube([(k * long * 0.5 - 0.02, -long * 0.1, long * 0.155), (k * long * 0.5, 0, long * 0.19), (k * long * 0.5 + 0.02, long * 0.1, long * 0.155)], [0.003, 0.008, 0.003], "#F3D6A0", n=5, caps=False)


def bell(x, y, z):
    """The bell that hands an order over, as a part of its own."""
    g = Geo("bell", 48)
    with g.at(x, y, z):
        g.lathe([(0.075, 0), (0.078, 0.015), (0.06, 0.022)], DARKWOOD, n=16, caps=False, kind=WOOD)
        g.lathe([(0.066, 0.026), (0.062, 0.05), (0.04, 0.075), (0.012, 0.084), (0.012, 0.098), (0.018, 0.104), (0, 0.112)], SUNNY, n=18, caps=False, kind=METAL)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=12)
