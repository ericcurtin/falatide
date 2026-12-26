# SPDX-License-Identifier: Apache-2.0
"""What is eaten and drunk, and what it comes in."""
from things_kit import *  # noqa: F403


def mug(g, r, h, color, fill, x=0, y=0, handle=1, n=22, stripe=None, low=0.86):
    """A cup with a handle on the right."""
    with g.at(x, y, 0):
        c = stripe or color
        g.lathe([(r * 0.62, 0), (r * 0.80, h * 0.06), (r * 0.97, h * 0.40), (r, h * 0.70), (r, h * 0.97), (r * 0.94, h), (r * 0.88, h * low), (0, h * low)],
                [color, color, c, color, color, color, fill], n=n, caps=False, kind=GLAZE)
        if handle:
            g.rod(arc(r * 0.95 * handle, h * 0.54, h * 0.27, 100 if handle > 0 else 80, -100 if handle > 0 else 260, 8), h * 0.065, color, n=6, kind=GLAZE)


@thing("coffee")
def coffee(g):
    g.dish(0.50, SUNNY)
    with g.at(0, 0, 0.05):
        mug(g, 0.30, 0.38, SEA, "#4A2817", low=0.93)
    g.steam(-0.07, 0, 0.45, 0.34, 0.026)
    g.steam(0.10, 0.03, 0.45, 0.28, 0.022)
    for x, y, a in ((-0.30, -0.27, 0.5), (0.27, -0.31, -0.6)):
        with g.at(x, y, 0.125, 0.4, 0, a):
            g.blob((0.085, 0.058, 0.05), BROWN, rings=5, n=9, rough=0, kind=GLAZE)
            g.rod([(-0.07, -0.012, 0.035), (0, 0.010, 0.052), (0.07, -0.008, 0.035)], 0.008, "#2E1810", n=4)


@thing("tea")
def tea(g):
    g.dish(0.50, CHALK, rim=BLUE)
    with g.at(0, 0, 0.05):
        g.lathe([(0.14, 0), (0.17, 0.04), (0.33, 0.20), (0.40, 0.33), (0.385, 0.345), (0.345, 0.30), (0, 0.30)], [CHALK, CHALK, CHALK, BLUE, CHALK, "#C9772A"], n=18, caps=False, kind=GLAZE)
        g.rod(arc(0.37, 0.20, 0.10, 110, -110, 7), 0.026, CHALK, n=6, kind=GLAZE)
        g.rod([(-0.12, -0.20, 0.31), (-0.16, -0.36, 0.345), (-0.17, -0.40, 0.26), (-0.17, -0.42, 0.16)], 0.009, CREAM, n=4)
        g.plate(rect(0.17, 0.20, 0.02, -0.17, 0.09), -0.445, -0.42, SUNNY)
        g.leaf(-0.17, -0.45, 0.02, 0.15, 0.09)
    with g.at(0.06, 0.04, 0.36):
        g.deck(circle(0.13, 12), -0.02, 0.012, "#F2C230", side="#F2C230")
        g.deck(circle(0.10, 10), 0.0, 0.016, "#FBE58A")
    g.steam(-0.14, 0.05, 0.40, 0.30)


@thing("water")
def water(g):
    """A glass jug, full. The glass of water is another word."""
    side = [(0.21, 0), (0.27, 0.025), (0.325, 0.14), (0.335, 0.27), (0.30, 0.42), (0.255, 0.545), (0.250, 0.56), (0.232, 0.66), (0.24, 0.75), (0.285, 0.87)]
    first = len(g.v)
    with g.firm():
        g.lathe(side + [(0.262, 0.878), (0.215, 0.75), (0.21, 0.665)], ICE, n=24, caps=False, whole=True, kind=GLASS)
        g.lathe([(0.225, 0.660), (0.10, 0.668), (0, 0.668)], "#8FD8F2", n=18, caps=False, kind=GLASS)
    deep, light, pale = lin("#1F7FC4"), lin("#58C0EC"), lin("#BFE3EA")

    def paint(v, c):
        up = v[:, 2:3]
        full = deep + (light - deep) * np.clip((up - 0.02) / 0.50, 0, 1) ** 1.2
        # Light that comes through the water gathers on the side away from the sun.
        full = full + (lin("#7FE0F0") - full) * np.clip(v[:, 0:1] / 0.33 - 0.25, 0, 1) * 0.8 * np.clip(1 - np.abs(up - 0.22) / 0.25, 0, 1)
        return np.where(up < 0.025, pale * 0.75, np.where(up < 0.553, full, pale))
    g.shaded(first, lambda v, c: paint(v, c) if len(v) > 100 else c)
    # The lip is drawn out to the left.
    v = g.v[first]
    left = np.clip(-v[:, 0] / np.maximum(np.hypot(v[:, 0], v[:, 1]), 1e-6), 0, 1) ** 10 * np.clip((v[:, 2] - 0.70) / 0.17, 0, 1)
    v[:, 0] -= 0.14 * left
    v[:, 2] += 0.035 * left
    g.rod(smooth([(0.25, 0, 0.77), (0.40, 0, 0.80), (0.50, 0, 0.66), (0.46, 0, 0.44), (0.31, 0, 0.28)], 11), 0.036, "#C3E4EA", n=7, kind=GLASS)
    g.gleam(side, -38, 17, 0.09, 0.53)
    g.gleam(side, -20, 6, 0.20, 0.46)
    g.gleam(side, 42, 7, 0.10, 0.34, "#C9F2FA")
    for x, y, r in ((-0.33, -0.27, 0.060), (-0.20, -0.37, 0.038)):
        g.ball(x, y, r * 0.45, (r, r, r * 0.62), "#4DB4E4", kind=GLASS, n=9, rings=5, rough=0)
        g.ball(x - r * 0.3, y - r * 0.35, r * 0.93, (r * 0.26, r * 0.2, r * 0.13), WHITE, n=5, rings=3, rough=0)


@thing("milk")
def milk(g):
    with g.at(-0.12, 0.04, 0, rz=0.35):
        g.b(0, 0, 0, 0.38, 0.38, 0.56, WHITE, r=0.02)
        g.b(0, 0, 0.0, 0.385, 0.385, 0.10, BLUE, r=0.02)
        g.plate([(-0.19, 0.55), (0.19, 0.55), (0, 0.76)], -0.17, 0.17, BLUE, bev=0.01)
        for s in (-1, 1):
            g.add([(s * 0.19, -0.19, 0.55), (s * 0.19, 0.19, 0.55), (0, 0.16, 0.77), (0, -0.16, 0.77)], [[0, 1, 2, 3]], BLUE, face=(s, 0, 1))
        g.b(0, 0, 0.75, 0.05, 0.34, 0.09, WHITE, r=0.01)
        for x, z, r in ((-0.08, 0.40, 0.075), (0.09, 0.27, 0.085), (-0.10, 0.17, 0.05), (0.12, 0.47, 0.05)):
            g.plate(circle(r, 8, x, z, ry=r * 0.8), -0.205, -0.18, INK, bev=0.006, hidden=True)
        for y, z, r in ((-0.05, 0.42, 0.08), (0.08, 0.22, 0.07)):
            with g.at(rz=PI / 2):
                g.plate(circle(r, 8, y, z, ry=r * 0.8), -0.205, -0.18, INK, bev=0.006, hidden=True)
    with g.at(0.30, -0.16, 0):
        g.lathe([(0.10, 0), (0.115, 0.02), (0.135, 0.26), (0.14, 0.33), (0.125, 0.335), (0.12, 0.27), (0, 0.27)], [ICE, WHITE, ICE, ICE, ICE, WHITE], n=14, caps=False, kind=GLASS)


def tumbler(g, r, h, fill=None, level=0.75, inside=None, n=24, glass=ICE):
    """A drinking glass. The game has no clear glass for small things, so it is pale and shiny."""
    low = r * 0.80
    at = lambda k: low + (r - low) * k
    prof = [(low * 0.9, 0), (low, h * 0.03), (at(0.10), h * 0.10), (at(level), h * level), (r, h), (r * 0.93, h * 1.005)]
    cols = [glass, glass, fill or glass, glass, WHITE]
    if fill:
        prof += [(at(level) * 0.92, h * level), (0, h * level)]
        cols += [glass, inside or fill]
    else:
        prof += [(low * 0.86, h * 0.12), (0, h * 0.12)]
        cols += [mix(glass, NAVY, 0.22), mix(glass, WHITE, 0.4)]
    g.lathe(prof, cols, n=n, caps=False, whole=True, kind=GLASS)


