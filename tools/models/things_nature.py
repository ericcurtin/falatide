# SPDX-License-Identifier: Apache-2.0
"""Weather, land, animals and the sea. Weather is made of clay on wires."""
from things_kit import *  # noqa: F403

GREY, WIRE = "#9AA3BC", "#7D8296"


def on_wire(g, h, r=0.26, x=0.0):
    g.base(r, 0.055)
    g.rod([(x, 0, 0.05), (x, 0, h)], 0.016, WIRE, n=6, kind=METAL)


def hanging(g, drops, z, color=WATER, low=0.10):
    """Drops on wires below a cloud: (x, y, how far down, size)."""
    for x, y, d, r in drops:
        g.rod([(x, y, z), (x, y, z - d + r)], 0.006, WIRE, n=4, caps=False)
        with g.at(x, y, z - d):
            g.lathe([(0, -r), (r * 0.72, -r * 0.62), (r * 0.80, -r * 0.05), (r * 0.40, r * 0.80), (0, r * 1.6)], color, n=9, caps=False, kind=GLASS)


@thing("sun")
def sun(g):
    on_wire(g, 0.30)
    with g.at(0, 0, 0.60):
        g.ball(0, 0, 0, (0.24, 0.15, 0.24), SUNNY, n=16, rings=9, rough=0.02)
        for i in range(10):
            a = 2 * PI * i / 10
            r1 = 0.43 if i % 2 else 0.38
            with g.at(0, 0, 0, ry=-a):
                g.plate([(0.265, -0.062), (r1, 0.0), (0.265, 0.062)], -0.04, 0.04, "#F59A2E" if i % 2 else "#FFB43A", bev=0.018)


@thing("rain")
def rain(g):
    g.base(0.30, 0.05, SEA)
    g.rod([(0.0, 0.10, 0.04), (0, 0.10, 0.66)], 0.016, WIRE, n=6, kind=METAL)
    g.cloud(0, 0.04, 0.76, 1.0, "#A9B4CC")
    hanging(g, [(-0.33, 0, 0.27, 0.055), (-0.17, -0.05, 0.42, 0.065), (0.0, -0.03, 0.26, 0.055), (0.16, -0.06, 0.45, 0.065), (0.32, 0, 0.28, 0.055)], 0.70)


@thing("snow")
def snow(g):
    g.lathe([(0.32, 0), (0.33, 0.03), (0.27, 0.075), (0.12, 0.10), (0, 0.105)], "#F7FAFD", n=16, caps=False)
    g.rod([(0.0, 0.10, 0.04), (0, 0.10, 0.66)], 0.016, WIRE, n=6, kind=METAL)
    g.cloud(0, 0.04, 0.78, 1.0, "#C3CCDF")
    for x, y, d, r in ((-0.27, -0.03, 0.31, 0.105), (0.02, -0.07, 0.46, 0.115), (0.28, -0.03, 0.30, 0.10)):
        z = 0.72 - d
        g.rod([(x, y, 0.70), (x, y, z)], 0.006, WIRE, n=4, caps=False)
        for i in range(3):
            a = PI * i / 3 + PI / 6
            g.rod([(x - r * math.cos(a), y, z - r * math.sin(a)), (x + r * math.cos(a), y, z + r * math.sin(a))], 0.021, "#F4FAFF", n=5)
        for i in range(6):
            a = PI * i / 3 + PI / 6
            g.ball(x + r * math.cos(a), y, z + r * math.sin(a), 0.030, "#F4FAFF", n=6, rings=4, rough=0)
        g.ball(x, y - 0.01, z, 0.036, "#8FC7E6", n=7, rings=4, rough=0)


@thing("cloud")
def cloud(g):
    on_wire(g, 0.36)
    with g.at(0, 0, 0.54):
        g.cloud(0, 0, 0, 1.15, "#F2F5FA")
        g.ball(0.02, 0.02, -0.10, (0.46, 0.17, 0.11), "#D5DDEC", n=13, rings=6, rough=0.03)


@thing("storm")
def storm(g):
    g.base(0.30, 0.05, NAVY)
    g.rod([(0.0, 0.10, 0.04), (0, 0.10, 0.66)], 0.016, WIRE, n=6, kind=METAL)
    g.cloud(0, 0.04, 0.78, 1.05, "#5F658C")
    g.plate([(0.05, 0.72), (-0.16, 0.40), (-0.035, 0.40), (-0.10, 0.10), (0.17, 0.48), (0.045, 0.48), (0.17, 0.72)], -0.135, -0.065, SUNNY, bev=0.018)
    hanging(g, [(-0.33, 0, 0.30, 0.05), (-0.22, 0.02, 0.48, 0.05), (0.30, 0, 0.32, 0.05), (0.27, 0.02, 0.52, 0.05)], 0.72, "#5D8FC4")


@thing("wave")
def wave(g):
    """A curling wave, open to the viewer's left."""
    prof = [(0.50, 0.0), (0.48, 0.12), (0.40, 0.30), (0.26, 0.50), (0.06, 0.64), (-0.16, 0.66), (-0.33, 0.56), (-0.38, 0.42), (-0.33, 0.33), (-0.27, 0.40), (-0.18, 0.46), (-0.06, 0.42), (0.0, 0.30), (-0.05, 0.15), (-0.20, 0.07), (-0.50, 0.04), (-0.50, 0.0)]
    p = smooth(prof[:-1], 30) + [prof[-1]]
    g.plate(p, -0.16, 0.16, SEA, bev=0.035, kind=GLASS)
    inner = smooth([(0.40, 0.03), (0.37, 0.18), (0.27, 0.36), (0.10, 0.52), (-0.10, 0.565), (-0.24, 0.52)], 12)
    g.rod([(x, -0.155, z) for x, z in inner], [0.006] + [0.030] * 10 + [0.006], "#6CCBC3", n=5)
    inner = smooth([(0.26, 0.03), (0.22, 0.20), (0.12, 0.36), (0.0, 0.46)], 8)
    g.rod([(x, -0.155, z) for x, z in inner], [0.005] + [0.022] * 6 + [0.005], DEEP, n=5)
    for i, (x, z, r) in enumerate(((0.10, 0.655, 0.065), (0.0, 0.69, 0.075), (-0.12, 0.705, 0.08), (-0.24, 0.67, 0.08), (-0.34, 0.59, 0.075), (-0.395, 0.48, 0.07), (-0.37, 0.37, 0.055), (-0.42, 0.29, 0.035))):
        g.ball(x, 0.0, z, (r, 0.17 if i < 7 else r, r), WHITE, n=9, rings=5, rough=0.06)
    for x, y, r in ((-0.44, -0.10, 0.055), (-0.33, -0.13, 0.065), (-0.20, -0.14, 0.055), (-0.40, 0.10, 0.05)):
        g.ball(x, y, 0.06, r, WHITE, n=8, rings=5, rough=0.06)


