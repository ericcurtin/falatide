# SPDX-License-Identifier: Apache-2.0
"""What moves in the harbour or comes back to it: each its own mesh with a pivot where it turns or stands."""
import math

import numpy as np

import harbour as h
import kit
from harbour import IRON, PANE, QUAY, ROPE, ground, street_x
from kit import BLUE, CHALK, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, SAND, SEA, SUNNY, TIMBER, WOOD, Geo, Mesh, lin, mix

LAMPS = [(-1.45, 0.95), (1.75, 1.0), (-3.95, 0.8), (1.28, 5.0)]
LAMP_TALL = 2.05
TRAM_Y = 5.9
BOAT, BOAT_TURN, BOAT_SIZE = (1.92, -1.22, 0.03), -0.76, 0.9


def lamp_spots():
    """Where the light of the lamps comes from: (point, strength)."""
    out = []
    for x, y in LAMPS:
        z = QUAY if y < 2.6 else ground(x, y)
        out.append(((x, y, z + LAMP_TALL + 0.03), 1.0))
    # Shop windows and the lighthouse.
    out += [((-2.6, 2.7, 1.55), 0.5), ((2.6, 2.85, 1.55), 0.45), ((-1.65, 2.75, 1.7), 0.3), ((1.7, 2.9, 1.7), 0.3), ((-2.1, 6.05, 3.2), 0.4), ((2.5, 6.65, 3.3), 0.4), ((5.75, 3.45, 1.5), 0.3), ((-4.8, 6.55, 1.9), 0.3), ((5.6, 7.1, 3.3), 0.3), ((-0.95, 12.4, 5.6), 0.8)]
    return out


def lamp(i):
    x, y = LAMPS[i]
    return lamp_post(i, x, y, QUAY if y < 2.6 else ground(x, y), i < 2)


def lamp_post(i, x, y, z, near):
    g = Geo(f"lamp-{i + 1}", 40 + i)
    with g.at(x, y, z):
        g.lathe([(0.12, 0), (0.115, 0.05), (0.075, 0.1), (0.06, 0.22), (0.045, 0.3), (0.034, 0.6), (0.03, LAMP_TALL - 0.25), (0.05, LAMP_TALL - 0.2), (0.035, LAMP_TALL - 0.16), (0.09, LAMP_TALL - 0.12), (0.085, LAMP_TALL - 0.09)], IRON, n=14 if near else 9, caps=False, kind=METAL)
        g.lathe([(0.082, LAMP_TALL - 0.09), (0.125, LAMP_TALL + 0.15)], mix(SUNNY, CHALK, 0.6), n=6, caps=False, kind=GLASS, glow=1.0, relief="smooth")
        for k in range(6):
            t = 2 * math.pi * k / 6
            c, s = math.cos(t), math.sin(t)
            g.tube([(0.084 * c, 0.084 * s, LAMP_TALL - 0.09), (0.128 * c, 0.128 * s, LAMP_TALL + 0.16)], 0.011, IRON, n=4, caps=False, kind=METAL)
        g.lathe([(0.165, LAMP_TALL + 0.15), (0.16, LAMP_TALL + 0.18), (0.09, LAMP_TALL + 0.26), (0.04, LAMP_TALL + 0.29), (0.035, LAMP_TALL + 0.33), (0, LAMP_TALL + 0.36)], SEA, n=18 if near else 11, caps=False, kind=GLAZE)
    return Mesh(g, pivot=(x, y, z), rays=24)


def hull_point(u, t, grow=0.0):
    """Boat hull: u from bow 0 to stern 1, t from the left rim 0 over the keel 0.5 to the right rim 1."""
    length = 2.7
    wide = 0.56 * (math.sin(min(1, u * 1.55 + 0.02) * math.pi / 2) ** 0.8) * (1 - 0.32 * max(0, u - 0.6) ** 1.3 / 0.4 ** 1.3)
    sheer = 0.42 + 0.34 * (1 - u) ** 2.6 + 0.10 * max(0, u - 0.55) ** 2 / 0.2
    keel = -0.2 + 0.5 * (1 - min(1, u / 0.16)) ** 2 + 0.1 * max(0, u - 0.8)
    a = math.pi * t
    x = -math.cos(a) * abs(math.cos(a)) ** -0.35 if abs(math.cos(a)) > 1e-6 else 0.0
    s = math.sin(a) ** 0.85
    y = -length / 2 + length * u - 0.16 * (1 - u) ** 3 * (1 - s)
    return np.array([x * (wide + grow), y, sheer - (sheer - keel) * s])


def mooring(g):
    """Ropes of the quay: slack from each bollard, over the rail of the boat and down inside, so the boat may rock under them."""
    frame = kit.Matrix.Translation(BOAT) @ kit.Euler((0, 0, BOAT_TURN)).to_matrix().to_4x4() @ kit.Matrix.Scale(BOAT_SIZE, 4)
    for u, (x, y), sag in ((0.1, h.BOLLARDS[1], 0.3), (0.95, h.BOLLARDS[2], 0.16)):
        rail, inside = hull_point(u, 1) + (0, 0, 0.062), hull_point(u, 1, -0.11) + (0, 0, -0.1)
        over, end = frame @ kit.Vector(tuple(rail)), frame @ kit.Vector(tuple(inside))
        b = kit.Vector((x, y - 0.07, QUAY + 0.2))
        line = [b.lerp(over, t) - kit.Vector((0, 0, sag * 4 * t * (1 - t))) for t in np.linspace(0, 1, 12)]
        g.tube([tuple(q) for q in line + [over.lerp(end, 0.35) + kit.Vector((0, 0, 0.012)), end]], 0.02, ROPE, n=6)
        g.tube([(x + 0.094 * math.cos(t), y + 0.094 * math.sin(t), QUAY + 0.18 + 0.0055 * t) for t in np.linspace(0, 4 * math.pi, 25)], 0.019, ROPE, n=5)


