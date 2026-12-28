# SPDX-License-Identifier: Apache-2.0
"""Rosa's house, cut open: living room with the wall of photos, kitchen, bedroom, bathroom and attic, and the garden with its long table."""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import rooms as r  # noqa: E402
from kit import *  # noqa: E402,F403
from place import Place, run, slots  # noqa: E402
from town import *  # noqa: E402,F403

ZONES = ["garden", "shell", "roof", "living", "kitchen", "upstairs", "table", "sides"]
HALF, FRONT, BACK = 2.3, 0.5, 3.1
GROUND, FLOOR, CEIL, UP, EAVES, RIDGE = 0.0, 0.14, 2.36, 2.5, 4.5, 6.15
SPLIT, SPLIT_UP = 0.88, 0.42
PINK, TRIM = mix("#F2B9A0", CORAL, 0.1), mix(CHALK, SAND, 0.15)
LILAC, MINT, SKYBLUE, HONEY = mix("#DCC6EA", CHALK, 0.25), mix("#BFE3D6", CHALK, 0.2), mix("#A9C7E8", CHALK, 0.25), mix("#F6DDA6", CHALK, 0.15)
DESK, DESKTOP = -1.42, 0.64


def boards(g, x0, x1, y0, y1, z, color, n):
    """Floor boards that run away from the viewer."""
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        g.add([(a + 0.004, y0, z), (b - 0.004, y0, z), (b - 0.004, y1, z), (a + 0.004, y1, z)], [[0, 1, 2, 3]], g.tint(color, 0.06), kind=WOOD, relief="woody")
    g.add([(x0, y0, z - 0.04), (x1, y0, z - 0.04), (x1, y1, z - 0.04), (x0, y1, z - 0.04)], [[0, 1, 2, 3]], np.asarray(lin(color)) * 0.4)


def shell(g):
    g.zone = 1
    wall = lambda x0, x1, y0, y1, z0, z1, c, div, skip, **kw: g.block(x0, x1, y0, y1, z0, z1, c, r=0.02, div=div, skip=skip, relief="plaster", **kw)
    # Outer walls, with the rooms' own colours inside.
    g.piece = "outside"
    for s in (-1, 1):
        wall(*sorted((s * HALF, s * (HALF + 0.17))), FRONT, BACK + 0.17, 0, EAVES + 0.05, PINK, (1, 4, 6), "-z+z")
    wall(-HALF, HALF, BACK + 0.02, BACK + 0.17, 0, EAVES, PINK, (4, 1, 4), "-z+z")
    rooms = ((-HALF, SPLIT - 0.05, FLOOR, CEIL, LILAC), (SPLIT + 0.05, HALF, FLOOR, CEIL, MINT), (-HALF, SPLIT_UP - 0.05, UP, EAVES, SKYBLUE), (SPLIT_UP + 0.05, HALF, UP, EAVES, HONEY))
    for (x0, x1, z0, z1, c), g.piece in zip(rooms, ("living-room", "kitchen-room", "bedroom", "bathroom")):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, BACK, z0 + (z1 - z0) * v), 6, 5, c, relief="plaster", axis=(0, 1, 0))
        for x, look in ((x0, 1), (x1, -1)):
            # The walls between rooms are only these two sheets and their front edge.
            inner = abs(x) < 2
            y0 = FRONT - 0.03 if inner else FRONT
            g.grid(lambda u, v: (x if inner else x + look * 0.022, y0 + (BACK - y0) * u, z0 + (z1 - z0) * v), 5, 4, c, relief="plaster", axis=(1, 0, 0), face=(look, 0, 0))
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, FRONT + (BACK - FRONT) * v, z1 - 0.004), 3, 3, TRIM, axis=(0, 0, 1), face=(0, 0, -1))
        # A skirting board and a rail near the ceiling.
        for z, h in ((z0, 0.09), (z1 - 0.07, 0.05)):
            g.box(x0, x1, BACK - 0.022, BACK, z, z + h, TRIM, r=0.008, skip="+y-x+x", kind=WOOD)
    # Floors, and the cut edges of walls and floors in front.
    g.piece = "living-room"
    boards(g, -HALF, SPLIT, FRONT, BACK, FLOOR, mix(TIMBER, SAND, 0.2), 15)
    g.piece = "kitchen-room"
    for i in range(6):
        for j in range(9):
            w, d = (HALF - SPLIT) / 6, (BACK - FRONT) / 9
            c = g.tint(CHALK if (i + j) % 2 else mix(SEA, CHALK, 0.35), 0.03)
            x, y = SPLIT + w * i, FRONT + d * j
            g.add([(x + 0.004, y, FLOOR), (x + w - 0.004, y, FLOOR), (x + w - 0.004, y + d - 0.008, FLOOR), (x + 0.004, y + d - 0.008, FLOOR)], [[0, 1, 2, 3]], c, kind=GLAZE, relief="smooth")
    g.piece = "bedroom"
    boards(g, -HALF, SPLIT_UP, FRONT, BACK, UP, mix(TIMBER, SAND, 0.35), 13)
    g.piece = "bathroom"
    boards(g, SPLIT_UP, HALF, FRONT, BACK, UP, mix(CHALK, SEA, 0.2), 9)
    g.piece = "attic"
    boards(g, -HALF, HALF, FRONT, BACK, EAVES + 0.12, mix(TIMBER, SAND, 0.1), 20)
    g.piece = "outside"
    cut = dict(r=0.022, relief="plaster")
    g.block(-HALF - 0.21, HALF + 0.21, FRONT - 0.05, FRONT + 0.05, -0.02, FLOOR - 0.004, STONE, div=(5, 1, 1), skip="-z", **cut)
    g.block(-HALF - 0.02, HALF + 0.02, FRONT - 0.045, FRONT + 0.05, CEIL - 0.01, UP - 0.004, TRIM, div=(5, 1, 1), **cut)
    g.block(-HALF - 0.02, HALF + 0.02, FRONT - 0.045, FRONT + 0.05, EAVES - 0.02, EAVES + 0.116, TRIM, div=(5, 1, 1), **cut)
    for s in (-1, 1):
        g.block(*sorted((s * (HALF - 0.02), s * (HALF + 0.2))), FRONT - 0.05, FRONT + 0.04, 0, EAVES + 0.12, TRIM, div=(1, 1, 6), skip="-z", **cut)
    for x, z0, z1, y in ((SPLIT, FLOOR, CEIL, FRONT), (SPLIT_UP, UP, EAVES, FRONT)):
        g.box(x - 0.05, x + 0.05, y - 0.03, y + 0.3, z0, z1, TRIM, skip="-z+z+y-x+x", relief="plaster")
    # Stairs that climb away from the viewer, with a runner.
    g.piece = "stairs"
    n, x0, x1, y0 = 9, 0.02, 0.76, 1.55
    for i in range(n):
        y, z = y0 + (BACK - y0) * i / n, FLOOR + (UP - FLOOR) * (i + 1) / n - 0.035
        g.box(x0, x1, y, BACK - 0.01, z - (UP - FLOOR) / n, z, g.tint(mix(TIMBER, SAND, 0.3), 0.05), r=0.012, skip="-z+y", kind=WOOD, relief="woodx")
        g.box(x0 + 0.16, x1 - 0.16, y - 0.008, y + (BACK - y0) / n, z - (UP - FLOOR) / n + 0.01, z + 0.008, CORAL, r=0.012, skip="-z+y")
    g.tube([(x0, y0 - 0.03, FLOOR), (x0, y0 - 0.03, FLOOR + 0.85)], 0.032, TRIM, n=8, kind=WOOD)
    with g.at(x0, y0 - 0.03, FLOOR + 0.9):
        g.blob(0.05, SUNNY, rings=6, n=10, rough=0, kind=GLAZE)
    g.tube([(x0, y0 - 0.03, FLOOR + 0.8), (x0, 2.2, FLOOR + 1.6), (x0, 2.75, CEIL - 0.03)], 0.024, r.DARKWOOD, n=7, kind=WOOD)
    for i in range(1, 6):
        y = y0 + (BACK - y0) * (i + 0.5) / n
        g.tube([(x0, y, FLOOR + (UP - FLOOR) * (i + 1) / n), (x0, y, FLOOR + 0.8 + (y - y0 + 0.03) * 1.25)], 0.012, TRIM, n=5, caps=False, kind=WOOD)