# Sky ------------------------------------------------------------------------------------------------------

@thing("star")
def star_(g):
    on_wire(g, 0.30)
    g.plate(star(0.40, 0.19, 5, 0, 0.57), -0.10, 0.10, SUNNY, bev=0.07)
    with g.at(0, 0, 0.57):
        g.add([(0, -0.155, 0)] + [(0.70 * x, -0.10, 0.70 * z) for x, z in star(0.33, 0.12, 5)], [[0, 1 + i, 1 + (i + 1) % 10] for i in range(10)], "#FFD668", face=(0, -1, 0))


@thing("moon")
def moon(g):
    """A crescent, thick in the middle, with craters, and a small star on a wire."""
    on_wire(g, 0.24)
    v, m, n = [], 17, 8
    for i in range(m):
        t = i / (m - 1)
        a, b = math.radians(58 + 244 * t), math.radians(76 + 208 * t)
        o = np.array([0.36 * math.cos(a), 0.0, 0.56 + 0.36 * math.sin(a)])
        q = np.array([0.120 + 0.285 * math.cos(b), 0.0, 0.56 + 0.30 * math.sin(b)])
        full = 0.10 * math.sin(PI * min(max(t, 0.03), 0.97)) ** 0.6
        for j in range(n):
            e = 2 * PI * j / n
            v.append((o + q) / 2 + (o - q) / 2 * math.cos(e) + np.array([0, -full * math.sin(e), 0]))
    f = [[i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j][::-1] for i in range(m - 1) for j in range(n)]
    g.add(v, f, "#FFE08A")
    for x, z, r, y in ((-0.235, 0.68, 0.042, -0.092), (-0.25, 0.50, 0.055, -0.098), (-0.155, 0.345, 0.034, -0.090)):
        g.ball(x, y, z, (r, 0.014, r), "#EDC25C", n=10, rings=4, rough=0)
    g.plate(star(0.085, 0.038, 5, 0.16, 0.62), -0.03, 0.03, SUNNY, bev=0.015)
    g.rod([(0.16, 0, 0.54), (0.10, 0, 0.30), (0.0, 0, 0.20)], 0.006, WIRE, n=4)


# Land -----------------------------------------------------------------------------------------------------

@thing("mountain")
def mountain(g):
    peak(g, 0.27, 0.12, 0.34, 0.62, "#7E8CB4", seed=3)
    peak(g, -0.10, 0.0, 0.44, 0.92, "#8F9CC4", seed=1)
    for x, y, h in ((-0.42, -0.26, 0.17), (-0.30, -0.36, 0.20), (0.24, -0.34, 0.20), (0.36, -0.24, 0.16), (0.12, -0.40, 0.15)):
        g.fir(x, y, 0.03, h)
    g.deck(circle(0.60, 20, 0.02, 0.0, ry=0.52), 0, 0.05, LEAF, bev=0.02)


def peak(g, x, y, r, h, color, snow=0.62, seed=0, n=9):
    """A steep hill with ridges and snow above a part of its height."""
    v, c = [], []
    levels = [0, 0.18, 0.40, snow - 0.02, snow, 0.80, 0.93]
    rock = np.random.default_rng(seed)
    push = rock.uniform(0.82, 1.18, n)
    for k, t in enumerate(levels):
        for i in range(n):
            a = 2 * PI * i / n + 0.2
            q = r * (1 - t) ** 1.12 * (1 + (push[i] - 1) * (1 - t * 0.4))
            dz = (0.055 if i % 2 else -0.045) * h if k in (3, 4) else 0.0
            v.append((x + q * math.cos(a), y + q * math.sin(a), h * t + dz))
    v.append((x, y, h))
    m = len(levels)
    ring = lambda a: [[a * n + i, a * n + (i + 1) % n, (a + 1) * n + (i + 1) % n, (a + 1) * n + i] for i in range(n)]
    rocky = [q for a in range(3) for q in ring(a)]
    snowy = [q for a in range(4, m - 1) for q in ring(a)] + [[(m - 1) * n + i, (m - 1) * n + (i + 1) % n, m * n] for i in range(n)]
    g.add(v, rocky, color, relief="rock")
    g.add(v, ring(3) + snowy, "#F8FAFD")


@thing("island")
def island(g):
    g.deck(circle(0.54, 20, ry=0.44), 0, 0.055, SEA, bev=0.025, kind=GLASS)
    for r, a0, a1 in ((0.485, 200, 260), (0.485, 280, 335), (0.485, 20, 80), (0.485, 110, 165)):
        g.rod([(r * math.cos(math.radians(a)), r * 0.81 * math.sin(math.radians(a)), 0.058) for a in np.linspace(a0, a1, 7)], [0.003] + [0.013] * 5 + [0.003], "#BFEBE6", n=4)
    with g.at(0, 0, 0.03):
        g.blob((0.40, 0.31, 0.15), SAND, rings=6, n=15, rough=0.08, flat=0.0)
    g.ball(0.05, 0.05, 0.13, (0.24, 0.19, 0.10), LEAF, n=12, rings=5, rough=0.08)
    p = smooth([(0.02, 0.0, 0.18), (0.05, 0.0, 0.42), (0.0, 0.0, 0.62), (-0.08, 0.0, 0.76)], 8)
    g.rod(p, [0.050, 0.044, 0.040, 0.037, 0.034, 0.032, 0.03, 0.03], TIMBER, n=7)
    palm(g, -0.08, 0, 0.76, 0.40)
    for x, y in ((-0.12, -0.05), (-0.04, -0.06), (-0.09, 0.05)):
        g.ball(x, y, 0.72, 0.042, "#6B3F22", n=7, rings=5, rough=0)
    g.ball(0.24, -0.14, 0.14, (0.07, 0.05, 0.05), STONE, n=7, rings=5, rough=0.15)


