# SPDX-License-Identifier: Apache-2.0
"""Little figurines of people, and the parts of the body on a jointed wooden figure: the part in coral, the rest pale."""
from things_kit import *  # noqa: F403


def figure(g, x, y, h, skin, hair, top, bottom, arms=((0.55, -0.85, -0.1), (-0.55, -0.85, -0.1)), rz=0.0, style="short", dress=None, small=True, legs=0.30, big=1.0,
           shoes="#4A2E22", sleeves=None, old=False, shorts=False, lean_=0.0):
    """A person h tall. arms: where each hand is from its shoulder, as sideways, up, back. `small` leaves out what nobody sees on a tiny one."""
    fine = not small
    with g.at(x, y, 0, rz=rz, s=h):
        hd = 0.185 * big
        neck = 1 - 2 * hd * 1.02
        sh = neck - 0.055
        for s in (-1, 1):
            if shorts:
                g.rod([(s * 0.062, 0, 0.02), (s * 0.062, 0, legs)], 0.036, skin, n=6, caps=False)
                g.rod([(s * 0.066, 0, legs * 0.45), (s * 0.06, 0, legs + 0.04)], [0.068, 0.066], bottom, n=7)
            else:
                g.rod([(s * 0.065, 0, 0.02), (s * 0.06, 0, legs + 0.03)], [0.052, 0.062], skin if dress else bottom, n=6, caps=False)
            g.ball(s * 0.068, -0.03, 0.03, (0.055, 0.085, 0.036), shoes, n=7 if fine else 6, rings=4 if fine else 3, rough=0)
        if dress:
            g.lathe([(0.0, legs * 0.42), (0.175, legs * 0.40), (0.18, legs * 0.44), (0.135, legs + 0.06), (0.105, legs + 0.13), (0.115, sh - 0.02), (0.075, neck - 0.02), (0.035, neck)], [mix(dress, NAVY, 0.4), dress, dress, dress, dress, dress, dress], n=12 if fine else 9, caps=False)
        else:
            w = 0.135 if fine else 0.125
            g.lathe([(0.10, legs - 0.02), (w * 0.95, legs + 0.02), (w, legs + 0.09), (w * 0.95, sh - 0.03), (0.08, neck - 0.015), (0.035, neck + 0.005)], top, n=12 if fine else 9)
        g.rod([(0, 0, neck - 0.03), (0, 0, neck + 0.04)], 0.042, skin, n=6, caps=False)
        for s, (dx, dz, dy) in zip((1, -1), arms):
            a = np.array([s * 0.105, 0, sh - 0.01])
            b = a + np.array([dx, dy, dz]) * 0.23
            m = (a + b) / 2 + np.array([s * 0.035, 0.03, -0.015])
            g.rod([tuple(a), tuple(m), tuple(b)], [0.045, 0.040, 0.034], sleeves or dress or top, n=6)
            g.ball(*(b + (b - m) * 0.25), 0.036, skin, n=6, rings=4 if fine else 3, rough=0)
        with g.at(0, 0, 1 - hd * 1.02, rx=lean_):
            face(g, hd, skin, fine, old)
            coiffure(g, hd, hair, style, fine)


def face(g, r, skin, fine=True, old=False):
    g.ball(0, 0, 0, (r, r * 0.95, r), skin, n=12 if fine else 9, rings=7 if fine else 5, rough=0)
    for s in (-1, 1):
        a = s * 0.40
        p = (math.sin(a) * r * 0.96, -math.cos(a) * r * 0.90, r * 0.05)
        if fine:
            g.ball(*p, (r * 0.19, r * 0.09, r * 0.23), WHITE, n=8, rings=4, rough=0, rz=a)
            g.ball(p[0] * 1.03, p[1] - r * 0.065, p[2], (r * 0.115, r * 0.06, r * 0.145), INK, n=7, rings=3, rough=0, rz=a)
            g.bead(p[0] - r * 0.03, p[1] - r * 0.125, p[2] + r * 0.06, r * 0.035, "#FFFFFF")
            g.ball(s * r * 0.60, -r * 0.71, -r * 0.24, (r * 0.13, r * 0.05, r * 0.10), mix(skin, CORAL, 0.45), n=6, rings=3, rough=0, rz=s * 0.7)
            g.ball(s * r * 0.99, 0, 0, (r * 0.09, r * 0.13, r * 0.19), skin, n=6, rings=3, rough=0)
        else:
            g.bead(p[0], p[1] - r * 0.02, p[2], r * 0.13, INK)
    g.ball(0, -r * 0.96, -r * 0.14, (r * 0.11, r * 0.10, r * 0.095), mix(skin, CORAL, 0.25), n=6, rings=4 if fine else 3, rough=0)
    if fine:
        g.rod([(r * 0.30 * math.sin(a), -r * (0.93 - 0.16 * math.sin(a) ** 2), -r * 0.27 - r * 0.14 * math.cos(a)) for a in np.linspace(-1.15, 1.15, 6)], r * 0.035, "#7A2A2A", n=4)


