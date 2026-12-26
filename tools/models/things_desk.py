# SPDX-License-Identifier: Apache-2.0
"""Papers, school things, music, play and small tools. There are no letters or numbers on anything."""
from things_food import coin, coin_up
from things_kit import *  # noqa: F403


@thing("passport")
def passport(g):
    g.easel(0.52)
    with g.lean(17, 0, 0, 0.055, rz=0.0):
        g.plate(rect(0.62, 0.88, 0.05, 0.01, 0.45), -0.01, 0.05, WHITE)
        g.plate(rect(0.66, 0.92, 0.06, 0, 0.46), -0.045, -0.005, "#8E2A3E", bev=0.014)
        g.plate(rect(0.66, 0.92, 0.06, 0, 0.46), 0.045, 0.07, "#8E2A3E", bev=0.010)
        with g.facing(0, -0.052, 0.55):
            for r in (0.19,):
                g.rod([(r * math.cos(2 * PI * i / 18), r * math.sin(2 * PI * i / 18), 0) for i in range(18)], 0.017, SUNNY, n=4, closed=True, kind=METAL)
            g.rod([(0.085 * math.cos(2 * PI * i / 14), 0.19 * math.sin(2 * PI * i / 14), 0) for i in range(14)], 0.013, SUNNY, n=4, closed=True, kind=METAL)
            for q in (-0.095, 0.0, 0.095):
                w = math.sqrt(0.19 ** 2 - q * q)
                g.rod([(-w, q, 0), (w, q, 0)], 0.012, SUNNY, n=4, kind=METAL)
            g.rod([(0, -0.19, 0), (0, 0.19, 0)], 0.012, SUNNY, n=4, kind=METAL)
        g.plate(rect(0.36, 0.045, 0, 0, 0.235), -0.056, -0.03, SUNNY, bev=0.006, hidden=True, kind=METAL)
        g.plate(rect(0.22, 0.040, 0, 0, 0.145), -0.056, -0.03, SUNNY, bev=0.006, hidden=True, kind=METAL)


@thing("letter")
def letter(g):
    g.easel(0.6)
    with g.lean(16, 0, 0, 0.055):
        g.plate(rect(0.74, 0.62, 0.01, 0, 0.45), -0.015, 0.012, WHITE)
        g.lines(-0.28, 0.69, -0.026, (0.30, 0.52, 0.44), BLUE, gap=0.085, h=0.03)
        kraft = "#E3B47C"
        g.plate([(-0.45, 0), (0.45, 0), (0.45, 0.54), (-0.45, 0.54)], 0.012, 0.045, mix(kraft, BROWN, 0.3))
        g.plate([(-0.45, 0), (0.45, 0), (0.45, 0.52), (0.03, 0.235), (-0.03, 0.235), (-0.45, 0.52)], -0.045, 0.012, kraft, bev=0.008)
        g.rod([(-0.43, -0.050, 0.02), (-0.06, -0.050, 0.265), (0, -0.050, 0.29), (0.06, -0.050, 0.265), (0.43, -0.050, 0.02)], 0.011, "#B98548", n=4)
        with g.facing(0, -0.045, 0.245):
            g.lathe([(0.085, 0), (0.09, 0.015), (0.065, 0.03), (0.055, 0.02), (0, 0.022)], CORAL, n=13, caps=False, kind=GLAZE)
        g.ball(0, -0.068, 0.245, (0.030, 0.012, 0.030), "#C8402A", n=7, rings=3, rough=0)


@thing("pen")
def pen(g):
    with g.at(0, 0, 0.0, rz=-0.35):
        g.b(-0.22, 0, 0, 0.12, 0.24, 0.17, TIMBER, r=0.03, kind=WOOD)
        g.b(0.30, 0, 0, 0.12, 0.24, 0.06, TIMBER, r=0.02, kind=WOOD)
        with g.at(0, 0, 0.17, ry=0.20):
            with g.aside(0, 0, 0):
                g.lathe([(0.055, -0.52), (0.072, -0.50), (0.075, -0.10), (0.082, -0.09), (0.082, -0.05), (0.075, -0.04)], [CORAL, CORAL, CORAL, SUNNY, SUNNY], n=14, kind=GLAZE)
                g.lathe([(0.066, -0.04), (0.068, 0.16), (0.050, 0.32), (0.030, 0.34), (0.026, 0.42), (0.004, 0.52)], [SEA, SEA, SEA, SUNNY, STEEL], n=14, caps=False, kind=GLAZE)
            g.rod(smooth([(-0.49, 0, 0.07), (-0.46, 0, 0.115), (-0.30, 0, 0.12), (-0.14, 0, 0.085)], 6), [0.016, 0.018, 0.018, 0.018, 0.02, 0.024], SUNNY, n=5, kind=METAL)
    g.rod(smooth([(0.44, -0.24, 0.012), (0.34, -0.34, 0.012), (0.22, -0.26, 0.012), (0.12, -0.38, 0.012), (0.0, -0.29, 0.012), (-0.12, -0.38, 0.012), (-0.24, -0.32, 0.012)], 20), 0.016, BLUE, n=5)