def roof(g):
    g.zone = 2
    out, d = 0.3, BACK - FRONT + 0.3
    y0 = FRONT - 0.16
    for s in (-1, 1):
        edge, ridge = Vector((s * (HALF + out), 0, EAVES + 0.02)), Vector((0, 0, RIDGE))
        up = ridge - edge
        g.tiles((edge.x, y0 + 0.05 if s > 0 else y0 + d, edge.z), (0, (d - 0.05) * s, 0), tuple(up), 8, 9, ROOFS)
        for z, look in ((-0.02, 1), (-0.1, -1)):
            g.grid(lambda u, v: tuple(edge + up * v + Vector((0, y0 + 0.02 + (d - 0.04) * u, z))), 4, 4, mix(TIMBER, SAND, 0.3) if look < 0 else ROOFS[1] * 0.8, kind=WOOD, relief="woodx", face=(-s * -look * 0.7, 0, look))
        side = up.normalized()
        pts = [tuple(edge - side * 0.08 + up * t + Vector((0, y0, 0.03 + 0.02 * math.sin(t * math.pi)))) for t in np.linspace(0, 1.02, 7)]
        g.tube(pts, 0.095, TRIM, n=9)
        g.tube([(p[0], p[1] - 0.02, p[2] - 0.1) for p in pts], 0.05, mix(PLUM, CHALK, 0.1), n=7)
    g.tube([(0, y, RIDGE + 0.05) for y in np.linspace(y0, y0 + d, 6)], 0.085, ROOFS[1], n=8)
    with g.at(0, y0 - 0.02, RIDGE + 0.06):
        g.blob(0.13, TRIM, rings=7, n=12, rough=0.03)
    # Back of the attic with a round window, a beam, boxes, a trunk and a kite.
    g.piece = "attic"
    v = [(-HALF - 0.3, BACK, EAVES - 0.1), (HALF + 0.3, BACK, EAVES - 0.1), (0, BACK, RIDGE + 0.02)]
    g.add(v, [[0, 1, 2]], HONEY, relief="plaster")
    with g.at(0, BACK - 0.01, 5.05):
        ring = [(0.24 * math.cos(t), -0.03, 0.24 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 19)[:-1]]
        g.tube(ring, 0.04, TRIM, n=7, closed=True)
        r.disc(g, 0, 0, 0.23, -0.012, mix(PANE, "#8FC3C9", 0.5), n=16, kind=GLASS, glow=1.0)
        g.box(-0.012, 0.012, -0.035, -0.015, -0.23, 0.23, TRIM, r=0.004, skip="+y")
        g.box(-0.23, 0.23, -0.035, -0.015, -0.012, 0.012, TRIM, r=0.004, skip="+y")
    z = EAVES + 0.12
    for x, y, w, h, c, turn in ((-1.35, 2.3, 0.5, 0.32, "#D9B48A", 0.15), (-0.95, 1.8, 0.4, 0.28, "#C99A66", -0.2), (-1.28, 2.25, 0.34, 0.24, "#D9B48A", 0.4)):
        lift = 0.32 if w == 0.34 else 0
        with g.at(x, y, z + lift, rz=turn):
            g.box(-w / 2, w / 2, -w * 0.4, w * 0.4, 0, h, g.tint(c, 0.05), r=0.012, skip="-z")
            g.box(-0.03, 0.03, -w * 0.4 - 0.004, w * 0.4 + 0.004, 0.01, h + 0.004, mix(c, CHALK, 0.4), r=0.005, skip="-z")
    with g.at(1.05, 1.9, z, rz=-0.2):
        g.block(-0.36, 0.36, -0.2, 0.2, 0, 0.26, PLUM, r=0.03, skip="-z", kind=WOOD, relief="woodx")
        g.block(-0.37, 0.37, -0.21, 0.21, 0.27, 0.4, mix(PLUM, CHALK, 0.12), r=0.07, skip="-z", kind=WOOD, relief="woodx")
        for x in (-0.24, 0.24):
            g.box(x - 0.03, x + 0.03, -0.215, 0.215, 0.0, 0.405, SUNNY, r=0.015, skip="-z", kind=METAL)
    g.piece = "roof"
    chimney(g, 1.35, 2.3, 5.64, 0.55)


def photo_wall(g):
    """Everybody in the family, in frames that never hang quite straight."""
    frames = [(-1.98, 1.52, 0.24, 0.32, SUNNY, CORAL), (-1.62, 1.6, 0.26, 0.26, TIMBER, SEA), (-1.26, 1.5, 0.3, 0.4, PLUM, BLUE), (-0.87, 1.62, 0.24, 0.24, CHALK, LEAF), (-0.53, 1.5, 0.24, 0.34, SUNNY, PLUM),
              (-1.98, 1.13, 0.22, 0.26, CHALK, SEA), (-1.64, 1.17, 0.28, 0.28, CORAL, SUNNY), (-0.86, 1.2, 0.27, 0.28, TIMBER, CORAL), (-0.5, 1.12, 0.22, 0.25, SEA, TERRA),
              (-1.8, 1.98, 0.28, 0.2, TIMBER, SEA), (-1.02, 2.02, 0.32, 0.2, SUNNY, BLUE)]
    with g.at(0, BACK - 0.01, 0):
        for i, (x, z, w, h, f, c) in enumerate(frames):
            r.picture(g, x, z, w, h, f, c, "boat" if i == 9 else "hill" if i == 10 else "face", tilt=g.rng.uniform(-0.05, 0.05), sheet=mix(CHALK, SAND, 0.25))


