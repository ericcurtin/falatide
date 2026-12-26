# SPDX-License-Identifier: Apache-2.0
"""What people wear and carry. Clothes stand by themselves, stuffed like felt toys."""
from things_kit import *  # noqa: F403


def both(half):
    """A whole outline from its right half, given from the bottom up."""
    return half + [(-x, z) for x, z in half[::-1] if abs(x) > 1e-6]


def felt(g, pts, color, thick=0.20, bev=0.055, y=0.0, **kw):
    """Stuffed cloth: soft on both sides."""
    p = np.array(pts)
    g.plate(pts, y - thick / 2, y, color, bev=bev, hidden=True, **kw)
    with g.at(0, 2 * y, 0, rz=PI):
        g.plate([(-x, z) for x, z in p], y - thick / 2, y, color, bev=bev, hidden=True, **kw)


def hanger(g, z, w=0.30):
    """The hook that sticks out at the neck."""
    g.rod([(-w, 0, z - 0.13), (0, 0, z), (w, 0, z - 0.13)], 0.022, TIMBER, n=5)
    g.rod([(0, 0, z)] + [(0.045 * math.sin(a), 0, z + 0.10 - 0.045 * math.cos(a)) for a in np.linspace(0.3, 4.2, 7)], 0.014, STEEL, n=5, kind=METAL)


@thing("shirt")
def shirt(g):
    c, d = "#8FB0E6", "#6B8FD0"
    felt(g, both([(0.28, 0.02), (0.27, 0.50), (0.40, 0.18), (0.54, 0.24), (0.40, 0.72), (0.22, 0.86), (0.10, 0.88)]), c)
    for s in (-1, 1):
        with g.at(s * 0.47, 0, 0.20, ry=-s * 0.40):
            g.b(0, 0, -0.03, 0.17, 0.215, 0.09, WHITE, r=0.03)
        g.plate([(0, 0.70), (s * 0.05, 0.70), (s * 0.19, 0.80), (s * 0.12, 0.93), (s * 0.02, 0.86)], -0.145, -0.05, WHITE, bev=0.015)
    g.plate(rect(0.075, 0.68, 0, 0, 0.37), -0.120, -0.08, d, bev=0.008, hidden=True)
    for z in (0.12, 0.27, 0.42, 0.57):
        g.disc(0, z, -0.137, 0.022, WHITE, n=8, kind=GLAZE)
    g.plate([(0.09, 0.42), (0.155, 0.38), (0.22, 0.42), (0.22, 0.56), (0.09, 0.56)], -0.122, -0.08, d, bev=0.008, hidden=True)
    g.b(0, 0.02, 0.84, 0.24, 0.12, 0.07, WHITE, r=0.03)


@thing("t-shirt")
def t_shirt(g):
    felt(g, both([(0.29, 0.02), (0.28, 0.46), (0.36, 0.40), (0.53, 0.52), (0.40, 0.74), (0.24, 0.84), (0.13, 0.86), (0.07, 0.79), (0.0, 0.765)]), SUNNY)
    g.rod(smooth([(-0.135, -0.075, 0.85), (-0.07, -0.10, 0.775), (0, -0.108, 0.755), (0.07, -0.10, 0.775), (0.135, -0.075, 0.85)], 9), 0.022, CORAL, n=5)
    g.plate(fish_mark(0.34, 0, 0.42), -0.128, -0.08, SEA, bev=0.012, hidden=True)
    g.disc(-0.115, 0.44, -0.136, 0.018, WHITE, n=7)
    for s in (-1, 1):
        with g.at(s * 0.44, 0, 0.47, ry=-s * 0.62):
            g.b(0, 0, -0.02, 0.22, 0.17, 0.045, CORAL, r=0.02)


@thing("trousers")
def trousers(g):
    felt(g, [(-0.30, 0.0), (-0.07, 0.0), (0.0, 0.50), (0.07, 0.0), (0.30, 0.0), (0.27, 0.60), (0.24, 0.92), (-0.24, 0.92), (-0.27, 0.60)], BLUE, thick=0.22)
    g.b(0, 0, 0.86, 0.50, 0.245, 0.09, "#8A5230", r=0.02)
    g.b(0, -0.125, 0.865, 0.09, 0.02, 0.08, SUNNY, r=0.01, kind=METAL)
    for s in (-1, 1):
        g.b(s * 0.185, 0, 0.0, 0.245, 0.25, 0.09, "#6E93D6", r=0.025)
        g.rod(smooth([(s * 0.12, -0.112, 0.85), (s * 0.15, -0.115, 0.75), (s * 0.255, -0.085, 0.70)], 5), 0.010, "#9DB7E8", n=4)
    g.rod([(0, -0.112, 0.84), (0.0, -0.112, 0.60)], 0.010, "#9DB7E8", n=4)


