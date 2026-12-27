# SPDX-License-Identifier: Apache-2.0
"""What the open-air places share: tables, cloth, paving, steps, fruit, fish, plants, signs and water."""
import math

import numpy as np
from mathutils import Vector
from mathutils.geometry import tessellate_polygon

import kit
from kit import CHALK, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TIMBER, WOOD, Geo, Mesh, lin, mix
from town import IRON, STONE

FLOOR = 0.5
WHITE_STONE, BLACK_STONE = mix("#D8CDBD", CHALK, 0.25), mix("#6F6B78", NAVY, 0.12)


def cut(g, outline, color, y0=-0.02, y1=0.0, r=0.01, back=False, **kw):
    """A shape cut from board or cloth with a soft edge, facing -Y. outline: (x, z) all round."""
    p = np.array(outline, float)
    q = np.roll(p, -1, 0)
    if ((p[:, 0] * q[:, 1]) - (q[:, 0] * p[:, 1])).sum() < 0:
        p = p[::-1]
    n = len(p)
    d = np.roll(p, -1, 0) - np.roll(p, 1, 0)
    out = np.stack([d[:, 1], -d[:, 0]], 1) / np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
    rings = [(y0, p - out * r), (y0 + r * 0.7, p), (y1, p)] + ([(y1, p - out * r)] if back else [])
    v = [(x, y, z) for y, ring in rings for x, z in ring]
    f = [[k * n + i, (k + 1) * n + i, (k + 1) * n + (i + 1) % n, k * n + (i + 1) % n] for k in range(len(rings) - 1) for i in range(n)]
    fan = tessellate_polygon([[Vector((x, z, 0)) for x, z in p]])

    def turned(t, up):
        a, b, c = p[list(t)]
        cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        return list(t) if (cross > 0) == up else list(t)[::-1]
    f += [turned(t, True) for t in fan]
    if back:
        f += [[3 * n + i for i in turned(t, False)] for t in fan]
    g.add(v, f, color, axis=(0, 1, 0.0001), **kw)


def oval(a, b, n=16, x=0.0, z=0.0, start=0.0):
    return [(x + a * math.cos(t), z + b * math.sin(t)) for t in np.linspace(start, start + 2 * math.pi, n + 1)[:-1]]


def table(g, w=1.9, d=1.4, top=0.72, color=None, cloth=None, legs=TIMBER):
    """Stands on z = 0 with the slots in the middle: y from -0.75 to 0.65. cloth: (color, color) of a striped one."""
    y0, y1 = -0.75, -0.75 + d
    wood = mix(TIMBER, SAND, 0.4) if color is None else color
    for x in (-w / 2 + 0.1, w / 2 - 0.1):
        for y in (y0 + 0.1, y1 - 0.1):
            g.box(x - 0.05, x + 0.05, y - 0.05, y + 0.05, 0, top - 0.05, g.tint(legs, 0.05), r=0.018, skip="-z+z", kind=WOOD, relief="woodz")
    g.dense = 1.8
    n = 6
    for i in range(n):
        a, b = y0 + (y1 - y0) * i / n, y0 + (y1 - y0) * (i + 1) / n
        e = g.rng.uniform(-0.012, 0.012)
        g.box(-w / 2 + e, w / 2 + e, a + 0.004, b - 0.004, top - 0.055, top + g.rng.uniform(-0.003, 0.003), g.tint(wood, 0.05), r=0.016, skip="-z", kind=WOOD, relief="woodx")
    g.dense = 1.0
    g.box(-w / 2 + 0.06, w / 2 - 0.06, y0 + 0.05, y0 + 0.09, top - 0.17, top - 0.05, g.tint(legs, 0.04), r=0.012, kind=WOOD, relief="woodx")
    if cloth:
        n = 11
        for i in range(n):
            a, b = -w / 2 - 0.03 + (w + 0.06) * i / n, -w / 2 - 0.03 + (w + 0.06) * (i + 1) / n
            fold = lambda x: 0.022 * math.sin(x * 11 + 1)
            low = lambda u: top - 0.37 - 0.05 * math.sin(math.pi * u)
            v = []
            for u in (0, 0.5, 1):
                x = a + (b - a) * u
                v += [(x, y0 + 0.02, top + 0.012), (x, y0 - 0.022, top - 0.004), (x, y0 - 0.034 + fold(x) * 0.5, top - 0.15), (x, y0 - 0.045 + fold(x), low(u))]
            f = [[k * 4 + j, k * 4 + j + 1, k * 4 + j + 5, k * 4 + j + 4] for k in (0, 1) for j in range(3)]
            g.add(v, f, g.tint(cloth[i % 2], 0.03), axis=(0, 1, 0.3), face=(0, -1, 0.3))