def living(g):
    g.zone = 3
    g.piece = "photos"
    photo_wall(g)
    g.piece = "sofa"
    with g.at(-1.22, 2.55, FLOOR):
        r.sofa(g, 1.55, mix(SEA, DEEP, 0.15))
        for x, c, t in ((-0.45, SUNNY, 0.5), (0.42, CORAL, -0.4)):
            with g.at(x, 0.02, 0.6, rx=1.15, rz=t * 0.4):
                r.cushion(g, 0.34, 0.34, 0.13, c)
    with g.at(-1.15, 1.35, FLOOR):
        r.rug(g, 1.5, 0.9, (CORAL, CHALK, SUNNY, CHALK))
    # A round side table with the telephone, and hats on hooks beside the stairs.
    g.piece = "telephone"
    with g.at(-0.2, 1.75, FLOOR):
        g.lathe([(0.13, 0), (0.1, 0.025), (0.025, 0.05), (0.022, 0.5), (0.05, 0.54), (0.19, 0.55), (0.19, 0.575), (0, 0.58)], r.DARKWOOD, n=16, caps=False, kind=WOOD)
        with g.at(0, 0, 0.58, rz=0.3):
            g.block(-0.085, 0.085, -0.07, 0.07, 0, 0.075, CORAL, r=0.03, skip="-z", kind=GLAZE)
            g.tube([(-0.11, 0, 0.12), (-0.06, 0, 0.115), (0.06, 0, 0.115), (0.11, 0, 0.12)], [0.032, 0.018, 0.018, 0.032], CORAL, n=8, kind=GLAZE)
    g.piece = "hats"
    with g.at(-1.98, 1.02, FLOOR):
        # The stand for the hats, more hats than hooks.
        g.lathe([(0.16, 0), (0.15, 0.025), (0.035, 0.05), (0.026, 0.12), (0.024, 1.38), (0.04, 1.42), (0, 1.47)], r.DARKWOOD, n=12, caps=False, kind=WOOD, relief="woodz")
        for t, z, c, k in ((-2.6, 1.22, SUNNY, CORAL), (-0.5, 1.28, PLUM, SUNNY), (-1.6, 0.98, SEA, CHALK)):
            c1, s1 = math.cos(t), math.sin(t)
            g.tube([(0, 0, z - 0.06), (0.1 * c1, 0.1 * s1, z - 0.03), (0.16 * c1, 0.16 * s1, z + 0.05)], [0.014, 0.013, 0.011], r.DARKWOOD, n=6, kind=WOOD)
            with g.at(0.17 * c1, 0.17 * s1, z + 0.02, rz=t + math.pi / 2, rx=0.85):
                hat(g, c, k, 0.95)
        with g.at(0, 0, 1.45):
            hat(g, CORAL, CHALK, 0.95)
    # The cat has the best place.
    g.piece = "sofa"
    with g.at(-1.72, 2.36, FLOOR + 0.47, rz=0.5), g.lifted("cat", light=(0.73, 0.61, 0.56)):
        cat(g)


def hat(g, color, band, k=1.0):
    with g.at(0, 0, 0, s=k):
        g.lathe([(0.135, -0.012), (0.15, 0.0), (0.14, 0.012), (0.085, 0.016), (0.078, 0.022)], color, n=16, caps=False)
        g.lathe([(0.08, 0.016), (0.079, 0.045)], band, n=16, caps=False)
        g.lathe([(0.077, 0.045), (0.074, 0.085), (0.058, 0.108), (0, 0.112)], color, n=16, caps=False)


def cat(g, color="#5B5670"):
    """Asleep, rolled up."""
    g.blob((0.17, 0.13, 0.085), color, rings=7, n=12, rough=0.06, flat=-0.4)
    with g.at(-0.11, -0.07, 0.045):
        g.blob((0.066, 0.058, 0.054), color, rings=6, n=10, rough=0)
        for s in (-1, 1):
            g.tube([(s * 0.035, 0.0, 0.035), (s * 0.044, 0.0, 0.078)], [0.022, 0.003], color, n=5, caps=False)
    g.tube([(0.13, 0.04, 0.03), (0.15, -0.06, 0.03), (0.06, -0.13, 0.03), (-0.03, -0.125, 0.035)], [0.03, 0.03, 0.026, 0.014], mix(color, NAVY, 0.3), n=7)


