# SPDX-License-Identifier: Apache-2.0
"""The house, what stands in it, and lights of all kinds."""
from things_food import coin_up
from things_kit import *  # noqa: F403


@thing("table")
def table(g):
    g.b(0, 0, 0.46, 1.0, 0.62, 0.065, "#C68A4C", r=0.02, kind=WOOD, relief="woodx")
    for x in (-0.42, 0.42):
        for y in (-0.24, 0.24):
            g.rod([(x, y, 0), (x * 0.98, y * 0.98, 0.10), (x * 0.96, y * 0.96, 0.47)], [0.028, 0.040, 0.046], TIMBER, n=7, kind=WOOD)
    g.b(0, 0, 0.40, 0.84, 0.48, 0.07, "#8F5B2C", r=0.012, kind=WOOD)
    g.b(0, 0, 0.523, 0.30, 0.66, 0.012, CORAL, r=0.004)
    g.b(0, -0.325, 0.40, 0.30, 0.012, 0.13, CORAL, r=0.004)
    for x in (-0.11, 0.11):
        g.b(x, 0, 0.528, 0.03, 0.668, 0.012, WHITE, r=0.003)
        g.b(x, -0.330, 0.402, 0.03, 0.012, 0.13, WHITE, r=0.003)


@thing("chair")
def chair(g):
    with g.at(rz=0.45):
        for x in (-0.21, 0.21):
            g.rod([(x, -0.20, 0), (x, -0.19, 0.42)], 0.034, TIMBER, n=7, kind=WOOD)
            g.rod([(x, 0.22, 0), (x, 0.20, 0.42), (x * 1.03, 0.27, 0.98)], [0.034, 0.036, 0.030], TIMBER, n=7, kind=WOOD)
            g.rod([(x, -0.19, 0.18), (x, 0.21, 0.18)], 0.020, "#8F5B2C", n=5, kind=WOOD)
        g.b(0, 0.0, 0.40, 0.52, 0.50, 0.06, "#C68A4C", r=0.025, kind=WOOD)
        g.b(0, -0.01, 0.455, 0.46, 0.43, 0.06, CORAL, r=0.03)
        for z, h in ((0.80, 0.14), (0.62, 0.09)):
            with g.at(0, 0.19 + (z - 0.42) * 0.125, z, rx=-0.12):
                g.b(0, 0, 0, 0.44, 0.035, h, "#C68A4C", r=0.015, kind=WOOD)


@thing("sofa")
def sofa(g):
    c, d = SEA, "#5CC4BC"
    g.b(0, 0.02, 0.07, 1.0, 0.42, 0.20, c, r=0.05)
    g.b(0, 0.17, 0.14, 0.94, 0.17, 0.46, c, r=0.07)
    for s in (-1, 1):
        g.b(s * 0.43, 0.0, 0.07, 0.17, 0.46, 0.36, c, r=0.07)
        g.b(s * 0.175, -0.04, 0.25, 0.335, 0.34, 0.12, d, r=0.045)
        with g.at(s * 0.175, 0.085, 0.36, rx=-0.15):
            g.b(0, 0, 0, 0.33, 0.11, 0.24, d, r=0.05)
        for y in (-0.15, 0.17):
            g.rod([(s * 0.42, y, 0), (s * 0.42, y, 0.08)], [0.022, 0.034], TIMBER, n=6)
    with g.at(-0.22, -0.05, 0.37, rx=-0.45, ry=0.2):
        g.b(0, 0, 0, 0.21, 0.08, 0.20, SUNNY, r=0.038)
    with g.at(0.26, -0.04, 0.37, rx=-0.45, ry=-0.15):
        g.b(0, 0, 0, 0.18, 0.075, 0.18, CORAL, r=0.035)


@thing("bed")
def bed(g):
    with g.at(rz=0.55):
        g.b(-0.52, 0, 0, 0.06, 0.58, 0.50, "#9A6233", r=0.03, kind=WOOD)
        g.b(0.52, 0, 0, 0.055, 0.58, 0.30, "#9A6233", r=0.03, kind=WOOD)
        g.b(0, 0, 0.10, 1.02, 0.54, 0.10, TIMBER, r=0.02, kind=WOOD)
        g.b(0, 0, 0.18, 1.0, 0.54, 0.11, WHITE, r=0.045)
        with g.at(-0.36, 0, 0.275, ry=-0.12):
            g.b(0, 0, 0, 0.23, 0.42, 0.11, "#FFFFFF", r=0.05)
        g.b(0.145, 0, 0.17, 0.70, 0.60, 0.17, BLUE, r=0.06)
        g.b(-0.17, 0, 0.19, 0.13, 0.605, 0.165, "#BCD0F2", r=0.05)
        for x in (0.05, 0.22, 0.39):
            for y in (-0.17, 0.0, 0.17):
                g.ball(x, y, 0.338, (0.032, 0.032, 0.014), SUNNY, n=6, rings=3, rough=0)


@thing("lamp")
def lamp(g):
    g.lathe([(0.20, 0), (0.205, 0.03), (0.17, 0.05), (0.06, 0.07), (0.05, 0.10), (0.14, 0.20), (0.15, 0.30), (0.06, 0.41), (0.035, 0.47), (0.035, 0.56)], [TIMBER, TIMBER, TIMBER, CORAL, CORAL, CORAL, CORAL, CORAL, SUNNY], n=18, caps=False, kind=GLAZE)
    g.lathe([(0.37, 0.52), (0.375, 0.545), (0.215, 0.93), (0.205, 0.95), (0.20, 0.93), (0.35, 0.54)], ["#E8A632", "#FFD873", "#E8A632", "#FFF0C0", "#FFF0C0"], n=20, caps=False, glow=0.8)
    g.lathe([(0.32, 0.60), (0.0, 0.60)], "#FFF0C0", n=14, caps=False, glow=1.0)
    g.rod([(0.13, -0.06, 0.56), (0.13, -0.06, 0.42)], 0.007, STEEL, n=4)
    g.ball(0.13, -0.06, 0.40, 0.022, SUNNY, n=6, rings=4, rough=0)