@thing("pencil")
def pencil(g):
    with g.at(0, 0, 0, rz=-0.35):
        g.b(-0.20, 0, 0, 0.12, 0.24, 0.17, SEA, r=0.03)
        g.b(0.28, 0, 0, 0.12, 0.24, 0.07, SEA, r=0.02)
        with g.at(0, 0, 0.175, ry=0.20):
            with g.aside(0, 0, 0):
                with g.at(rz=PI / 6):
                    g.lathe([(0.078, -0.34), (0.078, 0.30)], SUNNY, n=6, caps=False, kind=WOOD)
                    g.lathe([(0.078, 0.30), (0.026, 0.45)], CREAM, n=6, caps=False)
                    g.lathe([(0.027, 0.445), (0.0, 0.53)], INK, n=6, caps=False)
                g.lathe([(0.076, -0.46), (0.082, -0.45), (0.074, -0.42), (0.082, -0.39), (0.076, -0.34)], STEEL, n=12, kind=METAL)
                g.lathe([(0.0, -0.57), (0.055, -0.56), (0.072, -0.52), (0.072, -0.45)], "#F28A98", n=12, caps=False)
    for x, y, a in ((0.30, -0.28, 0.4), (0.40, -0.18, 1.5)):
        with g.at(x, y, 0.03, 0.3, 0.2, a):
            g.lathe([(0.02, 0), (0.07, 0.03), (0.065, 0.036), (0.015, 0.008)], CREAM, n=9, caps=False, turn=0.8)


@thing("paper")
def paper(g):
    """Sheets with lines, still to be written on; one corner curls."""
    g.easel(0.55)
    for i, (dx, a, c) in enumerate(((0.06, -0.13, "#F2C65A"), (-0.055, 0.09, "#A9C6E8"), (0, 0, WHITE))):
        with g.lean(17 - i, 0, 0.05 - 0.035 * i, 0.055):
            with g.at(dx, 0, 0, ry=a):
                if i < 2:
                    g.plate(rect(0.66, 0.88, 0.0, 0, 0.44), -0.012, 0.012, c, bev=0.004)
                    continue
                g.plate([(-0.33, 0), (0.33, 0), (0.33, 0.66), (0.11, 0.88), (-0.33, 0.88)], -0.012, 0.012, c, bev=0.004)
                for k in range(7):
                    z = 0.76 - 0.105 * k
                    g.plate(rect(0.44 if k == 0 else 0.60, 0.014, 0, -0.08 if k == 0 else 0, z), -0.018, -0.01, "#7FA9DC", bev=0.002, hidden=True)
                g.plate(rect(0.014, 0.88, 0, -0.215, 0.44), -0.019, -0.01, CORAL, bev=0.002, hidden=True)
                for z in (0.18, 0.44, 0.70):
                    g.disc(-0.272, z, -0.018, 0.022, "#8C7A66", thick=0.008, n=10)
                g.add([(0.11, -0.016, 0.88), (0.33, -0.016, 0.66), (0.20, -0.070, 0.70), (0.095, -0.060, 0.655)], [[0, 1, 2], [0, 2, 3]], "#C4D4EC", face=(0, -1, 0))
                g.add([(0.11, -0.014, 0.88), (0.33, -0.014, 0.66), (0.20, -0.064, 0.70), (0.095, -0.054, 0.655)], [[0, 1, 2], [0, 2, 3]], "#8FA2C8", face=(0, 1, 0))


@thing("money")
def money(g):
    for i, (y, a) in enumerate(((0.16, 0.10), (0.09, -0.06), (0.0, 0.03))):
        with g.lean(24, -0.03, y, 0.0):
            with g.at(0, 0, 0.02, ry=a):
                c = ("#5FA06C", "#6FB57C", "#82C48E")[i]
                g.plate(rect(0.92, 0.48, 0.02, 0, 0.25), -0.012, 0.012, c, bev=0.005)
                if i == 2:
                    for q in (0.205, -0.205):
                        g.plate(rect(0.82, 0.026, 0, 0, 0.25 + q * 0.88), -0.036, 0, "#E4F3E2", bev=0.004, hidden=True)
                    for q in (-1, 1):
                        g.plate(rect(0.022, 0.37, 0, q * 0.40, 0.25), -0.028, 0, "#E4F3E2", bev=0.004, hidden=True)
                        g.plate(star(0.05, 0.022, 5, q * 0.29, 0.25), -0.030, 0, "#E4F3E2", bev=0.004, hidden=True)
                    g.disc(0, 0.25, -0.030, 0.13, "#E4F3E2", n=18)
                    g.plate(star(0.095, 0.045, 5, 0, 0.25), -0.040, -0.01, "#3F7A4C", bev=0.006, hidden=True)
    coin_up(g, 0.28, -0.22, 0.0, 0.145, lean=20, rz=-0.2)
    for i in range(4):
        coin(g, -0.27 + 0.01 * (i % 2), -0.25, 0.048 * i, 0.125, "#F2B632" if i % 2 else "#E3A32F")
    coin(g, -0.05, -0.32, 0, 0.09, "#D98A4A")


@thing("card")
def card(g):
    """A bank card in a wooden slot, with a shell for its bank."""
    g.easel(0.6)
    with g.lean(17, 0, 0, 0.055):
        g.plate(rect(1.0, 0.62, 0.07, 0, 0.31, k=5), -0.025, 0.02, BLUE, bev=0.008, kind=GLAZE)
        g.plate([(-0.5, 0.05), (-0.46, 0.012), (0.46, 0.012), (0.5, 0.05), (0.5, 0.17), (0.36, 0.115), (0.2, 0.10), (0.04, 0.14), (-0.12, 0.185), (-0.3, 0.17), (-0.5, 0.10)], -0.032, 0, SEA, bev=0.004, hidden=True, kind=GLAZE)
        g.plate(rect(0.19, 0.15, 0.03, -0.31, 0.38), -0.038, 0, SUNNY, bev=0.008, hidden=True, kind=METAL)
        g.rod([(-0.40, -0.040, 0.38), (-0.22, -0.040, 0.38)], 0.006, "#B07A1C", n=4, caps=False)
        g.rod([(-0.31, -0.040, 0.31), (-0.31, -0.040, 0.45)], 0.006, "#B07A1C", n=4, caps=False)
        for i in range(4):
            g.plate(rect(0.14, 0.04, 0, -0.32 + 0.185 * i, 0.235), -0.036, 0, "#DCE7FB", bev=0.004, hidden=True)
        shell_mark(g, 0.31, 0.40, -0.040, 0.13)