def kitchen(g):
    g.zone = 4
    x0, x1, z = SPLIT + 0.06, HALF - 0.01, FLOOR
    with g.at(0, BACK - 0.005, 0):
        wall_tiles(g, x0, x1, z + 0.86, z + 1.3, size=0.16)
        r.shelf(g, x0 + 0.06, x1 - 0.62, z + 1.66, 0.2)
        for i, x in enumerate(np.linspace(x0 + 0.14, x1 - 0.7, 4)):
            with g.at(x, -0.1, z + 1.66):
                (r.jar(g, 0.17, (SUNNY, CORAL, LEAF, CHALK)[i], SEA) if i % 2 else r.cup(g, 0.05, mix(BLUE, CHALK, 0.2)))
    # Cupboards with sink and stove, and the fridge in front of them on the right.
    top = z + 0.82
    g.block(x0, x1, BACK - 0.55, BACK, z, top - 0.05, mix(CHALK, SAND, 0.1), r=0.02, div=(2, 1, 1), skip="-z+y+z", kind=WOOD)
    g.block(x0 - 0.0, x1, BACK - 0.6, BACK, top - 0.05, top, mix(TIMBER, SAND, 0.25), r=0.018, div=(3, 1, 1), skip="+y", kind=WOOD, relief="woodx")
    for i in range(2):
        a = x0 + 0.02 + i * 0.33
        g.box(a + 0.015, a + 0.315, BACK - 0.57, BACK - 0.54, z + 0.08, top - 0.09, mix(SEA, CHALK, 0.25), r=0.012, skip="+y", kind=WOOD, relief="woodz")
        with g.at(a + (0.27 if i == 0 else 0.06), BACK - 0.585, top - 0.18):
            g.blob(0.018, SUNNY, rings=4, n=7, rough=0, kind=METAL)
    with g.at(x0 + 0.3, BACK - 0.32, top):
        # A blue pot steams on the plate; a pan waits beside it.
        g.lathe([(0.12, 0.0), (0.13, 0.02), (0.13, 0.16), (0.135, 0.17), (0.12, 0.17), (0.115, 0.15), (0, 0.15)], mix(BLUE, NAVY, 0.1), n=18, caps=False, kind=GLAZE)
        for s in (-1, 1):
            g.tube([(s * 0.125, -0.03, 0.12), (s * 0.165, -0.02, 0.125), (s * 0.165, 0.02, 0.125), (s * 0.125, 0.03, 0.12)], 0.011, SUNNY, n=5, caps=False, kind=METAL)
    g.piece = "fridge"
    with g.at(x1 - 0.33, 2.32, z):
        c = mix("#F4C7B4", CORAL, 0.35)
        g.block(-0.29, 0.29, -0.26, 0.28, 0.05, 1.42, c, r=0.09, div=(2, 1, 3), skip="-z", kind=GLAZE)
        g.box(-0.285, 0.285, -0.272, -0.25, 0.86, 0.875, mix(c, NAVY, 0.45), r=0.004, skip="+y")
        for z0, z1 in ((0.95, 1.18), (0.55, 0.78)):
            g.tube([(-0.2, -0.27, z0), (-0.2, -0.31, z0 + 0.02), (-0.2, -0.31, z1 - 0.02), (-0.2, -0.27, z1)], 0.014, r.STEEL, n=6, kind=METAL)
        # A magnet holds a note, and there is a sock where none should be.
        g.box(0.02, 0.17, -0.268, -0.26, 1.0, 1.17, CHALK, r=0.003, skip="+y")
        with g.at(0.095, -0.275, 1.16):
            g.blob((0.018, 0.012, 0.018), CORAL, rings=4, n=7, rough=0, kind=GLAZE)
        g.tube([(0.16, -0.14, 1.44), (0.16, -0.27, 1.43), (0.16, -0.29, 1.3), (0.165, -0.3, 1.22), (0.12, -0.32, 1.2)], [0.035, 0.037, 0.037, 0.04, 0.032], SUNNY, n=8)


def upstairs(g):
    g.zone = 5
    z = UP
    # Bed with a patchwork quilt.
    g.piece = "bed"
    with g.at(-1.3, 2.0, z):
        w, d = 1.15, 1.75
        g.block(-w / 2, w / 2, d / 2 - 0.12, d / 2, 0, 0.95, r.DARKWOOD, r=0.05, div=(3, 1, 1), skip="-z", kind=WOOD, relief="woodx")
        g.block(-w / 2, w / 2, -d / 2, -d / 2 + 0.09, 0, 0.5, r.DARKWOOD, r=0.04, div=(3, 1, 1), skip="-z", kind=WOOD, relief="woodx")
        g.block(-w / 2 + 0.03, w / 2 - 0.03, -d / 2 + 0.06, d / 2 - 0.1, 0.12, 0.42, CHALK, r=0.06, skip="-z")
        colors = (CORAL, SUNNY, SEA, CHALK, PLUM, mix(BLUE, CHALK, 0.3))
        for i in range(5):
            for j in range(5):
                a, b = -w / 2 + 0.005 + (w - 0.01) * i / 5, -d / 2 + 0.07 + 1.15 * j / 5
                puff = 0.02 * math.sin(math.pi * (i + 0.5) / 5)
                g.block(a, a + (w - 0.01) / 5 - 0.002, b, b + 0.228, 0.36, 0.475 + puff, g.tint(colors[(i * 2 + j) % 6], 0.04), r=0.03, skip="-z")
        for x in (-0.27, 0.27):
            with g.at(x, d / 2 - 0.32, 0.42, rx=0.35):
                r.cushion(g, 0.46, 0.34, 0.17, mix(CHALK, SKYBLUE, 0.3))
    with g.at(0, BACK, 0):
        window(g, -1.3, z + 1.12, 0.5, 0.5, frame=TRIM)
        r.picture(g, -0.2, z + 1.15, 0.36, 0.44, SUNNY, SEA, "boat")
    with g.at(-0.02, 2.55, z):
        g.box(-0.2, 0.2, -0.16, 0.2, 0.04, 0.44, mix(PLUM, CHALK, 0.15), r=0.02, skip="-z", kind=WOOD, relief="woodx")
        g.box(-0.16, 0.16, -0.175, -0.155, 0.24, 0.4, mix(PLUM, CHALK, 0.3), r=0.01, skip="+y", kind=WOOD)
        # An alarm clock with two bells.
        with g.at(-0.02, 0.0, 0.53, rx=math.pi / 2):
            g.lathe([(0.075, -0.04), (0.08, -0.03), (0.08, 0.03), (0.07, 0.04)], CORAL, n=18, caps=False, kind=GLAZE)
            g.lathe([(0.066, 0.04), (0, 0.042)], CHALK, n=18, caps=False)
            for s in (-1, 1):
                with g.at(s * 0.045, 0.085, 0):
                    g.blob(0.028, SUNNY, rings=5, n=9, rough=0, kind=METAL)
        for t, long in ((0.6, 0.035), (-0.5, 0.05)):
            g.tube([(-0.02, -0.046, 0.53), (-0.02 + long * math.sin(t), -0.046, 0.53 + long * math.cos(t))], 0.005, NAVY, n=4, caps=False)
    # The bath, full of foam, with a small boat on it.
    g.piece = "bath"
    with g.at(1.42, 2.2, z, s=(1.55, 0.95, 1)):
        g.lathe([(0.24, 0.07), (0.33, 0.16), (0.39, 0.34), (0.41, 0.5), (0.435, 0.52), (0.44, 0.545), (0.41, 0.55), (0.385, 0.5), (0, 0.46)], CHALK, n=24, caps=False, kind=GLAZE)
    for x, y in ((-0.38, -0.2), (0.38, -0.2)):
        with g.at(1.42 + x, 2.2 + y, z):
            g.lathe([(0.045, 0), (0.03, 0.05), (0.05, 0.11)], SUNNY, n=9, caps=False, kind=METAL)
    for i in range(9):
        t = i * 2.4
        with g.at(1.42 + 0.42 * math.cos(t) * (i / 9) ** 0.5, 2.2 + 0.26 * math.sin(t) * (i / 9) ** 0.5, z + 0.53):
            g.blob(g.rng.uniform(0.09, 0.14), mix(CHALK, "#DDF0F2", 0.6), rings=5, n=9, rough=0.05, flat=-0.2)
    with g.at(1.3, 2.05, z + 0.66, rz=0.4, s=0.8):
        g.box(-0.1, 0.1, -0.04, 0.04, 0, 0.05, CORAL, r=0.02, kind=WOOD)
        g.tube([(0, 0, 0.04), (0, 0, 0.22)], 0.006, r.DARKWOOD, n=5)
        for look in (-1, 1):
            g.add([(0.006, look * 0.003, 0.07), (0.09, look * 0.003, 0.07), (0.006, look * 0.003, 0.21)], [[0, 1, 2]], SUNNY, face=(0, look, 0))
    with g.at(0, BACK, 0):
        g.piece = "washstand"
        wall_tiles(g, SPLIT_UP + 0.07, HALF - 0.01, z + 0.02, z + 0.82, size=0.2)
        # Mirror, basin and towel.
        with g.at(0.82, 0, z + 1.05):
            g.ring(0.4, 0.55, 0.05, 0.045, SUNNY, top=0.2)
            t = np.linspace(0, math.pi, 9)
            v = [(-0.2, -0.014, 0), (0.2, -0.014, 0)] + [(0.2 * math.cos(a), -0.014, 0.35 + 0.2 * math.sin(a)) for a in t]
            g.add(v, [[0, 1, 2]] + [[0, i, i + 1] for i in range(2, 10)], mix("#BFE0E8", CHALK, 0.3), kind=GLASS, relief="smooth", axis=(0, 1, 0.001))
        window(g, 1.62, z + 1.12, 0.42, 0.5, frame=TRIM)
    g.piece = "washstand"
    with g.at(0.8, 2.82, z):
        g.lathe([(0.1, 0), (0.06, 0.05), (0.05, 0.6), (0.09, 0.68)], CHALK, n=14, caps=False, kind=GLAZE)
        g.lathe([(0.09, 0.68), (0.2, 0.76), (0.22, 0.82), (0.19, 0.82), (0.14, 0.75), (0, 0.72)], CHALK, n=18, caps=False, kind=GLAZE)
        g.tube([(0, 0.17, 0.8), (0, 0.17, 0.93), (0, 0.08, 0.95), (0, 0.05, 0.9)], 0.014, SUNNY, n=6, kind=METAL)