@thing("light")
def light(g):
    """A bulb: light itself, not the lamp."""
    g.base(0.24, 0.06)
    side = [(0.115, 0.185), (0.14, 0.27), (0.24, 0.42), (0.285, 0.58), (0.24, 0.74), (0.13, 0.84), (0, 0.87)]
    with g.at(0, 0, 0.05):
        g.lathe([(0.10, 0.0), (0.125, 0.02), (0.11, 0.05), (0.13, 0.075), (0.115, 0.105), (0.13, 0.13), (0.115, 0.16), (0.12, 0.19)], STEEL, n=14, caps=False, kind=METAL)
        first = len(g.v)
        with g.firm():
            g.lathe(side, "#FFE27A", n=20, caps=False, whole=True, kind=GLASS, glow=1.0)
        # Brightest round the wire, amber towards the edge.
        v = g.v[first]
        near = np.exp(-(np.hypot(v[:, 0], v[:, 2] - 0.05 - 0.55) / 0.20) ** 2)[:, None] * (v[:, 1:2] < 0.05)
        g.c[first] = lin("#F5A623") + (lin("#FFF6C0") - lin("#F5A623")) * near
        z = [0.20, 0.36, 0.50, 0.60, 0.50, 0.60, 0.50, 0.60, 0.50, 0.36, 0.20]
        x = [-0.045, -0.07, -0.105, -0.07, -0.035, 0.0, 0.035, 0.07, 0.105, 0.07, 0.045]
        r = np.interp(z, [q[1] for q in side], [q[0] for q in side])
        with g.firm():
            g.rod([(a, -math.sqrt(q * q - a * a) - 0.002, b) for a, b, q in zip(x, z, r)], 0.012, "#D9541E", n=4, glow=1.0)
        g.gleam(side, -42, 20, 0.46, 0.76, glow=0.6)
        for i in range(7):
            a = PI * i / 6
            r0, r1 = 0.36, 0.49
            g.rod([(r0 * math.cos(a), 0, 0.58 + r0 * math.sin(a)), (r1 * math.cos(a), 0, 0.58 + r1 * math.sin(a))], [0.022, 0.034], SUNNY, n=6, glow=1.0)


@thing("candle")
def candle(g):
    g.lathe([(0.32, 0), (0.33, 0.02), (0.30, 0.05), (0.38, 0.09), (0.36, 0.105), (0.18, 0.07), (0, 0.065)], SUNNY, n=18, caps=False, kind=METAL)
    g.rod(arc(0.40, 0.09, 0.085, 130, -130, 8), 0.022, SUNNY, n=6, kind=METAL)
    g.lathe([(0.15, 0.06), (0.15, 0.62), (0.135, 0.645), (0.10, 0.62), (0, 0.615)], WHITE, n=16, caps=False)
    for a, l in ((-1.9, 0.20), (-1.1, 0.12), (-2.8, 0.13), (-0.2, 0.17), (1.2, 0.16)):
        g.ball(0.15 * math.cos(a), 0.15 * math.sin(a), 0.62 - l / 2, (0.038, 0.038, l / 1.7), WHITE, n=7, rings=5, rough=0)
    g.rod([(0, 0, 0.61), (0.01, 0, 0.69)], 0.011, INK, n=4)
    g.lathe([(0, 0.66), (0.06, 0.71), (0.075, 0.77), (0.045, 0.87), (0, 0.98)], "#FF9A2E", n=12, caps=False, glow=1.0)
    g.ball(0, -0.045, 0.755, (0.035, 0.035, 0.055), "#FFE68A", n=8, rings=5, rough=0, glow=1.0)


@thing("lantern")
def lantern(g):
    """A festival lantern of paper, on its string, with its light on."""
    g.base(0.24, 0.05)
    g.rod(smooth([(0.22, 0.05, 0.04), (0.35, 0.06, 0.45), (0.27, 0.03, 0.92), (0.05, 0, 1.01), (0, 0, 0.97)], 11), 0.022, TIMBER, n=6)
    g.rod([(0, 0, 0.98), (0, 0, 0.86)], 0.009, INK, n=4)
    first = len(g.v)
    with g.firm():
        k = 7
        for i in range(k):
            # Paper between two hoops, each a little full.
            z = [0.28 + 0.54 * (i + t) / k for t in (0, 0.5, 1)]
            r = [0.11 + 0.20 * math.sin(PI * (0.05 + 0.90 * (i + t) / k)) ** 0.7 for t in (0, 0.5, 1)]
            g.lathe([(r[0] - 0.010, z[0]), (r[1] + 0.010, z[1]), (r[2] - 0.010, z[2])], CORAL, n=18, caps=False, whole=True, glow=0.8)
    mid, low = lin("#FF9A4A"), lin("#E2432F")

    def paint(v, c):
        k = np.exp(-((v[:, 2:3] - 0.55) / 0.13) ** 2)
        c = low + (mid - low) * k
        rib = np.abs((v[:, 2:3] - 0.28) / 0.54 * 7 % 1 - 0.5) > 0.4
        return np.where(rib, c * lin("#E8A890"), c)
    g.shaded(first, paint)
    for z in (0.245, 0.80):
        g.lathe([(0.115, z), (0.135, z + 0.01), (0.135, z + 0.045), (0.10, z + 0.055), (0, z + 0.055)], INK, n=14, caps=False)
    g.deck(circle(0.12, 12), 0.24, 0.252, INK)
    g.ball(0, 0, 0.215, 0.030, SUNNY, n=7, rings=4, rough=0)
    g.cone(0, 0, 0.075, 0.048, 0.125, CORAL, n=8, tip=0.018)


