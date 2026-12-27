# SPDX-License-Identifier: Apache-2.0
"""The island: a beach made ready for the festival, sheep where they should be and where not, the lighthouse with its
lamp room open to the viewer, and the mountain behind.

    blender -b --factory-startup -P tools/models/island.py -- [out=DIR] [samples=N] [size=N] [view=NAME,...]
"""
import math
import os
import sys
from contextlib import nullcontext

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import harbour_parts as hp  # noqa: E402
import kit  # noqa: E402
from kit import BLUE, CHALK, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, Geo, Mesh, Spot, lin, mix  # noqa: E402
from place import Place, run, slots  # noqa: E402
from stalls import *  # noqa: E402,F403
from town import IRON, PANE, ROOFS, ROPE, STONE, STONE_DARK, crate, door, eaves_house, flowers, pot, smooth, window  # noqa: E402

ZONES = ["beach", "stage", "meadow", "lighthouse", "lamp-room", "hut", "mountain", "far"]
TABLE = (-0.5, -1.0)
TOWER = (1.6, 4.7)
PEAK = (-2.3, 13.0)
ROOM = 3.55


def land(x, y):
    """Height of the island: beach all round, a meadow that rises, the mountain."""
    r = math.hypot((x + 0.3) / 7.4, (y - 7.0) / 10.6)
    r += 0.03 * math.sin(3.1 * math.atan2(y - 7, x) + 1)
    z = -0.7 + 1.16 * (1 - smooth(0.88, 1.12, r))
    z += (1.25 * smooth(1.0, 6.0, y) + 0.35 * smooth(6, 9, y)) * (1 - smooth(0.62, 0.98, r))
    # The rock below the lighthouse.
    d = math.hypot(x - TOWER[0], (y - TOWER[1]) * 0.9)
    z += 0.45 * (1 - smooth(0.8, 1.7, d))
    d, t = math.hypot(x - PEAK[0], (y - PEAK[1]) * 1.05), math.atan2(y - PEAK[1], x - PEAK[0])
    k = max(0.0, 1 - d / 5.6)
    ridge = 1 + 0.13 * math.sin(5 * t + 0.7) * smooth(0.2, 1.6, d) + 0.07 * math.sin(11 * t + d * 1.5) * smooth(0.5, 2.0, d)
    z += 7.2 * (0.25 * k + 0.75 * k ** 1.9) * ridge
    lump = 0.07 * kit.noise([(x, y, 0)], 0.7, 9)[0] * smooth(1.2, 3, y)
    return z + lump


def ground_paint(x, y, z):
    sand, wet = lin("#EFD6A2"), mix("#C9A772", SAND, 0.2)
    grass, dry = mix(LEAF, SEA, 0.08), mix(LEAF, SAND, 0.4)
    rock, snow = mix("#A8998C", PLUM, 0.12), lin(CHALK)
    n = kit.noise([(x, y, 3)], 0.8, 2)[0]
    c = mix(wet, sand, smooth(0.02, 0.2, z))
    c = mix(c, mix(grass, dry, 0.5 + 0.5 * n), smooth(0.6, 0.85, z + 0.12 * n))
    c = mix(c, rock, smooth(3.2, 4.6, z + 0.5 * n))
    return mix(c, snow, smooth(6.5, 7.0, z + 0.45 * n))


def steep(x, y):
    """How much of the mountain is at a point, from 0 to 1."""
    return max(0.0, 1 - math.hypot(x - PEAK[0], (y - PEAK[1]) * 1.05) / 5.6)


def island(g):
    xs = np.array([-9, -8, -7.2, -6.4, -5.6, -4.8, -4.1, -3.5, -2.9, -2.4, -1.9, -1.4, -0.9, -0.4, 0.1, 0.6, 1.1, 1.6, 2.1, 2.7, 3.3, 4, 4.8, 5.6, 6.4, 7.2, 8, 8.8])
    ys = np.array([-5, -4.4, -3.9, -3.5, -3.1, -2.7, -2.2, -1.5, -0.7, 0, 0.6, 1.2, 1.8, 2.5, 3.2, 3.9, 4.6, 5.4, 6.2, 7, 7.8, 8.6, 9.6, 10.8, 12.2, 14, 16, 18])
    for zone, lo, hi in ((0, 0, 11), (2, 11, 27)):
        g.zone = zone
        g.piece = "beach" if zone == 0 else "meadow"
        first = len(g.f)
        g.dense = 0.9
        g.grid(lambda u, v: (u, v, land(u, v) - 0.6 * smooth(0.02, 0.2, steep(u, v)) - 3 * smooth(0.2, 0.6, steep(u, v))), xs, ys[lo:hi + 1], ground_paint, relief="sand")
        for i in range(first, len(g.f)):
            z = float(np.mean([g.v[-1][j - (g.n - len(g.v[-1]))][2] for j in g.f[i]]))
            g.relief[i] = kit.RELIEF.index("sand" if z < 0.75 else "clay")
    # The mountain in rings, so that its ridges stay round; nobody ever sees its back.
    g.zone = 6
    g.piece = "mountain"
    g.dense = 0.75
    turn = np.linspace(-1.12, 0.12, 37) * math.pi
    reach = [0.0, 0.18, 0.42, 0.7, 1.0, 1.35, 1.75, 2.2, 2.7, 3.2, 3.8, 4.4, 5.0, 5.7]
    v = [(PEAK[0] + r * math.cos(t), PEAK[1] + r * math.sin(t) / 1.05) for r in reach for t in turn]
    v = [(x, y, land(x, y) + (0.02 if steep(x, y) > 0.03 else -0.05)) for x, y in v]
    m = len(turn)
    first = len(g.f)
    with g.welded():
        g.add(v, [[i * m + k, (i + 1) * m + k, (i + 1) * m + k + 1, i * m + k + 1] for i in range(len(reach) - 1) for k in range(m - 1)], np.array([ground_paint(*p) for p in v]), relief="clay", axis=(0, -1, 0.6), face=(0, 0, 1))
    for i in range(first, len(g.f)):
        if v[g.f[i][0] - (g.n - len(v))][2] > 3.4:
            g.relief[i] = kit.RELIEF.index("rock")
    g.dense = 1.0


