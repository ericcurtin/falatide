# SPDX-License-Identifier: Apache-2.0
"""Bruno's café: a house open like a doll's house, with the counter inside and the terrace in front."""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import rooms as r  # noqa: E402
from kit import *  # noqa: E402,F403
from place import Place, run, slots  # noqa: E402
from town import *  # noqa: E402,F403

ZONES = ["street", "room", "counter", "goods", "house", "terrace", "sides"]
WALL, WOODWORK, INSIDE = mix("#F6D48A", SUNNY, 0.12), mix(SEA, DEEP, 0.15), mix("#FBE9C8", CHALK, 0.2)
HALF, FRONT, BACK, ROOF, FLOOR2 = 2.3, 0.5, 3.2, 3.02, 3.84
TOP, LEDGE, STEP = 0.94, 0.76, 0.26
# The counter: front of the low shelf, front and back of the high part, middle of the slots.
BAR, HIGH, BEHIND, MID, ROW = 0.7, 1.18, 2.08, 0.2, 1.64


def street(g):
    """Pavement of small stones laid in waves, as on many squares by the sea."""
    g.zone, g.piece = 0, "waves"
    dark, pale = mix("#7E7A86", NAVY, 0.2), mix(CHALK, "#E4D9C8", 0.5)
    rows, wide = 13, 0.36
    xs = np.linspace(-4.4, 4.4, 45)
    wave = lambda x, k: -4.3 + k * wide + 0.13 * math.sin(x * 2.1)
    for i in range(rows):
        v = [(x, min(wave(x, i + e), FRONT + 0.05), 0.0) for e in (0, 1) for x in xs]
        n = len(xs)
        g.add(v, [[j, j + 1, n + j + 1, n + j] for j in range(n - 1)], dark if i % 2 else pale, relief="mosaic", axis=(0, 0, 1))
    cobble, g.piece = mix("#C9B8A6", CHALK, 0.12), "street"
    g.dense = 0.42
    g.grid(lambda u, v: (-14 + 28 * u, -9 + 4.9 * v + 0.13 * math.sin((-14 + 28 * u) * 2.1) * v, -0.012), 40, 3, cobble, relief="cobble", axis=(0, 0, 1))
    g.dense = 0.3
    for s in (-1, 1):
        g.grid(lambda u, v: (s * (4.25 + 9.75 * u), -4.3 + 18 * v, -0.008), 5, 9, cobble, relief="cobble", face=(0, 0, 1), axis=(0, 0, 1))
    g.grid(lambda u, v: (-4.7 + 9.4 * u, 0.4 + 13.3 * v, -0.018), 4, 4, cobble, relief="cobble", axis=(0, 0, 1))
    g.dense = 1.0
    # The tram passes in front of the house.
    for y in (-4.72, -5.34):
        g.tube([(x, y, 0.004) for x in np.linspace(-9, 9, 25)], 0.026, lin("#8A8794"), n=6, kind=METAL, relief="smooth")
        for e in (-0.075, 0.075):
            g.tube([(x, y + e, -0.006) for x in np.linspace(-9, 9, 25)], 0.03, g.tint(STONE, 0.03), n=5)


def room(g):
    g.zone, g.piece = 1, "floor"
    # A floor of glazed tiles, two by two.
    n, m = 13, 8
    for i in range(n):
        for j in range(m):
            x, y = -HALF + 0.02 + (2 * HALF - 0.04) * i / n, FRONT - 0.02 + (BACK - FRONT) * j / m
            w, d = (2 * HALF - 0.04) / n - 0.008, (BACK - FRONT) / m - 0.008
            c = g.tint(mix(CHALK, SAND, 0.25) if (i + j) % 2 else mix(TERRA, CORAL, 0.2), 0.04)
            g.add([(x, y, 0.1), (x + w, y, 0.1), (x + w, y + d, 0.1), (x, y + d, 0.1)], [[0, 1, 2, 3]], c, kind=GLAZE, relief="smooth")
    g.box(-HALF - 0.12, HALF + 0.12, FRONT - 0.2, FRONT + 0.02, -0.05, 0.105, STONE, r=0.03, skip="-z", relief="rock")
    g.dense = 0.15
    g.grid(lambda u, v: (-HALF + 2 * HALF * u, FRONT + (BACK - FRONT) * v, 0.075), 6, 5, STONE_DARK, axis=(0, 0, 1))
    g.dense = 1.0
    # Back wall with a tall niche in the middle, side walls, ceiling.
    g.piece = "walls"
    g.block(-HALF, HALF, BACK, BACK + 0.2, 0, ROOF + 0.05, INSIDE, r=0.03, div=(8, 1, 5), skip="-z+z+y", relief="plaster")
    for s in (-1, 1):
        g.block(*sorted((s * HALF, s * (HALF + 0.17))), FRONT - 0.02, BACK + 0.2, 0, ROOF + 0.1, WALL, r=0.05, div=(1, 5, 5), skip="-z+z", relief="plaster")
        g.block(*sorted((s * (HALF - 0.012), s * (HALF + 0.02))), FRONT + 0.05, BACK, 0.1, ROOF, INSIDE, r=0.01, div=(1, 5, 4), skip="-z+z+y" + ("+x" if s > 0 else "-x"), relief="plaster")
    g.box(-HALF - 0.1, HALF + 0.1, FRONT + 0.1, BACK + 0.2, ROOF, ROOF + 0.1, mix(CHALK, SAND, 0.3), r=0.02, skip="+z")
    # Skirting of glazed tiles along the back.
    with g.at(0, BACK, 0):
        g.piece = "tiles"
        wall_tiles(g, -HALF + 0.02, HALF - 0.02, 0.1, 0.86, size=0.19)
        g.piece = "niche"
        with g.at(MID, 0, 0.9):
            g.ring(0.92, 1.42, 0.09, 0.07, CHALK, top=0.44)
            arch(g, 0.92, 1.42, 0.44, -0.032, mix("#FFF3D9", CHALK, 0.4))
        # Above the niche, in a gold frame: the spoon that Bruno bent.
        g.piece = "picture"
        with g.at(MID, 0, 2.5):
            g.ring(0.42, 0.17, 0.04, 0.05, SUNNY, kind=METAL)
            r.disc(g, 0, 0.085, 0.001, -0.01, NAVY, n=3)
            g.add([(-0.21, -0.01, 0), (0.21, -0.01, 0), (0.21, -0.01, 0.17), (-0.21, -0.01, 0.17)], [[0, 1, 2, 3]], mix(PLUM, NAVY, 0.3), axis=(0, 1, 0.001))
            g.tube([(-0.15, -0.03, 0.05), (-0.06, -0.035, 0.06), (0.0, -0.04, 0.1), (0.045, -0.035, 0.115), (0.085, -0.03, 0.09)], [0.008, 0.007, 0.006, 0.006, 0.007], r.STEEL, n=6, kind=METAL)
            with g.at(0.115, -0.03, 0.07, ry=0.7):
                g.blob((0.045, 0.012, 0.028), r.STEEL, rings=5, n=9, rough=0, kind=METAL)
    # Door frame to the kitchen on the right, with a curtain of ribbons.
    g.piece = "kitchen"
    with g.at(HALF - 0.02, 2.62, 0.1, rz=-math.pi / 2):
        g.ring(0.62, 1.7, 0.07, 0.06, WOODWORK, kind=WOOD, relief="woodz")
        g.add([(-0.31, -0.03, 0), (0.31, -0.03, 0), (0.31, -0.03, 1.7), (-0.31, -0.03, 1.7)], [[0, 1, 2, 3]], mix("#8A5A3B", SUNNY, 0.25), glow=0.5, axis=(0, 1, 0.001))


