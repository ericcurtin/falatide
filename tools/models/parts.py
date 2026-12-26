# SPDX-License-Identifier: Apache-2.0
"""The parts of a clay puppet: head and face, hair, clothes, arms and legs, things to carry."""

import math

import numpy as np

from puppet import *  # noqa: F403

HEAD = np.array([0, 0.945, 0.0])
MOUTH = (0, -27)
EYE = (21.8, 1.0)
ARM = unit(np.array([0.643, -0.766, 0.0]))
SHOULDER = np.array([0.094, 0.648, -0.004])
UPPER, LOWER = 0.122, 0.116


class Person:
    """Measures of one puppet. Every part is written down for the body of a child of 1.2 m and then bent to the
    measures of the person. `P` is the one being built."""

    # Heights that are bent: ground, ankle, knee, hip, waist, belly, chest, shoulder, neck, top of the neck.
    KNOTS = np.array([0, 0.052, 0.208, 0.365, 0.40, 0.48, 0.575, 0.655, 0.695, 0.755])
    WIDE = np.array([0, 0.20, 0.365, 0.44, 0.575, 0.655, 0.695, 0.755])

    def __init__(self, **k):
        self.heights = self.KNOTS
        self.wide, self.deep = np.ones(8), np.ones(8)
        self.head, self.scale = HEAD, 1.0
        self.shoulder, self.upper, self.lower = SHOULDER, UPPER, LOWER
        self.arm, self.hand, self.foot = 1.0, 1.0, 1.0
        self.toes, self.heel = 0.094, 0.0430
        # Face
        self.sides = 33
        self.brow_at = 4.4
        self.smile, self.skew = 5.2, 0.35
        self.skull, self.square, self.cheek, self.jaw, self.chin = (0.224, 0.222, 0.208), 2.3, 0.050, 0.055, 0.040
        self.eye, self.eye_size, self.lid = (22.2, 1.0), (11.4, 12.4), 0.90
        self.mouth, self.nose, self.nose_at = -27, (0.0205, 0.0170, 0.0185), -11
        self.brow, self.lashes, self.freckles, self.ear = 1.0, True, True, 1.0
        self.stand, self.carries = {}, True
        self.__dict__.update(k)

    def body(self, hip, shoulder, wide, deep):
        """Sets the heights from those of hip and shoulder; `wide` and `deep` belong to WIDE."""
        ankle, waist = 0.052 * self.foot, hip + 0.045
        self.heights = np.array([0, ankle, ankle + (hip - ankle) * 0.5, hip, waist, mix(waist, shoulder, 0.314), mix(waist, shoulder, 0.686),
                                 shoulder, shoulder + 0.05, self.head[1] - 0.19 * self.scale])
        self.wide, self.deep = np.array(wide, float), np.array(deep, float)
        self.shoulder = self.trunk(SHOULDER)
        return self

    @property
    def leg(self):
        return (self.heights[3] - self.heights[1]) / (0.365 - 0.052)

    @property
    def reach(self):
        return (self.upper + self.lower) / (UPPER + LOWER)

    # The bends

    def skullward(self, q):
        return self.head + (q - HEAD) * self.scale

    def trunk(self, q):
        q = np.asarray(q, float)
        y = q[..., 1]
        high = np.interp(y, self.KNOTS, self.heights) + np.minimum(y, 0)
        return np.stack([q[..., 0] * np.interp(y, self.WIDE, self.wide), high, q[..., 2] * np.interp(y, self.WIDE, self.deep)], -1)

    def limb(self, s):
        m = np.array([s, 1, 1.0])
        d = ARM * m

        def bend(q):
            q = np.asarray(q, float) - SHOULDER * m
            x = q @ d
            out = q - x[..., None] * d
            end = UPPER + LOWER
            long = np.where(x > end, self.upper + self.lower + (x - end) * self.hand,
                            np.where(x > UPPER, self.upper + (x - UPPER) * self.lower / LOWER, np.where(x > 0, x * self.upper / UPPER, x * self.arm)))
            thick = np.interp(x, [0, UPPER, end - 0.03, end + 0.008], [self.arm, self.arm, mix(self.arm, self.hand, 0.6), self.hand])
            return self.shoulder * m + d * long[..., None] + out * thick[..., None]
        return bend

    def ground(self, s):
        m = np.array([s, 1, 1.0])
        from_, to = np.array([0.055, 0, -0.010]) * m, self.trunk(np.array([0.055, 0.0, -0.010])) * m

        def bend(q):
            return to + (np.asarray(q, float) - from_) * self.foot
        return bend

    def carried(self, q):
        return self.limb(1)(GRIP) + (np.asarray(q, float) - GRIP) * self.hand

    def bones(self, tails):
        """`tails`: where the two loose bones on the head begin, for hair or cloth."""
        out = [('hips', None, self.trunk([0, 0.40, 0])), ('spine', 'hips', self.trunk([0, 0.48, 0])), ('chest', 'spine', self.trunk([0, 0.575, 0])),
               ('neck', 'chest', self.trunk([0, 0.695, -0.008])), ('head', 'neck', self.trunk([0, 0.755, -0.008]))]
        for s, n in ((1, '.L'), (-1, '.R')):
            m = np.array([s, 1, 1])
            arm = self.limb(s)
            out += [('shoulder' + n, 'chest', self.trunk(np.array([0.03, 0.655, -0.004]) * m)), ('upperarm' + n, 'shoulder' + n, arm(SHOULDER * m)),
                    ('lowerarm' + n, 'upperarm' + n, arm((SHOULDER + ARM * UPPER) * m)), ('hand' + n, 'lowerarm' + n, arm((SHOULDER + ARM * (UPPER + LOWER)) * m)),
                    ('upperleg' + n, 'hips', self.trunk(np.array([0.050, 0.365, 0]) * m)), ('lowerleg' + n, 'upperleg' + n, self.trunk(np.array([0.053, 0.208, 0.008]) * m)),
                    ('foot' + n, 'lowerleg' + n, self.ground(s)(np.array([0.055, 0.052, -0.010]) * m))]
        out += [('hair' + n, 'head', self.skullward(t)) for n, t in zip(('.L', '.R'), tails)]
        out += [('prop', 'hand.L', self.carried(GRIP)), ('item', 'hand.R', self.limb(-1)(PALM))]
        return out


GRIP = SHOULDER + ARM * (UPPER + LOWER + 0.050) + unit(np.array([-0.766, -0.643, 0])) * 0.019
PALM = (SHOULDER + ARM * (UPPER + LOWER + 0.046) + unit(np.array([-0.766, -0.643, 0])) * 0.020) * np.array([-1, 1, 1])
P = Person()
FINE = False


def detail(fine):
    """Chooses between the light puppets for phones and the fine ones for computers and close-ups."""
    global FINE
    FINE = fine


def pick(light, fine):
    return fine if FINE else light


def become(person):
    """Everything built from now on is this person."""
    global P, MOUTH, EYE, EYE_X, EYE_Y
    P = person
    REST.update(smile=P.smile, skew=P.skew)
    MOUTH, EYE = (0, P.mouth), P.eye
    EYE_X, EYE_Y = P.eye_size