def boat(where=BOAT, turn=BOAT_TURN, size=BOAT_SIZE, paints=(CHALK, CORAL, SEA, SEA, SEA, DEEP)):
    g = Geo("boat", 21)
    us = np.array([0, 0.025, 0.06, 0.1, 0.15, 0.21, 0.28, 0.37, 0.47, 0.58, 0.7, 0.81, 0.91, 1])
    ts = [0, 0.05, 0.1, 0.17, 0.25, 0.36, 0.5, 0.64, 0.75, 0.83, 0.9, 0.95, 1]
    with g.at(*where, rz=turn, s=size):
        with g.at():
            with g.welded():
                for k in range(12):
                    c = paints[min(k, 11 - k)]
                    g.grid(lambda u, v: tuple(hull_point(v, ts[k] + (ts[k + 1] - ts[k]) * u)), 1, us, c, kind=WOOD, relief="woody", flip=True)
            # Inside.
            inner = lambda u, t: hull_point(u, t, -0.035 * min(1, u / 0.1)) * (1, 0.985, 1) + (0, 0, 0.07 * math.sin(math.pi * t))
            g.grid(lambda u, v: tuple(inner(0.005 + 0.99 * v, u)), [0, 0.08, 0.2, 0.35, 0.5, 0.65, 0.8, 0.92, 1], 11, mix(TIMBER, SAND, 0.45), kind=WOOD, relief="woody")
            # Floor boards, above the water outside.
            v = []
            for u in np.linspace(0.13, 0.985, 8):
                t = min(np.linspace(0.02, 0.5, 60), key=lambda t: abs(inner(u, t)[2] - 0.12))
                p = inner(u, t)
                v += [(p[0], p[1], 0.12), (0, p[1], 0.112), (-p[0], p[1], 0.12)]
            f = [[3 * i + k, 3 * i + k + 1, 3 * i + k + 4, 3 * i + k + 3] for i in range(7) for k in (0, 1)]
            g.add(v, f, mix(TIMBER, SAND, 0.3), kind=WOOD, relief="woody", face=(0, 0, 1))
            # Stern board.
            rim = [tuple(hull_point(1, t)) for t in ts]
            mid = (0, rim[0][1], 0.25)
            g.add(rim + [mid], [[i, i + 1, 13] for i in range(12)], CORAL, kind=WOOD, axis=(0, 1, 0))
            g.add([tuple(np.array(p) - (0, 0.02, 0)) for p in rim + [mid]], [[i + 1, i, 13] for i in range(12)], mix(TIMBER, SAND, 0.45), kind=WOOD, axis=(0, 1, 0))
            # Rims and the stem.
            for t in (0, 1):
                g.tube([tuple(hull_point(u, t) + (0, 0, 0.012)) for u in np.linspace(0.0, 1, 13)], 0.036, SUNNY, n=6, kind=WOOD)
            g.tube([tuple(hull_point(1, 0) + (0, 0, 0.012)), tuple(hull_point(1, 1) + (0, 0, 0.012))], 0.036, SUNNY, n=6, kind=WOOD)
            stem = [hull_point(0, t) * (0, 1, 1) - (0, 0.012, 0) for t in np.linspace(0.5, 0.02, 7)]
            stem += [stem[-1] + (0, -0.02, 0.1), stem[-1] + (0, -0.015, 0.2)]
            g.tube([tuple(p) for p in stem], [0.035, 0.04, 0.042, 0.045, 0.048, 0.05, 0.052, 0.055, 0.045], CORAL, n=8, kind=WOOD)
            # Benches, with a lifted plank at the bow.
            for u in (0.36, 0.72):
                p = hull_point(u, 0)
                g.box(p[0] + 0.03, -p[0] - 0.03, p[1] - 0.09, p[1] + 0.09, p[2] - 0.12, p[2] - 0.075, g.tint(mix(TIMBER, SAND, 0.35), 0.05), r=0.014, kind=WOOD, relief="woodx")
            # Painted eyes at the bow.
            for s in (0, 1):
                at = [hull_point(0.12, 0.16 if s == 0 else 0.84), hull_point(0.17, 0.16 if s == 0 else 0.84), hull_point(0.12, 0.22 if s == 0 else 0.78)]
                e1, e2 = at[1] - at[0], at[2] - at[0]
                e1 /= np.linalg.norm(e1)
                n = np.cross(e1, e2)
                n /= np.linalg.norm(n)
                if n[0] * (-1 if s == 0 else 1) < 0:
                    n = -n
                e2 = np.cross(n, e1)
                e2 = -e2 if e2[2] < 0 else e2
                def disc(cx, cz, rx, rz, low, lift, color, m=18):
                    pts = [at[0] + e1 * (cx + rx * math.cos(a)) + e2 * (cz + rz * math.sin(a)) + n * low for a in np.linspace(0, 2 * math.pi, m + 1)[:-1]]
                    top = at[0] + e1 * cx + e2 * cz + n * lift
                    ring = [[i, (i + 1) % m, m] for i in range(m)]
                    if np.dot(np.cross(e1, e2), n) < 0:
                        ring = [q[::-1] for q in ring]
                    g.add([tuple(p) for p in pts] + [tuple(top)], ring, color, kind=GLAZE, axis=tuple(n))
                disc(0.02, -0.0, 0.15, 0.108, 0.002, 0.026, CHALK)
                disc(0.0, 0.0, 0.076, 0.076, 0.02, 0.032, BLUE)
                disc(-0.01, 0.0, 0.041, 0.041, 0.03, 0.036, NAVY)
                disc(-0.022, 0.022, 0.016, 0.016, 0.034, 0.038, "#FFFFFF", 7)
                brow = [tuple(at[0] + e1 * (0.02 + 0.175 * math.cos(a)) + e2 * (0.012 + 0.135 * math.sin(a)) + n * 0.008) for a in np.linspace(0.5, 2.7, 8)]
                g.tube(brow, [0.004, 0.012, 0.016, 0.018, 0.018, 0.015, 0.01, 0.003], NAVY, n=5, caps=False)
            # Oars, a basket of net, a coil.
            for s in (-1, 1):
                g.tube([(s * 0.2, -0.75, 0.44), (s * 0.26, 0.5, 0.5)], 0.022, mix(TIMBER, SAND, 0.5), n=6, kind=WOOD, relief="woody")
                g.box(s * 0.26 - 0.06, s * 0.26 + 0.06, 0.48, 0.92, 0.49, 0.515, g.tint(CORAL, 0.03), r=0.012, kind=WOOD)
            with g.at(0.02, 0.98, 0.33):
                g.blob((0.27, 0.2, 0.16), mix(SEA, SUNNY, 0.35), rings=5, n=10, rough=0.4, seed=4, flat=-0.4, relief="leaf")
            for k, c in enumerate((CORAL, SUNNY, CHALK)):
                with g.at(-0.17 + 0.16 * k, 0.9 - 0.05 * k, 0.49):
                    g.blob(0.06, c, rings=4, n=8, rough=0.03, kind=GLAZE)
            # A short mast with a riding lamp.
            g.tube([(0, -0.52, 0.0), (0, -0.52, 1.25), (0, -0.52, 1.42)], [0.036, 0.028, 0.02], mix(TIMBER, SAND, 0.3), n=8, kind=WOOD, relief="woodz")
            with g.at(0, -0.6, 1.2):
                g.lathe([(0.03, -0.07), (0.045, 0.0), (0.03, 0.06)], mix(SUNNY, CHALK, 0.5), n=8, kind=GLASS, glow=1.0)
                g.lathe([(0.05, 0.06), (0, 0.11)], CORAL, n=8, caps=False)
    return Mesh(g, hand=0.35, pivot=where, rays=32)