def arch(g, w, h, top, y, color, **kw):
    """The flat back of an opening made by Geo.ring."""
    t = np.linspace(0, math.pi, 9)
    v = [(-w / 2, y, 0), (w / 2, y, 0)] + [(w / 2 * math.cos(a), y, h - top + top * math.sin(a)) for a in t]
    g.add(v, [[0, 1, 2]] + [[0, i, i + 1] for i in range(2, 10)], color, axis=(0, 1, 0.001), face=(0, -1, 0), **kw)


def counter(g):
    g.zone, g.piece = 2, "counter"
    x0, x1 = -1.72, 1.92
    # The step behind, the high part and the low shelf in front of it for trays.
    g.box(x0 + 0.1, x1 + 0.2, BEHIND + 0.02, BACK, 0.1, 0.1 + STEP, r.DARKWOOD, r=0.02, skip="-z+y", kind=WOOD, relief="woodx")
    g.block(x0, x1, HIGH + 0.02, BEHIND - 0.03, 0.1, TOP - 0.05, WOODWORK, r=0.03, div=(4, 1, 2), skip="-z+z", kind=WOOD, relief="woodz")
    g.block(x0 - 0.03, x1 + 0.03, BAR + 0.08, HIGH + 0.06, 0.1, LEDGE - 0.05, WOODWORK, r=0.03, div=(6, 1, 2), skip="-z+z+y", kind=WOOD, relief="woodz")
    oak, g.piece = mix(TIMBER, SAND, 0.18), "counter-top"
    g.block(x0 - 0.07, x1 + 0.07, HIGH - 0.02, BEHIND + 0.03, TOP - 0.055, TOP, oak, r=0.022, div=(5, 1, 1), kind=WOOD, relief="woodx")
    g.block(x0 - 0.1, x1 + 0.1, BAR, HIGH + 0.02, LEDGE - 0.055, LEDGE, oak, r=0.022, div=(5, 1, 1), skip="+y", kind=WOOD, relief="woodx")
    g.piece = "counter"
    # Quiet panels on the front, and a foot rail.
    n = 5
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n + 0.07, x0 + (x1 - x0) * (i + 1) / n - 0.07
        with g.at((a + b) / 2, BAR + 0.08, 0.24):
            g.ring(b - a - 0.09, 0.34, 0.035, 0.022, mix(WOODWORK, CHALK, 0.16), r=0.008, kind=WOOD)
    g.tube([(x, BAR - 0.05, 0.22) for x in np.linspace(x0 + 0.05, x1 - 0.05, 9)], 0.02, SUNNY, n=7, kind=METAL)
    for x in (x0 + 0.2, (x0 + x1) / 2, x1 - 0.2):
        g.tube([(x, BAR - 0.05, 0.22), (x, BAR + 0.1, 0.22)], 0.012, SUNNY, n=5, caps=False, kind=METAL)
    g.piece = "stools"
    for x in (-1.42, 1.72):
        with g.at(x, 0.12, 0.0):
            r.stool(g, 0.6)