@thing("matches")
def matches(g):
    with g.at(rz=0.28):
        g.b(0, 0, 0, 0.72, 0.40, 0.22, BLUE, r=0.02)
        g.b(0, -0.205, 0.03, 0.66, 0.01, 0.16, "#6E3E28", r=0.003)
        g.b(-0.17, 0, 0.02, 0.72, 0.36, 0.18, "#D9A872", r=0.015)
        g.b(-0.44, 0, 0.12, 0.14, 0.32, 0.09, "#8F6238", r=0.005)
        with g.at(0, 0, 0.222):
            g.deck(circle(0.14, 14, 0.06, 0), -0.01, 0.012, SUNNY, hidden=True)
            g.deck([(0.06, -0.10), (0.12, -0.05), (0.11, 0.02), (0.06, 0.10), (0.03, 0.03), (0.0, -0.03)], 0.0, 0.026, CORAL, bev=0.008, hidden=True)
        for i in range(5):
            y = -0.12 + 0.06 * i
            g.b(-0.47, y, 0.185, 0.16, 0.026, 0.026, "#F0D8A8", r=0.006)
            g.ball(-0.555, y, 0.20, (0.035, 0.026, 0.026), RED, n=7, rings=4, rough=0)
    for x, y, a, z in ((0.05, -0.36, 0.25, 0.018), (-0.10, -0.42, -0.18, 0.018)):
        with g.at(x, y, z, rz=a):
            g.b(0, 0, -0.018, 0.46, 0.036, 0.036, "#F0D8A8", r=0.008)
            g.ball(-0.25, 0, 0.004, (0.05, 0.034, 0.032), RED, n=8, rings=5, rough=0)


# The house and its parts ---------------------------------------------------------------------------------

@thing("house")
def house(g):
    g.deck(rect(1.0, 0.80, 0.14, k=4), 0, 0.05, LEAF, bev=0.02)
    with g.at(0, 0.05, 0.045):
        g.walls(0.66, 0.50, 0.42, "#FFE3A6")
        g.gable(0.66, 0.50, 0.42, 0.32, CORAL, "#FFE3A6")
        g.gate(0, -0.25, 0, 0.17, 0.30, SEA, arch=True)
        for x in (-0.22, 0.22):
            g.pane(x, -0.255, 0.16, 0.14, 0.15)
        g.pane(0, -0.255, 0.46, 0.12, 0.12)
        g.b(0.19, 0.10, 0.55, 0.11, 0.11, 0.28, TERRA, r=0.02)
        g.b(0.19, 0.10, 0.80, 0.14, 0.14, 0.04, "#8F4A30", r=0.012)
    for x, y in ((-0.40, -0.20), (0.40, -0.22), (0.43, 0.02)):
        g.ball(x, y, 0.11, (0.08, 0.08, 0.075), GREEN, n=8, rings=5, rough=0.15)
    g.deck([(-0.05, -0.39), (0.07, -0.39), (0.05, -0.20), (-0.05, -0.20)], 0.045, 0.058, SAND, bev=0.005, hidden=True)


@thing("door")
def door(g):
    g.b(0, 0.02, 0, 0.66, 0.34, 0.06, STONE, r=0.02)
    g.b(0, 0.05, 0.05, 0.60, 0.13, 0.98, WHITE, r=0.02, kind=WOOD)
    g.b(0, -0.022, 0.06, 0.47, 0.04, 0.90, CORAL, r=0.012, kind=WOOD)
    for x in (-0.105, 0.105):
        g.b(x, -0.048, 0.12, 0.15, 0.02, 0.33, "#D9492F", r=0.012, kind=WOOD)
        g.b(x, -0.048, 0.51, 0.15, 0.02, 0.17, "#D9492F", r=0.012, kind=WOOD)
    g.plate([(0.18 * math.cos(a), 0.74 + 0.16 * math.sin(a)) for a in np.linspace(0, PI, 9)], -0.056, -0.02, "#FFE08A", bev=0.008, hidden=True, kind=GLASS, glow=0.5)
    g.rod([(0, -0.06, 0.74), (0, -0.06, 0.90)], 0.010, WHITE, n=4)
    g.ball(0.185, -0.075, 0.48, 0.036, SUNNY, n=9, rings=5, rough=0, kind=METAL)
    g.b(0, -0.045, 0.485, 0.11, 0.015, 0.035, SUNNY, r=0.006, kind=METAL)
    g.b(0, -0.10, 0.058, 0.36, 0.10, 0.014, SEA, r=0.005)


@thing("window")
def window(g):
    g.b(0, 0.03, 0.10, 0.62, 0.10, 0.74, WHITE, r=0.02, kind=WOOD)
    g.b(0, -0.025, 0.15, 0.52, 0.02, 0.64, "#8FD0E6", r=0.005, kind=GLASS, glow=0.5)
    g.b(0, -0.035, 0.15, 0.035, 0.03, 0.64, WHITE, r=0.008, kind=WOOD)
    g.b(0, -0.035, 0.455, 0.52, 0.03, 0.035, WHITE, r=0.008, kind=WOOD)
    for s in (-1, 1):
        with g.at(s * 0.31, -0.01, 0.13, rz=s * 0.35):
            g.b(s * 0.115, 0, 0, 0.23, 0.035, 0.68, SEA, r=0.012, kind=WOOD)
            for i in range(6):
                with g.at(s * 0.115, -0.018, 0.06 + 0.10 * i, rx=0.5):
                    g.b(0, 0, 0, 0.17, 0.022, 0.065, DEEP, r=0.006, kind=WOOD)
    g.b(0, -0.05, 0.04, 0.72, 0.20, 0.06, TIMBER, r=0.02, kind=WOOD)
    g.b(0, -0.08, 0.10, 0.50, 0.12, 0.09, TERRA, r=0.02)
    for i in range(6):
        x = -0.20 + 0.08 * i
        g.ball(x, -0.08, 0.205, (0.055, 0.055, 0.045), GREEN, n=6, rings=4, rough=0.15)
        g.ball(x + 0.01, -0.12, 0.235, 0.034, (CORAL, SUNNY, "#F59AAE")[i % 3], n=6, rings=4, rough=0)
    g.b(0, 0.03, 0.0, 0.40, 0.20, 0.05, TIMBER, r=0.015, kind=WOOD)


