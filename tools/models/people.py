# SPDX-License-Identifier: Apache-2.0
"""The people of Falatide as clay puppets.

    blender -b --factory-startup -P tools/models/people.py -- [--draft] [--fine] [NAME ...]

writes generated/models/NAME.glb with one skin, face morph targets and clips. A draft keeps what is hidden.
With --fine it writes NAME-fine.glb, about three and a half times as many triangles, for computers and close-ups.
"""

import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from acting import *  # noqa: E402,F403
from lean import shrink  # noqa: E402
from parts import *  # noqa: E402,F403
from puppet import *  # noqa: E402,F403
from wardrobe import *  # noqa: E402,F403

MORPHS = ['blink', 'smile', 'mouth-a', 'mouth-o', 'mouth-e', 'mouth-m', 'brows-up', 'brows-down',
          'look-left', 'look-right', 'look-up', 'look-down']


# People ------------------------------------------------------------------------------------------------

def lia(school=False):
    """Eleven, two bunches and a diving mask. At school: dungarees, a yellow hair band and a satchel."""
    skin = rgb('#C98A62')
    look = dict(
        skin=skin, blush=rgb('#E2795C'), lip=rgb('#CB7459'), line=rgb('#6E2F2A'), iris=(rgb('#8A4E24'), rgb('#3E1E10')),
        lash=rgb('#2B1A18'), brow=rgb('#3E2620'), hair=rgb('#5A372B'), stripe=rgb('#1FA6A0'), shirt=rgb('#FBF1DC'),
        shorts=rgb('#35549E'), hem=rgb('#6E8BC9'))
    person = Person()
    become(person)
    clay = Clay(MORPHS, pick(1, 2))
    clay.coarse = ('legs', 'shoes', 'bucket', 'apron', 'prop')
    head(clay, look)
    features(clay, look)
    bunches(clay, look)
    if school:
        clay.part, clay.space = 'mask', person.skullward
        e = np.radians(np.linspace(14, 166, 11))
        d = unit(np.stack([np.cos(e), np.sin(e), 0.30 + 0 * e], -1))
        band = sweep(on_head(d, 0.030 - 0.013 * np.sin(e) ** 6), np.full(11, 0.0130), np.full(11, 0.0085), d, 4, math.pi / 4)
        clay.grid(band, paint(rgb('#FFC247'), band, 104), 'head')
    else:
        diving_mask(clay)
    shirt(clay, look)
    if school:
        blue = look['shorts'] * 1.12
        patch(clay, BODY, [58, 58, 50, 42, 38], [-58, -58, -50, -42, -38], [0.396, 0.450, 0.480, 0.530, 0.602], blue, out=0.017, cols=6)
        patch(clay, BODY, 302, 58, [0.392, 0.462], blue, out=0.015, cols=8)
        patch(clay, BODY, 20, -20, [0.505, 0.560], look['hem'], out=0.024, cols=4)
        for s in (1, -1):
            tube_on(clay, [(s * 0.050, 0.590, 0.098), (s * 0.060, 0.650, 0.078), (s * 0.056, 0.690, 0.022), (s * 0.040, 0.670, -0.056), (s * 0.026, 0.590, -0.096), (s * 0.020, 0.470, -0.118)], 0.0125, 0.0045, blue,
                    lambda q: q - np.array([0, 0.60, 0]), torso_weight, 4, 7)
            button(clay, BODY, s * 29, 0.588, 0.0100, rgb('#FFC247'), out=0.024)
    arm(clay, look, 1, 'grip')
    arm(clay, look, -1, 'open')
    legs(clay, look, bare=not school)
    if school:
        shoes(clay, rgb('#FF6B4A'), look['shirt'], cap=look['shirt'], fat=0.98)
        satchel(clay)
    else:
        bucket(clay)
    root = on_head(aim(106, 15), 0.022)
    return clay, person, [root, root * np.array([-1, 1, 1])]


def begin(person, look):
    become(person)
    clay = Clay(MORPHS, pick(1, 2))
    clay.coarse = ('legs', 'shoes', 'bucket', 'apron', 'prop')
    head(clay, look)
    features(clay, look)
    return clay


def tails(yaw=100, pitch=0):
    root = on_head(aim(yaw, pitch), 0.015)
    return [root, root * np.array([-1, 1, 1])]


def on_hip(person, s, x, y, z):
    """The quiet pose of a hand resting on the hip, in metres of the person."""
    k = '_l' if s > 0 else '_r'
    m = np.array([s, 1, 1.0])
    at = SHOULDER * m + (np.array([x, y, z]) * m - person.shoulder * m) / person.reach
    return {'hand' + k: at, 'finger' + k: (-0.30 * s, -0.45, 0.85), 'palm' + k: (-1.0 * s, -0.15, -0.35), 'pole' + k: (1.0 * s, 0.1, -0.55)}