def palm(g, x, y, z, long, k=7):
    for i in range(k):
        a = 2 * PI * i / k + 0.25
        p = smooth([(0, 0, 0), (0.35 * long, 0, 0.16 * long), (0.75 * long, 0, 0.06 * long), (1.0 * long, 0, -0.22 * long)], 6)
        with g.at(x, y, z, rz=a):
            wide = [0.02, 0.11, 0.15, 0.14, 0.09, 0.01]
            v = []
            for (px, _, pz), w in zip(p, wide):
                w *= long / 0.42
                v += [(px, -w * 0.55, pz - w * 0.28), (px, 0, pz + 0.012), (px, w * 0.55, pz - w * 0.28), (px, 0, pz - 0.018)]
            f = []
            for q in range(5):
                for j in range(4):
                    f.append([q * 4 + j, q * 4 + (j + 1) % 4, (q + 1) * 4 + (j + 1) % 4, (q + 1) * 4 + j][::-1])
            g.add(v, f, (GREEN, LEAF)[i % 2])


@thing("river")
def river(g):
    """A piece of land with water winding through."""
    g.deck(rect(0.96, 0.76, 0.12, k=4), 0, 0.10, LEAF, bev=0.03, side="#9A6A42")
    mid = smooth([(0.20, 0.36), (0.10, 0.20), (-0.18, 0.10), (-0.10, -0.06), (0.16, -0.14), (0.10, -0.30), (0.02, -0.385)], 24)
    for w, z, c, kind in ((0.115, 0.112, SAND, CLAY), (0.085, 0.118, WATER, GLASS)):
        left, right = [], []
        for i, p in enumerate(mid):
            a, b = np.array(mid[max(i - 1, 0)]), np.array(mid[min(i + 1, 23)])
            d = (b - a) / np.linalg.norm(b - a)
            grow = 0.75 + 0.55 * i / 23
            left.append((p[0] - d[1] * w * grow, p[1] + d[0] * w * grow, z))
            right.append((p[0] + d[1] * w * grow, p[1] - d[0] * w * grow, z))
        g.add(left + right, [[i, i + 1, 25 + i, 24 + i] for i in range(23)], c, kind=kind, face=(0, 0, 1))
    g.b(0.075, -0.378, 0.0, 0.215, 0.03, 0.118, WATER, r=0.005, kind=GLASS)
    for a, b in ((3, 6), (9, 12), (15, 18), (20, 22)):
        g.rod([(mid[i][0] + 0.02, mid[i][1], 0.122) for i in range(a, b)], 0.009, "#D6F1FA", n=4)
    with g.at(0.03, 0.02, 0.10, rz=0.55):
        for s in (-1, 1):
            g.rod(smooth([(-0.17, s * 0.055, 0.0), (0, s * 0.055, 0.12), (0.17, s * 0.055, 0.0)], 6), 0.018, TIMBER, n=5)
        for i in range(6):
            t = -0.14 + 0.056 * i
            g.b(t, 0, 0.095 - 2.6 * t * t, 0.048, 0.15, 0.018, "#D9A062", r=0.004)
    for x, y, h in ((-0.36, 0.22, 0.28), (-0.26, 0.29, 0.22), (0.36, 0.10, 0.30), (0.38, -0.20, 0.22), (-0.33, -0.22, 0.26)):
        g.fir(x, y, 0.09, h)


@thing("lake")
def lake(g):
    """A round water between hills, with a boat."""
    g.deck(circle(0.52, 20, ry=0.42), 0, 0.09, LEAF, bev=0.03, side="#9A6A42")
    g.deck(circle(0.40, 18, 0, -0.05, ry=0.27), 0.08, 0.106, SAND, bev=0.008, hidden=True)
    g.deck(circle(0.37, 18, 0, -0.05, ry=0.245), 0.09, 0.114, WATER, bev=0.004, hidden=True, kind=GLASS)
    for x, y, w in ((-0.20, -0.12, 0.10), (0.18, -0.20, 0.08), (0.20, 0.06, 0.09)):
        g.rod([(x - w, y, 0.115), (x, y, 0.118), (x + w, y, 0.115)], [0.002, 0.009, 0.002], "#D6F1FA", n=4)
    peak(g, -0.24, 0.27, 0.20, 0.42, "#8F9CC4", seed=5, n=7)
    peak(g, 0.10, 0.30, 0.17, 0.32, "#7E8CB4", seed=6, n=7)
    for x, y, h in ((0.33, 0.24, 0.25), (0.42, 0.12, 0.20), (-0.44, 0.08, 0.20)):
        g.fir(x, y, 0.08, h)
    with g.at(-0.02, -0.08, 0.115, rz=0.35):
        g.plate([(-0.12, 0.055), (-0.085, 0.0), (0.085, 0.0), (0.125, 0.055)], -0.045, 0.045, CORAL, bev=0.012)
        g.rod([(0, 0, 0.04), (0, 0, 0.29)], 0.008, TIMBER, n=4)
        g.plate([(0.012, 0.075), (0.115, 0.075), (0.012, 0.28)], -0.008, 0.008, WHITE, bev=0.004)
        g.plate([(-0.012, 0.075), (-0.08, 0.075), (-0.012, 0.23)], -0.008, 0.008, SUNNY, bev=0.004)


@thing("forest")
def forest(g):
    g.deck(circle(0.52, 18, ry=0.40), 0, 0.07, "#7A9C4C", bev=0.03, side="#8A6240")
    spots = [(-0.30, 0.16, 0.62), (0.0, 0.22, 0.76), (0.29, 0.15, 0.64), (-0.17, -0.02, 0.60), (0.15, 0.0, 0.66), (-0.36, -0.10, 0.44), (0.37, -0.08, 0.46), (-0.05, -0.20, 0.42)]
    for i, (x, y, h) in enumerate(spots):
        if i in (1, 5, 4):
            g.tree(x, y, 0.05, h * 0.92, (LEAF, "#8FB552")[i % 2], n=8)
        else:
            g.fir(x, y, 0.05, h, (GREEN, "#3F7048", "#4F8040")[i % 3])
    for x, y in ((0.20, -0.24), (-0.24, -0.27)):
        g.cyl(x, y, 0.06, 0.018, 0.05, CREAM, n=6, bev=0.004)
        g.ball(x, y, 0.115, (0.042, 0.042, 0.028), RED, n=8, rings=4, rough=0)