@thing("stairs")
def stairs(g):
    n = 5
    for i in range(n):
        x = -0.40 + 0.20 * i
        g.b(x, 0, 0, 0.20, 0.42, 0.15 * (i + 1) - 0.03, "#E7D3B0", r=0.008)
        g.b(x - 0.01, 0, 0.15 * (i + 1) - 0.035, 0.235, 0.45, 0.04, TIMBER, r=0.012, kind=WOOD)
    y = 0.19
    for i in range(n):
        x = -0.40 + 0.20 * i
        g.rod([(x, y, 0.15 * (i + 1)), (x, y, 0.15 * (i + 1) + 0.27)], 0.016, WHITE, n=5)
    g.rod([(-0.50, y, 0.35), (-0.40, y, 0.43), (0.40, y, 1.03), (0.48, y, 1.05)], 0.030, SEA, n=7, kind=WOOD)
    g.ball(-0.51, y, 0.34, 0.045, SUNNY, n=8, rings=5, rough=0)


@thing("fridge")
def fridge(g):
    c = "#A9DDE3"
    g.b(0, 0, 0.04, 0.50, 0.42, 0.92, c, r=0.06, kind=GLAZE)
    g.b(0, -0.215, 0.07, 0.46, 0.05, 0.55, "#C4E9EC", r=0.03, kind=GLAZE)
    g.b(0, -0.215, 0.66, 0.46, 0.05, 0.27, "#C4E9EC", r=0.03, kind=GLAZE)
    for z, h in ((0.36, 0.20), (0.70, 0.13)):
        g.rod(smooth([(-0.17, -0.235, z), (-0.17, -0.285, z + 0.03), (-0.17, -0.285, z + h - 0.03), (-0.17, -0.235, z + h)], 7), 0.018, STEEL, n=6, kind=METAL)
    for x in (-0.18, 0.18):
        for y in (-0.14, 0.14):
            g.cyl(x, y, 0, 0.03, 0.05, INK, n=7, bev=0.005)
    with g.at(0.08, -0.245, 0.44):
        g.plate(rect(0.15, 0.13, 0.005), -0.012, 0.01, WHITE, hidden=True)
        g.plate([(-0.055, -0.045), (0.055, -0.045), (0.0, 0.03)], -0.02, 0, CORAL, bev=0.004, hidden=True)
        g.disc(0, 0.07, -0.024, 0.020, RED, n=7)
    g.plate(star(0.035, 0.016, 5, 0.13, 0.80), -0.262, -0.23, SUNNY, bev=0.006, hidden=True)
    g.ball(-0.02, 0, 0.98, (0.10, 0.09, 0.04), GREEN, n=8, rings=4, rough=0.1)


@thing("shelf")
def shelf(g):
    w = TIMBER
    g.b(0, 0.13, 0, 0.84, 0.03, 0.94, "#7E5029", r=0.01, kind=WOOD)
    for s in (-1, 1):
        g.b(s * 0.42, 0, 0, 0.05, 0.30, 0.96, w, r=0.015, kind=WOOD)
    for z in (0.0, 0.31, 0.62, 0.92):
        g.b(0, 0, z, 0.84, 0.29, 0.045, w, r=0.012, kind=WOOD)
    r = g.rng
    for z, xs in ((0.045, (-0.35, 0.02)), (0.355, (-0.05, 0.36)), (0.665, (-0.35, -0.02))):
        x = xs[0]
        i = 0
        while x < xs[1]:
            t, h = r.uniform(0.045, 0.075), r.uniform(0.17, 0.23)
            g.b(x + t / 2, -0.02, z, t - 0.005, 0.17, h, (CORAL, SUNNY, SEA, BLUE, PLUM, WHITE)[(i + int(z * 10)) % 6], r=0.008)
            x += t
            i += 1
    with g.at(0.22, -0.02, 0.045):
        g.lathe([(0.05, 0), (0.09, 0.06), (0.08, 0.13), (0.045, 0.17), (0.055, 0.20), (0, 0.18)], BLUE, n=10, caps=False, kind=GLAZE)
    g.ball(-0.23, -0.02, 0.44, 0.085, CORAL, n=9, rings=6, rough=0)
    with g.at(0.18, -0.02, 0.665):
        g.cyl(0, 0, 0, 0.055, 0.09, TERRA, n=9, top=0.07)
        for i in range(5):
            g.leaf(0, 0, 0.08, 0.15, 0.06, GREEN, rx=0.5, rz=2 * PI * i / 5)


@thing("mirror")
def mirror(g):
    g.base(0.24, 0.05, TIMBER)
    g.rod([(0, 0.02, 0.04), (0, 0.02, 0.18)], 0.03, SUNNY, n=7, kind=METAL)
    with g.lean(6, 0, 0, 0.16):
        with g.facing(0, 0, 0.40):
            with g.at(s=(0.78, 1, 1)):
                g.lathe([(0.36, -0.03), (0.40, -0.01), (0.40, 0.03), (0.36, 0.055), (0.325, 0.03)], SUNNY, n=24, caps=False, kind=METAL)
                first = len(g.v)
                with g.firm():
                    g.lathe([(0.33, 0.022), (0.22, 0.022), (0.11, 0.022), (0, 0.022)], "#A7D4E0", n=24, caps=False, whole=True, kind=GLASS)
                # The sky above and the room below, as a mirror has them.
                v = g.v[first]
                k = np.clip((v[:, 2:3] - v[:, 2].min()) / np.ptp(v[:, 2]) + 0.35 * v[:, 0:1], 0, 1)
                g.c[first] = lin("#3F86B8") + (lin("#C6EEF6") - lin("#3F86B8")) * k ** 1.3
                g.lathe([(0.37, -0.03), (0, -0.03)], TIMBER, n=16, caps=False)
        for x, z, h in ((-0.115, 0.46, 0.20), (0.0, 0.40, 0.40)):
            g.plate([(x - h * 0.33, z - h / 2), (x - h * 0.33 + (0.035 if h < 0.3 else 0.085), z - h / 2), (x + h * 0.33 + (0.035 if h < 0.3 else 0.085), z + h / 2), (x + h * 0.33, z + h / 2)], -0.032, -0.02, WHITE, bev=0.003, hidden=True, kind=GLASS)
        g.ball(0, 0, 0.83, (0.06, 0.03, 0.05), SUNNY, n=8, rings=5, rough=0, kind=METAL)
        for s in (-1, 1):
            g.ball(s * 0.08, 0, 0.80, (0.055, 0.025, 0.035), SUNNY, n=8, rings=4, rough=0, kind=METAL)