def bruno():
    """The owner of the café: a barrel of a man, full beard, curls, coral apron, a pencil behind the ear."""
    skin = rgb('#A96A44')
    look = dict(skin=skin, blush=rgb('#C4583F'), lip=rgb('#A3533F'), line=rgb('#4A1D1A'), iris=(rgb('#74441F'), rgb('#2E180C')),
                lash=rgb('#1E1312'), brow=rgb('#2B1D1B'), hair=rgb('#4A322B'))
    p = Person(heel=0.058, smile=6.8, skew=0.3, sides=24, head=np.array([0, 1.330, 0.012]), scale=1.10, upper=0.188, lower=0.172, arm=1.48, hand=1.55, foot=1.42, toes=0.104,
               skull=(0.234, 0.218, 0.210), square=2.4, cheek=0.055, chin=0.02, eye=(20.5, 2.5), eye_size=(9.6, 10.8), lid=0.95,
               nose=(0.030, 0.0245, 0.0270), nose_at=-9.5, brow=1.55, lashes=False, freckles=False, ear=1.05, carries=False)
    p.body(0.470, 0.985, [1.55, 1.50, 1.60, 1.78, 1.72, 1.55, 1.25, 1.10], [1.40, 1.45, 1.75, 2.10, 1.75, 1.45, 1.20, 1.10])
    p.stand = dict(hips=(2, 0, -1), spine=(-7, 0, 1), chest=(4, 0, 0), neck=(2, 0, 0), head=(-1, 0, -3), lift=(-0.006, -0.008, 0.006),
                   foot_l=(0.066, 0.052, 0.004), foot_r=(-0.066, 0.052, 0.0), toe_l=(0, 24, 0), toe_r=(0, -22, 0),
                   hand_r=(-0.182, 0.430, 0.045), **on_hip(p, 1, 0.262, 0.700, 0.085))
    clay = begin(p, look)
    chalk, coral = rgb('#F3E8D2'), rgb('#FF6B4A')
    garment(clay, BODY, [(0.350, 0.655, chalk, pick(3, 4))], 14, collar=(chalk * 1.04, 0.036))
    for s in (1, -1):
        sleeve(clay, s, chalk, chalk * 0.92, end=0.60, r=0.0390)
        arm(clay, look, s, 'open')
    # Apron: bib, skirt, strings.
    ys = np.array([0.240, 0.330, 0.440, 0.462, 0.500, 0.618])
    wide = np.array([66, 77, 79, 70, 48, 36])
    patch(clay, skirt(0.235, 0.122, 0.100), wide, -wide, ys, coral, out=0.006, cols=7, name='apron', hem=0.24, lined=True)
    patch(clay, BODY, 288, 72, [0.452, 0.474], coral * 0.8, out=0.006, cols=8, name='apron')
    patch(clay, BODY, 30, -30, [0.385, 0.425], coral * 0.86, out=0.012, cols=4, name='apron', hem=0.24)
    for s in (1, -1):
        tube_on(clay, [(s * 0.052, 0.612, 0.082), (s * 0.058, 0.660, 0.064), (s * 0.052, 0.693, 0.020), (s * 0.040, 0.690, -0.040)], 0.010, 0.004, coral * 0.92,
                lambda q: q - np.array([0, 0.60, 0]), torso_weight, 4, 5)
    trousers(clay, rgb('#4A5578'), rgb('#3E4868'), end=0.050, wide=1.08, top=0.37)
    shoes(clay, rgb('#6B3F2A'), rgb('#2E1C16'), fat=1.02)
    beard(clay, look, look['hair'], long=0.052)
    moustache(clay, look, look['hair'] * 1.45, half=15.5, wide=0.0145, droop=1.0, up=6.2, curl=1.5)
    shell(clay, tilt_line(44, -28), [(0.0, 0.002), (0.0, 0.020), (0.12, 0.030), (0.5, 0.036), (1.0, 0.036)], look['hair'] * 0.86, n=pick(12, 14), name='hair', ao=0.8)
    curls(clay, look, [(0, 48, 1.0), (23, 46, 1.05), (-23, 45, 1.0), (46, 39, 1.05), (-46, 40, 1.05), (66, 27, 1.0), (-66, 27, 1.0), (82, 11, 0.85), (-82, 11, 0.85),
                       (12, 71, 1.35), (-52, 66, 1.35), (76, 60, 1.35), (100, 30, 1.25), (-106, 34, 1.3), (118, -2, 1.15), (-124, 2, 1.2),
                       (150, 44, 1.45), (-150, 30, 1.4), (152, 2, 1.3), (180, -20, 1.2)], 0.054)
    clay.part, clay.space = 'pencil', p.skullward
    a, b = on_head(aim(-74, 20), 0.030), on_head(aim(-101, 6), 0.026)
    way = unit(a - b)
    for x0, x1, r, c in ((-0.010, 0.090, 0.0062, rgb('#FFC247')), (-0.024, -0.010, 0.0066, rgb('#E86C6A'))):
        q = sweep([b + way * x for x in (x0, x0 + 1e-6, x1)], np.array([0.0, r, r]), np.array([0.0, r, r]), [0, 1, 0], 5)
        clay.grid(q, c, 'head', WOOD)
    q = sweep([b + way * x for x in (0.090, 0.110)], np.array([0.0062, 0.0]), np.array([0.0062, 0.0]), [0, 1, 0], 5)
    clay.grid(q, np.array([[rgb('#F0CFA0')] * 5, [rgb('#2B2B3A')] * 5]), 'head', WOOD, facing=way)
    return clay, p, tails()


def rosa(home=False):
    """Seventy-eight, a scooter helmet, goggles, no intention of slowing down. At home: white curls, a cardigan over her dress."""
    skin = rgb('#DDA582')
    look = dict(skin=skin, blush=rgb('#EE8A78'), lip=rgb('#D9606A'), line=rgb('#7A2E34'), iris=(rgb('#3F8DB8'), rgb('#173A5C')),
                lash=rgb('#4A3A44'), brow=rgb('#D8D2DE'), hair=rgb('#E9E4EC'))
    p = Person(heel=0.058, smile=6.1, skew=1.0, sides=23, head=np.array([0, 1.055, 0.020]), scale=1.0, upper=0.146, lower=0.134, arm=1.22, hand=1.16, foot=1.12, toes=0.100,
               skull=(0.222, 0.208, 0.204), square=2.2, cheek=0.075, chin=0.045, eye=(21.0, 1.0), eye_size=(10.2, 11.2), lid=0.93,
               nose=(0.0215, 0.0190, 0.0215), nose_at=-10, brow=1.15, lashes=True, freckles=False, ear=1.0, carries=False)
    p.body(0.375, 0.760, [1.30, 1.30, 1.38, 1.45, 1.38, 1.28, 1.15, 1.05], [1.30, 1.30, 1.40, 1.55, 1.40, 1.25, 1.15, 1.05])
    p.stand = dict(hips=(6, 0, 0), spine=(5, 0, 0), chest=(-6, 0, 0), neck=(-2, 0, 0), head=(-5, 0, 3), lift=(0.0, -0.006, -0.004),
                   foot_l=(0.058, 0.052, 0.006), foot_r=(-0.058, 0.052, -0.004), toe_l=(0, 20, 0), toe_r=(0, -20, 0),
                   **on_hip(p, 1, 0.196, 0.565, 0.050), **on_hip(p, -1, 0.196, 0.565, 0.050))
    clay = begin(p, look)
    laughter(clay, look)
    clay.coarse += ('clothes', 'hat')
    plum, sun = rgb('#7A3E6E'), rgb('#FFC247')
    coat = skirt(0.165, 0.150, 0.132)
    if home:
        return rosa_home(clay, look, p, coat, plum, sun)
    garment(clay, coat, [(0.165, 0.200, plum * 1.25, 0), (0.200, 0.655, plum, pick(3, 4))], 14, collar=(plum * 1.15, 0.030))
    patch(clay, coat, 5, -5, [0.200, 0.30, 0.42, 0.52, 0.64], plum * 1.22, out=0.004, cols=3, hem=0.165)
    patch(clay, coat, 180, -180, [0.440, 0.468], rgb('#4E2648'), out=0.006, cols=9, hem=0.165)
    for y in (0.560, 0.385, 0.290):
        button(clay, coat, 0, y, 0.0105, sun, hem=0.165)
    for s in (1, -1):
        sleeve(clay, s, plum, plum * 1.25, end=0.97, r=0.0400)
        arm(clay, look, s, 'open')
    # Scarf round the neck, one end over the shoulder.
    t = np.linspace(-math.pi, math.pi, 11)
    ring = np.stack([np.sin(t) * 0.064, 0.690 + 0.010 * np.cos(t * 1) * -1 + 0.004 * np.sin(3 * t), -0.004 + np.cos(t) * 0.060], -1)
    tube_on(clay, ring, 0.026, 0.021, sun, lambda q: q * np.array([1, 0, 1]), lambda q: {'chest': 0.6, 'neck': 0.4}, 5, 11)
    tube_on(clay, [(0.030, 0.690, 0.060), (0.050, 0.640, 0.098), (0.056, 0.570, 0.112), (0.050, 0.505, 0.118)], (0.016, 0.026, 0.030), 0.009, sun * 0.96, [0, 0.2, 1], 'chest', 5, 5)
    tube_on(clay, [(-0.020, 0.690, -0.060), (-0.034, 0.640, -0.098), (-0.050, 0.570, -0.125), (-0.040, 0.500, -0.150)], (0.016, 0.026, 0.030), 0.009, sun * 0.92, [0, 0.2, -1], 'chest', 5, 5)
    shoes(clay, rgb('#4A3040'), rgb('#22151E'), high=0.045, trim=rgb('#8E5A7E'))
    # Helmet with a pale stripe, and the curls that come out below.
    red, chalk = rgb('#D8402F'), rgb('#FBF1DC')
    line = tilt_line(33, -10)
    shell(clay, line, [(0.0, 0.020), (0.0, 0.044), (0.05, 0.053), (0.28, 0.063), (0.60, 0.068), (1.0, 0.068)], red, n=17, kind=GLAZE, ao=0.92)
    clay.part = 'hat'
    e = np.linspace(33, 186, 10)
    d = np.stack([0 * e, np.sin(np.radians(e)), np.cos(np.radians(e))], -1)
    stripe = on_head(d, np.interp(e, [33, 60, 100, 150, 182], [0.056, 0.069, 0.0735, 0.071, 0.060]))
    q = np.stack([stripe + np.array([x, y * 1.0, 0])[None] * 1.0 for x, y in ((0.029, -0.016), (0.024, 0.0015), (-0.024, 0.0015), (-0.029, -0.016))], 1)
    clay.grid(q, paint(chalk, q, 125), 'head', GLAZE, round_u=False)
    yaw = np.linspace(-180, 180, 17)
    d = aim(yaw, line(yaw) + 1.5)
    q = sweep(on_head(d, 0.046), np.full(17, 0.0085), np.full(17, 0.0085), d, 4)
    clay.grid(q, paint(rgb('#8E2A24'), q, 126), 'head', GLAZE)
    goggles(clay, (17, 50), 13.5, 11.5, rgb('#B98A4A'), lift=0.070)
    for s in (1, -1):
        yaw = s * np.linspace(33, 178, 7)
        d = aim(yaw, tilt_line(52, 12)(yaw))
        q = sweep(on_head(d, 0.0665), np.full(7, 0.013), np.full(7, 0.004), d, 4, math.pi / 4)
        clay.grid(q, paint(rgb('#5A3A2E'), q, 127), 'head')
    curls(clay, look, [(s * y, a, k) for s in (1, -1) for y, a, k in ((64, 16, 0.80), (78, 2, 0.95), (100, -14, 1.05), (128, -23, 1.12), (160, -30, 1.12))], 0.052, n=6)
    return clay, p, tails()