def coiffure(g, r, hair, style, fine=True):
    n, m = (12, 6) if fine else (9, 4)
    cap = lambda k=1.0: g.ball(0, r * 0.13, r * 0.20, (r * 1.07 * k, r * 1.0 * k, r * 0.94 * k), hair, n=n, rings=m, rough=0.03)
    if style == "bald":
        for s in (-1, 1):
            g.ball(s * r * 0.86, r * 0.20, r * 0.02, (r * 0.26, r * 0.42, r * 0.36), hair, n=8, rings=5, rough=0.08)
        g.ball(0, r * 0.72, -r * 0.05, (r * 0.75, r * 0.32, r * 0.34), hair, n=9, rings=5, rough=0.06)
        return
    if style == "tuft":
        with g.firm():
            for a in (-0.5, 0.1, 0.7):
                g.rod(smooth([(0, -r * 0.05, r * 0.95), (r * 0.10 * a, -r * 0.20, r * 1.14), (r * (0.10 + 0.30 * a), -r * 0.34, r * 1.10)], 4), [r * 0.08, r * 0.075, r * 0.05, r * 0.01], hair, n=5, caps=False)
        return
    cap()
    if style == "long":
        for s in (-1, 1):
            g.ball(s * r * 0.86, r * 0.18, -r * 0.42, (r * 0.32, r * 0.55, r * 0.85), hair, n=8, rings=6, rough=0.04)
        g.ball(0, r * 0.62, -r * 0.45, (r * 0.85, r * 0.48, r * 0.92), hair, n=9, rings=6, rough=0.04)
        if fine:
            g.ball(-r * 0.40, -r * 0.60, r * 0.66, (r * 0.52, r * 0.30, r * 0.22), hair, n=8, rings=5, rough=0, ry=0.45)
            g.ball(r * 0.48, -r * 0.55, r * 0.62, (r * 0.44, r * 0.30, r * 0.22), hair, n=8, rings=5, rough=0, ry=-0.55)
    elif style == "bun":
        g.ball(0, r * 0.25, r * 1.16, (r * 0.42, r * 0.42, r * 0.36), hair, n=9, rings=6, rough=0.05)
        for s in (-1, 1):
            g.ball(s * r * 0.45, -r * 0.62, r * 0.62, (r * 0.48, r * 0.24, r * 0.20), hair, n=8, rings=5, rough=0, ry=-s * 0.6)
    elif style == "bunches":
        for s in (-1, 1):
            g.ball(s * r * 1.05, r * 0.12, r * 0.30, r * 0.12, CORAL, n=6, rings=4, rough=0)
            g.ball(s * r * 1.30, r * 0.12, -r * 0.05, (r * 0.26, r * 0.26, r * 0.46), hair, n=8, rings=6, rough=0.04, ry=-s * 0.35)
        g.ball(0, -r * 0.68, r * 0.66, (r * 0.62, r * 0.22, r * 0.17), hair, n=9, rings=5, rough=0)
    elif style == "short":
        for x_, w in ((-0.36, 0.40), (0.12, 0.46), (0.50, 0.30)):
            g.ball(r * x_, -r * 0.62, r * 0.68, (r * w, r * 0.26, r * 0.20), hair, n=8 if fine else 6, rings=5 if fine else 3, rough=0, ry=0.25)


SKIN = ("#DDA582", "#C08460", "#A96A44", "#7C4C33", "#CB8E68")


@thing("grandmother")
def grandmother(g):
    figure(g, 0, 0, 1.0, SKIN[0], "#E6E2EC", PLUM, PLUM, dress=PLUM, style="bun", small=False, legs=0.24, big=1.12, arms=((0.5, -0.62, -0.62), (-0.35, -0.60, -0.70)), old=True)
    r = 0.207
    for s in (-1, 1):
        g.rod([(s * 0.082 + 0.052 * math.cos(2 * PI * i / 10), -0.212, 0.80 + 0.052 * math.sin(2 * PI * i / 10)) for i in range(10)], 0.009, SUNNY, n=4, closed=True, kind=METAL)
    g.rod([(-0.03, -0.215, 0.80), (0.03, -0.215, 0.80)], 0.008, SUNNY, n=4)
    g.lathe([(0.145, 0.40), (0.155, 0.42), (0.10, 0.555), (0.07, 0.58)], SUNNY, n=12, caps=False)
    g.plate([(-0.02, 0.44), (0.02, 0.44), (0.06, 0.32), (0.0, 0.34), (-0.06, 0.32)], -0.165, -0.13, SUNNY)
    g.ball(0.0, -0.20, 0.36, 0.055, CORAL, n=8, rings=5, rough=0.05)
    for s in (-1, 1):
        g.rod([(s * 0.10, -0.20, 0.43), (-s * 0.05, -0.215, 0.33)], 0.009, TIMBER, n=4)


