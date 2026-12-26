# SPDX-License-Identifier: Apache-2.0
"""Vehicles, buildings and what stands in the streets, as toys. A building says what it is by one big thing on it."""
from things_body import figure
from things_kit import *  # noqa: F403

GLASSY = "#9AD3E3"


@thing("boat")
def boat(g):
    hull(g, 0.50, 0.17, 0.22, BLUE, WHITE)
    g.b(0, 0, 0, 0.30, 0.18, 0.045, TIMBER, r=0.015, kind=WOOD)
    g.rod([(-0.03, 0, 0.16), (-0.03, 0, 0.98)], 0.019, TIMBER, n=6, kind=WOOD)
    sail(g, [(0.0, 0.30), (0.36, 0.30), (0.0, 0.94)], WHITE, 0.05)
    sail(g, [(-0.06, 0.30), (-0.36, 0.30), (-0.06, 0.84)], CORAL, 0.05)
    g.rod([(-0.03, 0, 0.285), (0.38, 0, 0.285)], 0.014, TIMBER, n=5)
    g.flag(-0.03, 0, 0.94, 0.12, SUNNY)


def hull(g, half, wide, high, color, rim, z=0.03):
    """An open boat along X, its bow to the left."""
    v, f = [], []
    m = 9
    prof = [(-1.0, 0.03, 1.22), (-0.90, 0.42, 1.10), (-0.60, 0.82, 1.0), (-0.10, 1.0, 0.95), (0.50, 0.92, 0.97), (0.92, 0.66, 1.04), (1.0, 0.58, 1.06)]
    for x, w, top in prof:
        for j in range(m):
            a = PI * j / (m - 1)
            deep = math.sin(a) ** 0.7
            v.append((x * half * (1 - 0.12 * deep * (1 if abs(x) > 0.5 else 0)), -math.cos(a) * w * wide * (1 - 0.25 * deep), z + high * (top - top * deep * (0.96 if x > -0.95 else 0.7))))
    for i in range(len(prof) - 1):
        for j in range(m - 1):
            a = i * m + j
            f.append([a, a + 1, a + m + 1, a + m][::-1])
    g.add(v, f, color, kind=WOOD)
    e = (len(prof) - 1) * m
    g.add(v[e:] + [tuple(np.mean(v[e:], 0))], [[j, j + 1, m] for j in range(m - 1)] + [[m - 1, 0, m]], color, face=(1, 0, 0), kind=WOOD)
    left, right = [v[i * m] for i in range(len(prof))], [v[i * m + m - 1] for i in range(len(prof))]
    g.rod(left[1:] + right[1:][::-1] + [right[0]], 0.022, rim, n=5, closed=True, kind=WOOD)
    inner = [(p[0] * 0.96, p[1] * 0.93, z + high * 0.72) for p in left] + [(p[0] * 0.96, p[1] * 0.93, z + high * 0.72) for p in right[::-1]]
    k = len(prof)
    g.add(inner, [[i, i + 1, 2 * k - 2 - i, 2 * k - 1 - i] for i in range(k - 1)], "#C99257", face=(0, 0, 1), kind=WOOD)


def sail(g, pts, color, belly):
    a, b, c = (np.array((p[0], 0, p[1])) for p in pts)
    def fn(side):
        def f(u, v):
            p = a + (b - a) * u * (1 - v) + (c - a) * v
            return (p[0], -belly * 4 * u * (1 - u) * (1 - v) ** 0.5 * 1.0 + 0.008 * side, p[2])
        return f
    flip = (b[0] - a[0]) < 0
    g.grid(fn(-1), 4, 5, color, flip=flip)
    g.grid(fn(1), 4, 3, mix(color, NAVY, 0.15), flip=not flip)


@thing("ship")
def ship(g):
    """A steamer with two funnels: many decks, big."""
    v = [(-0.56, 0.30), (0.50, 0.26), (0.44, 0.0), (-0.42, 0.0)]
    g.plate(v, -0.15, 0.15, "#C93A34", bev=0.06)
    g.plate([(-0.565, 0.32), (0.505, 0.28), (0.495, 0.20), (-0.545, 0.22)], -0.158, 0.158, NAVY, bev=0.055)
    g.b(-0.01, 0, 0.27, 0.84, 0.25, 0.12, WHITE, r=0.03)
    g.b(0.0, 0, 0.38, 0.66, 0.21, 0.11, WHITE, r=0.03)
    g.b(-0.20, 0, 0.48, 0.22, 0.19, 0.09, WHITE, r=0.03)
    for i in range(8):
        g.disc(-0.34 + 0.095 * i, 0.33, -0.132, 0.024, BLUE, n=8, kind=GLASS)
    for i in range(6):
        g.disc(-0.24 + 0.095 * i, 0.435, -0.112, 0.022, BLUE, n=8, kind=GLASS)
    g.b(-0.20, -0.096, 0.51, 0.17, 0.012, 0.035, BLUE, r=0.004, kind=GLASS)
    for x in (0.02, 0.20):
        with g.at(x, 0, 0.48, ry=0.10):
            g.lathe([(0.062, 0), (0.062, 0.15), (0.064, 0.15), (0.064, 0.20), (0.060, 0.23), (0.045, 0.23), (0, 0.18)], [CORAL, CORAL, WHITE, NAVY, NAVY, INK], n=12, caps=False)
        g.ball(x + 0.06, 0.0, 0.78, (0.07, 0.055, 0.05), "#DDE0EA", n=8, rings=5, rough=0.1)
        g.ball(x + 0.14, 0.0, 0.84, (0.05, 0.045, 0.04), "#DDE0EA", n=7, rings=4, rough=0.1)
    g.rod([(-0.42, 0, 0.38), (-0.42, 0, 0.66)], 0.010, TIMBER, n=5)
    g.plate([(-0.42, 0.58), (-0.30, 0.62), (-0.42, 0.66)], -0.006, 0.006, SUNNY, bev=0.002)
    g.deck(circle(0.55, 18, -0.02, 0, ry=0.21), 0, 0.045, SEA, bev=0.02, kind=GLASS)
    for i in range(9):
        a = PI + PI * (i + 0.5) / 9
        g.ball(-0.02 + 0.50 * math.cos(a), 0.18 * math.sin(a), 0.045, (0.045, 0.03, 0.022), WHITE, n=6, rings=3, rough=0)


@thing("bus")
def bus(g):
    with g.at(rz=0.38):
        g.b(0, 0, 0.09, 1.0, 0.34, 0.46, CORAL, r=0.07)
        g.b(0, 0, 0.09, 1.01, 0.35, 0.10, "#B9432C", r=0.03)
        g.b(0, 0, 0.255, 1.012, 0.352, 0.045, WHITE, r=0.01)
        g.b(0, 0, 0.545, 0.80, 0.25, 0.035, WHITE, r=0.015)
        for i in range(5):
            g.b(-0.225 + 0.155 * i, -0.17, 0.335, 0.125, 0.02, 0.145, GLASSY, r=0.012, kind=GLASS, glow=0.5)
            g.b(-0.225 + 0.155 * i, 0.17, 0.335, 0.125, 0.02, 0.145, GLASSY, r=0.012, kind=GLASS, glow=0.5)
        g.b(-0.395, -0.172, 0.12, 0.13, 0.02, 0.36, GLASSY, r=0.012, kind=GLASS)
        g.b(-0.395, -0.184, 0.12, 0.014, 0.01, 0.36, CORAL, r=0.003)
        g.b(-0.50, 0, 0.32, 0.02, 0.29, 0.17, GLASSY, r=0.012, kind=GLASS)
        g.b(-0.502, 0, 0.495, 0.02, 0.22, 0.035, SUNNY, r=0.008, glow=0.6)
        for s in (-1, 1):
            g.ball(-0.505, s * 0.115, 0.19, (0.02, 0.036, 0.036), "#FFF1B0", n=8, rings=4, rough=0, glow=1.0)
            for x in (-0.27, 0.29):
                g.wheel(x, s * 0.155, 0.09, 0.095, 0.07)
                if s > 0:
                    with g.at(x, s * 0.19, 0.09, rz=PI):
                        g.disc(0, 0, -0.012, 0.06, STEEL, n=9)
        g.rod([(-0.50, -0.17, 0.44), (-0.545, -0.22, 0.44), (-0.545, -0.22, 0.38)], 0.012, INK, n=5)