def machine(g):
    """The old coffee machine: an enamelled column with a brass dome, taps and a gull on top."""
    enamel, brass = mix(CORAL, "#C7412A", 0.35), mix(SUNNY, TIMBER, 0.25)
    g.lathe([(0.27, 0), (0.27, 0.05), (0.22, 0.07)], brass, n=20, caps=False, kind=METAL)
    g.lathe([(0.2, 0.07), (0.205, 0.3), (0.2, 0.5)], enamel, n=20, caps=False, kind=GLAZE)
    g.lathe([(0.225, 0.5), (0.23, 0.525), (0.225, 0.55)], brass, n=20, caps=False, kind=METAL)
    g.lathe([(0.21, 0.55), (0.2, 0.62), (0.15, 0.7), (0.07, 0.745), (0.03, 0.76), (0.035, 0.79), (0, 0.8)], brass, n=20, caps=False, kind=METAL)
    g.lathe([(0.226, 0.17), (0.23, 0.19), (0.226, 0.21)], brass, n=20, caps=False, kind=METAL)
    with g.at(0, 0, 0.82, rz=0.5):
        g.blob((0.035, 0.075, 0.032), brass, rings=5, n=8, rough=0, kind=METAL)
        with g.at(0, -0.075, 0.03):
            g.blob(0.026, brass, rings=4, n=7, rough=0, kind=METAL)
        for s in (-1, 1):
            g.add([(s * 0.02, -0.03, 0.02), (s * 0.13, 0.0, 0.1), (s * 0.17, 0.05, 0.12), (s * 0.02, 0.05, 0.015)], [[0, 1, 2, 3]], brass, kind=METAL, face=(0, 0, 1))
            g.add([(s * 0.02, -0.03, 0.017), (s * 0.13, 0.0, 0.097), (s * 0.17, 0.05, 0.117), (s * 0.02, 0.05, 0.012)], [[0, 1, 2, 3]], brass, kind=METAL, face=(0, 0, -1))
    for t in (-1.95, -1.1):
        c, s = math.cos(t), math.sin(t)
        g.tube([(0.19 * c, 0.19 * s, 0.38), (0.29 * c, 0.29 * s, 0.38), (0.3 * c, 0.3 * s, 0.32)], 0.022, brass, n=7, kind=METAL)
        g.tube([(0.28 * c, 0.28 * s, 0.37), (0.31 * c, 0.31 * s, 0.47)], [0.009, 0.012], r.DARKWOOD, n=6)
        with g.at(0.3 * c, 0.3 * s, 0.0):
            r.cup(g, 0.045, saucer=True)
    with g.at(0, -0.205, 0.28, rx=math.pi / 2):
        g.lathe([(0.055, 0), (0.055, 0.02), (0.045, 0.025)], brass, n=14, caps=False, kind=METAL)
        g.lathe([(0.045, 0.02), (0, 0.022)], CHALK, n=14, caps=False)


def till(g):
    """An old till with round keys. Its little window is empty."""
    body, brass = mix(SEA, DEEP, 0.35), mix(SUNNY, TIMBER, 0.2)
    g.box(-0.2, 0.2, -0.17, 0.17, 0, 0.12, body, r=0.025, skip="-z", kind=GLAZE)
    g.box(-0.165, 0.165, -0.185, -0.16, 0.025, 0.095, brass, r=0.012, skip="+y", kind=METAL)
    g.add([(-0.19, -0.15, 0.12), (0.19, -0.15, 0.12), (0.17, 0.02, 0.27), (-0.17, 0.02, 0.27)], [[0, 1, 2, 3]], body, kind=GLAZE)
    for s in (-1, 1):
        g.add([(s * 0.19, -0.15, 0.12), (s * 0.19, 0.15, 0.12), (s * 0.17, 0.15, 0.27), (s * 0.17, 0.02, 0.27)], [[0, 1, 2, 3]], body, kind=GLAZE, face=(s, 0, 0))
    g.box(-0.18, 0.18, 0.0, 0.16, 0.26, 0.42, body, r=0.03, skip="-z", kind=GLAZE)
    g.box(-0.13, 0.13, -0.012, 0.01, 0.3, 0.385, CHALK, r=0.01, skip="+y", glow=0.4)
    g.box(-0.16, 0.16, 0.02, 0.14, 0.42, 0.45, brass, r=0.012, skip="-z", kind=METAL)
    for i in range(3):
        for j in range(5):
            with g.at(-0.125 + 0.0625 * j, -0.12 + 0.048 * i, 0.15 + 0.042 * i, rx=0.72):
                g.lathe([(0.019, 0), (0.02, 0.014), (0, 0.018)], (CHALK, CHALK, SUNNY, CHALK, CORAL)[(i + j) % 5], n=8, caps=False)
    g.tube([(0.2, 0.05, 0.12), (0.25, 0.05, 0.14), (0.25, 0.0, 0.24)], 0.011, brass, n=6, kind=METAL)
    with g.at(0.25, -0.005, 0.26):
        g.blob(0.022, CORAL, rings=4, n=8, rough=0, kind=GLAZE)


def pasteis(g):
    """Custard tarts on a stand."""
    g.lathe([(0.075, 0), (0.05, 0.012), (0.018, 0.03), (0.018, 0.1), (0.06, 0.115), (0.17, 0.12), (0.175, 0.13), (0, 0.13)], CHALK, n=18, caps=False, kind=GLAZE)
    spots = [(0.108 * math.cos(t), 0.108 * math.sin(t), 0.13) for t in np.linspace(0, 2 * math.pi, 7)[:-1]] + [(0, 0, 0.13), (0.04, 0.03, 0.172), (-0.05, 0.0, 0.172)]
    for x, y, z in spots:
        with g.at(x, y, z):
            g.lathe([(0.03, 0), (0.044, 0.036), (0.038, 0.037), (0, 0.032)], [mix("#D99A4E", SAND, 0.15), mix("#D99A4E", SAND, 0.15), g.tint("#F7C453", 0.08)], n=10, caps=False)