def tram():
    g = Geo("tram", 22)
    y = TRAM_Y
    x, z = street_x(y), ground(street_x(y), y) + 0.02
    tilt = math.atan2(ground(street_x(y + 0.9), y + 0.9) - ground(street_x(y - 0.9), y - 0.9), 1.8)
    gold, cream = lin(SUNNY), mix(CHALK, SAND, 0.25)
    w, d = 0.47, 0.98
    with g.at(x, y, z, rx=tilt):
        g.block(-w * 0.86, w * 0.86, -d * 0.82, d * 0.82, 0.07, 0.3, IRON, r=0.05, skip="+z", kind=METAL)
        g.block(-w, w, -d, d, 0.24, 0.72, gold, r=0.12, div=(2, 4, 2), skip="+z", kind=GLAZE)
        g.block(-w, w, -d, d, 0.7, 1.22, cream, r=0.12, div=(2, 4, 3), skip="+z-z", kind=GLAZE)
        g.block(-w - 0.015, w + 0.015, -d - 0.015, d + 0.015, 0.665, 0.735, CORAL, r=0.03, skip="", kind=GLAZE)
        # The roof in two steps.
        g.block(-w - 0.05, w + 0.05, -d - 0.07, d + 0.07, 1.2, 1.32, cream, r=0.055, div=(2, 2, 1), kind=GLAZE)
        g.block(-w * 0.62, w * 0.62, -d * 0.8, d * 0.8, 1.31, 1.44, gold, r=0.06, skip="-z", kind=GLAZE)
        # Front: three windows, a blank board, a lamp, a fender.
        for a, b in ((-0.36, -0.15), (-0.12, 0.12), (0.15, 0.36)):
            g.block(a, b, -d - 0.018, -d + 0.05, 0.82, 1.13, mix(PANE, "#8FC3C9", 0.25), r=0.017, skip="+y", kind=GLASS, glow=0.9, relief="smooth")
        g.box(-0.24, 0.24, -d - 0.09, -d + 0.02, 1.18, 1.33, NAVY, r=0.03, skip="+y", kind=GLAZE)
        g.box(-0.2, 0.2, -d - 0.1, -d - 0.05, 1.21, 1.3, mix(CHALK, SUNNY, 0.2), r=0.01, skip="+y", glow=0.6)
        with g.at(0, -d - 0.0, 0.5, rx=math.pi / 2):
            g.lathe([(0.1, 0), (0.1, 0.05), (0.075, 0.07)], CHALK, n=14, caps=False, kind=METAL)
            g.lathe([(0.075, 0.06), (0.04, 0.085), (0, 0.092)], mix(SUNNY, CHALK, 0.7), n=14, caps=False, kind=GLASS, glow=1.0)
        for s in (-1, 1):
            with g.at(s * 0.32, -d + 0.005, 0.42, rx=math.pi / 2):
                g.lathe([(0.04, 0), (0.035, 0.025), (0, 0.035)], CORAL, n=9, caps=False, kind=GLASS, glow=0.7)
            # Side windows.
            for k in range(4):
                a = -d * 0.8 + 0.4 * k
                X = sorted((s * (w - 0.04), s * (w + 0.014)))
                g.block(*X, a, a + 0.32, 0.82, 1.12, mix(PANE, "#8FC3C9", 0.25), r=0.014, skip="-x" if s > 0 else "+x", kind=GLASS, glow=0.9, relief="smooth")
            for yy in (-0.5, 0.5):
                with g.at(s * w * 0.8, yy, 0.13, ry=math.pi / 2):
                    g.lathe([(0.13, -0.04), (0.145, 0), (0.13, 0.04)], IRON, n=12, kind=METAL)
        g.box(-0.4, 0.4, -d - 0.13, -d + 0.05, 0.13, 0.22, CORAL, r=0.035, kind=GLAZE)
        # The pole to the wire.
        g.tube([(0, 0.1, 1.44), (0, 0.18, 1.52), (0, 0.72, 1.86)], [0.05, 0.022, 0.015], IRON, n=6, kind=METAL)
        with g.at(0, 0.73, 1.87, ry=math.pi / 2):
            g.lathe([(0.035, -0.02), (0.022, 0), (0.035, 0.02)], IRON, n=8, kind=METAL)
    return Mesh(g, hand=0.25, pivot=(x, y, z), rays=32)


def sign(i):
    """A blank board on an iron arm: a fish, a round and a shield shape, for three shops."""
    g = Geo(f"sign-{i + 1}", 60 + i)
    x, y, z = ((-1.02, 2.9, 2.28), (1.02, 3.02, 2.3), (-0.98, 6.15, 3.35))[i]
    side = -1 if i == 1 else 1
    with g.at(x, y, z):
        g.tube([(-0.14 * side, 0.02, 0.0), (0.42 * side, -0.05, 0.02)], 0.02, IRON, n=6, kind=METAL)
        g.tube([(-0.12 * side, 0.02, -0.2), (0.0, 0.0, -0.15), (0.14 * side, -0.02, 0.0)], 0.014, IRON, n=5, kind=METAL)
        for k in (0.1, 0.34):
            g.tube([(k * side, -0.04, 0.0), (k * side, -0.04, -0.09)], 0.009, IRON, n=4, caps=False, kind=METAL)
        cx = 0.22 * side
        outline = {
            0: [(0.24 * math.cos(t), 0.135 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 27)[:-1]],
            1: [(0.19 * math.cos(t), 0.19 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 27)[:-1]],
            2: [(-0.19, 0.15), (-0.19, -0.05), (-0.12, -0.15), (0, -0.2), (0.12, -0.15), (0.19, -0.05), (0.19, 0.15), (0, 0.19)],
        }[i]
        cz = -0.09 - max(p[1] for p in outline)
        color = (SEA, CORAL, BLUE)[i]
        for scale, y0, y1, c in ((1.0, -0.062, -0.018, color), (0.8, -0.07, -0.01, CHALK)):
            m = len(outline)
            v = []
            for yy, k in ((y0, 0.94), (y0 + 0.012, 1), (y1 - 0.012, 1), (y1, 0.94)):
                v += [(cx + p * scale * k, yy, cz + q * scale * k) for p, q in outline]
            f = [[r * m + a, r * m + (a + 1) % m, (r + 1) * m + (a + 1) % m, (r + 1) * m + a] for r in range(3) for a in range(m)]
            v += [(cx, y0, cz), (cx, y1, cz)]
            f += [[a, 4 * m, (a + 1) % m] for a in range(m)] + [[3 * m + a, 3 * m + (a + 1) % m, 4 * m + 1] for a in range(m)]
            area = sum(outline[a][0] * outline[(a + 1) % m][1] - outline[(a + 1) % m][0] * outline[a][1] for a in range(m))
            f = [q[::-1] for q in f] if area > 0 else f
            g.add(v, f, c, kind=WOOD, relief="woodx")
    return Mesh(g, pivot=(x, y - 0.04, z), rays=24)