@thing("juice")
def juice(g):
    tumbler(g, 0.24, 0.62, "#FF9A2E", 0.82, "#FFB04A")
    g.rod([(-0.05, 0.02, 0.45), (0.04, 0.02, 0.86), (0.20, 0.0, 0.94)], 0.028, SEA, n=7)
    with g.at(0.22, -0.06, 0.62):
        g.plate(circle(0.17, 16), -0.03, 0.03, "#F07F12")
        g.plate(circle(0.135, 14), -0.042, -0.02, "#FFE2B0", hidden=True)
        for i in range(6):
            a = 2 * PI * i / 6 + 0.2
            g.plate([(0.03 * math.cos(a), 0.03 * math.sin(a)), (0.12 * math.cos(a - 0.4), 0.12 * math.sin(a - 0.4)), (0.12 * math.cos(a + 0.4), 0.12 * math.sin(a + 0.4))], -0.052, -0.03, "#FF9A2E", bev=0.006, hidden=True)


@thing("sugar")
def sugar(g):
    g.bowl(0.40, 0.28, CORAL, lip=SUNNY, fill="#E9ECF2", level=0.85)
    for x, y, z, a in ((-0.17, -0.10, 0.25, 0.3), (0.06, -0.17, 0.26, -0.5), (0.20, 0.04, 0.25, 0.2), (-0.05, 0.10, 0.25, 0.8), (-0.05, -0.05, 0.42, 0.1), (0.12, -0.02, 0.41, 0.9)):
        with g.at(x, y, z, 0.12, 0.10, a):
            g.b(0, 0, 0, 0.165, 0.165, 0.155, "#FFFFFF", r=0.022)


@thing("bread")
def bread(g):
    """A country loaf with flour on its crust and three cuts, and a pointed roll with a cleft."""
    with g.at(-0.05, 0.08, 0.14, rz=-0.12):
        first = len(g.c)
        g.blob((0.46, 0.31, 0.30), CRUST, rings=9, n=20, rough=0.05, flat=-0.46, under=True)
        up = g.v[first][:, 2]
        soft = np.clip((up - 0.27) / 0.16, 0, 1)[:, None]
        g.c[first] = g.c[first] * (1 - 0.55 * soft) + lin("#FFF1D6") * 0.55 * soft
        for x in (-0.22, 0.0, 0.22):
            top = lambda y: 0.30 * math.sqrt(max(1 - (x / 0.46) ** 2 - (y / 0.31) ** 2, 0.02))
            p = [(x + 0.22 * y + 0.02, y, top(y) + 0.004) for y in np.linspace(-0.235, 0.15, 7)]
            g.rod(p, [0.006, 0.030, 0.042, 0.046, 0.042, 0.030, 0.006], "#FFE3B2", n=6, caps=False)
    with g.at(0.27, -0.27, 0.0, rz=0.30):
        for s in (-1, 1):
            with g.at(0, s * 0.055, 0.080, rx=s * -0.12):
                g.blob((0.225, 0.10, 0.115), "#D9964F", rings=6, n=14, rough=0.04, flat=-0.65)
        for s in (-1, 1):
            g.ball(s * 0.215, 0, 0.070, (0.055, 0.04, 0.042), CRUST, n=7, rings=4, rough=0)
        g.rod([(-0.17, -0.004, 0.140), (0, -0.004, 0.158), (0.17, -0.004, 0.140)], [0.006, 0.028, 0.006], "#FFE3B2", n=5, caps=False)


@thing("cake")
def cake(g):
    g.lathe([(0.26, 0), (0.24, 0.03), (0.07, 0.07), (0.06, 0.16), (0.22, 0.19), (0.50, 0.20), (0.50, 0.235), (0, 0.235)], SEA, n=18, caps=False, kind=GLAZE)
    z = 0.235
    g.lathe([(0.38, z), (0.385, z + 0.12), (0.37, z + 0.13), (0.37, z + 0.17), (0.385, z + 0.18), (0.38, z + 0.30)], ["#E9B56C", "#E9B56C", CORAL, "#E9B56C", "#E9B56C"], n=18, caps=False)
    g.lathe([(0.405, z + 0.27), (0.42, z + 0.31), (0.39, z + 0.37), (0.30, z + 0.385), (0, z + 0.39)], "#F7B2BE", n=18, caps=False, kind=GLAZE)
    for i in range(9):
        a = 2 * PI * i / 9
        d = (0.09, 0.15, 0.07)[i % 3]
        g.ball(0.395 * math.cos(a), 0.395 * math.sin(a), z + 0.29 - d / 2, (0.055, 0.055, d), "#F7B2BE", n=7, rings=4, rough=0, kind=GLAZE)
    for i in range(6):
        a = 2 * PI * i / 6 + 0.3
        g.ball(0.27 * math.cos(a), 0.27 * math.sin(a), z + 0.42, (0.065, 0.065, 0.05), WHITE, n=7, rings=4, rough=0)
    g.ball(0, 0, z + 0.47, 0.09, "#C8202E", n=10, rings=6, rough=0, kind=GLAZE)
    g.rod(smooth([(0, 0, z + 0.54), (0.03, 0, z + 0.63), (0.10, 0, z + 0.69)], 4), 0.012, GREEN, n=4)


@thing("sandwich")
def sandwich(g):
    tri = lambda k, y=0.0: [(-0.50 * k, -0.22 * k + y), (0.50 * k, -0.22 * k + y), (0.06 * k, 0.30 * k + y), (-0.06 * k, 0.30 * k + y)]
    wavy = []
    for i in range(13):
        wavy.append((-0.52 + 1.04 * i / 12, -0.26 - 0.03 * (i % 2)))
    wavy += [(0.05, 0.31), (-0.05, 0.31)]
    for z in (0.0, 0.31):
        g.deck(tri(1.0), z, z + 0.11, "#F6DFB0" if z else CRUST, bev=0.02, side=CREAM)
        for s in (-1, 1):
            g.deck([(s * 0.485, -0.225), (s * 0.545, -0.225), (s * 0.095, 0.335), (s * 0.055, 0.30)], z - 0.004, z + 0.114, CRUST, bev=0.022)
    g.deck(tri(0.99), 0.11, 0.16, PINK, bev=0.015)
    g.deck(tri(0.98), 0.155, 0.195, "#FFC93C", bev=0.012)
    for x in (-0.24, 0.02, 0.27):
        g.ball(x, -0.12, 0.215, (0.13, 0.13, 0.035), RED, n=10, rings=4, rough=0, kind=GLAZE)
    g.deck(wavy, 0.245, 0.31, "#7FB84A", bev=0.02)
    g.rod([(0, 0.0, 0.40), (0, 0.0, 0.66)], 0.013, TIMBER, n=5)
    g.ball(0, 0.0, 0.52, (0.06, 0.06, 0.07), "#8BA33A", n=8, rings=5, rough=0, kind=GLAZE)
    g.ball(0, 0.0, 0.60, 0.034, RED, n=7, rings=4, rough=0, kind=GLAZE)


@thing("cheese")
def cheese(g):
    pts = [(-0.50, -0.20), (0.42, -0.24), (0.47, 0.05), (0.34, 0.26)]
    g.deck(pts, 0.0, 0.40, "#FFD25A", bev=0.02, side="#FFC233")
    hole = "#D8942A"
    for x, z, r in ((-0.22, 0.20, 0.075), (0.02, 0.28, 0.055), (0.12, 0.12, 0.085), (0.31, 0.27, 0.065), (-0.03, 0.09, 0.035)):
        y = -0.20 - 0.04 * (x + 0.5) / 0.92
        g.plate(circle(r, 10, x, z), y - 0.006, y + 0.02, hole, bev=0.004, hidden=True)
    for x, y, r in ((0.10, -0.06, 0.07), (0.32, 0.05, 0.055), (-0.18, -0.10, 0.045)):
        g.deck(circle(r, 10, x, y), 0.38, 0.406, hole, bev=0.004, hidden=True)