def goods(g):
    g.zone, g.piece = 3, "machine"
    with g.at(-1.36, ROW, TOP):
        machine(g)
    g.piece = "till"
    with g.at(1.5, ROW, TOP, rz=-0.22):
        till(g)
    g.piece = "cakes"
    with g.at(-1.25, 0.97, LEDGE):
        pasteis(g)
    # Spoons in a glass, one of them bent, and a pile of saucers.
    with g.at(1.72, 0.95, LEDGE):
        g.lathe([(0.05, 0), (0.062, 0.13), (0.054, 0.13), (0.046, 0.02)], mix(SEA, CHALK, 0.55), n=12, caps=False, kind=GLASS)
        for k, (a, b) in enumerate(((0.03, 0.02), (-0.03, 0.01), (0.0, -0.03))):
            tip = (a * 1.8, b * 1.6, 0.21) if k else (a * 3.4, b * 2, 0.19)
            g.tube([(a * 0.4, b * 0.4, 0.02), (a, b, 0.14), tip], 0.006, r.STEEL, n=5, kind=METAL)
            with g.at(tip[0], tip[1], tip[2] + 0.015):
                g.blob((0.018, 0.008, 0.026), r.STEEL, rings=4, n=7, rough=0, kind=METAL)
    for k in range(4):
        with g.at(1.47, 0.93, LEDGE + 0.017 * k):
            r.plate(g, 0.085, g.tint(CHALK, 0.02), rim=BLUE if k == 3 else None, n=14)
    # Shelves on both sides of the niche.
    with g.at(0, BACK, 0):
        for s, x0, x1 in ((-1, -HALF + 0.08, MID - 0.66), (1, MID + 0.66, HALF - 0.08)):
            g.piece = "left-shelves" if s < 0 else "right-shelves"
            for z in (1.24, 1.7, 2.16):
                r.shelf(g, x0, x1, z, 0.23, r.PALEWOOD)
            row = lambda z, things, y=-0.12: [place_at(g, x0 + (x1 - x0) * (i + 0.5) / len(things), y, z, t) for i, t in enumerate(things)]
            if s < 0:
                row(1.24, ["cup", "cup", "cup", "pot", "cup", "cup"])
                row(1.7, ["jar", "jar2", "jar", "jar3", "", "jar2"])
                row(2.16, ["bottle", "bottle2", "", "bottle3", "bottle", "bottle2"])
            else:
                row(1.24, ["glass", "glass", "glass", "", "pot", "glass"][:5])
                row(1.7, ["loaf", "", "jar3", "jar"])
                row(2.16, ["bottle3", "bottle", "bottle2", ""])
        # A ham, garlic and onions hang from the beam.
    g.piece = "hams"
    for x, y, kind in ((-1.98, 1.6, "ham"), (-1.68, 1.9, "garlic"), (2.02, 1.7, "ham")):
        with g.at(x, y, ROOF):
            hang(g, kind)
    # The board with the menu that nobody can read yet stands beside the terrace.
    g.piece = "menu"
    with g.at(2.02, 0.12, 0, rz=-0.28, rx=-0.16):
        g.box(-0.3, 0.3, 0, 0.035, 0.12, 0.98, r.DARKWOOD, r=0.02, kind=WOOD, relief="woodz")
        g.box(-0.255, 0.255, -0.008, 0.01, 0.17, 0.93, mix("#17595A", NAVY, 0.35), r=0.008, skip="+y")
        for x in (-0.26, 0.26):
            g.tube([(x, 0.02, 0.14), (x, 0.02, 0)], 0.022, r.DARKWOOD, n=6, kind=WOOD)
            g.tube([(x, 0.06, 0.9), (x, 0.36, -0.06)], 0.018, r.DARKWOOD, n=6, kind=WOOD)


def place_at(g, x, y, z, what):
    pick = g.rng
    with g.at(x + pick.uniform(-0.015, 0.015), y, z, rz=pick.uniform(-0.5, 0.5)):
        if what == "cup":
            r.cup(g, 0.05, g.tint(pick.choice((CHALK, mix(SEA, CHALK, 0.5), mix(CORAL, CHALK, 0.35))), 0.03), n=10)
        elif what == "glass":
            g.lathe([(0.03, 0), (0.04, 0.11), (0.035, 0.11), (0.027, 0.012)], mix(SEA, CHALK, 0.6), n=10, caps=False, kind=GLASS)
        elif what.startswith("jar"):
            r.jar(g, 0.19, {"jar": "#6B4630", "jar2": SUNNY, "jar3": CORAL}[what], {"jar": CORAL, "jar2": SEA, "jar3": CHALK}[what])
        elif what.startswith("bottle"):
            r.bottle(g, 0.33, {"bottle": mix(LEAF, DEEP, 0.4), "bottle2": mix(PLUM, NAVY, 0.2), "bottle3": mix(SUNNY, TIMBER, 0.35)}[what])
        elif what == "loaf":
            with g.at(0.02, 0, 0.05):
                r.loaf(g, 0.27)
        elif what == "pot":
            g.lathe([(0.055, 0), (0.085, 0.04), (0.08, 0.1), (0.05, 0.13), (0.055, 0.14), (0.02, 0.155), (0.018, 0.17), (0, 0.175)], mix(BLUE, CHALK, 0.15), n=13, caps=False, kind=GLAZE)
            g.tube([(0.075, 0, 0.06), (0.12, 0, 0.09), (0.135, 0, 0.13)], [0.016, 0.012, 0.009], mix(BLUE, CHALK, 0.15), n=6, kind=GLAZE)
            g.tube([(-0.07, 0, 0.11), (-0.12, 0, 0.1), (-0.115, 0, 0.05), (-0.08, 0, 0.04)], 0.009, mix(BLUE, CHALK, 0.15), n=5, caps=False, kind=GLAZE)


