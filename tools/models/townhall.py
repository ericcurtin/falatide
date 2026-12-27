# SPDX-License-Identifier: Apache-2.0
"""The town hall: clinic, office and post room side by side under one arcade, and the square with the star in front."""
import math
import os
import sys
from contextlib import nullcontext

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import rooms as r  # noqa: E402
from kit import *  # noqa: E402,F403
from place import Place, run, slots  # noqa: E402
from town import *  # noqa: E402,F403

ZONES = ["square", "arcade", "upper", "clinic", "office", "post", "green", "sides"]
# RAISE lifts the arches, so that they never hide a face behind the counter.
RAISE = 0.3
FRONT, BACK, FLOOR, CEIL, UP = 0.4, 3.0, 0.3, 2.98 + RAISE, 3.45 + RAISE
COLS, BAYS = (-3.12, -1.12, 1.12, 3.12), ((-2.12, 1.66), (0.0, 1.9), (2.12, 1.66))
WHITE, OCHRE = mix(CHALK, "#F3E3D3", 0.35), mix("#E9B95B", SAND, 0.25)
CLINIC, OFFICE, POST = mix("#C8E8E2", CHALK, 0.25), mix("#F6DDB0", CHALK, 0.1), mix("#F4C7B4", CHALK, 0.25)
TOP, LEDGE, ROW = FLOOR + 0.84, FLOOR + 0.68, 1.44


def square(g):
    """Pale stones with a star of the winds in dark and blue ones."""
    g.zone = 0
    pale, dark = mix(CHALK, "#E4D9C8", 0.5), mix("#7E7A86", NAVY, 0.2)
    cx, cy, R = 0.0, -2.2, 1.5
    n = 32
    ring = lambda q, k: (cx + q * math.cos(2 * math.pi * k / n), cy + q * math.sin(2 * math.pi * k / n), 0.0)
    flat = dict(relief="mosaic", axis=(0, 0, 1), face=(0, 0, 1))
    # The star: long points to the four winds, short ones between them, each half dark and half light.
    g.piece = "star"
    for k in range(8):
        a = math.pi / 4 * k + math.pi / 2
        long, half = (1.12, 0.3) if k % 2 == 0 else (0.74, 0.3)
        tip = (cx + long * math.cos(a), cy + long * math.sin(a), 0.002 if k % 2 == 0 else 0.001)
        for s, c in ((-1, BLUE if k % 2 == 0 else TERRA), (1, dark if k % 2 == 0 else mix(TERRA, CHALK, 0.4))):
            b = a + s * math.pi / 8 * (1.0 if k % 2 == 0 else 0.7)
            side = (cx + half * math.cos(b), cy + half * math.sin(b), 0.002)
            with g.polished():
                g.add([(cx, cy, 0.002), tip, side], [[0, 1, 2]], c, **flat)
    g.piece = "star"
    for q0, q1, c in ((0.01, 1.2, pale), (1.2, 1.32, dark), (1.32, 1.42, pale), (1.42, R, dark)):
        z = -0.004 if q1 == 1.2 else 0.0
        v = [tuple(np.array(ring(q, k)) + (0, 0, z)) for q in (q0, q1) for k in range(n)]
        with g.polished():
            g.add(v, [[k, (k + 1) % n, n + (k + 1) % n, n + k] for k in range(n)], c, **flat)
    # The rest of the square around it: the ring to a box, then out to the edges.
    g.piece = "square"
    box = []
    for k in range(n):
        c, s = math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)
        m = 1.75 / max(abs(c), abs(s))
        box.append((cx + c * m, cy + s * m, 0.0))
    g.add([ring(R, k) for k in range(n)] + box, [[k, (k + 1) % n, n + (k + 1) % n, n + k] for k in range(n)], pale, **flat)
    for x0, x1, y0, y1, nx, ny in ((-1.75, 1.75, cy + 1.75, FRONT, 7, 2), (-1.75, 1.75, -5.2, cy - 1.75, 7, 2), (-5, -1.75, -5.2, FRONT, 5, 9), (1.75, 5, -5.2, FRONT, 5, 9)):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, 0.0), nx, ny, pale, **flat)
    g.dense = 0.3
    g.piece = "cobbles"
    cobble = mix("#C9B8A6", CHALK, 0.12)
    # Each a little lower than its neighbour and a little under it, so that no sky shows between them.
    for k, (x0, x1, y0, y1, nx, ny) in enumerate(((-14, -4.8, -9, 12, 5, 9), (4.8, 14, -9, 12, 5, 9), (-5.2, 5.2, -9, -5.0, 6, 2), (-5.2, -3.1, FRONT - 0.2, 12, 2, 6), (3.1, 5.2, FRONT - 0.2, 12, 2, 6))):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, -0.008 - 0.006 * (k > 1)), nx, ny, cobble, relief="cobble", axis=(0, 0, 1), kind=kit.POLISHED)
    g.dense = 1.0
    # Lines of dark stones that lead to the door.
    g.piece = "square"
    for x in (-1.12, 1.12, -3.12, 3.12):
        g.add([(x - 0.07, -0.55, 0.004), (x + 0.07, -0.55, 0.004), (x + 0.07, 0.0, 0.004), (x - 0.07, 0.0, 0.004)], [[0, 1, 2, 3]], dark, **flat)


