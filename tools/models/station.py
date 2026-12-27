# SPDX-License-Identifier: Apache-2.0
"""The square: the station with its slow clock, a fountain, a ticket kiosk, street signs, and Nuno's bus that floats.

    blender -b --factory-startup -P tools/models/station.py -- [out=DIR] [samples=N] [size=N] [view=NAME,...]
"""
import math
import os
import sys
from contextlib import nullcontext

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import harbour as h  # noqa: E402
import harbour_parts as hp  # noqa: E402
import kit  # noqa: E402
from kit import BLUE, CHALK, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, Geo, Mesh, Spot, lin, mix  # noqa: E402
from place import Place, run, slots  # noqa: E402
from stalls import *  # noqa: E402,F403
from town import IRON, PANE, ROOFS, ROPE, STONE, STONE_DARK, chimney, crate, door, eaves_house, flowers, gable_house, pot, smooth, wall_tiles, window  # noqa: E402

ZONES = ["paving", "quay", "table", "kiosk", "fountain", "station", "houses", "hill"]
# The canal in front, and a landing for the bus at the right.
FRONT, EAST = -2.2, 5.2
TABLE = (-0.5, -0.75)
KIOSK = (-2.05, 1.25)
FOUNTAIN = (-0.12, 2.75)
HALL = (0.0, 6.6)
BUS = (2.3, -3.45, 0.02)


def ground(x, y):
    up = 1.5 * smooth(8, 14, y) * (0.6 + 0.4 * smooth(-3, 5, x))
    lump = 0.12 * kit.noise([(x, y, 0)], 0.5, 9)[0] * smooth(8, 10, y)
    return FLOOR + up + lump - smooth(14, 20, y) * 1.5


def paving(g):
    g.zone = 0
    cobble = mix("#C9B8A6", CHALK, 0.12)
    g.dense = 1.35
    waves(g, -3.2, 3.6, FRONT + 0.35, 0.9, FLOOR, pitch=0.66, swing=0.2, period=1.36, sharp=True)
    g.dense = 1.0
    g.piece = "paving-far"
    # Round the fountain the stones lie in rings.
    x0, y0 = FOUNTAIN
    n = 36
    rings = [0.0, 1.0, 1.25, 1.5, 1.75]
    for k in range(1, len(rings) - 1):
        v, f = [], []
        for r in (rings[k], rings[k + 1]):
            v += [(x0 + r * math.cos(2 * math.pi * i / n), y0 + r * math.sin(2 * math.pi * i / n), FLOOR + 0.004) for i in range(n)]
        f = [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)]
        g.add(v, f, (BLACK_STONE, WHITE_STONE)[k % 2 == 0], relief="setts", axis=(0, 0, 1), face=(0, 0, 1))
    g.grid(lambda u, v: (-3.2 + 6.8 * u, 0.86 + 5.94 * v, FLOOR - 0.008), 8, 7, WHITE_STONE, relief="setts")
    for x0, x1, m in ((-11, -3.12, 5), (3.52, 11, 5)):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, FRONT + 0.35 + (9 - FRONT) * v, FLOOR - 0.012), m, 7, cobble, relief="cobble")