def rosa_home(clay, look, p, coat, plum, sun):
    sea, chalk = rgb('#2FA39B'), rgb('#FBF1DC')
    garment(clay, coat, [(0.165, 0.200, chalk, 0), (0.200, 0.655, sea, pick(3, 4))], 14, collar=(chalk, 0.026))
    for y in (0.600, 0.545, 0.490):
        button(clay, coat, 0, y, 0.0085, chalk, hem=0.165)
    # The cardigan is open in front.
    ys = [0.330, 0.352, 0.44, 0.53, 0.60, 0.660]
    for s in (1, -1):
        edge = s * np.array([31, 31, 28, 26, 26, 34])
        patch(clay, coat, *((181, edge) if s > 0 else (edge, -181)), ys, plum * 1.08, out=0.010, cols=pick(6, 8), hem=0.165, lined=True)
        patch(clay, coat, *((edge + 9, edge) if s > 0 else (edge, edge - 9)), ys, plum * 1.45, out=0.015, cols=3, hem=0.165)
        patch(clay, coat, s * 72, s * 44, [0.385, 0.440], plum * 1.45, out=0.015, cols=3, hem=0.165)
        sleeve(clay, s, plum * 1.08, plum * 1.45, end=0.92, r=0.0400)
        arm(clay, look, s, 'open')
    t = np.linspace(-math.pi, math.pi, 11)
    beads = np.stack([np.sin(t) * 0.060, 0.668 - 0.030 * np.cos(t), -0.002 + np.cos(t) * 0.078], -1)
    tube_on(clay, beads, 0.0075, 0.0075, sun, lambda q: q * np.array([1, 0, 1]), {'chest': 0.8, 'neck': 0.2}, 4, 14, kind=GLAZE)
    trousers(clay, rgb('#C98A7A'), rgb('#C98A7A'), end=0.050, wide=0.80, top=0.23, tuck=True)
    shoes(clay, rgb('#FF6B4A'), chalk, cap=rgb('#FF8E70'), fat=1.04)
    shell(clay, tilt_line(45, -30), [(0.0, 0.002), (0.0, 0.018), (0.12, 0.028), (0.5, 0.036), (1.0, 0.040)], look['hair'] * 0.90, n=pick(12, 14), name='hair', ao=0.85)
    curls(clay, look, [(0, 52, 1.05), (24, 49, 1.05), (-22, 48, 1.10), (46, 40, 1.05), (-46, 41, 1.05), (66, 27, 1.0), (-66, 27, 1.0), (84, 9, 0.95), (-84, 9, 0.95),
                       (14, 72, 1.35), (-48, 66, 1.35), (72, 60, 1.35), (102, 28, 1.30), (-106, 32, 1.35), (116, -4, 1.20), (-120, -2, 1.25),
                       (142, 44, 1.60), (-146, 38, 1.60), (180, 62, 1.60), (180, 26, 1.65), (146, 8, 1.50), (-150, 4, 1.50), (180, -10, 1.55), (158, -30, 1.25), (-158, -30, 1.25), (128, -26, 1.15), (-132, -26, 1.15)], 0.054, n=6)
    return clay, p, tails()