@thing("grandfather")
def grandfather(g):
    figure(g, 0, 0, 1.0, SKIN[1], "#EDEAF2", GREEN, "#6B5A48", style="bald", small=False, legs=0.27, big=1.10, arms=((0.75, -0.62, -0.45), (-0.55, -0.85, -0.05)), old=True)
    for s in (-1, 1):
        g.ball(s * 0.055, -0.205, 0.735, (0.065, 0.035, 0.030), "#FFFFFF", n=8, rings=5, rough=0, ry=s * 0.35)
        g.ball(s * 0.078, -0.185, 0.868, (0.045, 0.02, 0.016), "#FFFFFF", n=6, rings=3, rough=0, ry=-s * 0.2)
        g.plate([(0, 0.555), (s * 0.075, 0.525), (s * 0.075, 0.595)], -0.135, -0.09, RED, bev=0.008)
    g.plate([(-0.045, 0.55), (0.045, 0.55), (0.0, 0.40)], -0.137, -0.10, WHITE, bev=0.006, hidden=True)
    g.rod(smooth([(0.285, -0.13, 0.0), (0.285, -0.13, 0.42), (0.275, -0.13, 0.475), (0.215, -0.13, 0.475), (0.205, -0.13, 0.43)], 9), 0.018, TIMBER, n=6)


@thing("baby")
def baby(g):
    skin = "#EBB996"
    for s in (-1, 1):
        g.rod(smooth([(s * 0.10, 0.02, 0.13), (s * 0.27, -0.12, 0.10), (s * 0.17, -0.31, 0.08)], 5), [0.10, 0.092, 0.085, 0.075, 0.065], skin, n=8)
        g.ball(s * 0.145, -0.355, 0.10, (0.062, 0.05, 0.078), skin, n=8, rings=5, rough=0)
        g.rod(smooth([(s * 0.13, 0.0, 0.37), (s * 0.26, -0.08, 0.32), (s * 0.30, -0.20, 0.36)], 5), [0.062, 0.06, 0.056, 0.052, 0.046], "#8FD2D8", n=7)
        g.ball(s * 0.305, -0.235, 0.375, 0.052, skin, n=7, rings=5, rough=0)
    g.ball(0, 0.02, 0.13, (0.205, 0.185, 0.13), WHITE, n=12, rings=7, rough=0.02)
    g.lathe([(0.16, 0.17), (0.175, 0.24), (0.15, 0.36), (0.08, 0.43)], "#8FD2D8", n=12, caps=False)
    with g.at(0, 0, 0.66, rx=0.05):
        face(g, 0.27, skin)
        coiffure(g, 0.27, "#B9783F", "tuft")
        with g.facing(0, -0.265, -0.095):
            g.lathe([(0.085, 0), (0.09, 0.012), (0.06, 0.025), (0, 0.025)], CORAL, n=12, caps=False)
            g.rod([(0.04 * math.cos(2 * PI * i / 9), 0.04 * math.sin(2 * PI * i / 9) - 0.01, 0.045) for i in range(9)], 0.012, SUNNY, n=4, closed=True)


@thing("man")
def man(g):
    figure(g, 0, 0, 1.0, SKIN[2], "#2B1D1B", "#6FA8D6", "#35446F", small=False, legs=0.40, big=0.86, arms=((0.45, -0.95, -0.05), (-0.45, -0.95, -0.05)))
    r = 0.159
    g.ball(0, -0.045, 0.765, (0.150, 0.120, 0.085), "#2B1D1B", n=11, rings=6, rough=0.04)
    g.rod([(0.05 * math.sin(a), -0.166, 0.772 - 0.014 * math.cos(a)) for a in np.linspace(-1.2, 1.2, 5)], 0.009, "#D98A78", n=4)
    g.plate([(-0.022, 0.62), (0.022, 0.62), (0.034, 0.47), (0.0, 0.43), (-0.034, 0.47)], -0.148, -0.11, RED, bev=0.007)
    for s in (-1, 1):
        g.plate([(0, 0.625), (s * 0.07, 0.60), (s * 0.06, 0.66)], -0.125, -0.07, WHITE, bev=0.006)
    g.b(0, 0, 0.40, 0.255, 0.255, 0.035, "#5A3422", r=0.01)


@thing("woman")
def woman(g):
    figure(g, 0, 0, 1.0, SKIN[4], "#7A3A24", SUNNY, SUNNY, dress=SUNNY, style="long", small=False, legs=0.38, big=0.92, arms=((0.45, -0.92, -0.05), (-0.62, -0.50, -0.05)), shoes=CORAL)
    g.lathe([(0.112, 0.485), (0.122, 0.49), (0.122, 0.525), (0.112, 0.53)], SEA, n=12, caps=False)
    for s in (-1, 1):
        g.bead(s * 0.165, -0.055, 0.735, 0.018, SEA)
    g.rod([(0.068 * math.sin(a), -0.07 - 0.032 * math.cos(a), 0.628 - 0.016 * math.cos(a)) for a in np.linspace(-1.4, 1.4, 8)], 0.013, WHITE, n=4)
    g.ball(0, -0.163, 0.755, (0.034, 0.014, 0.014), "#C8303A", n=7, rings=4, rough=0)
    with g.at(-0.265, -0.02, 0.36):
        g.b(0, 0, -0.02, 0.15, 0.07, 0.12, CORAL, r=0.02)
        g.rod(arc(0, 0.10, 0.05, 0, 180, 6), 0.010, CORAL, n=4)


