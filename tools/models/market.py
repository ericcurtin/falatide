# SPDX-License-Identifier: Apache-2.0
"""The market: a stall in front, the fish quay with the weather board on the right, the clothes shop up the steps,
and a windmill on the hill.

    blender -b --factory-startup -P tools/models/market.py -- [out=DIR] [samples=N] [size=N] [view=NAME,...]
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
from town import IRON, PANE, ROPE, STONE, STONE_DARK, chimney, crate, barrel, door, eaves_house, flowers, gable_house, pot, smooth, wall_tiles, window  # noqa: E402

ZONES = ["paving", "quay", "table", "flowers", "greens", "fish", "shop", "houses", "hill"]
# The water comes in at the right in front of the fish quay.
SIDE, FRONT, EAST = 0.98, -0.5, 4.3
TERRACE, STEPS_AT = 1.06, 3.55
TABLE = (-0.42, -1.45)
SHOP = (0.15, 5.55)


def ground(x, y):
    """The hill behind the terrace."""
    up = (1.9 + 0.9 * smooth(0, 3, x)) * smooth(6.5, 12, y) + 0.06 * max(0, y - 13)
    fall = smooth(4.4, 7.0, x) * (TERRACE + up + 0.5) + smooth(13, 19, y) * 1.2
    if x < -4.5:
        up -= (TERRACE - FLOOR) * (1 - smooth(STEPS_AT, 6.2, y))
    if x > 4.3 and y < 6.4:
        fall += (TERRACE + up - fall + 0.5) * (1 - smooth(4.6, 6.4, y)) * smooth(4.2, 4.9, x)
    lump = 0.12 * kit.noise([(x, y, 0)], 0.5, 9)[0] * smooth(6, 9, y)
    return TERRACE + up - fall + lump


def paving(g):
    g.zone = 0
    g.dense = 1.35
    waves(g, -2.6, SIDE - 0.3, -6.6, STEPS_AT, FLOOR, far=(0.1, "paving-far"))
    g.piece = "paving"
    waves(g, SIDE - 0.3, 1.9, FRONT + 0.35, STEPS_AT, FLOOR, start=-6.6, far=(0.1, "paving-far"))
    g.dense = 1.0
    g.piece = "cobbles"
    cobble = mix("#C9B8A6", CHALK, 0.12)
    for x0, x1, y0, y1, n, m in ((-16, -2.52, -6.6, STEPS_AT, 8, 8), (1.84, EAST - 0.3, FRONT + 0.35, STEPS_AT, 3, 4)):
        g.grid(lambda u, v: (x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, FLOOR - 0.012), n, m, cobble, relief="cobble")
    steps(g, -4.6, 4.2, STEPS_AT, FLOOR, TERRACE, 3, 0.32)
    g.grid(lambda u, v: (-4.6 + 9.0 * u, STEPS_AT + 0.95 + 2.6 * v, TERRACE), 6, 3, cobble, relief="cobble")
    g.box(-4.75, -4.45, STEPS_AT - 0.1, STEPS_AT + 1.2, FLOOR - 0.1, TERRACE + 0.3, STONE, r=0.05, skip="-z", relief="rock")


def quay(g):
    g.zone = 1
    g.dense = 1.5
    with g.at(SIDE, -6.6, 0, rz=math.pi / 2):
        h.wall(g, 0, FRONT + 6.96, 0)
    h.wall(g, SIDE + 0.09, EAST, FRONT)
    with g.at(EAST, FRONT, 0, rz=math.pi / 2):
        h.wall(g, 0, STEPS_AT - FRONT + 0.9, 0)
    mortar = lin("#7F736A")
    g.add([(SIDE - 0.3, FRONT + 0.1, -0.1), (EAST, FRONT + 0.1, -0.1), (EAST, FRONT + 0.1, FLOOR - 0.03), (SIDE - 0.3, FRONT + 0.1, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(0, -1, 0))
    g.add([(SIDE - 0.1, -6.6, -0.1), (SIDE - 0.1, FRONT + 0.1, -0.1), (SIDE - 0.1, FRONT + 0.1, FLOOR - 0.03), (SIDE - 0.1, -6.6, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(1, 0, 0))
    g.add([(SIDE - 0.4, FRONT, FLOOR - 0.03), (EAST, FRONT, FLOOR - 0.03), (EAST, FRONT + 0.5, FLOOR - 0.03), (SIDE - 0.4, FRONT + 0.5, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(0, 0, 1))
    g.add([(SIDE - 0.4, -6.6, FLOOR - 0.03), (SIDE, -6.6, FLOOR - 0.03), (SIDE, FRONT + 0.2, FLOOR - 0.03), (SIDE - 0.4, FRONT + 0.2, FLOOR - 0.03)], [[0, 1, 2, 3]], mortar, face=(0, 0, 1))
    g.dense = 1.0
    wet = mix(lin("#A8998C"), DEEP, 0.35)
    # Rocks where the quay ends and the hill comes down to the sea.
    for i, (x, y, a, b) in enumerate(((4.55, 4.75, 0.55, 0.75), (5.2, 5.0, 0.6, 0.6), (5.95, 5.3, 0.6, 0.45), (4.75, 4.2, 0.4, 0.35))):
        with g.at(x, y, -0.05):
            g.blob((a, a * 0.8, b), g.tint("#B9A691", 0.06), rings=5, n=10, rough=0.35, seed=i + 2, flat=-0.2, relief="rock")
    g.box(SIDE - 0.05, SIDE + 0.12, FRONT, FRONT + 0.2, 0.0, 0.37, STONE_DARK, r=0.03, skip="-z+y", relief="rock")
    g.box(SIDE, EAST, FRONT + 0.012, FRONT + 0.3, -0.5, 0.04, wet, r=0.02, skip="-z+y", relief="rock")
    for x, y, n in ((2.42, FRONT + 0.25, 16), (3.75, FRONT + 0.28, 12)):
        with g.at(x, y, FLOOR):
            g.lathe([(0.12, 0), (0.1, 0.05), (0.075, 0.12), (0.075, 0.2), (0.125, 0.25), (0.12, 0.31), (0.09, 0.335), (0.045, 0.35), (0, 0.353)], IRON, n=n, caps=False, kind=METAL)


def front_table(g):
    g.zone, g.piece = 2, "table"
    with g.at(*TABLE, FLOOR):
        table(g, cloth=(CORAL, CHALK))
        # Below it, seen between the legs: spare boxes.
        fruit(g, -0.5, 0.2, 0.02, 0.6, 0.42, (SUNNY, "#F6A13C"), (4, 3), 0.07, high=0.16)
        fruit(g, 0.35, 0.25, 0.02, 0.6, 0.42, (LEAF, "#9DBB5C"), (4, 3), 0.07, high=0.16)


def flower_stall(g):
    """Left: flowers in buckets under sunny cloth."""
    g.zone = 3
    with g.at(-2.0, 1.35, FLOOR, rz=0.3):
        g.piece = "flower-cloth"
        canopy(g, 1.75, (-0.62, 1.92), (0.62, 2.35), (SUNNY, CHALK), 7)
        g.piece = "flowers"
        wood = mix(TIMBER, SEA, 0.35)
        for k, (y0, y1, z) in enumerate(((-0.5, -0.1, 0.34), (-0.1, 0.3, 0.62), (0.3, 0.55, 0.9))):
            g.box(-0.76, 0.76, y0, y1, z - 0.05, z, g.tint(wood, 0.05), r=0.015, skip="-z", kind=WOOD, relief="woodx")
            for i in range(4):
                a = -0.76 + 0.38 * i
                g.box(a + 0.004, a + 0.376, y0 + 0.02, y0 + 0.05, max(0, z - 0.34), z - 0.05, g.tint(wood, 0.08), r=0.012, skip="+y-z", kind=WOOD, relief="woodz")
        for k, (y, z, colors) in enumerate(((-0.3, 0.34, (CORAL, SUNNY, "#F6A9A0", CHALK)), (0.1, 0.62, (PLUM, CORAL, SUNNY, "#C987B8")), (0.42, 0.9, (SUNNY, CHALK, CORAL, "#F6A9A0")))):
            for i in range(4):
                x = -0.56 + 0.375 * i
                with g.at(x, y, z):
                    g.lathe([(0.085, 0), (0.115, 0.2), (0.122, 0.205), (0.105, 0.19), (0, 0.16)], g.tint((lin("#8FA3B8"), lin(CHALK), lin(BLUE))[(i + k) % 3], 0.05), n=10, caps=False, kind=METAL if (i + k) % 3 == 0 else GLAZE)
                    # One in front sways.
                    with g.lifted("bunch", 0, 0, 0.2) if (k, i) == (0, 1) else nullcontext():
                        bunch(g, 0.17, 0.3, colors[(i * 3 + k) % 4], 7)


def bunch(g, z, tall, color, many):
    """A bunch of flowers that stands in a bucket."""
    r = g.rng
    with g.at(0, 0, z + tall * 0.25):
        g.blob((0.11, 0.11, tall * 0.42), g.tint(LEAF, 0.1), rings=3, n=7, rough=0.2, seed=r.randrange(99), relief="leaf")
    for i in range(many):
        t = 2 * math.pi * i / many + r.uniform(-0.3, 0.3)
        d = 0.0 if i == 0 else r.uniform(0.07, 0.125)
        with g.at(d * math.cos(t), d * math.sin(t), z + tall * (0.75 if i == 0 else r.uniform(0.35, 0.62))):
            g.blob((0.05, 0.05, 0.04), g.tint(color, 0.08), rings=3, n=6, rough=0.1, relief="smooth")


def green_stall(g):
    """Right, behind the fish: fruit and vegetables under sea-green cloth."""
    g.zone = 4
    with g.at(2.15, 2.55, FLOOR, rz=-0.28):
        g.piece = "green-cloth"
        canopy(g, 1.9, (-0.6, 1.95), (0.6, 2.42), (SEA, CHALK), 7)
        g.piece = "greens"
        wood = mix(TIMBER, SAND, 0.25)
        for k, (y, z) in enumerate(((-0.42, 0.5), (0.02, 0.72))):
            g.box(-0.85, 0.85, y - 0.2, y + 0.24, z - 0.06, z, g.tint(wood, 0.05), r=0.015, skip="-z", kind=WOOD, relief="woodx")
        for i in range(5):
            a = -0.85 + 0.34 * i
            g.box(a + 0.004, a + 0.336, -0.6, -0.57, 0.0, 0.45, g.tint(wood, 0.08), r=0.012, skip="+y-z", kind=WOOD, relief="woodz")
        for i, colors in enumerate(((CORAL, "#D8493C"), (SUNNY, "#F2D24A"), (LEAF, "#8DB04E"))):
            fruit(g, -0.56 + 0.56 * i, -0.4, 0.5, 0.52, 0.38, colors, (4, 3), 0.066, tilt=0.22)
        for i, colors in enumerate(((PLUM, "#5E3560"), ("#F08A3C", "#E87A2E"), ("#E9D9B4", "#D9BE86"))):
            fruit(g, -0.56 + 0.56 * i, 0.06, 0.72, 0.52, 0.38, colors, (4, 3), 0.066, tilt=0.22)


def fish_quay(g):
    """A sloping bed of ice with the catch, and the board that tells the weather."""
    g.zone = 5
    g.piece = "fish"
    ice = mix("#E6F1F4", CHALK, 0.3)
    with g.at(2.1, 0.62, FLOOR, rz=-0.2):
        blue = mix(BLUE, CHALK, 0.12)
        for x in (-0.7, 0.7):
            for y in (-0.3, 0.3):
                g.box(x - 0.045, x + 0.045, y - 0.045, y + 0.045, 0, 0.5, blue, r=0.015, skip="-z+z", kind=WOOD, relief="woodz")
        with g.at(0, 0, 0.56, rx=0.26):
            g.box(-0.82, 0.82, -0.44, 0.44, -0.05, 0.02, blue, r=0.02, kind=WOOD, relief="woodx")
            for y in (-0.44, 0.44):
                g.box(-0.82, 0.82, y - 0.025, y + 0.025, -0.05, 0.1, g.tint(blue, 0.04), r=0.015, kind=WOOD, relief="woodx")
            for x in (-0.82, 0.82):
                g.box(x - 0.025, x + 0.025, -0.43, 0.43, -0.05, 0.1, g.tint(blue, 0.04), r=0.015, kind=WOOD, relief="woody")
            g.grid(lambda u, v: (-0.79 + 1.58 * u, -0.41 + 0.82 * v, 0.055 + 0.018 * math.sin(u * 37) * math.cos(v * 23)), 14, 6, ice, kind=GLASS, relief="rock")
            for i in range(5):
                fish(g, -0.58 + 0.13 * i, -0.18, 0.1, 0.34, 1.35 + 0.05 * (i % 3), g.tint("#8FA9BE", 0.1))
            for i in range(3):
                fish(g, 0.3, -0.24 + 0.19 * i, 0.1, 0.5, 0.12 - 0.1 * i, g.tint(("#F0846A", "#E8755F", "#F29A7E")[i], 0.05))
            for i in range(3):
                fish(g, -0.45 + 0.24 * i, 0.24, 0.1, 0.36, 0.1 * i, g.tint("#6F93A8", 0.1))
    # The weather board: a small roof, and painted shapes for sun, cloud, rain and wind.
    g.piece = "weather"
    with g.at(1.2, 1.75, FLOOR, rz=0.05):
        for x in (-0.44, 0.44):
            g.box(x - 0.045, x + 0.045, -0.02, 0.07, 0, 1.62, g.tint(TIMBER, 0.05), r=0.015, skip="-z", kind=WOOD, relief="woodz")
        g.box(-0.5, 0.5, -0.05, 0.02, 0.66, 1.5, mix(NAVY, BLUE, 0.35), r=0.02, kind=WOOD, relief="woodx")
        for x0, x1, z0, z1 in ((-0.54, 0.54, 1.46, 1.54), (-0.54, 0.54, 0.62, 0.7), (-0.54, -0.46, 0.66, 1.5), (0.46, 0.54, 0.66, 1.5)):
            g.box(x0, x1, -0.08, 0.02, z0, z1, mix(TIMBER, SAND, 0.3), r=0.018, kind=WOOD, relief="woodx")
        for s in (-1, 1):
            with g.at(0, -0.01, 1.84, ry=s * 0.42):
                a, b = (0, 0.68) if s > 0 else (-0.68, 0)
                g.box(a, b, -0.17, 0.17, -0.03, 0.02, g.tint(CORAL, 0.04), r=0.015, kind=WOOD, relief="woody")
        for z in (1.09,):
            g.box(-0.46, 0.46, -0.062, -0.045, z - 0.012, z + 0.012, CHALK, r=0.006, skip="+y", kind=WOOD)
        g.box(-0.012, 0.012, -0.062, -0.045, 0.7, 1.46, CHALK, r=0.006, skip="+y", kind=WOOD)
        cloud = lambda s: [(s * x, s * z) for x, z in [(-0.15, -0.05), (0.15, -0.05), (0.19, 0.0), (0.16, 0.05), (0.1, 0.06), (0.07, 0.115), (0.0, 0.135), (-0.07, 0.1), (-0.1, 0.05), (-0.16, 0.055), (-0.19, 0.0)]]
        with g.at(0.23, -0.05, 1.26):
            cut(g, cloud(0.95), CHALK, -0.03, 0.0, r=0.012, kind=GLAZE)
        with g.at(-0.23, -0.05, 0.92):
            cut(g, cloud(0.8), mix(CHALK, NAVY, 0.3), -0.03, 0.0, r=0.012, kind=GLAZE)
            for i in range(3):
                g.tube([(-0.08 + 0.08 * i, -0.015, -0.07), (-0.1 + 0.08 * i, -0.015, -0.14)], [0.006, 0.014], mix(SEA, CHALK, 0.3), n=6, kind=GLAZE)
        with g.at(0.23, -0.06, 0.9):
            for i in range(3):
                g.tube([(-0.14, 0, 0.08 - 0.08 * i), (0.04, -0.004, 0.08 - 0.08 * i), (0.12, -0.004, 0.1 - 0.08 * i), (0.1, 0, 0.14 - 0.08 * i)], 0.012, mix(SEA, CHALK, 0.55), n=5, kind=GLAZE)


def shop(g):
    """Clothes in a bay window, azulejos below, a balcony above."""
    g.zone = 6
    x, y = SHOP
    g.roof = "shop-roof"
    with g.at(x, y, TERRACE):
        wall = mix("#EFA58E", CORAL, 0.2)
        gable_house(g, 2.9, 2.1, 2.95, 1.2, wall, CHALK, cols=6)
        wall_tiles(g, -1.42, 1.42, 0.06, 0.62, gaps=((-1.24, 0.24, 2), (0.45, 1.25, 2)))
        door(g, 0.85, 0.64, 1.55, SEA)
        g.piece = "bay"
        bay(g, -0.5)
        g.piece = "shop-upper"
        for wx in (-0.75, 0.0, 0.75):
            window(g, wx, 1.95, 0.4, 0.62, shut=SEA if wx else None, arch=0.12)
        balcony(g, 0.0, 1.9, 0.9)
        with g.at(0, 0, 3.12):
            g.ring(0.34, 0.34, 0.07, 0.05, CHALK, top=0.17)
            t = np.linspace(0, math.pi, 9)
            v = [(-0.17, -0.01, 0), (0.17, -0.01, 0)] + [(0.17 * math.cos(a), -0.01, 0.17 + 0.17 * math.sin(a)) for a in t]
            g.add(v, [[0, i, i + 1] for i in range(1, 10)], PANE, kind=GLASS, glow=1.0, relief="smooth")


def balcony(g, x, z, w):
    with g.at(x, 0, z):
        g.box(-w / 2, w / 2, -0.34, 0.0, -0.09, -0.02, STONE, r=0.025, skip="+y")
        for s in (-1, 1):
            g.box(s * w * 0.36 - 0.04, s * w * 0.36 + 0.04, -0.2, 0, -0.22, -0.08, STONE, r=0.02, skip="+y+z")
        rail = [(-w / 2 + 0.03, 0, 0.3), (-w / 2 + 0.03, -0.3, 0.3), (w / 2 - 0.03, -0.3, 0.3), (w / 2 - 0.03, 0, 0.3)]
        g.tube(rail, 0.016, IRON, n=5, kind=METAL)
        for i in range(9):
            a = -w / 2 + 0.03 + (w - 0.06) * i / 8
            g.tube([(a, -0.3, -0.03), (a, -0.3 - 0.035 * math.sin(1.2), 0.1), (a, -0.3, 0.3)], 0.009, IRON, n=4, caps=False, kind=METAL)


SHIRT = [(-0.06, 0.2), (-0.12, 0.18), (-0.22, 0.05), (-0.16, 0.0), (-0.12, 0.05), (-0.12, -0.2), (0.12, -0.2), (0.12, 0.05), (0.16, 0.0), (0.22, 0.05), (0.12, 0.18), (0.06, 0.2), (0.0, 0.16)]
DRESS = [(-0.05, 0.3), (-0.1, 0.28), (-0.085, 0.14), (-0.065, 0.06), (-0.13, -0.12), (-0.2, -0.3), (-0.07, -0.325), (0.07, -0.325), (0.2, -0.3), (0.13, -0.12), (0.065, 0.06), (0.085, 0.14), (0.1, 0.28), (0.05, 0.3), (0.0, 0.23)]
SOCK = [(-0.032, 0.09), (0.032, 0.09), (0.03, -0.01), (0.075, -0.055), (0.08, -0.085), (0.05, -0.1), (-0.005, -0.09), (-0.035, -0.055), (-0.035, 0.0)]


def bay(g, x):
    """The shop window: a box with a small roof, a dress, a shirt, hats, and a line of socks with an empty peg."""
    w, z0, z1, deep = 1.42, 0.52, 1.6, 0.42
    with g.at(x, 0, 0):
        g.box(-w / 2 - 0.05, w / 2 + 0.05, -deep - 0.05, 0, z0 - 0.12, z0, CHALK, r=0.03, skip="+y")
        g.box(-w / 2, w / 2, -deep, 0, z0 - 0.42, z0 - 0.1, mix(SEA, DEEP, 0.3), r=0.02, skip="+y", kind=WOOD, relief="woodx")
        inside = mix("#F7DDBE", CHALK, 0.45)
        g.add([(-w / 2, -0.015, z0), (w / 2, -0.015, z0), (w / 2, -0.015, z1), (-w / 2, -0.015, z1)], [[0, 1, 2, 3]], inside, glow=0.22, face=(0, -1, 0), relief="plaster")
        g.box(-w / 2, w / 2, -deep, -0.01, z0 - 0.02, z0 + 0.03, mix(TIMBER, SAND, 0.3), r=0.01, skip="+y-z", kind=WOOD, relief="woodx")
        for s in (-1, 1):
            g.box(s * w / 2 - 0.035, s * w / 2 + 0.035, -deep, -deep + 0.07, z0, z1, CHALK, r=0.015, skip="-z+z", kind=WOOD)
            g.box(s * w / 2 - 0.02, s * w / 2 + 0.02, -deep + 0.05, 0, z0, z1, CHALK, r=0.01, skip="-z+z+y", kind=WOOD)
        g.box(-w / 2 - 0.06, w / 2 + 0.06, -deep - 0.04, 0, z1, z1 + 0.1, CHALK, r=0.025, skip="+y")
        g.tiles((-w / 2 - 0.12, -deep - 0.12, z1 + 0.09), (w + 0.24, 0, 0), (0, deep + 0.14, 0.26), 8, 2, h.ROOFS, arch=0.035, lap=0.03)
        with g.at(-0.36, -0.2, z0 + 0.52):
            g.tube([(0, 0.02, -0.5), (0, 0.02, 0.33)], 0.014, TIMBER, n=6, caps=False, kind=WOOD)
            cut(g, DRESS, CORAL, -0.07, 0.05, r=0.035, relief="clay")
            g.tube([(-0.07, -0.06, 0.06), (0, -0.08, 0.055), (0.07, -0.06, 0.06)], 0.014, SUNNY, n=5)
        with g.at(0.1, -0.18, z0 + 0.34):
            g.tube([(0, 0.02, -0.33), (0, 0.02, 0.2)], 0.014, TIMBER, n=6, caps=False, kind=WOOD)
            cut(g, [(a * 0.95, b * 0.95) for a, b in SHIRT], CHALK, -0.06, 0.05, r=0.03)
            for k in range(3):
                g.box(-0.1, 0.1, -0.068, -0.05, 0.05 - 0.09 * k, 0.09 - 0.09 * k, SEA, r=0.008, skip="+y")
        g.tube([(0.1, -0.12, z0 + 0.5), (0.1, -0.12, z0 + 0.6), (0.1, -0.2, z0 + 0.7)], 0.012, TIMBER, n=5, kind=WOOD)
        for hx, hz, c, band in ((0.1, 0.68, PLUM, SUNNY),):
            with g.at(hx, -0.2, z0 + hz):
                g.lathe([(0.12, 0), (0.135, 0.01), (0.125, 0.022), (0.08, 0.026), (0.075, 0.09), (0.05, 0.11), (0, 0.112)], c, n=14, caps=False)
                g.lathe([(0.082, 0.024), (0.08, 0.05)], band, n=14, caps=False)
        g.tube([(0.1, -0.3, z0 + 0.86), (0.4, -0.3, z0 + 0.835), (0.68, -0.3, z0 + 0.86)], 0.006, ROPE, n=4, caps=False)
        for k, sx in enumerate((0.26, 0.38, 0.5, 0.62)):
            g.box(sx - 0.009, sx + 0.009, -0.315, -0.285, z0 + 0.82, z0 + 0.875, SUNNY, r=0.004, kind=WOOD)
            if k != 2:
                with g.at(sx, -0.295, z0 + 0.74):
                    cut(g, SOCK, (CORAL, CORAL, SEA)[k % 3] if k < 3 else SEA, -0.012, 0.012, r=0.01, back=False)


def houses(g):
    g.zone, g.roof = 7, "house-roofs"
    g.arc = 2
    g.piece = "yellow-house"
    with g.at(-2.75, 5.75, TERRACE, rz=0.06):
        eaves_house(g, 2.3, 1.9, 2.3, 0.85, mix("#F6D48A", SUNNY, 0.3), CHALK, cols=8, rows=4)
        door(g, 0.62, 0.55, 1.4, BLUE)
        window(g, -0.4, 0.68, 0.5, 0.56, shut=BLUE, box=TERRA)
        for x in (-0.6, 0.45):
            window(g, x, 1.55, 0.36, 0.42, shut=BLUE)
        g.piece = g.roof
        chimney(g, -0.6, 1.0, 2.9)
    g.piece = "white-house"
    with g.at(3.2, 6.0, TERRACE, rz=-0.08):
        eaves_house(g, 2.2, 1.9, 2.0, 0.8, mix(CHALK, "#F3E3D3", 0.5), BLUE, cols=8, rows=4)
        door(g, -0.6, 0.55, 1.4, PLUM)
        window(g, 0.35, 0.68, 0.48, 0.56, shut=CORAL, box=TERRA)
        g.piece = g.roof
        chimney(g, 0.6, 1.0, 2.5)
    g.roof = ""
    g.piece = "far-houses"
    for x, y, w, tall, c, trim, style, turn in ((-1.9, 8.8, 1.8, 2.0, mix("#9CCFC4", SEA, 0.12), CHALK, "gable", 0.08), (-4.4, 8.3, 1.9, 2.1, mix(CHALK, SAND, 0.4), CORAL, "eaves", 0.12),
                                               (-5.6, 4.6, 2.1, 2.2, mix("#8FB7DC", BLUE, 0.18), CHALK, "gable", 0.25), (1.35, 9.0, 1.7, 1.6, mix("#F3C5A8", TERRA, 0.2), CHALK, "gable", -0.12)):
        with g.at(x, y, ground(x, y) - 0.1 if y > 5 else FLOOR, rz=turn):
            g.dense = 0.75
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.6, tall, 0.72, c, trim, cols=7 if style == "eaves" else 4, rows=4)
            window(g, 0.42, 0.62, 0.42, 0.5)
            window(g, 0, 1.45, 0.34, 0.36)
            door(g, -0.42, 0.52, 1.3, SEA, glass=False)
            g.dense = 1.0
    g.arc = 3


MILL = (3.0, 11.6)


def hill(g):
    g.zone = 8
    grass, dune = mix(LEAF, SAND, 0.25), mix(SAND, "#D9BE86", 0.4)
    g.dense = 0.6
    paint = lambda x, y, z: mix(dune, grass, smooth(-0.4, 0.5, kit.noise([(x, y, 3)], 0.5, 2)[0] + 0.3))
    left, right = [-22, -16, -12, -9, -7.5, -6, -4.6], [4.1, 4.6, 5.1, 5.7, 6.4, 7.2]
    for xs, ys in ((left + [-3.2, -1.8, -0.5, 0.8, 2, 3.2] + right, [6.4, 7.4, 8.4, 9.4, 10.4, 11.4, 12.6, 14, 16, 19]), (left, [STEPS_AT, 4.2, 5, 5.7, 6.4]), (right, [STEPS_AT + 0.95, 5, 5.7, 6.4])):
        g.grid(lambda u, v: (u, v, ground(u, v)), np.array(xs, float), np.array(ys, float), paint, relief="sand")
    g.dense = 1.0
    g.piece = "mill"
    x, y = MILL
    with g.at(x, y, ground(x, y) - 0.1):
        g.lathe([(0.98, 0), (0.95, 0.1), (0.9, 0.14)], STONE, n=20, caps=False)
        g.lathe([(0.86, 0.1), (0.8, 0.9), (0.74, 1.75)], CHALK, n=22, caps=False, relief="plaster")
        g.lathe([(0.875, 0.14), (0.862, 0.36)], BLUE, n=22, caps=False)
        g.lathe([(0.9, 1.72), (0.88, 1.8), (0.5, 2.25), (0.1, 2.6), (0, 2.62)], TERRA, n=20, caps=False, relief="woodz")
        with g.at(0, -0.85, 0.1, rx=-0.07):
            door(g, 0, 0.42, 0.85, BLUE, glass=False)
        with g.at(0.0, -0.78, 1.15, rx=-0.07):
            window(g, 0, 0, 0.2, 0.26, bars=False)
    g.piece = "hill"
    for px, py, tall, kind in ((-0.6, 11.5, 1.9, "pine"), (-3.4, 11.2, 2.2, "pine"), (4.0, 11.6, 1.5, "cypress"), (0.0, 9.6, 1.5, "cypress"), (-6.6, 10.5, 2.0, "pine"), (0.4, 9.9, 1.7, "cypress"), (-8.6, 7.6, 2.0, "pine"), (-7.2, 6.2, 1.8, "cypress")):
        z = ground(px, py)
        pine(g, px, py, z, tall, g.rng.uniform(-0.12, 0.12)) if kind == "pine" else cypress(g, px, py, z, tall)
    for px, py, s in ((1.6, 8.0, 0.4), (2.4, 8.6, 0.45), (0.7, 11.0, 0.35), (2.9, 10.6, 0.4), (-0.5, 8.4, 0.4), (-3.2, 9.6, 0.45), (5.0, 7.0, 0.5), (-6.0, 7.6, 0.5), (-7.4, 3.9, 0.45), (-8.2, 5.2, 0.6), (-9.6, 4.4, 0.5)):
        shrub(g, px, py, ground(px, py), s, rings=4, n=8)


def stories(g):
    """The board says sun and Teo is wet: his umbrella dries beside it. The cat watches the fish from above."""
    g.zone = 5
    g.piece = "umbrella"
    with g.at(0.62, 1.62, FLOOR + 0.3, rx=1.05, rz=0.35):
        parasol(g, 0, 0, -0.3, 0.42, (CORAL, "#E85B3E"), pole=0.34)
        g.tube([(0, 0, -0.3), (0, 0, -0.42), (0.04, 0, -0.46), (0.075, 0, -0.42)], 0.014, NAVY, n=6)
    puddle = [(0.86 + 0.2 * math.cos(t) * (1 + 0.2 * math.sin(3 * t)), 1.18 + 0.11 * math.sin(t) * (1 + 0.2 * math.cos(2 * t)), FLOOR + 0.006) for t in np.linspace(0, 2 * math.pi, 15)[:-1]]
    g.add(puddle + [(0.86, 1.18, FLOOR + 0.009)], [[i, (i + 1) % 14, 14] for i in range(14)], mix("#8FB9C9", BLUE, 0.15), kind=GLASS, relief="smooth", face=(0, 0, 1))
    cat(g, 1.34, 1.7, FLOOR + 1.77, 0.75, 1.1, "#4A4560")
    # Sardines on a small grill, for wide screens, and fish drying on a frame.
    g.piece = "grill"
    with g.at(3.05, -0.02, FLOOR):
        for t in (0.6, 2.7, 4.8):
            g.tube([(0.2 * math.cos(t), 0.2 * math.sin(t), 0), (0.13 * math.cos(t), 0.13 * math.sin(t), 0.42)], 0.018, IRON, n=5, caps=False, kind=METAL)
        g.lathe([(0.1, 0.36), (0.24, 0.42), (0.29, 0.52), (0.3, 0.54), (0.26, 0.53), (0, 0.5)], [IRON, IRON, IRON, IRON, lin("#E8552E")], n=16, caps=False, kind=METAL, glow=0.0)
        for k in range(6):
            g.tube([(-0.26, -0.15 + 0.06 * k, 0.56), (0.26, -0.15 + 0.06 * k, 0.56)], 0.007, IRON, n=4, caps=False, kind=METAL)
        for k in range(4):
            fish(g, -0.15 + 0.1 * k, 0.0, 0.59, 0.3, 1.45, g.tint(mix("#8FA9BE", TIMBER, 0.35), 0.08))
    with g.at(3.75, 2.35, FLOOR, rz=-0.4):
        for x in (-0.55, 0.55):
            for s_ in (-1, 1):
                g.tube([(x, s_ * 0.22, 0), (x, 0, 1.1)], 0.024, g.tint(TIMBER, 0.05), n=6, kind=WOOD)
        for z in (0.72, 1.06):
            g.tube([(-0.62, 0, z), (0.62, 0, z)], 0.016, TIMBER, n=5, kind=WOOD)
            for k in range(6):
                with g.at(-0.42 + 0.17 * k, -0.02, z - 0.15, ry=math.pi / 2):
                    fish(g, 0, 0, 0, 0.24, 0.0, g.tint("#A9B4B8", 0.08), lie=False)
    # A balance under the green cloth, baskets under the yellow one, price boards without prices.
    g.piece = "greens"
    brass = lin("#E0A53C")
    with g.at(2.15, 2.55, FLOOR, rz=-0.28):
        with g.at(-0.62, -0.55, 1.52):
            g.tube([(0, 0, 0.38), (0, 0, 0)], 0.008, IRON, n=4, caps=False, kind=METAL)
            with g.at(0, 0, -0.1, rx=math.pi / 2):
                g.lathe([(0.11, -0.03), (0.115, 0.03), (0.095, 0.045)], CORAL, n=16, caps=False, kind=GLAZE)
                g.lathe([(0.1, 0.03), (0, 0.034)], CHALK, n=16, caps=False, kind=GLAZE)
            g.tube([(0, -0.045, -0.1), (0.045, -0.045, -0.04)], 0.007, NAVY, n=4)
            for t in (0.5, 2.6, 4.7):
                g.tube([(0, 0, -0.2), (0.15 * math.cos(t), 0.15 * math.sin(t), -0.42)], 0.005, brass, n=3, caps=False, kind=METAL)
            g.lathe([(0, -0.47), (0.1, -0.455), (0.16, -0.42), (0.1, -0.44), (0, -0.45)], brass, n=14, caps=False, kind=METAL)
        for i in range(3):
            price(g, -0.42 + 0.56 * i, 0.12, 0.92, (CHALK, SUNNY, CHALK)[i])
    with g.at(-2.0, 1.35, FLOOR, rz=0.3):
        g.piece = "flowers"
        for i, (x, k) in enumerate(((0.3, 0.9), (0.68, 0.75))):
            g.tube([(x, -0.56, 1.88), (x, -0.56, 1.42 + 0.28 * k)], 0.006, ROPE, n=3, caps=False)
            basket(g, x, -0.56, 1.42 - 0.07 * k, k, ("#D9A85C", "#C98242")[i])
    basket(g, -1.18, -0.62, FLOOR, 1.15, fill=(CORAL, "#D8493C"))
    # A folding board beside the steps of the shop.
    g.piece = "bay"
    with g.at(0.92, STEPS_AT + 1.3, TERRACE, rz=-0.15):
        for s_ in (-1, 1):
            with g.at(0, s_ * 0.13, 0, rx=-s_ * -0.2):
                g.box(-0.2, 0.2, -0.015, 0.015, 0, 0.62, g.tint(TIMBER, 0.05), r=0.012, kind=WOOD, relief="woodz")
                if s_ < 0:
                    g.box(-0.165, 0.165, -0.024, 0, 0.1, 0.58, mix("#24524A", NAVY, 0.4), r=0.006, skip="+y")
                    g.tube([(-0.1, -0.026, 0.44), (-0.03, -0.026, 0.47), (0.04, -0.026, 0.44), (0.1, -0.026, 0.47)], 0.008, CHALK, n=4)
                    g.tube([(-0.09, -0.026, 0.3), (0.08, -0.026, 0.3)], 0.008, CORAL, n=4)
                    g.tube([(-0.09, -0.026, 0.2), (0.03, -0.026, 0.2)], 0.008, SUNNY, n=4)
    # A cart with melons, left of everything.
    g.zone = 3
    g.piece = "melons"
    with g.at(-3.65, -0.55, FLOOR, rz=-0.3):
        fruit(g, 0, 0, 0.42, 1.0, 0.62, (LEAF, "#8DB04E", mix(LEAF, DEEP, 0.3)), (4, 3), 0.13, wood=mix(TIMBER, CORAL, 0.45), high=0.2)
        for s_ in (-1, 1):
            with g.at(-0.2, s_ * 0.36, 0.3, rx=math.pi / 2):
                g.lathe([(0.3, -0.025), (0.31, 0.0), (0.3, 0.025), (0.25, 0.025), (0.25, -0.025), (0.3, -0.025)], TIMBER, n=18, caps=False, kind=WOOD)
                g.lathe([(0.05, -0.04), (0.05, 0.04), (0, 0.045)], IRON, n=8, caps=False, kind=METAL)
                for i in range(4):
                    t = math.pi * i / 4 + 0.2
                    g.tube([(-0.26 * math.cos(t), -0.26 * math.sin(t), 0), (0.26 * math.cos(t), 0.26 * math.sin(t), 0)], 0.016, SUNNY, n=5, caps=False, kind=WOOD)
            g.tube([(0.45, s_ * 0.25, 0.46), (1.0, s_ * 0.22, 0.6)], 0.022, TIMBER, n=6, kind=WOOD)
            g.tube([(0.45, s_ * 0.25, 0.44), (0.47, s_ * 0.25, 0)], 0.022, TIMBER, n=6, kind=WOOD)


def price(g, x, y, z, color):
    """A small board on a stick, without a price."""
    with g.at(x, y, z, rz=g.rng.uniform(-0.2, 0.2)):
        g.tube([(0, 0, -0.16), (0, 0, 0.02)], 0.007, TIMBER, n=4, caps=False, kind=WOOD)
        cut(g, [(-0.075, 0), (0.075, 0), (0.075, 0.08), (0.0, 0.1), (-0.075, 0.08)], color, -0.012, 0.004, r=0.006, back=True, kind=WOOD)


def bread_stall(g):
    """Far left, for wide screens: loaves under coral cloth."""
    g.zone = 7
    with g.at(-4.55, 1.55, FLOOR, rz=0.42):
        canopy(g, 1.8, (-0.6, 1.9), (0.6, 2.35), (CORAL, CHALK), 7)
        g.box(-0.8, 0.8, -0.45, 0.35, 0.62, 0.68, mix(TIMBER, SAND, 0.35), r=0.02, kind=WOOD, relief="woodx")
        for i in range(5):
            a = -0.8 + 0.32 * i
            g.box(a + 0.004, a + 0.316, -0.42, -0.39, 0.0, 0.62, g.tint(mix(TIMBER, CORAL, 0.3), 0.07), r=0.012, skip="+y-z", kind=WOOD, relief="woodz")
        for i in range(4):
            basket(g, -0.55 + 0.37 * i, -0.15 + 0.12 * (i % 2), 0.68, 0.95, fill=("#C98242", "#E8B46C", "#B8692F"))


def across(g):
    """Sails and a headland far out, right of the houses."""
    g.zone = 8
    g.dense = 0.3
    with g.at(24, 44, -0.3):
        g.blob((14, 3, 2.6), mix(mix(LEAF, SAND, 0.4), "#9FC3D0", 0.4), rings=4, n=18, rough=0.25, seed=5, flat=0.0, relief="sand")
    g.piece = "part:sail"
    sailing(g)
    g.dense = 1.0


def sailing(g):
    """Three boats far out. They have their place in the light map like all that stands still, but are a part."""
    for x, y, c in ((9.5, 14, CHALK), (13.5, 20, CORAL), (7.4, 23, SUNNY)):
        with g.at(x, y, 0, rz=0.4):
            g.tube([(-0.8, 0, 0.18), (-0.4, 0, 0.1), (0.5, 0, 0.1), (0.85, 0, 0.2)], [0.03, 0.17, 0.17, 0.03], NAVY, n=7, kind=WOOD)
            g.tube([(0, 0, 0.1), (0, 0, 1.9)], 0.03, TIMBER, n=5, kind=WOOD)
            g.add([(0.05, 0, 0.4), (0.05, 0, 1.85), (0.85, 0, 0.45), (0.3, -0.12, 0.8)], [[0, 3, 1], [1, 3, 2], [2, 3, 0]], c, face=(0, -1, 0))
            g.add([(-0.05, 0, 0.45), (-0.05, 0, 1.6), (-0.65, 0, 0.5), (-0.25, -0.1, 0.8)], [[0, 3, 1], [1, 3, 2], [2, 3, 0]], CHALK, face=(0, -1, 0))


def props(g):
    g.zone = 5
    g.piece = "barrels"
    crate(g, 1.95, -0.02, FLOOR, 0.15, 0.95, color=mix(TIMBER, BLUE, 0.4))
    barrel(g, 3.35, 0.35, FLOOR, 1.2)
    barrel(g, 3.8, 0.9, FLOOR, 1.1, mix(TIMBER, SEA, 0.45))
    g.zone = 3
    g.piece = "pots"
    pot(g, -1.35, STEPS_AT + 0.82, TERRACE, 1.3, "round", BLUE)
    pot(g, 1.72, STEPS_AT + 1.2, TERRACE, 1.3, "flowers")
    pot(g, -1.62, STEPS_AT + 1.55, TERRACE, 1.2, "agave")
    g.piece = "boxes"
    crate(g, -1.72, -0.35, FLOOR, 0.35, 1.2, fill=(SUNNY, "#F6A13C"))
    crate(g, -2.45, -0.5, FLOOR, -0.1, 1.2, fill=("#E9D9B4", "#D9BE86"))
    g.piece = "pots"
    pot(g, -3.25, 1.95, FLOOR, 1.5, "round")


def parts():
    out = [("boat", hp.boat((3.0, -2.35, 0.03), 0.95, 0.85, (CHALK, SUNNY, BLUE, BLUE, BLUE, NAVY)), None)]
    for i, (x, y, z, near) in enumerate(((-1.08, 2.45, FLOOR, True), (3.0, 1.55, FLOOR, False), (-2.3, -1.3, FLOOR, False), (1.95, STEPS_AT + 1.05, TERRACE, False))):
        out.append((f"lamp-{i + 1}", hp.lamp_post(i, x, y, z, near), None))
    fishy = [(-0.24, 0.0), (-0.12, 0.1), (0.04, 0.115), (0.14, 0.04), (0.24, 0.11), (0.24, -0.11), (0.14, -0.04), (0.04, -0.115), (-0.12, -0.1)]
    coat = [(a * 1.0, b) for a, b in SHIRT]
    out.append(("sign-1", board_sign("sign-1", SHOP[0] + 1.32, SHOP[1] - 0.05, TERRACE + 2.0, coat, CORAL, 1, 61), None))
    out.append(("sign-2", board_sign("sign-2", 1.98, 1.78, FLOOR + 1.8, fishy, SEA, 1, 62), None))
    out.append(("sign-3", board_sign("sign-3", -2.75 + 1.0, 5.7, TERRACE + 1.85, oval(0.2, 0.2, 18), BLUE, 1, 63), None))
    out.append(("bunting", hp.bunting((SHOP[0] + 1.5, SHOP[1] - 0.1, TERRACE + 2.75), (3.0, 1.55, FLOOR + 2.34), 13, 0.3), None))
    out.append(("bunting-2", hp.bunting((-2.6, 5.5, TERRACE + 2.5), (1.95, STEPS_AT + 1.05, TERRACE + 1.86), 13, 0.4, "bunting-2"), None))
    out.append(("sun", sun_plate(), None))
    g = Geo("sail", 43)
    g.dense = 0.3
    sailing(g)
    out.append(("sail", Mesh(g, hand=0, pivot=(9.5, 14, 0), rays=0), None))
    out.append(("mill", sails(), None))
    out += hp.gull("gull-1", (-0.9, 5.0, 5.6), 0.8) + hp.gull("gull-2", (1.6, 8.0, 7.0), -0.7)
    out.append(("flag", flag(), None))
    out.append(("smoke", smoke(), None))
    return out


def sun_plate():
    """What the weather board says today."""
    g = Geo("sun", 41)
    where = (1.2 - 0.23, 1.68, FLOOR + 1.27)
    with g.at(*where):
        star = []
        for i in range(24):
            t = 2 * math.pi * i / 24
            star.append(((0.165 if i % 2 == 0 else 0.115) * math.cos(t), (0.165 if i % 2 == 0 else 0.115) * math.sin(t)))
        cut(g, star, "#F29A3C", -0.03, 0.0, r=0.01, kind=GLAZE)
        with g.at(0, -0.03, 0, rx=math.pi / 2):
            g.lathe([(0.098, 0), (0.09, 0.022), (0.05, 0.036), (0, 0.04)], SUNNY, n=18, caps=False, kind=GLAZE)
    return Mesh(g, pivot=where, rays=0)


def sails():
    """Four cloth sails on a cross that turns."""
    g = Geo("mill", 42)
    x, y = MILL
    where = (x, y - 0.98, ground(x, y) + 1.75)
    with g.at(*where):
        with g.at(rx=math.pi / 2):
            g.lathe([(0.09, -0.2), (0.09, 0.05), (0.05, 0.12), (0, 0.13)], TIMBER, n=10, caps=False, kind=WOOD)
        tips = []
        for i in range(4):
            with g.at(ry=i * math.pi / 2 + 0.35):
                g.tube([(0, -0.03, 0.0), (0, -0.03, 1.25)], [0.028, 0.02], TIMBER, n=5, kind=WOOD)
                sail = [(0.0, -0.045, 0.22), (0.02, -0.045, 1.2), (0.5, -0.12, 1.02), (0.12, -0.07, 0.2), (0.2, -0.13, 0.75)]
                f = [[0, 4, 1], [1, 4, 2], [2, 4, 3], [3, 4, 0]]
                g.add(sail, f, g.tint(CHALK if i % 2 else mix(CHALK, SAND, 0.4), 0.03), axis=(0, 1, 0), face=(0, -1, 0))
                g.add([(p, q + 0.014, s) for p, q, s in sail], f, mix(CHALK, SAND, 0.5), axis=(0, 1, 0), face=(0, 1, 0))
    return Mesh(g, hand=0, pivot=where, rays=0)


def smoke():
    """Over the grill."""
    g = Geo("smoke", 27)
    where = (3.05, 0.0, FLOOR + 0.95)
    with g.at(*where):
        for x, z, r, k in ((0, 0, 0.09, 1), (0.08, 0.16, 0.12, 2), (0.02, 0.35, 0.15, 3), (0.14, 0.44, 0.11, 4)):
            with g.at(x, 0, z):
                g.blob((r, r, r * 0.9), "#F4EEE6", rings=5, n=9, rough=0.12, seed=k)
    return Mesh(g, hand=0, pivot=where, rays=24)


def flag():
    g = Geo("flag", 26)
    x, y, z = SHOP[0], SHOP[1] + 0.02, TERRACE + 4.24
    with g.at(x, y, z):
        g.tube([(0, 0, -0.1), (0, 0, 0.75)], 0.018, TIMBER, n=6, kind=WOOD)
        with g.at(0, 0, 0.77):
            g.blob(0.034, SUNNY, rings=4, n=7, rough=0, kind=METAL)
        for back in (0, 1):
            g.grid(lambda u, v: (0.02 + 0.55 * u, 0.04 * math.sin(u * 5.5) * u + 0.012 * back, 0.7 - (0.32 - 0.05 * u) * v - 0.05 * u), 8, 3,
                   lambda a, b, c: lin(CORAL) if (0.7 - c) / 0.36 < 0.5 else lin(CHALK), flip=not back, axis=(0, 1, 0))
    return Mesh(g, pivot=(x, y, z), rays=0)


def water(solid):
    xs = np.concatenate([[SIDE - 0.05, SIDE + 0.12], np.arange(1.3, 4.2, 0.3), [4.3, 4.6, 5.2, 6.2, 7.5, 9.5, 13, 20, 34, 60]])
    ys = np.concatenate([[-12, -9, -7.5, -6.6, -6], np.arange(-5.5, -0.7, 0.35), [-0.62, -0.5, -0.2, 0.4, 1.2, 2.2, 3.2, 4.6, 6.5, 9, 12, 16, 21, 28, 40, 65, 100]])
    land = lambda x, y: y > FRONT and x < EAST or (y >= 7 and x < 5)

    def shore(x, y):
        d = [9.0]
        if y < FRONT:
            d += [x - SIDE, FRONT - y if x < EAST else 9]
        if x > EAST - 0.1 and FRONT < y < 5:
            d.append(x - EAST)
        return min(d)
    return sea("water", xs, ys, land, shore, solid)


T = FLOOR + 0.725
SPOTS = {
    "spot-a": Spot((0.5, -0.35, FLOOR), 0.35), "spot-b": Spot((1.32, 0.05, FLOOR), 0.1),
    **slots(TABLE[0], TABLE[1] + 0.21, T), "tray": Spot((TABLE[0], TABLE[1] - 0.45, T)),
    "find-1": Spot((-1.1, -2.75, FLOOR), size=0.34),
    "find-2": Spot((-1.72, -0.35, FLOOR + 0.42), size=0.34),
    "find-3": Spot((1.95, -0.02, FLOOR + 0.32), size=0.34),
    "find-4": Spot((0.3, -2.7, FLOOR), size=0.34),
    "find-5": Spot((0.92, -0.95, FLOOR + 0.035), size=0.34),
    "find-6": Spot((-0.45, 1.98, FLOOR), size=0.43),
    "find-7": Spot((-0.62, STEPS_AT + 0.16, FLOOR + 0.187), size=0.48),
    "find-8": Spot((-0.25, 4.62, TERRACE + 0.01), size=0.52),
    "find-9": Spot((0.15, 5.37, TERRACE + 1.9), size=0.4),
    "find-10": Spot((0.1, 5.32, TERRACE + 0.55), size=0.36),
}
SHOTS = {
    "wide": (shot((0.0, 0.8, 2.35), 11.6, 0, 9), shot((0.3, 0.8, 1.95), 10.6, 2, 8)),
    "talk": (shot((0.72, -0.3, 1.2), 5.0, 16, 9), shot((0.85, -0.2, 1.3), 5.2, 14, 8)),
    "table": (shot((TABLE[0], TABLE[1] + 0.05, 1.32), 4.9, 0, 32), shot((TABLE[0] + 0.1, TABLE[1] + 0.1, 1.45), 4.8, 0, 27)),
}


def lamps():
    out = [((-1.08, 2.45, FLOOR + 2.08), 1.0), ((3.0, 1.55, FLOOR + 2.08), 1.0), ((-2.3, -1.3, FLOOR + 2.08), 1.1), ((1.95, STEPS_AT + 1.05, TERRACE + 2.08), 1.0)]
    out += [((-0.35, 4.85, TERRACE + 1.45), 0.3), ((1.0, 5.2, TERRACE + 1.4), 0.25), ((-2.75, 5.3, TERRACE + 1.4), 0.4), ((3.2, 5.6, TERRACE + 1.4), 0.4), ((0.15, 5.2, TERRACE + 3.4), 0.3)]
    return out


if __name__ == "__main__":
    run(Place("market", ZONES, [paving, quay, front_table, flower_stall, green_stall, fish_quay, shop, houses, bread_stall, hill, across, stories, props], parts, SPOTS, SHOTS, lamps(),
              people=("teo", "rosa"), water=water,
              fill=(((-0.35, 4.3, 2.5), (-0.35, 5.6, 2.05), 1.0, 2.2),)))