@thing("train")
def train(g):
    """A steam engine and a wagon."""
    for y in (-0.10, 0.10):
        g.rod([(-0.56, y, 0.045), (0.56, y, 0.045)], 0.014, STEEL, n=5, kind=METAL)
    for i in range(9):
        g.b(-0.50 + 0.125 * i, 0, 0, 0.05, 0.30, 0.03, "#8F5B2C", r=0.008)
    z = 0.06
    with g.aside(-0.33, 0, z + 0.21):
        g.lathe([(0, -0.20), (0.085, -0.195), (0.105, -0.17), (0.108, 0.02), (0.108, 0.17)], SEA, n=14, caps=False, kind=GLAZE)
        for q in (-0.10, 0.06):
            g.lathe([(0.108, q), (0.116, q + 0.006), (0.116, q + 0.024), (0.108, q + 0.03)], SUNNY, n=14, caps=False, kind=METAL)
    g.b(-0.30, 0, z + 0.055, 0.46, 0.19, 0.06, "#C93A34", r=0.012)
    g.b(-0.105, 0, z + 0.08, 0.20, 0.24, 0.32, CORAL, r=0.02)
    g.b(-0.105, 0, z + 0.395, 0.25, 0.28, 0.035, NAVY, r=0.012)
    g.b(-0.105, -0.12, z + 0.22, 0.12, 0.02, 0.13, GLASSY, r=0.01, kind=GLASS, glow=0.5)
    with g.at(-0.46, 0, z + 0.30):
        g.lathe([(0.036, 0), (0.036, 0.09), (0.062, 0.135), (0.055, 0.15), (0, 0.12)], NAVY, n=11, caps=False)
    g.ball(-0.30, 0, z + 0.325, (0.045, 0.045, 0.042), SUNNY, n=9, rings=5, rough=0, kind=METAL)
    for x, zz, r in ((-0.44, 0.60, 0.062), (-0.36, 0.68, 0.082), (-0.24, 0.74, 0.098)):
        g.ball(x, 0, z + zz, (r, r * 0.8, r * 0.85), "#E9ECF4", n=9, rings=6, rough=0.06)
    with g.at(-0.535, 0, z + 0.21, ry=-PI / 2):
        g.lathe([(0.032, 0), (0.028, 0.018), (0, 0.02)], "#FFF1B0", n=9, caps=False, glow=1.0)
    g.plate([(-0.60, z + 0.0), (-0.52, z + 0.0), (-0.52, z + 0.10)], -0.09, 0.09, SUNNY, bev=0.008)
    g.b(0.31, 0, z + 0.075, 0.44, 0.24, 0.26, SUNNY, r=0.02)
    g.b(0.31, 0, z + 0.33, 0.48, 0.28, 0.035, NAVY, r=0.012)
    for i in range(3):
        g.b(0.175 + 0.135 * i, -0.12, z + 0.18, 0.09, 0.02, 0.11, GLASSY, r=0.01, kind=GLASS, glow=0.5)
    g.b(0.05, 0, z + 0.06, 0.10, 0.05, 0.03, INK, r=0.006)
    for x, r in ((-0.44, 0.055), (-0.31, 0.055), (-0.12, 0.085), (0.19, 0.055), (0.43, 0.055)):
        for s in (-1, 1):
            g.wheel(x, s * 0.105, z + r - 0.01, r, 0.04, INK, SUNNY if s < 0 else INK, n=10)
    g.rod([(-0.44, -0.140, z + 0.05), (-0.12, -0.140, z + 0.08)], 0.012, STEEL, n=5, kind=METAL)


def car_body(g, color, dark, taxi=False):
    g.b(0, 0, 0.10, 0.98, 0.42, 0.20, color, r=0.07, kind=GLAZE)
    g.b(0, 0, 0.085, 1.0, 0.40, 0.06, dark, r=0.02)
    roof = [(-0.27, 0.29), (0.34, 0.29), (0.25, 0.49), (0.18, 0.52), (-0.10, 0.52), (-0.17, 0.49)]
    g.plate(roof, -0.18, 0.18, color, bev=0.04, kind=GLAZE)
    for q in (-1, 1):
        with g.at(0, 0, 0, rz=0 if q < 0 else PI):
            k = -q
            a = [(-0.215 * k, 0.315), (0.015 * k, 0.315), (0.015 * k, 0.485), (-0.135 * k, 0.485)]
            b = [(0.055 * k, 0.315), (0.285 * k, 0.315), (0.215 * k, 0.485), (0.055 * k, 0.485)]
            for w in (a, b):
                g.plate(w, -0.192, -0.15, GLASSY, bev=0.008, hidden=True, kind=GLASS)
    for x0, z0, x1, z1 in ((-0.262, 0.31, -0.172, 0.485), (0.335, 0.31, 0.252, 0.485)):
        g.add([(x0 - 0.012 if x0 < 0 else x0 + 0.012, -0.14, z0), (x0 - 0.012 if x0 < 0 else x0 + 0.012, 0.14, z0), (x1 - 0.012 if x0 < 0 else x1 + 0.012, 0.13, z1), (x1 - 0.012 if x0 < 0 else x1 + 0.012, -0.13, z1)], [[0, 1, 2, 3]], GLASSY, kind=GLASS, face=(-1 if x0 < 0 else 1, 0, 0.5))
    for s in (-1, 1):
        g.ball(-0.485, s * 0.135, 0.215, (0.02, 0.045, 0.042), "#FFF1B0", n=8, rings=4, rough=0, glow=1.0)
        g.ball(0.487, s * 0.145, 0.215, (0.015, 0.035, 0.030), RED, n=7, rings=4, rough=0)
        for x in (-0.29, 0.29):
            g.wheel(x, s * 0.185, 0.105, 0.115, 0.08)
    g.b(-0.495, 0, 0.115, 0.03, 0.34, 0.045, STEEL, r=0.012, kind=METAL)
    g.b(0.495, 0, 0.115, 0.03, 0.34, 0.045, STEEL, r=0.012, kind=METAL)
    g.b(0.02, -0.212, 0.245, 0.06, 0.012, 0.018, STEEL, r=0.004, kind=METAL)


@thing("car")
def car(g):
    with g.at(rz=0.45):
        car_body(g, "#4A78C8", BLUE)
        g.b(-0.36, 0, 0.292, 0.20, 0.10, 0.014, WHITE, r=0.004)


@thing("taxi")
def taxi(g):
    with g.at(rz=0.45):
        car_body(g, SUNNY, INK)
        for i in range(9):
            for j in range(2):
                if (i + j) % 2 == 0:
                    g.b(-0.20 + 0.05 * i, -0.214, 0.175 + 0.045 * j, 0.05, 0.010, 0.045, INK, r=0.002)
        g.b(0.04, 0, 0.51, 0.25, 0.12, 0.085, WHITE, r=0.02, glow=0.9)
        for i in range(4):
            g.b(-0.035 + 0.05 * i, -0.062, 0.53 + 0.022 * (i % 2), 0.05, 0.008, 0.022, INK, r=0.002)


@thing("bicycle")
def bicycle(g):
    r = 0.225
    with g.at(rz=0.22):
        for x in (-0.31, 0.31):
            with g.facing(x, 0, r):
                g.rod([(r * 0.90 * math.cos(2 * PI * i / 20), r * 0.90 * math.sin(2 * PI * i / 20), 0) for i in range(20)], 0.026, INK, n=5, closed=True)
                for i in range(4):
                    a = PI * i / 4
                    g.rod([(-r * 0.88 * math.cos(a), -r * 0.88 * math.sin(a), 0), (r * 0.88 * math.cos(a), r * 0.88 * math.sin(a), 0)], 0.007, STEEL, n=3, caps=False, kind=METAL)
                g.ball(0, 0, 0, (0.03, 0.03, 0.04), SUNNY, n=7, rings=4, rough=0)
        A, B, C, D, E = (0.31, 0, r), (0.06, 0, r - 0.01), (0.13, 0, 0.50), (-0.20, 0, 0.52), (-0.31, 0, r)
        for p, q in ((A, B), (A, C), (B, C), (B, D), (C, D), (D, E)):
            g.rod([p, q], 0.024, CORAL, n=6)
        g.rod([D, (-0.17, 0, 0.64)], 0.020, STEEL, n=6, kind=METAL)
        g.rod(smooth([(-0.10, -0.17, 0.62), (-0.18, -0.12, 0.655), (-0.17, 0, 0.65), (-0.18, 0.12, 0.655), (-0.10, 0.17, 0.62)], 9), 0.018, STEEL, n=5, kind=METAL)
        for s in (-1, 1):
            g.rod([(-0.10, s * 0.17, 0.62), (-0.03, s * 0.185, 0.605)], 0.026, TIMBER, n=6)
        g.rod([C, (0.145, 0, 0.56)], 0.018, STEEL, n=5, kind=METAL)
        g.ball(0.17, 0, 0.58, (0.105, 0.055, 0.032), TIMBER, n=9, rings=5, rough=0)
        with g.facing(0.06, -0.028, r - 0.01):
            g.lathe([(0.065, -0.01), (0.068, 0), (0.05, 0.012), (0, 0.012)], SUNNY, n=11, caps=False, kind=METAL)
        g.rod([(0.06, -0.05, r), (0.115, -0.055, r - 0.085)], 0.012, STEEL, n=5, kind=METAL)
        g.b(0.115, -0.085, r - 0.10, 0.065, 0.06, 0.02, INK, r=0.006)
        g.rod([(0.06, 0.05, r - 0.02), (0.005, 0.055, r + 0.065)], 0.012, STEEL, n=5, kind=METAL)
        g.b(0.005, 0.085, r + 0.06, 0.065, 0.06, 0.02, INK, r=0.006)
        g.b(-0.31, 0, 0.50, 0.19, 0.20, 0.13, "#D9A062", r=0.02)
        g.ball(-0.31, 0, 0.64, (0.08, 0.08, 0.05), LEAF, n=8, rings=5, rough=0.15)
        g.rod([(0.20, 0.01, 0.20), (0.24, 0.10, 0.0)], 0.013, STEEL, n=5, kind=METAL)