def stage(g):
    """Planks on the sand with posts for the lanterns, and the table."""
    g.zone = 1
    r = g.rng
    x0, x1, y0, y1 = -2.1, 2.05, -2.05, 0.55
    n = 21
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        g.box(a + 0.006, b - 0.006, y0 + r.uniform(-0.05, 0.05), y1 + r.uniform(-0.05, 0.05), FLOOR - 0.06, FLOOR + r.uniform(-0.004, 0.004), g.tint(mix(TIMBER, SAND, r.uniform(0.25, 0.45)), 0.06), r=0.014, skip="-z", kind=WOOD, relief="woody")
    g.box(x0, x1, y0 + 0.05, y0 + 0.13, FLOOR - 0.3, FLOOR - 0.06, mix(TIMBER, "#6B4630", 0.4), r=0.02, kind=WOOD, relief="woodx")
    for i in range(6):
        x = x0 + 0.15 + (x1 - x0 - 0.3) * i / 5
        g.tube([(x, y0 + 0.1, -0.3), (x, y0 + 0.1, FLOOR - 0.05)], 0.06, mix(TIMBER, "#6B4630", 0.4), n=8, caps=False, kind=WOOD, relief="woodz")
    g.piece = "poles"
    for x, y, tall in POLES:
        g.tube([(x, y, FLOOR - 0.3), (x, y, FLOOR + tall - 0.05), (x, y, FLOOR + tall)], [0.05, 0.04, 0.03], g.tint(mix(TIMBER, SAND, 0.15), 0.05), n=8, kind=WOOD, relief="woodz")
        with g.at(x, y, FLOOR + tall + 0.02):
            g.blob(0.06, SUNNY, rings=5, n=9, rough=0, kind=GLAZE)
        for i in range(3):
            z = FLOOR + 0.35 + 0.5 * i
            if z > FLOOR + tall - 0.2:
                break
            with g.at(x, y, z):
                g.lathe([(0.053, 0), (0.051, 0.14)], (CORAL, CHALK, SEA)[i], n=8, caps=False, kind=WOOD)
    # Steps down to the sand.
    g.piece = "stage"
    g.box(-0.35, 0.75, y0 - 0.32, y0 - 0.02, FLOOR - 0.24, FLOOR - 0.17, g.tint(mix(TIMBER, SAND, 0.35), 0.05), r=0.016, kind=WOOD, relief="woodx")
    g.piece = "table"
    with g.at(*TABLE, FLOOR):
        table(g, cloth=(SEA, CHALK), color=mix(TIMBER, SAND, 0.42))


POLES = ((-1.95, 0.4, 2.3), (1.9, 0.4, 2.3), (-1.95, -1.9, 0.62), (1.9, -1.9, 0.62))


def path(g):
    """Flat stones from the stage up to the lighthouse."""
    g.zone = 2
    r = g.rng
    for i in range(15):
        t = i / 14
        x = 0.35 + 1.1 * t + 0.55 * math.sin(t * 5.5)
        y = 0.95 + 2.65 * t
        w = r.uniform(0.17, 0.25)
        with g.at(x, y, land(x, y) + 0.0, rz=r.uniform(0, 3)):
            g.blob((w, w * 0.75, 0.05), g.tint(STONE, 0.05), rings=3, n=9, rough=0.12, seed=i, flat=-0.2)
    # A wall of loose stones that keeps no sheep in.
    g.piece = "stone-wall"
    for i in range(17):
        x, y = -4.6 + 0.3 * i * 0.95, 3.35 + 0.45 * math.sin(i * 0.33)
        if i in (9, 10, 11):
            continue
        for k in range(2):
            with g.at(x + 0.13 * k, y, land(x, y) + 0.08 + 0.17 * k, rz=r.uniform(-0.3, 0.3)):
                g.box(-0.17, 0.17, -0.1, 0.1, -0.1, 0.09, g.tint(STONE, 0.08), r=0.05, skip="-z", relief="rock")
    g.piece = "bushes"
    for x, y, s in ((-1.3, 2.4, 0.26), (3.0, 2.7, 0.34), (-3.4, 2.2, 0.3), (0.35, 4.9, 0.34), (-0.6, 6.2, 0.4), (3.2, 5.6, 0.4), (-4.3, 5.6, 0.45), (4.6, 3.8, 0.4)):
        shrub(g, x, y, land(x, y), s, rings=4, n=9)
    g.piece = "flowers"
    for x, y in ((-0.75, 1.7), (-1.9, 1.75), (2.6, 1.9), (-0.1, 3.9), (-2.6, 2.75), (1.2, 2.3), (3.6, 3.4)):
        with g.at(x, y, land(x, y)):
            for i in range(5):
                t = i * 1.26 + x
                a, b = 0.09 * math.cos(t), 0.09 * math.sin(t)
                g.tube([(a * 0.4, b * 0.4, 0), (a, b, 0.16)], [0.012, 0.007], LEAF, n=4, caps=False)
                with g.at(a, b, 0.17):
                    g.blob(0.034, g.tint((CORAL, SUNNY, CHALK, "#C987B8")[(i + int(x * 3)) % 4], 0.05), rings=3, n=6, rough=0, relief="smooth")