def flare(g, z0, z1, r0, r1, color, k=9, wave=0.10, n=36, flat=0.8, rows=5, power=1.0, **kw):
    """Cloth that falls in folds from r1 above to r0 below."""
    def fn(u, v):
        a = 2 * PI * u
        w = wave * (1 - v) ** 1.2
        r = r1 + (r0 - r1) * (1 - v) ** power
        r *= 1 + w * math.cos(k * a)
        return (r * math.cos(a), r * math.sin(a) * flat, z0 + (z1 - z0) * v)
    g.grid(fn, n, rows, color, **kw)


@thing("skirt")
def skirt(g):
    flare(g, 0.0, 0.62, 0.50, 0.25, PLUM, k=10, wave=0.09, n=40)
    flare(g, 0.0, 0.62, 0.46, 0.22, "#4E2447", k=10, wave=0.09, n=40, rows=2, flip=True)
    flare(g, 0.055, 0.12, 0.492, 0.468, "#E9A8C4", k=10, wave=0.085, n=40, rows=1)
    g.lathe([(0.255, 0.60), (0.27, 0.62), (0.262, 0.72), (0.23, 0.73), (0, 0.70)], [SUNNY, SUNNY, SUNNY, "#4E2447"], n=18, caps=False)
    with g.at(0.10, -0.22, 0.66, rx=0.0):
        g.disc(0, 0, -0.03, 0.04, CORAL, n=9, kind=GLAZE)


@thing("dress")
def dress(g):
    flare(g, 0.0, 0.50, 0.40, 0.15, CORAL, k=8, wave=0.10, n=36, flat=0.75)
    flare(g, 0.0, 0.45, 0.36, 0.13, "#9C3322", k=8, wave=0.10, n=36, flat=0.75, rows=2, flip=True)
    for i in range(11):
        a, v = 2 * PI * i / 11 + 0.3, (0.18, 0.45, 0.30)[i % 3]
        r = 0.15 + 0.25 * (1 - v)
        g.ball(r * math.cos(a) * 1.02, r * math.sin(a) * 0.765, 0.50 * v, 0.030, WHITE, n=6, rings=3, rough=0)
    felt(g, both([(0.15, 0.46), (0.19, 0.70), (0.16, 0.84), (0.10, 0.96), (0.055, 0.96), (0.07, 0.82), (0.0, 0.76)]), CORAL, thick=0.17, bev=0.045)
    g.lathe([(0.15, 0.46), (0.165, 0.48), (0.165, 0.54), (0.15, 0.56)], SUNNY, n=16, caps=False)
    with g.at(-0.03, -0.165, 0.51):
        for s in (-1, 1):
            g.ball(s * 0.055, 0, 0.01, (0.055, 0.02, 0.035), SUNNY, n=7, rings=4, rough=0)
        g.bead(0, -0.012, 0.01, 0.022, "#E3A32F")