def garden(g):
    g.zone = 0
    grass, path = mix(LEAF, SAND, 0.18), mix("#D8C3A5", CHALK, 0.2)

    def color(x, y, z):
        k = 0.5 + 0.5 * kit_noise(x, y)
        return mix(mix(grass, LEAF, k * 0.4), path, 1 - smooth(1.9, 2.5, abs(x)) if y < 0.6 else 0)
    near = np.array([-14, -10, -7, -5.2, -4, -3.2, -2.6, -2.2, -1.6, -1, -0.4, 0.2, 0.8, 1.4, 2.0, 2.4, 3, 3.8, 5, 7, 10, 14], float)
    g.grid(lambda u, v: (u, v, 0.03 * kit_noise(u, v + 9) * smooth(2.2, 3.5, abs(u))), near, np.array([-9, -6, -4.4, -3.4, -2.6, -1.8, -1.0, -0.2, 0.55, 2, 4, 7, 12], float), color, relief="sand", axis=(0, 0, 1))
    # Stepping slabs, uneven like cut by hand.
    g.piece = "slabs"
    for i, (x, y, w, d) in enumerate(((-1.45, 0.05, 0.9, 0.62), (-0.45, 0.08, 0.9, 0.6), (0.55, 0.05, 0.9, 0.62), (1.5, 0.1, 0.86, 0.6), (-1.7, -0.68, 0.7, 0.7), (1.72, -0.66, 0.72, 0.7), (-0.8, -2.65, 1.0, 0.72), (0.35, -2.72, 1.1, 0.7),
                                       (1.45, -2.6, 0.9, 0.75), (-1.85, -2.5, 0.8, 0.8), (-0.3, -3.52, 1.05, 0.72), (0.9, -3.5, 1.0, 0.7), (-1.45, -3.42, 0.95, 0.8), (-1.95, -1.55, 0.6, 0.85), (1.95, -1.55, 0.6, 0.85))):
        with g.at(x, y, 0, rz=g.rng.uniform(-0.05, 0.05)):
            g.box(-w / 2, w / 2, -d / 2, d / 2, -0.04, 0.03, g.tint(STONE, 0.06), r=0.025, skip="-z", relief="rock")
    # Beds of flowers before the house, a low fence, a lemon tree and Rosa's scooter.
    g.piece = "lemon-tree"
    with g.at(3.2, 0.0, 0):
        lemon_tree(g)
    g.piece = "watering-can"
    with g.at(-2.95, -0.9, 0):
        pot(g, 0, 0, 0, 2.2, "round")
    # Close to the viewer: the watering can, and lemons picked for the cake.
    g.piece = "watering-can"
    with g.at(1.42, -3.28, 0.03, rz=0.35, s=1.15):
        watering_can(g)
    with g.at(-1.4, -3.38, 0.03, s=1.5):
        r.basket(g, 0.17, 0.13, handle=True)
        for x, y in ((-0.07, -0.04), (0.06, -0.06), (0.0, 0.05), (0.08, 0.05), (-0.08, 0.06), (-0.01, -0.1)):
            with g.at(x, y, 0.125, rz=x * 40):
                g.blob((0.055, 0.042, 0.042), g.tint(SUNNY, 0.06), rings=6, n=10, rough=0.03)
    g.piece = "scooter"
    with g.at(1.9, -0.75, 0.03, rz=-0.7):
        scooter(g)
    g.piece = "fence"
    for s in (-1, 1):
        for i in range(7):
            x = s * (2.7 + 0.42 * i)
            g.box(x - 0.08, x + 0.08, -2.62, -2.58, 0.05, 0.62 + 0.03 * (i % 2), CHALK, r=0.018, skip="-z", kind=WOOD, relief="woodz")
        for z in (0.2, 0.46):
            g.box(*sorted((s * 2.55, s * 5.4)), -2.58, -2.545, z, z + 0.07, CHALK, r=0.012, kind=WOOD, relief="woodx")


def watering_can(g):
    c = mix(SEA, CHALK, 0.12)
    g.lathe([(0.15, 0), (0.155, 0.03), (0.145, 0.26), (0.15, 0.28), (0.11, 0.3), (0.05, 0.31)], c, n=20, caps=False, kind=GLAZE)
    g.tube([(-0.13, 0, 0.06), (-0.27, 0, 0.17), (-0.38, 0, 0.36)], [0.032, 0.024, 0.02], c, n=9, kind=GLAZE)
    with g.at(-0.395, 0, 0.385, ry=-0.95):
        g.lathe([(0.02, -0.03), (0.06, 0.02), (0.055, 0.03), (0, 0.035)], SUNNY, n=14, caps=False, kind=METAL)
    g.tube([(0.1 + 0.13 * math.sin(t), 0, 0.2 + 0.17 * math.cos(t)) for t in np.linspace(-0.6, 2.7, 11)], 0.014, c, n=7, kind=GLAZE)