def hang(g, kind):
    g.tube([(0, 0, 0), (0, 0, -0.2)], 0.007, ROPE, n=4, caps=False)
    if kind == "ham":
        g.tube([(0, 0, -0.18), (0, 0, -0.27), (0.01, 0, -0.38), (0.02, 0, -0.52), (0.02, 0, -0.6)], [0.02, 0.035, 0.085, 0.1, 0.05], mix("#A8503C", TIMBER, 0.3), n=10)
    else:
        for i in range(7):
            with g.at(0.035 * math.cos(i * 2.2), 0.035 * math.sin(i * 2.2), -0.2 - 0.05 * i):
                g.blob((0.042, 0.042, 0.038), mix(CHALK, "#E9D7E3", 0.4), rings=4, n=7, rough=0.05)


def house(g):
    """The floor above, with a balcony, and the roof."""
    g.zone, g.piece, g.roof = 4, "upstairs", "roof"
    with g.at(0, FRONT, FLOOR2):
        eaves_house(g, 2 * HALF + 0.3, BACK - FRONT + 0.2, 1.24, 0.92, WALL, CHALK, cols=17, rows=6)
        g.piece = "shutters"
        for x in (-1.5, 1.5):
            window(g, x, 0.3, 0.46, 0.66, shut=WOODWORK, box=TERRA)
        with g.at(0, 0, 0.0):
            door(g, 0, 0.62, 1.12, WOODWORK)
        g.piece = "balcony"
        with g.at(0, 0, -0.1):
            # The balcony: a slab on brackets with an iron rail.
            g.block(-0.75, 0.75, -0.5, 0, -0.1, -0.01, STONE, r=0.03, skip="+y", relief="rock")
            for x in (-0.55, 0.55):
                g.tube([(x, -0.02, -0.3), (x, -0.14, -0.26), (x, -0.4, -0.1)], [0.03, 0.04, 0.04], STONE, n=7, caps=False)
            line = [(-0.71, 0), (-0.71, -0.46), (-0.36, -0.46), (0, -0.46), (0.36, -0.46), (0.71, -0.46), (0.71, 0)]
            g.tube([(x, y, 0.4) for x, y in line], 0.018, IRON, n=6, kind=METAL)
            for x in np.linspace(-0.71, 0.71, 12):
                g.tube([(x, -0.46, -0.02), (x, -0.475 - 0.03, 0.14), (x, -0.46, 0.4)], 0.009, IRON, n=4, caps=False, kind=METAL)
        g.piece = "roof"
        chimney(g, 1.55, 1.5, 2.05)
    # The beam over the opening.
    g.piece, g.roof = "front", ""
    g.block(-HALF - 0.2, HALF + 0.2, FRONT - 0.07, FRONT + 0.14, ROOF - 0.08, ROOF + 0.12, CHALK, r=0.04, div=(4, 1, 1))
    g.block(-HALF - 0.14, HALF + 0.14, FRONT + 0.01, BACK + 0.2, ROOF + 0.06, FLOOR2 - 0.45, WALL, r=0.05, div=(5, 2, 1), skip="-z+z", relief="plaster")
    for s in (-1, 1):
        x = s * (HALF + 0.08)
        g.block(x - 0.15, x + 0.15, FRONT - 0.08, FRONT + 0.16, 0, ROOF - 0.06, WOODWORK, r=0.035, div=(1, 1, 4), skip="-z+z", kind=WOOD, relief="woodz")
        g.box(x - 0.18, x + 0.18, FRONT - 0.11, FRONT + 0.1, 0, 0.3, STONE, r=0.03, skip="-z", relief="rock")
        g.box(x - 0.18, x + 0.18, FRONT - 0.1, FRONT + 0.1, ROOF - 0.2, ROOF - 0.06, CHALK, r=0.03)