@thing("tree")
def tree(g):
    g.deck(circle(0.26, 14, ry=0.22), 0, 0.05, LEAF, bev=0.02)
    g.rod(smooth([(0, 0, 0.02), (0.02, 0, 0.20), (-0.01, 0, 0.42), (0, 0, 0.55)], 6), [0.085, 0.062, 0.055, 0.05, 0.05, 0.04], TIMBER, n=8)
    g.rod([(0, 0, 0.34), (0.13, 0, 0.50)], [0.034, 0.026], TIMBER, n=6)
    g.rod([(0, 0, 0.38), (-0.14, 0, 0.52)], [0.030, 0.022], TIMBER, n=6)
    for i, (x, y, z, r) in enumerate(((-0.19, 0.0, 0.60, 0.20), (0.19, 0.02, 0.59, 0.20), (0.0, -0.08, 0.62, 0.22), (-0.09, 0.03, 0.80, 0.20), (0.12, 0.03, 0.78, 0.19), (0.0, 0.14, 0.66, 0.20))):
        g.ball(x, y, z, (r, r, r * 0.92), (LEAF, "#8FB552", "#75A045")[i % 3], n=11, rings=7, rough=0.10, relief="leaf")


@thing("sand")
def sand(g):
    """A sand castle with bucket and spade."""
    c = "#EFD29A"
    with g.at(0, 0, 0):
        g.blob((0.52, 0.40, 0.10), c, rings=4, n=18, rough=0.08, flat=0.0)
    for x, y, r, h in ((-0.15, 0.06, 0.15, 0.40), (0.10, 0.10, 0.13, 0.52)):
        with g.at(x, y, 0.05):
            g.lathe([(r * 1.12, 0), (r, h * 0.85), (r * 1.02, h * 0.86), (r * 1.02, h), (r * 0.72, h), (0, h * 0.92)], c, n=12, caps=False)
            for i in range(6):
                a = 2 * PI * i / 6
                with g.at(r * 0.88 * math.cos(a), r * 0.88 * math.sin(a), h - 0.01, rz=a):
                    g.b(0, 0, 0, 0.055, 0.075, 0.055, c, r=0.012)
    g.b(-0.02, 0.0, 0.04, 0.20, 0.14, 0.26, c, r=0.02)
    g.plate([(-0.05, 0.08), (0.02, 0.08), (0.02, 0.16), (-0.015, 0.205), (-0.05, 0.16)], -0.082, -0.05, "#9A7440", bev=0.008, hidden=True)
    g.flag(0.10, 0.10, 0.55, 0.26)
    with g.at(0.33, -0.14, 0.05, rx=0.0, ry=0.22):
        g.lathe([(0.075, 0), (0.08, 0.01), (0.10, 0.15), (0.115, 0.16), (0.10, 0.165), (0.08, 0.06), (0, 0.05)], [SEA, SEA, SEA, SUNNY, DEEP, DEEP], n=12, caps=False, kind=GLAZE)
        g.rod(arc(0, 0.155, 0.095, 0, 180, 7), 0.009, WHITE, n=4)
    with g.at(-0.36, -0.13, 0.04, rx=0.30, ry=-0.30):
        g.rod([(0, 0, 0.12), (0, 0, 0.36)], 0.016, TIMBER, n=5)
        g.rod([(-0.05, 0, 0.36), (0.05, 0, 0.36)], 0.018, CORAL, n=5)
        g.plate([(-0.06, 0.14), (0.06, 0.14), (0.055, 0.02), (0.0, -0.03), (-0.055, 0.02)], -0.014, 0.014, CORAL)


@thing("path")
def path(g):
    """A way of stepping stones through grass to a gate."""
    g.deck(rect(0.80, 0.86, 0.16, k=4), 0, 0.08, LEAF, bev=0.03, side="#9A6A42")
    p = smooth([(-0.12, -0.42), (0.10, -0.24), (0.06, -0.02), (-0.12, 0.12), (0.0, 0.34)], 14)
    left, right = [], []
    for i, q in enumerate(p):
        a, b = np.array(p[max(i - 1, 0)]), np.array(p[min(i + 1, 13)])
        d = (b - a) / np.linalg.norm(b - a)
        w = 0.125 - 0.055 * i / 13
        left.append((q[0] - d[1] * w, q[1] + d[0] * w, 0.087))
        right.append((q[0] + d[1] * w, q[1] - d[0] * w, 0.087))
    g.add(left + right, [[i, i + 1, 15 + i, 14 + i] for i in range(13)], "#E3C48A", face=(0, 0, 1))
    r = g.rng
    for i in range(0, 14, 2):
        k = 1 - 0.4 * i / 13
        g.ball(p[i][0] + r.uniform(-0.02, 0.02), p[i][1] + 0.02, 0.088, (0.085 * k, 0.055 * k, 0.018), "#B9B2BE", n=9, rings=4, rough=0.06)
    for x in (-0.14, 0.14):
        g.b(x, 0.33, 0.07, 0.05, 0.05, 0.36, TIMBER, r=0.012, kind=WOOD)
        g.ball(x, 0.33, 0.44, 0.034, SUNNY, n=7, rings=4, rough=0)
    g.rod(arc(0, 0.36, 0.14, 0, 180, 8, y=0.33, rz=0.16), 0.022, TIMBER, n=5)
    for x in (-0.33, -0.23, 0.23, 0.33):
        g.b(x, 0.33, 0.07, 0.04, 0.025, 0.21, WHITE, r=0.008)
    for s in (-1, 1):
        g.b(s * 0.27, 0.335, 0.19, 0.20, 0.018, 0.03, WHITE, r=0.006)
    for x, y in ((-0.30, 0.10), (0.30, 0.12), (0.32, -0.20), (-0.32, -0.12)):
        g.ball(x, y, 0.13, (0.085, 0.075, 0.075), GREEN, n=8, rings=5, rough=0.15, relief="leaf")
    for i, (x, y) in enumerate(((-0.28, -0.29), (-0.20, 0.0), (0.26, -0.36), (0.24, 0.0))):
        g.ball(x, y, 0.11, 0.030, (CORAL, SUNNY, WHITE, PLUM)[i], n=6, rings=4, rough=0)