def quay(g):
    g.zone = 1
    h.wall(g, -8, 8, FRONT)
    mortar = lin("#7F736A")
    g.add([(-8, FRONT + 0.1, -0.1), (8, FRONT + 0.1, -0.1), (8, FRONT + 0.1, FLOOR - 0.03), (-8, FRONT + 0.1, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(0, -1, 0))
    g.add([(-8, FRONT, FLOOR - 0.03), (8, FRONT, FLOOR - 0.03), (8, FRONT + 0.4, FLOOR - 0.03), (-8, FRONT + 0.4, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(0, 0, 1))
    # A strip below the edges of the capstones and the paving. It is finely divided to follow the uneven ground.
    g.grid(lambda u, v: (-8 + 16 * u, FRONT + 0.18 + 0.4 * v, FLOOR - 0.014), 54, 2, mortar, face=(0, 0, 1))
    g.box(-8, 8, FRONT + 0.012, FRONT + 0.3, -0.5, 0.04, mix(STONE_DARK, DEEP, 0.35), r=0.02, skip="-z+y", relief="rock")
    for x, n in ((-1.75, 14), (3.5, 12), (-5.0, 10)):
        with g.at(x, FRONT + 0.25, FLOOR):
            g.lathe([(0.12, 0), (0.1, 0.05), (0.075, 0.12), (0.075, 0.2), (0.125, 0.25), (0.12, 0.31), (0.09, 0.335), (0.045, 0.35), (0, 0.353)], IRON, n=n, caps=False, kind=METAL)
    # The stop: a post with a round plate, a bench and a timetable in a frame.
    g.piece = "bus-stop"
    with g.at(1.72, FRONT + 0.75, FLOOR):
        g.lathe([(0.13, 0), (0.12, 0.05), (0.04, 0.09), (0.032, 1.95), (0.032, 2.02), (0.05, 2.06), (0, 2.07)], IRON, n=12, caps=False, kind=METAL)
        with g.at(0, -0.04, 1.72):
            cut(g, oval(0.2, 0.2, 22), CORAL, -0.03, 0.02, r=0.01, back=True, kind=GLAZE)
            cut(g, oval(0.15, 0.15, 20), CHALK, -0.038, 0.0, r=0.006, kind=GLAZE)
            bus_mark(g)
        with g.at(0, -0.05, 2.2):
            clock_face(g, 0.15, 10, 10, CORAL)
        g.box(-0.2, 0.2, -0.06, -0.02, 0.72, 1.3, mix(NAVY, BLUE, 0.3), r=0.015, kind=GLAZE)
        g.box(-0.165, 0.165, -0.07, -0.05, 0.75, 1.27, CHALK, r=0.006, skip="+y")
        for i in range(6):
            g.box(-0.14, -0.03, -0.077, -0.065, 1.2 - 0.078 * i, 1.22 - 0.078 * i, mix(NAVY, CHALK, 0.35), r=0.004, skip="+y")
            g.box(0.02, 0.02 + (0.12, 0.09, 0.11)[i % 3], -0.077, -0.065, 1.2 - 0.078 * i, 1.22 - 0.078 * i, (CORAL, SEA, BLUE)[i % 3], r=0.004, skip="+y")


def bus_mark(g):
    """A small bus on the plate of the stop."""
    g.box(-0.085, 0.085, -0.05, -0.034, -0.045, 0.055, BLUE, r=0.012, skip="+y", kind=GLAZE)
    for i in range(3):
        g.box(-0.07 + 0.05 * i, -0.03 + 0.05 * i, -0.055, -0.045, 0.0, 0.035, CHALK, r=0.004, skip="+y", kind=GLAZE)
    for x in (-0.045, 0.045):
        with g.at(x, -0.05, -0.05, rx=math.pi / 2):
            g.lathe([(0.022, -0.005), (0.02, 0.006), (0, 0.008)], NAVY, n=9, caps=False, kind=GLAZE)


def front_table(g):
    """The desk of the ticket kiosk, with a brass rail behind."""
    g.zone = 2
    with g.at(*TABLE, FLOOR):
        green = mix(SEA, DEEP, 0.45)
        table(g, color=mix(TIMBER, SAND, 0.3), legs=green)
        g.box(-0.93, 0.93, -0.7, 0.6, 0.02, 0.1, g.tint(green, 0.04), r=0.02, skip="-z", kind=WOOD, relief="woodx")
        n = 7
        for i in range(n):
            a = -0.88 + 1.76 * i / n
            g.box(a + 0.006, a + 1.76 / n - 0.006, -0.66, -0.62, 0.1, 0.62, g.tint(green, 0.05), r=0.012, skip="+y-z", kind=WOOD, relief="woodz")
        for s in (-1, 1):
            for i in range(4):
                b = -0.6 + 0.3 * i
                X = sorted((s * 0.87, s * 0.83))
                g.box(*X, b + 0.006, b + 0.294, 0.1, 0.62, g.tint(green, 0.05), r=0.012, skip="-z" + ("-x" if s > 0 else "+x"), kind=WOOD, relief="woodz")
        for i in range(3):
            with g.at(-0.58 + 0.58 * i, -0.665, 0.36):
                cut(g, oval(0.17, 0.12, 16), mix(green, CHALK, 0.25), -0.015, 0.0, r=0.01, kind=WOOD)


def kiosk(g):
    """Eight sides, a counter, a scalloped roof like an onion."""
    g.zone = 3
    x, y = KIOSK
    green, pale = mix(SEA, DEEP, 0.4), mix(SEA, CHALK, 0.25)
    n, r = 8, 0.72
    ring = lambda r, z, k=0.5: [(r * math.cos(2 * math.pi * (i + k) / n), r * math.sin(2 * math.pi * (i + k) / n), z) for i in range(n)]
    with g.at(x, y, FLOOR, rz=0.25):
        g.lathe([(0.86, 0), (0.86, 0.07), (0.8, 0.09)], STONE, n=8, caps=False)
        for i in range(n):
            t = 2 * math.pi * i / n
            with g.at(rz=t + math.pi / 2):
                half = r * math.tan(math.pi / n)
                deep = -r * math.cos(math.pi / n) * 1.08
                g.box(-half, half, deep, deep + 0.06, 0.0, 0.95, g.tint(green, 0.04), r=0.015, skip="+y-z", kind=WOOD, relief="woodz")
                g.box(-half * 0.7, half * 0.7, deep - 0.015, deep + 0.02, 0.2, 0.82, g.tint(pale, 0.04), r=0.012, skip="+y", kind=WOOD, relief="woodz")
                g.box(-half * 1.12, half * 1.12, deep - 0.12, deep + 0.05, 0.95, 1.0, mix(TIMBER, SAND, 0.3), r=0.015, skip="", kind=WOOD, relief="woodx")
                front = math.cos(t + math.pi / 2 + 0.25 - 0.3) > 0.55
                if not front:
                    g.add([(-half * 0.9, deep + 0.05, 1.0), (half * 0.9, deep + 0.05, 1.0), (half * 0.9, deep + 0.05, 1.75), (-half * 0.9, deep + 0.05, 1.75)], [[0, 1, 2, 3]], mix(PANE, "#8FC3C9", 0.3), kind=GLASS, glow=0.8, relief="smooth", face=(0, -1, 0))
                g.box(-half, half, deep, deep + 0.06, 1.72, 1.92, g.tint(green, 0.04), r=0.015, skip="+y", kind=WOOD, relief="woodx")
                g.tube([(-half, deep + 0.03, 0.98), (-half, deep + 0.03, 1.75)], 0.03, green, n=6, caps=False, kind=WOOD)
        # Inside: a back with bottles and papers.
        g.piece = "kiosk-goods"
        g.lathe([(0.24, 0.9), (0.24, 1.75)], mix(SUNNY, CHALK, 0.35), n=10, caps=False, glow=0.5)
        for z in (1.0, 1.36):
            g.lathe([(0.2, z - 0.02), (0.44, z - 0.02), (0.45, z), (0.2, z + 0.005)], mix(TIMBER, SAND, 0.3), n=14, caps=False, kind=WOOD)
            for i in range(9):
                t = math.pi * (0.98 + 1.0 * i / 8) - 0.1
                c = (CORAL, SUNNY, SEA, CHALK, PLUM, BLUE, LEAF)[(i * 3 + int(z * 9)) % 7]
                with g.at(0.37 * math.cos(t), 0.37 * math.sin(t), z, rz=t + math.pi / 2):
                    if i % 3 == 2:
                        g.box(-0.05, 0.05, -0.012, 0.03, 0.0, 0.2, g.tint(c, 0.05), r=0.008, skip="-z")
                    else:
                        g.lathe([(0.045, 0), (0.048, 0.1), (0.04, 0.13), (0.018, 0.16), (0.02, 0.22), (0, 0.225)] if i % 3 else [(0.055, 0), (0.06, 0.09), (0.05, 0.12), (0.054, 0.15), (0, 0.16)], g.tint(c, 0.05), n=8, caps=False, kind=GLAZE)
        g.piece = "kiosk-roof"
        g.lathe([(0.98, 1.9), (1.0, 1.95), (0.86, 2.06), (0.66, 2.16), (0.44, 2.34), (0.3, 2.5), (0.2, 2.56), (0.22, 2.62), (0.1, 2.72), (0.03, 2.86), (0, 2.98)], CORAL, n=16, caps=False, kind=GLAZE)
        g.lathe([(0.64, 1.88), (0.98, 1.9)], mix(CORAL, NAVY, 0.3), n=16, caps=False)
        for i in range(16):
            t = 2 * math.pi * (i + 0.5) / 16
            with g.at(0.985 * math.cos(t), 0.985 * math.sin(t), 1.93, rz=t + math.pi / 2):
                w = 0.19
                cut(g, [(-w, 0.03), (w, 0.03), (w, -0.02), (w * 0.6, -0.1), (0, -0.13), (-w * 0.6, -0.1), (-w, -0.02)], CHALK if i % 2 else CORAL, -0.012, 0.012, r=0.006, kind=GLAZE)
        with g.at(0, 0, 3.0):
            g.blob(0.05, SUNNY, rings=5, n=9, rough=0, kind=METAL)


def fountain(g):
    """Two bowls and a leaping fish, blue tiles round the pool."""
    g.zone = 4
    x, y = FOUNTAIN
    wet = mix(SEA, "#8FE0D0", 0.5)
    with g.at(x, y, FLOOR):
        g.lathe([(1.0, 0), (1.0, 0.06), (0.94, 0.08)], STONE, n=28, caps=False)
        g.lathe([(0.9, 0.06), (0.9, 0.34)], mix(BLUE, CHALK, 0.1), n=28, caps=False, kind=GLAZE)
        n = 20
        for i in range(n):
            t = 2 * math.pi * i / n
            if math.sin(t) < 0.35:
                with g.at(0.9 * math.cos(t), 0.9 * math.sin(t), 0.2, rz=t + math.pi / 2):
                    cut(g, [(-0.1, 0), (0, -0.1), (0.1, 0), (0, 0.1)], g.tint(CHALK, 0.03), -0.012, 0.0, r=0.006, kind=GLAZE)
        g.lathe([(0.9, 0.33), (0.98, 0.36), (0.98, 0.42), (0.9, 0.45), (0.8, 0.44), (0.78, 0.3)], g.tint(STONE, 0.03), n=28, caps=False)
        g.lathe([(0.8, 0.33), (0.3, 0.345), (0, 0.345)], wet, n=24, caps=False, kind=GLASS, relief="smooth")
        g.lathe([(0.2, 0.3), (0.14, 0.4), (0.1, 0.62), (0.13, 0.74), (0.3, 0.84), (0.5, 0.93), (0.52, 0.98), (0.47, 0.98), (0.4, 0.93)], STONE, n=20, caps=False)
        g.lathe([(0.45, 0.955), (0.1, 0.96)], wet, n=18, caps=False, kind=GLASS, relief="smooth")
        g.lathe([(0.12, 0.9), (0.08, 1.1), (0.12, 1.16), (0.06, 1.2)], STONE, n=14, caps=False)
        # A fish that stands on its tail.
        bend = lambda t: (0.13 * math.sin(2.6 * t) - 0.02, 0, 1.16 + 0.62 * t)
        ts = np.linspace(0, 1, 9)
        g.tube([bend(t) for t in ts], [0.03, 0.045, 0.075, 0.105, 0.12, 0.12, 0.1, 0.07, 0.03], mix(SEA, CHALK, 0.15), n=11, kind=GLAZE, relief="smooth")
        for a, b in (((-0.02, 1.2), (-0.17, 1.06)), ((0.0, 1.2), (0.15, 1.08))):
            cut(g, [a, (b[0], b[1] + 0.1), b, ((a[0] + b[0]) / 2, b[1] + 0.02)], SUNNY, -0.02, 0.02, r=0.01, back=True, kind=GLAZE)
        cut(g, [(0.2, 1.42), (0.34, 1.52), (0.31, 1.64), (0.2, 1.62)], SUNNY, -0.015, 0.015, r=0.008, back=True, kind=GLAZE)
        for s in (-1, 1):
            with g.at(0.055, s * 0.085, 1.68):
                g.blob(0.028, CHALK, rings=4, n=8, rough=0, kind=GLAZE)
                with g.at(0, s * 0.018, 0):
                    g.blob(0.016, NAVY, rings=3, n=7, rough=0, kind=GLAZE)


def clock_face(g, r, hour, minute, rim=NAVY, glow=0.7):
    """Marks and hands, no digits. Facing -Y."""
    with g.at(rx=math.pi / 2):
        g.lathe([(r * 1.16, -0.05), (r * 1.18, 0.05), (r * 1.08, 0.09), (r, 0.075)], rim, n=30, caps=False, kind=GLAZE)
        g.lathe([(r * 1.02, 0.05), (r * 0.5, 0.055), (0, 0.056)], mix(CHALK, SUNNY, 0.12), n=30, caps=False, glow=glow, kind=GLAZE)
    for i in range(12):
        with g.at(0, -0.055, 0, ry=2 * math.pi * i / 12):
            a = 0.045 if i % 3 == 0 else 0.022
            g.box(-r * a, r * a, -0.012, 0, r * (0.74 if i % 3 == 0 else 0.8), r * 0.92, NAVY, r=0.004, skip="+y")
    if hour is not None:
        for turn, long, wide in ((2 * math.pi * (hour + minute / 60) / 12, 0.5, 0.055), (2 * math.pi * minute / 60, 0.78, 0.036)):
            with g.at(0, -0.075, 0, ry=turn):
                cut(g, [(-r * wide, -r * 0.14), (r * wide, -r * 0.14), (r * wide * 1.3, r * long * 0.7), (0, r * long), (-r * wide * 1.3, r * long * 0.7)], CORAL if long > 0.6 else NAVY, -0.02, 0.0, r=0.006, kind=GLAZE)


def station(g):
    """The hall: three arches, blue tiles, a canopy with cut wood, and the gable with the clock."""
    g.zone = 5
    x, y = HALL
    cream, blue = mix("#F7E2B8", SUNNY, 0.12), mix(BLUE, CHALK, 0.08)
    with g.at(x, y, FLOOR):
        w, tall = 5.0, 2.5
        g.block(-w / 2, w / 2, 0, 2.2, -0.2, tall, cream, r=0.07, div=(6, 1, 3), skip="-z+z", relief="plaster")
        g.piece = "station-doors"
        wall_tiles(g, -w / 2 + 0.05, w / 2 - 0.05, 0.05, 0.62, gaps=((-0.55, 0.55, 2), (-1.95, -1.05, 0.5), (1.05, 1.95, 0.5)), size=0.2)
        # The middle door stands open: rails and light behind.
        with g.at(0, -0.02, 0):
            g.ring(0.92, 1.85, 0.12, 0.09, CHALK, top=0.46)
            t = np.linspace(0, math.pi, 11)
            v = [(-0.46, -0.012, 0), (0.46, -0.012, 0)] + [(0.46 * math.cos(a), -0.012, 1.39 + 0.46 * math.sin(a)) for a in t]
            c = np.array([mix(SUNNY, "#C96A3C", 0.45) if p[2] < 0.5 else mix(SUNNY, CHALK, 0.4) for p in v])
            g.add(v, [[0, 1, 2]] + [[0, i, i + 1] for i in range(2, 12)], c, glow=0.9, relief="smooth")
            for s in (-1, 1):
                with g.at(s * 0.46, -0.05, 0, rz=s * 1.05):
                    a, b = sorted((0, -s * 0.44))
                    g.box(a, b, -0.03, 0.02, 0.02, 1.4, g.tint(SEA, 0.04), r=0.014, kind=WOOD, relief="woodz")
        for s in (-1, 1):
            window(g, s * 1.5, 0.72, 0.62, 1.0, arch=0.31, box=TERRA if s < 0 else None)
        g.piece = "station"
        g.box(-w / 2 - 0.08, w / 2 + 0.08, -0.08, 0.1, tall - 0.1, tall + 0.06, CHALK, r=0.03, skip="+y")
        for s in (-1, 1):
            g.box(s * (w / 2 - 0.12) - 0.13, s * (w / 2 - 0.12) + 0.13, -0.06, 0.1, 0, tall - 0.05, CHALK, r=0.03, skip="-z+y")
        # The roof to both sides of the gable.
        g.piece = "hall-roof"
        for a, b, cols in ((-w / 2 - 0.12, -1.02, 7), (1.02, w / 2 + 0.12, 7)):
            g.tiles((a, -0.12, tall + 0.05), (b - a, 0, 0), (0, 1.3, 0.75), cols, 4, ROOFS)
        # The gable: curved shoulders, a round clock.
        g.piece = "gable"
        side = [(1.02, tall), (1.02, tall + 0.72), (0.93, tall + 0.82), (0.8, tall + 0.92), (0.74, tall + 1.08), (0.7, tall + 1.3), (0.6, tall + 1.48), (0.42, tall + 1.6), (0.2, tall + 1.66)]
        outline = side + [(-a, b) for a, b in side[::-1]]
        g.dense = 1.3
        cut(g, outline, cream, -0.12, 0.35, r=0.04, relief="plaster")
        g.dense = 1.0
        g.tube([(a, -0.06, b + 0.02) for a, b in side[1:] + [(-a, b) for a, b in side[:0:-1]]], 0.06, CHALK, n=7)
        for s in (-1, 1):
            with g.at(s * 1.0, -0.05, tall + 0.82):
                g.lathe([(0.075, 0), (0.05, 0.05), (0.09, 0.12), (0.085, 0.2), (0.03, 0.27), (0, 0.29)], CHALK, n=10, caps=False)
        g.piece = "clock"
        with g.at(0, -0.14, tall + 0.86):
            clock_face(g, 0.47, 10, 6)
        # A little bell roof on top.
        g.piece = "gable"
        with g.at(0, 0.1, tall + 1.66):
            for s in (-1, 1):
                g.box(s * 0.17 - 0.035, s * 0.17 + 0.035, -0.05, 0.05, -0.05, 0.42, CHALK, r=0.015, skip="-z")
            g.lathe([(0.3, 0.4), (0.29, 0.45), (0.15, 0.56), (0.04, 0.68), (0.03, 0.75), (0, 0.78)], CORAL, n=12, caps=True, kind=GLAZE)
        # Canopy over the doors, on brackets, with a cut edge.
        g.piece = "canopy"
        g.box(-2.2, 2.2, -0.62, 0.02, 2.02, 2.08, g.tint(blue, 0.03), r=0.02, skip="+y", kind=WOOD, relief="woodx")
        for i in range(22):
            a = -2.2 + 0.2 * i
            cut_at = [(a + 0.004, 2.05), (a + 0.196, 2.05), (a + 0.196, 1.93), (a + 0.1, 1.86), (a + 0.004, 1.93)]
            with g.at(0, -0.6, 0):
                cut(g, cut_at, g.tint(CHALK if i % 2 else blue, 0.03), -0.025, 0.0, r=0.006, kind=WOOD)
        for bx in (-2.1, -0.72, 0.72, 2.1):
            g.tube([(bx, -0.02, 1.5), (bx, -0.2, 1.72), (bx, -0.5, 2.02)], 0.022, IRON, n=5, kind=METAL)
        g.piece = "station"
        g.box(-2.6, 2.6, -0.75, 0, -0.1, 0.06, STONE, r=0.03, skip="+y-z")
        g.piece = "hall-roof"
        chimney(g, -1.8, 1.2, tall + 0.6)
        chimney(g, 1.9, 1.2, tall + 0.6)
    # Platform and the front of a train, for wide screens.
    g.piece = "train"
    with g.at(4.35, 6.2, FLOOR):
        g.box(-1.1, 2.8, -0.2, 2.0, -0.1, 0.16, STONE, r=0.03, skip="-z+y")
        for px in (-0.7, 0.9, 2.5):
            g.tube([(px, 0.1, 0.1), (px, 0.1, 2.0)], 0.045, IRON, n=7, caps=False, kind=METAL)
        g.box(-1.15, 2.85, -0.35, 1.6, 2.0, 2.09, g.tint(blue, 0.03), r=0.02, kind=WOOD, relief="woodx")
        for i in range(20):
            with g.at(-1.15 + 0.2 * i, -0.33, 0):
                cut(g, [(0.004, 2.05), (0.196, 2.05), (0.196, 1.93), (0.1, 1.86), (0.004, 1.93)], g.tint(CHALK if i % 2 else blue, 0.03), -0.025, 0.0, r=0.006, kind=WOOD)
        g.box(0.2, 1.2, 0.35, 0.65, 0.16, 0.5, g.tint(TIMBER, 0.05), r=0.03, skip="-z", kind=WOOD, relief="woodx")


def signs(g):
    """A post with blank arrows for all directions."""
    g.zone = 4
    with g.at(-1.0, 1.55, FLOOR):
        g.piece = "signpost"
        g.lathe([(0.12, 0), (0.11, 0.05), (0.045, 0.1), (0.035, 2.1), (0.055, 2.13), (0.03, 2.2), (0, 2.24)], IRON, n=12, caps=False, kind=METAL)


def waiting(g):
    """Luggage without owners, pigeons, a bench, a bicycle, and beside the big clock a small one that is right."""
    g.zone = 4
    g.piece = "luggage"
    suitcase(g, 1.15, 4.9, FLOOR, 0.5, 0.3, 0.36, CORAL, 0.2)
    suitcase(g, 1.12, 4.9, FLOOR + 0.36, 0.4, 0.26, 0.24, BLUE, -0.15)
    suitcase(g, 1.55, 4.8, FLOOR, 0.3, 0.22, 0.44, mix(TIMBER, SAND, 0.3), -0.3)
    with g.at(1.12, 4.9, FLOOR + 0.6):
        g.lathe([(0.13, 0), (0.145, 0.01), (0.13, 0.022), (0.085, 0.026), (0.08, 0.1), (0.05, 0.12), (0, 0.122)], SUNNY, n=14, caps=False)
        g.lathe([(0.087, 0.024), (0.085, 0.052)], NAVY, n=14, caps=False)
    g.piece = "pigeons"
    for x, y, z, turn, peck in ((-0.35, 0.55, FLOOR, 0.9, True), (0.05, 0.3, FLOOR, -0.7, False), (-0.7, 0.75, FLOOR, 2.3, True), (FOUNTAIN[0] + 0.62, FOUNTAIN[1] - 0.62, FLOOR + 0.45, 0.9, False),
                                (-0.42, 6.55, FLOOR + 4.06, 0.5, False), (1.75, 6.4, FLOOR + 2.55, -0.4, False), (-1.55, 3.9, FLOOR, 1.7, True)):
        # The one on the rim of the fountain pecks in the game.
        with g.lifted("pigeon", x, y, z, whole=True) if x > FOUNTAIN[0] and z == FLOOR + 0.45 else nullcontext():
            pigeon(g, x, y, z, turn, 0.95, peck)
    g.piece = "benches"
    bench(g, -3.55, 0.6, FLOOR, 0.35, SEA)
    g.piece = "luggage"
    suitcase(g, -3.1, 0.75, FLOOR, 0.36, 0.2, 0.3, PLUM, 0.5)
    g.piece = "bicycle"
    bicycle(g, 3.45, 1.55, FLOOR, 0.12, CORAL)
    g.piece = "benches"
    bench(g, 4.6, 0.3, FLOOR, -0.35, CORAL)
    # Coffee under a sunshade, and a pillar for letters.
    g.piece = "coffee"
    for x, y, c in ((-4.75, -0.75, (SUNNY, CHALK)), (-6.3, 0.4, (CORAL, CHALK))):
        parasol(g, x, y, FLOOR, 0.85, c, pole=1.75, belly=0.42)
        with g.at(x, y, FLOOR):
            g.lathe([(0.24, 0), (0.22, 0.04), (0.04, 0.08), (0.035, 0.6), (0.36, 0.64), (0.38, 0.665), (0.36, 0.68), (0, 0.68)], CHALK, n=18, caps=False, kind=METAL)
            for k in (-0.12, 0.14):
                with g.at(k, -0.12, 0.68):
                    g.lathe([(0.055, 0), (0.06, 0.008), (0.028, 0.01), (0.042, 0.05), (0.036, 0.05), (0, 0.04)], (BLUE, CORAL)[k > 0], n=10, caps=False, kind=GLAZE)
            for s, turn in ((-1, -1.5), (1, 1.5)):
                with g.at(s * 0.62, 0.02, 0, rz=turn):
                    g.lathe([(0.17, 0.4), (0.18, 0.42), (0.17, 0.44), (0, 0.445)], SEA, n=12, caps=False, kind=WOOD)
                    for t in (0.8, 2.3, 3.9, 5.5):
                        g.tube([(0.17 * math.cos(t), 0.17 * math.sin(t), 0), (0.13 * math.cos(t), 0.13 * math.sin(t), 0.41)], 0.014, IRON, n=5, caps=False, kind=METAL)
                    g.tube([(0.16 * math.cos(t), 0.16 * math.sin(t), 0.42 + 0.36 * math.sin(t)) for t in np.linspace(0, math.pi, 8)], 0.014, IRON, n=5, caps=False, kind=METAL)
    g.piece = "letter-box"
    with g.at(4.0, -1.0, FLOOR):
        g.lathe([(0.25, 0), (0.24, 0.1), (0.2, 0.12), (0.2, 0.95), (0.25, 0.98), (0.25, 1.04), (0.17, 1.12), (0, 1.17)], [NAVY, NAVY] + [CORAL] * 5, n=20, caps=False, kind=GLAZE)
        g.box(-0.1, 0.1, -0.215, -0.17, 0.78, 0.82, NAVY, r=0.01, skip="+y")
        g.box(-0.11, 0.11, -0.21, -0.17, 0.42, 0.66, CHALK, r=0.012, skip="+y")
    # The newspapers and postcards of the kiosk.
    g.piece = "postcards"
    with g.at(-1.25, 0.75, FLOOR, rz=0.35):
        g.tube([(0, 0, 0), (0, 0, 1.2)], 0.018, IRON, n=6, kind=METAL)
        g.lathe([(0.16, 0), (0.15, 0.03), (0.03, 0.05)], IRON, n=10, caps=False, kind=METAL)
        for k in range(3):
            for i in range(4):
                with g.at(0, 0, 0.42 + 0.27 * k, rz=i * math.pi / 2 + 0.4 * k):
                    g.box(-0.085, 0.085, -0.115, -0.1, -0.075, 0.075, g.tint((CORAL, SUNNY, SEA, CHALK, BLUE, "#F6A9A0")[(i + k * 2) % 6], 0.04), r=0.005)
    # The nose of the train.
    g.zone = 5
    g.piece = "train"
    with g.at(6.0, 7.1, FLOOR + 0.1, rz=-0.25):
        cream = mix(CHALK, SAND, 0.2)
        g.block(-0.75, 0.75, 0, 2.0, 0.12, 1.0, CORAL, r=0.14, div=(2, 2, 2), skip="-z+z+y", kind=GLAZE)
        g.block(-0.75, 0.75, 0, 2.0, 0.96, 1.9, cream, r=0.2, div=(2, 2, 2), skip="-z+y", kind=GLAZE)
        for s in (-1, 1):
            g.block(*sorted((s * 0.05, s * 0.55)), -0.02, 0.06, 1.15, 1.6, mix(PANE, "#8FC3C9", 0.3), r=0.02, skip="+y", kind=GLASS, glow=0.9, relief="smooth")
            with g.at(s * 0.5, 0, 0.62, rx=math.pi / 2):
                g.lathe([(0.1, -0.02), (0.1, 0.04), (0.07, 0.05), (0, 0.055)], mix(SUNNY, CHALK, 0.6), n=12, caps=False, kind=GLASS, glow=1.0)
        g.box(-0.8, 0.8, -0.1, 0.1, 0.1, 0.26, NAVY, r=0.04, kind=METAL)
    g.relabel("benches", "coffee", lambda x, y, z: x < 0)


def houses(g):
    g.zone = 6
    g.arc = 2
    g.piece = "coral-house"
    with g.at(-4.3, 4.6, FLOOR, rz=0.3):
        gable_house(g, 2.1, 1.9, 2.4, 0.9, mix("#EFA58E", CORAL, 0.2), CHALK, cols=5)
        door(g, 0.5, 0.56, 1.4, BLUE)
        window(g, -0.45, 0.68, 0.5, 0.56, shut=SEA, box=TERRA)
        for wx in (-0.45, 0.45):
            window(g, wx, 1.65, 0.36, 0.46, shut=SEA)
    g.piece = "far-houses"
    for x, y, w, tall, c, trim, style, turn in ((-3.6, 9.4, 2.0, 2.3, mix("#9CCFC4", SEA, 0.12), CHALK, "gable", 0.1), (3.9, 10.0, 2.0, 2.2, mix(CHALK, SAND, 0.35), CORAL, "gable", -0.1),
                                               (-6.6, 6.6, 2.0, 2.0, mix("#F6D48A", SUNNY, 0.3), CHALK, "eaves", 0.2), (7.8, 8.2, 2.1, 2.1, mix("#8FB7DC", BLUE, 0.18), CHALK, "gable", -0.2), (0.9, 11.4, 2.0, 2.2, mix("#F3C5A8", TERRA, 0.2), CHALK, "eaves", 0.0)):
        with g.at(x, y, ground(x, y) - 0.1, rz=turn):
            g.dense = 0.75
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.6, tall, 0.75, c, trim, cols=7 if style == "eaves" else 4, rows=4)
            window(g, 0.42, 0.62, 0.42, 0.5)
            window(g, 0, 1.55, 0.34, 0.36)
            door(g, -0.42, 0.52, 1.3, PLUM, glass=False)
            g.dense = 1.0
    g.arc = 3


def hill(g):
    g.zone = 7
    grass, dune = mix(LEAF, SAND, 0.25), mix(SAND, "#D9BE86", 0.4)
    g.dense = 0.6
    g.grid(lambda u, v: (u, v, ground(u, v) - 0.02), np.array([-16, -12, -9, -7, -5, -3.5, -2, -0.5, 1, 2.5, 4, 5.5, 7.5, 10, 14], float), np.array([8.6, 9.5, 10.5, 11.5, 12.5, 14, 16, 19, 22], float),
           lambda x, y, z: mix(dune, grass, smooth(-0.4, 0.5, kit.noise([(x, y, 3)], 0.5, 2)[0] + 0.4)), relief="sand")
    g.dense = 1.0
    for px, py, tall, kind in ((-1.6, 11.6, 2.3, "pine"), (2.9, 12.4, 2.4, "pine"), (-5.4, 11.0, 2.4, "pine"), (-2.7, 9.0, 1.9, "cypress"), (5.8, 9.6, 1.9, "cypress"), (6.3, 11.4, 2.3, "pine"), (-0.2, 12.4, 1.8, "cypress")):
        z = ground(px, py)
        pine(g, px, py, z, tall, g.rng.uniform(-0.12, 0.12)) if kind == "pine" else cypress(g, px, py, z, tall)
    # Orange trees in tubs on the square.
    g.piece = "orange-trees"
    for x, y in ((-2.35, 5.35), (2.35, 5.35), (-3.3, 2.6), (2.75, 2.2)):
        orange_tree(g, x, y)
    g.piece = "orange-trees"
    pot(g, 1.95, 0.9, FLOOR, 1.4, "flowers", BLUE)
    for i in range(16):
        g.piece = "hill"
        x = -9.4 + 1.25 * i
        if abs(x) > 2.7:
            shrub(g, x, 8.55 + 0.1 * math.sin(i), FLOOR, 0.48, mix(LEAF, DEEP, 0.18), rings=4, n=8)
    for x, y, s in ((-5.9, 4.0, 0.4), (4.7, 9.0, 0.4), (-8.5, 5.6, 0.5), (6.4, 4.4, 0.4)):
        shrub(g, x, y, ground(x, y), s, rings=4, n=8)


def orange_tree(g, x, y):
    r = g.rng
    with g.at(x, y, FLOOR):
        g.box(-0.2, 0.2, -0.2, 0.2, 0, 0.34, g.tint(CHALK, 0.03), r=0.025, skip="-z", kind=WOOD, relief="woodx")
        g.box(-0.23, 0.23, -0.23, 0.23, 0.3, 0.37, g.tint(SEA, 0.03), r=0.02, kind=WOOD, relief="woodx")
        g.tube([(0, 0, 0.3), (0.02, 0, 0.6), (0, 0, 0.95)], [0.045, 0.035, 0.03], TIMBER, n=7, caps=False, kind=WOOD)
        with g.at(0, 0, 1.18):
            g.blob((0.4, 0.4, 0.36), g.tint(mix(LEAF, DEEP, 0.2), 0.05), rings=6, n=12, rough=0.14, seed=r.randrange(99), relief="leaf")
        for i in range(9):
            t, p = r.uniform(math.pi, 2 * math.pi), r.uniform(-0.5, 0.8)
            with g.at(0.39 * math.cos(p) * math.cos(t), 0.39 * math.cos(p) * math.sin(t), 1.18 + 0.35 * math.sin(p)):
                g.blob(0.055, "#F6933C", rings=4, n=7, rough=0, kind=GLAZE)


# ---- what moves or comes back ------------------------------------------------------------------

def bus():
    """A small round bus on a hull: wheel arches with life rings, a bell, a mast on the roof, an anchor at the side."""
    g = Geo("bus", 21)
    gold, cream = lin(SUNNY), mix(CHALK, SAND, 0.2)
    pane = mix(PANE, "#8FC3C9", 0.3)
    L, W = 1.35, 0.62
    with g.at(*BUS, rz=0.5, s=0.95):
        with g.at(rz=-math.pi / 2):
            # Along Y with the front at -Y. The hull first.
            levels = ((0.6, 0.17), (0.42, 0.18), (0.3, 0.16), (0.08, 0.08), (-0.2, -0.12))

            def rim(level, m=28):
                z, out = level
                return [(math.copysign(abs(math.cos(t)) ** 0.5, math.cos(t)) * (W + out), math.copysign(abs(math.sin(t)) ** 0.5, math.sin(t)) * (L + out) - (0.12 if math.sin(t) < 0 else 0) * abs(math.sin(t)), z)
                        for t in np.linspace(0, 2 * math.pi, m + 1)]
            with g.welded():
                for k, c in enumerate((CORAL, CHALK, SEA, SEA)):
                    v = rim(levels[k + 1]) + rim(levels[k])
                    g.add(v, [[i, i + 1, 29 + i + 1, 29 + i] for i in range(28)], c, kind=WOOD, relief="woody")
            g.tube(rim(levels[0])[:-1], 0.045, NAVY, n=6, closed=True, kind=WOOD)
            deck = rim((0.56, 0.16))[:-1]
            g.add(deck + [(0, 0, 0.56)], [[i, (i + 1) % 28, 28] for i in range(28)], mix(TIMBER, SAND, 0.4), kind=WOOD, relief="woody", face=(0, 0, 1))
            # The body.
            g.block(-W, W, -L, L, 0.46, 1.02, gold, r=0.16, div=(2, 5, 2), skip="-z+z", kind=GLAZE)
            g.block(-W, W, -L, L, 0.98, 1.68, cream, r=0.2, div=(2, 5, 2), skip="-z", kind=GLAZE)
            bend, belt = 0.17, []
            for cx, cy, a in ((W - bend, L - bend, 0), (-W + bend, L - bend, 1), (-W + bend, -L + bend, 2), (W - bend, -L + bend, 3)):
                belt += [(cx + (bend + 0.005) * math.cos(t), cy + (bend + 0.005) * math.sin(t), 1.0) for t in (np.linspace(0, 1, 5) + a) * math.pi / 2]
            g.tube(belt, 0.042, CORAL, n=6, closed=True, kind=GLAZE)
            for s in (-1, 1):
                g.block(*sorted((s * 0.02, s * 0.45)), -L - 0.03, -L + 0.06, 1.1, 1.46, pane, r=0.025, skip="+y", kind=GLASS, glow=0.9, relief="smooth")
                with g.at(s * 0.4, -L - 0.0, 0.76, rx=math.pi / 2):
                    g.lathe([(0.11, 0), (0.11, 0.04), (0.085, 0.06)], CHALK, n=14, caps=False, kind=METAL)
                    g.lathe([(0.085, 0.05), (0.04, 0.075), (0, 0.08)], mix(SUNNY, CHALK, 0.6), n=14, caps=False, kind=GLASS, glow=1.0)
                for k in range(4):
                    a = -L * 0.82 + 0.57 * k
                    X = sorted((s * (W - 0.04), s * (W + 0.02)))
                    if s > 0 and k == 0:
                        g.block(*X, a, a + 0.44, 0.56, 1.5, SEA, r=0.02, skip="-x", kind=GLAZE)
                        g.block(s * (W + 0.01), s * (W + 0.03), a + 0.06, a + 0.38, 1.05, 1.44, pane, r=0.009, skip="-x", kind=GLASS, glow=0.9, relief="smooth")
                        continue
                    g.block(*X, a, a + 0.44, 1.1, 1.46, pane, r=0.02, skip="-x" if s > 0 else "+x", kind=GLASS, glow=0.9, relief="smooth")
                for yy in (-0.72, 0.72):
                    # Life rings where the wheels were.
                    with g.at(s * (W + 0.06), yy, 0.72, ry=s * math.pi / 2):
                        for q in range(8):
                            t0, t1 = 2 * math.pi * q / 8, 2 * math.pi * (q + 1) / 8
                            g.tube([(0.2 * math.cos(t), 0.2 * math.sin(t), 0.02) for t in np.linspace(t0 - 0.05, t1 + 0.05, 4)], 0.06, CORAL if q % 2 else CHALK, n=7, caps=False, kind=GLAZE)
            # Radiator like a smile, a board without words.
            g.tube([(0.24 * math.sin(a), -L - 0.02, 0.72 - 0.1 * math.cos(a)) for a in np.linspace(-1.3, 1.3, 9)], 0.022, NAVY, n=6, kind=GLAZE)
            g.box(-0.36, 0.36, -L + 0.0, -L + 0.12, 1.58, 1.76, NAVY, r=0.03, kind=GLAZE)
            g.box(-0.31, 0.31, -L - 0.012, -L + 0.03, 1.61, 1.73, mix(CHALK, SUNNY, 0.25), r=0.01, skip="+y", glow=0.7)
            # On the roof: luggage, a chimney and the bell.
            g.box(-0.42, 0.42, -0.5, 0.75, 1.68, 1.72, TIMBER, r=0.015, kind=WOOD, relief="woody")
            for bx, by, bw, bd, bh, c in ((-0.16, -0.18, 0.42, 0.34, 0.24, CORAL), (0.2, 0.22, 0.34, 0.4, 0.2, BLUE), (-0.18, 0.44, 0.4, 0.3, 0.3, mix(TIMBER, SAND, 0.3))):
                g.box(bx - bw / 2, bx + bw / 2, by - bd / 2, by + bd / 2, 1.72, 1.72 + bh, g.tint(c, 0.04), r=0.045, skip="-z")
                for q in (-0.28, 0.28):
                    g.box(bx + bw * q - 0.018, bx + bw * q + 0.018, by - bd / 2 - 0.008, by + bd / 2 + 0.008, 1.71, 1.728 + bh, SUNNY, r=0.006, skip="-z")
            g.lathe([(0, 1.7), (0.0, 1.7)], NAVY, n=3, caps=False)
            g.tube([(0.02, 1.02, 1.62), (0.02, 1.02, 2.75)], [0.03, 0.02], TIMBER, n=6, kind=WOOD)
            g.tube([(0, -0.9, 1.66), (0, -0.9, 1.86), (0, -1.02, 1.86)], 0.014, IRON, n=5, kind=METAL)
            with g.at(0, -1.02, 1.74):
                g.lathe([(0.075, 0), (0.06, 0.03), (0.045, 0.09), (0.0, 0.115)], SUNNY, n=12, caps=False, kind=METAL)
    return Mesh(g, hand=0.25, pivot=BUS, rays=32)


def arrows():
    """The street signs on the post; one leans."""
    g = Geo("signs", 51)
    x, y = -1.0, 1.55
    with g.at(x, y, FLOOR):
        for k, (z, turn, side, c) in enumerate(((1.92, 0.12, 1, CORAL), (1.67, -0.2, -1, SEA), (1.42, 0.25, 1, BLUE), (1.18, -0.05, -1, SUNNY))):
            with g.at(0, -0.045, z, rz=turn, ry=0.05 if k == 3 else 0.0):
                shape = [(-0.12, -0.085), (0.48, -0.085), (0.6, 0.0), (0.48, 0.085), (-0.12, 0.085)]
                cut(g, [(side * a, b) for a, b in shape], c, -0.03, 0.01, r=0.012, back=True, kind=WOOD, relief="woodx")
                cut(g, [(side * (a * 0.8 + 0.03), b * 0.6) for a, b in shape], CHALK, -0.038, 0.0, r=0.008, kind=WOOD, relief="woodx")
    return Mesh(g, pivot=(x, y, FLOOR), rays=16)


def clock_hand():
    """The hand for the seconds. It turns at the middle of the big clock."""
    g = Geo("clock-hand", 54)
    at = (HALL[0], HALL[1] - 0.245, FLOOR + 3.36)
    with g.at(*at):
        cut(g, [(-0.013, -0.11), (0.013, -0.11), (0.006, 0.38), (-0.006, 0.38)], NAVY, -0.01, 0.0, r=0.003, kind=GLAZE)
        with g.at(rx=math.pi / 2):
            g.lathe([(0.032, 0), (0.028, 0.014), (0, 0.018)], CORAL, n=10, caps=False, kind=GLAZE)
    return Mesh(g, hand=0, pivot=at, rays=16)


def spray():
    """Water of the fountain, in soft drops and threads."""
    g = Geo("spray", 52)
    x, y = FOUNTAIN
    wet = mix("#CFF3EE", SEA, 0.12)
    with g.at(x, y, FLOOR):
        for i in range(8):
            t = 2 * math.pi * i / 8 + 0.2
            c, s = math.cos(t), math.sin(t)
            g.tube([((0.5 + 0.14 * u) * c, (0.5 + 0.14 * u) * s, 0.97 + 0.05 * u - 0.68 * u * u) for u in np.linspace(0, 1, 6)], [0.018, 0.024, 0.026, 0.026, 0.024, 0.03], wet, n=5, caps=False, kind=GLASS, relief="smooth")
        for i in range(5):
            t = 2 * math.pi * i / 5
            g.tube([(0.03 + (0.04 + 0.26 * u) * math.cos(t), (0.04 + 0.26 * u) * math.sin(t), 1.77 + 0.5 * u - 1.3 * u * u) for u in np.linspace(0, 1, 7)], [0.02, 0.02, 0.018, 0.018, 0.02, 0.022, 0.026], wet, n=5, caps=False, kind=GLASS, relief="smooth")
    return Mesh(g, hand=0, pivot=(x, y, FLOOR + 0.35), rays=0)


def parts():
    out = [("bus", bus(), None), ("arrows", arrows(), None), ("spray", spray(), None), ("clock-hand", clock_hand(), None)]
    for i, (x, y, near) in enumerate(((-2.05, -1.2, True), (2.5, 0.5, True), (-2.6, 4.4, False), (2.6, 4.4, False))):
        out.append((f"lamp-{i + 1}", hp.lamp_post(i, x, y, FLOOR, near), None))
    # From the top of the kiosk to a lamp, behind whoever stands at the desk, so that no flag hangs before a face.
    out.append(("bunting", hp.bunting((*KIOSK, FLOOR + 3.0), (2.5, 0.5, FLOOR + 2.24), 15, 0.25), None))
    out.append(("bunting-2", hp.bunting((-2.6, 4.4, FLOOR + 1.86), (2.6, 4.4, FLOOR + 1.86), 17, 0.42, "bunting-2"), None))
    out += hp.gull("gull-1", (-1.1, 5.2, 5.6), 0.8) + hp.gull("gull-2", (1.3, 6.9, 5.5), -0.7)
    g = Geo("bell", 53)
    where = (HALL[0], HALL[1] + 0.1, FLOOR + 2.5 + 1.66 + 0.4)
    with g.at(*where):
        g.lathe([(0.1, -0.27), (0.08, -0.22), (0.055, -0.1), (0.03, -0.05), (0, -0.03)], SUNNY, n=12, caps=False, kind=METAL)
        with g.at(0, 0, -0.27):
            g.blob(0.025, NAVY, rings=3, n=6, rough=0, kind=METAL)
    out.append(("bell", Mesh(g, hand=0, pivot=where, rays=0), None))
    out.append(("flag", pennant("flag", (-2.75, 6.55, FLOOR + 2.55), SEA), None))
    out.append(("flag-2", pennant("flag-2", (2.75, 6.55, FLOOR + 2.55), CORAL), None))
    return out


def water(solid):
    xs = np.concatenate([[-60, -34, -20, -13, -9, -7, -5.5, -4.4, -3.6, -3.0], np.arange(-2.6, 3.7, 0.3), [4.2, 5, 6, 7.5, 10, 14, 21, 34, 60]])
    ys = np.concatenate([[-14, -11, -9.5, -8.4, -7.6], np.arange(-7, FRONT - 0.15, 0.32), [FRONT - 0.1, FRONT + 0.05]])
    return sea("water", xs, ys, lambda x, y: False, lambda x, y: FRONT - y, solid)


T = FLOOR + 0.725
SPOTS = {
    "spot-a": Spot((0.62, -0.75, FLOOR), 0.3), "spot-b": Spot((1.4, -0.35, FLOOR), 0.1),
    **slots(TABLE[0], TABLE[1] + 0.21, T), "tray": Spot((TABLE[0], TABLE[1] - 0.45, T)),
    "find-1": Spot((-1.0, -2.08, FLOOR + 0.04), size=0.34),
    "find-2": Spot((-0.1, -2.0, FLOOR + 0.04), size=0.34),
    "find-3": Spot((0.92, -1.38, FLOOR), size=0.34),
    "find-4": Spot((-1.96, -0.4, FLOOR), size=0.35),
    "find-5": Spot((-1.78, 0.42, FLOOR + 1.0), size=0.34),
    "find-6": Spot((1.75, 2.4, FLOOR), size=0.42),
    "find-7": Spot((FOUNTAIN[0] - 0.4, FOUNTAIN[1] - 0.21 - 0.6, FLOOR + 0.45), size=0.38),
    "find-8": Spot((-1.96, 6.18, FLOOR + 2.085), size=0.56),
    "find-9": Spot((0.0, 6.18, FLOOR + 2.085), size=0.56),
    "find-10": Spot((2.0, 6.18, FLOOR + 2.085), size=0.56),
}
SHOTS = {
    "wide": (shot((0.0, 0.3, 2.2), 11.8, 0, 9), shot((0.3, 0.3, 1.95), 10.8, 2, 8)),
    "talk": (shot((0.8, -0.7, 1.2), 5.0, -5, 9), shot((0.95, -0.6, 1.3), 5.2, -5, 8)),
    "table": (shot((TABLE[0], TABLE[1] + 0.05, 1.32), 4.9, 0, 32), shot((TABLE[0] + 0.1, TABLE[1] + 0.1, 1.45), 4.8, 0, 27)),
}


def lamps():
    out = [((x, y, FLOOR + 2.08), 2.2) for x, y in ((-2.05, -1.2), (2.5, 0.5), (-2.6, 4.4), (2.6, 4.4))]
    out += [((0, 6.0, FLOOR + 1.3), 0.6), ((0, 6.0, FLOOR + 3.4), 0.35), ((-1.5, 6.1, FLOOR + 1.3), 0.3), ((1.5, 6.1, FLOOR + 1.3), 0.3), ((-1.9, 0.35, FLOOR + 1.5), 0.5), ((4.8, 6.6, FLOOR + 1.8), 0.4), ((FOUNTAIN[0], FOUNTAIN[1] - 0.75, FLOOR + 0.6), 0.25)]
    return out


if __name__ == "__main__":
    run(Place("station", ZONES, [paving, quay, front_table, kiosk, fountain, signs, waiting, station, houses, hill], parts, SPOTS, SHOTS, lamps(),
              people=("nuno", "lia"), water=water,
              fill=(((0.0, 4.6, 2.6), (0.0, 6.6, 1.6), 2.2, 0.35),)))