@thing("boy")
def boy(g):
    figure(g, 0, 0, 1.0, SKIN[1], "#4A2E22", CORAL, BLUE, small=False, legs=0.23, big=1.22, shorts=True, arms=((0.55, -0.85, -0.1), (-0.75, 0.45, -0.1)), shoes=WHITE)
    r = 0.226
    z = 1 - r * 1.02
    with g.at(0, 0.0, z):
        g.lathe([(r * 1.04, r * 0.60), (r * 1.02, r * 0.74), (r * 0.80, r * 1.04), (r * 0.35, r * 1.25), (0, r * 1.29)], SEA, n=13, caps=False)
        with g.at(0, -r * 0.80, r * 0.66, rx=-0.10):
            g.deck([(r * 0.80 * math.cos(a), r * 0.62 * math.sin(a)) for a in np.linspace(PI, 2 * PI, 9)], -0.012, 0.012, DEEP, bev=0.008)
        g.ball(0, 0, r * 1.30, r * 0.10, SUNNY, n=6, rings=4, rough=0)
    for zz in (0.36, 0.45):
        g.lathe([(0.134, zz), (0.139, zz + 0.006), (0.139, zz + 0.034), (0.134, zz + 0.04)], WHITE, n=12, caps=False)
    g.ball(0.27, -0.12, 0.09, 0.09, SUNNY, n=10, rings=6, rough=0, kind=GLAZE)


@thing("girl")
def girl(g):
    figure(g, 0, 0, 1.0, SKIN[0], "#E0952E", SEA, SEA, dress="#E8607A", style="bunches", small=False, legs=0.24, big=1.20, arms=((0.70, 0.35, -0.1), (-0.55, -0.80, -0.1)), shoes=BLUE)
    for a in np.linspace(-1.2, 1.2, 5):
        g.ball(0.158 * math.sin(a), -0.158 * math.cos(a), 0.20, 0.022, WHITE, n=5, rings=3, rough=0)
    with g.at(0.26, -0.05, 0.62):
        g.rod([(0, 0, -0.10), (0.02, 0, 0.02)], 0.010, GREEN, n=4)
        for i in range(5):
            a = 2 * PI * i / 5
            g.ball(0.02 + 0.045 * math.cos(a), 0, 0.055 + 0.045 * math.sin(a), (0.034, 0.022, 0.034), WHITE, n=6, rings=4, rough=0)
        g.ball(0.02, -0.018, 0.055, 0.026, SUNNY, n=6, rings=4, rough=0)


@thing("fisherman")
def fisherman(g):
    figure(g, 0, 0, 1.0, SKIN[1], "#EDEAF2", SUNNY, SUNNY, small=False, legs=0.27, big=1.08, arms=((0.62, -0.25, -0.75), (-0.5, -0.85, -0.05)), shoes=SEA)
    r = 0.2
    z = 1 - r * 1.02
    g.ball(0, -0.06, z - 0.115, (0.165, 0.145, 0.125), "#FFFFFF", n=11, rings=6, rough=0.06)
    g.rod([(0.05 * math.sin(a), -0.205, z - 0.075 - 0.016 * math.cos(a)) for a in np.linspace(-1.2, 1.2, 5)], 0.010, "#B5483C", n=4)
    with g.at(0, 0.035, z + 0.125, rx=-0.16):
        g.lathe([(0.0, 0.0), (0.20, 0.01), (0.31, -0.035), (0.30, -0.01), (0.205, 0.045), (0.18, 0.12), (0.10, 0.18), (0, 0.19)], SUNNY, n=16, caps=False, kind=GLAZE)
    g.lathe([(0.137, 0.30), (0.150, 0.31), (0.150, 0.33), (0.137, 0.34)], "#E3A32F", n=12, caps=False)
    g.rod(smooth([(0.24, -0.20, 0.20), (0.26, -0.21, 0.55), (0.34, -0.22, 1.02), (0.47, -0.22, 1.16)], 8), [0.018, 0.018, 0.016, 0.014, 0.012, 0.010, 0.008, 0.006], TIMBER, n=5)
    g.rod([(0.47, -0.22, 1.155), (0.475, -0.22, 0.56)], 0.005, WHITE, n=3)
    with g.at(0.475, -0.22, 0.44, ry=PI / 2, rx=0):
        from things_food import fish_body
        fish_body(g, 0.20, 0.052, 0.034, CORAL, "#FFD9A8", "#D9492F", n=8)