def boat_ashore(g):
    """A small boat pulled up on the sand, with somebody in it who should be on the meadow."""
    g.zone = 0
    g.piece = "beach"
    for i, (x, y, s) in enumerate(((-2.6, -1.8, 0.2), (-2.9, -1.4, 0.12), (3.0, -2.2, 0.24), (3.35, -1.9, 0.15), (-3.6, -0.4, 0.3))):
        with g.at(x, y, land(x, y) - 0.02):
            g.blob((s, s * 0.8, s * 0.6), g.tint(STONE, 0.07), rings=4, n=9, rough=0.25, seed=i, flat=-0.2, relief="rock")
    # Driftwood round a fire that waits for the evening.
    g.piece = "campfire"
    with g.at(2.9, 0.2, land(2.9, 0.2)):
        for i in range(6):
            t = math.pi * i / 6
            c, s = math.cos(t), math.sin(t)
            g.tube([(-0.26 * c, -0.26 * s, 0.03), (0.03 * c, 0.03 * s, 0.3)], [0.035, 0.025], g.tint(mix(TIMBER, SAND, 0.3), 0.1), n=6, kind=WOOD)
            g.tube([(0.26 * c, 0.26 * s, 0.03), (-0.03 * c, -0.03 * s, 0.3)], [0.035, 0.025], g.tint(mix(TIMBER, SAND, 0.3), 0.1), n=6, kind=WOOD)


def shore_life(g):
    """What lies about on the beach, and two tents of striped cloth on the left."""
    g.zone = 0
    r = g.rng
    g.piece = "towels"
    on = lambda x, y: land(x, y)
    for x, y, s, c in ((-0.6, -2.75, 0.8, CORAL), (2.0, -2.75, 0.6, "#F6B04A")):
        with g.at(x, y, on(x, y) + 0.012, rz=x, s=s):
            for i in range(5):
                t = 2 * math.pi * i / 5
                g.tube([(0, 0, 0.012), (0.07 * math.cos(t), 0.07 * math.sin(t), 0.014), (0.13 * math.cos(t + 0.12), 0.13 * math.sin(t + 0.12), 0.004)], [0.034, 0.026, 0.008], c, n=6)
    # Two rows of small feet that come from the water.
    g.piece = "beach"
    for i in range(7):
        x, y = -1.55 + 0.05 * math.sin(i) + (0.06 if i % 2 else -0.06), -3.0 + 0.16 * i
        with g.at(x, y, on(x, y) + 0.002, rz=0.1, s=(1, 1, 0.25)):
            g.blob((0.032, 0.055, 0.02), lin("#D5B57C"), rings=2, n=7, rough=0)
    # A castle with a paper flag.
    g.piece = "sand-castle"
    x, y = -3.1, -0.7
    with g.at(x, y, on(x, y) - 0.02):
        for dx, dy, w, tall in ((0, 0, 0.15, 0.36), (-0.24, -0.05, 0.1, 0.23), (0.24, -0.03, 0.1, 0.22), (0.02, -0.24, 0.095, 0.18)):
            with g.at(dx, dy, 0):
                g.lathe([(w * 1.2, 0), (w, tall * 0.8), (w * 0.98, tall * 0.82), (w * 1.05, tall * 0.84), (w * 1.02, tall), (0, tall * 0.98)], g.tint("#EBD09B", 0.04), n=12, caps=False, relief="sand")
        g.tube([(0, 0, 0.34), (0, 0, 0.56)], 0.008, TIMBER, n=5)
        for look in (-1, 1):
            g.add([(0, 0.004 * look, 0.55), (0.14, 0.004 * look, 0.5), (0, 0.004 * look, 0.44)], [[0, 1, 2]], CORAL, face=(0, look, 0))
    g.piece = "tents"
    for x, y, c, turn in ((-4.6, 0.1, CORAL, 0.3), (-6.0, 0.9, BLUE, 0.4)):
        with g.at(x, y, on(x, y) - 0.03, rz=turn):
            w, tall, peak = 0.62, 1.15, 1.75
            for side in range(4):
                with g.at(rz=side * math.pi / 2):
                    n = 5
                    for i in range(n):
                        a, b = -w + 2 * w * i / n, -w + 2 * w * (i + 1) / n
                        c_ = g.tint(c if i % 2 == 0 else CHALK, 0.03)
                        k = lambda q: q * 0.06 / w
                        g.add([(a, -w, tall), (b, -w, tall), (k(b), -0.06, peak), (k(a), -0.06, peak)], [[0, 1, 2, 3]], c_, face=(0, -1, 0.5))
                        g.add([(a, -w - 0.01, tall + 0.01), (b, -w - 0.01, tall + 0.01), (b, -w - 0.015, tall - 0.12), ((a + b) / 2, -w - 0.015, tall - 0.17), (a, -w - 0.015, tall - 0.12)], [[0, 1, 2, 4], [4, 2, 3]], c_, face=(0, -1, 0))
                        if side:
                            g.add([(a, -w, 0), (b, -w, 0), (b, -w, tall), (a, -w, tall)], [[0, 1, 2, 3]], c_, face=(0, -1, 0))
                            g.add([(a, -w + 0.012, 0), (b, -w + 0.012, 0), (b, -w + 0.012, tall), (a, -w + 0.012, tall)], [[0, 1, 2, 3]], c_ * 0.85, face=(0, 1, 0))
            for sx in (-1, 1):
                g.tube([(sx * w, -w, 0), (sx * w, -w, tall)], 0.025, TIMBER, n=6, caps=False, kind=WOOD)
            with g.at(0, 0, peak + 0.03):
                g.blob(0.05, SUNNY, rings=4, n=8, rough=0, kind=GLAZE)
    # Bushes with blue flower heads along the wall, and pines bent by the wind.
    g.zone = 2
    g.piece = "bushes"
    for x, y, s in ((-3.9, 3.0, 0.32), (-1.75, 3.45, 0.26), (0.75, 3.2, 0.24), (2.75, 3.4, 0.3), (3.7, 4.6, 0.36), (-3.5, 5.2, 0.34)):
        z = on(x, y)
        shrub(g, x, y, z, s, mix(LEAF, DEEP, 0.2), rings=4, n=9)
        for i in range(9):
            t, p = r.uniform(math.pi * 0.95, math.pi * 2.05), r.uniform(0.1, 1.2)
            with g.at(x + s * 0.98 * math.cos(p) * math.cos(t), y + s * 0.84 * math.cos(p) * math.sin(t), z + s * 0.25 + s * 0.74 * math.sin(p)):
                g.blob(s * 0.23, g.tint(r.choice(("#5F7FD8", "#7C93E6", "#8C78CC")), 0.05), rings=3, n=7, rough=0.12, relief="leaf")
    g.piece = "pines"
    for x, y, tall, lean in ((-4.4, 4.4, 1.7, 0.32), (6.0, 5.2, 1.6, -0.28), (-5.4, 6.4, 1.9, 0.3), (5.0, 8.8, 1.9, -0.2)):
        pine(g, x, y, on(x, y), tall, lean, 0.9)