def kit_noise(x, y):
    return float(noise([(x, y, 0.0)], 0.6, 9)[0])


def lemon_tree(g):
    g.tube([(0, 0, -0.05), (0.04, 0.02, 0.7), (-0.02, 0, 1.3)], [0.085, 0.07, 0.06], r.DARKWOOD, n=8, kind=WOOD, relief="woodz")
    for x, y, z, k, e in ((0, 0, 1.85, 0.62, 3), (-0.4, 0.05, 1.55, 0.42, 5), (0.42, -0.02, 1.6, 0.42, 7), (0.02, -0.3, 1.5, 0.4, 9)):
        with g.at(x, y, z):
            g.blob((k, k, k * 0.86), g.tint(mix(LEAF, DEEP, 0.2), 0.06), rings=7, n=12, rough=0.2, seed=e, relief="leaf")
    for i in range(11):
        t, u = i * 2.4, -0.5 + i * 0.13
        with g.at(0.62 * math.cos(t) * math.cos(u), -abs(0.6 * math.sin(t)) - 0.05, 1.65 + 0.45 * math.sin(u)):
            g.blob((0.055, 0.055, 0.07), SUNNY, rings=5, n=8, rough=0)


def scooter(g):
    """Coral, small wheels, big seat: faster than it looks. Its front is to +X."""
    c, dark = CORAL, NAVY
    for x in (-0.42, 0.45):
        with g.at(x, 0, 0.13, rx=math.pi / 2):
            g.lathe([(0.07, -0.05), (0.125, -0.045), (0.135, 0), (0.125, 0.045), (0.07, 0.05)], dark, n=18, caps=False)
            g.lathe([(0.0, 0.052), (0.075, 0.05)][::-1], CHALK, n=14, caps=False, kind=METAL)
            g.lathe([(0.075, -0.05), (0.0, -0.052)][::-1], CHALK, n=14, caps=False, kind=METAL)
    g.block(-0.16, 0.34, -0.12, 0.12, 0.13, 0.2, c, r=0.03, div=(2, 1, 1), kind=GLAZE)
    with g.at(-0.36, 0, 0.36):
        g.blob((0.3, 0.17, 0.2), c, rings=8, n=14, rough=0, kind=GLAZE)
    g.tube([(0.33, 0, 0.16), (0.37, 0, 0.4), (0.33, 0, 0.72), (0.3, 0, 0.86)], [0.13, 0.12, 0.07, 0.045], c, n=12, kind=GLAZE)
    g.tube([(0.3, -0.24, 0.86), (0.31, 0, 0.88), (0.3, 0.24, 0.86)], [0.02, 0.022, 0.02], r.STEEL, n=7, kind=METAL)
    for s in (-1, 1):
        g.tube([(0.3, s * 0.2, 0.86), (0.3, s * 0.28, 0.855)], 0.027, dark, n=8)
        g.tube([(0.31, s * 0.18, 0.87), (0.33, s * 0.24, 1.0)], 0.007, r.STEEL, n=4, caps=False, kind=METAL)
        with g.at(0.33, s * 0.25, 1.03):
            g.blob((0.012, 0.05, 0.035), r.STEEL, rings=5, n=9, rough=0, kind=METAL)
    with g.at(0.385, 0, 0.78):
        g.blob((0.05, 0.075, 0.07), mix(SUNNY, CHALK, 0.5), rings=6, n=11, rough=0, kind=GLASS, glow=1.0)
    g.block(-0.6, -0.08, -0.125, 0.125, 0.53, 0.63, mix(PLUM, NAVY, 0.2), r=0.045, div=(3, 1, 1))


def long_table(g):
    """The table in the garden: cloth on top, so that the front stays quiet."""
    g.zone = 6
    g.piece = "table"
    w, d, h = 2.3, 1.42, DESKTOP
    with g.at(0, DESK, 0):
        r.table(g, w, d, h - 0.028, r.PALEWOOD, r.DARKWOOD)
        cloth = mix(CHALK, "#F3E3D3", 0.3)
        g.grid(lambda u, v: (-0.98 + 1.96 * u, -d / 2 - 0.02 + (d + 0.04) * v, h), 33, 4, cloth, axis=(0, 0, 1))  # as many columns as the hem below, or cracks show between them
        drop = lambda u, v: (-0.98 + 1.96 * u, -d / 2 - 0.02 - 0.03 * v - 0.012 * math.sin(u * 40) * v, h - 0.24 * v - (0.045 * abs(math.sin(u * math.pi * 8)) if v == 1 else 0))
        g.grid(drop, 33, [0.0, 0.7, 1.0], cloth, flip=True, axis=(0, 1, 0))
        g.grid(lambda u, v: tuple(np.array(drop(u, 0.62 + 0.14 * v)) - (0, 0.012, 0)), 33, 1, mix(BLUE, CHALK, 0.1), flip=True, axis=(0, 1, 0))
        for s in (-1, 1):
            with g.at(s * 1.42, 0.1 * s, 0, rz=s * -math.pi / 2 + 0.15):
                r.chair(g, (SEA, PLUM)[s > 0])
        with g.at(-1.4, -0.08, 0.5):
            hat(g, SUNNY, CORAL, 1.05)
    # A little table with the gramophone, for the dance after the cake.
    g.piece = "gramophone"
    with g.at(-1.95, -0.35, 0.02):
        g.lathe([(0.15, 0), (0.12, 0.025), (0.03, 0.06), (0.028, 0.48), (0.22, 0.52), (0.22, 0.545), (0, 0.55)], CHALK, n=16, caps=False, kind=WOOD)
        g.box(-0.14, 0.14, -0.13, 0.13, 0.55, 0.66, r.DARKWOOD, r=0.02, skip="-z", kind=WOOD, relief="woodx")
        g.lathe([(0.11, 0.662), (0.11, 0.672), (0, 0.674)], NAVY, n=18, caps=False, kind=GLAZE)
        g.tube([(0.08, 0.09, 0.66), (0.09, 0.11, 0.82), (0.05, 0.06, 0.95)], [0.018, 0.022, 0.03], SUNNY, n=8, caps=False, kind=METAL)
        with g.at(0.05, 0.05, 0.93, rx=0.75, ry=-0.35):
            g.lathe([(0.03, 0), (0.05, 0.07), (0.1, 0.15), (0.2, 0.22), (0.21, 0.225)], SUNNY, n=16, caps=False, kind=METAL)
            g.lathe([(0.2, 0.218), (0.095, 0.148), (0.02, 0.05)], mix(CORAL, SUNNY, 0.3), n=16, caps=False, kind=METAL)