def canopy(g, w, front, back, colors, many=9, belly=0.035, drop=0.13, legs=True, under=True):
    """Striped cloth over posts. front and back: (y, z) of its edges."""
    (y0, z0), (y1, z1) = front, back
    ts = np.linspace(0, 1, 5)
    for i in range(many):
        a, b = -w / 2 + w * i / many, -w / 2 + w * (i + 1) / many
        c = g.tint(colors[i % len(colors)], 0.03)

        def at(u, t):
            across = math.sin(math.pi * ((i + u) / many))
            return a + (b - a) * u, y1 + (y0 - y1) * t, z1 + (z0 - z1) * t - belly * 4 * t * (1 - t) * (0.6 + 0.4 * across) + 0.008 * math.sin(math.pi * u)
        v, f = [], []
        for t in ts:
            v += [at(u, t) for u in (0, 0.5, 1)]
        v += [(a + (b - a) * u, y0 - 0.02, z0 - 0.03) for u in (0, 0.5, 1)]
        v += [(a + (b - a) * u, y0 - 0.028, z0 - drop * (0.72 + 0.28 * math.sin(math.pi * u))) for u in (0, 0.5, 1)]
        for r in range(len(ts) + 1):
            f += [[r * 3 + k, r * 3 + k + 1, (r + 1) * 3 + k + 1, (r + 1) * 3 + k] for k in (0, 1)]
        g.add(v, f, c, axis=(0, -0.7, 1), face=(0, -0.7, 1))
        if under:
            g.add([(x, y + 0.012, z - 0.012) for x, y, z in v], f, c * 0.75, axis=(0, 0.7, -1), face=(0, 0.7, -1))
    g.tube([(-w / 2 - 0.03, y0, z0 - 0.012), (w / 2 + 0.03, y0, z0 - 0.012)], 0.02, TIMBER, n=6, kind=WOOD)
    g.tube([(-w / 2 - 0.03, y1, z1 - 0.012), (w / 2 + 0.03, y1, z1 - 0.012)], 0.02, TIMBER, n=6, kind=WOOD)
    if legs:
        for x in (-w / 2 + 0.03, w / 2 - 0.03):
            for y, z in ((y0 + 0.02, z0), (y1 - 0.02, z1)):
                g.tube([(x, y, 0), (x, y, z - 0.01)], 0.028, g.tint(mix(TIMBER, SAND, 0.15), 0.05), n=7, caps=False, kind=WOOD, relief="woodz")
            g.tube([(x, y0 + 0.02, z0 - 0.02), (x, y1 - 0.02, z1 - 0.02)], 0.018, TIMBER, n=5, caps=False, kind=WOOD)