# The head: everything on it is placed by angles, in degrees, and a height above the skull ---------------

def aim(yaw, pitch):
    y, p = np.radians(yaw), np.radians(pitch)
    return np.stack(np.broadcast_arrays(np.sin(y) * np.cos(p), np.sin(p), np.cos(y) * np.cos(p)), -1)


def near(center, a, b):
    """Directions at a to the left and b above a centre."""
    m = aim(*center)
    x = unit(np.cross([0, 1.0, 0], m))
    u = np.cross(m, x)
    a, b = np.radians(np.broadcast_arrays(np.asarray(a, float), np.asarray(b, float)))
    r = np.hypot(a, b)
    s = np.where(r < 1e-9, 1.0, np.sin(r) / np.maximum(r, 1e-9))
    return np.cos(r)[..., None] * m + (s * a)[..., None] * x + (s * b)[..., None] * u


def spot(d, center, size):
    return np.exp(-(np.degrees(np.arccos(np.clip(d @ aim(*center), -1, 1))) / size) ** 2)


def skull(d):
    r = sum(np.abs(d[..., i] / P.skull[i]) ** P.square for i in range(3)) ** (-1 / P.square)
    for s in (1, -1):
        r = r * (1 + P.cheek * spot(d, (s * 37, -22), 23) - 0.034 * spot(d, (s * EYE[0], EYE[1] + 3), 15)
                 - 0.012 * spot(d, (s * 62, 14), 20))
    r = r * (1 + P.chin * spot(d, (0, -50), 16) + 0.02 * spot(d, (0, 24), 20))
    # The jaw runs up to the ears, so the head is no ball.
    return r * (1 - P.jaw * ramp(-d[..., 1], 0.40, 0.85) * (1 - ramp(d[..., 2], -0.1, 0.55)))


def on_head(d, lift=0.0):
    return HEAD + d * (skull(d) + lift)[..., None]


# Mouth: rings from the lips over the whole head: half width, half height, height above the skull,
# how much they follow the lips, how much they follow the jaw.
RINGS = [
    (11.0, 0.15, -0.0060, 1.00, 1.0), (11.6, 1.25, -0.0016, 1.00, 1.0), (12.7, 2.20, 0.0048, 0.97, 1.0),
    (15.0, 4.70, 0.0012, 0.85, 1.0), (19.5, 9.50, 0.0, 0.55, 0.9), (26.0, 18.0, 0.0, 0.25, 0.6),
    (36.0, 29.0, 0.0, 0.08, 0.2), (49.0, 44.0, 0.0, 0.0, 0.0), (65.0, 62.0, 0.0, 0.0, 0.0),
    (84.0, 83.0, 0.0, 0.0, 0.0), (112., 112., 0.0, 0.0, 0.0), (180., 180., 0.0, 0.0, 0.0)]
REST = dict(w=1.06, up=0.0, down=0.0, smile=3.3, jaw=0.0, push=0.0, thin=0.0, cheek=0.25, skew=0.35)
MOUTHS = {
    'smile': dict(w=1.45, smile=7.6, cheek=1.2),
    'mouth-a': dict(w=0.96, up=1.6, down=8.5, jaw=5.0),
    'mouth-o': dict(w=0.56, up=2.8, down=5.0, jaw=3.0, push=0.012, smile=0.8, skew=0.0),
    'mouth-e': dict(w=1.16, up=1.7, down=3.0, jaw=1.6, smile=3.4),
    'mouth-m': dict(w=0.90, push=-0.004, thin=1.0, smile=2.2)}


def lips(k, turn, p):
    """Place in degrees around the mouth and height for ring k. `turn` in radians."""
    rx, ry, lift, f, j = RINGS[k]
    c, s = np.cos(turn), np.sin(turn)
    a = c * (rx + 10 * (p['w'] - 1) * f)
    b = s * (ry - p['thin'] * 1.1 * (k == 2)) + np.where(s > 0, p['up'], p['down']) * s * f
    b = b + p['smile'] * f * (c * c - 0.4) + p['skew'] * f * c - p['jaw'] * j * np.maximum(-s, 0) * (1 - f * 0.4)
    return a, b, lift + p['push'] * f - p['thin'] * 0.003 * (k in (2, 3))


def cheeks(d, p):
    """A smile lifts the cheeks."""
    return 0.009 * p['cheek'] * (spot(d, (31, -17), 13) + spot(d, (-31, -17), 13))


def head(clay, look):
    clay.space = P.skullward
    clay.part = 'head'
    n = pick(P.sides, 28)
    turn_ = np.arange(n) / n * 2 * math.pi

    def shape(p):
        rows = []
        for k in range(len(RINGS)):
            a, b, lift = lips(k, turn_, p)
            d = near(MOUTH, a, b)
            q = on_head(d, lift + cheeks(d, p))
            rows.append(q)
        q = np.array(rows)
        return q + unit(q - HEAD) * (noise(q, 14, 3) * 0.0016)[..., None]
    pos = shape(REST)
    d = unit(pos - HEAD)
    skin, blush = look['skin'], look['blush']
    col = np.tile(skin, (len(RINGS), n, 1))
    red = 0.62 * (spot(d, (34, -16), 14) + spot(d, (-34, -16), 14)) + 0.25 * spot(d, (0, -12), 12) + 0.25 * spot(d, (0, -52), 12)
    col = mix(col, blush, np.clip(red, 0, 1))
    col = mix(col, skin * 0.78, 0.5 * np.clip(-d[..., 1] * 1.6 - 0.7, 0, 1))
    col[0] = look['line']
    col[1] = look['line']
    col[2] = mix(look['lip'], skin, 0.25)
    col[3] = mix(look['lip'], col[3], 0.75)
    clay.grid(pos, paint(col, pos, 5), 'head', CLAY, {m: shape({**REST, **p}) for m, p in MOUTHS.items()})

    # Inside: a dark bag, teeth above, a tongue below. They stay behind the lips while the mouth is closed.
    m = 10
    t = np.arange(m) / m * 2 * math.pi

    def bag(p):
        rows = []
        for size, deep in ((1.17, -0.0085), (1.0, -0.024), (0.0, -0.040)):
            a, b, lift = lips(0, t, p)
            mid = (p['up'] - p['down'] - p['jaw'] * 0.3) / 2
            rows.append(on_head(near(MOUTH, a * size, mid + (b - mid) * size + (0.4 if size > 1 else 0) * np.sign(np.sin(t))), deep + p['push'] * (1.0 if size > 1 else 0.6)))
        return np.array(rows)
    dark = rgb('#5A1F20')
    clay.grid(bag(REST), [[dark * f] * m for f in (1.0, 0.6, 0.3)], 'head', CLAY,
              {k: bag({**REST, **p}) for k, p in MOUTHS.items()}, facing=aim(*MOUTH), ao=0.55)

    def lip(x, p):
        """Height of the closed lip line at x from -1 to 1."""
        return p['smile'] * (x * x - 0.4) + p['skew'] * x

    def teeth(p):
        u = np.linspace(-1, 1, 7)
        half = 11 + 10 * (p['w'] - 1)
        x = u * 0.70
        open_ = min(p['up'] + p['down'], 1)
        top = p['up'] * np.sqrt(1 - x ** 2) + lip(x, p) + 1.2 * open_
        low = top - 1.2 * open_ - np.clip((p['up'] + p['down']) * 0.42, 0.5, 3.4) * np.sqrt(1 - (0.72 * u) ** 2)
        deep = p['push'] * 0.7
        return np.array([on_head(near(MOUTH, x * half, b), z + deep - 0.005 * (1 - open_)) for b, z in ((top, -0.0085), (low, -0.0075), (low, -0.014))])
    clay.grid(teeth(REST), rgb('#FFF6E4'), 'head', GLAZE, {k: teeth({**REST, **p}) for k, p in MOUTHS.items()},
              round_u=False, facing=aim(*MOUTH), ao=0.8)

    def tongue(p):
        u, v = np.linspace(-1, 1, 6), np.linspace(0, 1, 3)
        half = 11 + 10 * (p['w'] - 1)
        x = u * 0.66
        gap = p['up'] + p['down']
        low = -(p['down'] + p['jaw'] * 0.6) * np.sqrt(1 - x ** 2) + lip(x, p) - 0.2
        return np.array([on_head(near(MOUTH, x * half, low + w * gap * 0.55 * np.sqrt(np.maximum(1 - u ** 2, 0))), -0.0125 - 0.016 * w ** 2 + p['push'] * 0.6) for w in v])
    clay.grid(tongue(REST), rgb('#E0626A'), 'head', GLAZE, {k: tongue({**REST, **p}) for k, p in MOUTHS.items()},
              round_u=False, facing=aim(*MOUTH), ao=0.75)