@thing("ham")
def ham(g):
    with g.at(0.04, 0.06, 0.29, rz=-0.35):
        with g.aside():
            g.lathe([(0, -0.40), (0.05, -0.40), (0.06, -0.30), (0.12, -0.20), (0.22, -0.05), (0.27, 0.14), (0.285, 0.26), (0.275, 0.33)], "#B0562E", n=16, caps=False, kind=GLAZE)
            g.lathe([(0.278, 0.32), (0.265, 0.345), (0.215, 0.35), (0.06, 0.352), (0.055, 0.375), (0, 0.38)], [CREAM, CREAM, PINK, WHITE, WHITE], n=16, caps=False)
            g.ball(0, 0, -0.42, (0.075, 0.05, 0.06), WHITE, n=8, rings=5, rough=0.05)
    for i, (x, a) in enumerate(((-0.10, 0.10), (0.12, 0.16))):
        with g.lean(52 - 4 * i, x, -0.36 - 0.05 * i, 0.0, rz=a):
            g.plate(circle(0.19, 14, 0, 0.17, ry=0.17), -0.02, 0.012, CREAM)
            g.plate(circle(0.16, 14, 0, 0.17, ry=0.14), -0.028, 0.0, PINK, hidden=True)


@thing("butter")
def butter(g):
    """A block on its dish with two slices off it, and the knife."""
    g.dish(0.52, SEA, ry=0.36)
    z, y = 0.06, "#FFD84F"
    g.b(0.10, 0.05, z, 0.48, 0.27, 0.25, y, r=0.035)
    for x, a, c in ((-0.205, -0.26, "#FFE587"), (-0.30, -0.62, "#FFEBA0")):
        with g.at(x, 0.05, z + 0.005, ry=a):
            g.b(0, 0, 0, 0.055, 0.265, 0.245, c, r=0.018)
    # The knife lies over the rim, a curl on its tip.
    with g.at(-0.02, -0.24, 0.105, rz=-0.08, rx=-0.10):
        g.deck([(-0.30, -0.035), (0.10, -0.035), (0.10, 0.030), (-0.22, 0.045), (-0.30, 0.02)], 0, 0.018, "#C6CDDC", bev=0.006, kind=METAL)
        g.rod([(0.08, -0.002, 0.012), (0.20, -0.002, 0.014), (0.46, -0.002, 0.016)], [0.026, 0.032, 0.040], CORAL, n=8, kind=GLAZE)


@thing("cup")
def cup(g):
    mug(g, 0.34, 0.62, CORAL, "#8E3A28", n=18, low=0.35)
    for i in range(7):
        a = 2 * PI * i / 7 - 1.55
        with g.at(0.335 * math.cos(a), 0.335 * math.sin(a), 0.34, rz=a + PI / 2):
            g.plate(circle(0.055, 9), -0.018, 0.02, SUNNY, bev=0.006, hidden=True)


@thing("glass")
def glass(g):
    """A fluted tumbler, as every bar has it."""
    first = len(g.c)
    side = [(0.225, 0), (0.248, 0.02), (0.258, 0.09), (0.30, 0.60), (0.312, 0.74)]
    with g.firm():
        g.lathe([(0.225, 0), (0.248, 0.02), (0.255, 0.085), (0.262, 0.115), (0.296, 0.56), (0.302, 0.60), (0.312, 0.74)], ICE, n=24, caps=False, whole=True, kind=GLASS)
        g.lathe([(0.312, 0.74), (0.302, 0.752), (0.288, 0.744)], WHITE, n=24, caps=False, whole=True, kind=GLASS)
        g.lathe([(0.288, 0.744), (0.245, 0.16), (0, 0.15)], "#8CC3CC", n=24, caps=False, whole=True, kind=GLASS)
    # Thick, dark glass at the foot, clear glass above, and light and shade from flute to flute.
    v = g.v[first]
    up, turn = v[:, 2:3], np.round(np.arctan2(v[:, 1], v[:, 0]) / (2 * PI) * 24).astype(int)[:, None] % 2
    c = np.where(up < 0.10, lin("#5FAFBC"), lin("#A9DAE0") + (lin("#C3E6EA") - lin("#A9DAE0")) * np.clip((up - 0.1) / 0.6, 0, 1))
    g.c[first] = np.where((turn == 1) & (up > 0.03) & (up < 0.58), c * lin("#A6D3DA") ** 0.8, c)
    g.gleam(side, -40, 15, 0.13, 0.69)
    g.gleam(side, -21, 5, 0.22, 0.60)
    g.gleam(side, 46, 7, 0.14, 0.52)
    g.gleam(side, 5, 40, 0.025, 0.075, "#C6EDF2")


@thing("glass-of-water")
def glass_of_water(g):
    tumbler(g, 0.30, 0.76, "#3D9BD6", 0.78, "#8FD3F0")
    for x, z, r in ((-0.12, 0.24, 0.035), (0.10, 0.36, 0.028), (0.03, 0.16, 0.022), (-0.04, 0.46, 0.024)):
        g.bead(x, -math.sqrt(max((0.245 + 0.075 * z) ** 2 - x * x, 0)), z, r, "#D6F1FA")
    with g.at(0.03, -0.02, 0.60, 0.3, 0.2, 0.5):
        g.b(0, 0, -0.06, 0.17, 0.17, 0.15, "#E8F6FB", r=0.03, kind=GLASS)


@thing("bill")
def bill(g):
    g.dish(0.46, "#7A4A2C", ry=0.30)
    pts = [(-0.21, 0.02), (0.21, 0.02), (0.21, 0.78)] + [(0.21 - 0.42 * i / 12, 0.78 + (0.035 if i % 2 else 0)) for i in range(1, 12)] + [(-0.21, 0.78)]
    with g.lean(18, -0.05, 0.02, 0.05, rz=0.12):
        g.plate(pts, -0.018, 0.018, WHITE, bev=0.006)
        g.lines(-0.16, 0.69, -0.028, (0.17, 0.14, 0.18, 0.12), INK, gap=0.105, h=0.032)
        for i in range(4):
            g.plate(rect(0.075, 0.032, 0, 0.12, 0.69 - 0.105 * i), -0.028, -0.01, BLUE, bev=0.004, hidden=True)
        g.plate(rect(0.32, 0.05, 0, 0, 0.23), -0.030, -0.01, CORAL, bev=0.005, hidden=True)
    coin(g, 0.26, -0.13, 0.06, 0.085)
    coin(g, 0.27, -0.12, 0.10, 0.085)
    coin(g, 0.12, -0.20, 0.06, 0.07, "#D98A4A")


def coin(g, x, y, z, r, color="#F2B632"):
    with g.at(x, y, z):
        g.lathe([(r * 0.94, 0), (r, 0.008), (r, 0.032), (r * 0.86, 0.04), (r * 0.80, 0.030), (0, 0.030)], color, n=14, caps=False, kind=METAL)


def coin_up(g, x, y, z, r, color="#F2B632", lean=12, rz=0.0, mark=True, n=18):
    """A coin that stands on its edge."""
    with g.at(x, y, z, rz=rz):
        with g.at(rx=-math.radians(lean)):
            with g.facing(0, 0, r):
                g.lathe([(r * 0.94, -r * 0.13), (r, -r * 0.1), (r, r * 0.10), (r * 0.90, r * 0.14), (r * 0.80, r * 0.09), (0, r * 0.09)], color, n=n, caps=False, kind=METAL)
            if mark:
                g.plate(star(r * 0.52, r * 0.24, 5, 0, r), -r * 0.15, -r * 0.05, mix(color, BROWN, 0.35), bev=0.006, hidden=True, kind=METAL)


@thing("spoon")
def spoon(g):
    g.b(0, 0.17, 0, 0.30, 0.10, 0.17, TIMBER, r=0.03, kind=WOOD)
    with g.lean(38, 0, -0.12, 0.02, rz=0.45):
        g.plate([(-0.030, 0.0), (0.030, 0.0), (0.045, 0.06), (0.024, 0.20), (0.020, 0.58), (-0.020, 0.58), (-0.024, 0.20), (-0.045, 0.06)], -0.022, 0.016, STEEL, kind=METAL)
        with g.facing(0, 0, 0.76):
            with g.at(s=(0.15 / 0.2, 1, 1)):
                g.lathe([(0, -0.07), (0.12, -0.055), (0.19, 0.0), (0.205, 0.03), (0.19, 0.036), (0.12, -0.015), (0, -0.035)], [STEEL, STEEL, STEEL, WHITE, mix(STEEL, NAVY, 0.25), mix(STEEL, NAVY, 0.30)], n=16, caps=False, kind=METAL)


# Unit 5 --------------------------------------------------------------------------------------------------