# The wooden figure ---------------------------------------------------------------------------------------

WOODEN, JOINT = "#EBD6B0", "#D3B582"


def doll(g, part):
    """A drawing figure on its stand with the part painted."""
    c = lambda *names: CORAL if part in names else WOODEN
    k = dict(kind=WOOD)
    g.base(0.24, 0.05)
    g.rod([(0, 0.12, 0.04), (0, 0.12, 0.44), (0, 0.04, 0.48)], 0.014, STEEL, n=5, kind=METAL)
    for s in (-1, 1):
        painted = c("leg") if s < 0 else WOODEN
        g.ball(s * 0.065, 0, 0.455, 0.045, JOINT if painted == WOODEN else CORAL, n=7, rings=4, rough=0, **k)
        x = s * (0.085 if painted == WOODEN else 0.11)
        g.rod([(s * 0.065, 0, 0.45), ((s * 0.065 + x) / 2, 0, 0.36), (x, 0, 0.27)], [0.050, 0.056, 0.042], painted, n=8, **k)
        g.ball(x, 0, 0.262, 0.040, JOINT if painted == WOODEN else CORAL, n=7, rings=4, rough=0, **k)
        g.rod([(x, 0, 0.255), (x, 0, 0.18), (x, 0, 0.085)], [0.040, 0.044, 0.028], painted, n=8, **k)
        g.ball(x, -0.032, 0.072, (0.036, 0.072, 0.026), painted, n=8, rings=4, rough=0, **k)
        painted = c("arm") if s < 0 else WOODEN
        up = part == "arm" and s < 0
        a = (s * 0.125, 0, 0.72)
        e = (s * 0.29, -0.01, 0.70) if up else (s * 0.175, 0, 0.575)
        h = (s * 0.36, -0.02, 0.87) if up else (s * 0.195, -0.02, 0.44)
        g.ball(*a, 0.043, JOINT if painted == WOODEN else CORAL, n=7, rings=4, rough=0, **k)
        g.rod([a, e], [0.040, 0.034], painted, n=8, **k)
        g.ball(*e, 0.034, JOINT if painted == WOODEN else CORAL, n=7, rings=4, rough=0, **k)
        g.rod([e, h], [0.036, 0.024], painted, n=8, **k)
        d = np.array(h) - np.array(e)
        d = d / np.linalg.norm(d) * 0.045
        g.ball(*(np.array(h) + d), (0.030, 0.022, 0.050), painted, n=7, rings=4, rough=0, **k)
    g.ball(0, 0, 0.475, (0.105, 0.075, 0.062), WOODEN, n=10, rings=5, rough=0, **k)
    g.ball(0, 0, 0.545, 0.055, JOINT, n=8, rings=4, rough=0, **k)
    g.ball(0, 0, 0.665, (0.118, 0.085, 0.112), WOODEN, n=10, rings=6, rough=0, **k)
    g.rod([(0, 0, 0.76), (0, 0, 0.82)], 0.032, CORAL if part == "head" else JOINT, n=7, **k)
    g.ball(0, 0, 0.905, (0.092, 0.096, 0.115), c("head"), n=11, rings=7, rough=0, **k)
    if part == "head":
        for s in (-1, 1):
            g.bead(s * 0.036, -0.086, 0.915, 0.012, INK)


@thing("head")
def head(g):
    doll(g, "head")


@thing("arm")
def arm(g):
    doll(g, "arm")


@thing("leg")
def leg(g):
    doll(g, "leg")