EYE_X, EYE_Y = 10.2, 12.6


def dome(a, b):
    """Height of the eye above the skull at a, b from its middle."""
    r = np.clip((a / EYE_X) ** 2 + (b / EYE_Y) ** 2, 0, 1.3)
    return 0.0005 + 0.0115 * (1 - r)


def eye(clay, look, s):
    clay.space = P.skullward
    clay.part = 'eyes'
    c = (s * EYE[0], EYE[1])
    n = 16
    t = np.arange(n) / n * 2 * math.pi
    rows, cols, flat = [], [], []
    white, rim = rgb('#FFFDF9'), look['skin'] * np.array([0.34, 0.20, 0.18])
    for r, col in ((1.10, rim), (1.0, rim), (1.0, white * 0.96), (0.66, white), (0.0, white)):
        a, b = np.cos(t) * EYE_X * r, np.sin(t) * EYE_Y * r
        rows.append(on_head(near(c, a, b), dome(a, b) if r <= 1 else np.full(n, -0.0015)))
        # The eye sinks a little under the closed lid, which then lies close to the face.
        flat.append(on_head(near(c, a, b), dome(a, b) * 0.4 if r <= 1 else np.full(n, -0.0015)))
        shade = np.where((np.sin(t) > 0.3) & (r > 0.9), 0.92, 1.0)[:, None] if r < 1 else 1.0
        cols.append(np.broadcast_to(col * shade, (n, 3)))
    clay.grid(np.array(rows), np.array(cols), 'head', CLAY, {'blink': np.array(flat)}, ao=1.0)

    def disc(size, n, off, lift, cols, rings=(1.0, 0.0), kind=CLAY):
        t = np.arange(n) / n * 2 * math.pi
        k = EYE_X / 11.4
        size, off = size * k, (off[0] * k, off[1] * k)

        def at(dx, dy, sink=0.0, high=1.0):
            dx, dy = dx * k, dy * k
            q = []
            for r in rings:
                a, b = off[0] + dx + np.cos(t) * size * r, off[1] + dy + np.sin(t) * size * 1.08 * r
                q.append(on_head(near(c, a, b), dome(a, b) * high + lift - sink))
            return np.array(q)
        x = -0.6 * s
        clay.grid(at(x, 0), cols(t), 'head', kind, {'look-left': at(x + 3.1, 0), 'look-right': at(x - 3.1, 0),
                  'look-up': at(x, 3.3), 'look-down': at(x, -3.6),
                  # Under the lid the bright spots lie flat.
                  'blink': at(x, 0, lift * 0.95, 0.4)}, facing=aim(*c), ao=1.0)
    light, deep = look['iris']
    # No gloss from the light here: from afar it would lie like a veil over the dark middle.
    disc(7.5, 14, (0, 0), 0.0016,
         lambda t: np.array([np.tile(deep * 0.45, (len(t), 1)), mix(deep, light, np.clip(0.30 - np.sin(t) * 0.8, 0, 1)),
                             np.tile(deep, (len(t), 1))]), (1.0, 0.86, 0.0))
    disc(5.3, 12, (0, 0), 0.0028, lambda t: np.tile(rgb('#120D14'), (2, len(t), 1)))
    disc(1.9, 9, (-2.7, 3.1), 0.0042, lambda t: np.tile([1.7, 1.7, 1.7], (2, len(t), 1)))

    # Upper lid with a dark lash line. Half way down it must still clear the eye.
    u = np.linspace(-1, 1, 7)
    side = np.sqrt(np.maximum(1 - u ** 2, 0))

    # A smile must not look sleepy: the lids hardly move.
    squint = 0.03

    def lid(shut):
        top = EYE_Y * 1.16 * side - 0.2
        low = EYE_Y * (P.lid - 0.10 * u * s) * side
        shutline = -EYE_Y * 0.86 * side + 0.8
        edge = mix(low, shutline, shut)
        a = u * EYE_X * 1.09
        q = []
        for j, (v, lift) in enumerate(((0, 0.0005), (0.40, 0.0070), (1.0, 0.0085), (1.0, 0.0085), (1.0, 0.0085))):
            b = mix(top, edge, min(v, 1.0))
            b = b - (3.0 * side ** 0.6 + 0.4 + 0.7 * u * s) * (j == 4)
            q.append(on_head(near(c, a, b), dome(a, np.clip(b, -EYE_Y, EYE_Y)) * (0.35 + 0.65 * side) * (1 - 0.6 * shut) + lift * (0.45 + 0.55 * side) * (1 - 0.10 * shut) + 0.0012 * shut * (j < 2)))
        return np.array(q)
    lash = look['lash']
    skin = look['skin']
    col = np.array([[skin * f] * 7 for f in (0.76, 0.95, 0.97)] + [[lash] * 7] * 2)
    clay.grid(lid(0), col, 'head', CLAY, {'blink': lid(1.0), 'smile': lid(squint)}, round_u=False, facing=aim(*c), ao=0.9)

    # Lashes at the outer corner.
    for at, long, high in ((0.62, 2.6, 2.6), (0.88, 3.4, 1.6)) if P.lashes else ():
        def flick(shut):
            v = at * s
            h = math.sqrt(1 - v * v)
            edge = mix(EYE_Y * (P.lid - 0.10 * v * s) * h, -EYE_Y * 0.86 * h + 0.8, shut)
            a = np.array([v * 0.86, v * 1.04, v * 1.0]) * EYE_X * 1.09 + np.array([0, 0, s * long])
            b = edge + np.array([0.7, -0.6, mix(high, -1.4, shut)])
            return on_head(near(c, a, b), np.array([0.0118, 0.0112, 0.0135]) * (1 - 0.28 * shut))
        clay.add(flick(0), [(0, 1, 2)], look['lash'], 'head', CLAY, {'blink': flick(1.0), 'smile': flick(squint)}, facing=aim(*c), ao=0.9)

    # Lower lid: comes up with a smile.
    def under(rise):
        q = []
        for v, lift in ((1.15, 0.0), (0.95 - 0.10 * rise, 0.0040)):
            a, b = u * EYE_X * 1.10, -EYE_Y * v * side
            q.append(on_head(near(c, a, b), dome(a, b) * (0.3 + 0.7 * side) + lift * (0.4 + 0.6 * side)))
        return np.array(q)
    clay.grid(under(0), np.array([[skin * f] * 7 for f in (1.0, 0.96)]), 'head', CLAY, {'smile': under(1.0)},
              round_u=False, facing=aim(*c), ao=0.9)

    # Brow. The left one is a little higher.
    def brow(rise, tilt):
        k = np.array([0, 0.10, 0.34, 0.58, 0.80, 1])
        a = s * mix(-7.8, 9.6, k)
        b = EYE_Y + P.brow_at + 3.2 * np.sin(math.pi * np.clip(k * 0.9 + 0.12, 0, 1)) + rise + tilt * (1 - k) + 0.7 + 0.9 * (s > 0)
        d = near(c, a, b)
        return on_head(d, 0.006), d
    p0, d0 = brow(0, 0)
    wide = np.array([0.0016, 0.0080, 0.0090, 0.0082, 0.0062, 0.0012]) * P.brow

    def tube(p, d):
        return sweep(p, wide, wide * 0.62, d, 4)
    clay.grid(tube(p0, d0), paint(look['brow'], tube(p0, d0), 9), 'head', CLAY,
              {'brows-up': tube(*brow(3.0, 1.2)), 'brows-down': tube(*brow(-2.0, -4.0)), 'smile': tube(*brow(0.8, 0))})