@thing("meat")
def meat(g):
    g.easel(0.6)
    pts = smooth([(-0.42, 0.16), (-0.28, 0.05), (0.02, 0.06), (0.26, 0.10), (0.44, 0.26), (0.47, 0.46), (0.30, 0.62), (0.02, 0.60), (-0.16, 0.66), (-0.38, 0.60), (-0.49, 0.38), (-0.42, 0.16)], 22)[:-1]
    c = np.mean(pts, 0)
    k = lambda f: [tuple(c + (np.array(p) - c) * f) for p in pts]
    with g.lean(16):
        g.plate(pts, -0.07, 0.08, "#F6DCCB", bev=0.03)
        g.plate(k(0.86), -0.095, 0.0, "#C92F38", bev=0.02, hidden=True, kind=GLAZE)
        g.rod(smooth([(-0.02, -0.10, 0.58), (0.02, -0.10, 0.42), (-0.10, -0.10, 0.30), (-0.30, -0.10, 0.28)], 7), [0.05, 0.045, 0.05, 0.05, 0.045, 0.04, 0.045], "#F6DCCB", n=6)
        g.rod(smooth([(0.02, -0.095, 0.42), (0.12, -0.095, 0.30), (0.26, -0.095, 0.30)], 5), [0.04, 0.03, 0.022, 0.018, 0.01], "#F6DCCB", n=5)
        for a, b in (((-0.34, 0.50), (-0.20, 0.44)), ((0.20, 0.50), (0.34, 0.42)), ((0.12, 0.19), (0.26, 0.21))):
            g.rod([(a[0], -0.094, a[1]), (b[0], -0.094, b[1])], [0.016, 0.006], "#F3B5AC", n=4)


def fish_body(g, long, high, wide, back, belly, tail, n=12):
    """A fish that swims to the left, its middle at the origin."""
    prof = [(0, -0.5), (0.45, -0.44), (0.80, -0.32), (1.0, -0.12), (0.92, 0.12), (0.58, 0.32), (0.26, 0.45), (0.20, 0.5)]
    v, c, f = [], [], []
    for r, x in prof:
        for i in range(n):
            a = 2 * PI * i / n
            z = math.sin(a)
            v.append((x * long, -math.cos(a) * r * wide * (1 - 0.12 * abs(z)), z * r * high))
            c.append(mix(belly, back, min(max((z + 0.15) / 0.5, 0), 1)))
    for i in range(len(prof) - 1):
        for j in range(n):
            a, b = i * n + j, i * n + (j + 1) % n
            f.append([a, a + n, b + n, b])
    first = len(g.c)
    g.add(v, f, WHITE, kind=GLASS, face=None)
    # Outside is outside whichever way the rings were strung.
    g.c[first] = np.array(c)
    g.plate([(long * 0.46, 0.0), (long * 0.72, high * 0.95), (long * 0.66, 0.0), (long * 0.72, -high * 0.95)], -0.025, 0.025, tail, bev=0.012)


@thing("fish")
def fish(g):
    g.dish(0.52, CHALK, ry=0.30, rim=SEA)
    with g.at(-0.05, 0.0, 0.32, rx=-0.10):
        fish_body(g, 0.72, 0.21, 0.13, CORAL, "#FFD9A8", "#D9492F")
        g.plate([(-0.14, 0.17), (0.18, 0.12), (0.12, 0.30), (-0.02, 0.33)], -0.02, 0.02, "#D9492F")
        g.plate([(-0.06, -0.17), (0.10, -0.15), (0.12, -0.25)], -0.02, 0.02, "#D9492F")
        g.leaf(-0.06, -0.13, -0.02, 0.17, 0.10, "#D9492F", rx=0.3, ry=1.9)
        g.flat_eye(-0.245, -0.075, 0.05, 0.047, rz=-0.3)
        g.rod(arc(-0.16, 0.0, 0.15, 62, -62, 6, y=-0.115)[::-1], 0.009, "#D9492F", n=4)
        for x, z in ((-0.02, 0.05), (0.09, 0.04), (0.04, -0.045), (0.17, -0.02)):
            g.rod(arc(x - 0.02, z, 0.04, 60, -60, 4, y=-0.128 + abs(x) * 0.12), 0.007, "#D9492F", n=4)
    for x in (0.20, 0.34):
        with g.lean(60, x, -0.24, 0.07, rz=0.3):
            g.plate(circle(0.10, 12, 0, 0.05), -0.015, 0.012, "#F2C230")
            g.plate(circle(0.075, 10, 0, 0.05), -0.022, 0, "#FBE88F", hidden=True)


@thing("chicken")
def chicken(g):
    g.dish(0.56, SEA, ry=0.42)
    brown = "#CF7F33"
    with g.at(0.02, 0.02, 0.30):
        g.blob((0.36, 0.27, 0.25), brown, rings=9, n=16, rough=0.05, kind=GLAZE)
    for s in (-1, 1):
        with g.at(0.10, s * 0.19 - 0.02, 0.25, ry=-0.35, rz=s * 0.28):
            g.blob((0.23, 0.12, 0.15), "#DE9242", rings=7, n=11, rough=0.04, kind=GLAZE)
        g.rod([(0.26, s * 0.22, 0.28), (0.46, s * 0.17, 0.42)], [0.075, 0.034], "#DE9242", n=8, kind=GLAZE)
        g.rod([(0.45, s * 0.17, 0.415), (0.53, s * 0.15, 0.465)], 0.026, WHITE, n=6)
        for q in (-1, 1):
            g.ball(0.54, s * 0.15 + q * 0.024, 0.475, 0.032, WHITE, n=7, rings=4, rough=0)
        with g.at(-0.16, s * 0.24, 0.30, ry=0.5, rz=-s * 0.2):
            g.blob((0.14, 0.06, 0.09), "#C2712B", rings=5, n=9, rough=0.03, kind=GLAZE)
    for i in range(7):
        a = 2 * PI * i / 7 + 0.4
        g.ball(0.44 * math.cos(a), 0.32 * math.sin(a), 0.10, (0.09, 0.07, 0.05), (LEAF, GREEN, "#E8B94A")[i % 3], n=7, rings=4, rough=0.15)


@thing("egg")
def egg(g):
    g.lathe([(0.25, 0), (0.26, 0.03), (0.10, 0.09), (0.09, 0.15), (0.22, 0.22), (0.29, 0.36), (0.29, 0.42), (0.26, 0.42), (0.20, 0.30), (0, 0.27)], [SEA] * 5 + [SUNNY, SUNNY, SEA, SEA], n=18, caps=False, kind=GLAZE)
    with g.at(0, 0, 0.52):
        g.lathe([(0, -0.27), (0.17, -0.22), (0.25, -0.08), (0.255, 0.05), (0.20, 0.22), (0.10, 0.33), (0, 0.36)], "#EFC79B", n=18, caps=False)
        for a, z, r in ((-1.9, 0.10, 0.016), (-1.3, 0.16, 0.014), (-1.6, 0.02, 0.018), (-2.4, 0.04, 0.013), (-0.8, 0.05, 0.015), (-1.1, 0.24, 0.011)):
            q = 0.25 - max(z, 0) * 0.30
            g.bead(q * math.cos(a), q * math.sin(a), z, r, "#B9824F")


@thing("rice")
def rice(g):
    """Heaped in a bowl, with a wooden spoon standing in it."""
    g.bowl(0.44, 0.34, BLUE, lip=CHALK, fill=WHITE, level=0.9)
    with g.at(0, 0, 0.27):
        g.blob((0.385, 0.385, 0.25), "#FFFDF6", rings=7, n=16, rough=0.05, flat=0.0)
    r = g.rng
    for i in range(44):
        a, e = r.uniform(PI, 2 * PI) if i % 4 else r.uniform(0, PI), r.uniform(0.15, 1.45)
        with g.at(0.385 * math.cos(a) * math.cos(e), 0.385 * math.sin(a) * math.cos(e), 0.275 + 0.250 * math.sin(e), r.uniform(-0.5, 0.5), r.uniform(-0.5, 0.5), r.uniform(0, 3)):
            g.add([(-0.046, 0, 0), (0, -0.020, 0), (0.046, 0, 0), (0, 0.020, 0), (0, 0, 0.024)], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]], WHITE if i % 3 else "#DCD0B6")
    with g.at(0.10, 0.06, 0.42, ry=0.52, rx=-0.10):
        g.rod([(0, 0, 0), (0, 0, 0.36)], [0.028, 0.024], TIMBER, n=7, caps=False, kind=WOOD)
        with g.facing(0, 0, 0.48):
            g.lathe([(0.03, -0.055), (0.085, -0.035), (0.118, 0.012), (0.110, 0.024), (0.07, -0.004), (0, -0.014)], [TIMBER, TIMBER, "#C08A54", "#8F5B31", "#8F5B31"], n=16, caps=False, kind=WOOD)