@thing("plane")
def plane(g):
    on = 0.42
    g.base(0.22, 0.05)
    g.rod([(0.04, 0, 0.04), (0.0, 0, on)], 0.018, STEEL, n=6, kind=METAL)
    with g.at(0, 0, on + 0.05, ry=0.16, rz=0.38):
        with g.at(0.0, 0, 0, ry=-PI / 2):
            g.lathe([(0, -0.50), (0.03, -0.49), (0.065, -0.36), (0.098, -0.14), (0.102, 0.18), (0.09, 0.32), (0.055, 0.42), (0, 0.46)], WHITE, n=14, caps=False, kind=GLAZE)
        g.b(0.02, 0, -0.035, 0.66, 0.206, 0.028, CORAL, r=0.008)
        for s in (-1, 1):
            g.deck([(-0.16, 0.06 * s), (0.08, 0.06 * s), (0.22, 0.52 * s), (0.10, 0.52 * s)], -0.055, -0.020, "#8FB0E6", bev=0.012)
            g.deck([(0.36, 0.02 * s), (0.47, 0.02 * s), (0.54, 0.19 * s), (0.46, 0.19 * s)], 0.02, 0.045, "#8FB0E6", bev=0.010)
            with g.at(-0.02, 0.24 * s, -0.095, ry=-PI / 2):
                g.lathe([(0.030, -0.09), (0.045, -0.06), (0.048, 0.06), (0.038, 0.075), (0, 0.05)], BLUE, n=9, caps=False)
            for i in range(6):
                g.ball(-0.24 + 0.085 * i, s * 0.096, 0.030, (0.020, 0.010, 0.020), BLUE, n=6, rings=3, rough=0)
            g.ball(-0.355, s * 0.048, 0.045, (0.034, 0.024, 0.022), INK, n=7, rings=4, rough=0, kind=GLASS)
        g.plate([(0.34, 0.06), (0.50, 0.04), (0.56, 0.29), (0.47, 0.29)], -0.016, 0.016, CORAL, bev=0.010)
    g.cloud(-0.10, 0.06, 0.13, 0.42, "#EEF1F7")


@thing("ambulance")
def ambulance(g):
    w = "#F6F4EE"
    with g.at(rz=0.42):
        g.b(0.13, 0, 0.09, 0.72, 0.42, 0.48, w, r=0.05)
        g.plate([(-0.50, 0.10), (-0.20, 0.10), (-0.20, 0.52), (-0.33, 0.52), (-0.42, 0.33), (-0.50, 0.29)], -0.20, 0.20, w, bev=0.035)
        g.plate([(-0.40, 0.33), (-0.25, 0.33), (-0.25, 0.475), (-0.33, 0.475)], -0.212, -0.17, GLASSY, bev=0.008, hidden=True, kind=GLASS)
        g.add([(-0.435, -0.15, 0.335), (-0.435, 0.15, 0.335), (-0.35, 0.14, 0.50), (-0.35, -0.14, 0.50)], [[0, 1, 2, 3]], GLASSY, kind=GLASS, face=(-1, 0, 0.4))
        g.b(0.0, 0, 0.185, 1.005, 0.432, 0.075, SEA, r=0.012)
        g.plate(heart(0.25, 0.20, 0.415), -0.226, -0.19, CORAL, bev=0.010, hidden=True)
        g.pulse(0.20, 0.42, -0.229, 0.20, r=0.009)
        g.b(-0.13, 0, 0.555, 0.12, 0.30, 0.035, STEEL, r=0.01)
        for s in (-1, 1):
            g.ball(-0.13, s * 0.09, 0.605, (0.05, 0.055, 0.045), "#3E8FE0", n=9, rings=5, rough=0, kind=GLASS, glow=1.0)
            g.ball(-0.50, s * 0.13, 0.235, (0.02, 0.04, 0.036), "#FFF1B0", n=8, rings=4, rough=0, glow=1.0)
            for x in (-0.29, 0.30):
                g.wheel(x, s * 0.185, 0.10, 0.11, 0.08)
        g.b(0.492, 0, 0.13, 0.012, 0.012, 0.42, STONE, r=0.003)


@thing("seat")
def seat(g):
    """A pair of bus seats with a yellow pole and its button."""
    with g.at(rz=-0.35):
        g.b(0.02, 0, 0, 1.0, 0.60, 0.045, "#8C93A8", r=0.015)
        g.b(0, 0.06, 0.04, 0.60, 0.10, 0.20, STEEL, r=0.02, kind=METAL)
        for s in (-1, 1):
            x = s * 0.215
            g.b(x, -0.03, 0.22, 0.405, 0.42, 0.115, BLUE, r=0.045)
            with g.at(x, 0.17, 0.27, rx=-0.15):
                g.plate(rect(0.415, 0.66, 0.10, 0, 0.33, k=5), 0.0, 0.075, SEA, bev=0.02)
                g.plate(rect(0.345, 0.47, 0.06, 0, 0.26, k=4), -0.055, 0.02, BLUE, bev=0.03, hidden=True)
                for u, v, c in ((-0.09, 0.13, CORAL), (0.08, 0.20, SUNNY), (-0.06, 0.31, SUNNY), (0.09, 0.39, CORAL)):
                    g.plate(rect(0.075, 0.032, 0, u, v), -0.062, 0, c, bev=0.004, hidden=True)
                g.rod(arc(0, 0.62, 0.085, 0, 180, 6, y=0.035), 0.022, SUNNY, n=6)
        g.rod([(0.475, -0.10, 0.03), (0.475, -0.10, 1.12)], 0.026, SUNNY, n=9, kind=GLAZE)
        g.b(0.475, -0.125, 0.66, 0.085, 0.07, 0.12, INK, r=0.015)
        g.disc(0.475, 0.72, -0.175, 0.030, RED, thick=0.03, n=10, glow=0.5)


@thing("stop")
def stop(g):
    """Where the bus stops: a shelter with a bench and a pole with a bus on its sign."""
    g.b(0, 0, 0, 1.0, 0.44, 0.045, STONE, r=0.015)
    for x in (-0.44, 0.14):
        for y in (-0.12, 0.15):
            g.rod([(x, y, 0.04), (x, y, 0.62)], 0.018, DEEP, n=5)
    g.b(-0.15, 0.155, 0.10, 0.56, 0.018, 0.46, "#BFE6EE", r=0.006, kind=GLASS)
    g.b(-0.44, 0.015, 0.10, 0.018, 0.25, 0.46, "#BFE6EE", r=0.006, kind=GLASS)
    with g.at(-0.15, 0.0, 0.61, rx=-0.10):
        g.b(0, 0, 0, 0.72, 0.42, 0.05, SEA, r=0.02)
    g.b(-0.15, 0.06, 0.20, 0.46, 0.14, 0.035, CORAL, r=0.012)
    for x in (-0.33, 0.03):
        g.b(x, 0.06, 0.04, 0.03, 0.11, 0.17, INK, r=0.006)
    g.rod([(0.36, -0.05, 0.04), (0.36, -0.05, 0.98)], 0.018, STEEL, n=6, kind=METAL)
    g.plate(rect(0.30, 0.30, 0.04, 0.36, 0.83), -0.095, -0.06, BLUE, bev=0.008)
    g.plate(rect(0.21, 0.145, 0.03, 0.36, 0.845), -0.108, -0.08, WHITE, bev=0.006, hidden=True)
    for i in range(3):
        g.plate(rect(0.048, 0.050, 0, 0.297 + 0.063 * i, 0.868), -0.116, -0.10, BLUE, bev=0.003, hidden=True)
    for x in (0.305, 0.415):
        g.disc(x, 0.765, -0.112, 0.026, WHITE, n=8)
    g.b(0.36, -0.07, 0.40, 0.17, 0.02, 0.20, WHITE, r=0.006)
    g.lines(0.30, 0.56, -0.090, (0.12, 0.10, 0.12, 0.08), INK, gap=0.04, h=0.014)