def terrace(g):
    g.zone = 5
    for x, y, turns in ((-1.38, -1.5, (3.0, -1.9)), (1.62, -2.35, (-2.4,))):
        g.piece = "left-table" if x < 0 else "right-table"
        with g.at(x, y, 0):
            r.round_table(g, 0.46, 0.72, mix(CHALK, SAND, 0.15))
            for t in turns:
                with g.at(0.72 * math.sin(t), -0.72 * math.cos(t), 0, rz=t + math.pi):
                    r.chair(g, CORAL if x < 0 else SEA)
    # Close to the viewer, at the edges of the picture: a chair with a cushion, a crate of oranges, a big pot.
    g.piece = "left-table"
    with g.at(-1.12, -3.2, 0, rz=math.pi - 0.45, s=1.05):
        r.chair(g, SUNNY)
        g.block(-0.17, 0.17, -0.19, 0.15, 0.49, 0.59, CORAL, r=0.05, div=(2, 2, 1), skip="-z")
    g.piece = "oranges"
    with g.at(1.62, -3.42, 0):
        crate(g, 0, 0, 0, 0.22, 1.55, fill=(SUNNY, "#FF9A3D", "#F6A13C"))
    g.piece = "plants"
    pot(g, 2.3, -3.1, 0, 1.9, "agave")
    # The foot of the parasol, plants and a barrel.
    g.piece = "parasol"
    with g.at(-2.02, -1.75, 0):
        g.lathe([(0.24, 0), (0.24, 0.05), (0.08, 0.09), (0.045, 0.14)], STONE, n=16, caps=False, relief="rock")
        g.tube([(0, 0, 0.08), (0, 0, 2.1)], 0.026, r.PALEWOOD, n=8, kind=WOOD, relief="woodz")
    g.piece = "plants"
    pot(g, -2.18, 0.12, 0, 1.7, "round", BLUE)
    barrel(g, 2.62, -0.35, 0, 1.35)
    pot(g, 2.62, -0.35, 0.565, 1.0, "flowers")
    # Somebody has just left: a cup, and the paper with its pages still white.
    g.piece = "left-table"
    with g.at(-1.62, -1.35, 0.72, rz=0.6):
        r.cup(g, 0.055, CHALK, inside="#5B3B2A", n=14)
    with g.at(-1.2, -1.72, 0.72, rz=0.35):
        g.box(-0.13, 0.13, -0.09, 0.09, 0, 0.016, mix(CHALK, SAND, 0.2), r=0.006, skip="-z")
        g.box(-0.125, 0.125, -0.085, 0.09, 0.016, 0.026, CHALK, r=0.005, skip="-z")
    g.piece = "right-table"
    with g.at(1.72, -2.3, 0.72):
        g.lathe([(0.03, 0), (0.05, 0.05), (0.03, 0.12), (0.035, 0.14)], SEA, n=12, caps=False, kind=GLAZE)
        flowers(g, -0.05, 0.05, 0, 0.13, 0.12)


def sides(g):
    """The street goes on: neighbours for wide screens and the green behind."""
    g.zone = 6
    g.dense = 0.75
    for x, y, w, h, c, trim, style, turn in (
        (-4.35, 1.5, 2.1, 2.5, mix("#F2B9A0", CORAL, 0.12), CHALK, "gable", 0.05), (4.4, 1.0, 2.2, 2.35, mix("#8FB7DC", BLUE, 0.15), CHALK, "eaves", -0.05),
        (-6.9, 2.4, 2.1, 2.1, mix(CHALK, SAND, 0.3), BLUE, "eaves", 0.12), (7.0, 2.0, 2.1, 2.7, mix("#9CCFC4", SEA, 0.1), CHALK, "gable", -0.12)):
        g.piece = "left-neighbours" if x < 0 else "right-neighbours"
        with g.at(x, y, 0, rz=turn):
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.9, h, 0.85, c, trim, cols=8 if style == "eaves" else 4, rows=4)
            door(g, -0.48, 0.56, 1.4, WOODWORK if trim != BLUE else CORAL)
            window(g, 0.46, 0.66, 0.46, 0.56, shut=SUNNY if trim != BLUE else BLUE)
            window(g, 0.1, 1.72, 0.36, 0.42, box=TERRA)
    g.piece = "trees"
    for x, y, h in ((-3.0, 5.2, 4.6), (3.1, 5.4, 4.2), (-8.6, 5.5, 3.4), (8.8, 5.0, 3.6)):
        g.tube([(x, y, 0), (x + 0.1, y, h * 0.5), (x, y, h * 0.8)], [0.14, 0.11, 0.08], r.DARKWOOD, n=7, kind=WOOD)
        for dx, dz, k in ((0, 0, 1), (-0.6, -0.4, 0.7), (0.6, -0.35, 0.75)):
            with g.at(x + dx, y, h + dz):
                g.blob((0.85 * k, 0.7 * k, 0.62 * k), g.tint(mix(LEAF, DEEP, 0.25), 0.07), rings=7, n=13, rough=0.2, seed=g.rng.randrange(99), relief="leaf")
    g.dense = 1.0


# ---- what comes back ---------------------------------------------------------------------------

def awning():
    g = Geo("awning", 23)
    x0, x1, y, z = -HALF - 0.12, HALF + 0.12, FRONT - 0.07, ROOF + 0.09
    n = 13
    # Short and high, so that it never hides a face behind the counter.
    line = [(0, 0), (-0.1, -0.02), (-0.2, -0.055), (-0.29, -0.105), (-0.305, -0.13)]
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        us = (0, 0.5, 1)
        v = [(a + (b - a) * u, y + p, z + q + 0.018 * math.sin(u * math.pi)) for p, q in line for u in us]
        v += [(a + (b - a) * u, y - 0.31, z - 0.16 - 0.055 * math.sin(u * math.pi)) for u in us]
        f = [[k * 3 + e, k * 3 + e + 1, k * 3 + e + 4, k * 3 + e + 3] for k in range(5) for e in (0, 1)]
        c = g.tint(CORAL if i % 2 == 0 else CHALK, 0.03)
        g.add(v, f, c, axis=(0, -0.8, 1), face=(0, -1, 0.6))
        g.add([(p, q + 0.014, s - 0.014) for p, q, s in v], f, c * 0.7, axis=(0, -0.8, 1), face=(0, 1, -0.6))
    g.tube([(x, y - 0.3, z - 0.125) for x in np.linspace(x0 - 0.02, x1 + 0.02, 15)], 0.018, TIMBER, n=7, kind=WOOD)
    for x in (x0 + 0.05, x1 - 0.05):
        g.tube([(x, y - 0.02, z - 0.42), (x, y - 0.28, z - 0.13)], 0.016, IRON, n=5, kind=METAL)
    return Mesh(g, pivot=(0, y, z), rays=16)