def arcade(g):
    g.zone = 1
    # Two steps along the whole front.
    for y, z in ((-0.32, 0.15), (-0.02, FLOOR)):
        n = 9
        for i in range(n):
            a, b = -3.5 + 7.0 * i / n, -3.5 + 7.0 * (i + 1) / n
            g.box(a + 0.004, b - 0.004, y, FRONT + 0.3, z - 0.15, z, g.tint(STONE, 0.05), r=0.028, skip="-z+y", relief="rock")
    # Floors of the three rooms.
    for (x, w), c, d in zip(BAYS, (mix(SEA, CHALK, 0.5), mix(TIMBER, SAND, 0.25), mix(TERRA, SAND, 0.35)), (CHALK, None, mix(TERRA, CHALK, 0.55))):
        x0, x1 = x - w / 2 - 0.17, x + w / 2 + 0.17
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, FRONT + 0.2 + (BACK - FRONT - 0.2) * v, FLOOR - 0.04), 4, 4, lin(c) * 0.4, axis=(0, 0, 1))
        if d is None:
            for i in range(12):
                a, b = x0 + (x1 - x0) * i / 12, x0 + (x1 - x0) * (i + 1) / 12
                g.grid(lambda u, v: (a + 0.004 + (b - a - 0.008) * u, FRONT + 0.2 + (BACK - FRONT - 0.2) * v, FLOOR), 1, 4, g.tint(c, 0.06), kind=WOOD, relief="woody", axis=(0, 0, 1))
        else:
            for i in range(6):
                for j in range(8):
                    a, b, q = x0 + (x1 - x0) * i / 6, FRONT + 0.2 + (BACK - FRONT - 0.2) * j / 8, (x1 - x0) / 6
                    e = (BACK - FRONT - 0.2) / 8
                    g.add([(a + 0.004, b, FLOOR), (a + q - 0.004, b, FLOOR), (a + q - 0.004, b + e - 0.008, FLOOR), (a + 0.004, b + e - 0.008, FLOOR)], [[0, 1, 2, 3]], g.tint(c if (i + j) % 2 else d, 0.03), kind=GLAZE, relief="smooth")
    # Rooms: back, sides and ceiling, each in its own colour.
    for i, ((x, w), c) in enumerate(zip(BAYS, (CLINIC, OFFICE, POST))):
        g.piece = ("clinic-room", "office-room", "post-room")[i]
        x0, x1 = COLS[i], COLS[i + 1]
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, BACK, FLOOR + (CEIL - FLOOR) * v), 5, 5, c, relief="plaster", axis=(0, 1, 0))
        for xx, look in ((x0 + 0.06, 1), (x1 - 0.06, -1)):
            g.grid(lambda u, v: (xx, FRONT + 0.1 + (BACK - FRONT - 0.1) * u, FLOOR + (CEIL - FLOOR) * v), 4, 4, c, relief="plaster", axis=(1, 0, 0), face=(look, 0, 0))
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, FRONT + 0.1 + (BACK - FRONT - 0.1) * v, CEIL), 3, 3, WHITE, axis=(0, 0, 1), face=(0, 0, -1))
        g.box(x0 + 0.06, x1 - 0.06, BACK - 0.025, BACK, FLOOR, FLOOR + 0.1, OCHRE if i == 1 else WHITE, r=0.008, skip="+y-x+x", kind=WOOD)
    for s in (-1, 1):
        g.piece = "arcade"
        g.block(*sorted((s * 3.12, s * 3.4)), FRONT + 0.05, BACK + 0.2, 0, UP, WHITE, r=0.04, div=(1, 4, 5), skip="-z+z", relief="plaster")
    g.block(-3.4, 3.4, BACK + 0.02, BACK + 0.2, 0, UP, WHITE, r=0.04, div=(4, 1, 3), skip="-z+z", relief="plaster")
    # Columns, and arches with a rim of stone.
    g.piece = "arches"
    for x in COLS:
        g.block(x - 0.2, x + 0.2, FRONT - 0.2, FRONT + 0.2, 0.0, FLOOR + 0.2, STONE, r=0.035, skip="-z", relief="rock")
        with g.at(x, FRONT, FLOOR + 0.2):
            g.lathe([(0.17, 0), (0.175, 0.04), (0.135, 0.07), (0.128, 0.5), (0.12, 1.2 + RAISE), (0.15, 1.24 + RAISE), (0.155, 1.28 + RAISE)], STONE, n=16, caps=False, relief="rock")
        g.block(x - 0.2, x + 0.2, FRONT - 0.19, FRONT + 0.19, FLOOR + 1.48 + RAISE, FLOOR + 1.62 + RAISE, STONE, r=0.03, relief="rock")
        if abs(x) < 2:
            g.box(x - 0.06, x + 0.06, FRONT + 0.1, FRONT + 0.4, FLOOR, CEIL, WHITE, skip="-z+z+y-x+x", relief="plaster")
    spring, crown = FLOOR + 1.62 + RAISE, UP
    for i, (x, w) in enumerate(BAYS):
        x0, x1 = COLS[i], COLS[i + 1]
        a = (x1 - x0) / 2 - 0.2
        mid, rise = (x0 + x1) / 2, 0.82
        t = np.linspace(math.pi, 0, 15)
        arc = [(mid + a * math.cos(q), spring + rise * math.sin(q)) for q in t]
        # Wall above the arch, from the curve up to the ledge.
        v = [(p, FRONT - 0.14, q) for p, q in arc] + [(x0 + (x1 - x0) * k / 14, FRONT - 0.14, crown) for k in range(15)]
        g.add(v, [[k, k + 1, 16 + k, 15 + k] for k in range(14)], WHITE, relief="plaster", axis=(0, 1, 0))
        for s, e in ((x0, 0), (x1, 14)):
            g.add([(s, FRONT - 0.14, spring), (arc[e][0], FRONT - 0.14, spring), (s, FRONT - 0.14, crown)], [[0, 1, 2]], WHITE, relief="plaster", face=(0, -1, 0), axis=(0, 1, 0))
        g.add([(p, y, q) for y in (FRONT - 0.14, FRONT + 0.16) for p, q in arc], [[k, k + 1, 16 + k, 15 + k] for k in range(14)], WHITE, relief="plaster", face=(0, 0, -1), axis=(0, 0, 1))
        g.tube([(p, FRONT - 0.15, q) for p, q in arc], 0.062, OCHRE, n=8, caps=False, relief="rock")
        with g.at(mid, FRONT - 0.2, spring + rise):
            g.box(-0.09, 0.09, -0.05, 0.08, -0.1, 0.2, OCHRE, r=0.025, relief="rock")
    # A band of glazed tiles over the arches.
    with g.at(0, FRONT - 0.145, 0):
        g.piece = "tiles"
        wall_tiles(g, -3.3, 3.3, spring + rise + 0.22, UP - 0.09, size=0.2)
    g.block(-3.5, 3.5, FRONT - 0.3, FRONT + 0.1, UP - 0.05, UP + 0.09, OCHRE, r=0.04, div=(6, 1, 1), relief="rock")