@thing("stone")
def stone(g):
    """A weathered rock with a pale vein and moss on its back, and two pebbles."""
    first = len(g.v)
    with g.firm():
        with g.at(-0.04, 0.03, 0.0, rz=0.4):
            g.blob((0.42, 0.33, 0.52), "#8B8580", rings=9, n=18, rough=0.20, seed=4, flat=0.0)
        with g.at(0.30, -0.24, 0.0):
            g.blob((0.17, 0.14, 0.17), "#75707A", rings=5, n=10, rough=0.12, seed=2, flat=0.0)
        with g.at(-0.31, -0.27, 0.0):
            g.blob((0.11, 0.09, 0.10), "#A79C90", rings=4, n=8, rough=0.12, seed=3, flat=0.0)

    def paint(v, c):
        x, y, z = v.T
        # Dark below, light on top, in flat layers.
        c = c * (0.62 + 0.75 * np.clip(z / 0.5, 0, 1) + 0.14 * np.sin(z * 34 + x * 9 + 2 * np.sin(y * 7)))[:, None]
        if len(v) < 150:
            return c
        vein = np.exp(-((x * 0.62 + z - 0.27 + 0.02 * np.sin(x * 14)) / 0.030) ** 2)[:, None]
        c = c + (lin("#EFE6D6") - c) * vein * 0.9
        moss = np.clip((z - 0.36 + 0.10 * x + 0.05 * np.sin(x * 19) + 0.04 * np.sin(y * 23)) / 0.05, 0, 1)[:, None]
        return c + (lin("#6F9A45") * (0.9 + 0.25 * np.sin(x * 41 + y * 37))[:, None] - c) * moss
    g.shaded(first, paint)


@thing("village")
def village(g):
    """A handful of houses round a church on a hill."""
    with g.at(0, 0, 0):
        g.blob((0.54, 0.42, 0.13), LEAF, rings=4, n=18, rough=0.05, flat=0.0)
    with g.at(0.0, 0.10, 0.10):
        g.walls(0.15, 0.15, 0.40, WHITE)
        with g.at(0, 0, 0.39, rz=PI / 4):
            g.lathe([(0.13, 0), (0, 0.26)], BLUE, n=4)
        g.ball(0, 0, 0.67, 0.025, SUNNY, n=6, rings=4, rough=0)
        g.disc(0, 0.30, -0.095, 0.038, SUNNY, n=9)
    for i, (x, y, w, h, a, c) in enumerate(((-0.30, 0.03, 0.22, 0.16, 0.2, "#FFE3A6"), (0.28, 0.05, 0.21, 0.17, -0.25, "#F3C9A8"), (-0.13, -0.18, 0.21, 0.15, 0.1, WHITE), (0.13, -0.17, 0.20, 0.16, -0.1, "#CFE0F2"))):
        with g.at(x, y, 0.075 if abs(x) > 0.2 else 0.07, rz=a):
            g.walls(w, w * 0.85, h, c, r=0.015)
            g.gable(w, w * 0.85, h, 0.12, (CORAL, TERRA)[i % 2], c, out=0.03, thick=0.03)
            g.plate(rect(0.055, 0.10, 0, -0.03, 0.05), -w * 0.425 - 0.012, -0.05, (SEA, BLUE, PLUM, SEA)[i], bev=0.004, hidden=True)
            g.plate(rect(0.045, 0.045, 0, 0.05, 0.095), -w * 0.425 - 0.010, -0.05, SUNNY, bev=0.004, hidden=True, glow=0.6)
    for x, y in ((-0.42, -0.12), (0.40, -0.14), (0.0, -0.30)):
        g.ball(x, y, 0.11, (0.06, 0.055, 0.065), GREEN, n=7, rings=5, rough=0.15)


@thing("flower")
def flower(g):
    g.lathe([(0.13, 0), (0.15, 0.02), (0.19, 0.17), (0.21, 0.18), (0.21, 0.23), (0.17, 0.23), (0, 0.19)], [TERRA, TERRA, TERRA, TERRA, TERRA, BROWN], n=14, caps=False)
    g.rod(smooth([(0, 0, 0.18), (0.02, 0, 0.38), (0, -0.01, 0.62)], 5), 0.024, GREEN, n=6)
    g.leaf(0.01, 0, 0.30, 0.27, 0.13, LEAF, ry=1.0)
    g.leaf(0.01, 0, 0.38, 0.25, 0.12, GREEN, ry=-1.0)
    with g.at(0, -0.02, 0.72, rx=-0.12):
        for i in range(8):
            a = 2 * PI * i / 8
            g.ball(0.165 * math.cos(a), 0.0, 0.165 * math.sin(a), (0.125, 0.045, 0.078), CORAL if i % 2 else "#FF8264", n=8, rings=5, rough=0, ry=-a)
        g.ball(0, -0.035, 0, (0.105, 0.065, 0.105), SUNNY, n=11, rings=6, rough=0.04)


# Animals --------------------------------------------------------------------------------------------------

@thing("dog")
def dog(g):
    """Sitting, its head to the viewer."""
    c, d, w = "#C88B50", "#7A4A2C", "#FFF1DC"
    g.ball(0.02, 0.10, 0.27, (0.19, 0.20, 0.27), c, n=12, rings=8, rough=0.03)
    g.ball(0.0, -0.07, 0.33, (0.125, 0.09, 0.17), w, n=10, rings=6, rough=0.03)
    for s in (-1, 1):
        g.rod([(s * 0.10, -0.08, 0.32), (s * 0.105, -0.14, 0.05)], [0.065, 0.050], c, n=8)
        g.ball(s * 0.105, -0.175, 0.045, (0.062, 0.085, 0.045), w, n=8, rings=5, rough=0)
        g.ball(s * 0.20, 0.06, 0.13, (0.095, 0.15, 0.13), c, n=9, rings=6, rough=0)
        g.ball(s * 0.22, -0.09, 0.04, (0.06, 0.09, 0.04), w, n=8, rings=5, rough=0)
    g.rod(smooth([(0.12, 0.26, 0.10), (0.30, 0.30, 0.16), (0.36, 0.26, 0.34)], 6), [0.05, 0.05, 0.048, 0.045, 0.04, 0.02], c, n=7)
    with g.at(0, -0.06, 0.66):
        g.ball(0, 0, 0, (0.205, 0.185, 0.19), c, n=13, rings=8, rough=0.02)
        g.ball(0, -0.155, -0.055, (0.115, 0.125, 0.09), w, n=11, rings=6, rough=0)
        g.ball(0, -0.10, 0.08, (0.05, 0.10, 0.12), w, n=8, rings=5, rough=0)
        g.ball(0, -0.275, -0.015, (0.048, 0.035, 0.036), INK, n=8, rings=5, rough=0, kind=GLAZE)
        g.ball(0.0, -0.215, -0.135, (0.045, 0.05, 0.022), "#F0707C", n=8, rings=4, rough=0, rx=0.5)
        for s in (-1, 1):
            g.flat_eye(s * 0.088, -0.150, 0.055, 0.038, rz=s * 0.35)
            g.rod(smooth([(s * 0.12, 0.0, 0.15), (s * 0.235, -0.01, 0.12), (s * 0.25, -0.03, -0.10)], 6), [0.045, 0.062, 0.072, 0.078, 0.072, 0.035], d, n=7)
    g.rod([(0.145 * math.cos(2 * PI * i / 14), 0.0 + 0.125 * math.sin(2 * PI * i / 14), 0.49) for i in range(14)], 0.024, RED, n=5, closed=True)
    g.ball(0, -0.145, 0.455, 0.032, SUNNY, n=7, rings=5, rough=0, kind=METAL)