def awning():
    g = Geo("awning", 23)
    x0, x1, y, z = -3.22, -1.95, 2.93, 2.02
    n = 9
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        c = g.tint(CORAL if i % 2 == 0 else CHALK, 0.03)
        line = [(y - 0.02, z), (y - 0.2, z - 0.05), (y - 0.42, z - 0.14), (y - 0.62, z - 0.25), (y - 0.645, z - 0.29)]
        belly = lambda u: 0.012 * math.sin(u * math.pi)
        v, f = [], []
        us = (0, 0.5, 1)
        for yy, zz in line:
            v += [(a + (b - a) * u, yy, zz + belly(u)) for u in us]
        for u in us:
            v.append((a + (b - a) * u, y - 0.65, z - 0.33 - 0.065 * math.sin(u * math.pi)))
        for r in range(5):
            for k in range(2):
                f.append([r * 3 + k, r * 3 + k + 1, (r + 1) * 3 + k + 1, (r + 1) * 3 + k][::-1])
        g.add(v, f, c, relief="clay", axis=(0, -0.8, 1))
        # The underside.
        g.add([(p, q + 0.012, s - 0.014) for p, q, s in v], [q[::-1] for q in f], c * 0.7, relief="clay", axis=(0, -0.8, 1))
    for x in (x0 + 0.03, x1 - 0.03):
        g.tube([(x, y, z - 0.5), (x, y - 0.6, z - 0.29)], 0.014, IRON, n=5, kind=METAL)
    g.tube([(x0 - 0.02, y - 0.64, z - 0.285), (x1 + 0.02, y - 0.64, z - 0.285)], 0.018, TIMBER, n=6, kind=WOOD)
    return Mesh(g, pivot=((x0 + x1) / 2, y, z), rays=24)


def bunting(a=(*LAMPS[0], QUAY + 1.86), b=(*LAMPS[1], QUAY + 1.86), many=11, sag=0.36, name="bunting"):
    g = Geo(name, 24)
    a, b = np.array(a), np.array(b)
    at = lambda t: a + (b - a) * t - np.array([0, 0.02, sag * 4 * t * (1 - t)])
    g.tube([tuple(at(t)) for t in np.linspace(0, 1, 17)], 0.009, ROPE, n=4, caps=False)
    for i in range(many):
        t = (i + 0.7) / (many + 0.4)
        p, q = at(t), at(t + 0.7 / (many + 0.4))
        m = (p + q) / 2
        tip = m + (0, -0.03, -0.24)
        c = g.tint((CORAL, SUNNY, SEA, CHALK, BLUE)[i % 5], 0.04)
        mid = (p + q + tip) / 3 + (0, -0.02, 0.02)
        v = [tuple(p), tuple(q), tuple(tip), tuple(mid)]
        g.add(v, [[0, 3, 1], [1, 3, 2], [2, 3, 0]], c, axis=(0, 1, 0), face=(0, -1, 0))
        g.add([(x, y + 0.012, z) for x, y, z in v], [[0, 3, 1], [1, 3, 2], [2, 3, 0]], c * 0.8, axis=(0, 1, 0), face=(0, 1, 0))
    return Mesh(g, pivot=tuple((a + b) / 2), rays=0)


def laundry(a=(-1.16, 6.35, 3.62), b=(1.5, 6.95, 3.72)):
    """From the yellow house to the white one, over the street."""
    g = Geo("laundry", 25)
    a, b = np.array(a), np.array(b)
    at = lambda t: a + (b - a) * t - np.array([0, 0, 0.2 * 4 * t * (1 - t)])
    g.tube([tuple(at(t)) for t in np.linspace(0, 1, 13)], 0.009, ROPE, n=4, caps=False)

    def cloth(t0, t1, long, color, shape=None, stripes=None):
        n, m = 5, 4
        def fn(u, v):
            p = at(t0 + (t1 - t0) * u)
            k = 1 if shape is None else shape(u, v)
            mid = at((t0 + t1) / 2)
            x = mid + (p - mid) * k
            return x[0], x[1] - 0.05 * v * math.sin(3.1 * v + 5 * u) - 0.02 * math.sin(9 * u), x[2] - long * v
        for back in (0, 1):
            f = (lambda u, v: tuple(np.array(fn(u, v)) + (0, 0.014 * back, 0)))
            paint = color if stripes is None else (lambda x, y, z: lin(stripes) if int((at((t0 + t1) / 2)[2] - z) / long * 5) % 2 else lin(color))
            g.grid(f, n, m, paint if stripes else g.tint(color, 0.02), flip=not back, axis=(0, 1, 0))
        for u in (0.08, 0.92):
            p = np.array(fn(u, 0))
            g.box(p[0] - 0.01, p[0] + 0.01, p[1] - 0.02, p[1] + 0.03, p[2] - 0.035, p[2] + 0.035, TIMBER, r=0.005, kind=WOOD)
    cloth(0.13, 0.27, 0.42, CHALK, stripes=CORAL)
    cloth(0.32, 0.40, 0.3, SUNNY)
    cloth(0.45, 0.62, 0.36, SEA, shape=lambda u, v: 1 if v < 0.35 else 0.66)
    cloth(0.68, 0.74, 0.24, CORAL)
    cloth(0.77, 0.90, 0.46, "#F3E9DD")
    return Mesh(g, pivot=tuple((a + b) / 2), rays=0)


def flag():
    g = Geo("flag", 26)
    x, y, z = -1.02, 3.0 + 0.95, 3.3
    # On the ridge of the shop.
    with g.at(x - 0.35, y, z):
        g.tube([(0, 0, -0.1), (0, 0, 0.62)], 0.017, TIMBER, n=6, kind=WOOD)
        with g.at(0, 0, 0.64):
            g.blob(0.032, SUNNY, rings=4, n=7, rough=0, kind=METAL)
        for back in (0, 1):
            g.grid(lambda u, v: (0.02 + 0.46 * u, 0.035 * math.sin(u * 5.5) * u + 0.012 * back, 0.58 - (0.28 - 0.05 * u) * v - 0.05 * u), 8, 3,
                   lambda a, b, c: lin(SEA) if (0.58 - c) / 0.33 < 0.5 else lin(CHALK), flip=not back, axis=(0, 1, 0))
    return Mesh(g, pivot=(x - 0.35, y, z), rays=0)