def oilskin(clay, look, p):
    sun, dark = rgb('#FFC247'), rgb('#DE9A2C')
    coat = skirt(0.195, 0.146, 0.124)
    garment(clay, coat, [(0.195, 0.640, sun, pick(4, 5)), (0.640, 0.690, sun, 1)], 14, collar=None, seed=51)
    patch(clay, coat, 8, -4, [0.205, 0.30, 0.42, 0.54, 0.648], dark, out=0.005, cols=3, hem=0.195)
    for y in (0.615, 0.530, 0.440, 0.350):
        button(clay, coat, 2, y, 0.0110, rgb('#24305E'), out=0.012, hem=0.195)
    for s in (1, -1):
        patch(clay, coat, s * 62, s * 28, [0.345, 0.372], dark, out=0.008, cols=3, hem=0.195)
        sleeve(clay, s, sun, dark, end=0.96, r=0.0410)
        arm(clay, look, s, 'grip' if s > 0 else 'open')
    # The hood lies on the back, the collar stands wide.
    t = np.linspace(-math.pi, math.pi, 11)
    ring = np.stack([np.sin(t) * 0.066, 0.688 - 0.020 * np.cos(t) + 0.012 * (np.cos(t) < -0.3), -0.006 + np.cos(t) * 0.060 - 0.016 * (np.cos(t) < -0.3)], -1)
    tube_on(clay, ring, 0.026, 0.017, sun * 1.03, lambda q: (q - np.array([0, 0.62, 0])) * np.array([1, 0.4, 1]), lambda q: {'chest': 0.85, 'neck': 0.15}, 5, 12)
    clay.space = p.trunk
    hood = ball((0, 0.628, -0.090), (0.066, 0.060, 0.034), 8, 5)
    clay.grid(hood, paint(sun * 0.97, hood, 66), 'chest')
    trousers(clay, rgb('#35446F'), rgb('#35446F'), end=0.110, wide=0.92, top=0.23, tuck=True)
    shoes(clay, rgb('#24385F'), rgb('#141C38'), high=0.085, trim=rgb('#FF6B4A'), fat=1.02)


def jumper(clay, look):
    blue, cream, coral = rgb('#2F5FA8'), rgb('#F6ECD8'), rgb('#FF6B4A')
    loose = BODY.copy()
    loose[:, 1:3] *= np.array([1.10, 1.09, 1.08, 1.05, 1.03, 1.02, 1.0, 1.0, 1.0])[:, None]
    garment(clay, loose, [(0.338, 0.372, blue * 0.85, 0), (0.372, 0.470, blue, 2), (0.470, 0.496, cream, 0), (0.496, 0.512, blue, 0), (0.512, 0.556, coral, 0), (0.556, 0.572, blue, 0), (0.572, 0.598, cream, 0), (0.598, 0.660, blue, 1), (0.660, 0.690, blue, 0)],
            15, collar=None, seed=56, folds=1.2)
    for s in (1, -1):
        sleeve(clay, s, blue, blue * 0.85, end=0.97, r=0.0425, bump=1.3)
        arm(clay, look, s, 'grip' if s > 0 else 'open')
    t = np.linspace(-math.pi, math.pi, 11)
    for y, r, wide, c in ((0.686, 0.058, 0.021, blue * 0.92), (0.708, 0.053, 0.018, blue)):
        ring = np.stack([np.sin(t) * r, np.full(11, y), -0.004 + np.cos(t) * r * 0.94], -1)
        tube_on(clay, ring, wide, 0.015, c, lambda q: q * np.array([1, 0, 1]), {'chest': 0.7, 'neck': 0.3}, 5, 12)
    trousers(clay, rgb('#8A6A54'), rgb('#A98669'), end=0.052, wide=0.94, top=0.37)
    shoes(clay, rgb('#FFC247'), cream, cap=cream, fat=1.0)


def marta(home=False):
    """The lighthouse keeper: tall, a yellow oilskin, hair tied up in a hurry, a lantern in her hand. At home: a thick striped jumper."""
    skin = rgb('#D0936C')
    look = dict(skin=skin, blush=rgb('#E27E62'), lip=rgb('#C96A58'), line=rgb('#6A2A28'), iris=(rgb('#3F8F6E'), rgb('#143D2E')),
                lash=rgb('#2B1A18'), brow=rgb('#4A302A'), hair=rgb('#7A4A34'))
    p = Person(heel=0.058, smile=5.1, skew=0.5, sides=30, head=np.array([0, 1.365, 0.006]), scale=1.03, upper=0.196, lower=0.182, arm=1.28, hand=1.36, foot=1.36, toes=0.102,
               skull=(0.212, 0.226, 0.206), square=2.2, cheek=0.040, jaw=0.075, chin=0.050, eye=(21.0, 1.5), eye_size=(10.4, 11.6), lid=0.90,
               nose=(0.0185, 0.0190, 0.0235), nose_at=-10.5, brow=1.10, lashes=True, freckles=True, ear=0.95, carries=True)
    p.body(0.600, 1.060, [1.35, 1.30, 1.30, 1.28, 1.30, 1.32, 1.12, 1.02], [1.35, 1.30, 1.30, 1.30, 1.30, 1.28, 1.12, 1.02])
    p.stand = dict(hips=(1, -6, 4), spine=(-3, 3, -5), chest=(1, 3, -2), neck=(1, 0, 2), head=(-1, 2, 4), lift=(0.018, -0.008, 0.0),
                   foot_l=(0.058, 0.052, -0.010), foot_r=(-0.078, 0.052, 0.024), toe_l=(0, 12, 0), toe_r=(0, -20, 0),
                   hand_l=(0.196, 0.440, 0.050), hand_r=(-0.178, 0.430, 0.030))
    clay = begin(p, look)
    if home:
        jumper(clay, look)
    else:
        oilskin(clay, look, p)
    lantern(clay)
    combed(clay, look, [(0, 43), (24, 41), (50, 31), (72, 13), (92, 4), (118, -14), (150, -28), (180, -31)], (180, 66), locks=pick(7, 8), per=2, cols=5, lift=0.020, ridge=0.014, puff=0.012)
    # The knot, and what came loose.
    clay.part, clay.space = 'hair', p.skullward
    top = on_head(aim(180, 74), 0.055)
    for i, (x, y, z, r) in enumerate(((0, 0.010, 0, 0.056), (0.030, 0.030, 0.012, 0.034), (-0.028, 0.034, -0.008, 0.033), (0.002, 0.048, -0.022, 0.030))):
        q = ball(top + np.array([x, y, z]), (r, r * 0.86, r), 7, 5, qmat(turn(x=20 * i, y=70 * i, z=25)))
        q = q + unit(q - top)[..., :] * (0.07 * r * np.sin(np.arange(7) / 7 * 6 * math.pi + np.arange(5)[:, None]))[..., None]
        c = np.clip(look['hair'] * (0.85 + 0.45 * np.linspace(1, 0, 5))[:, None, None] * np.ones(q.shape), 0, 1)
        clay.grid(q, paint(c, q, 70 + i), 'head')
    t = np.arange(8) / 8 * 2 * math.pi
    band = np.array([top + np.stack([np.cos(t) * r, np.full(8, y), np.sin(t) * r], -1) for y, r in ((-0.044, 0.034), (-0.034, 0.044), (-0.024, 0.036))])
    clay.grid(band, paint(rgb('#FF6B4A'), band, 71), 'head')
    lock(clay, look, [6, 26, 44, 54], [50, 44, 32, 18], 0.020, seed=22)
    lock(clay, look, [2, -16, -34, -48], [50, 45, 36, 24], 0.022, seed=23)
    lock(clay, look, [-4, 8, 16, 20], [49, 41, 33, 25], 0.017, seed=24)
    for s in (1, -1):
        lock(clay, look, [s * 60, s * 72, s * 78, s * 73], [34, 18, 0, -18 + 6 * s], 0.015, seed=26 + s)
    return clay, p, tails()