@thing("soup")
def soup(g):
    g.dish(0.56, CHALK)
    with g.at(0, 0, 0.05):
        g.bowl(0.44, 0.27, CORAL, lip=CHALK, fill="#F09A2C", level=0.86, n=18)
        for x, y, c in ((-0.18, -0.12, GREEN), (0.05, -0.20, RED), (0.12, 0.10, LEAF), (-0.10, 0.12, RED), (-0.26, 0.03, LEAF), (0.0, -0.03, CREAM)):
            g.b(x, y, 0.22, 0.065, 0.065, 0.035, c, r=0.015)
        g.rod(smooth([(0.10, -0.02, 0.24), (0.26, 0.05, 0.33), (0.50, 0.14, 0.52)], 5), [0.03, 0.02, 0.02, 0.022, 0.03], STEEL, n=6, kind=METAL)
    g.steam(-0.12, 0.08, 0.36, 0.34)
    g.steam(0.03, 0.12, 0.36, 0.28)


@thing("salad")
def salad(g):
    g.bowl(0.46, 0.32, "#B57A45", lip="#D29A62", fill=GREEN, level=0.85, n=18)
    r = g.rng
    for i in range(13):
        a = 2 * PI * i / 13 + r.uniform(-0.1, 0.1)
        k = 0.30 if i % 2 else 0.36
        with g.at(k * math.cos(a), k * math.sin(a), 0.24, rz=a - PI / 2):
            g.leaf(0, 0, 0, 0.30, 0.25, (LEAF, "#8FC153", GREEN)[i % 3], rx=-0.55 - r.uniform(0, 0.35))
    for x, y in ((-0.12, -0.20), (0.16, -0.14), (0.0, 0.12)):
        g.ball(x, y, 0.38, 0.095, RED, n=10, rings=6, rough=0, kind=GLAZE)
    for x, y, a in ((0.04, -0.27, 0.9), (-0.20, 0.02, 0.5), (0.21, 0.06, 0.5)):
        with g.at(x, y, 0.38, a, 0.1, 0.2):
            g.deck(circle(0.095, 11), -0.018, 0.018, "#DDEFB2", side="#4F8A3A")
    g.ball(0.02, -0.03, 0.43, (0.10, 0.09, 0.06), "#FFF9EC", n=8, rings=5, rough=0.02)
    g.ball(0.02, -0.05, 0.475, (0.05, 0.05, 0.03), "#F5B72C", n=8, rings=4, rough=0)


@thing("potato")
def potato(g):
    first = len(g.v)
    with g.firm(), g.at(-0.06, 0.07, 0.25, ry=0.14, rz=0.2):
        g.blob((0.42, 0.28, 0.26), "#B07A3E", rings=9, n=16, rough=0.10)
    with g.firm(), g.at(0.25, -0.25, 0.165, rz=-0.30):
        g.blob((0.25, 0.15, 0.165), "#B07A3E", rings=8, n=16, rough=0.03)
        g.shaded(first, lambda v, c: c + (lin("#D9A862") - c) * np.clip(v[:, 2:3] / 0.5, 0, 1) * 0.55 - 0.10 * c * (np.sin(v[:, 0:1] * 31 + v[:, 2:3] * 23) > 0.55))
        with g.at(rx=-0.30):
            g.plate(circle(0.222, 18, 0, 0.0, ry=0.145), -0.165, -0.06, "#FFE07A", bev=0.018)
            g.plate(circle(0.165, 14, 0, 0.0, ry=0.098), -0.170, -0.16, "#FFF0B0", bev=0.004, hidden=True)
    # The eyes lie on the skin, wherever that is.
    v = np.concatenate(g.v[first:first + 1])
    for x, z in ((-0.32, 0.32), (-0.14, 0.26), (0.04, 0.38), (-0.24, 0.15), (-0.10, 0.42), (0.20, 0.36)):
        near = v[np.argsort((v[:, 0] - x) ** 2 + (v[:, 2] - z) ** 2 + 9.0 * (v[:, 1] > 0.07))[:4]]
        px, py, pz = near.mean(0)
        g.ball(px, py + 0.002, pz, (0.034, 0.024, 0.017), "#6B4420", n=7, rings=4, rough=0)


@thing("tomato")
def tomato(g):
    ribs(g, -0.12, 0.05, 0.27, 0.32, 0.27, RED, 6)
    for i in range(6):
        g.leaf(-0.12, 0.05, 0.525, 0.21, 0.075, GREEN, rx=1.45, rz=i * PI / 3 + 0.2)
    g.rod([(-0.12, 0.05, 0.52), (-0.10, 0.04, 0.63)], [0.028, 0.02], GREEN, n=6)
    with g.lean(16, 0.27, -0.24, 0.0, rz=-0.25):
        g.plate(circle(0.20, 16, 0, 0.19), -0.035, 0.08, RED, bev=0.02, kind=GLAZE)
        g.plate(circle(0.165, 14, 0, 0.19), -0.045, -0.01, "#F0705C", hidden=True)
        for i in range(4):
            a = PI / 2 * i + PI / 4
            g.plate(circle(0.055, 9, 0.085 * math.cos(a), 0.19 + 0.085 * math.sin(a), ry=0.05), -0.056, -0.03, "#F7B267", bev=0.008, hidden=True)


def ribs(g, x, y, z, r, h, color, k, n=24, deep=0.05, kind=GLAZE, rings=8):
    """A round fruit with k soft ribs."""
    v, f = [], []
    for i in range(rings + 1):
        a = -PI / 2 + PI * i / rings
        for j in range(n):
            t = 2 * PI * j / n
            q = 1 - deep * (0.5 + 0.5 * math.cos(k * t)) * math.cos(a) ** 0.5 if abs(a) < PI / 2 - 1e-6 else 1
            v.append((x + r * math.cos(a) * q * math.cos(t), y + r * math.cos(a) * q * math.sin(t), z + h * math.sin(a) * (1 - 0.10 * math.sin(a) ** 6)))
    for i in range(rings):
        for j in range(n):
            a, b = i * n + j, i * n + (j + 1) % n
            f.append([a, b, b + n, a + n] if 0 < i < rings - 1 else ([a, b + n, a + n] if i == 0 else [a, b, a + n]))
    g.add(v, f, color, kind=kind)


@thing("onion")
def onion(g):
    """A whole one and a half, for its rings tell it from every other bulb."""
    skin, dark, light = lin("#C9752B"), lin("#8A4616"), lin("#EDB062")
    first = len(g.v)
    with g.firm(), g.at(-0.10, 0.06, 0):
        g.lathe([(0, 0.05), (0.12, 0.05), (0.28, 0.13), (0.37, 0.29), (0.35, 0.43), (0.22, 0.56), (0.09, 0.67), (0.055, 0.80), (0.075, 0.91), (0, 0.88)], "#C9752B", n=24, caps=False, whole=True, kind=GLAZE)

    def paint(v, c):
        turn = np.round(np.arctan2(v[:, 1] - 0.06, v[:, 0] + 0.10) / (2 * PI) * 24).astype(int)
        k = np.array([0.0, 0.55, 0.12, 0.8, 0.05, 0.4])[turn % 6][:, None]
        c = skin + (dark - skin) * k
        c = c + (light - c) * np.clip(1 - np.abs(v[:, 2:3] - 0.36) / 0.16, 0, 1) * 0.35
        return c + (dark - c) * np.clip((v[:, 2:3] - 0.60) / 0.25, 0, 0.6)
    g.shaded(first, paint)
    for i in range(6):
        a = 2 * PI * i / 6 + 0.2
        g.rod([(-0.10 + 0.05 * math.cos(a), 0.06 + 0.05 * math.sin(a), 0.07), (-0.10 + 0.12 * math.cos(a), 0.06 + 0.12 * math.sin(a), 0.0)], [0.014, 0.006], CREAM, n=4)
    for i in range(3):
        g.leaf(-0.10, 0.06, 0.82, 0.18, 0.07, "#D99A4E", rx=0.35, rz=2.1 * i)
    with g.at(0.27, -0.27, 0.215, rz=0.25):
        with g.at(rx=PI / 2 - 0.42):
            r = 0.215
            g.lathe([(0, -0.17), (0.11, -0.145), (0.185, -0.075), (r, 0.0), (r * 0.965, 0.012)], "#C9752B", n=20, caps=False, kind=GLAZE)
            rings = [0.965, 0.86, 0.80, 0.66, 0.60, 0.45, 0.39, 0.22, 0.16, 0.0]
            for i, (a, b) in enumerate(zip(rings, rings[1:])):
                g.lathe([(r * a, 0.012), (r * b, 0.012)], "#FFF4DC" if i % 2 == 0 else "#A868A4", n=20, caps=False, kind=GLAZE)