def gull(name, where, turn):
    """Body, and two wings that turn at the shoulder."""
    out = []
    g = Geo(name, 31)
    white, grey = lin("#FBF7EF"), lin("#A9B0C2")
    with g.at(*where, rz=turn):
        rings = [(-0.27, 0.004, 0.02), (-0.2, 0.035, 0.012), (-0.08, 0.075, 0), (0.05, 0.08, 0.0), (0.14, 0.055, 0.025), (0.19, 0.056, 0.05), (0.24, 0.045, 0.05), (0.275, 0.012, 0.045)]
        g.tube([(0, -y, z) for y, _, z in rings], [r for _, r, _ in rings], white, n=8, relief="smooth")
        g.tube([(0, -0.265, 0.045), (0, -0.32, 0.038), (0, -0.34, 0.025)], [0.018, 0.012, 0.003], SUNNY, n=6, kind=GLAZE)
        for s in (-1, 1):
            with g.at(s * 0.043, -0.225, 0.066):
                g.blob(0.012, NAVY, rings=3, n=6, rough=0, kind=GLAZE)
        g.add([(-0.03, 0.2, 0.012), (0.03, 0.2, 0.012), (0.075, 0.36, 0.02), (-0.075, 0.36, 0.02), (0, 0.24, 0.03)], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [0, 3, 2, 1]], white, axis=(0, 0, 1))
    out.append((name, Mesh(g, hand=0, pivot=where, rays=0), None))
    m = kit.Matrix.Translation(where) @ kit.Euler((0, 0, turn)).to_matrix().to_4x4()
    for s, side in ((-1, "left"), (1, "right")):
        w = Geo(f"{name}-wing-{side}", 32)
        with w.at(*where, rz=turn):
            line = [(0.05, 0.115, 0.012), (0.2, 0.12, 0.05), (0.38, 0.1, 0.055), (0.55, 0.06, 0.02), (0.64, 0.018, -0.02)]
            v, f, c = [], [], []
            for lift in (0.012, -0.004):
                for x, half, z in line:
                    sweep = 0.05 * (x / 0.64) ** 2
                    for k in (-1, 0, 1):
                        v.append((s * x, k * half + sweep - 0.03, z + lift * (1.6 if k == 0 else 0.4)))
                        c.append(mix(grey, NAVY, 0.8) if x > 0.5 else (grey if lift > 0 else white))
            for layer in (0, 1):
                for i in range(4):
                    for k in range(2):
                        q = [layer * 15 + i * 3 + k, layer * 15 + i * 3 + k + 1, layer * 15 + i * 3 + k + 4, layer * 15 + i * 3 + k + 3]
                        f.append(q if (layer == 0) == (s < 0) else q[::-1])
            v = np.array(v)
            for layer, look in ((0, 1), (1, -1)):
                w.add(v, f[layer * 8:layer * 8 + 8], np.array(c), axis=(0, 0, 1), face=(0, 0, look))
        hinge = m @ kit.Vector((s * 0.05, 0, 0.015))
        out.append((w.name, Mesh(w, hand=0, pivot=tuple(hinge), rays=0), name))
    return out


def smoke():
    g = Geo("smoke", 27)
    where = (-2.78, 4.2, 3.95)
    with g.at(*where):
        for x, y, z, r, k in ((0, 0, 0, 0.13, 1), (0.11, 0.02, 0.05, 0.1, 2), (-0.09, 0.03, 0.06, 0.09, 3), (0.03, -0.03, 0.12, 0.11, 4)):
            with g.at(x, y, z):
                g.blob((r, r, r * 0.9), "#F4EEE6", rings=5, n=9, rough=0.12, seed=k)
    return Mesh(g, hand=0, pivot=where, rays=24)


BOTTLE = (0.1, -2.1, 0.05)


def bottle():
    """What the player touches: thick sea-green glass, a cork, a rolled letter with a ribbon and a tag on a string.

    Made along Z with the mouth at the top, then laid down with the mouth towards the viewer; +Y is its upper side.
    """
    lay = dict(rx=math.pi / 2 - 0.2, ry=0.0, rz=0.0, s=1.12)

    def part(name, seed, make, pivot=(0, 0, 0), **kw):
        g = Geo(name, seed)
        with g.at(*BOTTLE, rz=0.55):
            with g.at(**lay):
                make(g)
                at = g.m @ kit.Vector(pivot)
        return name, Mesh(g, hand=0, pivot=tuple(at), rays=0, **kw), "bottle"

    def glass(g):
        pale, deep = mix("#A9E4D2", SEA, 0.16), mix("#57B3A0", SEA, 0.45)
        base = [(0.0, -0.205), (0.082, -0.23), (0.1, -0.231), (0.1152, -0.205)]
        side = [(0.1152, -0.205), (0.1158, 0.03), (0.11, 0.08), (0.093, 0.121), (0.066, 0.153), (0.047, 0.184), (0.041, 0.243)]
        lip = [(0.041, 0.243), (0.0565, 0.252), (0.0565, 0.27), (0.044, 0.281), (0.03, 0.276)]
        with g.welded():
            g.lathe(base, deep, n=24, caps=False, kind=GLASS, relief="smooth")
            g.lathe(side, pale, n=24, caps=False, kind=GLASS, relief="smooth")
            g.lathe(lip, deep, n=24, caps=False, kind=GLASS, relief="smooth")

    def cork(g):
        pale = lin("#D29F66")
        g.lathe([(0.0285, 0.235), (0.034, 0.328), (0.0305, 0.338), (0, 0.34)], pale, n=16, caps=False)

    def letter(g):
        paper, inside = lin("#F3DDB0"), lin("#CDAE78")
        with g.at(0.006, -0.03, -0.055, rx=0.03, ry=0.05):
            turns = np.linspace(0, 4.6 * math.pi, 37)
            heights = (-0.155, 0.155)
            v, f = [], []
            for z in heights:
                wide = 0.03 + 0.0027 * turns + (0.003 if abs(z) > 0.15 else 0)
                wave = 0.004 * np.sin(turns * 0.7) * (abs(z) > 0.1)
                v += [(a * math.cos(t), a * math.sin(t), z + w) for a, t, w in zip(wide, turns, wave)]
            n = len(turns)
            f = [[r * n + i, r * n + i + 1, (r + 1) * n + i + 1, (r + 1) * n + i] for r in range(len(heights) - 1) for i in range(n - 1)]
            outer = [q for q in f if q[0] % n >= n - 18]
            with g.welded():
                g.add(v, outer, paper)
            # The coils show at the ends only.
            ends = []
            for low in (0, len(heights) - 1):
                for i in range(0 if low else n - 18, n - 1):
                    ends.append((low, i))
            for low, i in ends:
                t0, t1 = turns[i], turns[i + 1]
                z = heights[low]
                a0, a1 = 0.03 + 0.0027 * t0, 0.03 + 0.0027 * t1
                q = [(a * math.cos(t), a * math.sin(t), z) for a, t in ((a0, t0), (a1, t1), (a1 + 0.0062, t1), (a0 + 0.0062, t0))]
                g.add(q, [[0, 1, 2, 3]], paper if i % 9 < 6 else inside, axis=(0, 0, 1), face=(0, 0, 1 if low else -1))
            g.lathe([(0.0755, -0.017), (0.0775, 0), (0.0755, 0.017)], CORAL, n=18, caps=False, kind=GLAZE)
            # A bow on the upper side.
            for s in (-1, 1):
                loop = [(s * (0.002 + 0.036 * math.sin(a)), 0.079 + 0.013 * math.sin(2 * a) * (1 if a < 1.57 else 0.4) + 0.006, 0.019 * math.sin(a) * math.cos(a) * 1.6) for a in np.linspace(0, math.pi, 6)]
                g.tube(loop, [0.004, 0.008, 0.0095, 0.0095, 0.008, 0.004], CORAL, n=4, caps=False, kind=GLAZE)
                g.tube([(0, 0.081, 0), (s * 0.016, 0.081, -0.024), (s * 0.03, 0.073, -0.05)], [0.005, 0.007, 0.0085], CORAL, n=4, caps=False, kind=GLAZE)
            with g.at(0, 0.084, 0):
                g.blob((0.01, 0.008, 0.01), mix(CORAL, "#B5342A", 0.25), rings=3, n=6, rough=0, kind=GLAZE)

    spin, lean = 2.2, 0.122
    knot = (0.05 * math.cos(spin), 0.05 * math.sin(spin), 0.205)

    def tag(g):
        twine, card = lin("#B98A55"), lin("#EED5A6")
        g.tube([(0.0465 * math.cos(t), 0.0465 * math.sin(t), 0.203 + 0.003 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 13)[:-1]], 0.0065, twine, n=4, closed=True)
        with g.at(*knot):
            g.blob(0.0105, twine, rings=3, n=6, rough=0)

        def on(across, down, out=0.0):
            """A point of the card, which bends a little with the glass."""
            r = lean + out + 0.02 * max(0, down - 0.09) ** 2 / 0.01 * 0.3
            t = spin - across / lean
            return r * math.cos(t), r * math.sin(t), 0.082 - down
        for s in (-1, 1):
            g.tube([knot, (0.085 * math.cos(spin + s * 0.09), 0.085 * math.sin(spin + s * 0.09), 0.15), (0.117 * math.cos(spin + s * 0.05), 0.117 * math.sin(spin + s * 0.05), 0.105), on(s * 0.002, 0.018, 0.006)], 0.0036, twine, n=3, caps=False)
        half = lambda d: 0.034 if d == 0 else 0.062
        downs = [0, 0.03, 0.1, 0.172, 0.178]
        acrosses = [-1, -0.92, 0, 0.92, 1]
        m = len(acrosses)
        with g.welded():
            for out in (0.0035, -0.0035):
                v = [on(a * half(d) * (0.95 if d == 0.178 else 1), d, out if 0 < i < 4 and abs(a) < 1 else out * 0.3) for i, d in enumerate(downs) for a in acrosses]
                f = [[i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j] for i in range(4) for j in range(m - 1)]
                n = (math.cos(spin), math.sin(spin), 0)
                g.add(v, f, card if out > 0 else card * 0.85, axis=n, face=n if out > 0 else tuple(-x for x in n))
        # The eyelet.
        ring = [on(0.0075 * math.cos(t), 0.019 + 0.0075 * math.sin(t), 0.0045) for t in np.linspace(0, 2 * math.pi, 9)[:-1]]
        g.tube(ring, 0.0032, CORAL, n=3, closed=True, kind=GLAZE)
    return [("bottle", BOTTLE, None), part("bottle-glass", 28, glass), part("bottle-cork", 29, cork, (0, 0, 0.28)), part("bottle-letter", 30, letter, (0, 0, -0.055), vary=0.5), part("bottle-tag", 31, tag, knot, vary=0.4)]