def bust(g, part, rz=0.0):
    """The head of the wooden figure, large, with a face and one part painted."""
    k = dict(kind=WOOD)
    c = lambda name: CORAL if part == name else WOODEN
    g.base(0.27, 0.06)
    g.lathe([(0.11, 0.05), (0.095, 0.10), (0.095, 0.22)], JOINT, n=11, caps=False, **k)
    with g.at(0, 0, 0.56, rz=rz):
        g.ball(0, 0, 0, (0.32, 0.335, 0.40), WOODEN, n=16, rings=10, rough=0, **k)
        if part != "face":
            for s in (-1, 1):
                g.bead(s * 0.115, -0.302, 0.075, 0.030, INK)
        if part != "nose":
            g.ball(0, -0.335, -0.03, (0.042, 0.05, 0.055), JOINT, n=8, rings=5, rough=0, **k)
        for s in (-1, 1):
            if part != "ear" or s > 0:
                g.ball(s * 0.32, 0.02, 0.0, (0.035, 0.055, 0.080), JOINT, n=8, rings=5, rough=0, **k)
        if part not in ("mouth", "face"):
            g.rod(arc(0, -0.13 if part != "nose" else -0.19, 0.10, 215, 325, 6, y=-0.292 if part != "nose" else -0.262), 0.013, "#A9824E", n=5)
        if part == "nose":
            # Bridge, tip and wings in one piece.
            rows = ((0.150, 0.030, 0.012), (0.095, 0.036, 0.040), (0.03, 0.046, 0.080), (-0.03, 0.062, 0.125), (-0.075, 0.088, 0.150), (-0.115, 0.098, 0.130), (-0.140, 0.080, 0.075), (-0.150, 0.045, 0.030))
            turns = np.linspace(-PI / 2, PI / 2, 11)
            v = [(w * math.sin(t) * (1 + 0.10 * (w > 0.08) * abs(math.sin(2 * t))), -0.285 - out * math.cos(t) ** 0.8, z) for z, w, out in rows for t in turns]
            n = len(turns)
            g.add(v, [[(k + 1) * n + i, (k + 1) * n + i + 1, k * n + i + 1, k * n + i] for k in range(len(rows) - 1) for i in range(n - 1)], CORAL)
            for s in (-1, 1):
                g.ball(s * 0.034, -0.372, -0.142, (0.020, 0.030, 0.010), "#8E2F22", n=7, rings=3, rough=0)
        elif part == "mouth":
            g.ball(0, -0.268, -0.165, (0.135, 0.05, 0.085), "#5A1B1E", n=12, rings=5, rough=0)
            g.plate([(-0.095, -0.135), (0.095, -0.135), (0.082, -0.172), (-0.082, -0.172)], -0.330, -0.27, WHITE, bev=0.010, kind=GLAZE)
            g.ball(0, -0.305, -0.222, (0.068, 0.03, 0.032), "#F28A98", n=9, rings=4, rough=0)
            p = [(0.155 * math.cos(a), -0.312 + 0.055 * math.cos(a) ** 2, -0.165 + (0.092 + (0.014 * math.cos(4 * a) if math.sin(a) > 0 else 0.012)) * math.sin(a)) for a in np.linspace(0, 2 * PI, 19)[:-1]]
            g.rod(p, 0.036, CORAL, n=7, closed=True, kind=GLAZE)
        elif part == "face":
            g.ball(0, -0.085, -0.015, (0.268, 0.282, 0.335), CORAL, n=15, rings=9, rough=0)
            for s in (-1, 1):
                g.ball(s * 0.105, -0.345, 0.06, (0.062, 0.035, 0.072), WHITE, n=9, rings=5, rough=0, rz=s * 0.35)
                g.ball(s * 0.108, -0.372, 0.06, (0.036, 0.022, 0.044), INK, n=8, rings=4, rough=0, rz=s * 0.35)
                g.rod(smooth([(s * 0.05, -0.355, 0.165), (s * 0.11, -0.345, 0.19), (s * 0.18, -0.30, 0.165)], 5), [0.010, 0.017, 0.018, 0.015, 0.008], "#7A2A1C", n=5)
            g.ball(0, -0.375, -0.045, (0.045, 0.045, 0.048), "#D9492F", n=8, rings=5, rough=0)
            g.rod(arc(0, -0.115, 0.115, 205, 335, 7, y=-0.345), [0.010, 0.017, 0.020, 0.021, 0.020, 0.017, 0.010], "#7A1F1A", n=5)
        elif part == "ear":
            with g.at(-0.325, 0.03, 0.01, rz=PI):
                ear_shape(g, 0.17)


def ear_shape(g, r):
    """An ear that sticks out to +X."""
    pts = [(0.62 * r * math.sin(a) * (1.0 + 0.18 * math.cos(a)), r * 1.05 * math.cos(a)) for a in np.linspace(0, 2 * PI, 17)[:-1]]
    # In y and z, looking to X.
    v = [(0.0, p, q) for p, q in pts] + [(0.055, p * 0.96, q * 0.96) for p, q in pts] + [(0.085, p * 0.84, q * 0.84) for p, q in pts] + [(0.045, p * 0.62, q * 0.62) for p, q in pts] + [(0.030, 0.01, 0.0)]
    n = len(pts)
    f = [[k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i] for k in range(3) for i in range(n)]
    f += [[3 * n + i, 3 * n + (i + 1) % n, 4 * n] for i in range(n)]
    u = np.array(v)
    q = f[0]
    if np.cross(u[q[1]] - u[q[0]], u[q[2]] - u[q[0]]) @ (u[q[0]] * (0, 1, 1)) < 0:
        f = [w[::-1] for w in f]
    g.add(v, f, CORAL)
    g.ball(0.045, 0.02, -0.02 * r, (0.02, r * 0.20, r * 0.30), "#C8402A", n=8, rings=5, rough=0)
    g.rod([(0.060, 0.30 * r * math.cos(a) + 0.03 * r, 0.48 * r * math.sin(a) + 0.12 * r) for a in np.linspace(-0.7, 2.6, 7)], r * 0.09, "#FF8A6C", n=5)


@thing("face")
def face_(g):
    bust(g, "face")


@thing("nose")
def nose(g):
    bust(g, "nose", rz=-0.75)