def waves(g, x0, x1, y0, y1, z, pitch=0.62, swing=0.17, step=0.22, period=1.9, colors=(WHITE_STONE, BLACK_STONE), start=None, sharp=False, far=None):
    """Paving of small pale and dark stones in waves. z: a height or a function of the point. start: where the first
    wave begins, for areas that go on into each other. sharp: zigzags. far: (y, name), what the waves behind y belong to."""
    height = z if callable(z) else lambda x, y: z
    xs = np.linspace(x0, x1, max(2, round((x1 - x0) / step)) + 1)
    if sharp:
        turns = [i * period / 2 + period / 4 for i in range(math.ceil(x0 * 2 / period) - 1, math.ceil(x1 * 2 / period))]
        xs = np.array([x0] + [x for x in turns if x0 < x < x1] + [x1])
    form = (lambda a: 2 / math.pi * math.asin(math.sin(a))) if sharp else math.sin
    k = 2 * math.pi / period
    first = y0 if start is None else start
    edge = lambda j, x: first - swing * 1.3 + j * pitch / 2 + swing * form(k * x) * (1 if j % 2 == 0 or sharp else 0.55)
    rows = math.ceil((y1 - first + 2.6 * swing) / (pitch / 2)) + 1
    for j in range(rows):
        v, f = [], []
        lines = [np.clip([edge(j + e, x) for x in xs], y0, y1) for e in (0, 1)]
        if np.all(lines[1] - lines[0] < 1e-6):
            continue
        for ys in lines:
            v += [(x, y, height(x, y)) for x, y in zip(xs, ys)]
        if far and np.mean(lines) > far[0]:
            g.piece = far[1]
        m = len(xs)
        f = [[i, i + 1, m + i + 1, m + i] for i in range(m - 1) if lines[1][i] - lines[0][i] > 1e-6 or lines[1][i + 1] - lines[0][i + 1] > 1e-6]
        g.add(v, f, g.tint(colors[j % 2], 0.02), relief="setts", axis=(0, 0, 1), face=(0, 0, 1))


def lozenges(g, x0, x1, y0, y1, z, size=0.62, colors=(WHITE_STONE, BLACK_STONE)):
    """Pale paving with a dark stone set on its corner wherever four fields meet."""
    n, m = round((x1 - x0) / size), round((y1 - y0) / size)
    a, b = (x1 - x0) / n, (y1 - y0) / m
    k = 0.24
    for i in range(n):
        for j in range(m):
            x, y = x0 + a * i, y0 + b * j
            ring = [(x + a * k, y), (x + a * (1 - k), y), (x + a, y + b * k), (x + a, y + b * (1 - k)), (x + a * (1 - k), y + b), (x + a * k, y + b), (x, y + b * (1 - k)), (x, y + b * k)]
            g.add([(p, q, z) for p, q in ring], [[0, 1, 2, 7], [7, 2, 3, 6], [6, 3, 4, 5]], g.tint(colors[0], 0.03), relief="setts", axis=(0, 0, 1), face=(0, 0, 1))
    for i in range(n + 1):
        for j in range(m + 1):
            x, y = x0 + a * i, y0 + b * j
            c = [(max(x0, min(x1, x + a * k * p)), max(y0, min(y1, y + b * k * q)), z) for p, q in ((-1, 0), (0, -1), (1, 0), (0, 1))]
            g.add(c, [[0, 1, 2, 3]], g.tint(colors[1], 0.05), relief="setts", axis=(0, 0, 1), face=(0, 0, 1))


def steps(g, x0, x1, y, z0, z1, many, deep=0.3, color=None):
    """Broad stone steps that rise away from the viewer."""
    rise = (z1 - z0) / many
    for i in range(many):
        n = max(1, round((x1 - x0) / 1.1))
        for k in range(n):
            a, b = x0 + (x1 - x0) * k / n, x0 + (x1 - x0) * (k + 1) / n
            g.box(a + 0.005, b - 0.005, y + deep * i, y + deep * (i + 1) + 0.08, z0 + rise * i - 0.08, z0 + rise * (i + 1) + g.rng.uniform(-0.004, 0.004), g.tint(STONE if color is None else color, 0.05), r=0.028, skip="-z+y")