def parasol():
    g = Geo("parasol", 24)
    x, y, z = -2.02, -1.75, 2.1
    with g.at(x, y, z, rx=0.05, ry=0.05):
        n = 10
        prof = [(0.02, 0.42), (0.3, 0.36), (0.6, 0.22), (0.85, 0.03), (0.87, -0.07)]
        with g.welded():
            for i in range(n):
                a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
                c = SUNNY if i % 2 else CHALK
                v = [(q * math.cos(t), q * math.sin(t), h - (0.03 * (q / 0.85) if k == 1 else 0) * -1) for q, h in prof for k, t in enumerate((a, (a + b) / 2, b))]
                f = [[3 * j + e, 3 * j + e + 1, 3 * j + e + 4, 3 * j + e + 3] for j in range(4) for e in (0, 1)]
                mid = ((a + b) / 2)
                look = (math.cos(mid), math.sin(mid), 1.0)
                g.add(v, f, c, axis=(0, 0, 1), face=look)
        with g.welded():
            for i in range(n):
                a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
                v = [(q * math.cos(t), q * math.sin(t), h - 0.014) for q, h in prof for t in (a, b)]
                g.add(v, [[2 * j, 2 * j + 1, 2 * j + 3, 2 * j + 2] for j in range(4)], mix(SUNNY if i % 2 else CHALK, TIMBER, 0.2), axis=(0, 0, 1), face=(-math.cos((a + b) / 2), -math.sin((a + b) / 2), -1.0))
        with g.at(0, 0, 0.45):
            g.blob(0.045, CORAL, rings=5, n=9, rough=0, kind=WOOD)
    return Mesh(g, pivot=(x, y, z), rays=16)


def big_cup():
    """The sign of the house: a cup as large as a barrel on the ridge."""
    g = Geo("sign-cup", 25)
    x, y, z = -0.75, FRONT + 1.45, FLOOR2 + 2.08
    with g.at(x, y, z, rz=-0.25):
        g.lathe([(0.3, 0), (0.62, 0.06), (0.64, 0.09), (0.6, 0.1), (0.25, 0.07)], CHALK, n=26, caps=False, kind=GLAZE)
        body = mix(CORAL, CHALK, 0.06)
        g.lathe([(0.2, 0.07), (0.33, 0.13), (0.43, 0.3)], body, n=26, caps=False, kind=GLAZE)
        g.lathe([(0.43, 0.3), (0.465, 0.44)], CHALK, n=26, caps=False, kind=GLAZE)
        g.lathe([(0.465, 0.44), (0.48, 0.58), (0.475, 0.61), (0.45, 0.61), (0.435, 0.56)], body, n=26, caps=False, kind=GLAZE)
        g.lathe([(0.44, 0.565), (0, 0.575)], "#5B3B2A", n=26, caps=False, kind=GLAZE)
        g.tube([(0.42 + 0.27 * math.sin(t), 0, 0.37 + 0.15 * math.cos(t)) for t in np.linspace(0, math.pi, 10)], 0.05, body, n=9, caps=False, kind=GLAZE)
    return Mesh(g, pivot=(x, y, z), rays=16)


def board():
    """A long board over the door. Its words are still missing."""
    g = Geo("sign-board", 26)
    x, y, z = 0, FRONT - 0.12, ROOF + 0.17
    g.block(-1.15, 1.15, y - 0.05, y + 0.02, z, z + 0.34, WOODWORK, r=0.03, div=(3, 1, 1), kind=WOOD, relief="woodx")
    g.box(-1.08, 1.08, y - 0.085, y - 0.03, z + 0.055, z + 0.285, mix(CHALK, SAND, 0.2), r=0.015, skip="+y", kind=WOOD, relief="woodx")
    for s in (-1, 1):
        with g.at(s * 0.93, y - 0.09, z + 0.1):
            g.lathe([(0.02, 0), (0.05, 0.03), (0.06, 0.09), (0.05, 0.1), (0, 0.095)], CORAL, n=12, caps=False, kind=GLAZE)
    return Mesh(g, pivot=(x, y, z + 0.34), rays=16)


def pendant(i, x, y):
    g = Geo(f"lamp-{i}", 40 + i)
    with g.at(x, y, ROOF):
        r.lamp_shade(g, 0.19, (SEA, CORAL)[i % 2], cord=0.42)
    return Mesh(g, pivot=(x, y, ROOF), rays=12)


def lights():
    """A string of small lamps over the terrace."""
    g = Geo("lamp-string", 45)
    pts = []
    for s in (-1, 1):
        p, q = np.array([s * 2.42, FRONT - 0.1, 3.3]), np.array([s * 3.25, -2.5, 2.75])
        line = [p + (q - p) * t - np.array([0, 0, 0.42 * 4 * t * (1 - t)]) for t in np.linspace(0, 1, 11)]
        g.tube([tuple(p) for p in line], 0.007, IRON, n=4, caps=False)
        pts += line
        g.tube([(s * 3.25, -2.5, 0), (s * 3.25, -2.5, 2.8)], 0.03, r.PALEWOOD, n=8, kind=WOOD, relief="woodz")
    for i, p in enumerate(pts):
        if i % 2 == 1:
            with g.at(p[0], p[1], p[2] - 0.07):
                g.blob((0.045, 0.045, 0.055), mix(SUNNY, CHALK, 0.5), rings=5, n=8, rough=0, kind=GLASS, glow=1.0)
                g.lathe([(0.02, 0.045), (0.02, 0.07)], IRON, n=6, caps=False)
    return Mesh(g, pivot=(0, FRONT, 3.0), rays=0)


