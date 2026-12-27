# SPDX-License-Identifier: Apache-2.0
"""What the places of the town share: windows, doors, tiles, roofs, pots, crates and barrels.

Everything on a wall stands on a wall that faces -Y at y = 0; use Geo.at to put it where it belongs.
"""
import math
from contextlib import nullcontext

import numpy as np
from mathutils import Vector

import kit
from kit import BLUE, CHALK, CLAY, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD, lin, mix

STONE, STONE_DARK = mix("#CDBFAE", CHALK, 0.1), lin("#A8998C")
ROOFS = [lin("#D9774F"), lin("#C9653F"), lin("#E08B60"), lin("#D06F4B")]
PANE, IRON, ROPE = lin("#2C5566"), lin("#2B3352"), lin("#D9BC8A")


def smooth(a, b, x):
    t = min(1, max(0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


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
                with g.at(side * (w / 2 + 0.075), -0.03, 0, rz=side * g.rng.uniform(0.08, 0.22)):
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
    walls, g.piece = g.piece, g.roof or g.piece
    over, half = 0.17, d / 2
    slope = Vector((0, half + over, rise * (1 + over / half)))
    start = Vector((-w / 2 - 0.13, -over, h + 0.03 - rise * over / half))
    g.tiles(start, (w + 0.26, 0, 0), slope, cols, rows, ROOFS, relief="clay")
    under = [tuple(start + Vector((x, 0, -0.012)) + slope * t) for x, t in ((0.02, 0.02), (w + 0.24, 0.02), (w + 0.24, 1), (0.02, 1))]
    g.slit = True
    g.add(under, [[0, 1, 2, 3]], ROOFS[1] * 0.8, face=(0, -1, 1))
    g.slit = False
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
    g.piece = walls


def gable_house(g, w, d, h, rise, color, trim, rows=7, cols=5):
    """Walls with the gable towards the viewer and a round-edged parapet along it."""
    g.block(-w / 2, w / 2, 0, d, -0.6, h, color, r=0.07, div=(5, 2, 4), skip="-z+z", relief="plaster", taper=0.01)
    n = 8
    line = [(-w / 2 + w * i / n, h + rise * (1 - abs(2 * i / n - 1))) for i in range(n + 1)]
    v = [(x * 0.985, 0.0, z) for x, z in line] + [(x * 0.985, 0.0, h - 0.02) for x, _ in line]
    g.add(v, [[n + 1 + i, n + 2 + i, i + 1, i] for i in range(n)], color, relief="plaster")
    g.box(-w / 2 - 0.05, w / 2 + 0.05, -0.05, 0.1, h - 0.09, h + 0.0, trim, r=0.025)
    walls, g.piece = g.piece, g.roof or g.piece
    out = 0.12
    for s in (-1, 1):
        edge = Vector((s * (w / 2 + out), 0, h - rise * out / (w / 2) + 0.02))
        ridge = Vector((0, 0, h + rise + 0.02))
        up = ridge - edge
        g.tiles((edge.x, 0.06 if s > 0 else d + 0.1, edge.z), (0, (d + 0.04) * (1 if s > 0 else -1), 0), tuple(up), cols, 5, ROOFS)
        side = up.normalized()
        low = Vector((0, 0, -0.012))
        under = [tuple(edge + low + Vector((0, 0.08, 0))), tuple(edge + low + Vector((0, d + 0.08, 0))), tuple(ridge + low + Vector((0, d + 0.08, 0))), tuple(ridge + low + Vector((0, 0.08, 0)))]
        g.slit = True
        g.add(under, [[0, 1, 2, 3]], ROOFS[1] * 0.8, face=(s, 0, 1))
        g.slit = False
        g.add([(edge.x, 0.02, edge.z + 0.01), (s * w / 2 * 0.96, 0.02, h + 0.02), (s * w / 2 * 0.96, d, h + 0.02), (edge.x, d + 0.1, edge.z + 0.01)], [[0, 1, 2, 3]], TERRA, face=(0, 0, -1))
        g.tube([tuple(edge + Vector((0, -0.01, 0.03)) - side * 0.05), tuple(edge + up * 0.5 + Vector((0, -0.01, 0.045))), tuple(ridge + Vector((0, -0.01, 0.03)))], 0.075, trim, n=8)
    g.tube([(0, y, h + rise + 0.05) for y in np.linspace(0, d + 0.1, 5)], 0.065, ROOFS[1], n=7)
    with g.at(0, 0.0, h + rise + 0.05):
        g.blob(0.105, trim, rings=5, n=10, rough=0.04)
    g.piece = walls


def pot(g, x, y, z, s=1.0, plant="round", color=TERRA, moves=""):
    """moves: the name of the part that flowers are, where they sway."""
    fine = abs(x) < 1.3 and y < 4
    with g.at(x, y, z, s=s):
        g.lathe([(0.085, 0), (0.12, 0.17), (0.135, 0.18), (0.135, 0.225), (0.105, 0.225), (0.1, 0.19), (0, 0.19)], color, n=20 if fine else 11, caps=False)
        if plant == "round":
            with g.at(0, 0, 0.33):
                g.blob((0.17, 0.17, 0.16), g.tint(LEAF, 0.1), rings=8 if fine else 5, n=16 if fine else 10, rough=0.25, seed=g.rng.randrange(99), relief="leaf")
        elif plant == "flowers":
            with g.lifted(moves, 0, 0, 0.19, light=(0.92, 0.87, 0.83)) if moves else nullcontext():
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