def lighthouse(g):
    g.zone = 3
    x, y = TOWER
    base = land(x, y)
    coral, chalk_ = lin(CORAL), lin(CHALK)
    with g.at(x, y, 0):
        for dx, dy, sx, sz, k in ((-0.7, -0.75, 0.55, 0.4, 1), (0.75, -0.65, 0.6, 0.42, 2), (0.05, -1.05, 0.45, 0.28, 3), (1.1, 0.2, 0.6, 0.45, 4), (-1.05, 0.1, 0.55, 0.4, 5)):
            with g.at(dx, dy, base - 0.32):
                g.blob((sx, sx * 0.8, sz), g.tint("#B9A691", 0.06), rings=5, n=11, rough=0.35, seed=k, flat=-0.3, relief="rock")
        g.lathe([(0.8, base - 0.1), (0.78, base + 0.07), (0.7, base + 0.1)], STONE, n=24, caps=False)
        k = lambda t: 0.68 - 0.17 * t
        tall = ROOM - base
        rows = [0, 0.26, 0.5, 0.76, 1.0]
        g.lathe([(k(t), base + tall * t) for t in rows], [chalk_, coral, chalk_, coral], n=26, caps=False, relief="plaster")
        t = -1.62
        with g.at(0.68 * math.cos(t), 0.68 * math.sin(t), base + 0.05, rz=t + math.pi / 2):
            door(g, 0, 0.36, 0.74, SEA, glass=False)
        for t, z in ((-1.2, base + tall * 0.42), (-1.85, base + tall * 0.68)):
            rr = k((z - base) / tall)
            with g.at(rr * math.cos(t) * 0.985, rr * math.sin(t) * 0.985, z, rz=t + math.pi / 2):
                window(g, 0, 0, 0.17, 0.26, arch=0.085, bars=False)


def lamp_room(g):
    """Large, open in front: the lens stands inside, with a stool, a book and a hook for the keeper's coat."""
    g.zone = 4
    x, y = TOWER
    cream, brass = mix(CHALK, SAND, 0.2), lin("#E0A53C")
    R = 0.92
    with g.at(x, y, ROOM):
        g.lathe([(0.51, -0.05), (0.98, 0.16), (1.2, 0.2), (1.22, 0.3), (1.18, 0.33)], CHALK, n=30, caps=False)
        g.lathe([(1.18, 0.33), (0, 0.332)], mix(TIMBER, SAND, 0.45), n=30, caps=False, kind=WOOD, relief="woody")
        for i in range(20):
            t = 2 * math.pi * i / 20
            g.tube([(1.13 * math.cos(t), 1.13 * math.sin(t), 0.32), (1.13 * math.cos(t), 1.13 * math.sin(t), 0.66)], 0.013, IRON, n=4, caps=False, kind=METAL)
        for z, rr in ((0.66, 0.022), (0.5, 0.012)):
            g.tube([(1.13 * math.cos(t), 1.13 * math.sin(t), z) for t in np.linspace(0, 2 * math.pi, 31)[:-1]], rr, IRON, n=5, closed=True, kind=METAL)
        # The back half has a wall below and glass above; the front is open.
        back = np.linspace(-0.12 * math.pi, 1.12 * math.pi, 15)
        for a, b, c, kind, glow in ((0.33, 0.72, mix(SEA, CHALK, 0.15), WOOD, 0.0), (0.72, 1.62, mix("#9CD3DC", CHALK, 0.25), GLASS, 0.25)):
            v = [(R * math.cos(t), R * math.sin(t), z) for z in (a, b) for t in back]
            f = [[i, i + 1, 15 + i + 1, 15 + i] for i in range(14)]
            g.add(v, [q[::-1] for q in f], c, kind=kind, glow=glow, relief="woodz" if kind == WOOD else "smooth", axis=(0, 1, 0))
            g.add([(p * 1.03, q * 1.03, s) for p, q, s in v], f, c, kind=kind, glow=glow, relief="woodz" if kind == WOOD else "smooth", axis=(0, 1, 0))
        for t in list(back[::2]) + [-0.36 * math.pi, 1.36 * math.pi]:
            g.tube([(R * math.cos(t), R * math.sin(t), 0.33), (R * math.cos(t), R * math.sin(t), 1.66)], 0.028, CHALK, n=6, caps=False, kind=WOOD)
        for z in (0.73, 1.2):
            g.tube([(R * math.cos(t), R * math.sin(t), z) for t in back], 0.02, CHALK, n=5, caps=False, kind=WOOD)
        g.lathe([(1.12, 1.6), (1.14, 1.68), (1.0, 1.75), (0.62, 2.0), (0.32, 2.18), (0.2, 2.22), (0.2, 2.32), (0.23, 2.34), (0.12, 2.42), (0, 2.45)], CORAL, n=26, caps=False, kind=GLAZE)
        g.lathe([(0, 1.62), (1.12, 1.6)], mix(CHALK, SUNNY, 0.25), n=26, caps=False)
        g.tube([(0, 0, 2.4), (0, 0, 2.85)], [0.018, 0.01], IRON, n=5, kind=METAL)
        # What the lens turns on.
        g.lathe([(0.3, 0.33), (0.29, 0.39), (0.14, 0.44), (0.12, 0.6), (0.27, 0.66), (0.28, 0.7), (0, 0.71)], brass, n=18, caps=False, kind=METAL)
        with g.at(-0.42, 0.42, 0.33):
            g.lathe([(0.12, 0.24), (0.13, 0.28), (0, 0.29)], CORAL, n=12, caps=False, kind=WOOD)
            for t in (0.5, 2.6, 4.7):
                g.tube([(0.11 * math.cos(t), 0.11 * math.sin(t), 0), (0.07 * math.cos(t), 0.07 * math.sin(t), 0.25)], 0.014, TIMBER, n=5, caps=False, kind=WOOD)
            g.box(-0.08, 0.07, -0.06, 0.06, 0.29, 0.325, BLUE, r=0.008)
        with g.at(0.62, -0.2, 0.33):
            g.lathe([(0.06, 0), (0.075, 0.12), (0.06, 0.13), (0, 0.13)], SEA, n=10, caps=False, kind=GLAZE)
            g.tube([(0.02, 0, 0.1), (0.03, 0, 0.34)], 0.01, TIMBER, n=5, kind=WOOD)
            with g.at(0.03, 0, 0.38):
                g.blob((0.05, 0.05, 0.06), SUNNY, rings=4, n=8, rough=0.3)