@thing("traffic-light")
def traffic_light(g):
    g.cyl(0, 0, 0, 0.17, 0.05, STONE, n=14)
    g.rod([(0, 0, 0.04), (0, 0, 0.34)], 0.036, STEEL, n=8, kind=METAL)
    g.b(0, 0, 0.32, 0.27, 0.22, 0.68, "#3E4468", r=0.05)
    for z, c in ((0.87, "#F0443C"), (0.66, SUNNY), (0.45, "#4FC26B")):
        with g.facing(0, -0.11, z):
            g.lathe([(0.088, 0), (0.092, 0.01), (0.070, 0.022), (0, 0.045)], ["#22264A", c, c], n=14, caps=False, kind=GLASS, glow=0.9)
            def hood(u, v, r=0.098):
                a = math.radians(10 + 160 * u)
                return (r * math.cos(a), r * math.sin(a), 0.005 + v * (0.055 + 0.05 * math.sin(a)))
            g.grid(hood, 7, 1, "#3E4468", flip=False)
            g.grid(lambda u, v: hood(u, v, 0.090), 7, 1, "#22264A", flip=True)
        g.bead(-0.03, -0.158, z + 0.03, 0.014, WHITE)


@thing("bridge")
def bridge(g):
    """Two stone arches over water."""
    g.deck(rect(1.0, 0.50, 0.10, k=4), 0, 0.06, SEA, bev=0.02, kind=GLASS)
    c = "#D3B48C"
    top = smooth([(-0.50, 0.24), (-0.25, 0.36), (0, 0.41), (0.25, 0.36), (0.50, 0.24)], 13)
    arch = lambda x0: [(x0 + 0.155 * math.cos(a), 0.03 + 0.235 * math.sin(a)) for a in np.linspace(0, PI, 8)]
    low = [(-0.50, 0.03)] + arch(-0.215)[::-1] + arch(0.215)[::-1] + [(0.50, 0.03)]
    g.plate(low + top[::-1], -0.15, 0.15, c, bev=0.014)
    for y in (-0.15, 0.15):
        g.rod([(x, y, z + 0.055) for x, z in top], 0.026, "#E8CFA6", n=5)
        for x, z in top[::2]:
            g.b(x, y, z - 0.01, 0.045, 0.045, 0.075, "#B8936A", r=0.008)
    for x0 in (-0.215, 0.215):
        for i in range(7):
            a = PI * (i + 0.5) / 7
            with g.at(x0 + 0.178 * math.cos(a), -0.153, 0.03 + 0.258 * math.sin(a), ry=PI / 2 - a):
                g.b(0, 0, -0.022, 0.075, 0.02, 0.044, "#B8936A" if i % 2 else "#E8CFA6", r=0.006)
    for x, y in ((-0.22, -0.20), (0.20, -0.21), (0.02, -0.22)):
        g.rod([(x - 0.07, y, 0.062), (x, y, 0.066), (x + 0.07, y, 0.062)], [0.002, 0.009, 0.002], "#BFEBE6", n=4)


@thing("fountain")
def fountain(g):
    c, w = "#C9C3D3", "#7CC9EA"
    g.lathe([(0.46, 0), (0.48, 0.02), (0.44, 0.06), (0.44, 0.13), (0.48, 0.15), (0.48, 0.19), (0.40, 0.19), (0.39, 0.15), (0, 0.15)], [c] * 7 + [w], n=20, caps=False)
    g.lathe([(0.10, 0.14), (0.06, 0.22), (0.055, 0.36), (0.09, 0.40)], c, n=11, caps=False)
    g.lathe([(0.07, 0.39), (0.22, 0.47), (0.245, 0.50), (0.21, 0.51), (0.19, 0.49), (0, 0.49)], [c, c, c, c, w], n=16, caps=False)
    g.lathe([(0.045, 0.48), (0.035, 0.62), (0.06, 0.65), (0, 0.67)], c, n=9, caps=False)
    g.rod([(0, 0, 0.65), (0, 0, 0.86)], [0.030, 0.018], w, n=6, kind=GLASS)
    for i in range(6):
        a = 2 * PI * i / 6 + 0.26
        ca, sa = math.cos(a), math.sin(a)
        g.rod(smooth([(0, 0, 0.84), (0.09 * ca, 0.09 * sa, 0.89), (0.16 * ca, 0.16 * sa, 0.74), (0.18 * ca, 0.18 * sa, 0.50)], 7), [0.018, 0.022, 0.022, 0.020, 0.018, 0.017, 0.016], w, n=5, kind=GLASS)
        g.rod(smooth([(0.23 * ca, 0.23 * sa, 0.50), (0.31 * ca, 0.31 * sa, 0.42), (0.34 * ca, 0.34 * sa, 0.16)], 5), [0.016, 0.020, 0.019, 0.018, 0.018], w, n=5, kind=GLASS)
        g.ball(0.34 * ca, 0.34 * sa, 0.165, (0.055, 0.055, 0.018), WHITE, n=7, rings=3, rough=0)
    g.ball(0, 0, 0.88, 0.034, WHITE, n=7, rings=5, rough=0)


@thing("park")
def park(g):
    """Grass with trees, a bench and a swing."""
    g.deck(rect(1.0, 0.76, 0.18, k=4), 0, 0.06, LEAF, bev=0.025, side="#8A6240")
    g.deck(smooth([(-0.18, -0.36), (0.02, -0.34), (0.14, -0.10), (0.06, 0.12), (-0.02, 0.12), (0.02, -0.08), (-0.18, -0.24)], 16), 0.055, 0.067, "#E8CF9C", bev=0.004, hidden=True)
    g.tree(-0.34, 0.18, 0.05, 0.66, "#7FA650", n=9)
    g.tree(0.40, 0.24, 0.05, 0.52, GREEN, n=8)
    with g.at(-0.26, -0.12, 0.055, rz=0.15):
        for z, y in ((0.10, -0.04), (0.10, 0.02), (0.17, 0.065), (0.225, 0.075)):
            g.b(0, y, z, 0.32, 0.045 if z < 0.15 else 0.02, 0.022 if z < 0.15 else 0.038, "#C98F4E", r=0.006, kind=WOOD)
        for x in (-0.13, 0.13):
            g.b(x, 0.0, 0, 0.025, 0.12, 0.10, INK, r=0.005)
            g.b(x, 0.075, 0.08, 0.025, 0.02, 0.19, INK, r=0.005)
    with g.at(0.20, 0.03, 0.05, rz=-0.1):
        for s in (-1, 1):
            for q in (-1, 1):
                g.rod([(s * 0.19, q * 0.12, 0), (s * 0.17, 0, 0.46)], 0.018, CORAL, n=5)
        g.rod([(-0.19, 0, 0.46), (0.19, 0, 0.46)], 0.018, CORAL, n=5)
        for x in (-0.055, 0.055):
            g.rod([(x, 0, 0.46), (x, -0.06, 0.13)], 0.006, WHITE, n=4)
        g.b(0, -0.06, 0.115, 0.15, 0.075, 0.02, SUNNY, r=0.006)
    for i, (x, y) in enumerate(((0.36, -0.25), (0.42, -0.17), (0.28, -0.29), (-0.42, -0.27), (-0.06, 0.29), (0.10, 0.31))):
        g.ball(x, y, 0.085, 0.032, (CORAL, SUNNY, WHITE, PLUM, CORAL, SUNNY)[i], n=6, rings=4, rough=0)


# Buildings ------------------------------------------------------------------------------------------------

def plinth(g, w=0.98, d=0.60, color=STONE):
    g.b(0, 0, 0, w, d, 0.045, color, r=0.018)


@thing("bank")
def bank(g):
    """A temple with a coin above."""
    plinth(g)
    g.b(0, 0.0, 0.04, 0.88, 0.52, 0.05, WHITE, r=0.012)
    g.walls(0.76, 0.36, 0.40, "#C9D3EA", z=0.085, y=0.05)
    for x in (-0.33, -0.165, 0.165, 0.33):
        g.column(x, -0.20, 0.085, 0.40, 0.045)
    g.gate(0, -0.13, 0.09, 0.17, 0.28, BLUE)
    g.b(0, 0.0, 0.48, 0.86, 0.50, 0.07, WHITE, r=0.015)
    g.plate([(-0.44, 0.545), (0.44, 0.545), (0, 0.76)], -0.24, 0.20, WHITE, bev=0.02)
    from things_food import coin_up
    coin_up(g, 0, -0.10, 0.52, 0.215, "#F2B632", lean=0)
    for x in (-0.30, 0.30):
        for i in range(3):
            g.cyl(x, -0.255, 0.545 + 0.03 * i, 0.055, 0.028, "#F2B632", n=9, bev=0.005, kind=METAL)


