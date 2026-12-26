# SPDX-License-Identifier: Apache-2.0
"""The harbour: quay, houses, street, beach huts and lighthouse with their baked light, and what comes back to them.

    blender -b --factory-startup -P tools/models/harbour.py -- [out=DIR] [samples=N] [size=N] [view=NAME ...]
"""
import math
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402

import kit  # noqa: E402
from kit import BLUE, CHALK, CLAY, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, Geo, Mesh, lin, mix  # noqa: E402

STONE, STONE_DARK = mix("#CDBFAE", CHALK, 0.1), lin("#A8998C")
ROOFS = [lin("#D9774F"), lin("#C9653F"), lin("#E08B60"), lin("#D06F4B")]
PANE, IRON, ROPE = lin("#2C5566"), lin("#2B3352"), lin("#D9BC8A")
ZONES = ["quay", "street", "house-a", "house-b", "house-c", "house-d", "huts", "hill", "lighthouse", "props"]
QUAY = 0.5
BOLLARDS = [(-2.25, 0.2), (1.38, 0.2), (3.2, 0.2), (4.55, -1.9)]
# Where the camera can go; what never faces it is left out of the file.
EYES = [(x, y, z) for x in (0, -5, 5, -2.5, 2.5, -1.2, 1.2) for y in (-9, -6, -3) for z in (2.7, 0.9, 4.2)]


# ---- the ground --------------------------------------------------------------------------------