def fruit(g, x, y, z, w, d, colors, many=(4, 3), r=0.062, tilt=0.0, wood=None, high=0.1, kind=0.0):
    """A shallow box of round things, tilted towards the viewer."""
    with g.at(x, y, z, rx=-tilt):
        c = mix(TIMBER, SAND, 0.3) if wood is None else wood
        g.box(-w / 2, w / 2, -d / 2, -d / 2 + 0.025, 0, high, g.tint(c, 0.05), r=0.01, skip="-z", kind=WOOD, relief="woodx")
        g.box(-w / 2, w / 2, d / 2 - 0.025, d / 2, 0, high * 1.1, g.tint(c, 0.05), r=0.01, skip="-z+y", kind=WOOD, relief="woodx")
        for s in (-1, 1):
            X = sorted((s * w / 2, s * (w / 2 - 0.025)))
            g.box(*X, -d / 2 + 0.02, d / 2 - 0.02, 0, high, g.tint(c, 0.05), r=0.01, skip="-z-y+y", kind=WOOD, relief="woody")
        g.add([(-w / 2, -d / 2, high * 0.45), (w / 2, -d / 2, high * 0.45), (w / 2, d / 2, high * 0.45), (-w / 2, d / 2, high * 0.45)], [[0, 1, 2, 3]], c * 0.5, face=(0, 0, 1))
        for i in range(many[0]):
            for j in range(many[1]):
                px, py = -w / 2 + (w - 0.02) * (i + 0.5) / many[0] + 0.01, -d / 2 + (d - 0.02) * (j + 0.5) / many[1] + 0.01
                with g.at(px + g.rng.uniform(-0.012, 0.012), py, high * 0.7 + g.rng.uniform(0, 0.03)):
                    g.blob(r, g.tint(g.rng.choice(colors), 0.07), rings=4, n=8, rough=0.05, flat=-0.3, seed=g.rng.randrange(99), relief="smooth", kind=kind)


def fish(g, x, y, z, long=0.26, turn=0.0, color="#8FA9BE", lie=True):
    """On its side when it lies, else swimming; the head at -X."""
    with g.at(x, y, z, rz=turn, rx=-math.pi / 2 if lie else 0):
        L = long
        pts = [(-0.5, 0.012), (-0.44, 0.06), (-0.28, 0.1), (-0.05, 0.11), (0.2, 0.075), (0.38, 0.03), (0.42, 0.024)]
        with g.at(s=(1, 0.55, 1)):
            g.tube([(p * L, 0, 0) for p, _ in pts], [r * L for _, r in pts], color, n=8, kind=GLAZE, relief="smooth")
        cut(g, [(0.36 * L, 0.02 * L), (0.56 * L, 0.14 * L), (0.5 * L, 0), (0.56 * L, -0.14 * L), (0.36 * L, -0.02 * L)], mix(color, NAVY, 0.25), -0.006, 0.006, r=0.004, back=True, kind=GLAZE)
        for s in (-1, 1):
            with g.at(-0.36 * L, s * 0.045 * L, 0.025 * L):
                g.blob((0.04 * L, 0.02 * L, 0.04 * L), CHALK, rings=3, n=8, rough=0, kind=GLAZE)
                with g.at(-0.004 * L, s * 0.013 * L, 0):
                    g.blob((0.022 * L, 0.012 * L, 0.022 * L), NAVY, rings=3, n=7, rough=0, kind=GLAZE)


def shrub(g, x, y, z, s=0.3, color=None, rings=5, n=10):
    with g.at(x, y, z + s * 0.25):
        g.blob((s, s * 0.85, s * 0.75), g.tint(mix(LEAF, SEA, g.rng.uniform(0, 0.25)) if color is None else color, 0.08), rings=rings, n=n, rough=0.2, seed=g.rng.randrange(99), flat=-0.45, relief="leaf")


def pine(g, x, y, z, tall, lean=0.1, size=1.0):
    r = g.rng
    pts = [(x + lean * t * t * tall, y, z - 0.1 + (tall - 0.2) * t) for t in np.linspace(0, 1, 5)]
    g.tube(pts, [0.09, 0.075, 0.06, 0.055, 0.04], mix(TIMBER, "#6B4630", 0.4), n=7, kind=WOOD, relief="woodz")
    for dx, dz, s in ((0, 0, 1), (-0.45, -0.12, 0.62), (0.42, -0.16, 0.66)):
        with g.at(x + lean * tall + dx * size, y + r.uniform(-0.15, 0.15), z + tall + dz - 0.25):
            g.blob((0.62 * s * size, 0.55 * s * size, 0.36 * s * size), g.tint(mix(LEAF, DEEP, 0.3), 0.07), rings=4, n=10, rough=0.2, seed=r.randrange(99), flat=-0.5, under=True, relief="leaf")


def cypress(g, x, y, z, tall):
    with g.at(x, y, z - 0.05):
        g.blob((tall * 0.17, tall * 0.17, tall * 0.62), g.tint(mix(LEAF, DEEP, 0.42), 0.06), rings=8, n=9, rough=0.12, seed=g.rng.randrange(99), flat=-0.6, relief="leaf")