# Simple shapes -----------------------------------------------------------------------------------------

def paint(col, pos, seed, much=1.0):
    """Clay is never one flat colour: slow changes, a warmer and a cooler side, finer marks."""
    pos = np.asarray(pos, float)
    col = np.broadcast_to(np.asarray(col, float), pos.shape)
    slow, fine, tint = noise(pos, 11, seed), noise(pos, 47, seed + 1), noise(pos, 7, seed + 2)
    f = 1 + much * (0.075 * slow + 0.055 * fine)
    return np.clip(col * f[..., None] * (1 + much * 0.05 * tint[..., None] * np.array([1.0, 0.1, -0.9])), 0, 1.7)


def sweep(path, wide, thick, up, sides, start=0.0):
    """A strand along a path: rings of half width and half thickness, `up` away from what it lies on."""
    path = np.asarray(path, float)
    way = np.gradient(path, axis=0)
    up = np.broadcast_to(np.asarray(up, float), path.shape)
    out = []
    t = np.arange(sides) / sides * 2 * math.pi + start
    for i in range(len(path)):
        f = frame(way[i], up[i])
        out.append(path[i] + np.outer(np.cos(t) * wide[i], f[:, 0]) + np.outer(np.sin(t) * thick[i], f[:, 1]))
    return np.array(out)


def ball(center, size, cols=8, rows=6, spin=np.eye(3)):
    t = np.arange(cols) / cols * 2 * math.pi
    p = np.linspace(0, math.pi, rows)
    q = np.stack([np.outer(np.sin(p), np.cos(t)), np.outer(np.cos(p), np.ones(cols)), np.outer(np.sin(p), np.sin(t))], -1)
    return np.asarray(center) + (q * np.asarray(size)) @ np.asarray(spin).T


def ear(clay, look, s):
    """A shell with a rolled edge and a hollow."""
    clay.space = P.skullward
    c = aim(s * 88, -5)
    out = unit(c + np.array([0, 0.05, 0.42]))
    f = frame(out, [0, 1, -0.18])
    at = on_head(c, 0.0)
    n = 8
    t = np.arange(n) / n * 2 * math.pi + 0.3
    rows = []
    for size, high in ((0.62, -0.006), (0.98, 0.006), (1.0, 0.0165), (0.80, 0.0175), (0.62, 0.0085), (0.0, 0.0065)):
        a, b = np.cos(t) * 0.0235 * size, np.sin(t) * 0.0350 * size * (1 - 0.10 * np.sin(t))
        a = a * (1 + 0.22 * np.sin(t))
        rows.append(at + np.outer(a, f[:, 0]) * s + np.outer(b, f[:, 1]) + out * (high + 0.10 * s * a)[:, None])
    q = np.array(rows)
    skin = mix(look['skin'], look['blush'], 0.40)
    col = np.array([[skin * k] * n for k in (0.8, 0.95, 1.05, 1.02, 0.62, 0.50)])
    clay.grid(q, paint(col, q, 15), 'head')


def loft(rows, sides):
    """Upright rings: height, half width, half depth, middle in z, squareness."""
    t = np.arange(sides) / sides * 2 * math.pi
    out = []
    for y, rx, rz, z, sq in rows:
        c, s = np.sin(t), np.cos(t)
        k = (np.abs(c) ** sq + np.abs(s) ** sq) ** (-1 / sq)
        out.append(np.stack([rx * c * k, np.full(sides, y), z + rz * s * k], -1))
    return np.array(out)


def soft(d, k):
    """Many distances into one shape with soft joins."""
    out = d[0]
    for e in d[1:]:
        h = np.clip(0.5 + 0.5 * (e - out) / k, 0, 1)
        out = e * (1 - h) + out * h - k * h * (1 - h)
    return out


def sausage(p, line, r):
    """Distance to a bent rounded stick."""
    best = np.full(p.shape[:-1], 9.0)
    for a, b in zip(line[:-1], line[1:]):
        t = np.clip(((p - a) @ (b - a)) / np.dot(b - a, b - a), 0, 1)
        best = np.minimum(best, np.linalg.norm(p - a - t[..., None] * (b - a), axis=-1))
    return best - r


def wrap(center, way, shape, reach, steps=40):
    """From a middle line along `way` to the skin of a shape. Stays at `reach` if it never comes out."""
    prev = shape(center)
    out = np.full(way.shape[:-1], np.nan)
    for i in range(1, steps + 1):
        r = reach * i / steps
        d = shape(center + way * r)
        hit = (prev < 0) & (d >= 0) & np.isnan(out)
        out = np.where(hit, r - reach / steps * d / np.maximum(d - prev, 1e-9), out)
        prev = d
    return out