def shell_mark(g, x, z, y, r):
    """A flat scallop."""
    fan = [(x + r * math.cos(a) * (1.0 if i % 2 else 0.93), z + r * math.sin(a) * (1.0 if i % 2 else 0.93)) for i, a in enumerate(np.linspace(math.radians(-8), math.radians(188), 11))]
    g.plate(fan + [(x - r * 0.28, z - r * 0.62), (x + r * 0.28, z - r * 0.62)], y, 0, CORAL, bev=0.006, hidden=True)
    for a in (-46, 0, 46):
        q = math.radians(90 + a)
        g.rod([(x, y - 0.002, z - r * 0.45), (x + r * 0.82 * math.cos(q), y - 0.002, z + r * 0.82 * math.sin(q))], 0.007, CREAM, n=4, caps=False)


@thing("postcard")
def postcard(g):
    g.easel(0.6)
    with g.lean(18, 0, 0.03, 0.055):
        with g.at(0.0, 0, 0.05, ry=-0.10):
            g.plate(rect(0.92, 0.62, 0.0, 0.02, 0.34), 0.0, 0.02, WHITE, bev=0.004)
            g.plate(rect(0.86, 0.56, 0.0, 0.02, 0.34), -0.010, 0.01, "#9ADCEB", bev=0.003, hidden=True)
            g.plate(rect(0.86, 0.17, 0.0, 0.02, 0.145), -0.020, 0, "#F3DFB4", bev=0.003, hidden=True)
            g.plate([(-0.41, 0.22), (0.45, 0.22), (0.45, 0.36), (-0.41, 0.36)], -0.016, 0, SEA, bev=0.003, hidden=True)
            g.disc(-0.27, 0.52, -0.018, 0.065, SUNNY, n=12)
            g.rod(smooth([(0.27, -0.022, 0.14), (0.24, -0.022, 0.30), (0.29, -0.022, 0.46)], 5), 0.018, TIMBER, n=5)
            for a in (0.4, 1.3, 2.0, 2.9, 3.6, 5.8):
                g.leaf(0.29, -0.028, 0.46, 0.17, 0.055, GREEN, ry=PI / 2 - a)
            g.plate([(-0.14, 0.29), (0.06, 0.29), (0.02, 0.245), (-0.10, 0.245)], -0.026, 0, CORAL, bev=0.004, hidden=True)
            g.plate([(-0.03, 0.30), (0.06, 0.30), (-0.03, 0.45)], -0.026, 0, WHITE, bev=0.004, hidden=True)
    with g.lean(30, 0.10, -0.20, 0.0, rz=0.12):
        g.plate(rect(0.66, 0.42, 0.0, 0, 0.21), -0.008, 0.008, WHITE, bev=0.004)
        g.lines(-0.29, 0.34, -0.018, (0.24, 0.20, 0.24, 0.15), BLUE, gap=0.075, h=0.022)
        g.plate(rect(0.012, 0.33, 0, 0.0, 0.21), -0.016, 0, "#D9A062", bev=0.002, hidden=True)
        g.plate(rect(0.12, 0.14, 0.0, 0.24, 0.32), -0.020, 0, CORAL, bev=0.004, hidden=True)
        g.disc(0.24, 0.32, -0.030, 0.035, SUNNY, n=8)
        g.lines(0.05, 0.16, -0.018, (0.24, 0.18), STONE, gap=0.07, h=0.02)


@thing("photo")
def photo(g):
    """A print of two people, another behind it."""
    g.easel(0.5)
    with g.lean(17, 0, 0, 0.055):
        with g.at(0.03, 0.025, 0.01, ry=0.10):
            g.plate(rect(0.72, 0.80, 0.01, 0, 0.43), -0.008, 0.010, "#E9E2D2", bev=0.004)
        g.plate(rect(0.74, 0.80, 0.01, 0, 0.42), -0.015, 0.012, WHITE, bev=0.006)
        g.plate(rect(0.64, 0.70, 0, 0, 0.42), -0.024, 0, "#8FD2D8", bev=0.004, hidden=True)
        for x, z, r, skin, hair, coat in ((-0.13, 0.42, 0.13, "#E2AC82", "#6A3A2A", CORAL), (0.15, 0.37, 0.115, "#A96A44", "#2B1D1B", SUNNY)):
            g.plate([(x - 0.165, 0.075), (x + 0.165, 0.075), (x + 0.14, 0.20), (x + 0.05, 0.27), (x - 0.05, 0.27), (x - 0.14, 0.20)], -0.045, 0, coat, bev=0.012, hidden=True)
            g.ball(x, -0.038, z + 0.02, (r * 1.10, 0.035, r * 1.12), hair, n=10, rings=5, rough=0)
            g.ball(x, -0.055, z - 0.01, (r * 0.92, 0.035, r * 0.95), skin, n=10, rings=5, rough=0)
            for s in (-1, 1):
                g.bead(x + s * r * 0.35, -0.090, z + 0.01, 0.014, INK)
            g.rod(arc(x, z - r * 0.22, r * 0.36, 200, 340, 5, y=-0.090), 0.008, "#8E2A2A", n=4)