def buoy():
    g = Geo("buoy", 33)
    where = (-1.55, -2.9, 0.0)
    with g.at(*where):
        g.lathe([(0, -0.16), (0.12, -0.13), (0.19, -0.04), (0.2, 0.03), (0.18, 0.1), (0.15, 0.13), (0.115, 0.22), (0.075, 0.36), (0.05, 0.4), (0, 0.41)],
                [lin(NAVY), lin(NAVY), lin(CHALK), lin(CHALK), lin(CORAL), lin(CORAL), lin(CHALK), lin(CORAL), lin(CORAL)], n=22, caps=False, kind=GLAZE)
        g.tube([(0, 0, 0.4), (0, 0, 0.5)], 0.014, IRON, n=6, kind=METAL)
        with g.at(0, 0, 0.53):
            g.blob(0.045, mix(SUNNY, CHALK, 0.3), rings=5, n=10, rough=0, kind=GLASS, glow=1.0)
        g.tube([(0.185 * math.cos(t), 0.185 * math.sin(t), 0.1 + 0.012 * math.sin(4 * t)) for t in np.linspace(0, 2 * math.pi, 17)[:-1]], 0.02, ROPE, n=5, closed=True)
    return Mesh(g, hand=0.2, pivot=where, rays=24)


def crab():
    """Nipper, on the edge of the quay beside the rope."""
    where, turn, size = (0.7, 0.13, QUAY + 0.03), -0.18, 1.3
    stand = kit.Matrix.Translation(where) @ kit.Euler((0, 0, turn)).to_matrix().to_4x4() @ kit.Matrix.Scale(size, 4)
    red, dark, pale = lin(CORAL), mix(CORAL, "#B5342A", 0.55), mix(CORAL, "#FFD9B8", 0.65)
    out = []

    def part(name, make, pivot, parent="crab", rays=24):
        g = Geo(name, 34)
        with g.at(*where, rz=turn, s=size):
            make(g)
        out.append((name, Mesh(g, hand=0, pivot=tuple(stand @ kit.Vector(pivot)), rays=rays), parent))

    def body(g):
        with g.at(0, 0, 0.135, rx=0.1):
            first = len(g.v)
            g.blob((0.185, 0.135, 0.095), red, rings=12, n=22, rough=0.03, seed=3, kind=GLAZE)
            # The pale belly is paint, so the shell stays whole.
            local = np.array([tuple(g.m.inverted() @ kit.Vector(p)) for p in g.v[first]])
            g.c[first] = np.where((local[:, 2] < -0.03)[:, None], pale, red)
            for x, y, r in ((-0.07, 0.03, 0.02), (0.06, 0.045, 0.024), (0.0, 0.075, 0.016), (0.105, -0.005, 0.014), (-0.115, -0.01, 0.013)):
                z = 0.092 * math.sqrt(max(0, 1 - (x / 0.185) ** 2 - (y / 0.135) ** 2))
                with g.at(x, y, z):
                    g.blob((r, r, 0.007), dark, rings=3, n=8, rough=0, kind=GLAZE)
            # A smile.
            g.tube([(0.052 * math.sin(a), -0.136 + 0.018 * (1 - math.cos(a)), 0.022 - 0.028 * math.cos(a)) for a in np.linspace(-1.2, 1.2, 9)], [0.002, 0.005, 0.006, 0.007, 0.007, 0.007, 0.006, 0.005, 0.002], mix(NAVY, PANE, 0.1), n=5, caps=False)
    part("crab", body, (0, 0, 0), None)
    for s, side in ((-1, "left"), (1, "right")):
        def eye(g, s=s):
            g.tube([(s * 0.06, -0.06, 0.2), (s * 0.068, -0.075, 0.27)], [0.018, 0.015], red, n=7, kind=GLAZE)
            with g.at(s * 0.07, -0.08, 0.3):
                g.blob(0.045, "#FFFDF7", rings=7, n=12, rough=0, kind=GLAZE)
                with g.at(-s * 0.006, -0.027, 0.002):
                    g.blob((0.026, 0.022, 0.03), NAVY, rings=6, n=10, rough=0, kind=GLAZE)
                    with g.at(-0.009, -0.018, 0.012):
                        g.blob(0.0075, "#FFFFFF", rings=3, n=6, rough=0, kind=GLAZE, glow=0.2)
        part(f"crab-eye-{side}", eye, (s * 0.06, -0.06, 0.2), rays=0)

        def claw(g, s=s):
            g.tube([(s * 0.15, -0.05, 0.13), (s * 0.23, -0.08, 0.135), (s * 0.265, -0.13, 0.17)], [0.022, 0.024, 0.02], red, n=7, kind=GLAZE)
            with g.at(s * 0.275, -0.165, 0.215, rz=s * 0.35, rx=-0.35):
                g.blob((0.062, 0.05, 0.068), red, rings=7, n=14, rough=0.04, seed=6, kind=GLAZE)
                for a, long in ((-0.55, 1.0), (0.5, 0.85)):
                    pts = [(0.03 * a * 1.6 + 0.05 * a * math.sin(t * 2.2), -0.005, 0.04 + 0.085 * long * t) for t in np.linspace(0, 1, 5)]
                    g.tube(pts, [0.03, 0.029, 0.024, 0.016, 0.004], mix(red, pale, 0.25), n=7, caps=False, kind=GLAZE)
        part(f"crab-claw-{side}", claw, (s * 0.15, -0.05, 0.13))
        for k in range(3):
            def leg(g, s=s, k=k):
                y, out_ = -0.015 + 0.05 * k, 0.09 + 0.012 * (k == 1)
                bend = 0.02 * (k - 1)
                g.tube([(s * 0.15, y, 0.115), (s * (0.15 + out_ * 0.6), y + bend, 0.15), (s * (0.15 + out_ * 1.05), y + bend * 2.2, 0.075), (s * (0.15 + out_ * 1.1), y + bend * 2.6, 0.003)], [0.017, 0.018, 0.014, 0.004], mix(red, dark, 0.35), n=6, kind=GLAZE)
            part(f"crab-leg-{side}-{k + 1}", leg, (s * 0.15, -0.015 + 0.05 * k, 0.115), rays=0)
    return out