@thing("shoe")
def shoe(g):
    with g.at(rz=-0.42):
        for y, k in ((0.0, 1),):
            v, f = [], []
            prof = [(-0.44, 0.13, 0.40), (-0.42, 0.155, 0.42), (-0.25, 0.165, 0.41), (-0.10, 0.165, 0.33), (0.08, 0.175, 0.24), (0.26, 0.185, 0.20), (0.40, 0.155, 0.16), (0.48, 0.08, 0.10)]
            m = 10
            for x, w, h in prof:
                for j in range(m + 1):
                    a = PI * j / m
                    v.append((x, -w * math.cos(a), 0.06 + h * math.sin(a) ** (0.55 if x < -0.1 else 0.8)))
            for i in range(len(prof) - 1):
                for j in range(m):
                    a = i * (m + 1) + j
                    f.append([a, a + m + 1, a + m + 2, a + 1])
            g.add(v, f, "#A4592C", kind=GLAZE)
            g.add(v[:m + 1] + [(-0.45, 0, 0.06)], [[j, j + 1, m + 1] for j in range(m)], "#A4592C", face=(-1, 0, 0), kind=GLAZE)
        with g.at(-0.24, 0, 0.455):
            g.deck(circle(0.155, 14, ry=0.115), 0.0, 0.03, "#3C2115", bev=0.01)
            g.rod([(0.165 * math.cos(2 * PI * i / 14), 0.125 * math.sin(2 * PI * i / 14), 0.012) for i in range(14)], 0.028, "#7C3F1D", n=5, closed=True)
        sole = [(-0.46, -0.10), (-0.30, -0.17), (0.0, -0.165), (0.25, -0.20), (0.42, -0.16), (0.51, 0.0), (0.42, 0.16), (0.25, 0.20), (0.0, 0.165), (-0.30, 0.17), (-0.46, 0.10)]
        g.deck([(x * 1.03, y * 1.10) for x, y in sole], 0.02, 0.105, "#E9CFA0", bev=0.014)
        g.b(-0.32, 0, -0.03, 0.27, 0.30, 0.07, "#3C2115", r=0.015)
        g.deck([(x, y * 1.04) for x, y in sole if x > -0.1], -0.03, 0.03, "#3C2115")
        for i in range(4):
            x = -0.02 + 0.068 * i
            z = 0.355 - 0.050 * i
            g.rod(smooth([(x, -0.10, z - 0.035), (x + 0.015, 0, z + 0.012), (x, 0.10, z - 0.035)], 5), 0.017, CREAM, n=5)
        for s in (-1, 1):
            g.rod(smooth([(-0.05, s * 0.02, 0.40), (-0.05, s * 0.11, 0.46), (0.0, s * 0.15, 0.38)], 5), 0.014, CREAM, n=4)


@thing("coat")
def coat(g):
    c, d = "#C98F4E", "#8F5B2C"
    felt(g, both([(0.33, 0.0), (0.27, 0.52), (0.40, 0.16), (0.54, 0.22), (0.41, 0.76), (0.24, 0.90), (0.10, 0.93)]), c, thick=0.26, bev=0.06)
    for s in (-1, 1):
        g.plate([(s * 0.015, 0.56), (s * 0.13, 0.66), (s * 0.24, 0.70), (s * 0.16, 0.98), (s * 0.03, 0.92)], -0.185, -0.06, d, bev=0.02)
        g.b(s * 0.19, -0.135, 0.20, 0.15, 0.04, 0.06, d, r=0.012)
        with g.at(s * 0.47, 0, 0.18, ry=-s * 0.36):
            g.b(0, 0, -0.03, 0.18, 0.27, 0.08, d, r=0.03)
    g.b(0, 0, 0.42, 0.60, 0.29, 0.075, "#6E4322", r=0.02)
    g.b(0.0, -0.15, 0.41, 0.10, 0.03, 0.095, SUNNY, r=0.01, kind=METAL)
    g.rod([(0, -0.130, 0.02), (0, -0.132, 0.42)], 0.012, d, n=4)
    for x, z in ((-0.085, 0.32), (0.085, 0.32), (-0.085, 0.14), (0.085, 0.14), (-0.085, 0.545), (0.085, 0.545)):
        g.disc(x, z, -0.155, 0.028, "#4E2C15", n=8, kind=GLAZE)
    g.b(0, 0.03, 0.88, 0.26, 0.15, 0.10, d, r=0.04)


@thing("hat")
def hat(g):
    c = "#F2CB74"
    g.lathe([(0, 0.02), (0.30, 0.02), (0.44, 0.0), (0.50, 0.015), (0.44, 0.045), (0.29, 0.075), (0.265, 0.10), (0.25, 0.24), (0.21, 0.33), (0.12, 0.365), (0, 0.355)], c, n=22, caps=False)
    for r in (0.34, 0.40, 0.46):
        g.rod([(r * math.cos(2 * PI * i / 22), r * math.sin(2 * PI * i / 22), 0.062 - (r - 0.30) * 0.17) for i in range(22)], 0.009, "#D6A648", n=3, closed=True)
    g.lathe([(0.268, 0.07), (0.282, 0.085), (0.272, 0.165), (0.255, 0.17)], CORAL, n=22, caps=False)
    for a in (0.25, -0.35):
        with g.at(0.20, -0.20, 0.12, rz=0.75):
            g.plate([(0, -0.02), (0.20, -0.07 + a * 0.12), (0.17, 0.0 + a * 0.12), (0.21, 0.055 + a * 0.12), (0, 0.03)], -0.05, -0.02, "#D9492F")
    with g.at(0.21, -0.205, 0.12):
        g.ball(0, 0, 0, 0.04, "#D9492F", n=7, rings=4, rough=0)