@thing("ticket")
def ticket(g):
    """For the bus: with a bus on it and a piece to tear off."""
    g.easel(0.6)
    with g.lean(17, 0, 0, 0.06):
        with g.at(0, 0, 0.02, ry=-0.09):
            h = 0.50
            bite = lambda x, s: [(x + s * 0.07 * math.sin(a), h / 2 - 0.07 * math.cos(a)) for a in np.linspace(0, PI, 5)]
            right = [(0.50, 0)] + [(0.50 - 0.07 * math.sin(a), h / 2 - 0.07 * math.cos(a)) for a in np.linspace(0, PI, 5)] + [(0.50, h)]
            left = [(-0.50, h)] + [(-0.50 + 0.07 * math.sin(a), h / 2 + 0.07 * math.cos(a)) for a in np.linspace(0, PI, 5)] + [(-0.50, 0)]
            g.plate(right + left, -0.018, 0.018, SUNNY, bev=0.006)
            g.plate(rect(0.20, h - 0.10, 0, 0.32, h / 2), -0.026, 0, "#E8932A", bev=0.004, hidden=True)
            for i in range(6):
                g.plate(rect(0.016, 0.045, 0, 0.19, 0.05 + 0.08 * i), -0.028, 0, WHITE, bev=0.003, hidden=True)
            for x, w in ((0.255, 0.02), (0.29, 0.035), (0.335, 0.018), (0.375, 0.03)):
                g.plate(rect(w, 0.32, 0, x, h / 2), -0.036, -0.02, BROWN, bev=0.003, hidden=True)
            g.plate(rect(0.44, 0.24, 0.05, -0.15, 0.27), -0.040, 0, CORAL, bev=0.010, hidden=True)
            for i in range(3):
                g.plate(rect(0.10, 0.09, 0.0, -0.285 + 0.135 * i, 0.31), -0.050, -0.03, "#CDEBF2", bev=0.004, hidden=True)
            for x in (-0.27, -0.03):
                g.disc(x, 0.145, -0.056, 0.05, INK, n=10)
                g.disc(x, 0.145, -0.064, 0.02, WHITE, n=7)


@thing("stamp")
def stamp(g):
    g.easel(0.45)
    with g.lean(17, 0, 0, 0.055):
        w, h, k = 0.72, 0.88, 6
        pts = []
        def side(a, b, n):
            a, b = np.array(a), np.array(b)
            t = (b - a) / np.linalg.norm(b - a)
            nrm = np.array([-t[1], t[0]])
            r = np.linalg.norm(b - a) / n / 2
            for i in range(n):
                m = a + (b - a) * (i + 0.5) / n
                pts.append(tuple(m - t * r))
                for e in (-0.6, 0, 0.6):
                    pts.append(tuple(m + t * r * 0.62 * e / 0.6 + nrm * r * 0.62 * math.sqrt(max(1 - (e / 0.6) ** 2, 0))))
        side((-w / 2, 0), (w / 2, 0), 6)
        side((w / 2, 0), (w / 2, h), 7)
        side((w / 2, h), (-w / 2, h), 6)
        side((-w / 2, h), (-w / 2, 0), 7)
        g.plate(pts, -0.015, 0.02, WHITE, bev=0.004)
        g.plate(rect(0.54, 0.69, 0, 0, h / 2), -0.026, 0, CORAL, bev=0.005, hidden=True)
        g.disc(0.13, 0.65, -0.036, 0.07, SUNNY, n=12)
        g.plate(rect(0.54, 0.16, 0, 0, 0.175), -0.036, 0, BLUE, bev=0.004, hidden=True)
        # A lighthouse, not a face or a word.
        g.plate([(-0.17, 0.20), (0.0, 0.20), (-0.045, 0.58), (-0.125, 0.58)], -0.046, 0, WHITE, bev=0.006, hidden=True)
        for z, a in ((0.29, 0.072), (0.44, 0.055)):
            g.plate(rect(2 * a, 0.07, 0, -0.085, z), -0.054, -0.03, "#B9322A", bev=0.004, hidden=True)
        g.plate([(-0.14, 0.58), (-0.03, 0.58), (-0.03, 0.64), (-0.085, 0.71), (-0.14, 0.64)], -0.050, 0, SUNNY, bev=0.006, hidden=True)


@thing("map")
def map_(g):
    """Folded in four, with a way and a place marked on it."""
    n = 4
    w = 0.26
    for i in range(n):
        x0 = -0.52 + w * i
        y0, y1 = (0.0, 0.10) if i % 2 == 0 else (0.10, 0.0)
        def panel(u, v, lift=0.0):
            return (x0 + w * u, y0 + (y1 - y0) * u + 0.13 * v - lift, 0.76 * v)
        def paint(x, y, z):
            river = 0.30 + 0.12 * math.sin(x * 5 + 1)
            if abs(z - river) < 0.055:
                return lin("#5BB8DE")
            return lin("#A9CF7C") if z < river else lin("#C9DC98")
        with g.firm():
            g.grid(panel, 3, 11, paint)
        g.grid(lambda u, v: panel(u, v, -0.012), 1, 1, "#D8D2BE", flip=True)
        g.rod([panel(0, 1, 0.0), panel(1, 1, 0.0)], 0.008, WHITE, n=3)
    def at(x, z, lift):
        i = min(int((x + 0.52) / w), 3)
        u = (x + 0.52) / w - i
        y0, y1 = (0.0, 0.10) if i % 2 == 0 else (0.10, 0.0)
        return (x, y0 + (y1 - y0) * u + 0.13 * z / 0.76 - lift, z)
    way = [(-0.42, 0.12), (-0.32, 0.16), (-0.22, 0.22), (-0.12, 0.42), (-0.02, 0.50), (0.09, 0.50), (0.18, 0.44)]
    for a, b in zip(way[:-1], way[1:]):
        p, q = np.array(a), np.array(b)
        g.rod([at(*(p + (q - p) * 0.12), 0.012), at(*(p + (q - p) * 0.72), 0.012)], 0.013, RED, n=4)
    for s in (-1, 1):
        g.rod([at(-0.45, 0.12 - s * 0.045, 0.014), at(-0.36, 0.12 + s * 0.045, 0.014)], 0.013, RED, n=4)
    x, y, z = at(0.26, 0.46, 0.04)
    g.rod([(x, y + 0.02, z), (x, y - 0.03, z + 0.36)], 0.016, TIMBER, n=6, kind=WOOD)
    g.ball(x, y - 0.03, z + 0.37, 0.028, SUNNY, n=7, rings=4, rough=0)
    g.plate([(x + 0.01, z + 0.16), (x + 0.26, z + 0.255), (x + 0.01, z + 0.35)], y - 0.035, y - 0.010, CORAL, bev=0.006)