def upper(g):
    g.zone = 2
    top = UP + 1.5
    g.block(-3.3, 3.3, FRONT - 0.1, BACK + 0.2, UP, top, WHITE, r=0.05, div=(8, 2, 4), skip="-z+z", relief="plaster")
    with g.at(0, FRONT - 0.1, UP):
        for x in (-2.35, 2.35):
            window(g, x, 0.38, 0.52, 0.72, frame=OCHRE, shut=BLUE, box=TERRA)
        for x in (-0.85, 0.85):
            window(g, x, 0.22, 0.42, 0.92, frame=OCHRE, arch=0.21)
        with g.at(0, 0, 0.09):
            door(g, 0, 0.62, 1.12, BLUE, frame=OCHRE)
        # The balcony for speeches.
        g.piece = "balcony"
        g.block(-1.3, 1.3, -0.62, 0, -0.03, 0.08, STONE, r=0.035, div=(3, 1, 1), skip="+y", relief="rock")
        for x in np.linspace(-1.18, 1.18, 13):
            with g.at(x, -0.54, 0.08):
                g.lathe([(0.035, 0), (0.025, 0.05), (0.045, 0.14), (0.022, 0.25), (0.036, 0.3)], WHITE, n=7, caps=False)
        g.box(-1.3, 1.3, -0.61, -0.47, 0.37, 0.45, STONE, r=0.03, relief="rock")
        for s in (-1, 1):
            g.box(s * 1.25 - 0.07, s * 1.25 + 0.07, -0.62, -0.46, 0.05, 0.5, STONE, r=0.025, relief="rock")
            g.box(*sorted((s * 1.18, s * 1.3)), -0.5, 0, 0.37, 0.45, STONE, r=0.02, relief="rock")
        for s in (-1, 1):
            # Brackets in two steps, as cut from stone.
            g.box(s * 0.85 - 0.085, s * 0.85 + 0.085, -0.5, 0.02, -0.14, -0.02, STONE, r=0.03, skip="+y+z", relief="rock")
            g.box(s * 0.85 - 0.07, s * 0.85 + 0.07, -0.28, 0.02, -0.27, -0.12, STONE, r=0.035, skip="+y+z", relief="rock")
    # Ledge, then the curved gable with the bell.
    y = FRONT - 0.1
    g.piece = "gable"
    g.block(-3.45, 3.45, y - 0.12, y + 0.3, top - 0.05, top + 0.1, OCHRE, r=0.045, div=(6, 1, 1), relief="rock")
    outline = [(-1.5, 0), (-1.42, 0.22), (-1.12, 0.32), (-0.86, 0.5), (-0.76, 0.84), (-0.62, 1.12), (-0.36, 1.3), (0, 1.37), (0.36, 1.3), (0.62, 1.12), (0.76, 0.84), (0.86, 0.5), (1.12, 0.32), (1.42, 0.22), (1.5, 0)]
    z = top + 0.09
    hole = [(-0.3, 0.42), (-0.3, 0.42), (-0.3, 0.42), (-0.3, 0.42), (-0.3, 0.76), (-0.25, 0.93), (-0.14, 1.03), (0, 1.06), (0.14, 1.03), (0.25, 0.93), (0.3, 0.76), (0.3, 0.42), (0.3, 0.42), (0.3, 0.42), (0.3, 0.42)]
    n = len(outline)
    for yy, look in ((y - 0.02, -1), (y + 0.24, 1)):
        v = [(p, yy, z + q) for p, q in outline] + [(p, yy, z + q) for p, q in hole]
        g.add(v, [[k, k + 1, n + k + 1, n + k] if hole[k] != hole[k + 1] else [k, k + 1, n + k] for k in range(n - 1)], WHITE, relief="plaster", face=(0, look, 0), axis=(0, 1, 0))
        g.add([(-1.5, yy, z), (1.5, yy, z), (0.3, yy, z + 0.42), (-0.3, yy, z + 0.42)], [[0, 1, 2, 3]], WHITE, relief="plaster", face=(0, look, 0), axis=(0, 1, 0))
    h = [(-0.3, 0.42)] + hole[4:11] + [(0.3, 0.42)]
    g.add([(p, yy, z + q) for yy in (y - 0.02, y + 0.24) for p, q in h], [[k, k + 1, 10 + k, 9 + k] for k in range(8)], OCHRE, face=(0, 0, -1), axis=(0, 0, 1))
    g.add([(-0.3, y - 0.02, z + 0.42), (0.3, y - 0.02, z + 0.42), (0.3, y + 0.24, z + 0.42), (-0.3, y + 0.24, z + 0.42)], [[0, 1, 2, 3]], OCHRE, face=(0, 0, 1))
    g.tube([(p, y + 0.11, z + q + 0.02) for p, q in outline], 0.1, OCHRE, n=8, relief="rock")
    with g.at(0, y + 0.11, z + 1.45):
        g.lathe([(0.07, 0), (0.05, 0.05), (0.09, 0.13), (0.07, 0.2), (0, 0.24)], OCHRE, n=12, caps=False)
    for x in (-3.3, -2.0, 2.0, 3.3):
        with g.at(x, y + 0.1, top + 0.1):
            g.lathe([(0.09, 0), (0.07, 0.05), (0.05, 0.1), (0.12, 0.2), (0.11, 0.3), (0.03, 0.38), (0, 0.42)], OCHRE, n=12, caps=False)
    # A roof of tiles behind.
    for s in (-1, 1):
        x0, x1 = sorted((s * 1.5, s * 3.45))
        g.tiles((x0, y + 0.32, top + 0.06), (x1 - x0, 0, 0), (0, 1.3, 0.72), 7, 4, ROOFS)
    g.piece = "roof"
    g.grid(lambda u, v: (-3.4 + 6.8 * u, y + 0.3 + 1.32 * v, top + 0.03 + 0.72 * v), 5, 2, ROOFS[1] * 0.8)
    g.tube([(x, y + 1.62, top + 0.82) for x in np.linspace(-3.45, 3.45, 8)], 0.08, ROOFS[1], n=7)


