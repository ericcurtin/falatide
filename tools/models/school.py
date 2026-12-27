# SPDX-License-Identifier: Apache-2.0
"""The morning street: a classroom open to it like a doll's house, houses with shutters along the steps, and the
bandstand at the top.

    blender -b --factory-startup -P tools/models/school.py -- [out=DIR] [samples=N] [size=N] [view=NAME,...]
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import harbour_parts as hp  # noqa: E402
import kit  # noqa: E402
from kit import BLUE, CHALK, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, Geo, Mesh, Spot, lin, mix  # noqa: E402
from place import Place, run, slots  # noqa: E402
from stalls import *  # noqa: E402,F403
from town import IRON, PANE, ROOFS, ROPE, STONE, chimney, crate, door, eaves_house, flowers, gable_house, pot, smooth, wall_tiles, window  # noqa: E402

ZONES = ["street", "table", "school", "class", "right", "left", "bandstand", "hill"]
TABLE = (-0.5, -1.35)
# The classroom: from X0 to X1, open at Y0, blackboard on the wall at Y1.
X0, X1, Y0, Y1 = -2.65, 0.75, 1.5, 4.2
INSIDE, HIGH = FLOOR + 0.13, 2.35
UP0, UP1, TOP = 1.9, 6.6, 2.35
STAND = (1.75, 8.5)


def ground(x, y):
    """The hill: along the steps on the right, higher behind the school."""
    up = (TOP - FLOOR) * smooth(UP0 - 0.8, UP1 + 0.4, y)
    if y > 7:
        up += 0.12 * (y - 7) * smooth(3, 8, abs(x - STAND[0])) - smooth(13, 19, y) * 1.3
    lump = 0.1 * kit.noise([(x, y, 0)], 0.5, 9)[0] * smooth(8, 11, y)
    return FLOOR + up + lump


def street(g):
    g.zone = 0
    cobble = mix("#C9B8A6", CHALK, 0.12)
    g.dense = 1.3
    with g.polished():
        lozenges(g, -3.1, 3.1, -6.8, 0.9, FLOOR)
    g.dense = 1.0
    # A game of hops in chalk, for children with time before the bell.
    g.piece = "hopscotch"
    chalk_ = lin("#F08C86")
    with g.at(1.2, -3.5, FLOOR + 0.008, rz=-0.15):
        for i, (x, y) in enumerate(((0, 0), (0, 1), (-0.5, 2), (0.5, 2), (0, 3), (-0.5, 4), (0.5, 4))):
            q = 0.37
            for a, b, c, d in ((-0.48, 0.48, -0.48, -0.37), (-0.48, 0.48, 0.37, 0.48), (-0.48, -0.37, -0.37, 0.37), (0.37, 0.48, -0.37, 0.37)):
                g.add([((x + e) * q, (y + f) * q, 0) for e, f in ((a, c), (b, c), (b, d), (a, d))], [[0, 1, 2, 3]], (chalk_, lin("#F2B234"), mix(SEA, CHALK, 0.12))[i % 3], face=(0, 0, 1))
        with g.at(0.03, 0.36, 0.012):
            g.blob((0.05, 0.04, 0.02), "#8A7D74", rings=3, n=7, rough=0.2)
    g.piece = "cobbles"
    for x0, x1, m in ((-16, -3.0, 7), (3.0, 16, 7)):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, -6.8 + 7.7 * v, FLOOR - 0.012), m, 6, cobble, relief="cobble")
    for x0, x1, y1, m in ((-16, -2.6, 1.14, 6), (-2.6, 2.4, 2.0, 3), (2.4, 16, 1.14, 6)):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, 0.86 + (y1 - 0.86) * v, FLOOR - 0.006), m, 1, cobble, relief="cobble")
    n = 10
    g.piece = "steps"
    steps(g, 0.95, 2.35, UP0, FLOOR, TOP, n, (UP1 - UP0) / n)
    for i in range(n):
        # A low wall beside the steps on the left, with a rail.
        y = UP0 + (UP1 - UP0) * i / n
        z = FLOOR + (TOP - FLOOR) * (i + 1) / n
        g.box(0.8, 0.96, y, y + 0.48, z - 0.4, z + 0.12, g.tint(CHALK, 0.03), r=0.03, skip="-z+y", relief="plaster")
    g.grid(lambda u, v: (-0.9 + 5.3 * u, UP1 + 3.9 * v, TOP + 0.005), 6, 5, WHITE_STONE, relief="setts")


def front_table(g):
    """The teacher's desk, moved into the sun."""
    g.zone = 1
    with g.at(*TABLE, FLOOR):
        honey = mix(TIMBER, SUNNY, 0.12)
        table(g, color=mix(TIMBER, SAND, 0.32), legs=honey)
        for s in (-1, 1):
            g.box(s * 0.62 - 0.28, s * 0.62 + 0.28, -0.6, 0.5, 0.1, 0.66, g.tint(honey, 0.04), r=0.02, skip="-z", kind=WOOD, relief="woodz")
            for k in range(2):
                g.box(s * 0.62 - 0.24, s * 0.62 + 0.24, -0.63, -0.59, 0.15 + 0.25 * k, 0.37 + 0.25 * k, g.tint(mix(honey, SAND, 0.3), 0.05), r=0.015, skip="+y", kind=WOOD, relief="woodx")
                with g.at(s * 0.62, -0.645, 0.26 + 0.25 * k):
                    g.blob(0.03, SUNNY, rings=4, n=8, rough=0, kind=METAL)
        g.box(-0.36, 0.36, 0.42, 0.46, 0.2, 0.66, g.tint(honey, 0.04), r=0.012, kind=WOOD, relief="woodx")