@thing("picture")
def picture(g):
    g.easel(0.55)
    with g.lean(13, 0, 0, 0.06):
        w, h = 0.94, 0.72
        for z in (0, h - 0.09):
            g.b(0, 0, z, w, 0.09, 0.09, GOLD, r=0.03, kind=METAL)
        for s in (-1, 1):
            g.b(s * (w / 2 - 0.045), 0, 0, 0.09, 0.09, h, GOLD, r=0.03, kind=METAL)
        g.plate(rect(w - 0.14, h - 0.14, 0, 0, h / 2), -0.01, 0.03, "#FFC49A")
        g.disc(-0.14, 0.44, -0.020, 0.085, "#FFF0B8", n=14)
        g.plate([(-0.10, 0.25), (0.40, 0.25), (0.40, 0.34), (0.27, 0.44), (0.17, 0.55), (0.06, 0.40)], -0.024, 0.0, PLUM, bev=0.005, hidden=True)
        g.plate(rect(w - 0.14, 0.20, 0, 0, 0.17), -0.032, 0, SEA, bev=0.005, hidden=True)
        for x, z in ((-0.25, 0.20), (0.05, 0.16), (0.24, 0.21), (-0.12, 0.12)):
            g.plate(rect(0.13, 0.018, 0, x, z), -0.042, -0.02, "#8FDAD3", bev=0.004, hidden=True)
        g.plate([(-0.28, 0.17), (-0.12, 0.17), (-0.15, 0.13), (-0.25, 0.13)], -0.046, -0.02, CORAL, bev=0.004, hidden=True)
        g.plate([(-0.20, 0.18), (-0.13, 0.18), (-0.20, 0.31)], -0.044, -0.02, WHITE, bev=0.004, hidden=True)


@thing("towel")
def towel(g):
    for s in (-1, 1):
        g.rod([(s * 0.40, 0.0, 0.03), (s * 0.40, 0.0, 0.84)], 0.024, TIMBER, n=6, kind=WOOD)
        g.b(s * 0.40, 0, 0, 0.08, 0.36, 0.045, TIMBER, r=0.015, kind=WOOD)
        g.ball(s * 0.40, 0, 0.86, 0.036, SUNNY, n=7, rings=5, rough=0)
    g.rod([(-0.40, 0, 0.80), (0.40, 0, 0.80)], 0.020, TIMBER, n=6, kind=WOOD)
    def cloth(u, v, side=1, lift=0.0):
        x = (u - 0.5) * 0.60
        s = v * 1.24 - 0.66
        r = 0.035 + lift
        fold = 0.018 * math.sin(u * 15) * min(abs(s) * 2.5, 1)
        if abs(s) < 0.05:
            a = s / 0.05 * PI / 2
            return (x, r * math.sin(a), 0.80 + r * math.cos(a))
        q = 1 if s > 0 else -1
        return (x, q * r + fold, 0.80 - (abs(s) - 0.05))
    # Two bands of another colour are woven in near the hem.
    for vs, c in (((0, 0.056), SEA), ((0.056, 0.129), SUNNY), ((0.129, 0.169), SEA), ((0.169, 0.202), SUNNY), ((0.202, 0.32, 0.45, 0.49, 0.51, 0.532, 0.555, 0.575, 0.75, 1.0), SEA)):
        g.grid(cloth, 14, np.array(vs), "#4DBDB4" if c == SEA else c)
    g.grid(lambda u, v: cloth(u, v, lift=-0.014), 14, 14, "#2E8F88", flip=True)
    for i in range(12):
        x = -0.285 + 0.57 * i / 11
        g.rod([(x, -0.035 + 0.018 * math.sin((x / 0.6 + 0.5) * 15), 0.20), (x, -0.04 + 0.018 * math.sin((x / 0.6 + 0.5) * 15), 0.14)], 0.013, WHITE, n=4)


@thing("key")
def key(g):
    g.b(0, 0.13, 0, 0.26, 0.10, 0.14, TIMBER, r=0.03, kind=WOOD)
    with g.lean(30, 0, -0.10, 0.0, rz=0.0):
        with g.at(0, 0, 0.02, ry=0.45):
            with g.facing(0, 0, 0.70):
                g.rod([(0.145 * math.cos(2 * PI * i / 16), 0.145 * math.sin(2 * PI * i / 16), 0) for i in range(16)], 0.050, GOLD, n=7, closed=True, kind=METAL)
            g.rod([(0, 0, 0.55), (0, 0, 0.02)], 0.045, GOLD, n=9, kind=METAL)
            g.lathe([(0.045, 0.49), (0.068, 0.50), (0.068, 0.54), (0.045, 0.55)], GOLD, n=10, kind=METAL)
            for z, w in ((0.05, 0.15), (0.16, 0.12)):
                g.b(w / 2 + 0.02, 0, z, w, 0.05, 0.07, GOLD, r=0.012, kind=METAL)
            g.b(0.055, 0, 0.05, 0.06, 0.05, 0.18, GOLD, r=0.012, kind=METAL)


@thing("soap")
def soap(g):
    g.dish(0.50, SEA, ry=0.34)
    with g.at(0, 0, 0.07, rz=0.12):
        g.deck(rect(0.64, 0.36, 0.16, k=6), 0, 0.19, "#F59AB2", bev=0.055)
        g.deck(rect(0.42, 0.20, 0.09, k=5), 0.17, 0.198, "#E87F9C", bev=0.008, hidden=True)
        g.deck(star(0.075, 0.04, 6), 0.19, 0.210, "#F9BBCB", bev=0.008, hidden=True)
    for x, y, z, r in ((0.24, -0.14, 0.17, 0.085), (0.33, -0.05, 0.13, 0.06), (0.14, -0.20, 0.13, 0.055), (-0.24, -0.17, 0.12, 0.05), (0.27, -0.03, 0.29, 0.07), (0.20, 0.03, 0.42, 0.05), (0.33, -0.02, 0.44, 0.04)):
        g.ball(x, y, z, r, "#D9F1F6", n=9, rings=6, rough=0, kind=GLASS)
        g.bead(x - r * 0.4, y - r * 0.75, z + r * 0.45, r * 0.2, WHITE)