def hut(g):
    """The shepherd's: thick white walls, a blue band, a grass roof that a sheep has found."""
    g.zone = 5
    x, y = -2.35, 4.75
    z = land(x, y)
    with g.at(x, y, z - 0.05, rz=0.22):
        g.block(-0.75, 0.75, 0, 1.1, -0.3, 0.95, CHALK, r=0.08, div=(3, 1, 2), skip="-z+z", relief="plaster", taper=0.04)
        for a, b in ((-0.77, -0.03), (0.51, 0.77)):
            g.box(a, b, -0.03, 0.05, -0.2, 0.2, BLUE, r=0.03, skip="+y-z")
        for s in (-1, 1):
            cut(g, [(-0.78, 0.86), (0.78, 0.86)] + [(-0.86 * math.cos(math.pi * u), 0.84 + 0.62 * math.sin(math.pi * u) ** 0.8) for u in np.linspace(0.96, 0.04, 13)], CHALK, -0.02, 0.04, r=0.015, relief="plaster") if s < 0 else None
        thatch = mix(LEAF, SAND, 0.3)

        def roof(u, v):
            a = math.pi * u
            return -0.92 * math.cos(a), -0.14 + 1.35 * v, 0.84 + 0.66 * math.sin(a) ** 0.8
        g.grid(roof, 12, 3, thatch, relief="leaf", face=(0, 0, 1))
        g.tube([(*roof(u, 0)[:1], -0.14, roof(u, 0)[2] - 0.03) for u in np.linspace(0, 1, 13)], 0.06, mix(LEAF, DEEP, 0.2), n=7, relief="leaf")
        door(g, 0.24, 0.38, 0.8, CORAL, glass=False)
        window(g, -0.36, 0.38, 0.24, 0.26, shut=BLUE)


def far(g):
    """The town across the water, no larger than a finger nail."""
    g.zone = 7
    r = g.rng
    g.dense = 0.3
    x0, y0 = 11.5, 34
    with g.at(x0, y0, 0):
        g.blob((7.0, 2.2, 1.5), mix(LEAF, SAND, 0.35), rings=4, n=16, rough=0.2, seed=3, flat=0.0, relief="sand")
        for i in range(9):
            x = -4.6 + 1.05 * i
            z = 0.55 + 0.5 * math.sin(math.pi * (x + 5) / 10)
            w, tall = r.uniform(0.7, 0.95), r.uniform(0.7, 1.1)
            y = -1.9 + 0.5 * (i % 2)
            c = (mix("#EFA58E", CORAL, 0.2), mix("#F6D48A", SUNNY, 0.3), lin(CHALK), mix("#8FB7DC", BLUE, 0.2), mix("#9CCFC4", SEA, 0.12))[i % 5]
            g.box(x - w / 2, x + w / 2, y, y + 0.8, 0, z + tall, c, r=0.03, skip="-z+z")
            g.add([(x - w / 2 - 0.08, y - 0.08, z + tall), (x + w / 2 + 0.08, y - 0.08, z + tall), (x + w / 2, y + 0.4, z + tall + 0.45), (x - w / 2, y + 0.4, z + tall + 0.45)], [[0, 1, 2, 3]], ROOFS[i % 4], face=(0, -1, 1))
            for k in (-0.2, 0.2):
                zz = z + tall * 0.55
                g.add([(x + k - 0.08, y - 0.02, zz), (x + k + 0.08, y - 0.02, zz), (x + k + 0.08, y - 0.02, zz + 0.2), (x + k - 0.08, y - 0.02, zz + 0.2)], [[0, 1, 2, 3]], PANE, kind=GLASS, glow=1.0, face=(0, -1, 0))
        with g.at(-6.6, -0.5, 0):
            for k in range(4):
                a, b = k / 4, (k + 1) / 4
                g.lathe([(0.42 - 0.14 * a, 0.3 + 2.6 * a), (0.42 - 0.14 * b, 0.3 + 2.6 * b)], (CHALK, CORAL)[k % 2], n=10, caps=False)
            g.lathe([(0.36, 2.9), (0.2, 3.0), (0.2, 3.3), (0.32, 3.32), (0, 3.7)], CORAL, n=10, caps=False, glow=0.4)
    g.dense = 1.0