def smooth(a, b, x):
    t = min(1, max(0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def street_x(y):
    """The middle of the street: straight past the shops, then bending behind them."""
    return 0.05 + 0.5 * smooth(6.5, 12, y) * (y - 6.5) * 0.35


def street_z(y):
    return QUAY + 1.45 * smooth(2.4, 10.5, y) + 0.1 * max(0, y - 10.5)


def ground(x, y):
    z = street_z(y)
    d = abs(x - street_x(y))
    left = x < street_x(y)
    # The hill rises on the right, the left falls away to the sea behind the huts.
    rise = 0.55 * smooth(3.4, 7.5, x) * smooth(3, 9, y) * (1 + 0.12 * (y - 3)) if not left else 0
    fall = smooth(3.6, 7.5, -x) * (z - 0.55) * 0.9 if left else 0
    far = smooth(12, 17, y) * (z + 0.8)
    lump = 0.10 * kit.noise([(x, y, 0)], 0.55, 9)[0] * smooth(1.2, 3, d) * smooth(2.8, 5, y)
    return z + rise - fall - far + lump


def beach_height(x, y):
    if y > 3.1:
        return ground(x, y) - 0.08
    z = 0.62 * smooth(-3.6, 1.6, y) - 0.42 * (1 - smooth(-5.5, -2.0, y)) + 0.02
    inland = smooth(1.4, 3.1, y)
    z += (ground(x, 3.1) - z) * inland + 0.03 * kit.noise([(x, y, 0)], 1.1, 8)[0] * (1 - inland)
    # Lower than the stones of the quay, then down into the pool.
    z += (min(z, QUAY - 0.06) - z) * smooth(-5.2, -4.3, x) * (1 - inland)
    if x > -4.15 and y > -0.05:
        return min(z, 0.3)
    return z + (-0.4 - z) * smooth(-4.75, -3.5, x) * (1 - smooth(-0.35, -0.05, y))


def land(g):
    ys = [0.33, 1.0, 1.8, 2.5, 3.1, 3.8, 4.6, 5.4, 6.2, 7.0, 7.8, 8.6, 9.5, 10.5, 11.6, 12.8, 14.2, 16, 18]
    xs = [-13, -10.5, -8.5, -7.2, -6.2, -5.4, -4.7, -4.1, -3.5, -2.8, -2.1, -1.5, -1.0, -0.5, 0, 0.5, 1.0, 1.5, 2.1, 2.8, 3.5, 4.2, 5, 6, 7.2, 8.8, 10.8, 13]
    cobble, grass, dune = mix("#C9B8A6", CHALK, 0.12), mix(LEAF, SAND, 0.25), mix(SAND, "#D9BE86", 0.4)

    def color(x, y, z):
        d = abs(x - street_x(y))
        paved = max(1 - smooth(0.95, 1.5, d), 1 - smooth(2.6, 3.2, y))
        wild = mix(dune, grass, smooth(-7, -3.5, x + 0.8 * kit.noise([(x, y, 3)], 0.6, 2)[0]))
        return mix(wild, cobble, paved)

    def sheet(x_from, x_to, y_from, y_to, relief, dense=1.0):
        gx, gy = [x for x in xs if x_from <= x <= x_to], [y for y in ys if y_from <= y <= y_to]
        g.dense = dense
        g.grid(lambda u, v: (u, v, ground(u, v)), np.array(gx, float), np.array(gy, float), color, relief=relief)
        g.dense = 1.0

    g.zone = 0
    sheet(-4.1, 13, 0.33, 3.1, "cobble", 1.15)
    g.zone = 1
    sheet(-1.5, 1.5, 3.1, 10.5, "cobble", 1.1)
    g.zone = 7
    sheet(-13, -1.5, 3.1, 18, "sand", 0.6)
    sheet(1.5, 13, 3.1, 18, "sand", 0.6)
    sheet(-1.5, 1.5, 10.5, 18, "sand", 0.6)
    # The beach on the left, from the dune into the water.
    g.zone = 6

    beach = lambda u, v: (u, v, beach_height(u, v))
    wet, dry = mix("#C9A772", SAND, 0.2), lin("#EFD6A2")
    g.grid(beach, np.array([-13, -10.5, -9, -8, -7.2, -6.6, -6, -5.4, -4.9, -4.5, -4.1, -3.7, -3.4]), np.array([-5.6, -4.4, -3.6, -3, -2.5, -2, -1.4, -0.7, -0.3, 0, 0.7, 1.4, 2.2, 3.1, 3.4]),
           lambda x, y, z: mix(wet, dry, smooth(-0.02, 0.18, z)), relief="sand")


def quay(g):
    g.zone = 0
    r = g.rng

    def wall(x0, x1, y, face=-1):
        """Two rows of blocks under round capstones, along x."""
        x = x0
        while x < x1 - 0.05:
            w = min(r.uniform(0.5, 0.72), x1 - x)
            if x1 - x - w < 0.3:
                w = x1 - x
            g.box(x + 0.006, x + w - 0.006, y - 0.09 + r.uniform(-0.01, 0.01), y + 0.36, QUAY - 0.13, QUAY + 0.035 + r.uniform(-0.008, 0.008), g.tint(STONE, 0.05), r=0.04, skip="-z", relief="clay")
            x += w
        for row, (lo, hi) in enumerate(((0.02, 0.38),)):
            x = x0 - 0.25 * row
            while x < x1:
                w = r.uniform(0.42, 0.62)
                a, b = max(x, x0), min(x + w, x1)
                if b - a > 0.08:
                    c = g.tint(mix(STONE_DARK, STONE, 0.35 if row == 0 else 0.0), 0.07)
                    g.box(a + 0.008, b - 0.008, y + r.uniform(-0.02, 0.015), y + 0.2, lo, hi - 0.015, c, r=0.035, skip="+y-z", relief="rock")
                x += w

    wall(-4.15, 4.3, 0.0)
    # Dark mortar behind the stones, so that no light comes through the joints.
    mortar = mix(STONE_DARK, "#5C5148", 0.6)
    for y, z in ((0.05, QUAY - 0.02), (0.3, QUAY - 0.02)):
        g.add([(-4.15, y, -0.1), (4.6, y, -0.1), (4.6, y, z), (-4.15, y, z)], [[0, 1, 2, 3]], mortar, face=(0, -1, 0))
    g.add([(-4.15, 0.05, QUAY - 0.02), (4.6, 0.05, QUAY - 0.02), (4.6, 0.4, QUAY - 0.02), (-4.15, 0.4, QUAY - 0.02)], [[0, 1, 2, 3]], mortar, face=(0, 0, 1))
    g.add([(4.35, -3.6, -0.1), (4.35, 0.1, -0.1), (4.35, 0.1, QUAY - 0.02), (4.35, -3.6, QUAY - 0.02)], [[0, 1, 2, 3]], mortar, face=(-1, 0, 0))
    g.add([(4.35, -3.6, QUAY - 0.02), (4.7, -3.6, QUAY - 0.02), (4.7, 0.4, QUAY - 0.02), (4.35, 0.4, QUAY - 0.02)], [[0, 1, 2, 3]], mortar, face=(0, 0, 1))
    g.box(4.22, 4.62, -0.1, 0.3, 0.0, QUAY + 0.04, STONE, r=0.05, skip="-z", relief="rock")
    wet = mix(STONE_DARK, DEEP, 0.35)
    g.box(-4.15, 4.35, 0.012, 0.3, -0.5, 0.04, wet, r=0.02, skip="-z+y", relief="rock")
    g.box(4.312, 4.6, -3.6, 0.1, -0.5, 0.04, wet, r=0.02, skip="-z+x", relief="rock")
    # The arm on the right reaches out towards the viewer.
    with g.at(4.3, 0, 0, rz=-math.pi / 2):
        wall(0.0, 3.6, 0.0)
    with g.at(4.3, -3.6, 0):
        wall(-0.1, 2.4, 0.0)
    g.grid(lambda u, v: (4.55 + u * 8, -3.35 + v * 3.7, QUAY), 6, 5, lambda x, y, z: mix("#C9B8A6", CHALK, 0.12), relief="cobble")
    with g.at(-4.15, 0.0, 0, rz=math.pi / 2):
        for i in range(6):
            g.box(0.5 * i + 0.006, 0.5 * i + 0.494, -0.06, 0.16, -0.3, QUAY + 0.03 + r.uniform(-0.01, 0.01), g.tint(STONE, 0.05), r=0.04, skip="-z", relief="clay")
    # Steps from the quay down to the water, left of the middle.
    for i in range(3):
        g.box(-3.7, -2.75, -0.24 - 0.24 * i, 0.0 - 0.24 * i, -0.4, QUAY - 0.16 - 0.17 * i, g.tint(STONE, 0.05), r=0.03, skip="-z", relief="clay")

    def bollard(x, y, n):
        with g.at(x, y, QUAY):
            g.lathe([(0.12, 0), (0.1, 0.05), (0.075, 0.12), (0.075, 0.2), (0.125, 0.25), (0.12, 0.31), (0.09, 0.335), (0.045, 0.35), (0, 0.353)], IRON, n=n, caps=False, kind=METAL)
    for (x, y), n in zip(BOLLARDS, (12, 18, 14, 10)):
        bollard(x, y, n)
    from harbour_parts import mooring
    mooring(g)
    # A coil of rope.
    pts = [(math.cos(t) * (0.2 - 0.004 * t), math.sin(t) * (0.2 - 0.004 * t), QUAY + 0.05 + 0.011 * t) for t in np.linspace(0, 6 * math.pi, 46)]
    with g.at(-1.15, 0.5, 0):
        g.tube(pts, 0.032, ROPE, n=6)


def jetty(g):
    """The planks the viewer stands on, and the walk along the left side of the pool."""
    g.zone = 9
    r = g.rng
    top = 0.34

    def planks(x0, x1, y0, y1, along_x):
        a, b = (y0, y1) if along_x else (x0, x1)
        n = round((b - a) / 0.2)
        for i in range(n):
            s, t = a + (b - a) * i / n + 0.008, a + (b - a) * (i + 1) / n - 0.008
            c = g.tint(mix(TIMBER, SAND, r.uniform(0.15, 0.4)), 0.07)
            z = top + r.uniform(-0.008, 0.008)
            e, f = r.uniform(-0.05, 0.05), r.uniform(-0.05, 0.05)
            if along_x:
                g.box(x0 + e, x1 + f, s, t, z - 0.055, z, c, r=0.014, skip="-z", kind=WOOD, relief="woodx")
            else:
                g.box(s, t, y0 + e, y1 + f, z - 0.055, z, c, r=0.014, skip="-z", kind=WOOD, relief="woody")
    # Across the front, planks seen end to end, then the walk to the steps.
    g.dense = 1.4
    planks(-3.6, 2.6, -4.95, -4.05, False)
    g.dense = 1.0
    planks(-3.6, -2.75, -4.0, -0.75, True)
    planks(-2.74, -0.98, -1.12, -0.12, False)
    beam = mix(TIMBER, "#6B4630", 0.45)
    g.box(-2.74, -0.96, -1.17, -1.08, top - 0.17, top - 0.055, beam, r=0.02, kind=WOOD, relief="woodx")
    g.box(-1.06, -0.97, -1.1, -0.1, top - 0.17, top - 0.055, beam, r=0.02, kind=WOOD, relief="woody")
    g.box(-3.65, 2.65, -4.1, -4.0, top - 0.17, top - 0.055, beam, r=0.02, kind=WOOD, relief="woodx")
    g.box(-2.84, -2.74, -4.0, -0.7, top - 0.17, top - 0.055, beam, r=0.02, kind=WOOD, relief="woody")
    for x, y, h, n in ((-2.72, -3.95, 0.62, 10), (-2.72, -2.4, 0.55, 10), (-0.95, -1.12, 0.56, 14), (-0.95, -4.0, 0.5, 14), (1.2, -4.0, 0.52, 14), (2.62, -4.0, 0.66, 10), (-3.62, -2.4, 0.5, 9)):
        lean = r.uniform(-0.03, 0.03)
        g.tube([(x, y, -0.5), (x + lean, y, h - 0.05), (x + lean, y, h - 0.015), (x + lean, y, h)], [0.078, 0.073, 0.064, 0.045], g.tint(beam, 0.08), n=n, kind=WOOD, relief="woodz")
        g.tube([(x + lean + 0.074 * math.cos(t), y + 0.074 * math.sin(t), h - 0.13 + 0.012 * math.sin(3 * t)) for t in np.linspace(0, 2 * math.pi, 13)[:-1]], 0.018, ROPE, n=4, closed=True)


# ---- houses ------------------------------------------------------------------------------------

def window(g, x, z, w, h, frame=CHALK, shut=None, box=None, arch=None, bars=True, warm=1.0, deep=0.055, inside=None):
    """On a wall that faces -Y at y = 0."""
    with g.at(x, 0, z):
        g.ring(w, h, 0.07, deep, frame, top=arch, relief="clay")
        ztop = h - (arch or 0)
        if arch:
            t = np.linspace(0, math.pi, 9)
            v = [(-w / 2, -0.016, 0), (w / 2, -0.016, 0)] + [(w / 2 * math.cos(a), -0.016, ztop + arch * math.sin(a)) for a in t]
            f = [[0, 1, 2]] + [[0, i, i + 1] for i in range(2, 10)]
        else:
            v, f = [(-w / 2, -0.016, 0), (w / 2, -0.016, 0), (w / 2, -0.016, h), (-w / 2, -0.016, h)], [[0, 1, 2, 3]]
        c = np.array([PANE * 0.75 if p[2] < h * 0.5 else mix(PANE, "#8FC3C9", 0.45) for p in v]) if inside is None else lin(inside)
        g.add(v, f, c, kind=GLASS, glow=warm, relief="smooth")
        if bars:
            g.box(-0.014, 0.014, -0.032, -0.006, 0, h - 0.01, frame, r=0.006, skip="+y+z-z", kind=WOOD)
            g.box(-w / 2, w / 2, -0.03, -0.006, h * 0.56 - 0.013, h * 0.56 + 0.013, frame, r=0.006, skip="+y+x-x", kind=WOOD)
        g.box(-w / 2 - 0.1, w / 2 + 0.1, -0.12, 0.0, -0.09, -0.03, frame, r=0.02, skip="+y")
        if shut is not None:
            sw = w * 0.52
            for side in (-1, 1):
                with g.at(side * (w / 2 + 0.075), -0.03, 0, rz=side * g.rng.uniform(0.10, 0.34)):
                    a, b = (0, sw) if side > 0 else (-sw, 0)
                    c = g.tint(shut, 0.05)
                    g.box(a, b, -0.018, 0.018, -0.02, ztop + 0.02, c, r=0.012, kind=WOOD, relief="woodz")
                    n = max(3, round(ztop / 0.11)) if g.dense >= 1 else 0
                    for i in range(n):
                        z0 = 0.045 + (ztop - 0.09) * i / n
                        v = [(a + 0.035, -0.02, z0), (b - 0.035, -0.02, z0), (b - 0.035, -0.036, z0 + 0.018), (a + 0.035, -0.036, z0 + 0.018), (a + 0.035, -0.02, z0 + 0.075), (b - 0.035, -0.02, z0 + 0.075)]
                        g.add(v, [[0, 1, 2, 3], [3, 2, 5, 4]], c * 0.93, kind=WOOD, axis=(0.001, 1, 0.3))
        if box is not None:
            g.box(-w / 2 - 0.06, w / 2 + 0.06, -0.25, -0.115, -0.13, 0.0, box, r=0.02, kind=WOOD, relief="woodx")
            flowers(g, -w / 2, w / 2, -0.185, 0.0)


def bakery(g, w, h):
    """Bread below, cakes on a shelf above. Flat from front to back, for a shallow window."""
    crust, pale = lin("#C98242"), lin("#E8B46C")
    g.box(-w / 2, w / 2, -0.13, -0.01, 0, 0.035, TIMBER, r=0.01, skip="+y-z", kind=WOOD, relief="woodx")
    g.box(-w / 2, w / 2, -0.11, -0.01, h * 0.53, h * 0.53 + 0.028, TIMBER, r=0.01, skip="+y", kind=WOOD, relief="woodx")
    for i, x in enumerate((-0.33, -0.2)):
        with g.at(x * w / 0.9, -0.075, 0.14, ry=0.12 * (1 - 2 * i)):
            g.blob((0.055, 0.04, 0.125), g.tint(crust, 0.05), rings=6, n=10, rough=0.04, relief="smooth")
            for k in (-0.05, 0, 0.05):
                g.tube([(-0.032, -0.036, k - 0.012), (0, -0.045, k), (0.032, -0.036, k + 0.012)], [0.004, 0.008, 0.004], "#F3D6A0", n=5, caps=False)
    with g.at(0.02, -0.075, 0.115):
        g.blob((0.12, 0.045, 0.085), g.tint(crust, 0.04), rings=6, n=12, rough=0.04, relief="smooth")
        for a in (-0.5, 0.5):
            g.tube([(-0.05 * math.cos(a), -0.045, -0.05 * math.sin(a)), (0, -0.052, 0), (0.05 * math.cos(a), -0.045, 0.05 * math.sin(a))], [0.005, 0.009, 0.005], "#F3D6A0", n=5, caps=False)
    for x, z in ((0.22, 0.075), (0.33, 0.075), (0.275, 0.15)):
        with g.at(x * w / 0.9, -0.075, z):
            g.blob((0.056, 0.042, 0.045), g.tint(pale, 0.06), rings=5, n=9, rough=0.04, relief="smooth")
    base = h * 0.53 + 0.028
    for x, r, cake, ice, top in ((-0.27, 0.1, "#F6D7A2", "#F59C94", CORAL), (0.03, 0.085, "#8A5638", CHALK, SUNNY), (0.29, 0.095, "#F6D7A2", mix(SEA, CHALK, 0.55), CORAL)):
        with g.at(x * w / 0.9, -0.07, base, s=(1, 0.5, 1)):
            g.lathe([(r * 0.5, 0), (r * 0.35, 0.02), (r * 1.15, 0.035), (r * 1.15, 0.045)], CHALK, n=14, caps=False, kind=GLAZE)
            g.lathe([(r, 0.045), (r, 0.1)], cake, n=14, caps=False)
            g.lathe([(r * 1.04, 0.09), (r * 1.05, 0.115), (r * 0.9, 0.132), (0, 0.136)], ice, n=14, caps=False, kind=GLAZE)
            with g.at(0, 0, 0.15):
                g.blob(0.022, top, rings=4, n=8, rough=0, kind=GLAZE)


def hatter(g, w, h):
    """Hats on their stands."""
    g.box(-w / 2, w / 2, -0.13, -0.01, 0, 0.035, TIMBER, r=0.01, skip="+y-z", kind=WOOD, relief="woodx")
    for x, tall, brim, crown, color, band in ((-0.23, 0.2, 0.13, 0.075, "#EBC67A", CORAL), (0.03, 0.36, 0.115, 0.07, PLUM, SUNNY), (0.25, 0.16, 0.12, 0.072, mix(SEA, CHALK, 0.15), CHALK)):
        with g.at(x * w / 0.72, -0.075, 0.035, s=(1, 0.5, 1)):
            g.lathe([(0.05, 0), (0.045, 0.012), (0.012, 0.02), (0.012, tall)], TIMBER, n=10, caps=False, kind=WOOD)
            with g.at(0, 0, tall - 0.02, ry=0.12 * (1 if x > 0 else -1)):
                g.lathe([(brim * 0.9, -0.012), (brim, 0.0), (brim * 0.94, 0.012), (crown + 0.01, 0.016), (crown, 0.022)], color, n=16, caps=False)
                g.lathe([(crown * 1.03, 0.016), (crown * 1.02, 0.045)], band, n=16, caps=False)
                g.lathe([(crown, 0.045), (crown * 0.96, 0.085), (crown * 0.75, 0.108), (0, 0.112)], color, n=16, caps=False)


def flowers(g, x0, x1, y, z, tall=0.1, colors=(CORAL, SUNNY, "#F6A9A0", CHALK)):
    r = g.rng
    n = max(2, round((x1 - x0) / 0.13))
    near = g.m.translation.y < 4
    for i in range(n):
        x = x0 + (x1 - x0) * (i + 0.5) / n
        with g.at(x, y + r.uniform(-0.02, 0.02), z + tall * 0.4):
            g.blob((0.085, 0.075, tall * r.uniform(0.7, 1)), g.tint(LEAF, 0.12), rings=4 if near else 3, n=8 if near else 6, rough=0.18, seed=r.randrange(99), relief="leaf")
        for _ in range(2):
            with g.at(x + r.uniform(-0.06, 0.06), y - r.uniform(0.02, 0.08), z + tall * r.uniform(0.5, 1.25)):
                g.blob(r.uniform(0.026, 0.036), g.tint(r.choice(colors), 0.05), rings=3 if near else 2, n=6 if near else 5, rough=0, relief="smooth")


def door(g, x, w, h, color, frame=CHALK, glass=True):
    with g.at(x, 0, 0):
        g.ring(w, h, 0.09, 0.07, frame, top=w * 0.42)
        ztop = h - w * 0.42
        t = np.linspace(0, math.pi, 9)
        v = [(-w / 2, -0.024, 0), (w / 2, -0.024, 0)] + [(w / 2 * math.cos(a), -0.024, ztop + w * 0.42 * math.sin(a)) for a in t]
        g.add(v, [[0, 1, 2]] + [[0, i, i + 1] for i in range(2, 10)], g.tint(color, 0.03), kind=WOOD, relief="woodz")
        dark = lin(color) * 0.8 if isinstance(color, str) else color * 0.8
        for z0, z1 in ((0.1, h * 0.4), (h * 0.46, ztop - 0.03)) if g.dense >= 1 else ():
            for s in (-1, 1):
                a, b = sorted((s * 0.035, s * (w / 2 - 0.05)))
                pane = glass and z0 > 0.2
                g.box(a, b, -0.042, -0.015, z0, z1, PANE if pane else dark, r=0.012, skip="+y", kind=GLASS if pane else WOOD, glow=1.0 if pane else 0, relief="smooth" if pane else "woodz")
        with g.at(0.0, -0.06, h * 0.43):
            g.blob(0.028, SUNNY, rings=4, n=8, rough=0, kind=METAL)
        g.box(-w / 2 - 0.12, w / 2 + 0.12, -0.26, 0.02, -0.1, 0.045, STONE, r=0.03, skip="+y-z")


def wall_tiles(g, x0, x1, z0, z1, gaps=(), size=0.19):
    """Glazed tiles in blue and white. gaps: (from, to, top) kept free for doors and windows."""
    n, m = round((x1 - x0) / size), round((z1 - z0) / size)
    a, b = (x1 - x0) / n, (z1 - z0) / m
    dark, pale = lin(BLUE), mix(CHALK, "#DDE7F2", 0.5)
    for i in range(n):
        for j in range(m):
            x, z = x0 + a * (i + 0.5), z0 + b * (j + 0.5)
            if any(p < x < q and z < t for p, q, t in gaps):
                continue
            e = 0.006
            c0, c1 = g.tint(dark, 0.09), g.tint(pale, 0.03)
            X, Z, y = a / 2 - e, b / 2 - e, -0.022 - g.rng.uniform(0, 0.004)
            mids = [(0, -Z), (X, 0), (0, Z), (-X, 0)]
            corners = [(X, -Z), (X, Z), (-X, Z), (-X, -Z)]
            put = lambda pts: [(x + p, y, z + q) for p, q in pts]
            g.add(put(mids), [[0, 1, 2, 3]], c1, kind=GLAZE, relief="smooth")
            v, f = [], []
            for k in range(4):
                v += put([mids[k], corners[k], mids[(k + 1) % 4]])
                f.append([3 * k, 3 * k + 1, 3 * k + 2])
            g.add(v, f, c0, kind=GLAZE, relief="smooth", axis=(0, 1, 0))
    x = x0 - 0.01
    for p, q, _ in list(gaps) + [(x1 + 0.01, 0, 0)]:
        if p - x > 0.03:
            g.box(x, p, -0.05, 0, z1, z1 + 0.05, BLUE, r=0.018, skip="+y", kind=GLAZE)
        x = q


def chimney(g, x, y, z, h=0.5):
    with g.at(x, y, z):
        g.block(-0.13, 0.13, -0.13, 0.13, -0.3, h, CHALK, r=0.03, skip="-z", relief="plaster")
        g.box(-0.18, 0.18, -0.18, 0.18, h, h + 0.07, TERRA, r=0.025)
        for s in (-1, 1):
            with g.at(s * 0.07, 0, h + 0.07):
                g.lathe([(0.05, 0), (0.045, 0.1), (0.055, 0.12), (0.03, 0.12), (0.03, 0.04)], TERRA, n=8, caps=False)


def eaves_house(g, w, d, h, rise, color, trim, cols=9, rows=5):
    """Walls from (−w/2, 0) back to d, with one roof slope towards the viewer."""
    g.block(-w / 2, w / 2, 0, d, -0.6, h, color, r=0.07, div=(5, 2, 4), skip="-z+z", relief="plaster", taper=0.01)
    g.box(-w / 2 - 0.05, w / 2 + 0.05, -0.06, d + 0.05, h - 0.12, h + 0.02, trim, r=0.03, relief="clay")
    over, half = 0.17, d / 2
    slope = Vector((0, half + over, rise * (1 + over / half)))
    start = Vector((-w / 2 - 0.13, -over, h + 0.03 - rise * over / half))
    g.tiles(start, (w + 0.26, 0, 0), slope, cols, rows, ROOFS, relief="clay")
    under = [tuple(start + Vector((x, 0, -0.012)) + slope * t) for x, t in ((0.02, 0.02), (w + 0.24, 0.02), (w + 0.24, 1), (0.02, 1))]
    g.add(under, [[0, 1, 2, 3]], ROOFS[1] * 0.8, face=(0, -1, 1))
    # The slope behind, plain, and the gables.
    y1, z1 = half, h + 0.03 + rise
    a, b = -w / 2 - 0.13, w / 2 + 0.13
    g.add([(-w / 2, y1, z1), (w / 2, y1, z1), (w / 2, d, h), (-w / 2, d, h)], [[0, 1, 2, 3]], TERRA)
    for s in (-1, 1):
        x = s * w / 2 * 0.985
        f = [0, 1, 2] if s > 0 else [2, 1, 0]
        g.add([(x, 0.02, h), (x, d - 0.02, h), (x, half, h + rise)], [f], color, relief="plaster")
        low, x = h - rise * over / half, s * (w / 2 + 0.13)
        for look in (-1, 1):
            for y0, y1_, z0, z1_ in ((-over, half, low, h + rise),):
                g.add([(x, y0, z0 - 0.02), (x, y1_, z1_ - 0.02), (x, y1_, z1_ + 0.06), (x, y0, z0 + 0.06)], [[0, 1, 2, 3]], TERRA, face=(look, 0, 0))
    g.add([(a, -over + 0.01, h + 0.026 - rise * over / half), (b, -over + 0.01, h + 0.026 - rise * over / half), (b, 0.05, h), (a, 0.05, h)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
    for s in (-1, 1):
        X = (s * w / 2 * 0.97, s * (w / 2 + 0.13))
        g.add([(X[0], -over, h - rise * over / half), (X[1], -over, h - rise * over / half), (X[1], half, h + rise), (X[0], half, h + rise)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
    g.tube([(x, y1, z1 + 0.035 + 0.01 * math.sin(9 * x)) for x in np.linspace(a - 0.02, b + 0.02, 9)], 0.07, ROOFS[1], n=8)


def gable_house(g, w, d, h, rise, color, trim, rows=7, cols=5):
    """Walls with the gable towards the viewer and a round-edged parapet along it."""
    g.block(-w / 2, w / 2, 0, d, -0.6, h, color, r=0.07, div=(5, 2, 4), skip="-z+z", relief="plaster", taper=0.01)
    n = 8
    line = [(-w / 2 + w * i / n, h + rise * (1 - abs(2 * i / n - 1))) for i in range(n + 1)]
    v = [(x * 0.985, 0.0, z) for x, z in line] + [(x * 0.985, 0.0, h - 0.02) for x, _ in line]
    g.add(v, [[n + 1 + i, n + 2 + i, i + 1, i] for i in range(n)], color, relief="plaster")
    g.box(-w / 2 - 0.05, w / 2 + 0.05, -0.05, 0.1, h - 0.09, h + 0.0, trim, r=0.025)
    out = 0.12
    for s in (-1, 1):
        edge = Vector((s * (w / 2 + out), 0, h - rise * out / (w / 2) + 0.02))
        ridge = Vector((0, 0, h + rise + 0.02))
        up = ridge - edge
        g.tiles((edge.x, 0.06 if s > 0 else d + 0.1, edge.z), (0, (d + 0.04) * (1 if s > 0 else -1), 0), tuple(up), cols, 5, ROOFS)
        side = up.normalized()
        low = Vector((0, 0, -0.012))
        under = [tuple(edge + low + Vector((0, 0.08, 0))), tuple(edge + low + Vector((0, d + 0.08, 0))), tuple(ridge + low + Vector((0, d + 0.08, 0))), tuple(ridge + low + Vector((0, 0.08, 0)))]
        g.add(under, [[0, 1, 2, 3]], ROOFS[1] * 0.8, face=(s, 0, 1))
        g.add([(edge.x, 0.02, edge.z + 0.01), (s * w / 2 * 0.96, 0.02, h + 0.02), (s * w / 2 * 0.96, d, h + 0.02), (edge.x, d + 0.1, edge.z + 0.01)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
        g.tube([tuple(edge + Vector((0, -0.01, 0.03)) - side * 0.05), tuple(edge + up * 0.5 + Vector((0, -0.01, 0.045))), tuple(ridge + Vector((0, -0.01, 0.03)))], 0.075, trim, n=8)
    g.tube([(0, y, h + rise + 0.05) for y in np.linspace(0, d + 0.1, 5)], 0.065, ROOFS[1], n=7)
    with g.at(0, 0.0, h + rise + 0.05):
        g.blob(0.105, trim, rings=5, n=10, rough=0.04)


def houses(g):
    # A: the shop on the left of the quay, low, with glazed tiles and a wide window.
    g.zone = 2
    with g.at(-2.2, 2.95, QUAY, rz=0.03):
        eaves_house(g, 2.1, 1.9, 2.05, 0.72, mix("#F2B9A0", CORAL, 0.12), CHALK)
        wall_tiles(g, -1.03, 1.03, 0.05, 0.62, gaps=((-0.98, -0.27, 2),))
        door(g, -0.63, 0.56, 1.42, SEA)
        window(g, 0.38, 0.7, 0.94, 0.66, bars=False, deep=0.15, inside=mix("#7A5136", SUNNY, 0.12))
        with g.at(0.38, 0, 0.7):
            bakery(g, 0.94, 0.66)
        chimney(g, -0.6, 1.25, 2.6)
        # A small dormer in the roof.
        with g.at(-0.05, 0.22, 2.12):
            g.block(-0.3, 0.3, 0, 0.8, 0, 0.42, mix("#F2B9A0", CORAL, 0.12), r=0.04, skip="-z", relief="plaster")
            window(g, 0, 0.1, 0.3, 0.26)
            for s in (-1, 1):
                g.tiles((s * 0.4, -0.08 if s > 0 else 0.85, 0.36), (0, 0.93 * s, 0), (-s * 0.4, 0, 0.24), 4, 2, ROOFS, arch=0.03, lap=0.025)
            g.add([(-0.3, -0.0, 0.41), (0.3, -0.0, 0.41), (0, -0.0, 0.6)], [[0, 1, 2]], mix("#F2B9A0", CORAL, 0.12), relief="plaster")
            for s in (-1, 1):
                g.add([(s * 0.4, -0.07, 0.372), (0, -0.07, 0.612), (0, 0.4, 0.612), (s * 0.4, 0.4, 0.372)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
            g.tube([(0, -0.1, 0.62), (0, 0.8, 0.62)], 0.045, ROOFS[1], n=6)
    # B: blue, on the right, gable forward.
    g.zone = 3
    with g.at(2.22, 3.1, QUAY, rz=-0.035):
        blue = mix("#8FB7DC", BLUE, 0.18)
        gable_house(g, 2.05, 1.9, 2.25, 0.85, blue, CHALK)
        for x0, x1 in ((-1.05, 0.1), (0.84, 1.05)):
            g.box(x0, x1, -0.035, 0.1, -0.1, 0.42, STONE, r=0.03, skip="-z+y", relief="rock")
        door(g, 0.47, 0.58, 1.45, CORAL)
        window(g, -0.47, 0.64, 0.78, 0.68, bars=False, deep=0.15, inside=mix("#4E5B86", CHALK, 0.12))
        with g.at(-0.47, 0, 0.64):
            hatter(g, 0.78, 0.68)
        window(g, -0.5, 1.68, 0.34, 0.42, shut=SUNNY, box=TERRA)
        window(g, 0.44, 1.68, 0.34, 0.42, shut=SUNNY)
        with g.at(0, 0, 2.55):
            g.ring(0.26, 0.26, 0.06, 0.05, CHALK, top=0.13)
            t = np.linspace(0, math.pi, 9)
            v = [(-0.13, -0.01, 0), (0.13, -0.01, 0)] + [(0.13 * math.cos(a), -0.01, 0.13 + 0.13 * math.sin(a)) for a in t]
            g.add(v, [[0, i, i + 1] for i in range(1, 10)], PANE, kind=GLASS, glow=1.0, relief="smooth")
    g.arc = 2
    # C: tall and yellow, behind the shop.
    g.zone = 4
    with g.at(-2.15, 6.3, ground(-1.6, 6.3) - 0.05, rz=0.05):
        gold = mix("#F6D48A", SUNNY, 0.35)
        gable_house(g, 1.95, 1.8, 2.45, 0.85, gold, CHALK)
        door(g, 0.5, 0.5, 1.3, PLUM, glass=False)
        for x in (-0.42, 0.42):
            window(g, x, 1.72, 0.36, 0.5, shut=SEA, box=TIMBER if x > 0 else None)
        window(g, 0, 2.62, 0.26, 0.3)
    # D: white with plum shutters, highest on the right.
    g.zone = 5
    with g.at(2.5, 6.9, ground(1.7, 6.9) - 0.05, rz=-0.06):
        white = mix(CHALK, "#F3E3D3", 0.5)
        eaves_house(g, 2.1, 1.8, 2.5, 0.75, white, BLUE)
        door(g, -0.55, 0.52, 1.32, BLUE)
        window(g, 0.38, 0.62, 0.42, 0.52, shut=PLUM)
        for x in (-0.5, 0.45):
            window(g, x, 1.72, 0.36, 0.46, shut=PLUM, box=TERRA if x < 0 else None)
        chimney(g, 0.65, 0.6, 2.75)


def neighbours(g):
    """Simpler houses that fill the sides on a wide screen."""
    g.zone = 7
    for x, y, w, h, c, trim, style, turn in (
        (5.35, 3.9, 2.0, 2.0, mix("#F3C5A8", TERRA, 0.2), CHALK, "eaves", -0.1), (5.6, 7.6, 1.9, 2.3, mix("#9CCFC4", SEA, 0.12), CHALK, "gable", -0.14),
        (8.2, 6.2, 2.0, 2.0, mix(CHALK, SAND, 0.4), BLUE, "gable", -0.22), (-5.2, 6.9, 1.9, 1.9, mix(CHALK, "#F3E3D3", 0.5), CORAL, "eaves", 0.12)):
        with g.at(x, y, ground(x, y) - 0.08, rz=turn):
            g.dense = 0.8
            (eaves_house if style == "eaves" else gable_house)(g, w, 1.7, h, 0.72, c, trim, cols=8 if style == "eaves" else 4, rows=4)
            door(g, -0.42, 0.52, 1.3, BLUE if trim != BLUE else SEA, glass=False)
            window(g, 0.42, 0.62, 0.42, 0.5, shut=trim if trim != CHALK else SUNNY)
            if h > 2.1:
                window(g, 0, 1.75, 0.34, 0.36)
            g.dense = 1.0


# ---- street, huts, light, green ----------------------------------------------------------------

def street(g):
    g.zone = 1
    # Rails, sunk between stones.
    for s in (-0.3, 0.3):
        pts = [(street_x(y) + s, y, ground(street_x(y), y) + 0.012) for y in np.linspace(2.0, 10.4, 15)]
        g.tube(pts, 0.026, lin("#8A8794"), n=5, kind=METAL, relief="smooth")
        for e in (-0.075, 0.075):
            g.tube([(x + e, y, z - 0.012) for x, y, z in pts], 0.03, g.tint(STONE, 0.03), n=5, relief="clay")
    g.box(-0.48, 0.58, 1.86, 2.02, QUAY - 0.05, QUAY + 0.13, mix(TIMBER, CORAL, 0.6), r=0.03, kind=WOOD, relief="woodx")
    # A flight of steps on each side of the street, against the houses.
    for side, x0, x1 in ((-1, -1.12, -0.72), (1, 0.86, 1.2)):
        y = 5.15
        for i in range(11):
            x = street_x(y) - 0.05
            z = ground(x, y + 0.24)
            g.box(x + x0, x + x1, y, y + 0.28, z - 0.3, z + 0.05, g.tint(STONE, 0.05), r=0.022, skip="-z+y", relief="clay")
            y += 0.26
    # A low wall where the street bends out of sight.
    for i in range(9):
        t = i / 8
        x, y = 1.6 - 3.6 * t, 10.7 + 0.35 * math.sin(t * math.pi)
        with g.at(x, y, ground(x, y), rz=-0.6 * math.cos(t * math.pi) * 0.3):
            g.box(-0.24, 0.24, -0.1, 0.1, -0.2, 0.32 + g.rng.uniform(-0.02, 0.02), g.tint(CHALK, 0.03), r=0.05, skip="-z", relief="plaster")


def hut(g, x, y, z, color, turn, w=1.05, s=1.0):
    stripe = lin(CHALK)
    with g.at(x, y, z, rz=turn, s=s):
        n, d, h, rise = 7, 1.0, 1.05, 0.5
        g.box(-w / 2 - 0.1, w / 2 + 0.1, -0.35, d, 0.1, 0.18, mix(TIMBER, SAND, 0.35), r=0.02, kind=WOOD, relief="woodx")
        for px in (-w / 2, w / 2):
            for py in (-0.28, d - 0.1):
                g.tube([(px, py, -0.35), (px, py, 0.12)], 0.05, TIMBER, n=7, caps=False, kind=WOOD)
        for i in range(n):
            a, b = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
            m = (a + b) / 2
            top = 0.18 + h + rise * (1 - abs(2 * m / w)) - 0.03
            g.box(a + 0.003, b - 0.003, -0.0 - 0.012 * (i % 2), 0.06, 0.18, top, g.tint(color if i % 2 == 0 else stripe, 0.04), r=0.014, skip="+y-z", kind=WOOD, relief="woodz")
        for s in (-1, 1):
            for i in range(5 if s > 0 else 0):
                a, b = 0.05 + (d - 0.05) * i / 5, 0.05 + (d - 0.05) * (i + 1) / 5
                X = sorted((s * w / 2, s * (w / 2 - 0.05)))
                g.box(*X, a + 0.003, b - 0.003, 0.18, 0.18 + h, g.tint(color if i % 2 else stripe, 0.04), r=0.012, skip="-z+z" + ("-x" if s > 0 else "+x"), kind=WOOD, relief="woodz")
            # Roof boards.
            slope = math.atan2(rise, w / 2)
            with g.at(0, 0, 0.18 + h + rise + 0.035, ry=s * slope):
                long = math.hypot(w / 2, rise) + 0.14
                X = (0, long) if s > 0 else (-long, 0)
                for i in range(3):
                    a, b = X[0] + (X[1] - X[0]) * i / 3, X[0] + (X[1] - X[0]) * (i + 1) / 3
                    g.box(a + 0.004, b - 0.004, -0.16, d + 0.08, -0.03, 0.03, g.tint(mix(color, NAVY, 0.12), 0.05), r=0.016, kind=WOOD, relief="woody")
        g.box(-0.2, 0.2, -0.045, 0.0, 0.18, 1.02, g.tint(mix(color, NAVY, 0.2), 0.03), r=0.016, skip="+y-z", kind=WOOD, relief="woodz")
        with g.at(0.12, -0.06, 0.62):
            g.blob(0.025, SUNNY, rings=3, n=6, rough=0, kind=METAL)
        g.box(-0.25, 0.25, -0.62, -0.35, -0.05, 0.09, mix(TIMBER, SAND, 0.35), r=0.02, skip="-z", kind=WOOD, relief="woodx")


def huts(g):
    g.zone = 6
    beach_life(g)
    # One for the bathers, on the planks beside the pool, where an upright phone sees it.
    hut(g, -1.4, -0.68, 0.31, CORAL, 0.16, 0.95, 0.72)
    hut(g, -4.95, 1.75, 0.55, SUNNY, 0.16)
    hut(g, -6.25, 1.95, 0.55, BLUE, 0.24)
    hut(g, -7.6, 2.3, 0.56, CORAL, 0.32)


def beach_life(g):
    """A towel, a bucket, a sand castle, a starfish and a boat turned over to dry."""
    sand = lin("#EBD09B")
    on = beach_height
    # Parasol over a towel.
    x, y = -5.95, 0.1
    with g.at(x, y, on(x, y), ry=0.12):
        g.tube([(0, 0, -0.1), (0, 0, 1.3)], 0.022, CHALK, n=7, kind=WOOD)
        with g.welded():
            for i in range(10):
                a, b = 2 * math.pi * i / 10, 2 * math.pi * (i + 1) / 10
                v = [(0, 0, 1.36)]
                for r, z in ((0.28, 1.3), (0.52, 1.15), (0.62, 1.02)):
                    v += [(r * math.cos(t), r * math.sin(t), z - (0.02 if k == 1 and r > 0.6 else 0) * -1) for k, t in enumerate((a, (a + b) / 2, b))]
                f = [[0, 1, 2], [0, 2, 3]] + [[1 + 3 * r + k, 4 + 3 * r + k, 5 + 3 * r + k, 2 + 3 * r + k] for r in (0, 1) for k in (0, 1)]
                g.add(v, f, SEA if i % 2 else CHALK, axis=(0, 0, 1), face=(0, 0, 1))
                g.add([(p, q, h - 0.01) for p, q, h in v], f, mix(SEA if i % 2 else CHALK, NAVY, 0.15), axis=(0, 0, 1), face=(0, 0, -1))
    for i in range(5):
        g.box(x + 0.15 + 0.13 * i, x + 0.28 + 0.13 * i, y - 0.75, y + 0.35, on(x, y - 0.2) - 0.02, on(x, y - 0.2) + 0.035, CORAL if i % 2 == 0 else CHALK, r=0.012, skip="-z", relief="clay")
    # Sand castle with a paper flag, bucket and spade.
    x, y = -5.3, -0.85
    with g.at(x, y, on(x, y) - 0.02):
        for dx, dy, r, h in ((0, 0, 0.13, 0.3), (-0.2, -0.05, 0.09, 0.2), (0.2, -0.03, 0.09, 0.19), (0.02, -0.2, 0.085, 0.16)):
            with g.at(dx, dy, 0):
                g.lathe([(r * 1.2, 0), (r, h * 0.8), (r * 0.98, h * 0.82), (r * 1.05, h * 0.84), (r * 1.02, h), (0, h * 0.98)], g.tint(sand, 0.04), n=12, caps=False, relief="sand")
        g.tube([(0, 0, 0.28), (0, 0, 0.47)], 0.007, TIMBER, n=5)
        for look in (-1, 1):
            g.add([(0, 0.004 * look, 0.46), (0.12, 0.004 * look, 0.42), (0, 0.004 * look, 0.37)], [[0, 1, 2]], CORAL, face=(0, look, 0))
        with g.at(0.45, -0.1, 0.0):
            g.lathe([(0.06, 0), (0.085, 0.14), (0.092, 0.145), (0.09, 0.155), (0.075, 0.15), (0.06, 0.03), (0, 0.03)], BLUE, n=14, caps=False, kind=GLAZE)
            g.tube([(0.085 * math.cos(t), 0.02, 0.15 + 0.085 * math.sin(t)) for t in np.linspace(0.05, math.pi - 0.05, 8)], 0.007, CHALK, n=5, caps=False)
    with g.at(-5.7, -1.6, on(-5.7, -1.6) + 0.012, rz=0.4):
        for i in range(5):
            t = 2 * math.pi * i / 5
            g.tube([(0, 0, 0.012), (0.07 * math.cos(t), 0.07 * math.sin(t), 0.014), (0.13 * math.cos(t + 0.12), 0.13 * math.sin(t + 0.12), 0.004)], [0.034, 0.026, 0.008], CORAL, n=6)
    # The small boat, keel up.
    x, y = -7.6, -0.3
    with g.at(x, y, on(x, y) - 0.03, rz=0.7):
        def upside(u, v):
            a = math.pi * v
            k = math.sin(math.pi * (0.004 + 0.992 * u))
            wide = 0.42 * k ** 0.6
            return -math.cos(a) * wide, (u - 0.5) * 1.7, 0.36 * math.sin(a) ** 0.8 * k ** 0.35
        g.grid(upside, 12, 10, lambda a, b, c: lin(CHALK) if c < 0.15 else lin(SEA), kind=WOOD, relief="woody", flip=True)
        g.tube([(0, (u - 0.5) * 1.7, 0.02 + upside(u, 0.5)[2]) for u in np.linspace(0, 1, 9)], 0.022, SUNNY, n=6, kind=WOOD)


def lighthouse(g):
    g.zone = 8
    x, y = -0.95, 13.4
    z = 2.45
    rock = lin("#B9A691")
    for dx, dy, sx, sz, k in ((0, 0.1, 1.45, 0.95, 1), (-1.3, 0.2, 1.3, 0.62, 2), (1.15, 0.4, 1.3, 0.55, 3), (-0.6, -0.95, 0.95, 0.45, 4), (0.65, -0.9, 0.9, 0.42, 5), (-2.5, 0.7, 1.2, 0.42, 6)):
        with g.at(x + dx, y + dy, z - 0.85):
            g.blob((sx, sx * 0.85, sz), g.tint(rock, 0.06), rings=5, n=12, rough=0.35, seed=k, flat=-0.3, relief="rock")
    with g.at(x, y, z + 0.02):
        coral, chalk = lin(CORAL), lin(CHALK)
        k = lambda t: 0.56 - 0.2 * t
        rows = [0, 0.18, 0.36, 0.54, 0.76, 1.0]
        tall = 2.75
        ring = [(k(t), tall * t) for t in rows]
        g.lathe([(0.68, -0.1), (0.66, 0.06), (0.58, 0.1)], STONE, n=20, caps=False)
        g.lathe(ring, [coral, chalk, coral, chalk, coral], n=22, caps=False, relief="plaster")
        g.lathe([(0.36, tall), (0.52, tall + 0.06), (0.54, tall + 0.14), (0.3, tall + 0.15)], chalk, n=22, caps=False)
        for i in range(12):
            t = 2 * math.pi * i / 12
            g.tube([(0.49 * math.cos(t), 0.49 * math.sin(t), tall + 0.13), (0.49 * math.cos(t), 0.49 * math.sin(t), tall + 0.36)], 0.014, IRON, n=4, caps=False, kind=METAL)
        g.tube([(0.49 * math.cos(t), 0.49 * math.sin(t), tall + 0.36) for t in np.linspace(0, 2 * math.pi, 23)[:-1]], 0.02, IRON, n=5, closed=True, kind=METAL)
        g.lathe([(0.26, tall + 0.15), (0.26, tall + 0.52)], mix(SUNNY, CHALK, 0.45), n=14, caps=False, kind=GLASS, glow=1.0, relief="smooth")
        for i in range(7):
            t = 2 * math.pi * i / 7 + 0.2
            g.tube([(0.27 * math.cos(t), 0.27 * math.sin(t), tall + 0.15), (0.27 * math.cos(t), 0.27 * math.sin(t), tall + 0.53)], 0.018, chalk, n=4, caps=False)
        g.lathe([(0.35, tall + 0.5), (0.345, tall + 0.56), (0.26, tall + 0.68), (0.12, tall + 0.77), (0.05, tall + 0.8), (0.06, tall + 0.86), (0, tall + 0.92)], coral, n=18, caps=False, kind=GLAZE)
        for t, zz in ((-1.45, 0.95), (-1.75, 1.8)):
            rr = k(zz / tall)
            with g.at(rr * math.cos(t) * 0.985, rr * math.sin(t) * 0.985, zz, rz=t + math.pi / 2):
                window(g, 0, 0, 0.13, 0.22, arch=0.065, bars=False)
        with g.at(0.5 * math.cos(-1.5), 0.55 * math.sin(-1.5), 0.06, rz=0.05):
            door(g, 0, 0.3, 0.56, SEA, glass=False)


def tree(g, x, y, h, lean=0.1, kind="pine"):
    z = ground(x, y)
    r = g.rng
    if kind == "pine":
        pts = [(x + lean * t * t * h, y, z - 0.1 + (h - 0.2) * t) for t in np.linspace(0, 1, 5)]
        g.tube(pts, [0.09, 0.075, 0.06, 0.055, 0.04], mix(TIMBER, "#6B4630", 0.4), n=7, kind=WOOD, relief="woodz")
        for dx, dz, s in ((0, 0, 1), (-0.45, -0.12, 0.62), (0.42, -0.16, 0.66)):
            with g.at(x + lean * h + dx, y + r.uniform(-0.15, 0.15), z + h + dz - 0.25):
                g.blob((0.62 * s, 0.55 * s, 0.36 * s), g.tint(mix(LEAF, DEEP, 0.3), 0.07), rings=4, n=10, rough=0.2, seed=r.randrange(99), flat=-0.5, under=True, relief="leaf")
    else:
        with g.at(x, y, z - 0.05):
            g.blob((h * 0.17, h * 0.17, h * 0.62), g.tint(mix(LEAF, DEEP, 0.42), 0.06), rings=8, n=9, rough=0.12, seed=r.randrange(99), flat=-0.6, relief="leaf")


def bush(g, x, y, s=0.3):
    fine = y < 5.5 and abs(x) < 4.5
    with g.at(x, y, ground(x, y) + s * 0.25):
        g.blob((s, s * 0.85, s * 0.72), g.tint(mix(LEAF, SEA, g.rng.uniform(0, 0.25)), 0.08), rings=6 if fine else 4, n=11 if fine else 8, rough=0.2, seed=g.rng.randrange(99), flat=-0.45, relief="leaf")


def green(g):
    g.zone = 7
    for x, y, h, k in ((4.3, 9.6, 2.0, "pine"), (7.0, 9.8, 2.3, "pine"), (-4.2, 9.4, 1.7, "pine"), (-7.4, 8.2, 1.5, "pine"), (3.0, 11.2, 1.7, "cypress"), (3.6, 11.6, 1.9, "cypress"), (-3.5, 8.9, 1.5, "cypress"), (7.4, 4.0, 1.7, "cypress")):
        tree(g, x, y, h, g.rng.uniform(-0.12, 0.12), k)
    for x, y, s in ((-3.5, 3.6, 0.3), (-3.55, 4.4, 0.36), (-4.1, 5.2, 0.34), (3.55, 3.7, 0.3), (3.7, 5.0, 0.4), (4.0, 6.4, 0.42), (-3.6, 6.4, 0.3), (1.65, 9.2, 0.36), (2.2, 10.0, 0.42), (-1.7, 9.0, 0.36), (-1.3, 9.9, 0.32), (-6.6, 5.2, 0.42), (-8.6, 5.0, 0.5), (6.9, 5.6, 0.45), (7.2, 7.8, 0.5), (0.6, 11.4, 0.4), (-2.6, 11.2, 0.4)):
        bush(g, x, y, s)


def pot(g, x, y, z, s=1.0, plant="round", color=TERRA):
    fine = abs(x) < 1.3 and y < 4
    with g.at(x, y, z, s=s):
        g.lathe([(0.085, 0), (0.12, 0.17), (0.135, 0.18), (0.135, 0.225), (0.105, 0.225), (0.1, 0.19), (0, 0.19)], color, n=20 if fine else 11, caps=False)
        if plant == "round":
            with g.at(0, 0, 0.33):
                g.blob((0.17, 0.17, 0.16), g.tint(LEAF, 0.1), rings=8 if fine else 5, n=16 if fine else 10, rough=0.25, seed=g.rng.randrange(99), relief="leaf")
        elif plant == "flowers":
            flowers(g, -0.1, 0.1, 0.0, 0.2, 0.17)
            flowers(g, -0.09, 0.09, -0.07, 0.17, 0.13)
        else:
            for i in range(7):
                t = 2 * math.pi * i / 7
                c, s2 = math.cos(t), math.sin(t)
                g.tube([(0.02 * c, 0.02 * s2, 0.18), (0.07 * c, 0.07 * s2, 0.36), (0.17 * c, 0.17 * s2, 0.44)], [0.026, 0.022, 0.003], g.tint(mix(LEAF, SEA, 0.25), 0.08), n=5, caps=False)


def crate(g, x, y, z, turn=0.0, s=1.0, fill=None, color=TIMBER):
    with g.at(x, y, z, rz=turn, s=s):
        c = mix(color, SAND, 0.25)
        for sx in (-1, 1):
            for i in range(2):
                a, b = 0.03 + 0.15 * i, 0.16 + 0.15 * i
                X = sorted((sx * 0.25, sx * 0.225))
                g.box(*X, -0.17, 0.17, a, b, g.tint(c, 0.07), r=0.01, skip="-y+y", kind=WOOD, relief="woody")
                Y = sorted((sx * 0.19, sx * 0.165))
                g.box(-0.25, 0.25, *Y, a, b, g.tint(c, 0.07), r=0.01, kind=WOOD, relief="woodx")
            for sy in (-1, 1):
                g.box(sx * 0.225 - 0.022, sx * 0.225 + 0.022, sy * 0.165 - 0.02, sy * 0.165 + 0.02, 0, 0.33, g.tint(c * 0.85, 0.04), r=0.01, skip="-z", kind=WOOD)
        g.box(-0.23, 0.23, -0.17, 0.17, 0.02, 0.05, c * 0.8, r=0.01, skip="-z", kind=WOOD, relief="woodx")
        if fill:
            for i in range(4):
                for j in range(3):
                    with g.at(-0.155 + 0.103 * i + g.rng.uniform(-0.01, 0.01), -0.105 + 0.105 * j, 0.27 + g.rng.uniform(0, 0.03)):
                        g.blob(0.062, g.tint(g.rng.choice(fill), 0.07), rings=3, n=7, rough=0.04, flat=-0.2, relief="smooth")


def barrel(g, x, y, z, s=1.0, color=TIMBER):
    with g.at(x, y, z, s=s):
        a, b = mix(color, "#6B4630", 0.15), IRON
        g.lathe([(0.15, 0), (0.17, 0.07), (0.178, 0.1), (0.186, 0.17), (0.186, 0.25), (0.178, 0.32), (0.17, 0.35), (0.15, 0.42), (0.135, 0.42), (0.135, 0.39), (0, 0.39)],
                [a, b, a, a, a, b, a, a, a, a], n=14, caps=False, kind=WOOD, relief="woodz")


def props(g):
    g.zone = 9
    q = QUAY
    crate(g, 2.75, 1.05, q, 0.2, 1.15, fill=(SUNNY, "#F6A13C"))
    crate(g, 3.3, 1.5, q, -0.15, 1.15, fill=(CORAL, "#D8493C"))
    barrel(g, 3.85, 1.2, q, 1.2)
    barrel(g, 4.3, 1.75, q, 1.2, mix(TIMBER, SEA, 0.45))
    pot(g, -3.3, 2.55, q, 1.3, "agave")
    pot(g, -1.2, 2.62, q, 1.1, "round", BLUE)
    pot(g, 1.18, 2.72, q, 1.15, "flowers")
    pot(g, 3.08, 2.66, q, 1.35, "round")
    pot(g, 2.2, 2.78, q, 0.9, "agave", SEA)
    for y, side in ((5.6, -1), (6.9, 1)):
        x = street_x(y) + side * 0.98
        pot(g, x, y, ground(x, y) + 0.06, 1.0, "flowers" if side < 0 else "round")
    # Nets and floats drying on the arm of the quay, lobster pots behind.
    for i, (x, y) in enumerate(((5.4, -1.7),)):
        crate(g, x, y, q, 0.4 - i, 1.2, color=(TIMBER, BLUE)[i])
    for i in range(7):
        with g.at(5.35 + 0.2 * i, -0.75 + 0.05 * math.sin(i * 2), q + 0.1):
            g.blob(0.11, g.tint((CORAL, SUNNY, CHALK)[i % 3], 0.05), rings=4, n=8, rough=0.05, kind=GLAZE)
    g.tube([(5.3 + 0.21 * i, -0.72 + 0.09 * math.sin(i * 1.7), q + 0.035) for i in range(8)], 0.03, ROPE, n=5)
    for i, (x, y, c) in enumerate(((-6.5, -1.5, CHALK), (-6.6, -0.7, "#F6A9A0"))):
        with g.at(x, y, beach_height(x, y) + 0.02):
            g.blob((0.1, 0.08, 0.06), c, rings=4, n=8, rough=0.15, seed=i)


def build_static():
    g = Geo("harbour", 7)
    for make in (land, quay, jetty, houses, neighbours, street, huts, lighthouse, green, props):
        before = sum(len(f) - 2 for f in g.f)
        make(g)
        print(f"{make.__name__}: {sum(len(f) - 2 for f in g.f) - before} triangles")
    return g


# ---- running -----------------------------------------------------------------------------------

def main():
    args = dict(a.split("=", 1) for a in sys.argv[sys.argv.index("--") + 1:]) if "--" in sys.argv else {}
    out = os.path.abspath(args.get("out", "generated/models"))
    os.makedirs(out, exist_ok=True)
    began = time.time()
    lap = lambda what: print(f"[{time.time() - began:.0f} s] {what}", flush=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    from harbour_parts import build_parts, build_water, lamp_spots
    static = Mesh(build_static(), rays=int(args.get("rays", 24)))
    lap(f"static: {static.tris()} triangles")
    size = int(args.get("size", 2048))
    kit.seen_from(static, EYES)
    kit.pack(static, size)
    lap("packed")
    parts = build_parts()
    solid = [p for p in parts if isinstance(p[1], Mesh)]
    lap("parts")
    water = build_water([static, next(m for n, m, _ in parts if n == "boat")])
    lap("water")
    import look
    if "light" not in args or args["light"] == "bake":
        look.bake_light(static, out, size, int(args.get("samples", 128)), lamp_spots())
        lap("light")
    nodes = []
    for i, name in enumerate(ZONES):
        faces = [k for k, z in enumerate(static.geo.group) if z == i and static.seen[k]]
        if faces:
            nodes.append((name, static, faces, None))
    kit.write_glb(f"{out}/harbour.glb", nodes + [("water", water, None, None)])
    kit.write_glb(f"{out}/harbour-parts.glb", [(n, m, None, p) for n, m, p in parts])
    lap("written")
    for view in args.get("view", "").split(","):
        if view:
            look.preview(static, solid, water, out, view)
            lap(view)


if __name__ == "__main__":
    main()