def clock_face(g, r, y, hands=((60, 0.52), (-30, 0.75)), rim=SEA, face=WHITE):
    """A dial that looks at the viewer, its middle at the origin. hands: degrees from the top, length."""
    with g.facing(0, 0, 0):
        g.lathe([(r * 0.92, -y), (r, -y + 0.02), (r, y - 0.02), (r * 0.95, y), (r * 0.84, y), (r * 0.82, y - 0.025)], rim, n=22, caps=False, kind=GLAZE)
        g.lathe([(r * 0.84, y - 0.022), (0, y - 0.018)], face, n=22, caps=False)
        g.lathe([(r * 0.93, -y), (0, -y)], rim, n=16, caps=False)
    for i in range(12):
        a = 2 * PI * i / 12
        k = 1.0 if i % 3 == 0 else 0.55
        with g.at(r * 0.70 * math.sin(a), -y + 0.012, r * 0.70 * math.cos(a), ry=a):
            g.b(0, 0, -r * 0.075 * k, r * 0.085 * k, 0.014, r * 0.15 * k, INK if k == 1 else STONE, r=0.004)
    for (a, l), c, w in zip(hands, (INK, CORAL), (0.095, 0.07)):
        with g.at(0, -y + 0.0, 0, ry=math.radians(a)):
            g.b(0, 0, -r * 0.10, r * w, 0.018, r * l, c, r=0.006)
    g.ball(0, -y - 0.005, 0, (r * 0.09, 0.02, r * 0.09), SUNNY, n=8, rings=4, rough=0)


@thing("clock")
def clock(g):
    g.b(0, 0, 0, 0.62, 0.26, 0.07, TIMBER, r=0.02, kind=WOOD)
    g.b(0, 0, 0.06, 0.52, 0.20, 0.12, "#C68A4C", r=0.03, kind=WOOD)
    with g.at(0, 0, 0.53):
        clock_face(g, 0.40, 0.09, ((50, 0.44), (-60, 0.66)))
    for s in (-1, 1):
        g.ball(s * 0.27, 0, 0.20, (0.07, 0.07, 0.07), SUNNY, n=8, rings=5, rough=0)


@thing("alarm-clock")
def alarm_clock(g):
    for s in (-1, 1):
        g.rod([(s * 0.18, 0, 0.20), (s * 0.29, 0, 0.0)], [0.045, 0.036], STEEL, n=7, kind=METAL)
        with g.at(s * 0.21, 0, 0.77, ry=s * 0.55):
            g.lathe([(0.155, -0.02), (0.165, 0.0), (0.13, 0.09), (0.05, 0.13), (0, 0.135)], SUNNY, n=14, kind=METAL)
            g.ball(0, 0, 0.14, 0.024, STEEL, n=6, rings=4, rough=0, kind=METAL)
            g.rod([(0, 0, -0.10), (0, 0, 0)], 0.018, STEEL, n=5, kind=METAL)
    g.rod(smooth([(-0.11, 0, 0.80), (-0.10, 0, 0.99), (0, 0, 1.04), (0.10, 0, 0.99), (0.11, 0, 0.80)], 9), 0.018, STEEL, n=5, kind=METAL)
    g.rod([(0, 0, 0.78), (0, 0, 0.88)], 0.013, STEEL, n=5, kind=METAL)
    g.b(0, 0, 0.86, 0.09, 0.05, 0.05, CORAL, r=0.015)
    with g.at(0, 0, 0.45):
        clock_face(g, 0.36, 0.11, ((-60, 0.46), (0, 0.64)), rim=CORAL)


@thing("toilet")
def toilet(g):
    c = "#EEF3F6"
    with g.at(rz=0.42):
        g.b(0, 0.27, 0.36, 0.48, 0.20, 0.42, c, r=0.045, kind=GLAZE)
        g.b(0, 0.27, 0.77, 0.52, 0.23, 0.055, c, r=0.02, kind=GLAZE)
        g.ball(0, 0.27, 0.835, (0.05, 0.05, 0.022), SUNNY, n=9, rings=4, rough=0, kind=METAL)
        with g.at(0, -0.04, 0, s=(1, 1.22, 1)):
            g.lathe([(0.155, 0), (0.165, 0.03), (0.13, 0.12), (0.14, 0.22), (0.225, 0.36), (0.24, 0.42)], c, n=18, caps=False, kind=GLAZE)
            g.lathe([(0.25, 0.41), (0.262, 0.43), (0.25, 0.455), (0.17, 0.455), (0.155, 0.43)], SEA, n=20, caps=False, kind=GLAZE)
            g.lathe([(0.165, 0.44), (0.12, 0.35), (0, 0.33)], [c, "#9FD4E6"], n=16, caps=False, kind=GLASS)
        with g.at(0, 0.165, 0.45, rx=-0.16):
            g.plate(circle(0.235, 18, 0, 0.23, ry=0.24), -0.025, 0.02, SEA, bev=0.015, kind=GLAZE)
        with g.at(0.37, 0.10, 0.0):
            g.rod([(0, 0, 0), (0, 0, 0.40)], 0.016, TIMBER, n=5)
            g.cyl(0, 0, 0, 0.09, 0.03, TIMBER, n=10, bev=0.008)
            g.lathe([(0.03, 0.18), (0.085, 0.18), (0.085, 0.33), (0.03, 0.33)], WHITE, n=12)


@thing("gift")
def gift(g):
    with g.at(rz=0.35):
        g.b(0, 0, 0, 0.62, 0.62, 0.42, PLUM, r=0.03)
        g.b(0, 0, 0.40, 0.68, 0.68, 0.13, "#9A5590", r=0.025)
        for w, d in ((0.13, 0.69), (0.69, 0.13)):
            g.b(0, 0, 0.0, w * (1 if w < 0.2 else 0.915), d * (1 if d < 0.2 else 0.915), 0.41, SUNNY, r=0.012)
            g.b(0, 0, 0.40, w, d, 0.142, SUNNY, r=0.012)
        for a in (0.3, 0.3 + PI):
            with g.at(0, 0, 0.54, rz=a):
                p = smooth([(0, 0, 0.02), (0.13, -0.04, 0.16), (0.27, 0, 0.17), (0.25, 0.03, 0.05), (0, 0, 0.02)], 10)
                g.rod(p, [0.02, 0.034, 0.046, 0.05, 0.052, 0.05, 0.048, 0.04, 0.03, 0.02], SUNNY, n=6)
                g.rod(smooth([(0, 0, 0.03), (0.10, 0.16, 0.05), (0.18, 0.27, 0.01)], 5), [0.02, 0.035, 0.036, 0.034, 0.03], "#E3A32F", n=5)
        g.ball(0, 0, 0.58, (0.062, 0.062, 0.052), SUNNY, n=8, rings=5, rough=0)