def clinic(g):
    g.zone = 3
    cx = BAYS[0][0]
    with g.at(cx, BACK, 0):
        # Shelf of medicine, all labels empty.
        for z in (FLOOR + 1.35, FLOOR + 1.75):
            r.shelf(g, -0.1, 0.86, z, 0.22, CHALK)
            for i in range(6):
                with g.at(0.0 + 0.155 * i, -0.11, z):
                    if (i + int(z * 5)) % 3 == 0:
                        r.jar(g, 0.16, CHALK, (CORAL, SEA)[i % 2])
                    else:
                        r.bottle(g, 0.26, (mix(TIMBER, SUNNY, 0.3), mix(SEA, DEEP, 0.2), mix(PLUM, CHALK, 0.1))[i % 3], CHALK)
        # The chart for the eyes: shapes that get smaller.
        g.box(-0.8, -0.32, -0.03, 0, FLOOR + 1.12, FLOOR + 1.92, CHALK, r=0.01, skip="+y")
        for row, (k, q) in enumerate(((1, 0.09), (2, 0.06), (3, 0.045), (4, 0.03))):
            for i in range(k):
                r.disc(g, -0.56 + (i - (k - 1) / 2) * q * 2.7, FLOOR + 1.76 - 0.18 * row, q, -0.034, NAVY if (i + row) % 2 == 0 else CORAL, n=(4, 14, 3)[(i + row) % 3])
    # Couch with a paper sheet, and a pillow.
    with g.at(cx - 0.1, 2.25, FLOOR):
        for x in (-0.68, 0.68):
            g.tube([(x, -0.22, 0), (x, -0.22, 0.5), (x, 0.22, 0.5), (x, 0.22, 0)], 0.022, r.STEEL, n=7, kind=METAL)
        g.block(-0.82, 0.82, -0.31, 0.31, 0.48, 0.62, mix(SEA, CHALK, 0.1), r=0.055, div=(3, 1, 1))
        g.block(-0.5, 0.56, -0.318, 0.318, 0.5, 0.632, CHALK, r=0.05, div=(3, 1, 1), skip="-z")
        with g.at(-0.62, 0, 0.6, rz=0.1):
            r.cushion(g, 0.36, 0.5, 0.15, mix(CHALK, SEA, 0.15))
    # Scales with a tall column.
    with g.at(cx + 0.72, 1.45, FLOOR):
        g.box(-0.17, 0.17, -0.2, 0.2, 0, 0.09, CHALK, r=0.03, skip="-z", kind=GLAZE)
        g.box(-0.13, 0.13, -0.17, 0.05, 0.09, 0.1, NAVY, r=0.008, skip="-z")
        g.tube([(0, 0.15, 0.08), (0, 0.15, 1.12)], 0.03, CHALK, n=9, kind=GLAZE)
        with g.at(0, 0.13, 1.2, rx=math.pi / 2):
            g.lathe([(0.12, -0.03), (0.13, 0), (0.12, 0.03)], CORAL, n=20, caps=False, kind=GLAZE)
            g.lathe([(0.115, 0.03), (0, 0.032)], CHALK, n=20, caps=False)
        g.tube([(0, 0.095, 1.2), (0.05, 0.093, 1.27)], 0.007, NAVY, n=4, caps=False)
    # A screen of cloth on wheels.
    with g.at(cx - 0.82, 1.5, FLOOR, rz=0.55):
        for x in (-0.3, 0.3):
            g.tube([(x, 0, 0.03), (x, 0, 1.36)], 0.017, r.STEEL, n=6, kind=METAL)
        g.tube([(-0.3, 0, 1.36), (0.3, 0, 1.36)], 0.017, r.STEEL, n=6, kind=METAL)
        with g.at(-0.28, 0.03, 1.32):
            r.curtain(g, 0.56, 1.1, mix(SEA, CHALK, 0.55), folds=4)


def drawers(g, w, h, nx, nz, color, knob=SUNNY):
    """A chest of many small drawers, front at y = 0."""
    g.box(-w / 2, w / 2, 0, 0.3, 0, h, color, r=0.02, skip="+y-z", kind=WOOD, relief="woodx")
    a, b = (w - 0.04) / nx, (h - 0.04) / nz
    for i in range(nx):
        for j in range(nz):
            x, z = -w / 2 + 0.02 + a * i, 0.02 + b * j
            g.box(x + 0.008, x + a - 0.008, -0.018, 0.0, z + 0.008, z + b - 0.008, g.tint(mix(color, SAND, 0.25), 0.05), r=0.008, skip="+y", kind=WOOD, relief="woodx")
            with g.at(x + a / 2, -0.024, z + b / 2):
                g.blob(0.012, knob, rings=3, n=6, rough=0, kind=METAL)