def features(clay, look):
    """Eyes, ears, nose, freckles and neck."""
    for s in (1, -1):
        eye(clay, look, s)
        clay.part = 'ears and nose'
        ear(clay, look, s)
        clay.space = P.skullward
        for y, pitch in ((27.5, -13), (33, -15.5), (38, -11.5)) if P.freckles else ():
            n = pick(4, 8)
            t = np.arange(n) / n * 2 * math.pi

            def dot(p):
                d = near((s * y, pitch), np.cos(t) * np.array([[1.0], [0.0]]), np.sin(t) * np.array([[1.0], [0.0]]))
                pushed = p['push'] * np.interp(math.hypot(y, pitch - P.mouth), [r[0] for r in RINGS], [r[3] for r in RINGS])
                return on_head(d, pick(0.0016, 0.0009) + cheeks(d, p) + pushed)
            clay.grid(dot(REST), look['skin'] * np.array([0.62, 0.45, 0.38]), 'head', CLAY, {m: dot({**REST, **MOUTHS[m]}) for m in MOUTHS},
                      facing=aim(s * y, pitch), ao=0.95)
    nose = ball(on_head(aim(0, P.nose_at), 0.001), P.nose, 9, 5)
    clay.grid(nose, paint(mix(look['skin'], look['blush'], 0.42), nose, 16), 'head')
    clay.space = P.trunk
    neck = loft([(0.665, 0.040, 0.038, -0.006, 2), (0.700, 0.038, 0.036, -0.006, 2), (0.735, 0.040, 0.038, -0.004, 2), (0.765, 0.044, 0.042, 0, 2)], 6)
    k = ramp(neck[..., 1], 0.69, 0.75)
    clay.grid(neck, look['skin'] * 0.92, {'chest': 0.4 * (1 - k), 'neck': 0.6 * (1 - k) + 0.3 * k, 'head': 0.7 * k})


# Hair --------------------------------------------------------------------------------------------------

def strand(clay, look, path, wide, thick, up, bone, seed, sides=6, col=None):
    q = sweep(path, wide, thick, up, sides)
    q = q + (noise(q, 40, seed) * 0.0015)[..., None] * unit(q - np.asarray(path)[:, None])
    base = look['hair'] if col is None else col
    f = 0.80 + 0.38 * (np.sin(np.arange(sides) / sides * 2 * math.pi) * 0.5 + 0.5)
    k = np.linspace(0, 1, len(q))
    shine = 1 + 0.42 * np.exp(-((k - 0.42) / 0.20) ** 2)
    c = base * f[None, :, None] * (shine * (0.86 + 0.18 * k))[:, None, None]
    clay.grid(q, paint(np.clip(c, 0, 1), q, seed), bone)


def bunches(clay, look):
    """Hair parted in the middle and combed to two bunches."""
    clay.space = P.skullward
    clay.part = 'hair'
    locks, per, cols = 6, 3, pick(6, 5)
    n = locks * per + 1
    for s in (1, -1):
        tie = aim(s * 106, 15)
        along = np.linspace(45, 212, n)
        rows = []
        lifts = []
        for i, e in enumerate(along):
            first = np.array([0.0, math.sin(math.radians(e)), math.cos(math.radians(e))])
            k = i / (n - 1)
            edge = mix(aim(s * 56, 29), aim(s * 142, -29), ease(k))
            bend = unit(mix(unit(first + tie), edge, abs(2 * k - 1) ** 1.6))
            t = np.linspace(0, 1, cols)[:, None]
            d = unit((1 - t) ** 2 * first + 2 * t * (1 - t) * bend + t ** 2 * tie)
            ridge = float(i % per > 0)
            lift = 0.016 + 0.014 * ridge * np.sin(math.pi * np.clip(t[:, 0] * 0.8 + 0.2, 0, 1))
            lift[0] = 0.009
            lift[-1] = 0.022
            rows.append(on_head(d, lift))
            lifts.append((0.66 + 0.45 * ridge) * (1 + 0.45 * ridge * np.exp(-((t[:, 0] - 0.45) / 0.22) ** 2)))
        # The edges turn in to the head.
        for at, to in ((0, 0), (-1, len(rows))):
            d = unit(rows[at] - HEAD)
            rows.insert(to, on_head(d, -0.004))
            lifts.insert(to, np.full(cols, 0.6))
        q = np.array(rows)
        q = q + unit(q - HEAD) * (noise(q, 22, 8) * 0.002)[..., None]
        clay.grid(q, paint(np.clip(look['hair'] * np.array(lifts)[..., None], 0, 1), q, 12), 'head', round_u=False, facing=None)

        # Fringe.
        for i, (y0, p0, y1, p1, y2, p2, w) in enumerate((
                (1, 50, 20, 45, 40, 26, 0.024), (0.5, 48, 12, 40, 26, 24, 0.024), (0, 47, 3, 37, 6, 25, 0.024))):
            if s < 0 and i == 2:
                continue
            t = np.linspace(0, 1, 5)
            yaw, pitch = curve([y0, y1, y2], t), curve([p0, p1, p2], t)
            d = aim(s * yaw, pitch)
            wide = w * np.array([0.55, 1.0, 1.05, 0.75, 0.06])
            strand(clay, look, on_head(d, 0.012 + 0.012 * np.sin(math.pi * t * 0.9 + 0.15)), wide, wide * 0.55, d, 'head', 20 + i + 5 * s, 5)

        # A lock in front of the ear.
        t = np.linspace(0, 1, 5)
        d = aim(s * curve([54, 68, 77, 72], t), curve([38, 21, 3, -11], t))
        wide = 0.021 * np.array([0.25, 1.05, 1.0, 0.70, 0.05])
        strand(clay, look, on_head(d, 0.004 + 0.009 * np.sin(math.pi * t) ** 0.7), wide, wide * 0.55, d, 'head', 36 + s, 5)

        # Bobble and bunch.
        root = on_head(tie, 0.022)
        bone = 'hair.L' if s > 0 else 'hair.R'
        out = unit(tie * np.array([1, 0, 1]) + np.array([0, 0.12, 0]))
        f = frame(out, [0, 1, 0])
        t = np.arange(6) / 6 * 2 * math.pi
        ring = [root + out * (0.008 + z) + r * (np.outer(np.cos(t), f[:, 0]) + np.outer(np.sin(t), f[:, 1]))
                for z, r in ((-0.010, 0.016), (0.0, 0.0285), (0.010, 0.016))]
        clay.grid(np.array(ring), paint(rgb('#FF6B4A'), ring, 31), bone)
        for i, a in enumerate((90, 200, 330)):
            side = f[:, 0] * math.cos(math.radians(a)) + f[:, 1] * math.sin(math.radians(a))
            down = np.array([0, -1.0, 0])
            long = (1.0, 0.92, 1.08)[i]
            pts = [root + out * 0.004 + side * 0.006, root + out * 0.046 + side * 0.021 + down * 0.006,
                   root + out * 0.078 + side * 0.026 + down * 0.056 * long,
                   root + out * 0.076 + side * 0.020 + down * 0.112 * long,
                   root + out * 0.060 + side * 0.010 + down * 0.150 * long, root + out * 0.074 + side * 0.012 + down * 0.182 * long]
            path = curve(pts, np.array([0, 0.18, 0.40, 0.63, 0.84, 1]))
            wide = np.array([0.012, 0.034, 0.040, 0.035, 0.021, 0.002])
            strand(clay, look, path, wide, wide * 0.8, side + out * 0.4, bone, 40 + i + 7 * s, 5)