def sides(g):
    g.zone = 7
    g.dense = 0.75
    g.piece = "neighbours"
    for x, y, w, h, c, trim, style, turn in ((-5.0, 2.6, 2.1, 2.2, mix("#F6D48A", SUNNY, 0.2), CHALK, "eaves", 0.1), (5.3, 2.9, 2.0, 2.5, mix("#9CCFC4", SEA, 0.1), CHALK, "gable", -0.12)):
        with g.at(x, y, 0, rz=turn):
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.9, h, 0.85, c, trim, cols=8 if style == "eaves" else 4, rows=4)
            door(g, -0.48, 0.56, 1.4, BLUE)
            window(g, 0.46, 0.66, 0.46, 0.56, shut=CORAL)
    g.piece = "trees"
    for x, y, h in ((-3.4, 5.0, 4.4), (3.6, 5.4, 4.0), (-7.6, 4.4, 3.2), (7.8, 4.6, 3.4)):
        g.tube([(x, y, 0), (x + 0.1, y, h * 0.5), (x, y, h * 0.8)], [0.14, 0.11, 0.08], r.DARKWOOD, n=7, kind=WOOD)
        for dx, dz, k in ((0, 0, 1), (-0.6, -0.4, 0.7), (0.6, -0.35, 0.75)):
            with g.at(x + dx, y, h + dz):
                g.blob((0.85 * k, 0.7 * k, 0.62 * k), g.tint(mix(LEAF, DEEP, 0.25), 0.07), rings=7, n=13, rough=0.2, seed=g.rng.randrange(99), relief="leaf")
    g.piece = "bushes"
    for x, y, s in ((-2.85, 0.6, 0.42), (-3.4, 0.9, 0.5), (-4.0, -0.6, 0.4), (3.5, 0.8, 0.46), (4.2, 0.2, 0.42), (6.4, 0.4, 0.55), (-6.2, 0.2, 0.55)):
        with g.at(x, y, s * 0.3):
            g.blob((s, s * 0.85, s * 0.75), g.tint(mix(LEAF, SEA, 0.12), 0.08), rings=6, n=11, rough=0.2, seed=g.rng.randrange(99), flat=-0.45, relief="leaf")
    g.dense = 1.0
    g.relabel("neighbours", "left-side", lambda x, y, z: x < 0)
    g.relabel("neighbours", "right-side", lambda x, y, z: x >= 0)
    g.relabel("trees", "left-side", lambda x, y, z: x < 0)
    g.relabel("trees", "right-side", lambda x, y, z: x >= 0)
    g.relabel("bushes", "left-side", lambda x, y, z: x < 0)
    g.relabel("bushes", "right-side", lambda x, y, z: x >= 0)


# ---- what comes back ---------------------------------------------------------------------------

def lanterns():
    """Paper lanterns on two lines, each from a pole to the floor of the rooms upstairs: in the middle people stand and
    speak, and nothing hangs before the bedroom."""
    g = Geo("lamp-lanterns", 41)
    colors = (CORAL, SUNNY, SEA, mix(PLUM, CHALK, 0.2), SUNNY, CORAL)
    places = []
    for s, top in ((-1, 3.0), (1, 3.05)):
        pole, hook = np.array([s * 2.66, -0.95, top]), np.array([s * 0.98, FRONT - 0.07, UP - 0.07])
        on = lambda t: pole + (hook - pole) * t - np.array([0, 0, 0.12 * 4 * t * (1 - t)])
        g.tube([tuple(on(t)) for t in np.linspace(0, 1, 13)], 0.008, IRON, n=4, caps=False)
        g.tube([(pole[0], pole[1], 0), (pole[0], pole[1], top + 0.05)], 0.032, r.PALEWOOD, n=8, kind=WOOD, relief="woodz")
        with g.at(*hook):
            g.blob(0.022, IRON, rings=4, n=7, rough=0)
        places += [on(t) for t in ((0.27, 0.53, 0.79) if s < 0 else (0.79, 0.53, 0.27))]
    for i, p in enumerate(places):
        with g.at(p[0], p[1], p[2] - 0.21, rz=i * 0.7):
            c = lin(colors[i]) if isinstance(colors[i], str) else colors[i]
            g.lathe([(0.05, -0.15), (0.105, -0.12), (0.145, -0.05), (0.15, 0.0), (0.145, 0.05), (0.105, 0.12), (0.05, 0.15)], mix(c, CHALK, 0.12), n=14, caps=False, glow=0.24)
            g.lathe([(0.052, 0.145), (0.052, 0.17), (0, 0.172)], r.DARKWOOD, n=8, caps=False)
            g.lathe([(0, -0.172), (0.052, -0.17), (0.052, -0.145)], r.DARKWOOD, n=8, caps=False)
            g.tube([(0, 0, 0.17), (0, 0, 0.215)], 0.006, IRON, n=4, caps=False)
    return Mesh(g, pivot=(0, -0.95, 3.0), rays=0)


def standing_lamp():
    g = Geo("lamp-standing", 42)
    x, y = -2.05, 2.5
    with g.at(x, y, FLOOR):
        g.lathe([(0.13, 0), (0.12, 0.02), (0.02, 0.04), (0.017, 1.25)], IRON, n=12, caps=False, kind=METAL)
        g.lathe([(0.17, 1.2), (0.1, 1.45)], mix(SUNNY, CHALK, 0.35), n=16, caps=False, glow=0.9)
        g.lathe([(0.095, 1.45), (0.165, 1.2)], mix(SUNNY, CHALK, 0.6), n=16, caps=False, glow=1.0)
    return Mesh(g, pivot=(x, y, FLOOR), rays=12)


def ceiling_lamp(name, x, y, z, color, cord):
    g = Geo(name, 43)
    with g.at(x, y, z):
        r.lamp_shade(g, 0.16, color, cord=cord)
    return Mesh(g, pivot=(x, y, z), rays=12)


def curtains():
    g = Geo("curtain", 44)
    z = UP + 1.72
    for s in (-1, 1):
        with g.at(-1.3 + s * 0.36, BACK - 0.06, z, s=(s, 1, 1)):
            r.curtain(g, 0.24, 0.78, mix(CORAL, CHALK, 0.15), folds=3)
    g.tube([(-1.72, BACK - 0.07, z + 0.01), (-0.88, BACK - 0.07, z + 0.01)], 0.014, SUNNY, n=6, kind=METAL)
    return Mesh(g, pivot=(-1.3, BACK, z), rays=0)