@thing("post-office")
def post_office(g):
    plinth(g)
    g.walls(0.70, 0.40, 0.42, "#FFD873", z=0.04, x=-0.10, y=0.05)
    g.b(-0.10, 0.05, 0.45, 0.78, 0.48, 0.05, BLUE, r=0.015)
    g.gate(-0.10, -0.155, 0.045, 0.15, 0.26, BLUE)
    for x in (-0.33, 0.13):
        g.pane(x, -0.155, 0.16, 0.14, 0.16)
    # The letter over the door, and the red pillar box.
    with g.lean(8, -0.10, -0.08, 0.49):
        g.plate(rect(0.56, 0.36, 0.015, 0, 0.19), -0.04, 0.03, WHITE, bev=0.012)
        g.rod([(-0.265, -0.045, 0.355), (0, -0.05, 0.165), (0.265, -0.045, 0.355)], 0.013, "#B9C4DA", n=4)
        g.disc(0, 0.17, -0.062, 0.055, CORAL, n=11, kind=GLAZE)
    with g.at(0.37, -0.14, 0.04):
        g.lathe([(0.105, 0), (0.105, 0.03), (0.09, 0.04), (0.09, 0.36), (0.11, 0.37), (0.11, 0.40), (0.07, 0.44), (0, 0.455)], "#C8302C", n=14, caps=False, kind=GLAZE)
        g.b(0, -0.088, 0.28, 0.10, 0.02, 0.022, INK, r=0.004)
        g.b(0, -0.088, 0.13, 0.10, 0.012, 0.10, WHITE, r=0.004)


@thing("supermarket")
def supermarket(g):
    plinth(g, 1.0, 0.62)
    g.walls(0.90, 0.38, 0.40, "#F3E7CE", z=0.04, y=0.08)
    g.b(0, 0.08, 0.43, 0.96, 0.44, 0.045, SEA, r=0.015)
    for x in (-0.28, 0.28):
        g.pane(x, -0.115, 0.10, 0.28, 0.20, GLASSY)
    g.gate(0, -0.115, 0.045, 0.16, 0.27, GLASSY)
    g.awning(0, -0.11, 0.43, 0.94, 0.15, 0.09, k=8)
    trolley(g, 0.0, 0.05, 0.475, 0.50)
    for x, c in ((-0.36, RED), (-0.27, "#F58A1F"), (0.30, LEAF)):
        g.b(x, -0.23, 0.045, 0.13, 0.10, 0.06, TIMBER, r=0.008)
        for q in (-0.03, 0.03):
            g.ball(x + q, -0.23, 0.115, 0.036, c, n=7, rings=4, rough=0)


def trolley(g, x, y, z, s):
    """A shopping trolley, full."""
    with g.at(x, y, z, s=s, rz=0.0):
        for q in (-1, 1):
            for w in (-0.28, 0.24):
                g.ball(w, q * 0.17, 0.06, 0.06, INK, n=8, rings=5, rough=0)
        g.b(-0.02, 0, 0.10, 0.60, 0.36, 0.035, STEEL, r=0.012, kind=METAL)
        g.rod([(0.26, 0, 0.12), (0.30, 0, 0.30)], 0.028, STEEL, n=6, kind=METAL)
        g.plate([(-0.42, 0.66), (0.36, 0.72), (0.26, 0.32), (-0.30, 0.32)], -0.22, 0.22, "#E3E7F0", bev=0.02, kind=METAL)
        for i in range(5):
            t = -0.30 + 0.14 * i
            g.rod([(t * 0.85, -0.228, 0.34), (t * 1.12, -0.228, 0.66)], 0.012, "#7C84A0", n=4)
        for h in (0.44, 0.55):
            g.rod([(-0.36, -0.228, h), (0.32, -0.228, h + 0.02)], 0.012, "#7C84A0", n=4)
        g.rod([(0.36, -0.22, 0.74), (0.52, -0.22, 0.86), (0.52, 0.22, 0.86), (0.36, 0.22, 0.74)], 0.030, CORAL, n=6)
        g.ball(-0.24, 0, 0.74, 0.13, LEAF, n=9, rings=6, rough=0.12)
        g.ball(0.0, -0.08, 0.76, 0.11, RED, n=9, rings=6, rough=0)
        g.b(0.18, 0.02, 0.66, 0.17, 0.16, 0.30, SUNNY, r=0.02)
        g.ball(-0.03, 0.10, 0.80, 0.11, "#F58A1F", n=8, rings=5, rough=0)
        g.rod([(-0.12, 0.05, 0.70), (-0.16, 0.05, 1.05)], 0.045, CRUST, n=7)


@thing("pharmacy")
def pharmacy(g):
    plinth(g, 0.86, 0.58)
    g.walls(0.72, 0.38, 0.44, WHITE, z=0.04, y=0.06)
    g.b(0, 0.06, 0.47, 0.80, 0.46, 0.045, "#2F9E5B", r=0.015)
    g.gate(0.16, -0.135, 0.045, 0.16, 0.28, "#2F9E5B")
    g.pane(-0.14, -0.135, 0.13, 0.28, 0.19)
    for i, c in enumerate((CORAL, SUNNY, SEA)):
        g.cyl(-0.22 + 0.08 * i, -0.165, 0.145, 0.024, 0.07 + 0.02 * (i % 2), c, n=7, bev=0.005)
    g.awning(0, -0.13, 0.46, 0.74, 0.13, 0.07, ("#2F9E5B", WHITE), k=6)
    g.rod([(0, 0.04, 0.50), (0, 0.04, 0.60)], 0.03, STEEL, n=6, kind=METAL)
    g.plate(cross(0.44, 0.17, 0, 0.77), -0.045, 0.11, "#35B569", bev=0.022, kind=GLAZE, glow=0.6)
    g.plate(cross(0.31, 0.075, 0, 0.77), -0.056, -0.02, "#D9F5E2", bev=0.006, hidden=True, glow=0.8)


@thing("hospital")
def hospital(g):
    """Under a great heart with its beat; an ambulance waits at the door."""
    plinth(g, 1.0, 0.60)
    c = "#EFF2F6"
    g.walls(0.92, 0.36, 0.38, c, z=0.04, y=0.08)
    g.walls(0.42, 0.42, 0.58, c, z=0.04, y=0.06)
    for x, w, z in ((0, 0.46, 0.615), (-0.34, 0.27, 0.415), (0.34, 0.27, 0.415)):
        g.b(x, 0.07, z, w, 0.44 if x == 0 else 0.40, 0.035, SEA, r=0.012)
    for x in (-0.33, 0.33):
        for z in (0.12, 0.27):
            g.pane(x, -0.105, z, 0.17, 0.09, sill=False)
    g.pane(0, -0.155, 0.36, 0.30, 0.16, sill=False)
    g.gate(0, -0.155, 0.045, 0.20, 0.20, GLASSY)
    g.b(0, -0.21, 0.25, 0.30, 0.14, 0.03, CORAL, r=0.01)
    g.rod([(0, 0.05, 0.62), (0, 0.05, 0.78)], 0.03, STEEL, n=6, kind=METAL)
    g.plate(heart(0.42, 0, 0.86, 22), -0.03, 0.09, CORAL, bev=0.03, glow=0.4, kind=GLAZE)
    g.pulse(0, 0.87, -0.034, 0.34, r=0.016)
    with g.at(0.31, -0.22, 0.045):
        g.b(0, 0, 0.025, 0.20, 0.085, 0.09, WHITE, r=0.015)
        g.b(0, 0, 0.05, 0.203, 0.088, 0.02, SEA, r=0.004)
        for q in (-0.06, 0.06):
            g.ball(q, -0.04, 0.025, (0.026, 0.012, 0.026), INK, n=7, rings=4, rough=0)
        g.bead(-0.04, 0, 0.125, 0.016, "#3E8FE0")


@thing("church")
def church(g):
    plinth(g, 0.80, 0.66, LEAF)
    with g.at(0.10, 0.06, 0.04):
        g.walls(0.42, 0.46, 0.32, WHITE)
        g.gable(0.42, 0.46, 0.32, 0.25, TERRA, WHITE, out=0.04, thick=0.045)
        with g.facing(0.02, -0.235, 0.40):
            g.lathe([(0.062, 0), (0.066, 0.01), (0.048, 0.02), (0, 0.015)], ["#C9A878", "#C9A878", "#6FA8E0"], n=12, caps=False, glow=0.6)
        for x in (0.11,):
            g.gate(x, -0.235, 0.12, 0.07, 0.14, "#6FA8E0", arch=True)
    with g.at(-0.22, -0.03, 0.04):
        g.walls(0.21, 0.21, 0.56, WHITE)
        g.b(0, 0, 0.55, 0.25, 0.25, 0.035, "#C9A878", r=0.01)
        with g.at(0, 0, 0.58, rz=PI / 4):
            g.lathe([(0.165, 0), (0.05, 0.19), (0, 0.27)], TERRA, n=4)
        g.b(0, 0, 0.82, 0.026, 0.026, 0.17, GOLD, r=0.006, kind=METAL)
        g.b(0, 0, 0.90, 0.11, 0.026, 0.026, GOLD, r=0.006, kind=METAL)
        g.gate(0, -0.105, 0, 0.12, 0.22, TIMBER, arch=True)
        g.gate(0, -0.105, 0.36, 0.10, 0.15, INK, arch=True)
        with g.at(0, -0.115, 0.375):
            g.lathe([(0.042, 0), (0.034, 0.02), (0.022, 0.07), (0, 0.08)], GOLD, n=8, kind=METAL)
    g.fir(0.36, -0.20, 0.04, 0.22)