# Body --------------------------------------------------------------------------------------------------

def torso_weight(p):
    y, x = p[..., 1], np.abs(p[..., 0])
    low, high = ramp(y, 0.43, 0.52), ramp(y, 0.52, 0.61)
    arm = 0.45 * ramp(x, 0.055, 0.105) * ramp(y, 0.58, 0.65)
    left = p[..., 0] > 0
    # What hangs below the hips goes with the legs.
    legs = (1 - ramp(y, 0.20, 0.37)) * 0.85
    share = ramp(p[..., 0], -0.05, 0.05)
    w = {'hips': (1 - low) * (1 - legs), 'upperleg.L': (1 - low) * legs * share, 'upperleg.R': (1 - low) * legs * (1 - share), 'spine': low * (1 - high), 'chest': low * high * (1 - arm)}
    w['shoulder.L'] = low * high * arm * left
    w['shoulder.R'] = low * high * arm * ~left
    return w


def shirt(clay, look):
    """A striped shirt. A stripe begins with its own row of points, so its edge is sharp."""
    clay.space = P.trunk
    clay.part = 'shirt'
    # height, half width, half depth, middle in z, squareness
    shape = np.array([
        (0.400, 0.131, 0.110, 0.004, 2.3), (0.430, 0.128, 0.108, 0.006, 2.3), (0.470, 0.119, 0.101, 0.008, 2.3),
        (0.520, 0.110, 0.092, 0.006, 2.3), (0.575, 0.105, 0.083, 0.002, 2.3), (0.620, 0.101, 0.075, -0.001, 2.4),
        (0.655, 0.087, 0.063, -0.004, 2.3), (0.680, 0.062, 0.050, -0.006, 2.1), (0.694, 0.050, 0.045, -0.006, 2.0)])
    n = pick(11, 12)
    rows, cols, lines = [], [], []
    band = np.linspace(0.405, 0.668, 8)

    def row(y, inside=0.0):
        r = [np.interp(y, shape[:, 0], shape[:, k]) for k in range(1, 5)]
        return (y, r[0] - inside, r[1] - inside, r[2], r[3])
    lines += [(row(0.412, 0.012), 0, 0.6), (row(0.405), 0, 0.9)]
    for i in range(len(band) - 1):
        c = i % 2
        lines += [(row(band[i] + 1e-6), c, 1.0), (row((band[i] + band[i + 1]) / 2), c, 1.0)] if i in () else [(row(band[i] + 1e-6), c, 1.0)]
        lines += [(row(band[i + 1]), c, 1.0)]
    lines += [(row(0.668 + 1e-6), 2, 1.0), (row(0.684), 2, 1.05), (row(0.697), 2, 1.1), (row(0.690, 0.010), 2, 0.5)]
    pos = loft([l[0] for l in lines], n)
    a = np.arctan2(pos[..., 0], pos[..., 2])
    y = pos[..., 1]
    # Folds: the hem waves, the cloth bunches above the waist and pulls from the arms.
    push = 0.0040 * np.sin(a * 3 + 0.6) * (1 - ramp(y, 0.40, 0.49)) + 0.0030 * np.sin(y * 150 + 2.2 * np.sin(a * 2 + 1)) * np.exp(-((y - 0.475) / 0.03) ** 2)
    push += 0.0030 * np.sin(y * 105 + np.abs(a) * 5.0) * np.exp(-((y - 0.60) / 0.035) ** 2) * np.abs(np.sin(a)) + 0.0018 * noise(pos, 24, 2)
    out = unit(pos * np.array([1, 0, 1]))
    pos = pos + out * push[..., None]
    pos[..., 1] += 0.0035 * np.sin(a * 2 + 1) * (1 - ramp(y, 0.405, 0.45))
    three = np.array([look['stripe'], look['shirt'], look['shirt']])
    col = np.array([np.tile(three[l[1]] * l[2], (n, 1)) for l in lines])
    clay.grid(pos, paint(np.clip(col, 0, 1), pos, 50), torso_weight(pos))

    for s, side in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        d = ARM * m
        start = SHOULDER * m
        f = frame(d, [0, 0, 1])
        t = np.arange(6) / 6 * 2 * math.pi
        clay.space = P.limb(s)
        steps = [(-0.030, 0.0, 1), (-0.006, 0.035, 1), (0.018, 0.0440, 1), (0.018 + 1e-6, 0.0455, 0), (0.046, 0.0465, 0),
                 (0.046 + 1e-6, 0.0465, 1), (0.066, 0.0495, 1), (0.067, 0.045, 1), (0.056, 0.036, 1)]
        q, c = [], []
        for x, r, k in steps:
            wav = r * (1 + 0.05 * np.sin(2 * t + x * 90) + 0.03 * np.sin(3 * t + 1 - x * 60))
            q.append(start + d * x + np.array([0, -0.010, 0]) * (x < -0.02) + np.outer(np.cos(t) * wav * 0.92, f[:, 0]) + np.outer(np.sin(t) * wav, f[:, 1]))
            c.append(np.tile(three[k], (6, 1)))
        q = np.array(q)
        x = (q - start) @ d
        w = ramp(x, -0.035, 0.022)
        clay.grid(q, paint(np.array(c), q, 53), {'upperarm' + side: w, 'shoulder' + side: (1 - w) * 0.6, 'chest': (1 - w) * 0.4})