@thing("apple")
def apple(g):
    g.lathe(smooth([(0, 0.05), (0.10, 0.0), (0.22, 0.03), (0.34, 0.20), (0.40, 0.42), (0.36, 0.60), (0.22, 0.69), (0.10, 0.665), (0, 0.60)], 14)[:-1] + [(0, 0.60)], "#C9302C", n=26, caps=False, kind=GLAZE)
    g.rod(smooth([(0, 0, 0.60), (0.01, 0, 0.74), (0.07, 0, 0.86)], 5), [0.022, 0.02, 0.02, 0.022, 0.03], BROWN, n=6)
    g.leaf(0.02, 0, 0.74, 0.34, 0.19, LEAF, rx=0.25, ry=1.15)


@thing("orange")
def orange(g):
    with g.at(-0.10, 0.06, 0.33):
        g.blob(0.33, "#F58A1F", rings=10, n=18, rough=0.012)
        g.ball(0, 0, 0.325, (0.045, 0.045, 0.02), GREEN, n=6, rings=3, rough=0)
        g.leaf(0.0, 0, 0.32, 0.26, 0.14, GREEN, rx=0.3, ry=1.2)
    with g.lean(20, 0.26, -0.24, 0.0, rz=-0.3):
        g.plate(circle(0.235, 18, 0, 0.23), -0.03, 0.12, "#F07A10", bev=0.025)
        g.plate(circle(0.205, 16, 0, 0.23), -0.04, -0.01, "#FFEBC4", hidden=True)
        for i in range(8):
            a = 2 * PI * i / 8
            q = lambda r, t: (r * math.cos(t), 0.23 + r * math.sin(t))
            g.plate([q(0.03, a), q(0.165, a - 0.30), q(0.18, a), q(0.165, a + 0.30)], -0.052, -0.02, "#FF9A2E", bev=0.010, hidden=True, kind=GLAZE)


@thing("banana")
def banana(g):
    def one(turn_, color):
        with g.at(0, 0, 0, rz=turn_):
            p = smooth([(-0.46, 0, 0.40), (-0.38, 0, 0.22), (-0.16, 0, 0.09), (0.12, 0, 0.09), (0.34, 0, 0.24), (0.44, 0, 0.48), (0.45, 0, 0.60)], 11)
            g.rod(p, [0.022, 0.065, 0.092, 0.10, 0.104, 0.104, 0.10, 0.09, 0.068, 0.032, 0.034], color, n=7, kind=CLAY)
            g.ball(-0.465, 0, 0.415, 0.028, BROWN, n=6, rings=4, rough=0)
            g.b(0.452, 0, 0.59, 0.075, 0.075, 0.05, "#7A5A24", r=0.015)
    one(0.10, "#FFD233")
    with g.at(0.03, 0.15, 0.0):
        one(-0.14, "#F6C026")


@thing("lemon")
def lemon(g):
    with g.at(-0.06, 0.05, 0.26, ry=-0.22):
        with g.aside():
            g.lathe([(0, -0.44), (0.055, -0.42), (0.085, -0.35), (0.19, -0.26), (0.265, -0.09), (0.265, 0.09), (0.19, 0.26), (0.08, 0.35), (0.06, 0.41), (0, 0.42)], "#FFD92E", n=22, caps=False)
    g.leaf(0.33, 0.05, 0.35, 0.28, 0.14, GREEN, ry=-0.4, rx=-0.2)
    with g.lean(20, 0.24, -0.26, 0.0, rz=-0.3):
        g.plate(circle(0.185, 16, 0, 0.18), -0.03, 0.05, "#FFD92E", bev=0.02)
        g.plate(circle(0.155, 14, 0, 0.18), -0.04, -0.01, "#FFFBE0", hidden=True)
        for i in range(7):
            a = 2 * PI * i / 7
            q = lambda r, t: (r * math.cos(t), 0.18 + r * math.sin(t))
            g.plate([q(0.025, a), q(0.125, a - 0.33), q(0.135, a), q(0.125, a + 0.33)], -0.05, -0.02, "#FBE560", bev=0.008, hidden=True, kind=GLAZE)


@thing("chocolate")
def chocolate(g):
    g.easel(0.52)
    with g.lean(17, 0, 0, 0.06, rz=0.0):
        g.plate(rect(0.50, 0.80, 0.02, 0, 0.42), -0.03, 0.05, "#5A2E1B", kind=GLAZE)
        for i in range(3):
            for j in range(3):
                g.b(-0.155 + 0.155 * i, -0.045, 0.38 + 0.148 * j, 0.135, 0.05, 0.128, "#7A4227", r=0.024, kind=GLAZE)
        z = 0.40
        zig = [(-0.27, 0.0), (0.27, 0.0), (0.27, z)] + [(0.27 - 0.54 * i / 10, z + (0.05 if i % 2 else 0)) for i in range(1, 10)] + [(-0.27, z)]
        g.plate(zig, -0.065, 0.07, "#D9DCE8", bev=0.01, kind=METAL)
        g.plate(rect(0.555, 0.33, 0.01, 0, 0.165), -0.078, 0.08, CORAL, bev=0.012)
        g.plate(rect(0.56, 0.10, 0.0, 0, 0.17), -0.086, 0.0, SUNNY, bev=0.006, hidden=True)


@thing("ice-cream")
def ice_cream(g):
    g.lathe([(0.24, 0), (0.24, 0.05), (0.13, 0.09), (0.12, 0.20), (0.15, 0.22), (0.13, 0.225), (0.08, 0.10)], TIMBER, n=14, caps=False, kind=WOOD)
    g.lathe([(0.02, 0.06), (0.05, 0.10), (0.245, 0.60), (0.265, 0.62), (0.26, 0.66), (0.20, 0.67)], "#DDA055", n=18, caps=False)
    for i in range(6):
        for s in (-1, 1):
            a = 2 * PI * i / 6
            p = []
            for k in range(4):
                t, r, z = a + s * 0.55 * k, 0.095 + 0.052 * k, 0.21 + 0.13 * k
                p.append((r * math.cos(t), r * math.sin(t), z))
            g.rod(p, 0.011, "#B87A35", n=3, caps=False)
    for x, y, z, r, c in ((-0.13, -0.05, 0.76, 0.185, "#F59AAE"), (0.14, 0.0, 0.76, 0.18, "#FFF0C9"), (0.0, -0.01, 0.96, 0.18, "#7A4A2E")):
        g.ball(x, y, z, (r, r, r * 0.92), c, n=12, rings=7, rough=0.06)
    g.ball(0.01, -0.02, 1.15, 0.055, "#C8202E", n=8, rings=5, rough=0, kind=GLAZE)


def wine_glass(g, x, y, h, fill):
    with g.at(x, y, 0):
        s = h / 0.72
        g.lathe([(0.17 * s, 0), (0.17 * s, 0.015 * s), (0.03 * s, 0.04 * s), (0.022 * s, 0.28 * s), (0.10 * s, 0.33 * s), (0.185 * s, 0.44 * s), (0.18 * s, 0.56 * s), (0.155 * s, 0.72 * s), (0.142 * s, 0.72 * s), (0.165 * s, 0.56 * s), (0, 0.56 * s)],
                [ICE, ICE, ICE, ICE, fill, fill, ICE, WHITE, ICE, fill], n=16, caps=False, kind=GLASS)


@thing("wine")
def wine(g):
    bottle_shape(g, -0.17, 0.08, 0.98, "#2F6B45", label=CREAM, cap="#8E1F33")
    wine_glass(g, 0.20, -0.10, 0.66, "#9C1F38")
    for i, (dx, dz) in enumerate(((0, 0), (-0.03, 0.045), (0.03, 0.045), (-0.06, 0.09), (0, 0.09), (0.06, 0.09))):
        g.bead(-0.17 + dx, 0.08 - 0.150, 0.22 + dz, 0.027, PLUM)