@thing("cat")
def cat(g):
    """Sitting, with its tail round its feet."""
    c, d, w = "#8C88A6", "#5E5A7E", "#F1ECF4"
    g.ball(0, 0.08, 0.25, (0.175, 0.175, 0.26), c, n=12, rings=8, rough=0.02)
    g.ball(0, -0.065, 0.28, (0.10, 0.07, 0.15), w, n=9, rings=6, rough=0)
    for s in (-1, 1):
        g.rod([(s * 0.068, -0.07, 0.28), (s * 0.068, -0.12, 0.05)], [0.050, 0.042], c, n=7)
        g.ball(s * 0.068, -0.145, 0.035, (0.045, 0.062, 0.035), w, n=8, rings=4, rough=0)
        g.ball(s * 0.15, 0.05, 0.12, (0.085, 0.135, 0.12), c, n=9, rings=5, rough=0)
    g.rod(smooth([(0.08, 0.24, 0.06), (0.28, 0.16, 0.05), (0.30, -0.06, 0.05), (0.16, -0.21, 0.05), (0.02, -0.22, 0.055)], 10), [0.042] * 8 + [0.045, 0.030], c, n=7)
    g.ball(0.015, -0.222, 0.055, 0.042, w, n=7, rings=4, rough=0)
    with g.at(0, -0.04, 0.62):
        g.ball(0, 0, 0, (0.205, 0.165, 0.165), c, n=13, rings=8, rough=0)
        for s in (-1, 1):
            with g.at(s * 0.125, 0.0, 0.10, ry=s * 0.28):
                g.lathe([(0.082, 0), (0.05, 0.10), (0, 0.17)], c, n=6, caps=False)
                g.add([(-0.042, -0.066, 0.03), (0.042, -0.066, 0.03), (0, -0.035, 0.125)], [[0, 1, 2]], PINK, face=(0, -1, 0.2))
            g.ball(s * 0.085, -0.135, 0.025, (0.050, 0.030, 0.052), "#CFE070", n=9, rings=5, rough=0, rz=s * 0.4, kind=GLAZE)
            g.ball(s * 0.088, -0.163, 0.025, (0.013, 0.010, 0.042), INK, n=6, rings=4, rough=0)
            g.ball(s * 0.042, -0.152, -0.062, (0.052, 0.040, 0.036), w, n=8, rings=5, rough=0)
            for q in (-0.01, 0.02):
                g.rod([(s * 0.085, -0.17, -0.055 + q), (s * 0.27, -0.13, -0.065 + q * 3)], [0.006, 0.003], WHITE, n=3)
        g.ball(0, -0.178, -0.035, (0.022, 0.015, 0.016), PINK, n=6, rings=4, rough=0)
        for x in (-0.05, 0, 0.05):
            g.rod([(x, -0.125 + abs(x) * 0.2, 0.115), (x * 1.1, -0.07, 0.155)], [0.012, 0.014], d, n=4)
    for z, r in ((0.34, 0.165), (0.25, 0.18), (0.42, 0.13)):
        g.rod([(r * math.cos(a), 0.08 + r * math.sin(a), z) for a in np.linspace(-0.1, PI + 0.1, 8)], 0.016, d, n=4)


@thing("horse")
def horse(g):
    """Side on, its head to the left and turned a little to the viewer."""
    c, d = "#B06A38", "#4A2817"
    with g.at(rz=0.28):
        g.ball(0.06, 0, 0.50, (0.30, 0.145, 0.155), c, n=13, rings=8, rough=0.02)
        for x, y, k in ((-0.15, -0.075, 0.02), (-0.14, 0.075, -0.05), (0.26, -0.075, 0.03), (0.27, 0.075, -0.02)):
            g.rod([(x, y, 0.46), (x + 0.01, y, 0.24), (x - k, y, 0.07)], [0.068, 0.040, 0.033], c, n=7)
            g.cyl(x - k, y, 0.0, 0.048, 0.085, d, n=8, top=0.038, bev=0.008)
        g.rod(smooth([(-0.12, 0, 0.55), (-0.25, 0, 0.72), (-0.30, 0, 0.87)], 5), [0.135, 0.115, 0.095, 0.082, 0.075], c, n=10)
        g.rod(smooth([(-0.27, 0, 0.90), (-0.38, 0, 0.84), (-0.49, 0, 0.71)], 5), [0.088, 0.085, 0.073, 0.062, 0.058], c, n=9)
        g.ball(-0.495, 0, 0.70, (0.062, 0.060, 0.058), "#D9A074", n=8, rings=5, rough=0)
        for s in (-1, 1):
            g.leaf(-0.265, s * 0.048, 0.945, 0.12, 0.055, c, ry=0.1, rx=-s * 0.2)
            g.flat_eye(-0.345, s * 0.072, 0.885, 0.026, rz=0 if s < 0 else PI)
            g.bead(-0.525, s * 0.032, 0.715, 0.010, d)
        for i in range(7):
            t = i / 6
            g.ball(-0.265 + 0.20 * t + 0.045 * math.sin(3 * t), 0, 0.97 - 0.33 * t, (0.055, 0.042, 0.062), d, n=7, rings=5, rough=0.06)
        g.ball(-0.335, 0, 0.955, (0.05, 0.035, 0.035), d, n=7, rings=4, rough=0)
        g.rod(smooth([(0.34, 0, 0.56), (0.45, 0, 0.50), (0.47, 0, 0.28), (0.50, 0, 0.16)], 7), [0.030, 0.045, 0.055, 0.058, 0.05, 0.035, 0.008], d, n=7)
        g.b(0.05, 0, 0.60, 0.22, 0.24, 0.05, SEA, r=0.02)
        g.ball(0.05, 0, 0.655, (0.11, 0.085, 0.035), "#7A3B26", n=10, rings=4, rough=0)