@thing("mouth")
def mouth(g):
    bust(g, "mouth")


@thing("ear")
def ear(g):
    bust(g, "ear", rz=1.05)


@thing("eye")
def eye(g):
    g.base(0.24, 0.05)
    g.rod([(0, 0.05, 0.04), (0, 0.05, 0.30)], 0.030, TIMBER, n=7, kind=WOOD)
    with g.at(0, 0, 0.52):
        g.ball(0, 0.0, 0, (0.395, 0.155, 0.225), WHITE, n=18, rings=9, rough=0, kind=GLAZE)
        g.ball(0, 0.075, 0.004, (0.41, 0.15, 0.245), "#C98A62", n=14, rings=7, rough=0)
        with g.facing(0, -0.142, 0.0):
            with g.firm():
                g.lathe([(0.165, -0.02), (0.16, 0.012), (0.085, 0.031), (0, 0.036)], [DEEP, SEA, INK], n=18, caps=False, kind=GLAZE)
        g.ball(-0.055, -0.185, 0.065, (0.032, 0.012, 0.036), "#FFFFFF", n=8, rings=4, rough=0)
        lid = lambda q, lift: [(0.42 * math.cos(a), -0.05 - 0.115 * math.sin(a) ** 0.8, q * 0.245 * math.sin(a) + lift) for a in np.linspace(0, PI, 11)]
        g.rod(lid(1, 0.0), [0.018] + [0.044] * 9 + [0.018], "#C98A62", n=7)
        g.rod(lid(-1, 0.0), [0.018] + [0.036] * 9 + [0.018], "#C98A62", n=7)
        for i in range(7):
            a = PI * (i + 1) / 8
            p = np.array([0.42 * math.cos(a), -0.05 - 0.115 * math.sin(a) ** 0.8 - 0.03, 0.245 * math.sin(a) + 0.02])
            d = np.array([0.55 * math.cos(a), -0.75, 0.75])
            g.rod([tuple(p), tuple(p + d * 0.07), tuple(p + d * 0.11 + np.array([0, 0, 0.03]))], [0.018, 0.014, 0.003], INK, n=5)
        g.rod(smooth([(-0.34, -0.03, 0.36), (-0.10, -0.08, 0.46), (0.20, -0.07, 0.44), (0.40, -0.02, 0.32)], 9), [0.018, 0.034, 0.044, 0.046, 0.046, 0.044, 0.038, 0.028, 0.010], "#5A3422", n=7)


@thing("beard")
def beard(g):
    """A long ginger beard on the wooden head."""
    bust(g, "beard")
    c = "#C25A2A"
    with g.at(0, 0, 0.56):
        g.ball(0, -0.145, -0.24, (0.285, 0.225, 0.235), c, n=15, rings=8, rough=0.03)
        for i in range(7):
            x = -0.225 + 0.075 * i
            l = 0.20 + 0.13 * math.cos(x * 6)
            g.rod(smooth([(x, -0.30 + abs(x) * 0.35, -0.22), (x * 0.95, -0.335 + abs(x) * 0.4, -0.30 - l * 0.4), (x * 0.75, -0.27 + abs(x) * 0.3, -0.29 - l)], 5), [0.045, 0.058, 0.056, 0.042, 0.008], mix(c, (SUNNY, BROWN)[i % 2], 0.14), n=6)
        for s in (-1, 1):
            g.rod(smooth([(s * 0.29, -0.06, 0.06), (s * 0.30, -0.12, -0.08), (s * 0.24, -0.20, -0.22)], 5), [0.03, 0.05, 0.065, 0.08, 0.08], c, n=7)
            g.rod(smooth([(s * 0.01, -0.355, -0.095), (s * 0.10, -0.355, -0.11), (s * 0.20, -0.29, -0.06), (s * 0.235, -0.26, 0.0)], 6), [0.034, 0.045, 0.042, 0.034, 0.024, 0.008], mix(c, SUNNY, 0.12), n=7)
        g.ball(0, -0.352, -0.155, (0.07, 0.025, 0.022), "#8E2A2A", n=8, rings=4, rough=0)