@thing("sock")
def sock(g):
    parts = [((0.02, 0, 0.98), (0.02, 0, 0.90), CORAL), ((0.02, 0, 0.90), (0.03, 0, 0.72), SEA), ((0.03, 0, 0.72), (0.03, 0, 0.62), WHITE), ((0.03, 0, 0.62), (0.035, 0, 0.48), SEA), ((0.035, 0, 0.48), (0.04, 0, 0.38), WHITE)]
    for a, b, c in parts:
        w = 0.175 if c == CORAL else 0.155
        g.rod([a, b], w, c, n=14, caps=False)
    g.deck(circle(0.145, 14, 0.02, 0), 0.94, 0.965, "#0F5A57", bev=0.005, hidden=True)
    g.rod([(0.02 + 0.158 * math.cos(2 * PI * i / 14), 0.158 * math.sin(2 * PI * i / 14), 0.98) for i in range(14)], 0.022, CORAL, n=5, closed=True)
    g.rod(smooth([(0.04, 0, 0.40), (0.05, 0, 0.27), (-0.02, 0, 0.16), (-0.18, 0, 0.13)], 7), [0.155, 0.158, 0.16, 0.16, 0.155, 0.15, 0.148], SEA, n=14, caps=False)
    g.ball(0.085, 0, 0.17, (0.14, 0.145, 0.15), CORAL, n=12, rings=7, rough=0)
    g.ball(-0.24, 0, 0.13, (0.20, 0.145, 0.13), CORAL, n=13, rings=7, rough=0)


@thing("jumper")
def jumper(g):
    c = "#C93A34"
    felt(g, both([(0.30, 0.03), (0.29, 0.50), (0.41, 0.14), (0.56, 0.20), (0.43, 0.72), (0.25, 0.86), (0.12, 0.89)]), c, thick=0.28, bev=0.075)
    g.b(0, 0, 0.0, 0.60, 0.27, 0.10, "#F0C9A8", r=0.04)
    for s in (-1, 1):
        with g.at(s * 0.485, 0, 0.16, ry=-s * 0.38):
            g.b(0, 0, -0.04, 0.19, 0.25, 0.10, "#F0C9A8", r=0.04)
    with g.at(0, 0.0, 0.84):
        g.lathe([(0.14, 0), (0.155, 0.02), (0.15, 0.12), (0.115, 0.13), (0.10, 0.05), (0, 0.04)], ["#F0C9A8"] * 4 + ["#7A231E"], n=14, caps=False)
    g.b(0, -0.128, 0.40, 0.54, 0.03, 0.25, WHITE, r=0.012)
    p = [(-0.25 + 0.0625 * i, -0.152, 0.47 + (0.10 if i % 2 else 0)) for i in range(9)]
    g.rod(p, 0.026, BLUE, n=5)
    for i in range(8):
        g.b(-0.245 + 0.07 * i, -0.137, 0.01, 0.022, 0.02, 0.08, "#D9A07E", r=0.006)


@thing("umbrella")
def umbrella(g):
    k = 8
    g.base(0.17, 0.05)
    with g.at(0, 0, 0.04):
        g.rod([(0, 0, 0.0), (0, 0, 0.92)], 0.022, TIMBER, n=6)
        g.rod(smooth([(0, 0, 0.12), (0.0, 0, 0.03), (0.07, 0, -0.005), (0.135, 0, 0.03), (0.135, 0, 0.10)], 9), 0.030, "#7A3B26", n=6)
        for i in range(k):
            c = (CORAL, WHITE)[i % 2]
            a0, a1 = 2 * PI * i / k + 0.2, 2 * PI * (i + 1) / k + 0.2
            def fn(u, v, lift=0.0):
                a = a0 + (a1 - a0) * u
                e = 0.02 + (PI / 2 - 0.12) * v
                r = 0.50 * math.sin(e) * (1 - 0.045 * math.sin(PI * u) * v)
                z = 0.50 + 0.46 * math.cos(e) ** 0.9 + 0.05 * math.sin(PI * u) * v ** 3 - 0.01
                return ((r - lift) * math.cos(a), (r - lift) * math.sin(a), z - lift)
            g.grid(fn, 3, 5, c, flip=True)
            g.grid(lambda u, v: fn(u, v, 0.014), 3, 5, mix(c, NAVY, 0.25))
            g.ball(0.505 * math.cos(a0), 0.505 * math.sin(a0), 0.545, 0.02, SUNNY, n=5, rings=3, rough=0)
        g.cone(0, 0, 0.93, 0.03, 0.10, TIMBER, n=7)