# ---- what moves or comes back ------------------------------------------------------------------

def sheep(i, x, y, z, turn, size=1.0, wool="#FBF4E6", grazes=False):
    """Round wool, a dark calm face, short legs; the origin between its feet, the head at -Y."""
    g = Geo(f"sheep-{i}", 70 + i)
    dark = mix(NAVY, PLUM, 0.35)
    with g.at(x, y, z, rz=turn, s=size):
        for sx in (-0.1, 0.1):
            for sy in (-0.13, 0.15):
                g.tube([(sx, sy, 0.0), (sx, sy, 0.2)], [0.032, 0.036], dark, n=6, caps=False)
        with g.at(0, 0.02, 0.33):
            g.blob((0.21, 0.29, 0.2), g.tint(wool, 0.02), rings=6, n=11, rough=0.16, seed=i, relief="leaf")
        # The head, up or down in the grass. One of those that graze looks up in the game, turning in its neck.
        old = g.m
        with g.lifted("grazer", 0, -0.19, 0.33, whole=True) if i == 5 else nullcontext():
            if grazes:
                g.m = g.m @ kit.Matrix.Translation((0, -0.19, 0.33)) @ kit.Euler((0.95, 0, 0)).to_matrix().to_4x4() @ kit.Matrix.Translation((0, 0.17, -0.4))
            with g.at(0, -0.31, 0.44, rx=0.35):
                g.blob((0.085, 0.12, 0.095), dark, rings=5, n=9, rough=0.03, relief="smooth")
            with g.at(0, -0.25, 0.53):
                g.blob((0.1, 0.09, 0.065), g.tint(wool, 0.02), rings=4, n=8, rough=0.2, seed=i + 3)
            for s in (-1, 1):
                g.tube([(s * 0.07, -0.26, 0.47), (s * 0.13, -0.26, 0.46), (s * 0.18, -0.265, 0.42)], [0.018, 0.03, 0.01], dark, n=6)
                with g.at(s * 0.05, -0.385, 0.475):
                    g.blob(0.024, CHALK, rings=4, n=7, rough=0, kind=GLAZE)
                    with g.at(0, -0.016, 0):
                        g.blob(0.012, NAVY, rings=3, n=6, rough=0, kind=GLAZE)
        g.m = old
        with g.at(0, 0.31, 0.38):
            g.blob(0.055, g.tint(wool, 0.02), rings=4, n=7, rough=0.1)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=20)


def lens():
    """Rings of thick glass round the flame, in brass; it turns."""
    g = Geo("lens", 81)
    x, y = TOWER
    where = (x, y, ROOM + 0.71)
    brass, clear = lin("#E0A53C"), mix("#CFEDE6", SUNNY, 0.18)
    with g.at(*where):
        profile = []
        for i in range(8):
            z = 0.04 + 0.085 * i
            r = 0.17 + 0.15 * math.sin(math.pi * (i + 0.7) / 8.4)
            profile += [(r, z), (r + 0.035, z + 0.03), (r + 0.015, z + 0.078)]
        g.lathe(profile, clear, n=16, caps=False, kind=GLASS, glow=1.0, relief="smooth")
        for i in range(4):
            t = math.pi / 2 * i + 0.4
            g.tube([((r + 0.045) * math.cos(t), (r + 0.045) * math.sin(t), z) for r, z in profile[::3] + [profile[-1]]], 0.016, brass, n=5, kind=METAL)
        g.lathe([(0.21, 0.7), (0.2, 0.75), (0.06, 0.8), (0, 0.83)], brass, n=16, caps=False, kind=METAL)
        g.lathe([(0.28, 0), (0.28, 0.05), (0.2, 0.05)], brass, n=16, caps=False, kind=METAL)
    return Mesh(g, hand=0, pivot=where, rays=0)


def lanterns(name, a, b, many, sag, seed):
    """Paper lanterns on a rope."""
    g = Geo(name, seed)
    a, b = np.array(a, float), np.array(b, float)
    at = lambda t: a + (b - a) * t - np.array([0, 0, sag * 4 * t * (1 - t)])
    g.tube([tuple(at(t)) for t in np.linspace(0, 1, 15)], 0.009, ROPE, n=4, caps=False)
    for i in range(many):
        p = at((i + 0.5) / many)
        c = (CORAL, SUNNY, SEA, "#F6A9A0", CHALK)[i % 5]
        with g.at(*p):
            g.tube([(0, 0, 0), (0, 0, -0.07)], 0.005, ROPE, n=3, caps=False)
            with g.at(0, 0, -0.2):
                if i % 2:
                    g.lathe([(0.05, -0.13), (0.1, -0.09), (0.13, 0.0), (0.1, 0.09), (0.05, 0.13)], c, n=11, caps=False, glow=0.18, relief="smooth")
                else:
                    g.lathe([(0.055, -0.15), (0.085, -0.13), (0.09, 0.0), (0.085, 0.13), (0.055, 0.15)], c, n=11, caps=False, glow=0.18, relief="smooth")
                top = 0.13 if i % 2 else 0.15
                for s in (-1, 1):
                    g.lathe([(0.0, s * top - 0.014), (0.068, s * top - 0.014), (0.068, s * top + 0.014), (0, s * top + 0.014)], NAVY, n=9, caps=False, kind=WOOD)
    return Mesh(g, hand=0, pivot=tuple((a + b) / 2), rays=0)