def bottle_shape(g, x, y, h, color, label=None, cap=None, n=16, r=0.145):
    with g.at(x, y, 0, s=h):
        r = r / h
        # Bottle and label keep the same corners, so that neither cuts through the other.
        with g.firm():
            g.lathe([(r * 0.92, 0), (r, 0.02), (r, 0.56), (r * 0.86, 0.66), (r * 0.42, 0.76), (r * 0.36, 0.80), (r * 0.36, 0.93)], color, n=n, kind=GLASS, caps=False)
            if label is not None:
                g.lathe([(r * 1.0, 0.14), (r * 1.035, 0.15), (r * 1.035, 0.45), (r * 1.0, 0.46)], label, n=n, caps=False)
        g.lathe([(r * 0.46, 0.92), (r * 0.46, 0.96), (r * 0.40, 1.0), (0, 1.0)], cap or color, n=10, kind=GLAZE, caps=False)
        if cap:
            g.lathe([(r * 0.40, 0.80), (r * 0.42, 0.92)], cap, n=10, caps=False, kind=GLAZE)


@thing("beer")
def beer(g):
    n = 14
    g.lathe([(0.27, 0), (0.285, 0.03), (0.265, 0.08), (0.27, 0.56), (0.285, 0.60)], [ICE, ICE, "#F0A21C", "#F6B93A"], n=n, caps=False, kind=GLASS)
    for i in range(n // 2):
        a = 2 * PI * (i + 0.5) / (n // 2)
        g.rod([(0.268 * math.cos(a), 0.268 * math.sin(a), 0.13), (0.272 * math.cos(a), 0.272 * math.sin(a), 0.50)], 0.028, "#FFD071", n=5, kind=GLASS)
    g.rod(arc(0.27, 0.32, 0.17, 95, -95, 8, rz=0.19), 0.045, ICE, n=7, kind=GLASS)
    for i in range(9):
        a = 2 * PI * i / 9
        g.ball(0.21 * math.cos(a), 0.21 * math.sin(a), 0.63, (0.105, 0.105, 0.085), WHITE, n=8, rings=5, rough=0.05)
    g.ball(0, 0, 0.69, (0.23, 0.23, 0.12), WHITE, n=10, rings=5, rough=0.06)
    g.ball(-0.19, -0.225, 0.50, (0.055, 0.045, 0.10), WHITE, n=8, rings=5, rough=0)


@thing("menu")
def menu(g):
    for s in (-1, 1):
        with g.at(0, 0.10, 0, rz=s * 0.42):
            with g.at(s * 0.215, 0, 0):
                g.plate(rect(0.43, 0.74, 0.015, 0, 0.37), -0.02, 0.02, CORAL)
                g.plate(rect(0.37, 0.66, 0.01, 0, 0.37), -0.032, 0, CREAM, hidden=True)
                if s < 0:
                    for x in (-0.115, -0.085, -0.055):
                        g.rod([(x, -0.036, 0.60), (x, -0.036, 0.47)], 0.010, INK, n=4)
                    g.rod([(-0.115, -0.036, 0.47), (-0.085, -0.036, 0.43), (-0.055, -0.036, 0.47)], 0.010, INK, n=4)
                    g.rod([(-0.085, -0.036, 0.44), (-0.085, -0.036, 0.14)], 0.014, INK, n=4)
                    g.plate([(0.065, 0.36), (0.095, 0.36), (0.095, 0.60), (0.05, 0.54)], -0.042, -0.02, INK, bev=0.004, hidden=True)
                    g.rod([(0.08, -0.036, 0.37), (0.08, -0.036, 0.14)], 0.014, INK, n=4)
                else:
                    for i, c in enumerate((RED, LEAF, SUNNY, BLUE)):
                        g.disc(-0.125, 0.60 - 0.145 * i, -0.044, 0.032, c, n=8)
                        g.lines(-0.07, 0.61 - 0.145 * i, -0.044, (0.20, 0.13), "#8A6A4A", gap=0.045, h=0.02)


# Unit 7 --------------------------------------------------------------------------------------------------

@thing("bottle")
def bottle(g):
    bottle_shape(g, 0, 0, 1.0, "#3FA88A", r=0.19, n=18)
    g.lathe([(0.055, 0.94), (0.065, 1.0), (0.068, 1.07), (0.06, 1.08), (0, 1.08)], "#D0A061", n=10, caps=False)
    # A paper label with a wave, so that it is a bottle of something.
    g.plate(rect(0.21, 0.24, 0.03, 0, 0.30), -0.205, -0.15, CREAM, bev=0.006, hidden=True)
    for i in (0, 1):
        g.rod([(x, -0.208, 0.275 + 0.055 * i + 0.014 * math.sin(x * 42)) for x in np.linspace(-0.075, 0.075, 7)], 0.009, (SEA, BLUE)[i], n=4, caps=False)


@thing("bag")
def bag(g):
    v, f = [], []
    for z, w, d in ((0.0, 0.27, 0.14), (0.02, 0.29, 0.15), (0.30, 0.30, 0.17), (0.58, 0.30, 0.15), (0.60, 0.29, 0.14), (0.52, 0.27, 0.12), (0.30, 0.24, 0.10)):
        v += [(x, y * (1 + 0.10 * math.sin(3 * x * 9 + z * 5)), z + (0.02 * math.cos(x * 9) if z > 0.4 else 0)) for x, y in rect(2 * w, 2 * d, 0.06, k=4)]
    n = len(v) // 7
    for i in range(6):
        for j in range(n):
            f.append([i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j])
    g.add(v, f, SEA)
    g.b(0, 0, 0.30, 0.46, 0.18, 0.02, mix(SEA, NAVY, 0.6))
    for y in (-0.145, 0.14):
        g.rod(arc(0, 0.56, 0.14, 0, 180, 9, y=y, rz=0.28), 0.022, "#A8703F", n=6)
        for s in (-1, 1):
            g.b(s * 0.14, y - 0.01 * (1 if y < 0 else -1), 0.48, 0.06, 0.03, 0.12, "#A8703F", r=0.01)
    with g.at(0, -0.165, 0.28):
        g.plate(star(0.12, 0.06, 5), -0.02, 0.01, SUNNY, bev=0.01, hidden=True)


@thing("box")
def box(g):
    c, d = "#C99257", "#8E5F33"
    with g.at(rz=0.30):
        for x, y, w, e in ((0, -0.24, 0.62, 0.03), (0, 0.24, 0.62, 0.03), (-0.30, 0, 0.03, 0.46), (0.30, 0, 0.03, 0.46)):
            g.b(x, y, 0, w, e, 0.42, c, r=0.008)
        g.b(0, 0, 0.02, 0.58, 0.46, 0.03, d, r=0.005)
        g.b(0, -0.258, 0, 0.09, 0.012, 0.42, "#E7C48F", r=0.004)
        for y, a in ((-0.25, 0.75), (0.25, -0.75)):
            with g.at(0, y, 0.415, rx=a):
                g.b(0, 0, 0, 0.62, 0.025, 0.21, "#D8A468", r=0.006)
        for x, a in ((-0.31, -0.85), (0.31, 0.85)):
            with g.at(x, 0, 0.415, ry=a):
                g.b(0, 0, 0, 0.025, 0.46, 0.20, "#D8A468", r=0.006)


@thing("packet")
def packet(g):
    w, h = 0.50, 0.74
    n = 9
    def pillow(s):
        def fn(u, v):
            x, z = (u - 0.5), v
            fat = (max(1 - (2 * abs(x)) ** 2.2, 0) * max(math.sin(PI * min(max((v - 0.08) / 0.84, 0), 1)), 0)) ** 0.55
            return (x * w * (1 - 0.06 * math.sin(PI * v)), s * (0.012 + 0.13 * fat), z * h)
        return fn
    band = lambda x, y, z: mix(SUNNY, SUNNY, 0) if z < h * 0.10 or z > h * 0.90 else lin(BLUE)
    g.grid(pillow(-1), n, 12, band, kind=GLAZE)
    g.grid(pillow(1), n, 12, band, kind=GLAZE, flip=True)
    for z in (0.0, h - 0.05):
        for i in range(10):
            g.b(-w / 2 + w * (i + 0.5) / 10, 0, z, 0.02, 0.05, 0.05, "#E8A632", r=0.005)
    g.b(0, 0, 0, 0.44, 0.09, 0.03, SUNNY, r=0.01)
    with g.at(0, -0.145, 0.38):
        g.plate(circle(0.155, 16), -0.03, 0.03, "#D69A4E", bev=0.02, hidden=True)
        for x, z in ((-0.06, 0.05), (0.05, 0.07), (0.0, -0.02), (0.08, -0.04), (-0.07, -0.07), (0.02, -0.10)):
            g.disc(x, z, -0.042, 0.026, BROWN, n=7)


@thing("carrot")
def carrot(g):
    """One lies, one leans on it."""
    def one():
        p = [(0.40, 0, 0.02), (0.36, 0, 0.02), (0.25, 0, 0.01), (0.02, 0, 0), (-0.22, 0, -0.01), (-0.42, 0, -0.02), (-0.56, 0, -0.03)]
        g.rod(p, [0.05, 0.105, 0.125, 0.105, 0.075, 0.042, 0.006], "#F07C22", n=12)
        for x, r, a in ((0.24, 0.124, 0.4), (0.06, 0.107, -0.5), (-0.10, 0.09, 0.2), (-0.26, 0.068, -0.3)):
            g.rod([(x, -r * math.cos(a + t), r * math.sin(a + t)) for t in (-0.5, 0, 0.5)], [0.004, 0.010, 0.004], "#B9500A", n=4)
        for i, (rx, ry, long) in enumerate(((0.0, 1.15, 0.36), (0.5, 1.35, 0.34), (-0.5, 1.35, 0.34), (0.0, 0.70, 0.28))):
            g.leaf(0.38, 0, 0.03, long, 0.14, (GREEN, LEAF)[i % 2], rx=rx, ry=ry)
    with g.at(0.06, 0.13, 0.125, ry=-0.08, rz=-0.25):
        one()
    with g.at(-0.03, -0.12, 0.27, ry=-0.50, rz=0.32):
        one()


@thing("grape")
def grape(g):
    g.base(0.24, 0.05)
    g.rod(smooth([(0.14, 0.14, 0.04), (0.17, 0.17, 0.50), (0.12, 0.12, 0.92), (0.0, 0.0, 0.95)], 8), 0.018, TIMBER, n=5)
    rows = ((0.80, 0.18, 6), (0.68, 0.19, 7), (0.56, 0.16, 6), (0.44, 0.125, 5), (0.33, 0.08, 4), (0.23, 0.0, 1))
    for k, (z, r, n) in enumerate(rows):
        for i in range(n):
            a = 2 * PI * i / n + k * 0.55
            g.ball(r * math.cos(a), r * math.sin(a), z, 0.088, (PLUM, "#8E4B84", "#6A2F60")[(i + k) % 3], n=7, rings=5, rough=0, kind=GLAZE)
    for a, l in ((-0.9, 0.30), (0.7, 0.24)):
        g.leaf(0.0, -0.04, 0.88, l, 0.26, LEAF, rx=0.55, ry=a)


@thing("strawberry")
def strawberry(g):
    prof = [(0, 0), (0.09, 0.03), (0.24, 0.24), (0.335, 0.46), (0.32, 0.60), (0.20, 0.69), (0, 0.70)]
    with g.at(ry=0.16):
        g.lathe(prof, "#D8262C", n=20, caps=False, kind=GLAZE)
        for k, (z, r, n) in enumerate(((0.16, 0.180, 6), (0.29, 0.267, 8), (0.42, 0.322, 9), (0.54, 0.331, 9))):
            for i in range(n):
                a = 2 * PI * (i + 0.5 * (k % 2)) / n
                with g.at(r * math.cos(a), r * math.sin(a), z, rz=a + PI / 2):
                    g.add([(-0.017, 0, 0), (0, 0, -0.030), (0.017, 0, 0), (0, 0, 0.022), (0, -0.014, 0)], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]], "#FBD774")
        # A star of leaves lies over the shoulder and lifts its tips.
        for i in range(7):
            a = 2 * PI * i / 7 + 0.2
            c, s = math.cos(a), math.sin(a)
            at = lambda out, up, side: (c * out - s * side, s * out + c * side, up)
            v = [at(0, 0.735, 0), at(0.17, 0.745, -0.075), at(0.17, 0.745, 0.075), at(0.19, 0.765, 0), at(0.30, 0.685, -0.045), at(0.30, 0.685, 0.045), at(0.31, 0.70, 0), at(0.41, 0.70, 0)]
            f = [[0, 1, 3], [0, 3, 2], [1, 4, 6, 3], [3, 6, 5, 2], [4, 7, 6], [6, 7, 5]]
            g.add(v, f, (GREEN, LEAF)[i % 2], face=(0, 0, 1))
            g.add([(p[0], p[1], p[2] - 0.022) for p in v], f, "#47702F", face=(0, 0, -1))
        g.rod(smooth([(0, 0, 0.71), (0.01, 0, 0.81), (0.06, 0, 0.90)], 4), [0.036, 0.028, 0.026, 0.030], GREEN, n=7)