@thing("museum")
def museum(g):
    """A temple with a great jar in front."""
    plinth(g, 1.0, 0.66)
    c = "#EBD9B4"
    g.b(0, 0.05, 0.04, 0.90, 0.50, 0.05, c, r=0.012)
    g.b(0, 0.05, 0.085, 0.82, 0.44, 0.04, c, r=0.012)
    g.walls(0.70, 0.30, 0.36, PLUM, z=0.12, y=0.10)
    for x in (-0.33, -0.20, 0.20, 0.33):
        g.column(x, -0.10, 0.12, 0.36, 0.040, c)
    g.b(0, 0.06, 0.475, 0.80, 0.42, 0.055, c, r=0.012)
    g.plate([(-0.43, 0.525), (0.43, 0.525), (0, 0.74)], -0.16, 0.26, c, bev=0.018)
    g.plate([(-0.27, 0.555), (0.27, 0.555), (0, 0.69)], -0.170, -0.14, PLUM, bev=0.006, hidden=True)
    g.disc(0, 0.61, -0.182, 0.042, GOLD, n=11, kind=METAL)
    with g.at(0, -0.20, 0.045):
        g.b(0, 0, 0, 0.20, 0.17, 0.09, STONE, r=0.012)
        with g.at(0, 0, 0.09):
            g.lathe([(0.05, 0), (0.055, 0.015), (0.115, 0.13), (0.115, 0.13), (0.118, 0.19), (0.118, 0.19), (0.085, 0.25), (0.045, 0.29), (0.045, 0.32), (0.065, 0.345), (0, 0.33)], [TERRA, TERRA, TERRA, INK, INK, TERRA, TERRA, TERRA, TERRA, INK], n=14, caps=False, kind=GLAZE)
            for s in (-1, 1):
                g.rod(smooth([(s * 0.05, 0, 0.31), (s * 0.13, 0, 0.29), (s * 0.108, 0, 0.20)], 5), 0.014, INK, n=5)


@thing("library")
def library(g):
    """Its roof is an open book, its walls are shelves."""
    plinth(g, 0.94, 0.58)
    g.walls(0.80, 0.38, 0.42, "#B5654A", z=0.04, y=0.05)
    cols = (CORAL, SUNNY, SEA, BLUE, WHITE, PLUM, LEAF)
    for s in (-1, 1):
        g.b(s * 0.265, -0.145, 0.08, 0.25, 0.02, 0.34, "#6B3A26", r=0.006)
        for z in (0.09, 0.255):
            for i in range(6):
                h = 0.11 + 0.025 * ((i * 7 + int(z * 100)) % 3)
                g.b(s * 0.265 - 0.095 + 0.038 * i, -0.165, z, 0.033, 0.035, h, cols[(i + int(z * 30)) % 7], r=0.005)
    g.gate(0, -0.145, 0.045, 0.17, 0.30, SEA, arch=True)
    g.b(0, 0.05, 0.45, 0.88, 0.46, 0.04, TIMBER, r=0.012)
    with g.at(0, 0.03, 0.51, rx=0.42):
        for s in (-1, 1):
            def page(u, v, s=s, lift=0.0):
                return (s * u * 0.46, -0.24 + 0.48 * v, 0.055 + 0.085 * math.sin(PI * min(u * 0.75 + 0.12, 1)) - 0.03 * u - lift)
            g.grid(lambda u, v: page(u, v), 6, 1, WHITE, flip=s < 0)
            g.grid(lambda u, v: (page(u, 0)[0], -0.24, page(u, 0)[2] * v + (1 - v) * (0.0)), 6, 1, "#E3D3B0", flip=s < 0)
            g.b(s * 0.235, 0, -0.03, 0.49, 0.52, 0.03, BLUE, r=0.01)
            for i in range(5):
                y = 0.15 - 0.075 * i
                w = (0.30, 0.26, 0.30, 0.20, 0.28)[i]
                p = [page(0.18 + q * w / 0.46, (y + 0.24) / 0.48) for q in (0, 0.5, 1)]
                g.rod([(a, b, c + 0.004) for a, b, c in p], 0.010, "#7C8AB0", n=4)
        g.rod([(0, -0.25, 0.075), (0, -0.30, 0.06), (0.01, -0.31, -0.06)], 0.018, CORAL, n=4)


@thing("town-hall")
def town_hall(g):
    plinth(g, 0.98, 0.58)
    c = "#F6D9A0"
    g.walls(0.86, 0.38, 0.36, c, z=0.04, y=0.05)
    g.long_roof(0.86, 0.38, 0.40, 0.15, SEA, c, out=0.04, thick=0.04, y=0.05)
    g.walls(0.26, 0.28, 0.66, c, z=0.04, y=-0.02)
    g.b(0, -0.02, 0.69, 0.31, 0.33, 0.035, WHITE, r=0.01)
    with g.at(0, -0.02, 0.72, rz=PI / 4):
        g.lathe([(0.19, 0), (0.06, 0.12), (0, 0.16)], SEA, n=4)
    g.flag(0, -0.02, 0.85, 0.22, CORAL)
    from things_home import clock_face
    with g.at(0, -0.165, 0.575):
        clock_face(g, 0.10, 0.018, ((60, 0.48), (-60, 0.66)), rim=TIMBER)
    for i in range(3):
        g.gate((-1 + i) * 0.0 if i == 1 else (-0.29, 0, 0.29)[i], -0.165 if i == 1 else -0.145, 0.045, 0.13, 0.20, BLUE if i == 1 else "#8A5F3C", arch=True)
    for x in (-0.36, -0.22, 0.22, 0.36):
        g.pane(x, -0.145, 0.285, 0.07, 0.085, sill=False)
    g.b(0, -0.20, 0.36, 0.22, 0.09, 0.025, WHITE, r=0.006)
    for i in range(5):
        g.b(-0.09 + 0.045 * i, -0.238, 0.38, 0.012, 0.012, 0.06, WHITE, r=0.003)
    g.b(0, -0.238, 0.435, 0.22, 0.018, 0.015, WHITE, r=0.004)


@thing("cinema")
def cinema(g):
    """A dark house with a lit canopy and a film camera on the roof."""
    plinth(g, 0.94, 0.62)
    g.walls(0.82, 0.38, 0.46, PLUM, z=0.04, y=0.08)
    g.b(0, -0.02, 0.33, 0.90, 0.32, 0.11, "#FFF3D0", r=0.02, glow=0.8)
    for x in np.linspace(-0.42, 0.42, 9):
        for z in (0.335, 0.435):
            g.bead(x, -0.182, z, 0.015, CORAL)
    g.lines(-0.33, 0.405, -0.192, (0.30,), INK, h=0.024)
    g.lines(0.05, 0.405, -0.192, (0.26,), INK, h=0.024)
    g.lines(-0.20, 0.370, -0.192, (0.38,), INK, h=0.018)
    for x in (-0.09, 0.09):
        g.gate(x, -0.115, 0.045, 0.15, 0.25, SUNNY)
    for s in (-1, 1):
        g.b(s * 0.31, -0.115, 0.09, 0.17, 0.02, 0.22, WHITE, r=0.006)
        g.b(s * 0.31, -0.127, 0.105, 0.14, 0.012, 0.19, (SEA, CORAL)[s > 0], r=0.004)
        g.disc(s * 0.31, 0.22, -0.142, 0.04, SUNNY, n=9)
    g.b(0, 0.08, 0.49, 0.88, 0.44, 0.035, NAVY, r=0.012)
    with g.at(0.03, 0.05, 0.52):
        g.b(0, 0, 0.04, 0.30, 0.16, 0.17, "#4A5078", r=0.02)
        g.plate([(-0.15, 0.095), (-0.15, 0.155), (-0.27, 0.20), (-0.27, 0.05)], -0.06, 0.06, STEEL, bev=0.012, kind=METAL)
        for x, r in ((-0.07, 0.10), (0.115, 0.085)):
            with g.facing(x, 0, 0.21 + r * 0.92):
                g.lathe([(r * 0.92, -0.045), (r, -0.03), (r, 0.03), (r * 0.92, 0.045), (0, 0.045)], "#4A5078", n=14, kind=METAL)
                g.lathe([(0, 0.044), (r * 0.18, 0.055), (0, 0.06)], SUNNY, n=7, caps=False)
                for i in range(5):
                    a = 2 * PI * i / 5
                    with g.at(r * 0.58 * math.cos(a), r * 0.58 * math.sin(a), 0.046):
                        g.lathe([(r * 0.20, 0), (0, 0.004)], WHITE, n=7, caps=False)