@thing("boot")
def boot(g):
    with g.at(rz=-0.38):
        c = SUNNY
        g.lathe([(0.17, 0.20), (0.175, 0.45), (0.19, 0.70), (0.20, 0.82), (0.18, 0.83), (0.16, 0.70), (0, 0.55)], [c, c, c, c, "#B97A1C", "#6E4310"], n=16, caps=False, kind=GLAZE)
        g.lathe([(0.20, 0.72), (0.215, 0.73), (0.217, 0.80), (0.20, 0.81)], CORAL, n=16, caps=False, kind=GLAZE)
        g.ball(0.0, 0, 0.19, (0.185, 0.175, 0.17), c, n=14, rings=7, rough=0, kind=GLAZE)
        g.ball(0.20, 0, 0.14, (0.27, 0.165, 0.135), c, n=15, rings=8, rough=0, kind=GLAZE)
        sole = [(-0.21, -0.11), (-0.10, -0.18), (0.10, -0.15), (0.30, -0.19), (0.44, -0.12), (0.50, 0), (0.44, 0.12), (0.30, 0.19), (0.10, 0.15), (-0.10, 0.18), (-0.21, 0.11)]
        g.deck([(x * 1.03, y * 1.08) for x, y in sole], 0.015, 0.105, CORAL, bev=0.015)
        g.b(-0.09, 0, -0.03, 0.22, 0.30, 0.06, "#B9432C", r=0.012)
        g.deck([(x * 0.98, y * 0.94) for x, y in sole if x > 0.05], -0.03, 0.03, "#B9432C")


@thing("glasses")
def glasses(g):
    with g.at(0, 0, 0.0):
        for s in (-1, 1):
            x = s * 0.27
            with g.facing(x, 0, 0.24):
                g.rod([(0.21 * math.cos(2 * PI * i / 18), 0.20 * math.sin(2 * PI * i / 18), 0) for i in range(18)], 0.042, CORAL, n=6, closed=True, kind=GLAZE)
                g.lathe([(0.20, -0.01), (0.12, 0.015), (0, 0.025)], "#A9DCE6", n=16, caps=False, kind=GLASS)
                g.lathe([(0, -0.02), (0.20, -0.012)], "#8CC5D2", n=12, caps=False, kind=GLASS)
            g.rod(smooth([(s * 0.47, 0, 0.30), (s * 0.50, 0.05, 0.31), (s * 0.47, 0.42, 0.28), (s * 0.45, 0.62, 0.12)], 8), [0.036, 0.036, 0.03, 0.028, 0.028, 0.028, 0.032, 0.036], "#D9492F", n=6, kind=GLAZE)
            g.rod([(x - 0.09, -0.032, 0.20), (x + 0.03, -0.032, 0.34)], [0.022, 0.016], WHITE, n=5)
        g.rod(arc(0, 0.25, 0.085, 0, 180, 6), 0.036, CORAL, n=6, kind=GLAZE)


@thing("suitcase")
def suitcase(g):
    with g.at(rz=0.22):
        g.box(-0.46, 0.46, -0.16, 0.16, 0.04, 0.64, SEA, r=0.05)
        g.b(0, 0, 0.04, 0.94, 0.04, 0.60, DEEP, r=0.015)
        for x in (-0.27, 0.27):
            g.b(x, 0, 0.03, 0.10, 0.345, 0.625, TIMBER, r=0.02)
            g.b(x, -0.178, 0.40, 0.12, 0.02, 0.10, SUNNY, r=0.01, kind=METAL)
        g.rod(smooth([(-0.13, 0, 0.62), (-0.12, 0, 0.75), (0, 0, 0.78), (0.12, 0, 0.75), (0.13, 0, 0.62)], 9), 0.030, "#7A4A2C", n=6)
        for x in (-0.38, 0.38):
            for y in (-0.09, 0.09):
                g.ball(x, y, 0.03, 0.045, INK, n=7, rings=4, rough=0)
        for sx in (-1, 1):
            for z in (0.075, 0.605):
                g.b(sx * 0.435, 0, z - 0.045, 0.08, 0.34, 0.09, "#D9A062", r=0.025)
        with g.at(0.0, -0.172, 0.24, ry=0.2):
            g.plate(rect(0.22, 0.17, 0.02), -0.012, 0.01, CREAM, hidden=True)
            g.disc(-0.05, 0.03, -0.022, 0.035, CORAL, n=9)
            g.plate([(-0.09, -0.065), (0.09, -0.065), (0.05, 0.01), (0.02, -0.02), (-0.02, 0.02)], -0.022, 0, BLUE, bev=0.004, hidden=True)
