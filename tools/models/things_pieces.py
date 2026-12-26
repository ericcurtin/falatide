# SPDX-License-Identifier: Apache-2.0
"""What the exercises need beside the words. These keep the size they are drawn in, in metres."""
from things_kit import *  # noqa: F403

PIECES = {}


def piece(name):
    def keep(f):
        PIECES[name] = f
        return f
    return keep


@piece("tray")
def tray(g):
    """0.7 by 0.45."""
    g.deck(rect(0.66, 0.41, 0.05, k=4), 0.0, 0.014, "#C68A4C", bev=0.004, kind=WOOD)
    g.deck(rect(0.60, 0.35, 0.03, k=4), 0.010, 0.0165, SEA, bev=0.002, hidden=True, kind=GLAZE)
    p = [(x, y, 0.022) for x, y in rect(0.665, 0.415, 0.055, k=5)]
    g.rod(p, 0.0175, TIMBER, n=7, closed=True, kind=WOOD)
    for s in (-1, 1):
        g.rod(smooth([(s * 0.325, -0.085, 0.025), (s * 0.336, -0.065, 0.058), (s * 0.336, 0.065, 0.058), (s * 0.325, 0.085, 0.025)], 8), 0.010, SUNNY, n=6, kind=METAL)


@piece("stone")
def stone(g):
    """A stepping stone, 0.62 by 0.42, flat on top."""
    n = 24
    r = g.rng
    k = smooth([(i, 1 + r.uniform(-0.06, 0.04), 0) for i in range(9)], n + 1)
    k = [q[1] for q in k[:-4]] + [k[-4][1] + (k[0][1] - k[-4][1]) * i / 3 for i in range(3)]

    def ring(f, z):
        out = []
        for i in range(n):
            c, s = math.cos(2 * PI * i / n), math.sin(2 * PI * i / n)
            out.append((0.32 * f * k[i] * math.copysign(abs(c) ** 0.8, c), 0.21 * f * k[i] * math.copysign(abs(s) ** 0.8, s), z))
        return out

    v = ring(0.88, 0.0) + ring(0.98, 0.035) + ring(1.0, 0.075) + ring(0.96, 0.108) + ring(0.87, 0.122) + ring(0.45, 0.126) + [(0, 0, 0.126)]
    f = [[a * n + i, a * n + (i + 1) % n, (a + 1) * n + (i + 1) % n, (a + 1) * n + i] for a in range(5) for i in range(n)]
    f += [[5 * n + i, 5 * n + (i + 1) % n, 6 * n] for i in range(n)]
    g.add(v, f, "#C3BCC6", relief="rock")
    for x, y, q in ((-0.20, -0.165, 0.040), (-0.13, -0.195, 0.028), (0.245, 0.115, 0.036)):
        g.ball(x, y, 0.085, (q * 1.5, q, q * 0.75), "#8FAE6A", n=8, rings=4, rough=0.15, relief="leaf")


@piece("plank")
def plank(g):
    """0.62 by 0.20, to walk on."""
    g.deck([(-0.31, -0.092), (0.305, -0.10), (0.31, 0.02), (0.30, 0.098), (-0.302, 0.10), (-0.31, 0.03)], 0.0, 0.034, "#C29058", bev=0.008, kind=WOOD, relief="woodx")
    for y, a, b in ((-0.045, -0.26, 0.12), (0.03, -0.10, 0.28), (0.062, -0.27, -0.02)):
        with g.firm():
            g.add([(a, y, 0.0346), ((a + b) / 2, y - 0.002, 0.0346), (b, y, 0.0346), ((a + b) / 2, y + 0.004, 0.0346)], [[0, 1, 2, 3]], "#8A5E34", face=(0, 0, 1))
    for x in (-0.275, 0.272):
        for y in (-0.06, 0.06):
            g.ball(x, y, 0.034, (0.0095, 0.0095, 0.005), STEEL, n=7, rings=3, rough=0, kind=METAL)


@piece("card")
def card(g):
    """Thick paper, 0.30 by 0.20, lying, a little bent."""
    def sheet(u, v, z=0.0):
        x, y = (u - 0.5) * 0.30, (v - 0.5) * 0.20
        return (x, y, z + 0.010 * (2 * u - 1) ** 2)
    g.grid(lambda u, v: sheet(u, v, 0.009), 6, 1, WHITE)
    g.grid(lambda u, v: sheet(u, v, 0.0), 6, 1, "#E5D7B8", flip=True)
    edge = [(i / 6, 0) for i in range(7)] + [(1, 1)] + [(1 - i / 6, 1) for i in range(1, 7)]
    n = len(edge)
    g.add([sheet(u, v, 0.0) for u, v in edge] + [sheet(u, v, 0.009) for u, v in edge], [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], "#EFE2C4")