WAVER = (-4.62, 0.62)


def waver():
    """Somebody on the beach, in a sun hat, a striped dress and sandals, and the arm that waves, which turns at the shoulder."""
    x, y = WAVER
    z = h.beach_height(x, y)
    skin, dress, hair = lin("#B9764C"), mix(SEA, DEEP, 0.1), "#5A3422"
    turn = 0.48
    g = Geo("waver", 37)
    with g.at(x, y, z, rz=turn):
        for s in (-1, 1):
            g.tube([(s * 0.078, 0, 0.04), (s * 0.078, 0, 0.42)], [0.04, 0.052], skin, n=7, caps=False)
            with g.at(s * 0.082, -0.035, 0.03, rz=s * 0.18):
                g.blob((0.056, 0.1, 0.018), CORAL, rings=3, n=10, rough=0)
                g.blob((0.045, 0.088, 0.044), skin, rings=4, n=9, rough=0, flat=-0.1)
                g.tube([(-0.05, -0.02, 0.012), (0, -0.026, 0.05), (0.05, -0.02, 0.012)], 0.012, CORAL, n=4, caps=False)
        g.lathe([(0.26, 0.38), (0.215, 0.55), (0.165, 0.74), (0.17, 0.88), (0.115, 0.97), (0.055, 1.0)], [dress, CHALK, dress, CHALK, dress], n=14, caps=False)
        g.tube([(0, 0, 0.96), (0, 0, 1.08)], 0.05, skin, n=8, caps=False)
        g.tube([(0.14, 0, 0.93), (0.27, -0.01, 0.77), (0.19, -0.13, 0.66)], [0.045, 0.042, 0.033], skin, n=7)
        with g.at(0.165, -0.155, 0.655):
            g.blob((0.045, 0.036, 0.034), skin, rings=4, n=8, rough=0)
            g.tube([(0.01, -0.02, 0.02), (0.0, -0.045, 0.045)], [0.015, 0.011], skin, n=5)
        with g.at(0, 0, 1.27):
            g.blob((0.232, 0.212, 0.228), skin, rings=8, n=16, rough=0)
            for s in (-1, 1):
                with g.at(s * 0.228, 0.01, -0.02):
                    g.blob((0.022, 0.034, 0.042), skin, rings=3, n=7, rough=0)
                # White, iris, pupil and a light in it.
                for size, deep, up, c, n, rings in ((0.048, -0.186, 0, CHALK, 12, 6), (0.041, -0.1985, -0.002, "#7A4526", 11, 5), (0.027, -0.2055, -0.002, NAVY, 9, 4), (0.009, -0.215, 0.014, CHALK, 6, 3)):
                    with g.at(s * 0.084 + (0.006 if size < 0.01 else 0), deep, 0.012 + up, rz=s * 0.3):
                        g.blob((size, 0.013, size * 1.18), c, rings=rings, n=n, rough=0, kind=GLAZE)
                g.tube([(s * 0.13, -0.18, 0.085), (s * 0.088, -0.199, 0.099), (s * 0.045, -0.208, 0.09)], [0.006, 0.01, 0.007], hair, n=4)
                with g.at(s * 0.142, -0.158, -0.062, rz=s * 0.65):
                    g.blob((0.034, 0.008, 0.024), mix(skin, CORAL, 0.35), rings=4, n=9, rough=0)
            with g.at(0, -0.214, -0.035):
                g.blob((0.022, 0.02, 0.019), mix(skin, CORAL, 0.16), rings=3, n=7, rough=0)
            # A mouth that laughs, with a row of teeth.
            smile = lambda t, wide, high: (wide * math.cos(t), -0.196 + 0.05 * (math.cos(t) * wide / 0.07) ** 2 * 0.3, -0.078 - high * math.sin(t))
            for wide, high, out, c in ((0.07, 0.056, 0.004, "#8C2F2C"), (0.06, 0.018, 0.007, CHALK)):
                rim = [smile(t, wide, high) for t in np.linspace(0, math.pi, 9)]
                v = [(a, b - out, c_) for a, b, c_ in rim] + [(0, -0.198 - out, -0.078 - high * 0.4)]
                g.add(v, [[k, (k + 1) % 9, 9] for k in range(9)], c, face=(0, -1, 0), relief="smooth", kind=GLAZE)
            with g.at(0, 0.06, -0.01):
                g.blob((0.243, 0.186, 0.232), hair, rings=6, n=13, rough=0.05)
            for s in (-1, 1):
                g.tube([(s * 0.215, 0.0, 0.02), (s * 0.245, -0.01, -0.12), (s * 0.215, -0.02, -0.235)], [0.045, 0.05, 0.014], hair, n=6)
        with g.at(0, 0.012, 1.395, rx=-0.13):
            g.lathe([(0.35, -0.02), (0.372, 0.0), (0.35, 0.013), (0.22, 0.03), (0.21, 0.06)], SUNNY, n=18, caps=False)
            g.lathe([(0.215, 0.025), (0.21, 0.075)], CORAL, n=18, caps=False)
            g.lathe([(0.21, 0.075), (0.175, 0.15), (0, 0.175)], SUNNY, n=18, caps=False)
        shoulder = tuple(g.m @ kit.Vector((-0.14, 0, 0.93)))
    a = Geo("waver-arm", 38)
    with a.at(x, y, z, rz=turn):
        a.tube([(-0.13, 0, 0.925), (-0.31, -0.04, 1.03), (-0.4, -0.07, 1.24)], [0.047, 0.043, 0.034], skin, n=7)
        with a.at(-0.408, -0.075, 1.31, ry=-0.1):
            a.blob((0.052, 0.026, 0.056), skin, rings=4, n=9, rough=0)
            for k, (lean, long) in enumerate(((-0.36, 0.07), (-0.12, 0.085), (0.12, 0.083), (0.36, 0.068))):
                foot = (0.05 * math.sin(lean * 1.9), 0, 0.034)
                a.tube([foot, (foot[0] + long * math.sin(lean), -0.006, foot[2] + long * math.cos(lean))], [0.0155, 0.0125], skin, n=5)
            a.tube([(0.034, -0.004, -0.02), (0.082, -0.014, 0.018)], [0.017, 0.013], skin, n=5)
    return [("waver", Mesh(g, hand=0, pivot=(x, y, z), rays=16), None), ("waver-arm", Mesh(a, hand=0, pivot=shoulder, rays=0), "waver")]