def floats():
    """Paper boats with a light in each, on the water in front."""
    out = []
    for i, (x, y, turn, c) in enumerate(((-1.25, -4.3, 0.5, CORAL), (1.45, -3.95, -0.4, SUNNY), (2.6, -4.7, 0.9, SEA))):
        g = Geo(f"paper-{i + 1}", 90 + i)
        with g.at(x, y, 0.0, rz=turn, s=1.25):
            v = [(-0.24, 0, 0.12), (0.24, 0, 0.12), (0, -0.09, 0.09), (0, 0.09, 0.09), (-0.12, 0, -0.03), (0.12, 0, -0.03)]
            f = [[4, 5, 1, 2], [4, 2, 0], [5, 4, 3, 1], [4, 0, 3]]
            paper = lin(CHALK)
            for q in f:
                p = np.array([v[k] for k in q], float)
                n = np.cross(p[1] - p[0], p[2] - p[0])
                n *= 0.004 / np.linalg.norm(n)
                g.add(p + n, [list(range(len(q)))], paper, axis=(0, 1, 0.01), face=tuple(n))
                g.add(p - n, [list(range(len(q)))], paper * 0.85, axis=(0, 1, 0.01), face=tuple(-n))
            with g.at(0, 0, 0.17):
                g.lathe([(0.045, -0.1), (0.065, -0.06), (0.07, 0.04), (0.045, 0.09), (0, 0.1)], c, n=11, caps=False, glow=0.2, relief="smooth")
        out.append((g.name, Mesh(g, hand=0, pivot=(x, y, 0.0), rays=0), None))
    return out


def cloud():
    g = Geo("cloud", 82)
    where = (PEAK[0] + 0.5, PEAK[1] - 2.7, 5.55)
    with g.at(*where):
        for dx, dy, dz, s, k in ((-1.75, 0.1, 0.0, 0.3, 1), (-1.25, 0, 0.0, 0.46, 2), (-0.62, -0.08, 0.02, 0.66, 3), (0.12, 0.02, 0.0, 0.8, 4), (0.8, -0.06, 0.0, 0.58, 5), (1.35, 0.05, 0.0, 0.42, 6), (1.85, 0.1, 0.0, 0.26, 7), (-0.25, 0.2, 0.3, 0.5, 8), (0.55, 0.2, 0.25, 0.42, 9)):
            with g.at(dx, dy, dz):
                g.blob((s * 1.12, s * 0.7, s * 0.62), CHALK, rings=5, n=12, rough=0.1, seed=k, flat=-0.25, under=True)
    return Mesh(g, hand=0, pivot=where, rays=16)


SHEEP = ((-1.5, 2.55, 0.5, 1.0), (-2.95, 3.2, -0.9, 1.05), (-0.25, 4.6, 1.2, 1.1), (-3.3, 6.3, 0.2, 1.1), (-0.9, 7.6, -0.6, 1.1))


def fire():
    """The fire on the sand before the stage. Its flames are a part of their own: they flicker, taller and lower."""
    x, y = 1.36, -2.62
    at = (x, y, land(x, y) + 0.1)
    g = Geo("fire-wood", 86)
    with g.at(x, y, land(x, y)):
        for i in range(4):
            t = 2 * math.pi * i / 4 + 0.5
            c, s = math.cos(t), math.sin(t)
            g.tube([(-0.25 * c, -0.25 * s, 0.03), (0.04 * c, 0.04 * s, 0.24)], [0.036, 0.026], g.tint(mix(TIMBER, "#6B4630", 0.3), 0.08), n=4, caps=False, kind=WOOD, relief="woodz")
        for i in range(7):
            t = 2 * math.pi * i / 7
            with g.at(0.33 * math.cos(t), 0.33 * math.sin(t), 0.02):
                g.blob((0.075, 0.065, 0.05), g.tint(STONE, 0.07), rings=2, n=5, rough=0.1, seed=i, relief="rock")
    wood = Mesh(g, hand=0, pivot=at, rays=16)
    g = Geo("fire", 85)
    with g.at(*at):
        for x, y, w, tall, lean, c in ((0, 0, 0.17, 0.62, 0.05, CORAL), (-0.13, 0.03, 0.1, 0.4, -0.05, CORAL), (0.14, 0.04, 0.1, 0.36, 0.06, CORAL), (0.01, -0.12, 0.11, 0.42, -0.03, SUNNY)):
            ts = (0, 0.18, 0.45, 1.0)
            g.tube([(x + lean * t * t, y, tall * t) for t in ts], [w * 0.6, w, w * 0.78, 0.004], mix(c, CORAL, 0.25), n=6, caps=False, glow=0.05, relief="smooth")
    return [("fire-wood", wood, None), ("fire", Mesh(g, hand=0, pivot=at, rays=0), None)]