@thing("school")
def school(g):
    plinth(g, 1.0, 0.62, LEAF)
    c = "#E58A6C"
    g.walls(0.90, 0.34, 0.32, c, z=0.04, y=0.09)
    g.long_roof(0.90, 0.34, 0.36, 0.14, BLUE, c, out=0.035, thick=0.04, y=0.09)
    with g.at(0, 0.03, 0.04):
        g.walls(0.32, 0.36, 0.40, c)
        g.gable(0.32, 0.36, 0.40, 0.16, BLUE, c, out=0.04, thick=0.045)
        g.gate(0, -0.18, 0, 0.17, 0.22, SUNNY)
    with g.at(0, 0.06, 0.60):
        for x in (-0.07, 0.07):
            g.b(x, 0, 0, 0.03, 0.12, 0.17, WHITE, r=0.006)
        g.gable(0.17, 0.13, 0.165, 0.09, BLUE, None, out=0.03, thick=0.03)
        g.lathe([(0.055, 0.03), (0.048, 0.05), (0.028, 0.11), (0, 0.125)], GOLD, n=10, kind=METAL)
        g.ball(0, 0, 0.025, 0.016, GOLD, n=6, rings=4, rough=0)
    from things_home import clock_face
    with g.at(0, -0.165, 0.425):
        clock_face(g, 0.075, 0.016, ((-60, 0.5), (0, 0.66)), rim=WHITE)
    for x in (-0.36, -0.24, 0.24, 0.36):
        g.pane(x, -0.085, 0.14, 0.085, 0.13)
    # Children on their way in.
    figure(g, -0.20, -0.22, 0.26, "#C08460", "#3A2A28", SUNNY, BLUE)
    figure(g, 0.17, -0.23, 0.25, "#DDA582", "#8A4A2A", CORAL, SEA, dress=CORAL)
    for x, c2 in ((-0.20, SEA), (0.17, BLUE)):
        g.b(x, -0.165, 0.115, 0.055, 0.035, 0.075, c2, r=0.012)


@thing("factory")
def factory(g):
    plinth(g, 1.0, 0.56)
    c = "#8FA2C4"
    g.walls(0.92, 0.36, 0.26, c, z=0.04, y=0.04)
    for i in range(3):
        x = -0.153 + 0.306 * i
        g.plate([(x - 0.305, 0.29), (x, 0.29), (x, 0.50)], -0.14, 0.22, c, bev=0.012)
        g.add([(x - 0.300, -0.13, 0.302), (x - 0.300, 0.21, 0.302), (x - 0.01, 0.21, 0.508), (x - 0.01, -0.13, 0.508)], [[0, 1, 2, 3]], BLUE, face=(-0.5, 0, 1))
    for x, h in ((-0.36, 0.52), (-0.17, 0.44)):
        with g.at(x, 0.13, 0.28):
            g.lathe([(0.07, 0), (0.055, h - 0.10), (0.055, h - 0.10), (0.054, h - 0.05), (0.054, h - 0.05), (0.062, h), (0.045, h), (0, h - 0.04)], [TERRA, WHITE, WHITE, TERRA, TERRA, TERRA, INK], n=11, caps=False)
        for dx, dz, r in ((0.02, 0.06, 0.055), (0.09, 0.12, 0.07), (0.19, 0.16, 0.085)):
            g.ball(x + dx, 0.13, 0.28 + h + dz, (r, r * 0.8, r * 0.8), "#DDE0EA", n=8, rings=5, rough=0.08)
    for i in range(4):
        g.pane(-0.36 + 0.13 * i, -0.145, 0.13, 0.10, 0.10, "#FFE08A", sill=False)
    g.b(0.29, -0.145, 0.045, 0.22, 0.02, 0.20, INK, r=0.006)
    for i in range(4):
        g.b(0.29, -0.158, 0.06 + 0.045 * i, 0.20, 0.012, 0.03, STEEL, r=0.004, kind=METAL)
    with g.facing(0.02, -0.215, 0.13):
        k = 8
        pts = []
        for i in range(k * 4):
            r = 0.105 if i % 4 in (1, 2) else 0.078
            a = 2 * PI * i / (k * 4)
            pts.append((r * math.cos(a), r * math.sin(a)))
        g.deck(pts, -0.02, 0.022, SUNNY, bev=0.006, kind=METAL)
        g.lathe([(0.035, 0.02), (0.030, 0.03), (0, 0.03)], INK, n=9, caps=False)
    g.b(0.02, -0.215, 0.04, 0.05, 0.04, 0.02, INK, r=0.004)


@thing("hotel")
def hotel(g):
    """Tall, with many windows, and a bed on the roof."""
    plinth(g, 0.74, 0.54)
    c = "#F2B69A"
    g.walls(0.56, 0.36, 0.60, c, z=0.04, y=0.04)
    g.b(0, 0.04, 0.63, 0.64, 0.44, 0.045, WHITE, r=0.012)
    for z in (0.30, 0.46):
        for x in (-0.18, 0.0, 0.18):
            g.pane(x, -0.145, z, 0.105, 0.105, "#FFE08A", sill=False)
            g.b(x, -0.165, z - 0.018, 0.13, 0.05, 0.03, SEA, r=0.006)
    g.gate(0, -0.145, 0.045, 0.17, 0.17, GLASSY)
    g.awning(0, -0.14, 0.27, 0.30, 0.15, 0.05, (CORAL, WHITE), k=4)
    for x in (-0.21, 0.21):
        g.cyl(x, -0.20, 0.045, 0.045, 0.06, TERRA, n=8, bev=0.006)
        g.ball(x, -0.20, 0.14, 0.055, GREEN, n=8, rings=5, rough=0.12)
    with g.at(0, 0.02, 0.675):
        for x, h in ((-0.27, 0.23), (0.27, 0.15)):
            g.b(x, 0, 0, 0.035, 0.24, h, TIMBER, r=0.012, kind=WOOD)
        g.b(0, 0, 0.045, 0.52, 0.22, 0.065, WHITE, r=0.02)
        g.b(-0.19, 0, 0.10, 0.12, 0.19, 0.055, "#FFFFFF", r=0.025)
        g.b(0.065, 0, 0.055, 0.37, 0.25, 0.085, BLUE, r=0.03)
        for x in (-0.03, 0.06, 0.15):
            g.plate(star(0.026, 0.012, 5, x, 0.09), -0.135, -0.11, SUNNY, bev=0.004, hidden=True)


@thing("lighthouse")
def lighthouse(g):
    with g.at(0, 0, 0):
        g.blob((0.36, 0.30, 0.13), "#9A95AA", rings=4, n=12, rough=0.18, flat=0.0, relief="rock")
    for i in range(5):
        a = PI + PI * (i + 0.5) / 5
        g.ball(0.35 * math.cos(a), 0.29 * math.sin(a), 0.03, (0.08, 0.05, 0.03), "#D6F1FA", n=7, rings=3, rough=0.1)
    red = "#D6452F"
    z0, z1 = 0.10, 0.70
    r = lambda t: 0.175 - 0.07 * t
    prof, cols = [], []
    for i in range(5):
        prof.append((r(i / 5), z0 + (z1 - z0) * i / 5))
        cols.append((WHITE, red)[i % 2])
    prof.append((r(1), z1))
    g.lathe(prof, cols, n=16, caps=False)
    g.lathe([(0.10, z1), (0.145, z1 + 0.015), (0.145, z1 + 0.04), (0.08, z1 + 0.045)], WHITE, n=14, caps=False)
    for i in range(8):
        a = 2 * PI * i / 8
        g.rod([(0.135 * math.cos(a), 0.135 * math.sin(a), z1 + 0.04), (0.135 * math.cos(a), 0.135 * math.sin(a), z1 + 0.10)], 0.006, INK, n=4, caps=False)
    g.rod([(0.135 * math.cos(2 * PI * i / 12), 0.135 * math.sin(2 * PI * i / 12), z1 + 0.10) for i in range(12)], 0.007, INK, n=4, closed=True)
    g.lathe([(0.078, z1 + 0.04), (0.078, z1 + 0.16)], "#FFE58A", n=12, caps=False, kind=GLASS, glow=1.0)
    g.lathe([(0.105, z1 + 0.155), (0.10, z1 + 0.175), (0.05, z1 + 0.24), (0, z1 + 0.265)], red, n=14, caps=False, kind=GLAZE)
    g.ball(0, 0, z1 + 0.275, 0.018, GOLD, n=6, rings=4, rough=0)
    for s in (-1, 1):
        g.add([(s * 0.07, -0.02, z1 + 0.10), (s * 0.34, -0.02, z1 + 0.19), (s * 0.34, -0.02, z1 + 0.01)], [[0, 1, 2], [2, 1, 0]], "#FFE9A0", glow=1.0)
    g.gate(0, -0.165, 0.11, 0.085, 0.14, SEA, arch=True)
    for z, x in ((0.38, 0.0), (0.56, 0.0)):
        g.plate(rect(0.045, 0.06, 0.01, x, z), -(r((z - z0) / (z1 - z0)) + 0.012), -0.08, INK, bev=0.005, hidden=True)