@thing("bird")
def bird(g):
    g.rod(smooth([(-0.42, 0.02, 0.05), (-0.12, 0, 0.10), (0.20, 0.02, 0.07), (0.44, 0, 0.12)], 7), [0.03, 0.04, 0.042, 0.042, 0.04, 0.036, 0.02], TIMBER, n=6)
    g.leaf(0.30, 0, 0.10, 0.20, 0.09, LEAF, ry=0.5)
    g.b(0, 0, 0, 0.30, 0.20, 0.07, TIMBER, r=0.02, kind=WOOD)
    c, d = "#4C8FD0", BLUE
    with g.at(0.0, 0, 0.13, rz=0.45):
        for s in (-1, 1):
            g.rod([(0.0, s * 0.06, 0.12), (0.0, s * 0.06, 0.0)], 0.014, "#E08A2E", n=5)
            for q in (-0.03, 0.0, 0.03):
                g.rod([(0.0, s * 0.06, 0.0), (-0.05, s * 0.06 + q, -0.005)], 0.011, "#E08A2E", n=4)
        g.ball(0.03, 0, 0.28, (0.235, 0.165, 0.185), c, n=13, rings=8, rough=0, ry=0.35)
        g.ball(-0.07, 0, 0.26, (0.165, 0.145, 0.165), CORAL, n=11, rings=7, rough=0)
        g.ball(-0.13, 0, 0.50, 0.145, c, n=12, rings=8, rough=0)
        g.ball(-0.205, 0, 0.445, (0.085, 0.105, 0.075), CORAL, n=9, rings=6, rough=0)
        with g.at(-0.265, 0, 0.49, ry=-PI / 2 - 0.05):
            g.lathe([(0.040, 0), (0.022, 0.06), (0, 0.12)], SUNNY, n=7, caps=False)
        for s in (-1, 1):
            g.flat_eye(-0.215, s * 0.098, 0.545, 0.030, rz=-0.75 if s < 0 else PI + 0.75)
            with g.at(0.06, s * 0.155, 0.31, ry=0.55, rx=-s * 0.12):
                g.ball(0, 0, 0, (0.185, 0.030, 0.105), d, n=10, rings=5, rough=0)
                g.ball(0.10, s * 0.008, -0.02, (0.13, 0.026, 0.055), "#8FB8EA", n=8, rings=4, rough=0)
        for k in (-0.12, 0.06):
            with g.at(0.21, 0, 0.17, ry=0.55, rz=k):
                g.b(0.15, 0, -0.012, 0.30, 0.075, 0.028, d, r=0.010)
        for i in range(3):
            g.leaf(-0.09 + 0.03 * i, 0, 0.62, 0.10, 0.035, d, ry=0.25 + 0.35 * i)


@thing("cow")
def cow(g):
    w, d = "#FBF6EE", "#5A3A2C"
    with g.at(rz=0.42):
        g.ball(0.10, 0, 0.42, (0.33, 0.185, 0.195), w, n=14, rings=8, rough=0.02)
        for x, y, z, r in ((0.16, -0.155, 0.48, 0.10), (0.30, -0.10, 0.36, 0.085), (-0.04, -0.155, 0.36, 0.07), (0.08, 0.02, 0.60, 0.12), (0.30, 0.10, 0.50, 0.10)):
            g.ball(x, y, z, (r, 0.045 if abs(y) > 0.05 else r * 0.8, r * 0.85 if abs(y) > 0.05 else 0.035), d, n=9, rings=5, rough=0.12)
        for x, y in ((-0.12, -0.105), (-0.12, 0.105), (0.32, -0.105), (0.32, 0.105)):
            g.rod([(x, y, 0.36), (x, y, 0.07)], [0.062, 0.048], w, n=8)
            g.cyl(x, y, 0, 0.055, 0.075, d, n=8, bev=0.008)
        g.ball(0.24, 0, 0.23, (0.085, 0.075, 0.055), PINK, n=8, rings=5, rough=0)
        g.rod(smooth([(0.42, 0, 0.50), (0.49, 0, 0.42), (0.48, 0, 0.22)], 5), 0.018, w, n=5)
        g.ball(0.48, 0, 0.18, (0.032, 0.032, 0.055), d, n=6, rings=4, rough=0)
        g.rod([(-0.12, 0, 0.48), (-0.28, 0, 0.60)], [0.12, 0.10], w, n=9)
        with g.at(-0.32, 0, 0.66, rz=-0.25):
            g.ball(0, 0, 0, (0.125, 0.135, 0.135), w, n=12, rings=7, rough=0)
            g.ball(0.0, 0.085, 0.03, (0.105, 0.075, 0.11), d, n=9, rings=6, rough=0)
            g.ball(-0.115, 0, -0.065, (0.105, 0.115, 0.080), PINK, n=11, rings=6, rough=0)
            for s in (-1, 1):
                g.ball(-0.208, s * 0.045, -0.050, (0.014, 0.018, 0.022), "#A84C5C", n=6, rings=4, rough=0)
                g.ball(-0.095, s * 0.095, 0.045, (0.030, 0.030, 0.038), WHITE, n=8, rings=5, rough=0)
                g.ball(-0.118, s * 0.106, 0.045, (0.018, 0.018, 0.024), INK, n=7, rings=4, rough=0)
                g.ball(0.02, s * 0.175, 0.055, (0.040, 0.075, 0.030), d, n=8, rings=4, rough=0, rx=s * 0.25)
                g.rod(smooth([(0.02, s * 0.075, 0.12), (0.01, s * 0.125, 0.165), (-0.01, s * 0.115, 0.225)], 4), [0.028, 0.025, 0.018, 0.005], CREAM, n=6)
        g.rod([(-0.215 + 0.0, 0.11 * math.cos(a), 0.54 + 0.11 * math.sin(a)) for a in np.linspace(0, 2 * PI, 12)[:-1]], 0.020, CORAL, n=5, closed=True)
        with g.at(-0.225, 0, 0.36):
            g.lathe([(0.045, 0), (0.040, 0.02), (0.028, 0.065), (0, 0.075)], SUNNY, n=8, kind=METAL)