@thing("ladder")
def ladder(g):
    c = "#C98F4E"
    for s in (-1, 1):
        g.rod([(s * 0.24, -0.22, 0), (s * 0.15, 0.0, 0.98)], 0.034, c, n=6, kind=WOOD)
        g.rod([(s * 0.22, 0.24, 0), (s * 0.13, 0.04, 0.95)], 0.026, "#9A6233", n=6, kind=WOOD)
    for i in range(5):
        t = 0.14 + 0.165 * i
        w = 0.24 - 0.09 * t
        g.b(0, -0.22 + 0.22 * t, t * 0.98 - 0.02, 2 * w + 0.03, 0.10, 0.034, "#E3B677", r=0.010, kind=WOOD)
    g.b(0, 0.02, 0.95, 0.40, 0.20, 0.05, CORAL, r=0.018, kind=WOOD)
    g.rod([(-0.20, 0.10 + 0.05, 0.42), (0.20, 0.10 + 0.05, 0.42)], 0.018, "#9A6233", n=5)


@thing("rope")
def rope(g):
    """A coil of two twisted strands, tied, with its end in front."""
    def strand(points, r, n=6, closed=False):
        """Two strands wound round each other: the points turn on from ring to ring, and every third lies in the groove."""
        p = np.array(points)
        m = len(p)
        ahead = np.roll(p, -1, 0) - np.roll(p, 1, 0)
        if not closed:
            ahead[0], ahead[-1] = p[1] - p[0], p[-1] - p[-2]
        ahead /= np.linalg.norm(ahead, axis=1)[:, None]
        side = np.cross(ahead, (0, 0, 1.0))
        side /= np.maximum(np.linalg.norm(side, axis=1), 1e-6)[:, None]
        over = np.cross(side, ahead)
        v, c = [], []
        for i in range(m):
            for j in range(n):
                a = 2 * PI * (j + 0.5 * i) / n
                groove = j % 3 == 0
                v.append(p[i] + r * (0.80 if groove else 1.10) * (side[i] * math.cos(a) + over[i] * math.sin(a)))
                c.append(lin("#8A5A28" if groove else "#E9C383"))
        f = []
        for i in range(m if closed else m - 1):
            # Round a closed loop the points have turned by half of its rings.
            o, q, on = i * n, (i + 1) % m * n, m // 2 if closed and i == m - 1 else 0
            for j in range(n):
                a, b, d, e = o + j, o + (j + 1) % n, q + (j + on) % n, q + (j + 1 + on) % n
                f += [[a, d, b], [b, d, e]]
        g.add(v, f, np.array(c))
    with g.firm():
        for i, (z, r) in enumerate(((0.065, 0.42), (0.180, 0.40), (0.295, 0.415))):
            strand([(r * math.cos(a), r * math.sin(a) * 0.92, z) for a in np.linspace(0.3 * i, 2 * PI + 0.3 * i, 19)[:-1]], 0.066, closed=True)
        strand(smooth([(0.40, 0.06, 0.385), (0.24, 0.31, 0.40), (-0.12, 0.35, 0.40), (-0.37, 0.12, 0.40), (-0.30, -0.22, 0.40), (-0.02, -0.38, 0.385), (0.24, -0.50, 0.20), (0.42, -0.56, 0.065), (0.62, -0.50, 0.062)], 24), 0.062)
    # The binding and the frayed end.
    with g.at(-0.41 * math.cos(0.5), -0.375 * math.sin(0.5), 0.22, rz=0.5):
        g.b(0, 0, -0.215, 0.18, 0.13, 0.45, CORAL, r=0.05)
    with g.at(0.63, -0.497, 0.062, rz=0.29):
        with g.aside():
            g.lathe([(0.070, -0.03), (0.076, 0.0), (0.070, 0.03)], CORAL, n=9)
            g.lathe([(0.045, 0.02), (0.085, 0.12), (0.03, 0.10)], "#E9C98F", n=8)


@thing("radio")
def radio(g):
    g.b(0, 0, 0.03, 0.90, 0.30, 0.50, CORAL, r=0.07)
    g.b(0, -0.145, 0.07, 0.82, 0.03, 0.42, "#F2D9B4", r=0.02)
    with g.facing(-0.20, -0.155, 0.28):
        g.lathe([(0.175, 0), (0.18, 0.02), (0.15, 0.035), (0.14, 0.015), (0, 0.02)], [TIMBER, TIMBER, TIMBER, "#6B3A26"], n=18, caps=False)
    for i in range(5):
        w = math.sqrt(max(0.135 ** 2 - (0.052 * (i - 2)) ** 2, 0))
        g.rod([(-0.20 - w, -0.182, 0.28 + 0.052 * (i - 2)), (-0.20 + w, -0.182, 0.28 + 0.052 * (i - 2))], 0.010, SUNNY, n=4)
    g.b(0.21, -0.160, 0.33, 0.32, 0.03, 0.11, "#FFF3C4", r=0.012, kind=GLASS, glow=0.8)
    for i in range(7):
        g.b(0.09 + 0.04 * i, -0.176, 0.345, 0.008, 0.008, 0.045 if i % 2 else 0.07, INK, r=0.002)
    g.b(0.24, -0.182, 0.335, 0.014, 0.01, 0.10, RED, r=0.003)
    for x in (0.12, 0.30):
        with g.facing(x, -0.155, 0.19):
            g.lathe([(0.062, 0), (0.062, 0.04), (0.045, 0.055), (0, 0.055)], SUNNY, n=12, caps=False, kind=METAL)
        g.b(x, -0.215, 0.20, 0.012, 0.01, 0.04, INK, r=0.003)
    g.rod(smooth([(-0.36, 0, 0.50), (-0.34, 0, 0.66), (0, 0, 0.69), (0.34, 0, 0.66), (0.36, 0, 0.50)], 11), 0.026, TIMBER, n=6)
    g.rod([(0.36, 0.08, 0.50), (0.54, 0.08, 0.98)], 0.011, STEEL, n=5, kind=METAL)
    g.ball(0.545, 0.08, 0.99, 0.024, CORAL, n=6, rings=4, rough=0)
    for x in (-0.34, 0.34):
        g.b(x, 0, 0, 0.09, 0.22, 0.05, INK, r=0.015)