def laundry():
    g = Geo("laundry", 46)
    x0, x1, y, z = -0.62, 0.62, FRONT - 0.48, FLOOR2 + 0.27
    for i, (a, w, h, c) in enumerate(((-0.6, 0.34, 0.36, CHALK), (-0.18, 0.2, 0.28, CORAL), (0.1, 0.42, 0.33, mix(BLUE, CHALK, 0.25)))):
        with g.at(a, y - 0.02, z):
            fn = lambda u, v: (w * u, -0.03 * math.sin(v * math.pi) - 0.02 * math.sin(u * 7 + i) * v, 0.03 - h * v if v > 0 else 0.03)
            g.grid(fn, 6, 4, g.tint(c, 0.02), flip=True, axis=(0, 1, 0))
            g.grid(lambda u, v: tuple(np.array(fn(u, v)) + (0, 0.012, 0)), 6, 4, c if isinstance(c, str) else c * 0.9, axis=(0, 1, 0))
    return Mesh(g, pivot=(0, y, z), rays=0)


def steam(name, x, y, z, k):
    g = Geo(name, 47)
    with g.at(x, y, z, s=k):
        for a, b, c, q, e in ((0, 0, 0, 0.1, 1), (0.07, 0.01, 0.12, 0.12, 2), (-0.05, 0.02, 0.26, 0.14, 3), (0.05, -0.02, 0.42, 0.11, 4)):
            with g.at(a, b, c):
                g.blob((q, q, q * 0.95), "#F6F1E8", rings=6, n=10, rough=0.12, seed=e)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=0)


def ribbons():
    g = Geo("curtain", 49)
    x, y, z = HALF - 0.06, 2.62, 1.78
    with g.at(x, y, z, rz=-math.pi / 2):
        for i in range(9):
            a = -0.29 + 0.065 * i
            c = (CORAL, SUNNY, SEA, CHALK)[i % 4]
            v = [(a + e * 0.03, -0.02 - 0.012 * math.sin(k * 1.4 + i), -1.62 * k / 5) for k in range(6) for e in (0, 1)]
            g.add(v, [[2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2] for k in range(5)], c, axis=(0, 1, 0), face=(0, -1, 0))
    return Mesh(g, pivot=(x, y, z), rays=0)


def parts():
    out = [awning(), parasol(), big_cup(), board(), pendant(1, -1.45, 1.1), pendant(2, 1.78, 1.1), lights(), laundry(), r.bell(0.86, 0.95, LEDGE), ribbons(),
           steam("smoke-cup", -0.75, FRONT + 1.45, FLOOR2 + 2.83, 1.0), steam("smoke-machine", -1.36, ROW, TOP + 0.9, 0.45)]
    return [(m.name, m, None) for m in out]


SPOTS = {
    "spot-a": Spot((MID - 0.02, 2.48, 0.1 + STEP), 0.0),
    "spot-b": Spot((-0.46, 2.66, 0.1 + STEP), 0.12),
    **slots(MID, ROW, TOP),
    "tray": Spot((MID, 0.96, LEDGE)),
    "find-1": Spot((-1.38, -1.46, 0.72)), "find-2": Spot((1.5, -2.42, 0.72)), "find-3": Spot((-1.42, 0.12, 0.655)), "find-4": Spot((1.72, 0.12, 0.655)),
    "find-5": Spot((0.62, -0.35, 0.0)), "find-6": Spot((-0.5, -1.0, 0.0)), "find-7": Spot((0.3, 0.12, FLOOR2 - 0.11)), "find-8": Spot((1.05, 3.06, 1.24)),
    "find-9": Spot((-0.72, 3.06, 1.7)), "find-10": Spot((0.25, -2.0, 0.0)),
}
SHOTS = {
    "wide": (((0.0, 2.5, -1.0), 10.7, 0.05, 0.12), ((0.0, 2.2, -1.0), 11.6, 0.05, 0.11)),
    "talk": (((0.1, 0.92, -1.9), 3.7, 0.0, 0.10), ((0.55, 1.3, -1.9), 4.4, 0.05, 0.10)),
    "table": (((0.2, 0.88, -1.35), 4.7, 0.0, 0.42), ((0.2, 1.05, -1.45), 4.3, 0.0, 0.4)),
}
FILL = [((0.2, -0.6, 2.35), (0.2, 3.0, 1.2), 2.6, 1.9), ((-1.1, 1.75, 2.97), (-1.1, 1.8, 0.0), 2.0, 1.8), ((1.1, 1.75, 2.97), (1.1, 1.8, 0.0), 2.0, 1.8)]
LAMPS = [((-1.45, 1.1, 2.33), 0.6), ((1.78, 1.1, 2.33), 0.6), ((0.2, 2.3, 2.75), 0.5), ((-2.4, -1.4, 2.4), 0.4), ((2.4, -1.4, 2.4), 0.4),
         ((-1.5, 0.2, 4.0), 0.2), ((1.5, 0.2, 4.0), 0.2), ((-4.0, 1.1, 1.3), 0.25), ((4.8, 0.6, 1.3), 0.25)]

if __name__ == "__main__":
    run(Place("cafe", ZONES, [street, room, counter, goods, house, terrace, sides], parts, SPOTS, SHOTS, LAMPS, ("bruno", "you"), fill=FILL))