@thing("sheep")
def sheep(g):
    w, d = "#F4EFE4", "#4A4058"
    with g.at(rz=0.40):
        g.ball(0.07, 0, 0.40, (0.30, 0.20, 0.21), w, n=12, rings=7, rough=0.03)
        r = g.rng
        for i in range(22):
            a = i * 2.39996
            q = 1 - 2 * (i + 0.5) / 22
            e = math.sqrt(1 - q * q)
            if q < -0.86:
                continue
            g.ball(0.07 + 0.285 * e * math.cos(a), 0.19 * e * math.sin(a), 0.40 + 0.20 * q, 0.095 + r.uniform(-0.01, 0.01), w, n=8, rings=4, rough=0.05)
        for x, y in ((-0.09, -0.10), (-0.09, 0.10), (0.24, -0.10), (0.24, 0.10)):
            g.rod([(x, y, 0.30), (x, y, 0.0)], [0.042, 0.036], d, n=7)
        with g.at(-0.31, 0, 0.55, rz=-0.20):
            g.ball(-0.03, 0, -0.015, (0.125, 0.10, 0.125), d, n=11, rings=7, rough=0, ry=-0.35)
            for x, y, z, q in ((0.02, 0.0, 0.10, 0.09), (0.04, -0.07, 0.07, 0.07), (0.04, 0.07, 0.07, 0.07), (-0.05, 0.0, 0.105, 0.06)):
                g.ball(x, y, z, q, w, n=8, rings=5, rough=0.05)
            for s in (-1, 1):
                g.ball(0.03, s * 0.135, 0.02, (0.032, 0.070, 0.024), d, n=7, rings=4, rough=0, rx=-s * 0.35)
                g.ball(-0.105, s * 0.060, 0.030, 0.028, WHITE, n=8, rings=5, rough=0)
                g.ball(-0.126, s * 0.066, 0.030, 0.016, INK, n=6, rings=4, rough=0)
            g.ball(-0.155, 0, -0.06, (0.018, 0.030, 0.014), PINK, n=6, rings=3, rough=0)


@thing("crab")
def crab(g):
    c, d = CORAL, "#D9492F"
    g.ball(0, 0.02, 0.23, (0.29, 0.205, 0.155), c, n=15, rings=8, rough=0.02, kind=GLAZE)
    g.ball(0, -0.01, 0.175, (0.265, 0.19, 0.10), "#FFD0A8", n=13, rings=6, rough=0)
    for s in (-1, 1):
        for i in range(3):
            y = 0.10 - 0.10 * i + 0.02
            g.rod(smooth([(s * 0.23, y, 0.20), (s * 0.36, y - 0.01, 0.225), (s * (0.44 - 0.02 * i), y - 0.03, 0.0)], 5), [0.034, 0.034, 0.031, 0.024, 0.010], d, n=6)
        g.rod(smooth([(s * 0.23, -0.10, 0.24), (s * 0.35, -0.19, 0.25), (s * 0.39, -0.21, 0.36)], 5), 0.038, d, n=7)
        with g.at(s * 0.40, -0.21, 0.45, ry=s * 0.20):
            g.ball(0, 0, 0, (0.105, 0.07, 0.105), c, n=10, rings=6, rough=0, kind=GLAZE)
            for q, l in ((-1, 0.15), (1, 0.12)):
                g.rod(smooth([(q * 0.055, 0, 0.05), (q * 0.085, 0, 0.12), (q * 0.022, 0, 0.05 + l)], 5), [0.052, 0.050, 0.042, 0.028, 0.006], c, n=7, kind=GLAZE)
        g.rod([(s * 0.085, -0.10, 0.34), (s * 0.09, -0.12, 0.45)], 0.022, c, n=6)
        g.ball(s * 0.092, -0.13, 0.50, 0.066, WHITE, n=10, rings=6, rough=0, kind=GLAZE)
        g.ball(s * 0.088, -0.185, 0.505, (0.034, 0.018, 0.038), INK, n=8, rings=5, rough=0)
        g.ball(s * 0.16, -0.155, 0.22, (0.035, 0.015, 0.025), "#FF9A7C", n=6, rings=3, rough=0)
    g.rod(arc(0, 0.235, 0.075, 205, 335, 7, y=-0.190), [0.005, 0.012, 0.014, 0.015, 0.014, 0.012, 0.005], "#7A2A1C", n=5)


@thing("shell")
def shell(g):
    """A scallop, standing on its hinge."""
    k = 9
    n = k * 4
    def fn(side):
        def f(u, v):
            a = math.radians(-12 + 204 * u)
            fold = math.cos(2 * PI * k * u)
            r = v ** 0.85 * (0.46 + 0.012 * fold)
            bulge = 0.125 * math.sin(PI * min(v * 0.88 + 0.08, 1)) ** 0.8
            return (r * math.cos(a) * 1.02, -side * (bulge + 0.020 * fold * v), 0.13 + r * math.sin(a) * 1.0 + 0.0)
        return f
    tint = lambda x, y, z: mix("#FF9C82", "#FFE0CE", 0.5 + 0.5 * math.cos(math.hypot(x, z - 0.13) * 42))
    with g.firm():
        g.grid(fn(1), n, 5, tint, kind=GLAZE, flip=True)
    g.grid(fn(-0.8), n, 4, "#F7B8A2", kind=GLAZE)
    for s in (-1, 1):
        g.plate([(0, 0.02), (s * 0.19, 0.06), (s * 0.20, 0.15), (s * 0.05, 0.17)], -0.055, 0.045, "#FFB79F", bev=0.018)
    g.ball(0, -0.005, 0.10, (0.085, 0.075, 0.095), "#FF9C82", n=9, rings=6, rough=0)
    g.b(0, 0.0, 0, 0.40, 0.24, 0.05, SAND, r=0.02)