def nuno():
    """The driver of bus and boat: long and thin, peaked cap, grey moustache, a watch he does not trust."""
    skin = rgb('#C08460')
    look = dict(skin=skin, blush=rgb('#CF6E54'), lip=rgb('#B8644E'), line=rgb('#5A2622'), iris=(rgb('#66788F'), rgb('#26344A')),
                lash=rgb('#3A2C2C'), brow=rgb('#8D8A94'), hair=rgb('#A19DAA'))
    p = Person(brow_at=3.2, heel=0.058, smile=6.0, skew=-0.4, sides=32, head=np.array([0, 1.445, 0.026]), scale=1.02, upper=0.212, lower=0.200, arm=1.18, hand=1.42, foot=1.48, toes=0.112,
               skull=(0.200, 0.238, 0.204), square=2.3, cheek=0.030, jaw=0.050, chin=0.045, eye=(20.5, 3.0), eye_size=(9.6, 10.8), lid=0.95,
               nose=(0.0225, 0.0290, 0.0330), nose_at=-10.5, brow=1.45, lashes=False, freckles=False, ear=1.25, carries=False)
    p.body(0.690, 1.140, [1.25, 1.18, 1.16, 1.14, 1.16, 1.22, 1.06, 0.95], [1.25, 1.20, 1.20, 1.22, 1.16, 1.15, 1.05, 0.95])
    p.stand = dict(hips=(-3, 0, 0), spine=(8, 0, 1), chest=(6, 2, 0), neck=(3, 0, 0), head=(-10, -2, -4), lift=(-0.004, -0.004, -0.004),
                   foot_l=(0.044, 0.052, 0.0), foot_r=(-0.044, 0.052, -0.004), toe_l=(0, 9, 0), toe_r=(0, -9, 0),
                   hand_l=(0.080, 0.545, 0.150), finger_l=(-1.0, 0.10, 0.25), palm_l=(-0.05, -0.75, -0.65), pole_l=(0.8, -0.8, -0.4),
                   hand_r=(-0.140, 0.424, 0.020))
    clay = begin(p, look)
    laughter(clay, look, 0.8)
    navy, light = rgb('#35508F'), rgb('#4A68AE')
    garment(clay, BODY, [(0.345, 0.640, navy, 4), (0.640, 0.690, navy, 1)], 15, collar=None, seed=52)
    # Shirt and tie in the opening of the jacket, lapels beside it.
    patch(clay, BODY, [2, 16, 34, 62], [-2, -16, -34, -62], [0.520, 0.575, 0.635, 0.684], rgb('#F6ECD8'), out=0.009, cols=4)
    patch(clay, BODY, [2, 8, 5, 9], [-2, -8, -5, -9], [0.525, 0.560, 0.655, 0.682], rgb('#D8402F'), out=0.014, cols=3)
    for s in (1, -1):
        patch(clay, BODY, [s * 3, s * 40, s * 48, s * 62], [s * 1, s * 14, s * 32, s * 54], [0.505, 0.590, 0.625, 0.686], light, out=0.014, cols=3)
        patch(clay, BODY, s * 66, s * 34, [0.415, 0.436], light, out=0.007, cols=3)
        sleeve(clay, s, navy, light, end=0.94, r=0.0390)
        arm(clay, look, s, 'open')
    for y in (0.480, 0.420):
        button(clay, BODY, 2, y, 0.0105, rgb('#FFC247'), kind=METAL)
    tube_on(clay, np.stack([np.sin(np.linspace(-math.pi, math.pi, 9)) * 0.052, np.full(9, 0.690), np.cos(np.linspace(-math.pi, math.pi, 9)) * 0.049 - 0.004], -1), 0.013, 0.008, rgb('#F6ECD8'),
            lambda q: q * np.array([1, 0, 1]), {'chest': 0.7, 'neck': 0.3}, 5, 11)
    trousers(clay, rgb('#2B3F75'), rgb('#2B3F75'), end=0.042, wide=0.92)
    shoes(clay, rgb('#3A2B33'), rgb('#1A1218'), long=1.08, fat=0.94)
    # The watch.
    clay.part, clay.space = 'watch', p.limb(1)
    f = frame(ARM, [0, 0, 1])
    at = SHOULDER + ARM * (UPPER + LOWER - 0.002)
    t = np.arange(8) / 8 * 2 * math.pi
    ring = np.array([at + ARM * x + np.outer(np.cos(t) * r, f[:, 0]) + np.outer(np.sin(t) * r, f[:, 1]) for x, r in ((-0.007, 0.022), (-0.006, 0.0262), (0.006, 0.0258), (0.007, 0.022))])
    clay.grid(ring, rgb('#6B3F2A'), 'hand.L')
    back = unit(np.array([0.766, 0.643, 0]))
    dial = ball(at + back * 0.0255, (0.0135, 0.0045, 0.0135), 8, 5, np.stack([ARM, back, np.cross(ARM, back)], 1))
    clay.grid(dial, np.array([[rgb('#FFF6E4')] * 8, [rgb('#FFF6E4')] * 8] + [[rgb('#E8A83A')] * 8] * 3), 'hand.L', METAL)
    moustache(clay, look, look['hair'] * 1.1, half=17.0, wide=0.0165, droop=2.6, up=6.4, curl=3.0)
    # Grey hair under the cap.
    combed(clay, look, [(0, 40), (40, 33), (62, 22), (78, 6), (96, 0), (120, -16), (150, -26), (180, -28)], (180, 80), locks=8, per=2, cols=3, light=4, lift=0.012, ridge=0.009, reach=0.5)
    cap, gold = rgb('#2B3F75'), rgb('#FFC247')
    line = tilt_line(31, 6)

    def lifted(q):
        """The crown stands up in front and is flat on top."""
        up = q - HEAD
        q = q.copy()
        q[2:, :, 1] = np.minimum(q[2:, :, 1], HEAD[1] + 0.262 + 0.10 * up[2:, :, 2])
        return q
    shell(clay, line, [(0.0, 0.012), (0.0, 0.026)], gold, n=18)
    shell(clay, lambda y: line(y) + 0.3, [(0.0, 0.027), (0.16, 0.032)], gold, n=18, seed=122)
    shell(clay, lambda y: line(y) + 9.0, [(0.0, 0.030), (0.05, 0.062), (0.26, 0.078), (0.55, 0.066), (1.0, 0.045)], cap, n=18, seed=121, shape=lifted)
    clay.part, clay.space = 'hat', p.skullward
    yaw = np.linspace(-50, 50, 9)
    d = aim(yaw, line(yaw))
    bow = np.cos(np.radians(yaw * 1.8))[:, None]
    inner, ahead = on_head(d, 0.020), np.array([0, -0.34, 1.0])
    peak = np.stack([inner, inner + ahead * 0.075 * bow, inner + ahead * 0.072 * bow + np.array([0, -0.008, 0]), inner + np.array([0, -0.009, 0])])
    clay.grid(peak, paint(rgb('#1E2A55'), peak, 128), 'head', GLAZE, round_u=False, facing=(0, 1, 0.3))
    badge = ball(on_head(aim(0, 40), 0.052), (0.014, 0.014, 0.006), 7, 4)
    clay.grid(badge, gold, 'head', METAL)
    return clay, p, tails()