@thing("book")
def book(g):
    """Standing half open, thick, with a ribbon."""
    with g.at(0, 0, 0, rz=0.35):
        g.b(0.0, 0.0, 0.0, 0.62, 0.05, 0.86, SEA, r=0.012)
        g.b(0.0, 0.10, 0.02, 0.585, 0.17, 0.82, CREAM, r=0.01)
        for i in range(5):
            g.b(0.294, 0.045 + 0.028 * i, 0.03, 0.006, 0.006, 0.80, "#D8BE90", r=0.002)
        g.b(0.0, 0.20, 0.0, 0.62, 0.045, 0.86, SEA, r=0.012)
        with g.at(-0.31, 0.10, 0):
            g.lathe([(0.115, 0), (0.12, 0.01), (0.12, 0.85), (0.115, 0.86)], DEEP, n=14)
            for z in (0.12, 0.70):
                g.lathe([(0.12, z), (0.128, z + 0.01), (0.128, z + 0.04), (0.12, z + 0.05)], SUNNY, n=14, caps=False)
        g.b(0.02, -0.03, 0.50, 0.38, 0.02, 0.20, SUNNY, r=0.008)
        g.plate(star(0.075, 0.035, 5, 0.02, 0.60), -0.052, -0.03, NAVY, bev=0.006, hidden=True)
        g.plate(rect(0.38, 0.022, 0, 0.02, 0.30), -0.035, 0, SUNNY, bev=0.004, hidden=True)
        g.plate([(0.10, -0.0), (0.19, 0.0), (0.19, 0.05), (0.10, 0.05)], 0.05, 0.07, CORAL)
        g.rod([(0.16, 0.09, 0.85), (0.16, 0.04, 0.90), (0.17, -0.05, 0.86), (0.17, -0.055, 0.70)], 0.018, CORAL, n=4)


@thing("notebook")
def notebook(g):
    """Thin, with a wire spiral and squared pages."""
    with g.lean(12, 0, 0.02, 0, rz=0.0):
        g.plate(rect(0.66, 0.86, 0.03, 0.02, 0.43), 0.0, 0.035, WHITE, bev=0.006)
        g.plate(rect(0.68, 0.88, 0.04, 0.02, 0.44), -0.03, 0.002, PLUM, bev=0.010)
        g.plate(rect(0.68, 0.88, 0.04, 0.02, 0.44), 0.032, 0.05, PLUM, bev=0.006)
        g.plate(rect(0.38, 0.24, 0.02, 0.05, 0.62), -0.042, 0, CREAM, bev=0.006, hidden=True)
        g.lines(-0.08, 0.67, -0.052, (0.26, 0.18), BLUE, gap=0.09, h=0.024)
        g.plate(rect(0.035, 0.88, 0, 0.31, 0.44), -0.042, 0, SUNNY, bev=0.005, hidden=True)
        for i in range(10):
            z = 0.07 + 0.082 * i
            g.rod([(-0.315 + 0.052 * math.cos(a), 0.01 + 0.062 * math.sin(a), z + 0.008 * a / 6) for a in np.linspace(0.3, 6.1, 8)], 0.013, STEEL, n=4, kind=METAL)
    g.b(0, 0.16, 0, 0.30, 0.18, 0.05, TIMBER, r=0.015, kind=WOOD)


@thing("computer")
def computer(g):
    """A laptop, open."""
    c = "#B9BFD0"
    g.b(0, -0.10, 0, 0.96, 0.60, 0.055, c, r=0.02, kind=METAL)
    g.b(0, -0.03, 0.053, 0.84, 0.30, 0.008, INK, r=0.003)
    for j in range(3):
        for i in range(9):
            g.b(-0.365 + 0.0915 * i, 0.055 - 0.088 * j, 0.056, 0.074, 0.070, 0.022, WHITE if (i + j) % 7 else CORAL, r=0.010)
    g.b(0, -0.30, 0.052, 0.27, 0.15, 0.007, "#8F96AC", r=0.003)
    with g.at(0, 0.21, 0.045, rx=-0.26):
        g.b(0, 0, 0, 0.96, 0.04, 0.66, c, r=0.018, kind=METAL)
        g.plate(rect(0.87, 0.55, 0.02, 0, 0.345), -0.032, 0, INK, bev=0.006, hidden=True, kind=GLASS)
        g.plate(rect(0.80, 0.48, 0.0, 0, 0.345), -0.040, 0, "#6FC3DD", bev=0.004, hidden=True, kind=GLASS, glow=0.6)
        g.plate(rect(0.40, 0.30, 0.02, -0.14, 0.37), -0.052, 0, WHITE, bev=0.006, hidden=True)
        g.plate(rect(0.40, 0.055, 0.0, -0.14, 0.492), -0.060, 0, CORAL, bev=0.005, hidden=True)
        g.lines(-0.30, 0.42, -0.060, (0.30, 0.22, 0.27), STONE, gap=0.065, h=0.022)
        g.plate(rect(0.26, 0.24, 0.02, 0.22, 0.28), -0.062, 0, LEAF, bev=0.006, hidden=True)
        g.plate([(0.11, 0.18), (0.33, 0.18), (0.27, 0.29), (0.23, 0.24), (0.17, 0.33)], -0.070, -0.04, GREEN, bev=0.005, hidden=True)
        g.disc(0.29, 0.35, -0.072, 0.028, SUNNY, n=8)