def sail():
    """A boat with its sail up, on the open sea beyond the beach."""
    g = Geo("sail", 39)
    where = (-18.0, 9.0, 0.0)
    with g.at(*where, rz=0.35, s=2.0):
        g.tube([(-0.85, 0, 0.2), (-0.42, 0, 0.1), (0.5, 0, 0.1), (0.9, 0, 0.24)], [0.03, 0.18, 0.18, 0.03], NAVY, n=9, kind=WOOD)
        g.tube([(-0.84, 0, 0.23), (-0.42, 0, 0.2), (0.5, 0, 0.2), (0.88, 0, 0.27)], [0.03, 0.165, 0.165, 0.03], CORAL, n=9, kind=WOOD)
        g.tube([(0, 0, 0.1), (0, 0, 1.95)], 0.028, TIMBER, n=5, kind=WOOD)
        for y, look in ((0, -1), (0.012, 1)):
            for i in range(4):
                a, b = 0.42 + 0.36 * i, 0.42 + 0.36 * (i + 1)
                wide = lambda t: 0.86 * (1 - (t - 0.42) / 1.47)
                g.add([(0.05, y, a), (0.05 + wide(a), y - 0.1, a), (0.05 + wide(b), y - 0.1 * (i < 3), b), (0.05, y, b)], [[0, 1, 2, 3]], SUNNY if i % 2 else CHALK, face=(0, look, 0))
            g.add([(-0.05, y, 0.45), (-0.05, y, 1.65), (-0.68, y - 0.06, 0.5)], [[0, 2, 1]], CHALK, face=(0, look, 0))
    return Mesh(g, hand=0, pivot=where, rays=0)


def shell():
    g = Geo("shell", 35)
    where = (0.62, -4.4, 0.36)
    with g.at(*where, rz=0.3, rx=0.25):
        n, m = 18, 5
        def fn(u, v):
            a = (u - 0.5) * 2.5
            r = 0.13 * v * (1 - 0.1 * abs(a))
            rib = 0.008 * math.cos(a * 18) * v
            return r * math.sin(a), -r * math.cos(a) + 0.06, 0.05 * math.sin(math.pi * min(1, v * 0.85 + 0.1)) * (1 - 0.25 * a * a) + rib
        g.grid(fn, n, m, lambda x, y, z: mix("#FFE1CF", "#F29C86", 0.5 + 0.5 * math.sin(math.hypot(x, y - 0.06) * 75)), kind=GLAZE, face=(0, -0.5, 1))
        g.grid(lambda u, v: tuple(np.array(fn(0.015 + 0.97 * u, 0.97 * v)) - (0, 0, 0.008)), n, m, "#F6C9B5", kind=GLAZE, face=(0, 0.5, -1))
        with g.at(0, 0.062, 0.006):
            g.blob((0.035, 0.02, 0.014), "#F2B09C", rings=4, n=8, rough=0.05, kind=GLAZE)
    return Mesh(g, hand=0, pivot=where, rays=0)


def loose_crate():
    g = Geo("crate", 36)
    where = (-2.75, 0.95, QUAY)
    h.crate(g, *where, 0.25, 1.15)
    return Mesh(g, pivot=where, rays=24)


def build_parts():
    parts = [("boat", boat(), None), ("tram", tram(), None)]
    parts += [(f"sign-{i + 1}", sign(i), None) for i in range(3)]
    parts += [("flag", flag(), None), ("awning", awning(), None)]
    parts += [(f"lamp-{i + 1}", lamp(i), None) for i in range(4)]
    parts += [("bunting", bunting(), None), ("laundry", laundry(), None)]
    parts += gull("gull-1", (0.75, 4.5, 4.05), 0.9) + gull("gull-2", (1.15, 7.5, 6.1), -0.7)
    parts += [("smoke", smoke(), None)] + bottle() + [("buoy", buoy(), None)] + crab() + [("crate", loose_crate(), None), ("shell", shell(), None)]
    parts += waver() + [("sail", sail(), None)]
    return parts


def build_water(solid):
    """Paint: red is depth, green is nearness to a shore or wall, blue is the light left by the shade of the solid meshes."""
    g = Geo("water", 1)
    xs = np.concatenate([[-60, -36, -22, -15, -11, -9, -7.8, -6.8, -6, -5.3, -4.8, -4.5, -4.25, -4.05, -3.85, -3.6], [-3.3], np.arange(-3.0, 3.1, 0.2), [3.35, 3.7, 4.0, 4.14, 4.26, 4.6, 5.2, 6.2, 7.5, 9.5, 13, 20, 34, 60]])
    ys = np.concatenate([[-6.8, -5.9, -5.2, -4.6], np.arange(-4.2, -0.55, 0.2), [-0.4, -0.24, -0.12, -0.02, 0.2, 0.6, 1.5, 3, 5, 8, 11, 14, 17, 21, 28, 40, 65, 100]])

    def near(x, y):
        d = [9.0]
        if -4.3 < x < 4.4:
            d.append(max(0, -0.05 - y))
        d.append(math.hypot(max(0, 4.25 - x), max(0, -y - 3.65)) if y < 0.2 else 9)
        if x < -3.3:
            d.append(max(0, -h.beach_height(x, y)) * 1.6)
        if y > 10:
            d.append(max(0, math.hypot(x + 1.0, (y - 14)) - 3.2) * 0.5)
        return min(d)

    v = [(x, y, 0.0) for y in ys for x in xs]
    m = len(xs)
    f = []
    for j in range(len(ys) - 1):
        for i in range(m - 1):
            x, y = (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2
            if (-4.0 < x < 13 and 0.2 < y < 13) or (x > 4.6 and -3.3 < y < 13):
                continue
            f.append([j * m + i, j * m + i + 1, (j + 1) * m + i + 1, (j + 1) * m + i])
    used = {i for q in f for i in q}
    shade = kit.shade_on([p if i in used else None for i, p in enumerate(v)], solid)
    c = []
    for (x, y, _), light in zip(v, shade):
        d = near(x, y)
        beach = max(0, min(1, (-1.9 - y) / 3.5)) if x < -4.2 else 1
        c.append((min(1, 0.3 + d / 1.1) * beach, math.exp(-max(0, d) / 0.1), light))
    g.add(v, f, np.array(c), kind=GLASS, relief="smooth", axis=(0, 0, 1))
    mesh = Mesh(g, hand=0, vary=0, rays=0)
    print(f"  water: {mesh.tris()}")
    return mesh