def school(g):
    """Walls, floor, and the roof with its gable and bell tower."""
    g.zone = 2
    wall, inner = mix("#F6D48A", SUNNY, 0.22), mix("#FBEFD6", SUNNY, 0.08)
    w, mid = X1 - X0, (X0 + X1) / 2
    top = INSIDE + HIGH
    # Floor boards run towards the blackboard.
    g.piece = "classroom"
    for i in range(12):
        a, b = X0 + w * i / 12, X0 + w * (i + 1) / 12
        g.box(a + 0.004, b - 0.004, Y0, Y1, INSIDE - 0.05, INSIDE + g.rng.uniform(-0.002, 0.002), g.tint(mix(TIMBER, SAND, 0.45), 0.06), r=0.01, skip="-z+y", kind=WOOD, relief="woody")
    g.box(X0 - 0.15, X1 + 0.15, Y0 - 0.28, Y0 + 0.02, FLOOR - 0.1, INSIDE, STONE, r=0.03, skip="-z")
    # Inside.
    g.add([(X0, Y1, INSIDE), (X1, Y1, INSIDE), (X1, Y1, top), (X0, Y1, top)], [[0, 1, 2, 3]], inner, relief="plaster", face=(0, -1, 0))
    for x, look in ((X0, 1), (X1, -1)):
        g.add([(x, Y0, INSIDE), (x, Y1, INSIDE), (x, Y1, top), (x, Y0, top)], [[0, 1, 2, 3]], inner, relief="plaster", face=(look, 0, 0))
    g.add([(X0, Y0, top), (X1, Y0, top), (X1, Y1, top), (X0, Y1, top)], [[0, 1, 2, 3]], mix(TIMBER, SAND, 0.5), relief="woodx", kind=WOOD, face=(0, 0, -1))
    # Tiles along the foot of the walls.
    with g.at(0, Y1, 0):
        wall_tiles(g, X0 + 0.02, X1 - 0.02, INSIDE + 0.02, INSIDE + 0.6, size=0.2)
    with g.at(X1, 0, 0, rz=-math.pi / 2):
        wall_tiles(g, -Y1 + 0.02, -Y0 - 0.15, INSIDE + 0.02, INSIDE + 0.6, size=0.2)
    # Outer walls, cut at the front so that their thickness shows.
    g.piece = "school"
    for x, s in ((X0, -1), (X1, 1)):
        a, b = sorted((x, x + s * 0.16))
        g.block(a, b, Y0 - 0.02, Y1 + 0.2, FLOOR - 0.1, top + 0.05, wall, r=0.04, div=(1, 2, 3), skip="-z+z", relief="plaster")
    g.block(X0 - 0.1, X1 + 0.1, Y1 + 0.02, Y1 + 0.2, FLOOR, top + 0.05, wall, r=0.04, skip="-z+z", relief="plaster")
    with g.at(mid, Y0, 0):
        half, rise = w / 2 + 0.16, 1.15
        g.box(-half - 0.02, half + 0.02, -0.06, 0.1, top - 0.08, top + 0.12, CHALK, r=0.03)
        outline = [(-half, top + 0.08), (half, top + 0.08), (0.42, top + 0.1 + rise * 0.86), (0.42, top + rise * 1.12), (-0.42, top + rise * 1.12), (-0.42, top + 0.1 + rise * 0.86)]
        cut(g, outline, wall, -0.03, 0.1, r=0.02, relief="plaster")
        # Round window with a small clock-like rose, blank.
        with g.at(0, -0.03, top + 0.62, rx=math.pi / 2):
            g.lathe([(0.27, -0.02), (0.27, 0.04), (0.2, 0.045), (0.19, 0.01)], CHALK, n=22, caps=False)
            g.lathe([(0.2, 0.012), (0, 0.014)], PANE, n=20, caps=False, kind=GLASS, glow=1.0, relief="smooth")
        for r in range(4):
            with g.at(0, -0.06, top + 0.62, ry=math.pi * r / 4):
                g.box(-0.012, 0.012, -0.012, 0.01, -0.2, 0.2, CHALK, r=0.005, skip="+y", kind=WOOD)
        # Roof.
        for s in (-1, 1):
            g.piece = "school-roof"
            edge = np.array([s * (half + 0.14), 0, top - 0.02])
            ridge = np.array([0, 0, top + rise + 0.12])
            depth = Y1 - Y0 + 0.35
            g.tiles((edge[0], -0.1 if s > 0 else depth, edge[2]), (0, (depth + 0.1) * s, 0), tuple(ridge - edge), 7, 6, ROOFS)
            g.tube([tuple(edge + (0, -0.12, 0.02)), tuple((edge + ridge) / 2 + (0, -0.12, 0.05)), tuple(ridge + (0, -0.12, 0.05))], 0.07, CHALK, n=8)
            g.add([(edge[0], -0.08, edge[2] - 0.01), (s * half, -0.08, top + 0.06), (s * half, depth, top + 0.06), (edge[0], depth, edge[2] - 0.01)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
        # The bell tower.
        for s in (-1, 1):
            g.piece = "bell-tower"
            g.block(s * 0.31 - 0.09, s * 0.31 + 0.09, -0.12, 0.28, top + rise * 1.05, top + rise + 0.78, CHALK, r=0.03, skip="-z", relief="plaster")
        g.block(-0.44, 0.44, -0.16, 0.32, top + rise * 1.02, top + rise + 0.2, wall, r=0.03, skip="-z", relief="plaster")
        g.box(-0.48, 0.48, -0.18, 0.34, top + rise + 0.76, top + rise + 0.86, CHALK, r=0.025)
        for s in (-1, 1):
            g.tiles((s * 0.54, -0.22 if s > 0 else 0.38, top + rise + 0.85), (0, 0.6 * s, 0), (-s * 0.54, 0, 0.34), 4, 2, ROOFS, arch=0.03, lap=0.025)
        cut(g, [(-0.46, top + rise + 0.85), (0.46, top + rise + 0.85), (0, top + rise + 1.15)], wall, -0.17, 0.0, r=0.015, relief="plaster")
        with g.at(0, -0.1, top + rise + 1.24):
            g.blob(0.06, SUNNY, rings=5, n=9, rough=0, kind=METAL)


def classroom(g):
    g.zone = 3
    mid = (X0 + X1) / 2
    frame = mix(TIMBER, SAND, 0.25)
    g.dense = 1.4
    g.piece = "blackboard"
    with g.at(mid, Y1 - 0.02, INSIDE + 0.78):
        g.box(-0.95, 0.95, -0.03, 0.0, 0.0, 1.05, mix("#357364", DEEP, 0.2), r=0.01, skip="+y", relief="plaster")
        for a, b, c, d in ((-1.0, 1.0, 1.02, 1.1), (-1.0, 1.0, -0.05, 0.03), (-1.0, -0.92, 0, 1.05), (0.92, 1.0, 0, 1.05)):
            g.box(a, b, -0.06, 0.0, c, d, frame, r=0.018, skip="+y", kind=WOOD, relief="woodx")
        g.box(-0.95, 0.95, -0.16, -0.02, -0.075, -0.04, frame, r=0.012, kind=WOOD, relief="woodx")
        for x, c in ((-0.5, CHALK), (-0.42, CORAL), (-0.33, SUNNY), (0.1, SEA)):
            g.box(x, x + 0.06, -0.12, -0.1, -0.04, -0.02, c, r=0.006)
        g.box(0.55, 0.72, -0.13, -0.06, -0.04, 0.02, CORAL, r=0.012)
    g.dense = 1.0
    # A map without names, on the right wall; coats on pegs on the left one.
    g.piece = "map"
    with g.at(X1 - 0.02, (Y0 + Y1) / 2 + 0.45, INSIDE + 1.0, rz=-math.pi / 2):
        g.box(-0.5, 0.5, -0.02, 0.0, 0, 0.72, mix(SEA, CHALK, 0.45), r=0.008, skip="+y")
        for z in (0.0, 0.72):
            g.tube([(-0.54, -0.015, z), (0.54, -0.015, z)], 0.02, frame, n=6, kind=WOOD)
        for x, z, a, b, c in ((-0.2, 0.42, 0.2, 0.14, LEAF), (0.2, 0.28, 0.16, 0.18, SUNNY), (0.3, 0.55, 0.09, 0.07, CORAL)):
            cut(g, [(x + a * math.cos(t) * (1 + 0.25 * math.sin(3 * t + x * 9)), z + b * math.sin(t) * (1 + 0.2 * math.cos(2 * t))) for t in np.linspace(0, 2 * math.pi, 15)[:-1]], c, -0.032, -0.01, r=0.006)
    g.piece = "classroom"
    with g.at(X0 + 0.02, 0, 0, rz=math.pi / 2):
        window(g, (Y0 + Y1) / 2 - 0.2, INSIDE + 0.95, 0.7, 0.95, frame=CHALK)
    # Desks for four, a low shelf with books and a globe.
    g.piece = "desks"
    for i, (x, y) in enumerate(((mid - 0.72, Y0 + 0.75), (mid + 0.72, Y0 + 0.75), (mid - 0.68, Y0 + 1.55), (mid + 0.68, Y0 + 1.55))):
        c = (SEA, CORAL, SUNNY, BLUE)[i]
        with g.at(x, y, INSIDE, rz=(-0.05, 0.06, 0.03, -0.04)[i]):
            g.box(-0.36, 0.36, -0.2, 0.2, 0.44, 0.485, g.tint(frame, 0.05), r=0.014, kind=WOOD, relief="woodx")
            g.box(-0.33, 0.33, -0.17, 0.17, 0.34, 0.44, g.tint(c, 0.04), r=0.012, skip="+z", kind=WOOD, relief="woodx")
            for sx in (-0.3, 0.3):
                for sy in (-0.15, 0.15):
                    g.tube([(sx, sy, 0), (sx * 0.96, sy, 0.36)], 0.02, IRON, n=5, caps=False, kind=METAL)
            # The chair, towards the viewer.
            g.box(-0.16, 0.16, -0.52, -0.24, 0.26, 0.295, g.tint(c, 0.04), r=0.014, kind=WOOD, relief="woodx")
            g.box(-0.16, 0.16, -0.54, -0.505, 0.4, 0.58, g.tint(c, 0.04), r=0.014, kind=WOOD, relief="woodx")
            for sx in (-0.13, 0.13):
                g.tube([(sx, -0.52, 0), (sx, -0.525, 0.56)], 0.015, IRON, n=5, caps=False, kind=METAL)
                g.tube([(sx, -0.26, 0), (sx, -0.26, 0.27)], 0.015, IRON, n=5, caps=False, kind=METAL)
            g.box(-0.13 + 0.1 * (i % 2), 0.06 + 0.1 * (i % 2), -0.1, 0.05, 0.485, 0.51, g.tint(CHALK, 0.02), r=0.006, skip="-z")
    g.piece = "bookshelf"
    with g.at(X0 + 0.55, Y1 - 0.2, INSIDE):
        g.box(-0.42, 0.42, -0.14, 0.16, 0, 0.62, g.tint(frame, 0.04), r=0.015, skip="-z+y", kind=WOOD, relief="woodz")
        g.box(-0.37, 0.37, -0.15, -0.12, 0.08, 0.55, mix(TIMBER, "#6B4630", 0.6), r=0.008, skip="+y", kind=WOOD)
        x = -0.35
        while x < 0.3:
            t = g.rng.uniform(0.04, 0.07)
            g.box(x, x + t, -0.17, -0.13, 0.1, 0.1 + g.rng.uniform(0.3, 0.4), g.tint(g.rng.choice((CORAL, SEA, SUNNY, BLUE, PLUM, CHALK)), 0.06), r=0.008, skip="-z+y")
            x += t + 0.004
        with g.at(0.12, 0, 0.62):
            g.lathe([(0.09, 0), (0.08, 0.02), (0.02, 0.03), (0.02, 0.08)], TIMBER, n=10, caps=False, kind=WOOD)
            with g.at(0, 0, 0.21):
                g.blob(0.14, mix(BLUE, SEA, 0.4), rings=7, n=14, rough=0, kind=GLAZE)
                for a, b, s in ((-0.4, 0.3, 0.055), (0.35, 0.15, 0.06), (-0.1, -0.35, 0.05), (0.1, 0.65, 0.045)):
                    with g.at(0.115 * math.sin(a) * math.cos(b), -0.125 * math.cos(a) * math.cos(b), 0.12 * math.sin(b)):
                        g.blob((s, s * 0.35, s * 0.8), LEAF, rings=3, n=7, rough=0.15, seed=int(a * 10) + 9)
    with g.at(X1 - 0.35, Y1 - 0.3, INSIDE):
        pot(g, 0, 0, 0, 1.5, "agave", CORAL)
    # Paper birds on a thread under the beam.
    for i in range(5):
        g.piece = "paper-birds"
        x = X0 + 0.5 + 0.6 * i
        z = INSIDE + HIGH - 0.22 - 0.05 * (i % 2)
        g.tube([(x, Y0 + 0.4, INSIDE + HIGH), (x, Y0 + 0.4, z)], 0.004, ROPE, n=3, caps=False)
        with g.at(x, Y0 + 0.4, z, rz=0.4 - 0.2 * i):
            c = g.tint((CORAL, SUNNY, SEA, CHALK, BLUE)[i], 0.03)
            p = np.array([(-0.11, 0, 0.02), (0, -0.03, 0), (0.12, 0, 0.05), (0, 0.03, 0), (-0.02, -0.12, 0.1), (-0.02, 0.12, 0.1)])
            for f in ([0, 1, 3], [1, 2, 3], [0, 1, 4], [0, 3, 5]):
                n = np.cross(p[f[1]] - p[f[0]], p[f[2]] - p[f[0]])
                n *= 0.003 / np.linalg.norm(n)
                for s in (-1, 1):
                    g.add(p[f] * 1.25 + n * s, [[0, 1, 2]], c, face=tuple(n * s))
    g.relabel("classroom", "classroom-floor", lambda x, y, z: z < INSIDE + 0.02)


def right_side(g):
    """Houses with shutters that climb with the steps."""
    g.zone = 4
    g.arc = 2
    g.piece = "coral-house"
    with g.at(3.45, 2.0, FLOOR, rz=-0.3):
        gable_house(g, 2.0, 1.8, 2.5, 0.85, mix("#EFA58E", CORAL, 0.2), CHALK, cols=5)
        door(g, 0.45, 0.56, 1.42, BLUE)
        window(g, -0.42, 0.66, 0.48, 0.58, shut=SEA, box=TERRA)
        for x in (-0.44, 0.44):
            window(g, x, 1.72, 0.36, 0.48, shut=SEA)
        # Milk and bread on the step.
        for x in (0.2, 0.31):
            with g.at(x, -0.15, 0.05):
                g.lathe([(0.04, 0), (0.042, 0.11), (0.022, 0.15), (0.024, 0.19), (0, 0.19)], CHALK, n=10, caps=False, kind=GLASS)
    g.piece = "blue-house"
    with g.at(3.5, 4.6, ground(3, 4.6) - 0.1, rz=-0.32):
        eaves_house(g, 1.9, 1.7, 2.5, 0.75, mix("#8FB7DC", BLUE, 0.18), CHALK, cols=7, rows=4)
        door(g, -0.5, 0.52, 1.35, PLUM)
        window(g, 0.42, 0.66, 0.44, 0.52, shut=SUNNY)
        for x in (-0.42, 0.42):
            window(g, x, 1.65, 0.36, 0.48, shut=SUNNY, box=TERRA if x < 0 else None)
    g.piece = "far-houses"
    with g.at(4.3, 7.4, TOP - 0.1, rz=-0.25):
        gable_house(g, 1.9, 1.7, 2.1, 0.8, mix(CHALK, SAND, 0.3), CORAL, cols=4)
        window(g, 0, 1.5, 0.4, 0.5, shut=CORAL)
        door(g, -0.42, 0.52, 1.3, SEA, glass=False)
    g.piece = "pots"
    for x, y, z in ((2.55, 1.5, FLOOR), (2.62, 3.9, None)):
        pot(g, x, y, ground(x, y) - 0.04 if z is None else z, 1.35, "flowers" if z else "round", TERRA if z else BLUE)


def morning(g):
    """Who is up already: a cat on a sill, a ball that rolled away, satchels, a bicycle, bread at the door."""
    g.zone = 5
    g.piece = "coral-house"
    with g.at(3.45, 2.0, FLOOR, rz=-0.3):
        cat(g, -0.42, -0.3, 0.66, 0.2, 0.85, "#E0803C")
        with g.at(0.72, -0.12, 0.62):
            g.tube([(0, 0.06, 0.12), (0, 0, 0.1)], 0.012, IRON, n=5, kind=METAL)
            g.lathe([(0.05, -0.17), (0.085, -0.12), (0.075, 0.0), (0.045, 0.06), (0.06, 0.09), (0, 0.08)], CHALK, n=11, caps=False)
            for k, t in enumerate((0.2, -0.25)):
                g.tube([(0.02 * k, 0, 0.0), (0.05 * t + 0.02 * k, -0.01, 0.2)], [0.028, 0.022], "#C98242", n=7)
    g.piece = "satchels"
    with g.at(-2.35, Y0 - 0.55, FLOOR):
        with g.at(0, 0, 0.13):
            g.blob(0.13, CHALK, rings=8, n=14, rough=0, relief="smooth")
            for t, p in ((-1.4, 0.25), (-2.4, -0.1), (-0.6, -0.15), (-1.6, 0.95), (-1.5, -0.75)):
                with g.at(0.122 * math.cos(p) * math.cos(t), 0.122 * math.cos(p) * math.sin(t), 0.122 * math.sin(p), rz=t + math.pi / 2, rx=p):
                    g.blob((0.04, 0.012, 0.04), NAVY, rings=3, n=6, rough=0)
    for x, y, turn, c in ((-1.95, Y0 - 0.42, 0.3, CORAL), (-1.62, Y0 - 0.4, -0.2, BLUE)):
        with g.at(x, y, FLOOR, rz=turn, rx=-0.12):
            g.box(-0.14, 0.14, -0.06, 0.06, 0, 0.27, g.tint(c, 0.04), r=0.03)
            g.box(-0.145, 0.145, -0.075, 0.0, 0.13, 0.275, g.tint(mix(c, NAVY, 0.15), 0.04), r=0.02)
            for q in (-0.07, 0.07):
                g.box(q - 0.013, q + 0.013, -0.085, -0.06, 0.09, 0.16, SUNNY, r=0.004, kind=METAL)
    g.piece = "bicycle"
    bicycle(g, 4.9, 0.6, FLOOR, -0.35, SEA)
    bench(g, -5.0, 0.35, FLOOR, 0.35, CORAL)


def left_side(g):
    g.zone = 5
    g.piece = "green-house"
    with g.at(-4.0, 1.4, FLOOR, rz=0.28):
        eaves_house(g, 2.0, 1.8, 2.3, 0.8, mix("#9CCFC4", SEA, 0.12), CHALK, cols=7, rows=4)
        door(g, 0.5, 0.56, 1.42, CORAL)
        window(g, -0.4, 0.66, 0.48, 0.58, shut=PLUM, box=TERRA)
        for x in (-0.44, 0.44):
            window(g, x, 1.5, 0.36, 0.46, shut=PLUM)
        chimney(g, -0.5, 1.0, 2.7)
    g.piece = "far-houses"
    for x, y, w, tall, c, trim, style, turn in ((-6.6, 0.6, 2.0, 2.2, mix("#EFA58E", TERRA, 0.2), CHALK, "gable", 0.4), (6.3, 0.9, 2.0, 2.2, mix("#F6D48A", SUNNY, 0.3), CHALK, "eaves", -0.4),
                                               (-3.4, 7.2, 1.9, 2.0, mix(CHALK, "#F3E3D3", 0.5), BLUE, "eaves", 0.12), (-0.6, 11.2, 1.9, 1.9, mix("#F3C5A8", TERRA, 0.2), CHALK, "gable", 0.02), (-5.9, 5.0, 2.0, 2.1, mix("#8FB7DC", BLUE, 0.18), CHALK, "gable", 0.25)):
        with g.at(x, y, ground(x, y) - 0.1, rz=turn):
            g.dense = 0.75
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.6, tall, 0.75, c, trim, cols=7 if style == "eaves" else 4, rows=4)
            window(g, 0.42, 0.62, 0.42, 0.5, shut=CORAL if c is not None and y > 6 else None)
            window(g, 0, 1.45, 0.34, 0.36)
            door(g, -0.42, 0.52, 1.3, SEA, glass=False)
            g.dense = 1.0
    g.arc = 3
    g.piece = "pots"
    pot(g, -2.95, 0.95, FLOOR, 1.6, "round", BLUE)
    g.relabel("far-houses", "far-left", lambda x, y, z: x < 0)


def bandstand(g):
    """Eight thin columns under a roof like a parasol, a lyre on top, a music stand and an empty place for the drum."""
    g.zone = 6
    x, y = STAND
    green = mix(SEA, DEEP, 0.25)
    n, r = 8, 1.12
    with g.at(x, y, TOP):
        g.lathe([(r + 0.14, 0), (r + 0.14, 0.08), (r + 0.06, 0.1), (r + 0.06, 0.46), (r + 0.14, 0.48), (r + 0.14, 0.55), (0, 0.55)], [STONE, STONE, lin(CHALK), STONE, STONE, mix(TIMBER, SAND, 0.4)], n=16, caps=False)
        for i in range(n):
            t = 2 * math.pi * (i + 0.5) / n
            c, s = math.cos(t), math.sin(t)
            with g.at(r * c, r * s, 0.55):
                g.lathe([(0.055, 0), (0.05, 0.1), (0.028, 0.14), (0.026, 1.4), (0.05, 1.48), (0.055, 1.55)], green, n=8, caps=False, kind=METAL)
            t2 = 2 * math.pi * (i + 1.5) / n
            a, b = np.array([r * c, r * s]), np.array([r * math.cos(t2), r * math.sin(t2)])
            open_front = abs(((t + t2) / 2 - 1.5 * math.pi)) < 0.2
            if not open_front:
                g.tube([(*a, 0.95), (*b, 0.95)], 0.02, green, n=5, caps=False, kind=METAL)
                g.tube([(*a, 0.65), (*b, 0.65)], 0.014, green, n=4, caps=False, kind=METAL)
                for k in range(1, 5):
                    p = a + (b - a) * k / 5
                    g.tube([(*p, 0.65), (*p, 0.95)], 0.01, green, n=4, caps=False, kind=METAL)
            # Curved braces under the eaves.
            for q in (0.22, 0.78):
                p = a + (b - a) * q
                e = a if q < 0.5 else b
                g.tube([(*e, 1.75), (*(e + (p - e) * 0.35), 1.96), (*p, 2.06)], 0.014, green, n=4, caps=False, kind=METAL)
        g.piece = "bandstand-roof"
        stripes = 16
        for i in range(stripes):
            t0, t1 = 2 * math.pi * i / stripes, 2 * math.pi * (i + 1) / stripes
            v = []
            for rr, z in ((r + 0.3, 2.04), (r + 0.27, 2.13), (r - 0.12, 2.3), (r * 0.5, 2.55), (0.22, 2.84), (0.09, 3.06)):
                v += [(rr * math.cos(t), rr * math.sin(t), z) for t in (t0, (t0 + t1) / 2, t1)]
            f = [[3 * k + j, 3 * k + j + 1, 3 * k + j + 4, 3 * k + j + 3] for k in range(5) for j in range(2)]
            with g.welded():
                g.add(v, f, g.tint(CORAL if i % 2 else CHALK, 0.03), kind=GLAZE, axis=(0, 0, 1), face=(0, 0, 1))
            with g.at((r + 0.29) * math.cos((t0 + t1) / 2), (r + 0.29) * math.sin((t0 + t1) / 2), 2.08, rz=(t0 + t1) / 2 + math.pi / 2):
                w = 0.27
                cut(g, [(-w, 0.03), (w, 0.03), (w, -0.03), (w * 0.6, -0.12), (0, -0.155), (-w * 0.6, -0.12), (-w, -0.03)], CORAL if i % 2 else CHALK, -0.014, 0.014, r=0.006, kind=GLAZE)
        g.lathe([(0, 2.02), (r + 0.26, 2.05)], mix(CHALK, SAND, 0.3), n=16, caps=False)
        g.lathe([(0.1, 3.04), (0.05, 3.12), (0.08, 3.18), (0, 3.24)], SUNNY, n=12, caps=False, kind=METAL)
        for s in (-1, 1):
            g.tube([(0, 0, 3.22), (s * 0.12, 0, 3.27), (s * 0.13, 0, 3.4), (s * 0.07, 0, 3.5), (s * 0.12, 0, 3.58)], 0.02, SUNNY, n=6, kind=METAL)
        g.tube([(-0.1, 0, 3.46), (0.1, 0, 3.46)], 0.014, SUNNY, n=5, kind=METAL)
        for q in (-0.03, 0.03):
            g.tube([(q, 0, 3.24), (q, 0, 3.46)], 0.007, SUNNY, n=4, caps=False, kind=METAL)
        # Inside: a music stand, a stool, a tuba.
        g.piece = "instruments"
        with g.at(-0.15, -0.55, 0.55):
            g.tube([(0, 0, 0), (0, 0, 0.62)], 0.014, IRON, n=5, kind=METAL)
            with g.at(0, 0, 0.7, rx=-0.35):
                g.box(-0.17, 0.17, -0.012, 0.012, -0.1, 0.12, CHALK, r=0.008)
        with g.at(0.4, -0.35, 0.55):
            g.lathe([(0.13, 0.3), (0.14, 0.34), (0, 0.35)], CORAL, n=12, caps=False, kind=WOOD)
            for t in (0.5, 2.6, 4.7):
                g.tube([(0.13 * math.cos(t), 0.13 * math.sin(t), 0), (0.08 * math.cos(t), 0.08 * math.sin(t), 0.31)], 0.015, TIMBER, n=5, caps=False, kind=WOOD)
        with g.at(-0.5, -0.1, 0.55, ry=-0.2):
            g.tube([(0.1, 0, 0.12), (0.0, 0, 0.05), (-0.1, 0, 0.12), (-0.11, 0, 0.35), (-0.1, 0, 0.5)], [0.035, 0.045, 0.05, 0.065, 0.08], SUNNY, n=9, caps=False, kind=METAL)
            with g.at(-0.1, 0, 0.5):
                g.lathe([(0.08, 0), (0.1, 0.1), (0.17, 0.2), (0.2, 0.22), (0.15, 0.19), (0.05, 0.05)], SUNNY, n=14, caps=False, kind=METAL)
            g.tube([(0.1, 0, 0.12), (0.11, 0, 0.42), (0.05, -0.05, 0.5)], [0.03, 0.022, 0.014], SUNNY, n=7, kind=METAL)


def hill(g):
    g.zone = 7
    grass, dune = mix(LEAF, SAND, 0.25), mix(SAND, "#D9BE86", 0.4)
    g.dense = 0.6
    paint = lambda x, y, z: mix(dune, grass, smooth(-0.4, 0.5, kit.noise([(x, y, 3)], 0.5, 2)[0] + 0.4))
    xs = [-20, -15, -11, -8.5, -6.5, -5, -3.8, -2.7]
    # Under the edge of the steps, so that no light comes through.
    side = np.array([1.5, 1.95, 2.6, 3.4, 4.2, 5, 6, 7, 8])
    g.grid(lambda u, v: (2.1 + 0.27 * u, v, ground(2.35, v) - 0.3 * (1 - u)), 1, side, paint, relief="sand")
    for a, b in ((xs, [1.1, 1.5, 1.95, 2.6, 3.4, 4.2, 5, 6, 7, 8]), ([2.35, 3.2, 4.2, 5.4, 7, 9, 12, 16, 20], [1.1, 1.5, 1.95, 2.6, 3.4, 4.2, 5, 6, 7, 8]), ([-2.7, -1.6, -0.5, 0.8], [4.35, 5, 6, 7, 8]),
                 (xs + [-1.6, -0.5, 0.8, 2, 3.2, 4.4, 5.6, 7, 9, 12, 16, 20], [8, 9, 10, 11, 12, 13.5, 16, 19, 22])):
        g.grid(lambda u, v: (u, v, ground(u, v)), np.array(a, float), np.array(b, float), paint, relief="sand")
    g.dense = 1.0
    for px, py, tall, kind in ((-1.4, 6.6, 1.7, "cypress"), (-2.2, 9.6, 2.4, "pine"), (3.9, 11.0, 2.4, "pine"), (0.5, 12.6, 1.9, "cypress"), (-5.0, 8.6, 2.3, "pine"), (6.4, 7.0, 2.2, "pine"), (-0.4, 7.2, 1.3, "cypress"), (5.9, 10.2, 1.9, "cypress")):
        z = ground(px, py)
        pine(g, px, py, z, tall, g.rng.uniform(-0.12, 0.12)) if kind == "pine" else cypress(g, px, py, z, tall)
    for px, py, s in ((0.3, 6.2, 0.36), (2.75, 3.2, 0.3), (2.8, 6.2, 0.36), (-3.1, 4.6, 0.4), (3.2, 9.6, 0.36), (0.0, 9.4, 0.36), (-7.6, 3.6, 0.5), (7.2, 3.6, 0.5)):
        shrub(g, px, py, ground(px, py), s, rings=4, n=8)


# ---- what moves or comes back ------------------------------------------------------------------

def chalk():
    """What the children drew: a boat on waves, a sun, a fish, a house."""
    g = Geo("chalk", 51)
    mid = (X0 + X1) / 2
    where = (mid, Y1 - 0.055, INSIDE + 0.78)
    line = lambda pts, c, r=0.011: g.tube([(a, 0, b) for a, b in pts], r, c, n=4, caps=False)
    with g.at(*where):
        line([(-0.78, 0.34), (-0.7, 0.24), (-0.42, 0.24), (-0.32, 0.34), (-0.78, 0.34)], CHALK)
        line([(-0.55, 0.34), (-0.55, 0.72), (-0.34, 0.42), (-0.55, 0.42)], CHALK)
        line([(-0.85 + 0.05 * i, 0.17 + 0.022 * math.sin(i * 1.4)) for i in range(15)], mix(SEA, CHALK, 0.35))
        ring = [(0.62 + 0.1 * math.cos(t), 0.76 + 0.1 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 15)]
        line(ring, SUNNY, 0.013)
        for i in range(8):
            t = 2 * math.pi * i / 8
            line([(0.62 + 0.14 * math.cos(t), 0.76 + 0.14 * math.sin(t)), (0.62 + 0.2 * math.cos(t), 0.76 + 0.2 * math.sin(t))], SUNNY)
        fish_ = [(0.0 + 0.17 * math.cos(t), 0.42 + 0.085 * math.sin(t)) for t in np.linspace(0.35, 2 * math.pi - 0.35, 13)]
        line(fish_ + [(0.27, 0.5), (0.27, 0.34), fish_[0]], CORAL)
        line([(-0.09, 0.44), (-0.075, 0.45)], CHALK, 0.012)
        line([(0.45, 0.12), (0.45, 0.32), (0.6, 0.45), (0.75, 0.32), (0.75, 0.12), (0.45, 0.12)], mix("#F6A9A0", CHALK, 0.2))
        line([(0.57, 0.12), (0.57, 0.25), (0.64, 0.25), (0.64, 0.12)], CHALK)
        line([(-0.15 + 0.06 * i, 0.72 + 0.1 * (i % 2)) for i in range(6)], mix(BLUE, CHALK, 0.55))
    return Mesh(g, hand=0, pivot=where, rays=0)


def drum():
    """The drum the band was looking for."""
    g = Geo("drum", 52)
    where = (STAND[0] + 0.18, STAND[1] - 0.8, TOP + 0.55)
    with g.at(*where):
        with g.at(0, 0, 0.27, rx=math.pi / 2 - 0.12):
            g.lathe([(0.24, -0.13), (0.25, -0.1), (0.25, 0.1), (0.24, 0.13)], [SUNNY, CORAL, SUNNY], n=20, caps=False, kind=GLAZE)
            g.lathe([(0.235, 0.12), (0.2, 0.135), (0, 0.14)], CHALK, n=20, caps=False)
            for i in range(10):
                t0, t1 = 2 * math.pi * i / 10, 2 * math.pi * (i + 0.5) / 10
                g.tube([(0.257 * math.cos(t0), 0.257 * math.sin(t0), 0.1), (0.257 * math.cos(t1), 0.257 * math.sin(t1), -0.1)], 0.008, CHALK, n=4, caps=False)
    return Mesh(g, hand=0, pivot=where, rays=16)


def bell():
    g = Geo("bell", 53)
    where = ((X0 + X1) / 2, Y0 + 0.08, INSIDE + HIGH + 1.15 + 0.76)
    with g.at(*where):
        g.lathe([(0.17, -0.4), (0.165, -0.37), (0.12, -0.28), (0.1, -0.14), (0.06, -0.06), (0, -0.04)], SUNNY, n=16, caps=False, kind=METAL)
        g.lathe([(0, -0.39), (0.16, -0.395)], mix(SUNNY, NAVY, 0.5), n=14, caps=False, kind=METAL)
        with g.at(0, 0, -0.42):
            g.blob(0.035, NAVY, rings=4, n=7, rough=0, kind=METAL)
        g.tube([(0, 0, -0.06), (0, 0, 0.02)], 0.018, IRON, n=5, kind=METAL)
    return Mesh(g, hand=0, pivot=where, rays=0)


LAMPS = ((-2.2, 0.3, FLOOR, True), (2.25, 0.75, FLOOR, True), (0.55, 7.2, TOP, False), (3.05, 7.3, TOP, False))


def parts():
    out = [("chalk", chalk(), None), ("drum", drum(), None), ("bell", bell(), None)]
    for i, (x, y, z, near) in enumerate(LAMPS):
        out.append((f"lamp-{i + 1}", hp.lamp_post(i, x, y, z, near), None))
    out.append(("bunting", hp.bunting((0.55, 7.2, TOP + 1.86), (3.05, 7.3, TOP + 1.86), 9, 0.25), None))
    out.append(("laundry", hp.laundry((0.9, 2.2, 3.02), (2.85, 3.0, 3.1)), None))
    book = [(-0.22, 0.13), (-0.04, 0.1), (0.0, 0.12), (0.04, 0.1), (0.22, 0.13), (0.22, -0.13), (0.04, -0.16), (0.0, -0.14), (-0.04, -0.16), (-0.22, -0.13)]
    out.append(("sign-1", board_sign("sign-1", X1 + 0.18, Y0 + 0.02, FLOOR + 2.0, book, CORAL, 1, 61), None))
    out.append(("sign-2", board_sign("sign-2", 2.55, 1.85, FLOOR + 2.05, oval(0.21, 0.15, 20), SEA, -1, 62), None))
    out += hp.gull("gull-1", (-1.2, 5.0, 5.9), 0.8) + hp.gull("gull-2", (0.3, 8.0, 7.2), -0.7)
    out.append(("flag", pennant("flag", (X0 - 0.02, Y0 + 0.1, INSIDE + HIGH + 0.15), SEA), None))
    return out


T = FLOOR + 0.725
SPOTS = {
    "spot-a": Spot((0.72, -0.95, FLOOR), 0.3), "spot-b": Spot((1.5, -0.5, FLOOR), 0.1),
    **slots(TABLE[0], TABLE[1] + 0.21, T), "tray": Spot((TABLE[0], TABLE[1] - 0.45, T)),
    "find-1": Spot((-1.12, -3.2, FLOOR), size=0.34),
    "find-2": Spot((1.3, -2.3, FLOOR), size=0.34),
    "find-3": Spot((0.2, -2.78, FLOOR), size=0.34),
    "find-4": Spot((-1.84, -1.1, FLOOR), size=0.34),
    "find-5": Spot((1.28, -0.96, FLOOR), size=0.34),
    "find-6": Spot((-0.04, 2.26, INSIDE + 0.487), size=0.44),
    "find-7": Spot((-1.48, 3.1, INSIDE + 0.487), size=0.47),
    "find-8": Spot((-2.28, Y1 - 0.2, INSIDE + 0.62), size=0.36),
    "find-9": Spot((1.88, 4.4, FLOOR + 1.11), size=0.46),
    "find-10": Spot((1.28, 8.14, TOP + 0.55), size=0.56),
}
SHOTS = {
    "wide": (shot((0.0, 0.3, 2.45), 11.8, 0, 8.5), shot((0.3, 0.3, 2.15), 11.0, 2, 8)),
    "talk": (shot((0.85, -0.9, 1.2), 5.0, 14, 9), shot((1.0, -0.8, 1.3), 5.2, 12, 8)),
    "table": (shot((TABLE[0], TABLE[1] + 0.05, 1.32), 4.9, 0, 32), shot((TABLE[0] + 0.1, TABLE[1] + 0.1, 1.45), 4.8, 0, 27)),
}


def lamps():
    out = [((x, y, z + 2.08), 1.0) for x, y, z, _ in LAMPS]
    mid = (X0 + X1) / 2
    out += [((mid - 0.6, Y0 + 1.0, INSIDE + 2.0), 0.8), ((mid + 0.7, Y0 + 1.6, INSIDE + 2.0), 0.6), ((STAND[0], STAND[1], TOP + 1.9), 0.8), ((3.1, 1.5, FLOOR + 1.3), 0.35), ((3.1, 4.2, 2.6), 0.35), ((-3.6, 0.95, FLOOR + 1.3), 0.35)]
    return out


if __name__ == "__main__":
    run(Place("school", ZONES, [street, front_table, school, classroom, right_side, morning, left_side, bandstand, hill], parts, SPOTS, SHOTS, lamps(),
              people=("lia", "marta"), fill=(((-0.95, 1.9, 2.85), (-0.95, 3.7, 1.3), 2.2, 0.95),)))