@thing("blackboard")
def blackboard(g):
    for s in (-1, 1):
        g.rod([(s * 0.40, -0.10, 0), (s * 0.34, 0.0, 0.95)], 0.028, TIMBER, n=6, kind=WOOD)
        g.rod([(s * 0.34, 0.26, 0), (s * 0.30, 0.02, 0.90)], 0.022, "#8F5B2C", n=6, kind=WOOD)
    with g.lean(7, 0, -0.06, 0.24):
        g.b(0, 0, 0, 1.0, 0.045, 0.66, TIMBER, r=0.015, kind=WOOD)
        g.plate(rect(0.89, 0.55, 0.0, 0, 0.33), -0.032, 0, "#2E5B4C", bev=0.004, hidden=True)
        y = -0.040
        chalk = "#F4F1E6"
        g.rod([(-0.28 + 0.085 * math.cos(2 * PI * i / 12), y, 0.43 + 0.085 * math.sin(2 * PI * i / 12)) for i in range(12)], 0.011, SUNNY, n=4, closed=True)
        for i in range(8):
            a = 2 * PI * i / 8
            g.rod([(-0.28 + 0.115 * math.cos(a), y, 0.43 + 0.115 * math.sin(a)), (-0.28 + 0.155 * math.cos(a), y, 0.43 + 0.155 * math.sin(a))], 0.009, SUNNY, n=4)
        g.rod([(0.02, y, 0.20), (0.02, y, 0.40), (0.15, y, 0.52), (0.28, y, 0.40), (0.28, y, 0.20), (0.02, y, 0.20)], 0.011, chalk, n=4)
        g.rod([(0.12, y, 0.20), (0.12, y, 0.32), (0.19, y, 0.32), (0.19, y, 0.20)], 0.009, chalk, n=4)
        g.rod(smooth([(-0.40, y, 0.17), (-0.32, y, 0.20), (-0.24, y, 0.16), (-0.16, y, 0.20), (-0.08, y, 0.17)], 9), 0.010, "#8FDAD3", n=4)
        g.b(0, -0.055, -0.01, 0.80, 0.10, 0.03, "#8F5B2C", r=0.008, kind=WOOD)
        g.rod([(-0.18, -0.07, 0.035), (-0.05, -0.07, 0.035)], 0.018, chalk, n=6)
        g.b(0.18, -0.065, 0.02, 0.17, 0.06, 0.05, CORAL, r=0.012)


@thing("newspaper")
def newspaper(g):
    """Folded over, thick, with a picture and columns."""
    c = "#EFE9DC"
    with g.lean(16, 0, 0.0, 0.0, rz=0.0):
        for i, w in enumerate((0.0, 0.028, 0.056)):
            g.plate(rect(0.80 - 0.012 * i, 0.92 - 0.015 * i, 0.0, 0.012 * i, 0.46), w, w + 0.022, mix(c, STONE, 0.18 * i), bev=0.006)
        g.plate(rect(0.80, 0.92, 0.0, 0, 0.46), -0.022, 0.0, c, bev=0.008)
        g.plate(rect(0.70, 0.075, 0, 0, 0.845), -0.032, 0, INK, bev=0.004, hidden=True)
        g.plate(rect(0.70, 0.012, 0, 0, 0.785), -0.030, 0, INK, bev=0.003, hidden=True)
        g.plate(rect(0.40, 0.28, 0, -0.15, 0.61), -0.032, 0, "#8FCFE0", bev=0.004, hidden=True)
        g.plate([(-0.35, 0.47), (0.05, 0.47), (0.05, 0.55), (-0.05, 0.60), (-0.14, 0.54), (-0.25, 0.63), (-0.35, 0.54)], -0.040, 0, GREEN, bev=0.004, hidden=True)
        g.disc(-0.02, 0.69, -0.040, 0.032, SUNNY, n=9)
        g.lines(0.09, 0.735, -0.030, (0.26, 0.24, 0.26, 0.22, 0.26), "#8C8798", gap=0.058, h=0.022)
        for x in (-0.35, -0.11, 0.13):
            g.lines(x, 0.40, -0.030, (0.20, 0.21, 0.19, 0.21, 0.15), "#8C8798", gap=0.062, h=0.022)
        g.rod([(-0.40, -0.005, 0.46), (0.40, -0.005, 0.46)], 0.020, mix(c, WHITE, 0.4), n=5)
    g.b(0, 0.24, 0, 0.36, 0.14, 0.14, TIMBER, r=0.02, kind=WOOD)


@thing("ball")
def ball(g):
    """A beach ball in six colours."""
    k, n = 6, 24
    cols = (CORAL, WHITE, SUNNY, SEA, WHITE, BLUE)
    with g.at(0, 0, 0.40, rx=0.45, ry=-0.40):
        with g.welded():
            for i in range(k):
                def fn(u, v, i=i):
                    a, e = 2 * PI * (i + u) / k, -PI / 2 + PI * v
                    return (0.40 * math.cos(e) * math.cos(a), 0.40 * math.cos(e) * math.sin(a), 0.40 * math.sin(e))
                g.grid(fn, 4, 11, cols[i], kind=GLAZE)
        for s in (-1, 1):
            g.ball(0, 0, s * 0.395, (0.062, 0.062, 0.022), CORAL, n=9, rings=4, rough=0)