def arm(clay, look, s, hand):
    clay.part, clay.off = 'arms', 0.008
    clay.space = P.limb(s)
    side = '.L' if s > 0 else '.R'
    m = np.array([s, 1, 1.0])
    d = ARM * m
    start = SHOULDER * m
    f = frame(d, [0, 0, 1])
    t = np.arange(7) / 7 * 2 * math.pi
    long = UPPER + LOWER
    steps = [(0.052, 0.0305), *pick((), ((0.092, 0.0300),)), (0.122, 0.0284), (0.176, 0.0275), (long - 0.004, 0.0208), (long + 0.008, 0.0205), (long + 0.017, 0.0165), (long + 0.022, 0.0)]
    q = np.array([start + d * x + np.outer(np.cos(t) * r, f[:, 0]) + np.outer(np.sin(t) * r * 1.02, f[:, 1]) for x, r in steps])
    x = np.array([[k[0]] * 7 for k in steps])
    low, end = ramp(x, UPPER - 0.024, UPPER + 0.024), ramp(x, long - 0.018, long + 0.008)
    skin = mix(look['skin'], look['blush'], 0.35 * np.exp(-((x - UPPER) / 0.02) ** 2) * (np.cos(t) * s > 0)[None])
    clay.grid(q, paint(skin, q, 60 + s), {'upperarm' + side: 1 - low, 'lowerarm' + side: low * (1 - end), 'hand' + side: low * end})

    # Hand: x to the thumb, y along the fingers, z out of the palm.
    wrist = start + d * long
    palm = unit(np.array([-s * 0.766, -0.643, 0]))
    base = np.stack([np.array([0, 0, 1.0]), d, palm], axis=1)
    if hand == 'open':
        fingers = [([(-0.0165, 0.034, 0.001), (-0.0198, 0.059, 0.003), (-0.0215, 0.076, 0.009)], 0.0098),
                   ([(-0.0005, 0.037, 0.0), (-0.0008, 0.064, 0.002), (-0.0010, 0.086, 0.008)], 0.0105),
                   ([(0.0158, 0.034, 0.001), (0.0188, 0.060, 0.002), (0.0205, 0.080, 0.007)], 0.0102),
                   ([(0.0110, 0.013, 0.004), (0.0275, 0.030, 0.009), (0.0370, 0.050, 0.011)], 0.0110)]
    else:
        fingers = [([(x, 0.038, 0.000), (x * 1.02, 0.064, 0.013), (x, 0.058, 0.030), (x * 0.95, 0.040, 0.033)], r)
                   for x, r in ((-0.0180, 0.0098), (0.0, 0.0106), (0.0180, 0.0102))]
        fingers.append(([(0.0170, 0.012, 0.010), (0.0240, 0.026, 0.024), (0.0140, 0.036, 0.038)], 0.0108))
    lines = [(np.array(p), r) for p, r in fingers]
    mid, half = np.array([0, 0.030, 0.002]), np.array([0.0275, 0.030, 0.0145])
    # No further back than the joint, or it would swing out of the arm when the hand bends.
    stem = np.array([[0, -0.001, 0], [0, 0.018, 0]])

    def shape(p):
        k = (p - mid) / half
        r = np.linalg.norm(k, axis=-1)
        d = [(r - 1) * r / np.maximum(np.linalg.norm(k / half, axis=-1), 1e-9), sausage(p, stem, 0.0185)]
        return soft(d + [sausage(p, l, r) for l, r in lines], 0.006)

    def put(q, seed, tip=None):
        c = np.tile(look['skin'], q.shape[:-1] + (1,))
        if tip is not None:
            c = mix(c, look['blush'], tip * 0.45)
        w = wrist + q @ base.T
        clay.grid(w, paint(c, w, seed), 'hand' + side)
    clay.smooth = 1
    q = ball((0, 0, 0), (1, 1, 1), *pick((6, 5), (14, 9)))
    c = np.array([0, 0.022, 0.001])
    r = wrap(np.broadcast_to(c, q.shape), unit(q * half), lambda p: soft([shape(p)], 1), 0.06)
    flat = 1 / np.linalg.norm(unit(q * half) / (half * 0.92), axis=-1)
    r = np.where(np.isnan(r), flat, np.minimum(r, np.linalg.norm(unit(q * half) * half * 1.35, axis=-1) + 0.004))
    q = c + unit(q * half) * r[..., None]
    # The end towards the arm is slim and stays inside it, however the hand bends.
    slim = 1 - 0.5 * ramp(-q[..., 1], -0.014, 0.0)
    q = np.stack([q[..., 0] * slim, np.maximum(q[..., 1], -0.001), q[..., 2] * slim], -1)
    put(q, 70)
    for i, (line, r) in enumerate(lines):
        n = pick(3 if len(line) == 3 else 4, 6 if len(line) == 3 else 8)
        path = curve(line, np.linspace(0, 1, n) ** 0.9)
        ring = sweep(path, np.ones(n), np.ones(n), [0, 0, -1.0], pick(5, 8))
        way = ring - path[:, None]
        hit = wrap(np.broadcast_to(path[:, None], way.shape), way, shape, 0.03)
        hit = np.where(np.isnan(hit), r, np.minimum(hit, r * 1.35))
        q = path[:, None] + way * hit[..., None]
        ahead = unit(path[-1] - path[-2])
        tip = pick(((0.62, 0.72), (0.98, 0.0)), ((0.40, 0.90), (0.72, 0.66), (0.93, 0.32), (1.0, 0.0)))
        q = np.concatenate([q] + [(path[-1] + ahead * r * a + way[-1] * r * b)[None] for a, b in tip])
        put(q, 72 + i, np.linspace(0, 1, len(q))[:, None] ** 2 * np.ones(pick(5, 8)))
    clay.smooth, clay.off = pick(1, 2), 0.0025


def legs(clay, look, bare=True):
    clay.part = 'legs'
    for s, side in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        t = np.arange(7) / 7 * 2 * math.pi
        clay.space = P.trunk
        # Shorts with a turned up hem.
        rows = [(0.430, 0.046, 0.056, 0.078, 0.004), *pick((), ((0.390, 0.054, 0.062, 0.088, 0.003),)), (0.350, 0.0570, 0.063, 0.087, 0.0),
                (0.268, 0.0600, 0.0655, 0.074, 0.002), (0.268 - 1e-6, 0.0600, 0.0700, 0.079, 0.002),
                (0.240, 0.0610, 0.0725, 0.081, 0.002), (0.236, 0.0610, 0.0670, 0.075, 0.002), (0.252, 0.0600, 0.0560, 0.064, 0.002)]
        q = np.array([np.stack([x + np.cos(t) * rx * (1 + 0.035 * np.sin(3 * t + y * 60)), np.full(7, y), z + np.sin(t) * rz * (1 + 0.03 * np.sin(4 * t + y * 90))], -1)
                      for y, x, rx, rz, z in rows]) * m
        q = q + (noise(q, 26, 4) * 0.002)[..., None] * np.array([1, 0, 1])
        hem = np.arange(len(rows)) >= len(rows) - 4
        w = ramp(-q[..., 1], -0.405, -0.315)
        clay.grid(q, paint(np.where(hem[:, None, None], look['hem'], look['shorts']) * np.ones(q.shape), q, 80 + s), {'hips': 1 - w, 'upperleg' + side: w})
        # Leg.
        clay.off = 0.008
        rows = [(0.262, 0.053, 0.0430, 0.0450, 0.0), *pick((), ((0.234, 0.053, 0.0415, 0.0430, 0.002),)), (0.205, 0.053, 0.0380, 0.0400, 0.007), (0.142, 0.0545, 0.0375, 0.0400, -0.006),
                (0.090, 0.055, 0.0294, 0.0298, -0.010), (0.066, 0.055, 0.0287, 0.0291, -0.0105)]
        t8 = np.arange(6) / 6 * 2 * math.pi
        q = np.array([np.stack([x + np.cos(t8) * rx, np.full(6, y), z + np.sin(t8) * rz], -1) for y, x, rx, rz, z in rows]) * m
        y = q[..., 1]
        low, end = ramp(-y, -0.235, -0.182), ramp(-y, -0.075, -0.045)
        knee = np.exp(-((y - 0.206) / 0.018) ** 2) * (np.sin(t8) > 0.2)
        clay.grid(q, paint(mix(look['skin'], look['blush'], 0.45 * knee), q, 84 + s), {'upperleg' + side: 1 - low, 'lowerleg' + side: low * (1 - end), 'foot' + side: low * end})
        if bare:
            foot(clay, look, m, side)