def tails_coat(clay, look, chalk, coral):
    night, silk = rgb('#2E3563'), rgb('#6A74B8')
    garment(clay, BODY, [(0.345, 0.440, night, 1), (0.440, 0.655, chalk, 3)], 14, collar=(chalk * 1.04, 0.032), seed=57)
    patch(clay, BODY, 70, -70, [0.425, 0.500], coral, out=0.007, cols=7)
    # The coat is cut away in front and long behind.
    ys = [0.205, 0.300, 0.400, 0.450, 0.530, 0.600, 0.660]
    long = skirt(0.195, 0.128, 0.112)
    for s in (1, -1):
        edge = s * np.array([140, 118, 76, 46, 34, 30, 42.0])
        patch(clay, long, *((181, edge) if s > 0 else (edge, -181)), ys, night, out=0.012, cols=pick(6, 8), hem=0.21, lined=True)
        lapel = s * np.array([32, 26, 24, 44.0]), s * np.array([44, 52, 56, 60.0])
        patch(clay, BODY, *(lapel[::-1] if s > 0 else lapel), [0.470, 0.540, 0.600, 0.668], silk, out=0.019, cols=3)
        sleeve(clay, s, night, chalk, end=0.95, r=0.0430)
        arm(clay, look, s, 'grip' if s > 0 else 'open')
    for y in (0.545, 0.600):
        button(clay, BODY, 0, y, 0.0080, rgb('#FFC247'), kind=METAL)
    q = ball(cloth(BODY, math.radians(50), 0.585, 0.030), (0.017, 0.015, 0.011), 7, 5, qmat(turn(y=50)))
    clay.part = 'buttons'
    clay.grid(q, paint(rgb('#FFC247'), q, 58), 'chest')


def bandana(clay, look, sea, chalk, knot):
    combed(clay, look, [(0, 40), (40, 33), (62, 20), (78, 2), (96, -4), (120, -18), (150, -26), (180, -28)], (180, 80), locks=8, per=2, cols=3, light=3, lift=0.008, ridge=0.006, reach=0.5)
    line = tilt_line(33, -8)
    shell(clay, line, [(0.0, 0.008), (0.0, 0.021), (0.07, 0.026), (0.34, 0.036), (1.0, 0.038)], sea, n=16, ao=0.9)
    yaw = np.linspace(-180, 180, 17)
    d = aim(yaw, line(yaw) + 3.0)
    q = sweep(on_head(d, 0.024), np.full(17, 0.017), np.full(17, 0.0085), d, 4)
    clay.grid(q, paint(sea * 0.72, q, 129), 'head')
    clay.part = 'hat'
    for y, e in ((13, 52), (-19, 51), (46, 48), (-52, 46), (78, 34), (-84, 33), (112, 28), (-118, 28)):
        t = np.arange(6) / 6 * 2 * math.pi
        q = np.array([on_head(near((y, e), np.cos(t) * r, np.sin(t) * r), 0.0375) for r in (3.6, 0.0)])
        clay.grid(q, chalk, 'head', facing=aim(y, e), ao=1.0)
    q = ball(knot, (0.022, 0.019, 0.019), 6, 5)
    clay.grid(q, paint(sea * 0.8, q, 130), 'head')
    for bone, side, fall in (('hair.L', 0.055, 0.075), ('hair.R', 0.018, 0.100)):
        out = unit(aim(152, 0) + np.array([side * 8, 0, 0]))
        pts = [knot, knot + out * 0.030 + [0, -0.012, 0], knot + out * 0.046 + [0, -fall * 0.6, 0], knot + out * 0.066 + [0, -fall, 0]]
        q = sweep(curve(pts, np.linspace(0, 1, 5)), np.array([0.007, 0.018, 0.024, 0.025, 0.004]), np.array([0.006, 0.007, 0.006, 0.005, 0.003]), out, 5)
        clay.grid(q, paint(sea * 0.92, q, 131), bone)