@thing("sardine")
def sardine(g):
    with g.at(0, 0.02, 0):
        g.deck(rect(0.94, 0.54, 0.22, k=6), 0.0, 0.17, SUNNY, bev=0.015, kind=METAL)
        g.deck(rect(0.84, 0.44, 0.18, k=6), 0.165, 0.176, "#B8452A", bev=0.004, hidden=True, kind=GLAZE)
        with g.aside(0, 0.29, 0.20):
            g.lathe([(0.06, -0.40), (0.075, -0.39), (0.075, 0.39), (0.06, 0.40)], STEEL, n=10, kind=METAL)
        with g.lean(20, 0, 0.26, 0.18):
            g.plate(rect(0.80, 0.22, 0.05, 0, 0.14), -0.012, 0.012, "#E3A32F", kind=METAL)
    with g.at(-0.04, -0.05, 0.27, rx=0.75, ry=0.04, rz=0.10):
        fish_body(g, 0.80, 0.115, 0.075, "#2F5F8E", "#DDE7EF", "#6C90AE")
        g.plate([(-0.02, 0.10), (0.12, 0.085), (0.12, 0.17)], -0.012, 0.012, "#6C90AE")
        g.flat_eye(-0.30, -0.045, 0.02, 0.034, rz=-0.3)
        for x in (-0.12, -0.02, 0.08, 0.18):
            g.bead(x, -0.073 + abs(x) * 0.05, 0.018, 0.013, INK)


@thing("basket")
def basket(g):
    c, d = "#C98F4E", "#9A6633"
    g.lathe([(0.32, 0), (0.33, 0.02), (0.42, 0.34), (0.40, 0.36), (0.36, 0.30), (0.30, 0.08), (0, 0.07)], [c, c, c, d, d, d], n=20, caps=False)
    for k in range(4):
        z = 0.04 + 0.08 * k
        r = 0.332 + 0.09 * (z / 0.34)
        g.rod([((r + 0.012 * (1 if i % 2 else -1)) * math.cos(2 * PI * i / 20), (r + 0.012 * (1 if i % 2 else -1)) * math.sin(2 * PI * i / 20), z) for i in range(20)], 0.030, (c, "#DDAA68")[k % 2], n=5, closed=True)
    g.rod([(0.42 * math.cos(2 * PI * i / 18), 0.42 * math.sin(2 * PI * i / 18), 0.355) for i in range(18)], 0.036, d, n=5, closed=True)
    for s in (0, 0.05):
        g.rod(arc(0, 0.34, 0.41, 0, 180, 13, y=s - 0.025, rz=0.52), 0.024, d, n=5)


@thing("olive")
def olive(g):
    g.dish(0.40, CHALK, rim=BLUE)
    for x, y, z, c in ((-0.13, -0.10, 0.20, "#8A9E35"), (0.15, -0.07, 0.19, "#7C9130"), (0.02, 0.12, 0.19, "#3A2545"), (0.0, -0.02, 0.40, "#93A83C")):
        with g.at(x, y, z, 0.3 * x, 0.6 * y, 0):
            g.lathe([(0, -0.155), (0.09, -0.12), (0.125, 0), (0.09, 0.115), (0.045, 0.135), (0.03, 0.12), (0, 0.12)], c, n=12, caps=False, kind=GLAZE)
            if c != "#3A2545":
                g.ball(0, 0, 0.13, (0.045, 0.045, 0.035), RED, n=7, rings=4, rough=0, kind=GLAZE)
    g.rod(smooth([(0.10, 0.05, 0.40), (0.24, 0.05, 0.56), (0.30, 0.05, 0.74)], 5), 0.013, TIMBER, n=4)
    for i, (z, a) in enumerate(((0.50, 0.9), (0.56, -0.7), (0.64, 0.9), (0.68, -0.6), (0.73, 0.2))):
        g.leaf(0.17 + 0.03 * i, 0.05, z, 0.22, 0.065, ("#7E9A66", GREEN)[i % 2], ry=a)