def foot(clay, look, m, side):
    clay.space = P.ground(m[0])
    toes = [((0.043, 0.0125, 0.080), 0.0140), ((0.0605, 0.0110, 0.0790), 0.0110), ((0.0745, 0.0100, 0.0720), 0.0100), ((0.0860, 0.0095, 0.0620), 0.0092)]
    heel = np.array([[0.055, 0.030, -0.022], [0.055, 0.056, -0.011], [0.055, 0.090, -0.010]])
    sole = np.array([[0.054, 0.020, -0.018], [0.060, 0.019, 0.048]])
    across = np.array([[0.048, 0.017, 0.056], [0.078, 0.014, 0.046]])

    def shape(p):
        d = soft([sausage(p, heel, 0.0285), sausage(p, sole, 0.0235), sausage(p, across, 0.0165)], 0.022)
        return np.maximum(d, 0.0012 - p[..., 1])
    clay.smooth = 1
    q = ball((0, 0, 0), (1, 1, 1), *pick((7, 5), (14, 10)), frame([0, 0.35, 1], [0, 1, 0])[:, [0, 2, 1]])
    c = np.array([0.057, 0.024, 0.008])
    r = wrap(np.broadcast_to(c, q.shape), unit(q), shape, 0.10, 60)
    q = (c + unit(q) * np.nan_to_num(r, nan=0.03)[..., None])
    clay.grid(q * m, paint(mix(look['skin'], look['blush'], 0.35 * ramp(q[..., 2], 0.03, 0.07)), q, 90), 'foot' + side)
    # The toes in one piece: a row of bumps, rolled from the top over the front to below.
    line, size = [], []
    for k, (p, r) in enumerate(toes):
        p = np.array(p)
        if k == 0:
            line.append(p + [-r * 1.0, 0, -0.012])
            size.append(r * 0.55)
        line.append(p)
        size.append(r)
        after = np.array(toes[k + 1][0]) if k < 3 else p + [r * 1.3, 0, -0.022]
        line.append((p + after) / 2 + [0, 0, -0.003])
        size.append(r * 0.55)
    line, size = np.array(line), np.array(size)
    if FINE:
        k = np.linspace(0, 1, 33)
        line, size = curve(line, k), curve(size, k)
    q = np.array([line + np.array([0, math.sin(e), math.cos(e) * 1.25]) * size[:, None] + np.array([0, 0, back]) for e, back in pick(((1.9, -0.014), (0.7, 0), (-0.9, 0)), ((2.3, -0.022), (1.9, -0.010), (1.3, -0.002), (0.7, 0), (0.1, 0), (-0.5, 0), (-1.1, -0.004)))])
    q[..., 1] = np.maximum(q[..., 1], 0.0008)
    clay.grid(q * m, paint(mix(look['skin'], look['blush'], 0.35), q, 91), 'foot' + side, round_u=False, facing=(0, 0.3, 1))
    clay.smooth, clay.off = pick(1, 2), 0.0025


# Things people wear and carry --------------------------------------------------------------------------

def diving_mask(clay):
    clay.space = P.skullward
    clay.part = 'mask'
    c = (0, 57)
    n = 16
    t = np.arange(n) / n * 2 * math.pi

    def outline(size, more=0.0):
        co, si = np.cos(t), np.sin(t)
        k = (np.abs(co) ** 3.6 + np.abs(si) ** 3.6) ** (-1 / 3.6)
        a, b = co * k * (30 * size + more), si * k * (12.5 * size + more)
        return a, b + 5.2 * np.exp(-(a / 7.5) ** 2) * (si < 0) * size
    a, b = outline(1.0)
    mid = on_head(near(c, a, b), 0.042)
    up = near(c, a, b)
    coral = rgb('#FF6B4A')
    ring = sweep(np.vstack([mid[-1:], mid, mid[:1]]), np.full(n + 2, 0.0115), np.full(n + 2, 0.0125), np.vstack([up[-1:], up, up[:1]]), 4)[1:-1]
    ring = np.vstack([ring, ring[:1]])
    clay.grid(ring, paint(coral, ring, 100), 'head', GLAZE)
    # Rubber skirt down to the hair, and the glass.
    a2, b2 = outline(0.97, 1.0)
    skirt = np.array([on_head(near(c, a, b), 0.036), on_head(near(c, a2, b2), 0.012)])
    clay.grid(skirt, rgb('#24384F'), 'head', CLAY)
    glass = []
    for f in (0.98, 0.0):
        x, y = outline(f)
        glass.append(on_head(near(c, x, y), 0.044 + 0.004 * (1 - f)))
    glass = np.array(glass)
    sky = mix(rgb('#5FBFC4'), rgb('#D9F4F0'), np.clip(0.35 + 0.9 * (glass[..., 0] * -2.2 + (glass[..., 1] - 1.1) * 3), 0, 1))
    clay.grid(glass, sky, 'head', GLASS, facing=aim(*c), ao=1.0)
    # Strap.
    yaw = np.linspace(47, 313, 10)
    pitch = 12 + 44 * (0.5 + 0.5 * np.cos(np.radians(yaw)))
    d = aim(yaw, pitch)
    p = on_head(d, 0.0355)
    strap = sweep(p, np.full(10, 0.0125), np.full(10, 0.0055), d, 4, math.pi / 4)
    clay.grid(strap, paint(coral * 0.82, strap, 103), 'head')


def bucket(clay):
    clay.space = P.carried
    clay.part = 'bucket'
    n = pick(7, 9)
    t = np.arange(n) / n * 2 * math.pi
    top = GRIP + np.array([0, -0.062, 0])
    sun, coral = rgb('#FFC247'), rgb('#FF6B4A')
    rows = [(-0.082, 0.0, sun * 0.8), (-0.082, 0.038, sun * 0.9), (-0.052, 0.0435, sun), (-0.052, 0.0438, coral), (-0.032, 0.0468, coral),
            (-0.032, 0.0466, sun), (-0.004, 0.0505, sun), (0.000, 0.0570, sun), (0.003, 0.0490, sun), (-0.074, 0.0370, sun * 0.7), (-0.074, 0.0, sun * 0.7)]
    q = np.array([top + np.stack([np.cos(t) * r, np.full(n, y), np.sin(t) * r], -1) for y, r, _ in rows])
    clay.grid(q, paint(np.array([np.tile(c, (n, 1)) for *_, c in rows]), q, 110), 'prop', GLAZE)
    a = np.linspace(0, math.pi, 5)
    p = top + np.stack([np.zeros(5), np.sin(a) * 0.062, np.cos(a) * 0.052], -1)
    clay.part = 'handle'
    h = sweep(p, np.full(5, 0.0042), np.full(5, 0.0042), [1, 0, 0], pick(3, 4))
    clay.grid(h, paint(rgb('#FBF4E6'), h, 112), 'prop', GLAZE)