def parts():
    out = [("lens", lens(), None)] + fire()
    # Seven stand still, so they are one mesh: on the grass, one on the roof of the hut and one on the gallery of the
    # lighthouse. The name is not theirs, or the flock would get a shade in its middle. The one in the boat is alone.
    flock = [sheep(i + 1, x, y, land(x, y) - 0.02, turn, size, grazes=i in (1, 4)) for i, (x, y, turn, size) in enumerate(SHEEP)]
    hx, hy = -2.35, 4.75
    flock.append(sheep(6, hx - 0.1, hy + 0.5, land(hx, hy) + 1.42, 0.6, 1.0))
    flock.append(sheep(7, TOWER[0] - 0.47, TOWER[1] - 0.46, ROOM + 0.33, -0.6, 0.74))
    head = flock[4].lifted()
    flock[4] = flock[4].part("body", [not p for p in flock[4].geo.pieces], flock[4].pivot)
    out.append(("flock", Mesh.joined("flock", flock, flock[0].pivot), None))
    out += [(m.name, m, None) for m in head]
    out += [(f"shade-{i + 1}", kit.Shade(m.pivot, 0.62, 0.42), None) for i, m in enumerate(flock)]
    boat_at = (2.85, -1.05, land(2.85, -1.05) + 0.12)
    out.append(("boat", hp.boat(boat_at, 0.75, 0.62, (CHALK, SEA, CORAL, CORAL, CORAL, NAVY)), None))
    out.append(("sheep-8", sheep(8, boat_at[0] - 0.05, boat_at[1] + 0.05, boat_at[2] + 0.1, 0.9, 0.85, "#6A5648"), None))
    p = [(x, y, FLOOR + t - 0.06) for x, y, t in POLES]
    out.append(("lanterns-1", lanterns("lanterns-1", p[0], p[1], 9, 0.3, 83), None))
    out.append(("lanterns-2", lanterns("lanterns-2", p[1], (TOWER[0] + 0.3, TOWER[1] - 0.75, 2.9), 5, 0.12, 84), None))
    out += floats()
    out.append(("cloud", cloud(), None))
    out += hp.gull("gull-1", (-0.3, 5.5, 5.6), 0.8) + hp.gull("gull-2", (0.6, 9.0, 8.6), -0.7)
    return out


def water(solid):
    """Rings round the island, close together where they meet the sand."""
    g = Geo("water", 1)
    mid = np.array([-0.3, 7.0])
    turn = np.concatenate([np.linspace(-0.92, -0.08, 45) * math.pi, np.linspace(-0.02, 1.02, 27) * math.pi])
    away = [-0.5, -0.12, 0.0, 0.06, 0.14, 0.26, 0.45, 0.8, 1.4, 2.4, 4, 7, 12, 22, 45, 100]
    v, c = [], []
    for t in turn:
        d = np.array([math.cos(t), math.sin(t)])
        lo, hi = 3.0, 14.0
        for _ in range(24):
            r = (lo + hi) / 2
            lo, hi = (r, hi) if land(*(mid + d * r)) > 0 else (lo, r)
        for a in away:
            p = mid + d * (lo + a)
            v.append((*p, 0.0))
            c.append((min(1, 0.3 + max(0, a) / 1.6), math.exp(-max(0, a) / 0.12), 1.0))
    m, n = len(away), len(turn)
    f = [[i * m + k, i * m + k + 1, (i + 1) % n * m + k + 1, (i + 1) % n * m + k] for i in range(n) for k in range(m - 1)]
    g.add(v, f, np.array(c), kind=GLASS, relief="smooth", axis=(0, 0, 1), face=(0, 0, 1))
    return Mesh(g, hand=0, vary=0, rays=0)


T = FLOOR + 0.725
SPOTS = {
    "spot-a": Spot((0.72, -0.75, FLOOR), 0.25), "spot-b": Spot((1.45, -0.2, FLOOR), 0.05),
    **slots(TABLE[0], TABLE[1] + 0.21, T), "tray": Spot((TABLE[0], TABLE[1] - 0.45, T)),
    "find-1": Spot((0.8, -2.4, land(0.8, -2.4)), size=0.34),
    "find-2": Spot((-0.75, -2.5, land(-0.75, -2.5)), size=0.34),
    "find-3": Spot((-1.84, -0.96, FLOOR), size=0.34),
    "find-4": Spot((2.0, 0.16, FLOOR), size=0.37),
    "find-5": Spot((0.08, 2.12, land(0.08, 2.12)), size=0.44),
    "find-6": Spot((-1.96, 2.82, land(-1.96, 2.82)), size=0.46),
    "find-7": Spot((-1.12, 5.76, land(-1.12, 5.76)), size=0.56),
    "find-8": Spot((0.8, 8.42, land(0.8, 8.42)), size=0.56),
    "find-9": Spot((1.76, 3.94, ROOM + 0.33), size=0.48),
    "find-10": Spot((3.2, 7.3, land(3.2, 7.3)), size=0.56),
}
SHOTS = {
    "wide": (shot((0.0, 0.3, 2.55), 11.8, 0, 8), shot((0.2, 0.3, 2.3), 11.4, 2, 7.5)),
    "talk": (shot((0.85, -0.7, 1.2), 5.0, 14, 9), shot((1.0, -0.6, 1.3), 5.2, 12, 8)),
    "table": (shot((TABLE[0], TABLE[1] + 0.05, 1.32), 4.9, 0, 32), shot((TABLE[0] + 0.1, TABLE[1] + 0.1, 1.45), 4.8, 0, 27)),
}


def lamps():
    p = [np.array((x, y, FLOOR + t - 0.35)) for x, y, t in POLES]
    out = [(tuple(p[0] + (p[1] - p[0]) * t - (0, 0.05, 0.25 * 4 * t * (1 - t))), 0.45) for t in (0.1, 0.37, 0.63, 0.9)]
    out += [((TOWER[0], TOWER[1] - 0.45, ROOM + 1.15), 1.6), ((1.75, 2.0, 2.4), 0.4), ((-2.2, 4.2, 2.0), 0.35), ((2.9, 0.1, 0.9), 0.5)]
    return out


if __name__ == "__main__":
    run(Place("island", ZONES, [island, boat_ashore, shore_life, stage, path, lighthouse, lamp_room, hut, far], parts, SPOTS, SHOTS, lamps(),
              people=("lia", "rosa"), water=water,
              fill=(((TOWER[0], TOWER[1] - 0.95, ROOM + 1.35), (TOWER[0], TOWER[1] + 0.6, ROOM + 0.7), 0.9, 0.7),)))