@thing("guitar")
def guitar(g):
    c, d = "#DB8A3A", "#8F4E1E"
    g.b(0, 0.10, 0, 0.42, 0.26, 0.06, TIMBER, r=0.02, kind=WOOD)
    with g.lean(9, 0, 0.0, 0.05):
        p = both_sides([(0.0, 0.0), (0.13, 0.01), (0.225, 0.09), (0.235, 0.20), (0.165, 0.29), (0.155, 0.35), (0.185, 0.43), (0.15, 0.52), (0.05, 0.55)])
        g.plate(p, -0.06, 0.06, c, bev=0.014, side=d, kind=GLAZE)
        g.disc(0, 0.345, -0.068, 0.066, "#3A1D10", n=14)
        g.rod([(0.074 * math.cos(2 * PI * i / 14), -0.066, 0.345 + 0.074 * math.sin(2 * PI * i / 14)) for i in range(14)], 0.009, CREAM, n=4, closed=True)
        g.b(0, -0.072, 0.13, 0.17, 0.03, 0.035, "#4A2413", r=0.008, kind=WOOD)
        g.b(0, -0.066, 0.41, 0.066, 0.05, 0.50, "#5A2F1A", r=0.012, kind=WOOD)
        for i in range(5):
            g.b(0, -0.094, 0.56 + 0.075 * i, 0.066, 0.008, 0.010, STEEL, r=0.002, kind=METAL)
        g.plate([(-0.036, 0.90), (0.036, 0.90), (0.058, 1.06), (0.0, 1.085), (-0.058, 1.06)], -0.075, -0.035, d, bev=0.010)
        for s in (-1, 1):
            for z in (0.945, 1.0, 1.045):
                g.ball(s * 0.075, -0.055, z, (0.026, 0.018, 0.018), CREAM, n=6, rings=4, rough=0)
        for x in (-0.018, 0.0, 0.018):
            g.rod([(x, -0.094, 0.15), (x, -0.098, 0.90)], 0.0045, WHITE, n=3, caps=False)


def both_sides(half):
    return half + [(-x, z) for x, z in half[::-1] if abs(x) > 1e-6]


@thing("drum")
def drum(g):
    n = 20
    g.lathe([(0.40, 0.03), (0.40, 0.47)], CORAL, n=n, caps=False, kind=GLAZE)
    for z in (0.0, 0.42):
        g.lathe([(0.41, z), (0.44, z + 0.012), (0.44, z + 0.075), (0.41, z + 0.09)], SUNNY, n=n, caps=False, kind=WOOD)
    g.lathe([(0.42, 0.50), (0.40, 0.515), (0, 0.52)], WHITE, n=n, caps=False)
    m = 8
    for i in range(m):
        a, b = 2 * PI * i / m, 2 * PI * (i + 0.5) / m
        c = 2 * PI * (i + 1) / m
        g.rod([(0.42 * math.cos(a), 0.42 * math.sin(a), 0.44), (0.415 * math.cos(b), 0.415 * math.sin(b), 0.08), (0.42 * math.cos(c), 0.42 * math.sin(c), 0.44)], 0.014, WHITE, n=4, caps=False)
    for a, x in ((0.55, -0.12), (-0.55, 0.12)):
        with g.at(x, -0.04, 0.56, rx=0.12, ry=0, rz=a):
            g.rod([(0, -0.10, 0), (0, 0.42, 0.24)], [0.022, 0.026], TIMBER, n=6, kind=WOOD)
            g.ball(0, -0.11, 0.0, (0.05, 0.062, 0.05), "#7A3B26", n=8, rings=5, rough=0, kind=WOOD)


@thing("camera")
def camera(g):
    g.b(0, 0, 0, 0.86, 0.34, 0.54, "#6B6F95", r=0.06)
    g.b(0, 0, 0.12, 0.87, 0.35, 0.26, CORAL, r=0.02)
    g.plate([(-0.18, 0.52), (0.18, 0.52), (0.12, 0.66), (-0.12, 0.66)], -0.13, 0.12, "#6B6F95", bev=0.02)
    g.plate(rect(0.15, 0.07, 0, 0, 0.585), -0.145, -0.1, "#BFE6EE", bev=0.006, hidden=True, kind=GLASS)
    with g.facing(0, -0.15, 0.27):
        g.lathe([(0.22, 0), (0.225, 0.05), (0.20, 0.07), (0.19, 0.16), (0.165, 0.175), (0.15, 0.13), (0, 0.10)], [STEEL, STEEL, "#4B4F75", "#4B4F75", STEEL, INK], n=20, caps=False, kind=METAL)
        g.ball(0, 0, 0.09, (0.12, 0.12, 0.07), "#3E7FB8", n=12, rings=5, rough=0, kind=GLASS)
    g.bead(-0.05, -0.295, 0.33, 0.028, WHITE)
    g.cyl(0.30, 0, 0.53, 0.055, 0.06, SUNNY, n=11, kind=METAL)
    g.cyl(-0.30, 0, 0.53, 0.07, 0.045, STEEL, n=12, kind=METAL)
    g.plate(rect(0.14, 0.075, 0.01, 0.31, 0.455), -0.19, -0.15, WHITE, bev=0.01, hidden=True, kind=GLASS)
    for s in (-1, 1):
        g.rod([(s * 0.43, 0, 0.44), (s * 0.47, 0, 0.44)], 0.022, STEEL, n=6, kind=METAL)
    g.rod(smooth([(-0.46, 0.02, 0.44), (-0.52, 0.10, 0.20), (-0.40, 0.26, 0.03), (0.0, 0.32, 0.03), (0.40, 0.26, 0.03), (0.52, 0.10, 0.20), (0.46, 0.02, 0.44)], 14), 0.022, TIMBER, n=5)