def office(g):
    g.zone = 4
    oak, dark = mix(TIMBER, SAND, 0.12), r.DARKWOOD
    g.piece = "counter"
    w = 0.97
    # The counter: high part for things, low shelf in front for the tray.
    g.block(-w, w, ROW - 0.42, ROW + 0.42, FLOOR, TOP - 0.05, dark, r=0.03, div=(3, 1, 2), skip="-z+z", kind=WOOD, relief="woodz")
    g.block(-w - 0.02, w + 0.02, 0.56, ROW - 0.36, FLOOR, LEDGE - 0.05, dark, r=0.03, div=(4, 1, 2), skip="-z+z+y", kind=WOOD, relief="woodz")
    g.block(-w - 0.03, w + 0.03, ROW - 0.45, ROW + 0.44, TOP - 0.055, TOP, oak, r=0.022, div=(4, 1, 1), kind=WOOD, relief="woodx")
    g.block(-w - 0.05, w + 0.05, 0.49, ROW - 0.42, LEDGE - 0.055, LEDGE, oak, r=0.022, div=(4, 1, 1), skip="+y", kind=WOOD, relief="woodx")
    for i in range(3):
        with g.at(-0.64 + 0.64 * i, 0.56, FLOOR + 0.1):
            g.ring(0.42, 0.38, 0.035, 0.022, mix(dark, SAND, 0.25), r=0.008, kind=WOOD)
    # Behind: a chest of small drawers, files above it, a calendar and a round window.
    g.piece = "office"
    with g.at(-0.42, BACK - 0.31, FLOOR):
        drawers(g, 0.98, 1.05, 5, 6, TIMBER)
        with g.at(-0.46, 0.2, 1.05):
            r.books(g, 0.5, 0.3, (CORAL, SEA, BLUE, SUNNY), 0.16)
        with g.at(0.28, 0.1, 1.05):
            globe(g)
    with g.at(0.58, BACK, 0):
        # Twelve leaves for twelve months: nobody knows which is which.
        g.box(-0.33, 0.33, -0.03, 0, FLOOR + 1.02, FLOOR + 1.86, dark, r=0.015, skip="+y", kind=WOOD, relief="woodz")
        for i in range(12):
            x, z = -0.2 + 0.2 * (i % 3), FLOOR + 1.69 - 0.2 * (i // 3)
            c = (mix(BLUE, CHALK, 0.4), mix(BLUE, CHALK, 0.6), LEAF, mix(LEAF, CHALK, 0.4), SUNNY, CORAL, CORAL, SUNNY, TERRA, TERRA, PLUM, mix(BLUE, CHALK, 0.4))[i]
            g.box(x - 0.08, x + 0.08, -0.042, -0.03, z - 0.08, z + 0.08, CHALK, r=0.005, skip="+y")
            g.box(x - 0.08, x + 0.08, -0.046, -0.03, z + 0.035, z + 0.08, c, r=0.004, skip="+y")
    # Stamps on a small carousel and an ink pad on the counter's end.
    g.piece = "counter"
    with g.at(-0.78, 0.72, LEDGE):
        g.lathe([(0.07, 0), (0.06, 0.015), (0.01, 0.02), (0.01, 0.2), (0.075, 0.2), (0.075, 0.21), (0, 0.215)], r.STEEL, n=12, caps=False, kind=METAL)
        for i in range(6):
            t = 2 * math.pi * i / 6
            with g.at(0.062 * math.cos(t), 0.062 * math.sin(t), 0.07):
                g.lathe([(0.02, 0), (0.02, 0.03), (0.008, 0.045), (0.014, 0.1), (0, 0.115)], (CORAL, SEA, SUNNY)[i % 3], n=7, caps=False, kind=WOOD)
    with g.at(0.8, 0.72, LEDGE, rz=-0.2):
        g.box(-0.09, 0.09, -0.12, 0.12, 0, 0.022, CHALK, r=0.004, skip="-z")
        g.box(-0.085, 0.085, -0.11, 0.11, 0.022, 0.03, mix(CHALK, SAND, 0.2), r=0.003, skip="-z")
        g.tube([(-0.03, -0.06, 0.04), (0.06, 0.08, 0.05)], [0.007, 0.01], BLUE, n=6, kind=GLAZE)


def globe(g):
    g.lathe([(0.085, 0), (0.07, 0.02), (0.015, 0.035), (0.013, 0.09)], r.DARKWOOD, n=12, caps=False, kind=WOOD)
    with g.at(0, 0, 0.23, ry=0.35):
        first = len(g.v)
        g.blob(0.135, SEA, rings=12, n=20, rough=0, kind=GLAZE)
        v = g.v[first]
        land_ = noise(v, 7.0, 4) + 0.5 * noise(v, 15.0, 6)
        g.c[first] = np.where((land_ > 0.12)[:, None], lin(LEAF), lin(mix(BLUE, SEA, 0.4)))
    g.tube([(0.15 * math.cos(t), 0, 0.23 + 0.15 * math.sin(t)) for t in np.linspace(-1.9, 1.3, 12)], 0.009, SUNNY, n=5, kind=METAL)


def post(g):
    g.zone = 5
    cx = BAYS[2][0]
    # Pigeonholes full of letters without addresses.
    with g.at(cx, BACK - 0.26, FLOOR + 0.72):
        w, h, nx, nz = 1.66, 1.25, 7, 5
        g.box(-w / 2, w / 2, 0.22, 0.26, 0, h, r.DARKWOOD, r=0.01, skip="+y", kind=WOOD)
        a, b = w / nx, h / nz
        for i in range(nx + 1):
            g.box(-w / 2 + a * i - 0.011, -w / 2 + a * i + 0.011, 0, 0.23, 0, h, mix(TIMBER, SAND, 0.2), r=0.006, skip="+y", kind=WOOD, relief="woodz")
        for j in range(nz + 1):
            g.box(-w / 2, w / 2, 0.004, 0.23, b * j - 0.011, b * j + 0.011, mix(TIMBER, SAND, 0.2), r=0.006, skip="+y-x+x", kind=WOOD, relief="woodx")
        for i in range(nx):
            for j in range(nz):
                for k in range(g.rng.choice((0, 1, 2, 2, 3))):
                    x = -w / 2 + a * i + 0.03 + k * 0.045
                    q = g.rng.uniform(0.12, 0.17)
                    g.box(x, x + 0.02, 0.03 + 0.02 * k, 0.2, b * j + 0.012, b * j + 0.012 + q, g.tint(g.rng.choice((CHALK, CHALK, mix(CORAL, CHALK, 0.4), mix(SEA, CHALK, 0.4), SAND)), 0.04), r=0.003, skip="+y-z")
    # Parcels, one on the other, a sack, and the scales for letters.
    for x, y, z, w, d, h, t, c in ((-0.55, 1.9, 0, 0.5, 0.4, 0.36, 0.1, "#C99A66"), (-0.5, 1.92, 0.36, 0.36, 0.32, 0.24, -0.25, "#D9B48A"), (0.05, 2.05, 0, 0.42, 0.36, 0.5, -0.1, "#B98A55"), (0.02, 2.05, 0.5, 0.3, 0.26, 0.16, 0.3, "#D9B48A"), (-0.72, 1.3, 0, 0.32, 0.28, 0.24, 0.3, "#D9B48A")):
        with g.at(cx + x, y, FLOOR + z, rz=t):
            g.box(-w / 2, w / 2, -d / 2, d / 2, 0, h, g.tint(c, 0.05), r=0.018, skip="-z")
            tape = (CORAL, CHALK, BLUE)[int(abs(x) * 10) % 3]
            g.box(-0.02, 0.02, -d / 2 - 0.005, d / 2 + 0.005, 0.005, h + 0.005, tape, r=0.004, skip="-z")
            g.box(-w / 2 - 0.005, w / 2 + 0.005, -0.02, 0.02, 0.005, h + 0.005, tape, r=0.004, skip="-z")
    with g.at(cx + 0.62, 1.75, FLOOR):
        g.lathe([(0.2, 0), (0.25, 0.1), (0.25, 0.3), (0.2, 0.46), (0.12, 0.53), (0.16, 0.6), (0.18, 0.64), (0.13, 0.63), (0, 0.55)], mix(SAND, TIMBER, 0.2), n=16, caps=False)
        g.lathe([(0.13, 0.515), (0.137, 0.53), (0.13, 0.545)], CORAL, n=14, caps=False)
    # The letter box in the square: round, coral, with a wide mouth.
    g.piece = "letter-box"
    with g.at(3.05, -0.75, 0):
        g.lathe([(0.24, 0), (0.24, 0.1), (0.2, 0.12), (0.2, 0.98), (0.235, 1.0), (0.235, 1.06), (0.2, 1.12), (0.1, 1.17), (0, 1.18)], [NAVY, NAVY] + [CORAL] * 6, n=22, caps=False, kind=GLAZE)
        g.box(-0.12, 0.12, -0.222, -0.17, 0.82, 0.87, NAVY, r=0.012, skip="+y")
        g.box(-0.1, 0.1, -0.215, -0.17, 0.48, 0.68, CHALK, r=0.012, skip="+y")


def green(g):
    """Two orange trees in tubs, a bench and pigeons."""
    g.zone = 6
    g.piece = "orange-trees"
    for x, y in ((-2.75, -0.95), (2.35, -1.75)):
        with g.at(x, y, 0):
            g.block(-0.27, 0.27, -0.27, 0.27, 0.03, 0.46, mix(BLUE, CHALK, 0.1), r=0.03, skip="-z", kind=WOOD, relief="woodz")
            g.box(-0.24, 0.24, -0.24, 0.24, 0.44, 0.47, mix(TIMBER, NAVY, 0.45), r=0.01, skip="-z")
            g.tube([(0, 0, 0.44), (0.02, 0, 0.8), (0, 0, 1.15)], [0.05, 0.042, 0.04], r.DARKWOOD, n=8, kind=WOOD, relief="woodz")
            with g.at(0, 0, 1.5):
                g.blob((0.52, 0.52, 0.5), g.tint(mix(LEAF, DEEP, 0.2), 0.04), rings=9, n=16, rough=0.1, seed=int(x * 7) % 90, relief="leaf")
                for i in range(9):
                    t, u = -0.3 - i * 0.52, -0.55 + (i * 0.37) % 1.2
                    with g.at(0.52 * math.cos(t) * math.cos(u), 0.52 * math.sin(t) * math.cos(u), 0.5 * math.sin(u)):
                        g.blob(0.062, "#FF9A3D", rings=6, n=9, rough=0)
    g.piece = "bench"
    with g.at(-2.35, -1.75, 0, rz=0.5):
        for x in (-0.5, 0.5):
            g.tube([(x, -0.17, 0), (x, -0.15, 0.4), (x, 0.17, 0.42), (x, 0.24, 0.82)], 0.026, IRON, n=7, kind=METAL)
            g.tube([(x, 0.17, 0.42), (x, 0.21, 0)], 0.026, IRON, n=7, kind=METAL)
        for i in range(3):
            g.box(-0.68, 0.68, -0.19 + 0.13 * i, -0.08 + 0.13 * i, 0.42, 0.455, g.tint(mix(TIMBER, SAND, 0.2), 0.05), r=0.013, kind=WOOD, relief="woodx")
        for i in range(2):
            with g.at(0, 0.215 + 0.035 * i, 0.6 + 0.14 * i, rx=-0.17):
                g.box(-0.68, 0.68, -0.015, 0.015, -0.05, 0.05, g.tint(mix(TIMBER, SAND, 0.2), 0.05), r=0.012, kind=WOOD, relief="woodx")
    # Close to the viewer: the postman's bicycle, and a pot of flowers.
    g.piece = "bicycle"
    with g.at(1.5, -3.72, 0, rz=-0.5, rx=0.06):
        bicycle(g)
    g.piece = "bench"
    with g.at(-1.62, -3.98, 0):
        pot(g, 0, 0, 0, 1.9, "flowers", BLUE)
    g.piece = "pigeons"
    for x, y, t in ((0.85, -1.15, 0.5), (1.25, -1.35, 2.2), (-1.35, -3.1, -0.8)):
        # The one beside the star pecks.
        with g.at(x, y, 0, rz=t), g.lifted("pigeon", whole=True, light=1.1) if t == -0.8 else nullcontext():
            pigeon(g)


def bicycle(g):
    """The postman's, leaning on its stand. The front is to -X."""
    c = CORAL
    for x in (-0.46, 0.46):
        with g.at(x, 0, 0.33):
            g.tube([(0.3 * math.cos(t), 0, 0.3 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 27)[:-1]], 0.024, NAVY, n=7, closed=True)
            for k in range(5):
                t = k * math.pi / 5
                g.tube([(0.29 * math.cos(t), 0, 0.29 * math.sin(t)), (-0.29 * math.cos(t), 0, -0.29 * math.sin(t))], 0.005, r.STEEL, n=3, caps=False, kind=METAL)
            with g.at(0, 0, 0):
                g.blob(0.035, r.STEEL, rings=4, n=8, rough=0, kind=METAL)
    low, seat, head = (0.05, 0, 0.3), (0.2, 0, 0.82), (-0.33, 0, 0.8)
    for a, b in ((low, seat), (low, head), (seat, head), (low, (0.46, 0, 0.33)), ((0.17, 0, 0.72), (0.46, 0, 0.33)), (head, (-0.46, 0, 0.33))):
        g.tube([a, b], 0.02, c, n=8, kind=GLAZE)
    g.tube([seat, (0.22, 0, 0.9)], 0.014, r.STEEL, n=6, kind=METAL)
    with g.at(0.24, 0, 0.93):
        g.blob((0.14, 0.075, 0.035), r.DARKWOOD, rings=6, n=11, rough=0)
    g.tube([head, (-0.32, 0, 0.95)], 0.016, r.STEEL, n=6, kind=METAL)
    g.tube([(-0.2, -0.24, 0.97), (-0.31, -0.13, 0.99), (-0.33, 0, 0.96), (-0.31, 0.13, 0.99), (-0.2, 0.24, 0.97)], 0.014, r.STEEL, n=6, kind=METAL)
    with g.at(-0.52, 0, 0.72):
        r.basket(g, 0.17, 0.2)
        for k, (x, t) in enumerate(((-0.05, 0.1), (0.03, -0.15), (0.08, 0.2))):
            with g.at(x, 0, 0.08, ry=t):
                g.box(-0.006, 0.006, -0.11, 0.11, 0, 0.22, (CHALK, mix(SEA, CHALK, 0.4), mix(CORAL, CHALK, 0.4))[k], r=0.003)
    with g.at(0.05, 0, 0.3):
        g.tube([(-0.09, -0.05, -0.08), (0.0, -0.02, 0.0), (0.09, 0.05, 0.08)], 0.012, NAVY, n=5)
    g.tube([(0.42, -0.02, 0.3), (0.36, -0.16, 0.02)], 0.012, NAVY, n=5)


def pigeon(g):
    c = mix("#8E9BC9", STONE, 0.4)
    for s in (-1, 1):
        g.tube([(s * 0.025, 0, 0.09), (s * 0.03, -0.01, 0)], 0.007, CORAL, n=4, caps=False)
    with g.at(0, 0, 0.13, rx=0.35):
        g.blob((0.06, 0.105, 0.065), c, rings=7, n=11, rough=0)
        g.add([(-0.03, 0.08, 0.01), (0.03, 0.08, 0.01), (0.035, 0.19, -0.005), (-0.035, 0.19, -0.005)], [[0, 1, 2, 3]], mix(c, NAVY, 0.4), face=(0, 0, 1))
    g.tube([(0, -0.065, 0.15), (0, -0.085, 0.22)], [0.045, 0.03], mix(c, SEA, 0.5), n=9)
    with g.at(0, -0.09, 0.245):
        g.blob(0.036, c, rings=6, n=9, rough=0)
        g.tube([(0, -0.03, 0), (0, -0.065, -0.01)], [0.012, 0.003], SUNNY, n=5)
        for s in (-1, 1):
            with g.at(s * 0.028, -0.018, 0.008):
                g.blob(0.008, NAVY, rings=3, n=6, rough=0)


def sides(g):
    g.zone = 7
    g.dense = 0.75
    g.piece = "neighbours"
    for x, y, w, h, c, trim, style, turn in ((-5.3, 1.6, 2.1, 2.5, mix("#F2B9A0", CORAL, 0.12), CHALK, "gable", 0.1), (5.4, 1.4, 2.2, 2.4, mix("#8FB7DC", BLUE, 0.15), CHALK, "eaves", -0.1), (7.9, 2.6, 2.1, 2.2, mix("#F6D48A", SUNNY, 0.2), CHALK, "gable", -0.2), (-7.8, 2.6, 2.1, 2.2, mix("#9CCFC4", SEA, 0.1), CHALK, "eaves", 0.2)):
        with g.at(x, y, 0, rz=turn):
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.9, h, 0.85, c, trim, cols=8 if style == "eaves" else 4, rows=4)
            door(g, -0.48, 0.56, 1.4, SEA)
            window(g, 0.46, 0.66, 0.46, 0.56, shut=SUNNY)
            window(g, 0.1, 1.72, 0.36, 0.42, box=TERRA)
    g.piece = "trees"
    for x, y, h in ((-4.3, 5.2, 4.4), (4.4, 5.4, 4.2)):
        g.tube([(x, y, 0), (x + 0.1, y, h * 0.5), (x, y, h * 0.8)], [0.14, 0.11, 0.08], r.DARKWOOD, n=7, kind=WOOD)
        for dx, dz, k in ((0, 0, 1), (-0.6, -0.4, 0.7), (0.6, -0.35, 0.75)):
            with g.at(x + dx, y, h + dz):
                g.blob((0.85 * k, 0.7 * k, 0.62 * k), g.tint(mix(LEAF, DEEP, 0.25), 0.07), rings=7, n=13, rough=0.2, seed=g.rng.randrange(99), relief="leaf")
    g.dense = 1.0
    g.relabel("neighbours", "left-side", lambda x, y, z: x < 0)
    g.relabel("neighbours", "right-side", lambda x, y, z: x >= 0)
    g.relabel("trees", "left-side", lambda x, y, z: x < 0)
    g.relabel("trees", "right-side", lambda x, y, z: x >= 0)