def towel():
    g = Geo("laundry-towel", 45)
    x, y, z = 1.12, BACK - 0.05, UP + 1.1
    fn = lambda u, v: (x + 0.24 * u, y - 0.03 - 0.012 * math.sin(u * 6) * v, z - 0.5 * v)
    g.grid(fn, 5, 4, lambda a, b, c: lin(CORAL) if int((z - c) / 0.5 * 5) % 2 else lin(CHALK), flip=True, axis=(0, 1, 0))
    g.tube([(x - 0.04, y - 0.02, z), (x + 0.28, y - 0.02, z)], 0.012, SUNNY, n=6, kind=METAL)
    return Mesh(g, pivot=(x + 0.12, y, z), rays=0)


def window_flowers():
    g = Geo("flowers", 46)
    for x0, x1 in ((-2.3, -1.25), (1.25, 1.62)):
        flowers(g, x0, x1, 0.3, 0.05, 0.3, (CORAL, SUNNY, "#F6A9A0", CHALK, mix(PLUM, CHALK, 0.3)))
        flowers(g, x0 + 0.06, x1 - 0.04, 0.16, 0.02, 0.2, (SUNNY, CHALK, CORAL))
    return Mesh(g, pivot=(0, 0.25, 0), rays=8)


def kite():
    g = Geo("bunting-kite", 47)
    x, y, z = -0.3, 2.7, 5.3
    with g.at(x, y, z, ry=0.35):
        v = [(0, 0, 0.32), (0.22, 0, 0.05), (0, 0, -0.32), (-0.22, 0, 0.05), (0, -0.03, 0.05)]
        for k, (a, b) in enumerate(((0, 1), (1, 2), (2, 3), (3, 0))):
            g.add([v[a], v[b], v[4]], [[0, 1, 2]], (CORAL, SUNNY, CORAL, SEA)[k], face=(0, -1, 0), axis=(0, 1, 0))
        g.tube([(0, 0, -0.32), (0.06, 0, -0.45), (-0.03, 0, -0.56), (0.05, 0, -0.68)], 0.008, CHALK, n=4)
    return Mesh(g, pivot=(x, y, z), rays=0)


def smoke():
    g = Geo("smoke", 48)
    x, y, z = 1.35, 2.3, 6.5
    with g.at(x, y, z):
        for a, b, c, q, e in ((0, 0, 0, 0.13, 1), (0.1, 0.01, 0.12, 0.15, 2), (-0.06, 0.02, 0.26, 0.17, 3), (0.08, -0.02, 0.44, 0.13, 4)):
            with g.at(a, b, c):
                g.blob((q, q, q * 0.95), "#F6F1E8", rings=6, n=10, rough=0.12, seed=e)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=0)


def steam():
    """Over the blue pot, from its mouth."""
    g = Geo("smoke-pot", 49)
    x, y, z = SPLIT + 0.36, BACK - 0.32, FLOOR + 0.82 + 0.16
    with g.at(x, y, z):
        for a, b, c, q, e in ((0, 0, 0.015, 0.06, 1), (0.03, 0, 0.09, 0.07, 2), (-0.02, 0.01, 0.175, 0.062, 3)):
            with g.at(a, b, c):
                g.blob((q, q, q * 0.95), "#F6F1E8", rings=4, n=8, rough=0.12, seed=e)
    return Mesh(g, hand=0, pivot=(x, y, z), rays=0)


def parts():
    out = [lanterns(), standing_lamp(), ceiling_lamp("lamp-kitchen", 1.4, 1.7, CEIL, SEA, 0.3), ceiling_lamp("lamp-bedroom", -0.75, 1.5, EAVES, PLUM, 0.28), ceiling_lamp("lamp-bath", 1.35, 1.3, EAVES, CORAL, 0.25),
           curtains(), towel(), window_flowers(), kite(), smoke(), steam(), r.bell(0.66, DESK - 0.42, DESKTOP)]
    return [(m.name, m, None) for m in out]


SPOTS = {
    "spot-a": Spot((-0.38, -0.36, 0.03), 0.08), "spot-b": Spot((0.52, -0.32, 0.03), -0.16),
    **slots(0.0, DESK + 0.24, DESKTOP), "tray": Spot((0.0, DESK - 0.43, DESKTOP)),
    "find-1": Spot((-0.95, 2.38, FLOOR + 0.47)), "find-2": Spot((0.08, 1.4, FLOOR + 0.01)), "find-3": Spot((1.62, 2.7, FLOOR + 0.82)), "find-4": Spot((-1.05, 1.55, UP + 0.48)),
    "find-5": Spot((0.3, 1.2, UP - 0.015)), "find-6": Spot((0.15, 1.7, EAVES + 0.12)), "find-7": Spot((-0.9, -1.4, 0.645)), "find-8": Spot((-1.15, 0.95, FLOOR + 0.02)),
    "find-9": Spot((1.55, 1.0, FLOOR)), "find-10": Spot((-0.75, -2.75, 0.03)),
}
SHOTS = {
    "wide": (((0.0, 2.9, -0.6), 11.9, 0.05, 0.10), ((0.0, 2.7, -0.6), 12.0, 0.05, 0.10)),
    "talk": (((0.04, 0.52, 0.4), 3.75, 0.0, 0.11), ((0.45, 0.85, 0.4), 4.3, 0.05, 0.10)),
    "table": (((0.0, 0.66, 1.35), 4.75, 0.0, 0.44), ((0.0, 0.85, 1.3), 4.3, 0.0, 0.42)),
}
LAMPS = [((-2.05, 2.45, FLOOR + 1.3), 0.35), ((1.4, 1.7, CEIL - 0.45), 0.35), ((-0.75, 1.5, EAVES - 0.45), 0.35), ((1.35, 1.3, EAVES - 0.42), 0.35), ((0.0, 1.6, EAVES + 0.7), 0.15), ((-0.6, 1.0, CEIL - 0.3), 0.2)]
LAMPS += [((x, -1.1, z), 0.24) for x, z in ((-2.3, 2.55), (-1.2, 2.35), (0.0, 2.3), (1.2, 2.35), (2.3, 2.6))]
FILL = [((0.0, -2.4, 2.6), (0.0, 3.0, 2.3), 3.6, 1.9), ((-0.7, 1.7, CEIL - 0.05), (-0.7, 1.8, 0), 1.9, 1.6), ((1.55, 1.7, CEIL - 0.05), (1.55, 1.8, 0), 1.2, 1.9),
        ((-1.0, 1.7, EAVES - 0.05), (-1.0, 1.8, 0), 1.9, 1.6), ((1.35, 1.7, EAVES - 0.05), (1.35, 1.8, 0), 1.5, 1.7), ((0.0, 1.4, RIDGE - 0.35), (0.0, 2.2, EAVES), 0.8, 6.0)]

if __name__ == "__main__":
    run(Place("house", ZONES, [garden, shell, roof, living, kitchen, upstairs, long_table, sides], parts, SPOTS, SHOTS, LAMPS, ("rosa", "you"), fill=FILL))