@thing("television")
def television(g):
    for s in (-1, 1):
        g.rod([(s * 0.26, 0, 0.16), (s * 0.34, 0, 0)], [0.034, 0.024], TIMBER, n=6, kind=WOOD)
        g.rod([(0, 0.02, 0.76), (s * 0.24, 0.02, 1.0)], 0.012, STEEL, n=5, kind=METAL)
        g.ball(s * 0.245, 0.02, 1.005, 0.026, CORAL, n=6, rings=4, rough=0)
    g.b(0, 0.02, 0.14, 0.98, 0.34, 0.60, "#B9793F", r=0.06, kind=WOOD)
    g.b(-0.10, -0.145, 0.19, 0.70, 0.05, 0.50, WHITE, r=0.025)
    g.plate(rect(0.60, 0.40, 0.08, -0.10, 0.44, k=5), -0.185, -0.12, "#7FCBE0", bev=0.02, hidden=True, kind=GLASS, glow=0.6)
    g.plate([(-0.39, 0.26), (0.19, 0.26), (0.19, 0.33), (0.08, 0.42), (-0.05, 0.33), (-0.20, 0.45), (-0.39, 0.32)], -0.196, -0.17, LEAF, bev=0.006, hidden=True)
    g.disc(0.07, 0.54, -0.198, 0.05, SUNNY, n=12)
    for z in (0.58, 0.45):
        with g.facing(0.37, -0.15, z):
            g.lathe([(0.055, 0), (0.055, 0.035), (0.04, 0.05), (0, 0.05)], SUNNY, n=11, caps=False, kind=METAL)
    for i in range(4):
        g.b(0.37, -0.155, 0.23 + 0.035 * i, 0.13, 0.015, 0.014, "#6B3A26", r=0.003)
    g.cyl(0, 0.02, 0.73, 0.06, 0.04, INK, n=9)


@thing("telephone")
def telephone(g):
    c = "#D63F3A"
    prof = [(-0.44, 0.0), (0.44, 0.0), (0.42, 0.12), (0.26, 0.42), (0.16, 0.48), (-0.16, 0.48), (-0.26, 0.42), (-0.42, 0.12)]
    g.plate(prof, -0.24, 0.24, c, bev=0.05, kind=GLAZE)
    with g.at(0, -0.21, 0.20, rx=-0.38):
        with g.facing(0, 0, 0):
            g.lathe([(0.20, -0.02), (0.205, 0.03), (0.18, 0.05), (0.075, 0.05), (0.07, 0.075), (0, 0.08)], [c, WHITE, WHITE, SUNNY, SUNNY], n=20, caps=False, kind=GLAZE)
            for i in range(10):
                a = 2 * PI * i / 12 + 0.8
                with g.at(0.132 * math.cos(a), 0.132 * math.sin(a), 0.045):
                    g.lathe([(0.027, 0), (0.024, 0.008), (0, 0.006)], INK, n=7, caps=False)
    for s in (-1, 1):
        g.b(s * 0.14, 0.02, 0.46, 0.07, 0.20, 0.10, c, r=0.02, kind=GLAZE)
    g.rod(smooth([(-0.40, 0.02, 0.56), (-0.30, 0.02, 0.63), (0, 0.02, 0.67), (0.30, 0.02, 0.63), (0.40, 0.02, 0.56)], 9), [0.08, 0.07, 0.06, 0.055, 0.055, 0.055, 0.06, 0.07, 0.08], "#E8564C", n=9, kind=GLAZE)
    for s in (-1, 1):
        with g.at(s * 0.41, 0.02, 0.53, ry=-s * 0.35):
            g.lathe([(0.09, -0.08), (0.12, -0.06), (0.12, 0.0), (0.07, 0.05)], "#E8564C", n=12, kind=GLAZE)
    p = []
    for i in range(26):
        t = i / 25
        p.append((-0.42 - 0.03 * math.cos(i * 1.9), -0.06 - 0.16 * t + 0.03 * math.sin(i * 1.9), 0.48 - 0.44 * t))
    g.rod(p, 0.013, INK, n=4)


@thing("mobile")
def mobile(g):
    g.easel(0.44)
    with g.lean(17, 0, 0, 0.055):
        g.plate(rect(0.50, 0.94, 0.09, 0, 0.47, k=5), -0.045, 0.045, INK, bev=0.018, kind=GLASS)
        g.plate(rect(0.43, 0.80, 0.03, 0, 0.47), -0.054, 0, "#BFE6EE", bev=0.004, hidden=True, kind=GLASS, glow=0.6)
        g.plate([(-0.17, 0.60), (0.17, 0.60), (0.17, 0.80), (-0.17, 0.80)], -0.066, -0.04, SEA, bev=0.012, hidden=True)
        g.plate([(-0.10, 0.60), (-0.03, 0.60), (-0.12, 0.55)], -0.064, -0.04, SEA, bev=0.003, hidden=True)
        g.lines(-0.12, 0.735, -0.074, (0.24, 0.15), WHITE, gap=0.065, h=0.026)
        for i, c in enumerate((CORAL, SUNNY, PLUM, WHITE, BLUE, SEA)):
            g.plate(circle(0.052, 9, -0.135 + 0.135 * (i % 3), 0.42 - 0.16 * (i // 3)), -0.068, -0.04, c, bev=0.012, hidden=True)
        g.disc(0, 0.045, -0.058, 0.022, STEEL, n=9)