def board_sign(name, x, y, z, outline, color, side=1, seed=60):
    """A blank board on an iron arm that swings."""
    g = Geo(name, seed)
    with g.at(x, y, z):
        g.tube([(-0.14 * side, 0.02, 0.0), (0.5 * side, -0.05, 0.02)], 0.02, IRON, n=6, kind=METAL)
        for k in (0.1, 0.38):
            g.tube([(k * side, -0.04, 0.0), (k * side, -0.04, -0.09)], 0.009, IRON, n=4, caps=False, kind=METAL)
        top = max(p[1] for p in outline)
        with g.at(0.24 * side, -0.02, -0.09 - top):
            cut(g, outline, color, -0.045, 0.0, r=0.012, back=True, kind=WOOD, relief="woodx")
            cut(g, [(a * 0.78, b * 0.78) for a, b in outline], CHALK, -0.056, 0.01, r=0.01, back=True, kind=WOOD, relief="woodx")
    return Mesh(g, pivot=(x, y - 0.04, z), rays=16)


def sea(name, xs, ys, land, shore, solid=(), z=0.0):
    """Water. land(x, y): true where none is needed. shore(x, y): how far the next wall or beach is."""
    g = Geo(name, 1)
    v = [(x, y, z) for y in ys for x in xs]
    m = len(xs)
    f = [[j * m + i, j * m + i + 1, (j + 1) * m + i + 1, (j + 1) * m + i] for j in range(len(ys) - 1) for i in range(m - 1)
         if not land((xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2)]
    used = {i for q in f for i in q}
    shade = kit.shade_on([p if i in used and max(abs(p[0]), abs(p[1])) < 16 else None for i, p in enumerate(v)], solid) if solid else [1.0] * len(v)
    c = []
    for (x, y, _), light in zip(v, shade):
        d = max(0, shore(x, y))
        c.append((min(1, 0.3 + d / 1.1), math.exp(-d / 0.1), light))
    g.add(v, f, np.array(c), kind=GLASS, relief="smooth", axis=(0, 0, 1))
    return Mesh(g, hand=0, vary=0, rays=0)


def shot(at, away, yaw=0.0, pitch=10.0):
    """A camera for place.py from a point with Z up and angles in degrees."""
    x, y, z = at
    return (x, z, -y), away, round(math.radians(yaw), 4), round(math.radians(pitch), 4)


def pennant(name, where, color, long=0.55):
    """A flag on a short pole."""
    g = Geo(name, 26)
    with g.at(*where):
        g.tube([(0, 0, -0.1), (0, 0, 0.75)], 0.018, TIMBER, n=6, kind=WOOD)
        with g.at(0, 0, 0.77):
            g.blob(0.034, SUNNY, rings=4, n=7, rough=0, kind=METAL)
        for back in (0, 1):
            g.grid(lambda u, v: (0.02 + long * u, 0.04 * math.sin(u * 5.5) * u + 0.012 * back, 0.7 - (0.32 - 0.05 * u) * v - 0.05 * u), 8, 3,
                   lambda a, b, c: lin(color) if (0.7 - c) / 0.36 < 0.5 else lin(CHALK), flip=not back, axis=(0, 1, 0))
    return Mesh(g, pivot=where, rays=0)


def cat(g, x, y, z, turn=0.0, s=1.0, color="#3B3346", asleep=False):
    """Lies with its paws under it and its tail round a corner; the head at -Y."""
    c = lin(color) if isinstance(color, str) else color
    with g.at(x, y, z, rz=turn, s=s):
        with g.at(0, 0.05, 0.085):
            g.blob((0.105, 0.19, 0.095), c, rings=6, n=11, rough=0.05, relief="smooth")
        with g.at(0, -0.15, 0.155 if not asleep else 0.09):
            g.blob((0.075, 0.066, 0.064), c, rings=6, n=11, rough=0.03, relief="smooth")
            for k in (-1, 1):
                g.tube([(k * 0.045, 0.0, 0.035), (k * 0.055, -0.005, 0.095)], [0.026, 0.003], c, n=5, caps=False)
                with g.at(k * 0.028, -0.058, 0.012):
                    g.blob((0.014, 0.007, 0.012 if not asleep else 0.003), SUNNY, rings=3, n=7, rough=0, kind=GLAZE)
            with g.at(0, -0.066, -0.012):
                g.blob(0.009, "#F29C86", rings=3, n=6, rough=0)
        for k in (-1, 1):
            g.tube([(k * 0.05, -0.08, 0.03), (k * 0.05, -0.2, 0.02)], [0.03, 0.026], c, n=6)
        g.tube([(0.03, 0.22, 0.06), (0.11, 0.25, 0.03), (0.17, 0.17, -0.02), (0.18, 0.12, -0.12), (0.2, 0.12, -0.2)], [0.03, 0.028, 0.026, 0.024, 0.014], c, n=6)


def basket(g, x, y, z, s=1.0, color="#D9A85C", fill=None):
    """Woven, with a high handle."""
    c = lin(color)
    with g.at(x, y, z, s=s):
        g.lathe([(0.12, 0), (0.15, 0.05), (0.158, 0.055), (0.158, 0.075), (0.165, 0.08), (0.175, 0.13), (0.19, 0.14), (0.19, 0.165), (0.165, 0.16), (0.15, 0.1), (0, 0.09)], [c, c, c * 0.8, c, c, c, c * 0.8, c, c * 0.6, c * 0.5], n=14, caps=False)
        g.tube([(0.175 * math.cos(t), 0, 0.15 + 0.2 * math.sin(t)) for t in np.linspace(0.02, math.pi - 0.02, 9)], 0.014, c * 0.85, n=5, caps=False)
        if fill:
            for i in range(6):
                t = i * 1.05
                r = 0.085 if i else 0.0
                with g.at(r * math.cos(t), r * math.sin(t), 0.16):
                    g.blob(0.062, g.tint(g.rng.choice(fill), 0.07), rings=4, n=8, rough=0.05, relief="smooth")


def parasol(g, x, y, z, r, colors, lean=(0.0, 0.0), n=8, pole=0.0, belly=0.35):
    """An umbrella or a sunshade, open; its tip at the top of the pole."""
    with g.at(x, y, z, rx=lean[0], ry=lean[1]):
        g.tube([(0, 0, 0), (0, 0, pole)], 0.016, TIMBER, n=6, kind=WOOD)
        rows = [(0.0, 0.0), (0.4, -0.06), (0.75, -0.18), (1.0, -belly)]
        for i in range(n):
            a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
            v = [(0, 0, pole)]
            for k, h in rows[1:]:
                v += [(k * r * math.cos(t) * q, k * r * math.sin(t) * q, pole + h * r) for t, q in ((a, 1), ((a + b) / 2, 0.955), (b, 1))]
            f = [[0, 1, 2], [0, 2, 3]] + [[1 + 3 * j + e, 4 + 3 * j + e, 5 + 3 * j + e, 2 + 3 * j + e] for j in (0, 1) for e in (0, 1)]
            c = g.tint(colors[i % len(colors)], 0.03)
            with g.welded():
                g.add(v, f, c, axis=(0, 0, 1), face=(0, 0, 1))
            g.add([(p, q, w - 0.012) for p, q, w in v], f, c * 0.75, axis=(0, 0, 1), face=(0, 0, -1))


def pigeon(g, x, y, z, turn=0.0, s=1.0, peck=False):
    grey, dark = lin("#9AA3B8"), mix("#5C6784", NAVY, 0.3)
    with g.at(x, y, z, rz=turn, s=s):
        g.tube([(0, 0.17, 0.07), (0, 0.08, 0.085), (0, 0.0, 0.1), (0, -0.07, 0.115), (0, -0.1, 0.13)], [0.02, 0.05, 0.065, 0.055, 0.035], grey, n=8, relief="smooth")
        head = (0, -0.15, 0.06) if peck else (0, -0.105, 0.185)
        g.tube([(0, -0.08, 0.13), head], [0.042, 0.03], mix(SEA, PLUM, 0.55), n=7)
        with g.at(*head):
            g.blob(0.036, grey, rings=4, n=8, rough=0)
            g.tube([(0, -0.03, 0), (0, -0.06, -0.008)], [0.01, 0.002], SUNNY, n=5, caps=False)
        for k in (-1, 1):
            with g.at(k * 0.055, 0.03, 0.105, rx=-0.15):
                g.blob((0.018, 0.09, 0.038), dark, rings=3, n=7, rough=0)
            g.tube([(k * 0.022, -0.01, 0), (k * 0.022, 0, 0.05)], 0.006, CORAL, n=4, caps=False)


def suitcase(g, x, y, z, w, d, tall, color, turn=0.0):
    with g.at(x, y, z, rz=turn):
        g.box(-w / 2, w / 2, -d / 2, d / 2, 0, tall, g.tint(color, 0.04), r=min(d, tall) * 0.16)
        for q in (-0.28, 0.28):
            g.box(w * q - 0.016, w * q + 0.016, -d / 2 - 0.007, d / 2 + 0.007, -0.002, tall + 0.007, mix(TIMBER, SAND, 0.2), r=0.005, skip="-z")
        g.tube([(-0.06, 0, tall), (-0.05, 0, tall + 0.04), (0.05, 0, tall + 0.04), (0.06, 0, tall)], 0.011, IRON, n=5, caps=False)


def bench(g, x, y, z, turn=0.0, color=SEA, w=1.1):
    with g.at(x, y, z, rz=turn):
        for k in range(3):
            g.box(-w / 2, w / 2, -0.2 + 0.13 * k, -0.09 + 0.13 * k, 0.31, 0.345, g.tint(color, 0.05), r=0.012, kind=WOOD, relief="woodx")
        for k in range(2):
            g.box(-w / 2, w / 2, 0.2 + 0.02 * k, 0.235 + 0.02 * k, 0.44 + 0.13 * k, 0.54 + 0.13 * k, g.tint(color, 0.05), r=0.012, kind=WOOD, relief="woodx")
        for s in (-1, 1):
            a = s * (w / 2 - 0.1)
            g.tube([(a, -0.2, 0), (a, -0.17, 0.3), (a, 0.17, 0.3), (a, 0.27, 0.68)], 0.02, IRON, n=6, kind=METAL)
            g.tube([(a, 0.22, 0), (a, 0.17, 0.3)], 0.02, IRON, n=6, caps=False, kind=METAL)
            g.tube([(a, -0.19, 0.3), (a, -0.19, 0.47), (a, 0.2, 0.5)], 0.016, IRON, n=5, kind=METAL)


def bicycle(g, x, y, z, turn=0.0, color=CORAL, lean=0.12):
    """Along X, the front wheel at -X, with a basket."""
    with g.at(x, y, z, rz=turn, rx=lean):
        for k in (-0.42, 0.42):
            for r, t, c in ((0.27, 0.022, NAVY), (0.235, 0.01, CHALK)):
                g.tube([(k + r * math.cos(a), 0, 0.29 + r * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 19)[:-1]], t, c, n=5, closed=True)
            for i in range(4):
                a = math.pi * i / 4
                g.tube([(k - 0.23 * math.cos(a), 0, 0.29 - 0.23 * math.sin(a)), (k + 0.23 * math.cos(a), 0, 0.29 + 0.23 * math.sin(a))], 0.004, CHALK, n=3, caps=False, kind=METAL)
        for line in (((-0.42, 0.29), (-0.3, 0.72)), ((-0.32, 0.64), (0.16, 0.66)), ((-0.33, 0.58), (0.05, 0.28)), ((0.05, 0.28), (0.17, 0.72)), ((0.05, 0.28), (0.42, 0.29)), ((0.42, 0.29), (0.15, 0.62))):
            g.tube([(a, 0, b) for a, b in line], 0.018, color, n=6, kind=GLAZE)
        with g.at(0.18, 0, 0.74):
            g.blob((0.1, 0.055, 0.03), TIMBER, rings=4, n=8, rough=0)
        g.tube([(-0.24, -0.17, 0.8), (-0.3, -0.05, 0.77), (-0.3, 0.05, 0.77), (-0.24, 0.17, 0.8)], 0.014, IRON, n=5, kind=METAL)
        g.box(-0.58, -0.36, -0.11, 0.11, 0.56, 0.74, "#D9A85C", r=0.025)