@thing("medicine")
def medicine(g):
    amber = "#C46A22"
    with g.at(-0.13, 0.05, 0):
        g.lathe([(0.23, 0), (0.24, 0.02), (0.24, 0.46), (0.20, 0.54), (0.12, 0.58), (0.12, 0.61)], amber, n=18, caps=False, kind=GLASS)
        first = len(g.c)
        with g.firm():
            g.lathe([(0.15, 0.60), (0.162, 0.61), (0.162, 0.76), (0.14, 0.78), (0, 0.78)], WHITE, n=24, caps=False, whole=True)
        flute = np.tile(np.arange(25) % 2, 5) * np.repeat([1, 1, 1, 0.3, 0], 25)
        g.c[first] = g.c[first] * (1 - 0.25 * flute)[:, None]
        g.lathe([(0.24, 0.09), (0.248, 0.10), (0.248, 0.42), (0.24, 0.43)], WHITE, n=18, caps=False)
        g.plate(cross(0.19, 0.07, 0, 0.26), -0.275, -0.22, "#2F9E5B", bev=0.008, hidden=True)
    with g.at(0.24, -0.20, 0.075, rz=0.5):
        with g.aside():
            g.lathe([(0, -0.17), (0.05, -0.155), (0.072, -0.10), (0.072, 0.0)], CORAL, n=12, caps=False, kind=GLAZE)
            g.lathe([(0.070, 0.0), (0.070, 0.10), (0.05, 0.155), (0, 0.17)], CREAM, n=12, caps=False, kind=GLAZE)
    with g.at(0.30, 0.02, 0.0):
        g.lathe([(0.08, 0), (0.095, 0.02), (0.095, 0.045), (0.08, 0.065), (0, 0.065)], WHITE, n=14, caps=False)
        g.b(0, 0, 0.058, 0.15, 0.014, 0.012, "#C9CFDC", r=0.003)
    with g.at(0.10, -0.33, 0.0):
        g.lathe([(0.065, 0), (0.08, 0.018), (0.08, 0.04), (0.065, 0.055), (0, 0.055)], "#8FCFE0", n=13, caps=False)


@thing("sign")
def sign(g):
    """A notice on two posts with an arrow and a hand that says stop here."""
    g.deck(circle(0.36, 14, ry=0.24), 0, 0.05, LEAF, bev=0.02)
    for x in (-0.22, 0.22):
        g.rod([(x, 0.03, 0.02), (x, 0.03, 0.96)], 0.030, TIMBER, n=7, kind=WOOD)
        g.ball(x, 0.03, 0.97, 0.042, SUNNY, n=8, rings=5, rough=0)
    g.plate(rect(0.86, 0.34, 0.03, 0, 0.70), -0.045, 0.0, SEA, bev=0.012, kind=WOOD)
    g.plate(rect(0.80, 0.28, 0.02, 0, 0.70), -0.054, -0.02, WHITE, bev=0.005, hidden=True)
    g.plate([(-0.31, 0.665), (0.08, 0.665), (0.08, 0.60), (0.30, 0.70), (0.08, 0.80), (0.08, 0.735), (-0.31, 0.735)], -0.066, -0.03, CORAL, bev=0.008, hidden=True)
    g.plate([(-0.38, 0.27), (0.27, 0.27), (0.41, 0.375), (0.27, 0.48), (-0.38, 0.48)], -0.045, 0.0, SUNNY, bev=0.012, kind=WOOD)
    g.lines(-0.28, 0.41, -0.058, (0.48, 0.34), BROWN, gap=0.075, h=0.034)


@thing("band")
def band(g):
    """Three musicians on a round stage: trumpet, drum, guitar."""
    from things_body import figure
    g.lathe([(0.52, 0), (0.54, 0.02), (0.54, 0.07), (0.50, 0.085), (0, 0.085)], [TIMBER, CORAL, TIMBER, "#D9A062"], n=22, caps=False, kind=WOOD)
    with g.at(0, 0, 0.085):
        figure(g, 0.0, 0.16, 0.60, "#C08460", "#3A2A28", SEA, "#35446F", arms=((0.5, 0.30, -0.35), (-0.5, 0.30, -0.35)))
        with g.at(0, -0.10, 0.14, rx=0.5):
            g.lathe([(0.13, 0), (0.14, 0.01), (0.14, 0.10), (0.13, 0.11), (0, 0.11)], [SUNNY, CORAL, SUNNY, WHITE], n=14, caps=False)
        figure(g, -0.31, -0.04, 0.58, "#7C4C33", "#241A1A", SUNNY, PLUM, arms=((0.35, 0.75, -0.9), (-0.35, 0.75, -0.9)), rz=0.25)
        with g.at(-0.335, -0.16, 0.365, rz=0.25, rx=PI / 2 - 0.15):
            g.lathe([(0.012, 0), (0.014, 0.15), (0.030, 0.20), (0.075, 0.245), (0.06, 0.24), (0, 0.20)], SUNNY, n=10, caps=False, kind=METAL)
        figure(g, 0.31, -0.04, 0.58, "#DDA582", "#7A4A34", CORAL, BLUE, arms=((0.7, 0.35, -0.5), (-0.5, 0.45, -0.5)), rz=-0.25, style="long")
        with g.at(0.30, -0.135, 0.22, rz=-0.25):
            g.ball(-0.05, 0, 0.0, (0.085, 0.03, 0.075), "#C9772A", n=9, rings=5, rough=0, kind=GLAZE)
            g.ball(0.03, 0, 0.03, (0.062, 0.028, 0.058), "#C9772A", n=9, rings=5, rough=0, kind=GLAZE)
            g.rod([(0.05, -0.012, 0.045), (0.24, -0.012, 0.13)], 0.014, "#4A2413", n=5)
            g.disc(-0.02, 0.01, -0.040, 0.022, "#2E1810", n=8)