# ---- what comes back ---------------------------------------------------------------------------

def hanging_sign(name, x, color, draw):
    """A round board that hangs in an arch."""
    g = Geo(name, 60)
    y, z = FRONT - 0.02, FLOOR + 2.36 + RAISE
    with g.at(x, y, z):
        for s in (-1, 1):
            g.tube([(s * 0.14, 0, 0.12), (s * 0.12, 0, -0.06)], 0.009, IRON, n=5, caps=False, kind=METAL)
        with g.at(0, 0.03, -0.27, rx=math.pi / 2):
            g.lathe([(0.235, 0), (0.25, 0.015), (0.25, 0.05), (0.235, 0.062)], color, n=26, caps=False, kind=GLAZE)
            g.lathe([(0.235, 0.062), (0.2, 0.066)], CHALK, n=26, caps=False, kind=GLAZE)
            g.lathe([(0.2, 0.064), (0, 0.066)], color, n=26, caps=False, kind=GLAZE)
        with g.at(0, -0.04, -0.27):
            draw(g)
    return Mesh(g, pivot=(x, y, z + 0.1), rays=12)


def cross(g):
    g.box(-0.045, 0.045, -0.02, 0, -0.13, 0.13, CHALK, r=0.012, skip="+y", kind=GLAZE)
    g.box(-0.13, 0.13, -0.022, 0, -0.045, 0.045, CHALK, r=0.012, skip="+y", kind=GLAZE)