@piece("slate")
def slate(g):
    """A writing board of 0.9 by 0.5 that stands and leans back."""
    with g.lean(12, 0, 0.0, 0.0):
        g.plate(rect(0.84, 0.44, 0, 0, 0.25), -0.008, 0.010, "#33505A", bev=0.002)
        for z in (0.0, 0.46):
            g.b(0, 0, z, 0.90, 0.036, 0.04, TIMBER, r=0.010, kind=WOOD, relief="woodx")
        for s in (-1, 1):
            g.b(s * 0.43, 0, 0.035, 0.04, 0.032, 0.43, TIMBER, r=0.008, kind=WOOD)
            g.ball(s * 0.43, -0.020, 0.02, 0.0085, SUNNY, n=6, rings=3, rough=0, kind=METAL)
            g.ball(s * 0.43, -0.020, 0.48, 0.0085, SUNNY, n=6, rings=3, rough=0, kind=METAL)
    for s in (-1, 1):
        g.rod([(s * 0.30, 0.09, 0.42), (s * 0.32, 0.20, 0.0)], 0.011, "#8F5B2C", n=5, kind=WOOD)
    g.rod([(0.18, -0.035, 0.048), (0.26, -0.035, 0.048)], 0.009, WHITE, n=6)


@piece("shell-horn")
def shell_horn(g):
    """A great sea snail to speak into, 0.36 wide: the spire to the left, the mouth to the viewer."""
    cream, blush = "#FFE6CA", "#E8896B"
    with g.at(0, 0, 0.128, ry=-0.12):
        with g.aside():
            # Whorls that grow towards the mouth, each with a rounded shoulder.
            prof, z, r = [(0, -0.205)], -0.198, 0.010
            for step in range(5):
                r1 = r * 1.62 + 0.002
                h = 0.020 + 0.42 * r1
                prof += [(r * 1.02, z), (r1 * 0.93, z + h * 0.35), (r1, z + h * 0.65), (r1 * 0.92, z + h * 0.95)]
                z, r = z + h, r1
            wide = r
            prof += [(wide * 0.86, z + 0.015), (wide * 0.60, z + 0.055), (wide * 0.30, z + 0.090), (0.014, z + 0.120), (0, z + 0.124)]
            g.lathe(prof, WHITE, n=20, caps=False, whole=True, kind=GLAZE)
            p = np.array(prof)
            first = len(g.c) - 1
            along = np.repeat(p[:, 1], 21)
            g.c[first] = np.array([mix(cream, blush, 0.5 + 0.5 * math.sin(a * 95 + 1.1 * math.sin(3 * b))) for a, b in zip(along, np.tile(np.linspace(0, 2 * PI, 21), len(p)))])
    # The mouth: a wide lip round a pink hollow.
    with g.at(0.092, -0.094, 0.126, rx=-0.10, rz=0.16):
        n = 20
        ring = lambda w, h, y: [(w * math.cos(a) * (1 + 0.20 * math.sin(a)), y, h * math.sin(a) - 0.012 * math.cos(a)) for a in np.linspace(0, 2 * PI, n + 1)[:-1]]
        rows = [ring(0.082, 0.070, 0.05), ring(0.108, 0.092, -0.030), ring(0.112, 0.096, -0.046), ring(0.100, 0.085, -0.054), ring(0.082, 0.068, -0.045), ring(0.054, 0.046, -0.034), [(0.004, -0.034, 0)] * n]
        colors = [cream, cream, "#FFF3E2", "#FFC3AE", "#F08F7C", "#A8443C"]
        with g.welded():
            for k, c in enumerate(colors):
                g.add(rows[k] + rows[k + 1], [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], c, kind=GLAZE)
    g.deck(circle(0.105, 16, 0.0, 0.0, ry=0.075), 0, 0.026, TIMBER, bev=0.007, kind=WOOD)
    for x in (-0.055, 0.055):
        g.b(x, 0, 0.02, 0.022, 0.10, 0.035, TIMBER, r=0.007, kind=WOOD)


@piece("bell")
def bell(g):
    """Hands an order over. The same as in the places that have their own."""
    g.lathe([(0.075, 0), (0.078, 0.015), (0.06, 0.022)], mix(TIMBER, "#6B4630", 0.45), n=16, caps=False, kind=WOOD)
    g.lathe([(0.066, 0.026), (0.062, 0.05), (0.04, 0.075), (0.012, 0.084), (0.012, 0.098), (0.018, 0.104), (0, 0.112)], SUNNY, n=18, caps=False, kind=METAL)