def teo(stage=False):
    """Fishmonger and tenor: a chest like a barrel on short legs, bandana, one earring, a fish in his hand.
    On the stage: tails, a sash, hair combed back, his music in his hand."""
    skin = rgb('#7C4C33')
    look = dict(skin=skin, blush=rgb('#A5503A'), lip=rgb('#8E4A3E'), line=rgb('#371513'), iris=(rgb('#6A3C1A'), rgb('#22110A')),
                lash=rgb('#150D0D'), brow=rgb('#1E1414'), hair=rgb('#33231F'))
    p = Person(heel=0.058, smile=5.7, skew=-0.6, sides=26, head=np.array([0, 1.350, 0.0]), scale=1.05, upper=0.196, lower=0.180, arm=1.60, hand=1.52, foot=1.38, toes=0.104,
               skull=(0.222, 0.220, 0.208), square=2.6, cheek=0.035, jaw=0.02, chin=0.045, eye=(21.0, 2.5), eye_size=(9.9, 11.2), lid=0.90,
               nose=(0.0290, 0.0215, 0.0240), nose_at=-10, brow=1.50, lashes=False, freckles=False, ear=1.0, carries=True)
    p.body(0.500, 1.020, [1.20, 1.18, 1.25, 1.35, 1.85, 1.85, 1.30, 1.10], [1.20, 1.18, 1.25, 1.42, 1.80, 1.60, 1.25, 1.10])
    p.stand = dict(hips=(4, 4, 0), spine=(-9, -2, 0), chest=(-5, -3, 0), neck=(6, 0, 0), head=(2, 3, -3), lift=(0.0, -0.006, 0.006),
                   foot_l=(0.074, 0.052, 0.008), foot_r=(-0.070, 0.052, -0.012), toe_l=(0, 26, 0), toe_r=(0, -18, 0),
                   hand_l=(0.200, 0.445, 0.060), hand_r=(-0.196, 0.440, 0.036), finger_r=(-0.22, -1, 0.25))
    clay = begin(p, look)
    sky, chalk, sea = rgb('#6FB6CC'), rgb('#F6ECD8'), rgb('#1FA6A0')
    if stage:
        sea = rgb('#FF6B4A')
        tails_coat(clay, look, chalk, sea)
    else:
        garment(clay, BODY, [(0.332, 0.655, sky, 4)], 14, collar=(sky * 1.1, 0.030), seed=54)
        for s in (1, -1):
            sleeve(clay, s, sky, sky * 1.12, end=0.42, r=0.0420)
            arm(clay, look, s, 'grip' if s > 0 else 'open')
        e = 1e-6
        ys = np.array([0.215, 0.230, 0.230 + e, 0.254, 0.254 + e, 0.340, 0.440, 0.462, 0.500, 0.612])
        wide = np.array([70, 71, 71, 73, 73, 79, 79, 66, 44, 28])
        tint = np.array([chalk, chalk, rgb('#4E8FC0'), rgb('#4E8FC0')] + [chalk] * 6)
        long = skirt(0.205, 0.128, 0.108)
        patch(clay, long, wide, -wide, ys, tint, out=0.006, cols=7, name='apron', hem=0.21, lined=True)
        patch(clay, BODY, 288, 72, [0.452, 0.472], chalk * 0.86, out=0.006, cols=8, name='apron')
        for s in (1, -1):
            tube_on(clay, [(s * 0.040, 0.606, 0.084), (s * 0.052, 0.655, 0.066), (s * 0.048, 0.690, 0.018), (s * 0.036, 0.688, -0.040)], 0.0080, 0.0035, chalk * 0.95,
                    lambda q: q - np.array([0, 0.60, 0]), torso_weight, 4, 5)
    # Bow tie.
    clay.part, clay.space = 'tie', p.trunk
    for s in (1, -1):
        x = np.array([0.0, 0.012, 0.026, 0.031])
        q = np.array([np.stack([np.full(6, s * a), 0.676 + np.sin(np.arange(6) / 6 * 6.283) * h, 0.064 + np.cos(np.arange(6) / 6 * 6.283) * z], -1)
                      for a, h, z in zip(x, (0.008, 0.017, 0.023, 0.0), (0.008, 0.010, 0.011, 0.0))])
        clay.grid(q, paint(sea * np.array([0.8, 1.0, 1.15, 0.9])[:, None, None], q, 67), 'chest')
    q = ball((0, 0.676, 0.070), (0.010, 0.012, 0.010), 6, 4)
    clay.grid(q, paint(sea * 0.8, q, 68), 'chest')
    if stage:
        trousers(clay, rgb('#2E3563'), rgb('#2E3563'), end=0.046, wide=0.98, top=0.37)
        shoes(clay, rgb('#2A2036'), rgb('#141020'), long=1.05, fat=0.98)
        score(clay)
    else:
        trousers(clay, rgb('#4A4560'), rgb('#4A4560'), end=0.110, wide=0.98, top=0.37, tuck=True)
        shoes(clay, rgb('#FF6B4A'), rgb('#A33A28'), high=0.080, trim=rgb('#FFC247'), fat=1.04)
        fish(clay)
    moustache(clay, look, look['hair'], half=12.5, wide=0.0095, droop=1.5, up=5.6, curl=5.0)
    # A little beard under the lip.
    clay.part, clay.space = 'beard', p.skullward

    def tuft(q):
        a, b = follow(np.array([14.0, 17.0, 21.0, 25.0]), np.full(4, -math.pi / 2), q)
        d = near((0, p.mouth), a, b)
        return sweep(on_head(d, np.array([0.002, 0.008, 0.012, 0.006])), np.array([0.004, 0.014, 0.015, 0.002]), np.array([0.003, 0.009, 0.010, 0.002]), d, 6)
    q = tuft(REST)
    clay.grid(q, paint(look['hair'], q, 69), 'head', CLAY, {m: tuft({**REST, **k}) for m, k in MOUTHS.items()})
    knot = on_head(aim(152, 0), 0.030)
    if stage:
        combed(clay, look, [(0, 44), (24, 43), (48, 35), (68, 18), (84, 0), (100, -10), (124, -24), (150, -32), (180, -34)], (180, 52), locks=8, per=2, cols=5, light=6, lift=0.020, ridge=0.012, puff=0.020)
        lock(clay, look, [10, -6, -16, -14], [58, 47, 38, 30], 0.016, seed=28)
    else:
        bandana(clay, look, sea, chalk, knot)
    # Earring.
    at = on_head(aim(88, -15), 0.014)
    t = np.linspace(0, 2 * math.pi, 8)
    ring = at + np.stack([0 * t, np.cos(t) * 0.013 - 0.010, np.sin(t) * 0.013], -1)
    q = sweep(ring, np.full(8, 0.0034), np.full(8, 0.0034), [1, 0, 0], 3)
    clay.grid(q, rgb('#FFC247'), 'head', METAL)
    return clay, p, [knot, knot]