@thing("net")
def net(g):
    """A landing net with a fish in it."""
    n = 16
    with g.at(0, 0, 0.60, rx=-0.5):
        rim = [(0.30 * math.cos(2 * PI * i / n), 0.30 * math.sin(2 * PI * i / n), 0) for i in range(n)]
        g.rod(rim, 0.024, TIMBER, n=6, closed=True, kind=WOOD)
        g.rod([(0.29, 0.02, 0.0), (0.62, 0.06, 0.17)], [0.026, 0.030], TIMBER, n=6, kind=WOOD)
    def pt(a, t):
        r = 0.30 * math.cos(t * 1.25) ** 0.8
        x, y = r * math.cos(a), r * math.sin(a)
        top = 0.60 + math.sin(-0.5) * y
        return (x, y * math.cos(0.5) - 0.0, top * (1 - t) + 0.02 * t + 0.0)
    for i in range(n):
        a = 2 * PI * i / n
        g.rod([pt(a + 0.25 * t * 2, t) for t in np.linspace(0, 1, 5)], 0.008, SEA, n=3, caps=False)
        g.rod([pt(a - 0.25 * t * 2, t) for t in np.linspace(0, 1, 5)], 0.008, SEA, n=3, caps=False)
    g.ball(0, 0, 0.03, (0.11, 0.10, 0.03), SEA, n=8, rings=4, rough=0)
    from things_food import fish_body
    with g.at(-0.01, -0.02, 0.24, ry=0.35):
        fish_body(g, 0.30, 0.085, 0.055, CORAL, "#FFD9A8", "#D9492F", n=9)
        g.flat_eye(-0.105, -0.032, 0.02, 0.018, rz=-0.3)


@thing("firework")
def firework(g):
    """Bursts on wires over a rocket box."""
    g.b(0, 0, 0, 0.40, 0.26, 0.13, NAVY, r=0.02)
    g.plate(star(0.05, 0.022, 5, 0, 0.065), -0.140, -0.12, SUNNY, bev=0.006, hidden=True)
    for x, z, r, k, cols, t in ((-0.02, 0.68, 0.30, 12, (CORAL, SUNNY), 0.0), (-0.32, 0.42, 0.15, 9, (SEA, "#8FE0D8"), 0.3), (0.31, 0.44, 0.16, 9, ("#B96FD0", PINK), 0.1)):
        g.rod(smooth([(x * 0.35, 0, 0.12), (x * 0.8, 0, z * 0.55), (x, 0, z)], 6), 0.007, STEEL, n=4)
        for i in range(k):
            a = 2 * PI * i / k + t
            c = cols[i % 2]
            q = r * (1.0 if i % 2 == 0 else 0.72)
            p = lambda f, d=0.0: (x + q * f * math.cos(a), -0.02 - 0.05 * f, z + q * f * math.sin(a) - d)
            g.rod([p(0.28), p(0.65), p(0.95, r * 0.05)], [r * 0.028, r * 0.055, r * 0.03], c, n=5, glow=1.0)
            g.ball(*p(1.05, r * 0.07), r * 0.085, c, n=6, rings=4, rough=0, glow=1.0)
        g.ball(x, -0.02, z, r * 0.17, WHITE, n=8, rings=5, rough=0, glow=1.0)
    for x, c in ((-0.12, CORAL), (0.0, SEA), (0.12, SUNNY)):
        g.cyl(x, 0, 0.12, 0.032, 0.11, c, n=8, bev=0.005)
        g.cone(x, 0, 0.225, 0.040, 0.06, WHITE, n=8)


@thing("stage")
def stage(g):
    """Curtains, boards, footlights and a microphone."""
    g.b(0, 0, 0, 1.0, 0.56, 0.14, "#B9793F", r=0.02, kind=WOOD)
    g.b(0, 0.02, 0.135, 0.97, 0.50, 0.02, "#E3B677", r=0.006, kind=WOOD)
    g.b(0, 0.25, 0.14, 0.96, 0.03, 0.62, PLUM, r=0.01)
    for s in (-1, 1):
        def cloth(u, v, s=s):
            w = 0.10 + 0.17 * (1 - math.sin(PI * min(max(1 - v, 0) * 0.62, 1)) ** 1.0 * 0.62)
            x = 0.48 - w * u
            return (s * x, 0.0 + 0.025 * math.cos(u * 20) - 0.02, 0.15 + 0.60 * v)
        g.grid(cloth, 12, 6, "#D6452F", flip=s > 0)
        g.rod([(s * 0.47, -0.045, 0.40), (s * 0.35, -0.055, 0.385)], 0.018, SUNNY, n=5)
        g.b(s * 0.485, 0.02, 0.14, 0.035, 0.10, 0.64, SUNNY, r=0.01)
    k = 6
    for i in range(k):
        x0, x1 = -0.49 + 0.98 * i / k, -0.49 + 0.98 * (i + 1) / k
        g.plate([(x0, 0.80), (x0, 0.70)] + [(x0 + (x1 - x0) * t, 0.70 - 0.075 * math.sin(PI * t)) for t in (0.25, 0.5, 0.75)] + [(x1, 0.70), (x1, 0.80)], -0.09, -0.05, ("#D6452F", "#C23A28")[i % 2], bev=0.008)
    g.b(0, -0.05, 0.785, 1.02, 0.10, 0.045, SUNNY, r=0.012)
    for i in range(5):
        g.ball(-0.36 + 0.18 * i, -0.265, 0.16, (0.036, 0.024, 0.030), "#FFF1B0", n=8, rings=4, rough=0, glow=1.0)
    g.cyl(0, -0.06, 0.152, 0.065, 0.018, INK, n=10, bev=0.004)
    g.rod([(0, -0.06, 0.16), (0, -0.06, 0.44)], 0.010, STEEL, n=5, kind=METAL)
    with g.at(0, -0.065, 0.45, rx=0.55):
        g.rod([(0, 0, 0), (0, 0, 0.08)], [0.016, 0.022], INK, n=7)
        g.ball(0, 0, 0.10, 0.036, STEEL, n=9, rings=6, rough=0, kind=METAL)
    g.deck(circle(0.17, 14, 0, -0.06, ry=0.11), 0.150, 0.159, "#FFF0B8", bev=0.003, hidden=True)


@thing("parcel")
def parcel(g):
    """Brown paper, string, a label and stamps."""
    c = "#D2A066"
    with g.at(rz=0.40):
        g.b(0, 0, 0, 0.72, 0.52, 0.42, c, r=0.03)
        for w, d in ((0.028, 0.555), (0.755, 0.028)):
            g.b(0.10 if w < 0.1 else 0, 0 if w < 0.1 else 0.04, -0.0, w, d, 0.437, WHITE, r=0.012)
        with g.at(0.10, 0.04, 0.445):
            for a in (0.4, 0.4 + PI):
                with g.at(rz=a):
                    g.rod(smooth([(0, 0, 0), (0.08, 0.035, 0.045), (0.16, 0.0, 0.03), (0.08, -0.035, 0.0), (0, 0, 0)], 9), 0.012, WHITE, n=5)
                    g.rod(smooth([(0, 0, 0), (0.04, 0.10, 0.015), (0.10, 0.15, -0.005)], 4), 0.011, WHITE, n=4)
        g.b(-0.13, -0.262, 0.13, 0.30, 0.012, 0.19, WHITE, r=0.006)
        g.lines(-0.25, 0.275, -0.276, (0.22, 0.17, 0.20), INK, gap=0.05, h=0.018)
        for i, k in enumerate((CORAL, SEA)):
            g.b(0.23 + 0.085 * i, -0.262, 0.26, 0.070, 0.012, 0.085, WHITE, r=0.004)
            g.b(0.23 + 0.085 * i, -0.270, 0.27, 0.052, 0.012, 0.065, k, r=0.003)