def envelope(g):
    g.box(-0.135, 0.135, -0.018, 0, -0.085, 0.085, CHALK, r=0.01, skip="+y", kind=GLAZE)
    g.tube([(-0.125, -0.022, 0.075), (0, -0.026, -0.015), (0.125, -0.022, 0.075)], 0.009, NAVY, n=5)


def board():
    """The long board on the balcony. Its words are gone."""
    g = Geo("sign-board", 61)
    y, z = FRONT - 0.76, UP + 0.1
    g.block(-0.95, 0.95, y - 0.05, y, z - 0.02, z + 0.27, BLUE, r=0.025, div=(3, 1, 1), kind=GLAZE)
    g.box(-0.88, 0.88, y - 0.075, y - 0.03, z + 0.03, z + 0.22, CHALK, r=0.012, skip="+y", kind=GLAZE)
    return Mesh(g, pivot=(0, y, z + 0.27), rays=12)


def flag():
    g = Geo("flag", 62)
    x, y, z = 0.0, FRONT + 0.01, UP + 3.2
    g.tube([(x, y, z - 0.1), (x, y, z + 0.85)], 0.02, r.PALEWOOD, n=7, kind=WOOD)
    with g.at(x, y, z + 0.88):
        g.blob(0.04, SUNNY, rings=5, n=9, rough=0, kind=METAL)
    for back in (0, 1):
        for v0, c in ((0.0, SEA), (0.5, CHALK)):
            g.grid(lambda u, v: (x + 0.02 + 0.72 * u, y + 0.05 * math.sin(u * 5.5) * u + 0.012 * back, z + 0.82 - 0.42 * (v0 + v / 2) - 0.05 * u), 10, 2, c, flip=not back, axis=(0, 1, 0))
    return Mesh(g, pivot=(x, y, z), rays=0)


def tower_bell():
    g = Geo("tower-bell", 63)
    x, y, z = 0.0, FRONT + 0.01, UP + 1.5 + 0.09 + 1.0
    with g.at(x, y, z):
        g.tube([(-0.26, 0, 0), (0.26, 0, 0)], 0.022, r.DARKWOOD, n=7, kind=WOOD)
        g.lathe([(0.03, -0.38), (0.05, -0.36), (0.0, -0.3)], IRON, n=8, caps=False, kind=METAL)
        g.lathe([(0.19, -0.36), (0.185, -0.33), (0.135, -0.24), (0.115, -0.14), (0.08, -0.06), (0.03, -0.03), (0.03, 0.01), (0, 0.02)], mix(SUNNY, TIMBER, 0.15), n=20, caps=False, kind=METAL)
    return Mesh(g, pivot=(x, y, z), rays=12)


def parcel():
    """One parcel has had enough of waiting."""
    g = Geo("parcel-walker", 64)
    x, y, z = 1.55, -0.02, FLOOR
    with g.at(x, y, z, rz=0.45):
        g.box(-0.2, 0.2, -0.15, 0.15, 0.1, 0.38, "#C99A66", r=0.02)
        g.box(-0.022, 0.022, -0.156, 0.156, 0.095, 0.386, CORAL, r=0.006)
        g.box(-0.206, 0.206, -0.022, 0.022, 0.095, 0.386, CORAL, r=0.006)
        for s in (-1, 1):
            for k in range(3):
                a = -0.1 + 0.1 * k
                g.tube([(s * 0.18, a, 0.14), (s * 0.27, a * 1.2, 0.18), (s * 0.31, a * 1.4, 0.0)], [0.018, 0.017, 0.006], CORAL, n=6, kind=GLAZE)
            g.tube([(s * 0.07, -0.05, 0.37), (s * 0.08, -0.07, 0.47)], [0.018, 0.015], CORAL, n=7, kind=GLAZE)
            with g.at(s * 0.085, -0.08, 0.5):
                g.blob(0.045, "#FFFDF7", rings=8, n=13, rough=0, kind=GLAZE)
                with g.at(0, -0.03, 0.002):
                    g.blob((0.025, 0.019, 0.029), NAVY, rings=6, n=10, rough=0, kind=GLAZE)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=12)