def you():
    """The player: a borrowed coral hoodie and wet hair."""
    skin = rgb('#CB8E68')
    look = dict(skin=skin, blush=rgb('#E27A60'), lip=rgb('#C76C58'), line=rgb('#682C2A'), iris=(rgb('#4C74A8'), rgb('#1A3156')),
                lash=rgb('#241A2A'), brow=rgb('#3A2F4A'), hair=rgb('#4C3F62'))
    p = Person(heel=0.058, smile=4.7, skew=-0.4, sides=32, head=np.array([0, 1.195, 0.008]), scale=1.03, upper=0.168, lower=0.156, arm=1.20, hand=1.24, foot=1.26, toes=0.106,
               skull=(0.217, 0.220, 0.207), square=2.25, cheek=0.045, jaw=0.065, chin=0.042, eye=(21.5, 1.5), eye_size=(10.8, 12.0), lid=0.90,
               nose=(0.0190, 0.0170, 0.0190), nose_at=-10.5, brow=1.20, lashes=False, freckles=False, ear=1.0, carries=False)
    p.body(0.490, 0.880, [1.18, 1.15, 1.18, 1.22, 1.20, 1.18, 1.10, 1.02], [1.18, 1.18, 1.22, 1.28, 1.22, 1.18, 1.10, 1.02])
    p.stand = dict(hips=(0, 5, -3), spine=(1, -2, 3), chest=(4, -2, 2), neck=(1, 0, -1), head=(-4, -3, -3), lift=(-0.012, -0.008, 0.0),
                   foot_l=(0.074, 0.052, 0.018), foot_r=(-0.056, 0.052, -0.008), toe_l=(0, 16, 0), toe_r=(0, -8, 0),
                   hand_l=(0.176, 0.428, 0.036), finger_l=(0.08, -1, 0.24), palm_l=(-1.0, -0.1, -0.25), hand_r=(-0.180, 0.432, 0.030))
    clay = begin(p, look)
    coral, dark, chalk = rgb('#FF6B4A'), rgb('#D9492F'), rgb('#FBF1DC')
    loose = BODY.copy()
    loose[:, 1:3] *= np.array([1.03, 1.10, 1.12, 1.08, 1.05, 1.04, 1.02, 1.0, 1.0])[:, None]
    garment(clay, loose, [(0.352, 0.384, dark, 0), (0.384, 0.640, coral, 4), (0.640, 0.690, coral, 1)], 16, collar=None, seed=55, folds=1.25)
    patch(clay, loose, [46, 44, 26], [-46, -44, -26], [0.402, 0.450, 0.500], coral * 0.9, out=0.007, cols=6, hem=0.352)
    for s in (1, -1):
        sleeve(clay, s, coral, dark, end=0.99, r=0.0425, bump=1.3)
        arm(clay, look, s, 'open')
    # Hood: a thick roll round the neck that hangs down behind.
    t = np.linspace(-math.pi, math.pi, 12)
    behind = np.clip(-np.cos(t), 0, 1)
    ring = np.stack([np.sin(t) * (0.066 + 0.008 * behind), 0.680 - 0.012 * np.cos(t) + 0.010 * behind, np.cos(t) * 0.064 - 0.030 * behind], -1)
    tube_on(clay, ring, 0.026, 0.021, coral * 1.04, lambda q: (q - np.array([0, 0.60, 0])) * np.array([1, 0.5, 1]), lambda q: {'chest': 0.85, 'neck': 0.15}, 6, 14)
    clay.space = p.trunk
    hood = ball((0, 0.622, -0.098), (0.074, 0.070, 0.038), 10, 6)
    clay.grid(hood, paint(coral * 0.95, hood, 66), 'chest')
    for s in (1, -1):
        tube_on(clay, [(s * 0.022, 0.660, 0.082), (s * 0.026, 0.620, 0.098), (s * 0.024, 0.570, 0.106)], (0.0042, 0.0042, 0.0060), 0.0042, chalk, [0, 0, 1], 'chest', 4, 4)
    trousers(clay, rgb('#4C68A8'), rgb('#7F9AD0'), end=0.052, wide=0.98, top=0.37)
    shoes(clay, rgb('#1FA6A0'), chalk, cap=chalk, fat=1.0)
    combed(clay, look, [(0, 45), (26, 42), (52, 31), (74, 10), (94, -10), (118, -32), (150, -42), (180, -44)], (175, 82), locks=pick(8, 9), per=2, cols=5, lift=0.024, ridge=0.017)
    # Wet strands on the forehead, at the ears and in the neck.
    for i, (ya, pa, w) in enumerate((([-6, 8, 20, 27], [62, 48, 34, 20], 0.024), ([-8, -4, 2, 6], [62, 47, 34, 22], 0.022), ([-12, -22, -32, -36], [62, 48, 35, 21], 0.025),
                                     ([4, 26, 44, 50], [64, 50, 37, 22], 0.024), ([-20, -40, -56, -60], [60, 46, 32, 14], 0.022),
                                     ([56, 70, 78, 76], [40, 22, 2, -20], 0.023), ([-58, -72, -80, -78], [38, 20, 0, -22], 0.023),
                                     ([20, 12, 4, 10], [84, 74, 66, 56], 0.022))):
        lock(clay, look, ya, pa, w, lift=0.014, high=0.013, seed=20 + i)
    return clay, p, tails()


PEOPLE = {'lia': lia, 'bruno': bruno, 'rosa': rosa, 'marta': marta, 'nuno': nuno, 'teo': teo, 'you': you,
          'lia-school': lambda: lia(True), 'rosa-home': lambda: rosa(True), 'marta-home': lambda: marta(True), 'teo-stage': lambda: teo(True)}


def arms_out(rig):
    """A pose that lets light in under the arms."""
    return {'upperarm.L': turn(z=62), 'upperarm.R': turn(z=-62), 'upperleg.L': turn(z=9), 'upperleg.R': turn(z=-9)}


def worn(mesh):
    """Dust and shade in the corners belong to the paint."""
    low = np.clip(1 - mesh['ao'] * 1.35, 0, 1)[:, None]
    mesh['col'] = mesh['col'] * (1 - low * np.array([0.22, 0.34, 0.36]))
    return mesh


# Triangles of a person on a phone.
MOST = 4000


def slim(mesh, most=MOST):
    """Takes away the few triangles above `most` where nobody misses them: every bend and every face stays as it is."""
    pos, tri = mesh['pos'], mesh['tri']
    _, spot = np.unique(np.round(pos, 5), axis=0, return_inverse=True)
    spot = spot.ravel()
    place = np.zeros((spot.max() + 1, 3))
    place[spot] = pos
    held = np.zeros((len(pos), mesh['joints'].max() + 1))
    np.add.at(held, (np.arange(len(pos))[:, None], mesh['joints']), mesh['weights'])
    moved = np.concatenate([d for d, _ in mesh['morph'].values()], 1)
    said = np.column_stack([mesh['col'], mesh['ao'], mesh['kind'], mesh['glow'], mesh['nor'], held, moved])
    far = np.array([0.03] * 3 + [0.08, 0.05, 0.04] + [0.25] * 3 + [0.08] * held.shape[1] + [0.0008] * moved.shape[1])
    corners = {i: tuple(t) for i, t in enumerate(tri.tolist())}
    faces = {i: tuple(int(spot[c]) for c in t) for i, t in corners.items()}
    whole = {i for i, q in faces.items() if len(set(q)) == 3}
    faces, corners = {i: faces[i] for i in whole}, {i: corners[i] for i in whole}
    left = shrink(place, faces, corners, said, np.full(len(place), 0.0016), far, most)
    tri = np.array([left[i] for i in sorted(left)])
    used, new = np.unique(tri, return_inverse=True)
    out = {k: v[used] for k, v in mesh.items() if k not in ('tri', 'morph')}
    return dict(out, tri=new.reshape(-1, 3), morph={k: (a[used], b[used]) for k, (a, b) in mesh['morph'].items()})


def main():
    names = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    draft = '--draft' in names
    fine = '--fine' in names
    names = [n for n in names if not n.startswith('--')]
    detail(fine)
    out = os.environ.get('OUT') or os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../generated/models')
    os.makedirs(out, exist_ok=True)
    for name in names or PEOPLE:
        clay, person, loose = PEOPLE[name]()
        rig = Rig(person.bones(loose))
        films = clips(Actor(rig, person))
        poses = [rig.shape({}), rig.shape(arms_out(rig))]
        for frames in films.values():
            poses.append(rig.shape(*frames[len(frames) * 2 // 5]))
        wrists = [(np.array(at), 0.052 * person.hand) for bone, _, at in person.bones(loose) if bone.startswith('hand')]
        mesh = worn(clay.finish(rig.names, poses[1], () if draft else poses, joints=wrists))
        full = len(mesh['tri'])
        if not fine and full > MOST:
            mesh = slim(mesh)
            print('    %d triangles before' % full)
        path = os.path.normpath(os.path.join(out, name + ('-fine' if fine else '') + '.glb'))
        write_glb(path, name, mesh, rig, films, FPS)
        print('%s: %d triangles, %d points, %d bones, %d morphs, clips %s, %d kB' % (
            path, len(mesh['tri']), len(mesh['pos']), len(rig.names), len(mesh['morph']), ' '.join(films), os.path.getsize(path) // 1000))
        print('    walks %.2f m/s;' % (PACE * person.leg), ', '.join('%s %d' % k for k in clay.tally.items()))


main()