OAK, WALNUT = mix(TIMBER, SAND, 0.28), mix(TIMBER, "#6B4630", 0.30)


@piece("step")
def step(g):
    """The raised shelf at the back of a table, 1.80 by 0.36 and 0.32 high: a small piece of furniture with three arches in front."""
    w, d, h = 0.90, 0.18, 0.32
    g.box(-w, w, -d - 0.012, d, h - 0.034, h, OAK, r=0.012, kind=WOOD, relief="woodx")
    g.box(-w + 0.030, w - 0.030, -d + 0.014, d - 0.012, h - 0.056, h - 0.030, WALNUT, r=0.008, skip="+z", kind=WOOD, relief="woodx")
    # Ends and two walls between, on a foot rail.
    for x in (-w + 0.045, -0.29, 0.29, w - 0.045):
        g.box(x - 0.020, x + 0.020, -d + 0.022, d - 0.020, 0.0, h - 0.050, WALNUT, r=0.009, skip="+z-z", kind=WOOD, relief="woodz")
    g.box(-w + 0.040, w - 0.040, d - 0.040, d - 0.022, 0.012, h - 0.050, mix(WALNUT, NAVY, 0.25), r=0.004, skip="+z-z-x+x", kind=WOOD, relief="woodx")
    g.box(-w + 0.034, w - 0.034, -d + 0.016, d - 0.016, 0.0, 0.030, WALNUT, r=0.009, skip="-z", kind=WOOD, relief="woodx")
    # Each bay has an arched rail with an inlay of sea green.
    y = -d + 0.026
    for a, b in ((-w + 0.065, -0.31), (-0.27, 0.27), (0.31, w - 0.065)):
        n = 9
        low = [(a + (b - a) * i / (n - 1), h - 0.128 + 0.072 * math.sin(PI * i / (n - 1)) ** 0.7) for i in range(n)]
        v = [(x, y, z) for x, z in low] + [(x, y, h - 0.050) for x, _ in low]
        g.add(v, [[i, i + 1, n + i + 1, n + i] for i in range(n - 1)], SEA, kind=WOOD, relief="woodx", face=(0, -1, 0), axis=(0, 1, 0))
        v = [(x, yy, z) for yy in (y, y + 0.022) for x, z in low]
        g.add(v, [[i, i + 1, n + i + 1, n + i] for i in range(n - 1)], mix(SEA, NAVY, 0.2), kind=WOOD, face=(0, 0, -1), axis=(0, 0, 1))


def stand(g, h):
    """A sturdy crate to stand on, 0.60 by 0.46: slats between posts, a worn step on top, holes to carry it by."""
    a, b = 0.29, 0.22
    slat, post = mix(TIMBER, SAND, 0.16), WALNUT
    for i, y in enumerate((-0.157, 0.0, 0.157)):
        g.box(-a - 0.012, a + 0.012, y - 0.0745, y + 0.0745, h - 0.030, h + 0.002 * (i - 1), g.tint(mix(slat, SAND, 0.12), 0.05), r=0.010, kind=WOOD, relief="woodx")
    for x in (-a + 0.026, a - 0.026):
        for y in (-b + 0.024, b - 0.024):
            g.box(x - 0.026, x + 0.026, y - 0.024, y + 0.024, 0, h - 0.028, post, r=0.008, skip="+z-z", kind=WOOD, relief="woodz")
    rows = max(1, round((h - 0.05) / 0.125))
    tall = (h - 0.044) / rows
    for k in range(rows):
        z0, z1 = 0.014 + tall * k, 0.014 + tall * (k + 1) - 0.018
        c = mix(slat, CORAL, 0.72) if k == rows - 1 else slat
        for s in (-1, 1):
            Y = sorted((s * (b + 0.010), s * (b - 0.008)))
            g.box(-a, a, *Y, z0, z1, g.tint(c, 0.05), r=0.008, kind=WOOD, relief="woodx")
            X = sorted((s * (a + 0.010), s * (a - 0.008)))
            g.box(*X, -b + 0.010, b - 0.010, z0, z1, g.tint(c, 0.05), r=0.008, kind=WOOD, relief="woody")
            for x in (-a + 0.028, a - 0.028):
                g.ball(x, s * (b + 0.0095), (z0 + z1) / 2, (0.0085, 0.0045, 0.0085), STEEL, n=7, rings=3, rough=0, kind=METAL)


@piece("stand-low")
def stand_low(g):
    stand(g, 0.20)


@piece("stand-mid")
def stand_mid(g):
    stand(g, 0.36)


@piece("stand-high")
def stand_high(g):
    stand(g, 0.58)