@thing("tooth")
def tooth(g):
    """A back tooth: four bumps above, two roots in the gum."""
    g.lathe([(0.34, 0), (0.36, 0.03), (0.34, 0.08), (0.28, 0.12), (0, 0.13)], PINK, n=24, caps=False, kind=GLAZE)
    n = 24
    rows = ((0.29, 0.225, 0.0), (0.36, 0.265, 0.05), (0.46, 0.305, 0.05), (0.56, 0.320, 0.07), (0.66, 0.300, 0.10), (0.715, 0.235, 0.12), (0.690, 0.130, 0.05), (0.640, 0.0, 0.0))
    v = []
    for k, (z, r, dent) in enumerate(rows):
        for i in range(n):
            a = 2 * PI * i / n
            f = 1 - dent * (0.5 + 0.5 * math.cos(4 * a))
            up = 0.060 * (0.5 - 0.5 * math.cos(4 * a)) * (k in (4, 5, 6))
            # Between the roots the crown is cut away at the foot.
            v.append((r * f * math.cos(a) * 1.05, r * f * math.sin(a) * 0.90, z + up + (0.09 * max(math.sin(a) ** 2 - 0.35, 0) if k == 0 else 0)))
    g.add(v, [[k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i] for k in range(len(rows) - 1) for i in range(n)], "#FBFAF4", kind=GLAZE)
    for s in (-1, 1):
        g.rod([(s * 0.115, 0, 0.42), (s * 0.150, 0, 0.27), (s * 0.150, 0, 0.16), (s * 0.125, 0, 0.06)], [0.135, 0.125, 0.095, 0.07], "#FBFAF4", n=10, caps=False, kind=GLAZE)


def wooden_hand(g, painted, fingers, thumb, k=1.0):
    """A hand with its palm to the viewer. fingers: colour and whether each is stretched."""
    g.base(0.24, 0.05)
    g.lathe([(0.11, 0.04), (0.125, 0.06), (0.115, 0.20), (0.10, 0.24)], WOODEN, n=12, caps=False, kind=WOOD)
    g.lathe([(0.13, 0.05), (0.14, 0.06), (0.14, 0.11), (0.13, 0.12)], SEA, n=12, caps=False)
    g.b(0, 0, 0.23, 0.38, 0.16, 0.33, painted, r=0.075)
    for i, (color, straight) in enumerate(fingers):
        x = -0.142 + 0.095 * i
        long = (0.25, 0.33, 0.37, 0.33)[i]
        if straight:
            p = [(x, 0, 0.52), (x * 1.12, 0.01, 0.52 + long * 0.5), (x * 1.22, 0.0, 0.52 + long)]
            g.rod(p, [0.050, 0.050, 0.043], color, n=8)
            g.ball(p[-1][0], p[-1][1], p[-1][2], 0.043, color, n=8, rings=4, rough=0)
        else:
            g.rod(smooth([(x, 0.0, 0.52), (x, -0.045, 0.60), (x, -0.125, 0.57), (x, -0.13, 0.47)], 6), 0.049, color, n=8)
            g.ball(x, -0.13, 0.465, 0.047, color, n=8, rings=4, rough=0)
    color, straight = thumb
    p = smooth([(0.13, -0.02, 0.30), (0.25, -0.03, 0.40), (0.31, -0.02, 0.53)], 5) if straight else smooth([(0.15, -0.05, 0.31), (0.17, -0.13, 0.38), (0.05, -0.19, 0.44)], 5)
    g.rod(p, [0.062, 0.060, 0.057, 0.053, 0.046], color, n=8)
    g.ball(*p[-1], 0.047, color, n=8, rings=5, rough=0)


@thing("hand")
def hand(g):
    wooden_hand(g, CORAL, [(CORAL, True)] * 4, (CORAL, True))


@thing("finger")
def finger(g):
    wooden_hand(g, WOODEN, [(WOODEN, False)] * 3 + [(CORAL, True)], (WOODEN, False))


@thing("foot")
def foot(g):
    k = dict(kind=WOOD)
    with g.at(rz=-0.80):
        g.deck(rect(0.95, 0.46, 0.10, k=4, x=0.09), 0, 0.05, TIMBER, bev=0.015, **k)
        with g.at(-0.17, 0, 0.05):
            g.lathe([(0.125, 0.24), (0.115, 0.32), (0.145, 0.52), (0.15, 0.66), (0.13, 0.70), (0, 0.71)], WOODEN, n=13, caps=False, **k)
            g.ball(0, 0, 0.225, 0.125, JOINT, n=11, rings=6, rough=0, **k)
            g.ball(-0.03, 0, 0.11, (0.155, 0.125, 0.115), CORAL, n=12, rings=6, rough=0)
            g.rod(smooth([(0.0, 0, 0.16), (0.17, 0.0, 0.135), (0.34, 0.0, 0.080)], 6), [0.115, 0.12, 0.12, 0.112, 0.10, 0.078], CORAL, n=11)
            for y, r, x in ((-0.110, 0.060, 0.455), (-0.020, 0.048, 0.475), (0.052, 0.043, 0.450), (0.115, 0.039, 0.410), (0.168, 0.035, 0.355)):
                g.ball(x, y, r + 0.002, (r * 1.7, r * 0.93, r), CORAL, n=9, rings=5, rough=0)
                with g.firm(), g.at(x + r * 0.85, y, r * 1.72, ry=0.50):
                    g.deck(circle(r * 0.58, 8, ry=r * 0.58), 0, r * 0.22, "#FFE3D8", bev=r * 0.10, hidden=True)
            g.ball(0.31, 0.02, 0.055, (0.13, 0.170, 0.060), CORAL, n=12, rings=5, rough=0)