def pendant(name, x, y, color, cord=0.42):
    g = Geo(name, 65)
    with g.at(x, y, CEIL):
        r.lamp_shade(g, 0.18, color, cord=cord)
    return Mesh(g, pivot=(x, y, CEIL), rays=12)


def lantern(name, x):
    """Iron lanterns on the outer columns."""
    g = Geo(name, 66)
    y, z = FRONT - 0.42, FLOOR + 1.95 + RAISE
    with g.at(x, y, z):
        g.tube([(0, 0.24, 0.05), (0, 0.1, 0.24), (0, 0, 0.2)], 0.014, IRON, n=6, kind=METAL)
        g.lathe([(0.055, -0.16), (0.09, 0.08)], mix(SUNNY, CHALK, 0.6), n=6, caps=False, kind=GLASS, glow=1.0)
        for k in range(6):
            t = 2 * math.pi * k / 6
            g.tube([(0.057 * math.cos(t), 0.057 * math.sin(t), -0.165), (0.094 * math.cos(t), 0.094 * math.sin(t), 0.085)], 0.008, IRON, n=4, caps=False, kind=METAL)
        g.lathe([(0.115, 0.08), (0.11, 0.1), (0.05, 0.16), (0.02, 0.18), (0.02, 0.21), (0, 0.215)], IRON, n=12, caps=False, kind=METAL)
        g.lathe([(0, -0.19), (0.05, -0.18), (0.06, -0.16)], IRON, n=10, caps=False, kind=METAL)
    return Mesh(g, pivot=(x, y + 0.2, z + 0.2), rays=12)


def bunting():
    g = Geo("bunting", 68)
    a, b = np.array([-3.12, FRONT - 0.5, UP - 0.08]), np.array([3.12, FRONT - 0.5, UP - 0.08])
    n = 21
    at = lambda t: a + (b - a) * t - np.array([0, 0, 0.17 * abs(math.sin(t * math.pi * 3))])
    g.tube([tuple(at(t)) for t in np.linspace(0, 1, 37)], 0.008, ROPE, n=4, caps=False)
    for i in range(n):
        t = (i + 0.2) / n
        p, q = at(t), at(t + 0.03)
        m = (p + q) / 2
        tip = m + (0, -0.02, -0.2)
        c = g.tint((CORAL, SUNNY, SEA, CHALK, BLUE)[i % 5], 0.04)
        for look, k in ((-1, 0.0), (1, 0.01)):
            g.add([tuple(p + (0, k, 0)), tuple(q + (0, k, 0)), tuple(tip + (0, k, 0))], [[0, 1, 2]], c if look < 0 else c * 0.8, axis=(0, 1, 0), face=(0, look, 0))
    return Mesh(g, pivot=(0, FRONT - 0.5, UP), rays=0)


def parts():
    out = [hanging_sign("sign-clinic", BAYS[0][0], SEA, cross), hanging_sign("sign-post", BAYS[2][0], CORAL, envelope), board(), flag(), tower_bell(), parcel(),
           pendant("lamp-clinic", BAYS[0][0], 1.6, SEA), pendant("lamp-office", 0.0, 2.2, SUNNY, 0.3), pendant("lamp-post", BAYS[2][0], 1.6, CORAL), lantern("lamp-left", -1.12), lantern("lamp-right", 1.12), r.bell(0.62, 0.72, LEDGE), bunting()]
    return [(m.name, m, None) for m in out]


SPOTS = {
    "spot-a": Spot((0.0, ROW + 0.72, FLOOR), 0.0), "spot-b": Spot((-0.62, ROW + 0.82, FLOOR), 0.12),
    **slots(0.0, ROW, TOP), "tray": Spot((0.0, 0.76, LEDGE)),
    "find-1": Spot((-2.0, 2.1, FLOOR + 0.64)), "find-2": Spot((-1.75, 2.88, FLOOR + 1.35)), "find-3": Spot((-2.25, 1.0, FLOOR)), "find-4": Spot((1.62, 1.9, FLOOR + 0.6)),
    "find-5": Spot((2.14, 1.2, FLOOR)), "find-6": Spot((0.45, -0.95, 0.0)), "find-7": Spot((-0.55, -1.7, 0.0)), "find-8": Spot((0.3, 0.1, FLOOR)),
    "find-9": Spot((1.55, -0.85, 0.0)), "find-10": Spot((-1.75, -1.0, 0.0)),
}
SHOTS = {
    "wide": (((0.0, 3.05, -0.7), 11.9, 0.04, 0.10), ((0.0, 2.9, -0.7), 12.6, 0.04, 0.10)),
    "talk": (((0.04, 1.08, -1.6), 3.8, 0.0, 0.10), ((0.5, 1.45, -1.6), 4.4, 0.05, 0.10)),
    "table": (((0.0, 1.02, -1.15), 4.7, 0.0, 0.42), ((0.0, 1.2, -1.25), 4.3, 0.0, 0.4)),
}
LAMPS = [((BAYS[0][0], 1.6, CEIL - 0.6), 0.45), ((0.0, 2.2, CEIL - 0.48), 0.45), ((BAYS[2][0], 1.6, CEIL - 0.6), 0.45), ((-1.12, FRONT - 0.5, FLOOR + 1.9 + RAISE), 0.4), ((1.12, FRONT - 0.5, FLOOR + 1.9 + RAISE), 0.4),
         ((-2.35, 0.0, UP + 0.75), 0.15), ((2.35, 0.0, UP + 0.75), 0.15), ((0.0, 0.0, UP + 0.8), 0.2), ((-5.2, 1.2, 1.3), 0.25), ((5.3, 1.0, 1.3), 0.25)]
FILL = [((0.0, -1.6, 2.2), (0.0, 3.0, 1.5), 3.2, 1.6)] + [((x, 1.7, CEIL - 0.06), (x, 1.8, 0), 1.6, k) for (x, _), k in zip(BAYS, (1.8, 1.8, 3.0))]

if __name__ == "__main__":
    run(Place("townhall", ZONES, [square, arcade, upper, clinic, office, post, green, sides], parts, SPOTS, SHOTS, LAMPS, ("marta", "you"), fill=FILL))
