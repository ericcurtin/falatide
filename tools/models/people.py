# SPDX-License-Identifier: Apache-2.0
"""The people of Falatide as clay puppets.

    blender -b --factory-startup -P tools/models/people.py -- [--draft] [NAME ...]

writes generated/models/NAME.glb with one skin, face morph targets and clips. A draft keeps what is hidden.
"""

import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from puppet import *  # noqa: E402,F403

MORPHS = ['blink', 'smile', 'mouth-a', 'mouth-o', 'mouth-e', 'mouth-m', 'brows-up', 'brows-down',
          'look-left', 'look-right', 'look-up', 'look-down']
FPS = 30
HEAD = np.array([0, 0.945, 0.0])
MOUTH = (0, -27)
EYE = (21.8, 1.0)
ARM = unit(np.array([0.643, -0.766, 0.0]))
SHOULDER = np.array([0.094, 0.648, -0.004])
UPPER, LOWER = 0.122, 0.116

BONES = [
    ('hips', None, (0, 0.40, 0)), ('spine', 'hips', (0, 0.48, 0)), ('chest', 'spine', (0, 0.575, 0)),
    ('neck', 'chest', (0, 0.695, -0.008)), ('head', 'neck', (0, 0.755, -0.008))]
for _s, _n in ((1, '.L'), (-1, '.R')):
    _m = np.array([_s, 1, 1])
    BONES += [('shoulder' + _n, 'chest', np.array([0.03, 0.655, -0.004]) * _m),
              ('upperarm' + _n, 'shoulder' + _n, SHOULDER * _m),
              ('lowerarm' + _n, 'upperarm' + _n, (SHOULDER + ARM * UPPER) * _m),
              ('hand' + _n, 'lowerarm' + _n, (SHOULDER + ARM * (UPPER + LOWER)) * _m),
              ('upperleg' + _n, 'hips', np.array([0.050, 0.365, 0]) * _m),
              ('lowerleg' + _n, 'upperleg' + _n, np.array([0.053, 0.208, 0.008]) * _m),
              ('foot' + _n, 'lowerleg' + _n, np.array([0.055, 0.052, -0.010]) * _m)]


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
    r = (np.abs(d[..., 0] / 0.224) ** 2.3 + np.abs(d[..., 1] / 0.222) ** 2.3 + np.abs(d[..., 2] / 0.208) ** 2.3) ** (-1 / 2.3)
    for s in (1, -1):
        r = r * (1 + 0.050 * spot(d, (s * 37, -22), 23) - 0.034 * spot(d, (s * EYE[0], EYE[1] + 3), 15)
                 - 0.012 * spot(d, (s * 62, 14), 20))
    r = r * (1 + 0.040 * spot(d, (0, -50), 16) + 0.02 * spot(d, (0, 24), 20))
    # The jaw runs up to the ears, so the head is no ball.
    return r * (1 - 0.055 * ramp(-d[..., 1], 0.40, 0.85) * (1 - ramp(d[..., 2], -0.1, 0.55)))


def on_head(d, lift=0.0):
    return HEAD + d * (skull(d) + lift)[..., None]


# Mouth: rings from the lips over the whole head: half width, half height, height above the skull,
# how much they follow the lips, how much they follow the jaw.
RINGS = [
    (11.0, 0.15, -0.0060, 1.00, 1.0), (11.4, 0.75, -0.0012, 1.00, 1.0), (12.7, 2.20, 0.0048, 0.97, 1.0),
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


def head(clay, look):
    clay.part = 'head'
    n = 30
    turn_ = np.arange(n) / n * 2 * math.pi

    def shape(p):
        rows = []
        for k in range(len(RINGS)):
            a, b, lift = lips(k, turn_, p)
            d = near(MOUTH, a, b)
            up = 0.009 * p['cheek'] * (spot(d, (31, -17), 13) + spot(d, (-31, -17), 13))
            q = on_head(d, lift + up)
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
    col[1] = mix(look['line'], look['lip'], 0.25)
    col[2] = look['lip']
    col[3] = mix(look['lip'], col[3], 0.75)
    clay.grid(pos, paint(col, pos, 5), 'head', CLAY, {m: shape({**REST, **p}) for m, p in MOUTHS.items()})

    # Inside: a dark bag, teeth above, a tongue below. They stay behind the lips while the mouth is closed.
    m = 10
    t = np.arange(m) / m * 2 * math.pi

    def bag(p):
        rows = []
        for size, deep in ((1.10, -0.0085), (1.0, -0.024), (0.0, -0.040)):
            a, b, lift = lips(0, t, p)
            mid = (p['up'] - p['down'] - p['jaw'] * 0.3) / 2
            rows.append(on_head(near(MOUTH, a * size, mid + (b - mid) * size + (0.4 if size > 1 else 0) * np.sign(np.sin(t))), deep + p['push'] * 0.8))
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
        x = u * 0.80
        open_ = min(p['up'] + p['down'], 1)
        top = p['up'] * np.sqrt(1 - x ** 2) + lip(x, p) + 1.2 * open_
        low = top - 1.2 * open_ - np.clip((p['up'] + p['down']) * 0.42, 0.5, 3.4) * np.sqrt(1 - (0.72 * u) ** 2)
        deep = p['push'] * 0.7
        return np.array([on_head(near(MOUTH, x * half, b), z + deep) for b, z in ((top, -0.0085), (low, -0.0075), (low, -0.014))])
    clay.grid(teeth(REST), rgb('#FFF6E4'), 'head', GLAZE, {k: teeth({**REST, **p}) for k, p in MOUTHS.items()},
              round_u=False, facing=aim(*MOUTH), ao=0.8)

    def tongue(p):
        u, v = np.linspace(-1, 1, 7), np.linspace(0, 1, 3)
        half = 11 + 10 * (p['w'] - 1)
        x = u * 0.66
        gap = p['up'] + p['down']
        low = -(p['down'] + p['jaw'] * 0.6) * np.sqrt(1 - x ** 2) + lip(x, p) - 0.2
        return np.array([on_head(near(MOUTH, x * half, low + w * gap * 0.55 * np.sqrt(1 - 0.92 * u ** 2)), -0.011 - 0.016 * w ** 2 + p['push'] * 0.6) for w in v])
    clay.grid(tongue(REST), rgb('#E0626A'), 'head', GLAZE, {k: tongue({**REST, **p}) for k, p in MOUTHS.items()},
              round_u=False, facing=aim(*MOUTH), ao=0.75)


EYE_X, EYE_Y = 10.2, 12.6


def dome(a, b):
    """Height of the eye above the skull at a, b from its middle."""
    r = np.clip((a / EYE_X) ** 2 + (b / EYE_Y) ** 2, 0, 1.3)
    return 0.0005 + 0.0115 * (1 - r)


def eye(clay, look, s):
    clay.part = 'eyes'
    c = (s * EYE[0], EYE[1])
    n = 16
    t = np.arange(n) / n * 2 * math.pi
    rows, cols = [], []
    white, rim = rgb('#FFFBF0'), look['skin'] * np.array([0.52, 0.36, 0.33])
    for r, col in ((1.10, rim), (1.0, rim), (1.0, white * 0.90), (0.66, white), (0.0, white)):
        a, b = np.cos(t) * EYE_X * r, np.sin(t) * EYE_Y * r
        rows.append(on_head(near(c, a, b), dome(a, b) if r <= 1 else np.full(n, -0.0015)))
        shade = np.where((np.sin(t) > 0.3) & (r > 0.9), 0.86, 1.0)[:, None] if r < 1 else 1.0
        cols.append(np.broadcast_to(col * shade, (n, 3)))
    clay.grid(np.array(rows), np.array(cols), 'head', [[0.0] * n] * 2 + [[0.2] * n] * 3, ao=0.95)

    def disc(size, n, off, lift, cols, rings=(1.0, 0.0), kind=0.2):
        t = np.arange(n) / n * 2 * math.pi

        def at(dx, dy, sink=0.0):
            q = []
            for r in rings:
                a, b = off[0] + dx + np.cos(t) * size * r, off[1] + dy + np.sin(t) * size * 1.08 * r
                q.append(on_head(near(c, a, b), dome(a, b) + lift - sink))
            return np.array(q)
        x = -0.6 * s
        clay.grid(at(x, 0), cols(t), 'head', kind, {'look-left': at(x + 3.1, 0), 'look-right': at(x - 3.1, 0),
                  'look-up': at(x, 3.3), 'look-down': at(x, -3.6),
                  # Under the lid the bright spots lie flat.
                  'blink': at(x, 0, lift * 0.8)}, facing=aim(*c), ao=1.0)
    light, deep = look['iris']
    disc(7.3, 14, (0, 0), 0.0016,
         lambda t: np.array([np.tile(deep * 0.55, (len(t), 1)), mix(deep, light, np.clip(0.45 - np.sin(t) * 0.7, 0, 1)),
                             np.tile(deep, (len(t), 1))]), (1.0, 0.84, 0.0))
    disc(4.5, 12, (0, 0), 0.0028, lambda t: np.tile(rgb('#1A1420'), (2, len(t), 1)))
    disc(2.3, 9, (-2.5, 2.9), 0.0042, lambda t: np.tile([1.6, 1.6, 1.6], (2, len(t), 1)))
    disc(1.05, 6, (2.5, -2.9), 0.0042, lambda t: np.tile([0.9, 0.95, 1.0], (2, len(t), 1)))

    # Upper lid with a dark lash line. Half way down it must still clear the eye.
    u = np.linspace(-1, 1, 7)
    side = np.sqrt(np.maximum(1 - u ** 2, 0))

    def lid(shut, squint=0.0):
        top = EYE_Y * 1.16 * side - 0.2
        low = EYE_Y * (0.72 - 0.10 * u * s) * side
        shutline = -EYE_Y * 0.86 * side + 0.8
        edge = mix(low, shutline, shut)
        a = u * EYE_X * 1.09
        q = []
        for j, (v, lift) in enumerate( ((0, 0.0005), (0.40, 0.0070), (1.0, 0.0085), (1.0, 0.0085), (1.0, 0.0085))):
            b = mix(top, edge, min(v, 1.0))
            b = b - (0.9 * side + 0.35) * (j == 4)
            q.append(on_head(near(c, a, b), dome(a, np.clip(b, -EYE_Y, EYE_Y)) * (0.35 + 0.65 * side) + lift * (0.45 + 0.55 * side)))
        return np.array(q)
    lash = look['lash']
    skin = look['skin']
    col = np.array([[skin * f] * 7 for f in (0.76, 0.95, 0.97)] + [[lash] * 7] * 2)
    clay.grid(lid(0), col, 'head', CLAY, {'blink': lid(1.0), 'smile': lid(0.16)}, round_u=False, facing=aim(*c), ao=0.9)

    # Lashes at the outer corner.
    for at, long, high in ((0.62, 2.6, 2.6), (0.88, 3.4, 1.6)):
        def flick(shut):
            v = at * s
            h = math.sqrt(1 - v * v)
            edge = mix(EYE_Y * (0.72 - 0.10 * v * s) * h, -EYE_Y * 0.86 * h + 0.8, shut)
            a = np.array([v * 0.86, v * 1.04, v * 1.0]) * EYE_X * 1.09 + np.array([0, 0, s * long])
            b = edge + np.array([0.7, -0.6, mix(high, -1.4, shut)])
            return on_head(near(c, a, b), np.array([0.0118, 0.0112, 0.0135]))
        clay.add(flick(0), [(0, 1, 2)], look['lash'], 'head', CLAY, {'blink': flick(1.0), 'smile': flick(0.16)}, facing=aim(*c), ao=0.9)

    # Lower lid: comes up with a smile.
    def under(rise):
        q = []
        for v, lift in ((1.15, 0.0), (0.93 - 0.30 * rise, 0.0040)):
            a, b = u * EYE_X * 1.10, -EYE_Y * v * side
            q.append(on_head(near(c, a, b), dome(a, b) * (0.3 + 0.7 * side) + lift * (0.4 + 0.6 * side)))
        return np.array(q)
    clay.grid(under(0), np.array([[skin * f] * 7 for f in (1.0, 0.96)]), 'head', CLAY, {'smile': under(1.0)},
              round_u=False, facing=aim(*c), ao=0.9)

    # Brow. The left one is a little higher: she wants to know.
    def brow(rise, tilt):
        k = np.linspace(0, 1, 6)
        a = s * mix(-7.5, 9.5, k)
        b = 17.6 + 3.2 * np.sin(math.pi * np.clip(k * 0.9 + 0.12, 0, 1)) + rise + tilt * (1 - k) + 0.7 + 0.9 * (s > 0)
        d = near(c, a, b)
        return on_head(d, 0.006), d
    p0, d0 = brow(0, 0)
    wide = np.array([0.006, 0.0085, 0.0088, 0.0078, 0.006, 0.0015])

    def tube(p, d):
        return sweep(p, wide, wide * 0.62, d, 4)
    clay.grid(tube(p0, d0), paint(look['brow'], tube(p0, d0), 9), 'head', CLAY,
              {'brows-up': tube(*brow(4.6, 0.8)), 'brows-down': tube(*brow(-2.0, -4.0)), 'smile': tube(*brow(0.8, 0))})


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
    clay.part = 'hair'
    locks, per, cols = 6, 3, 5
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
    w = {'hips': 1 - low, 'spine': low * (1 - high), 'chest': low * high * (1 - arm)}
    w['shoulder.L'] = low * high * arm * left
    w['shoulder.R'] = low * high * arm * ~left
    return w


def shirt(clay, look):
    """A striped shirt. A stripe begins with its own row of points, so its edge is sharp."""
    clay.part = 'shirt'
    # height, half width, half depth, middle in z, squareness
    shape = np.array([
        (0.400, 0.131, 0.110, 0.004, 2.3), (0.430, 0.128, 0.108, 0.006, 2.3), (0.470, 0.119, 0.101, 0.008, 2.3),
        (0.520, 0.110, 0.092, 0.006, 2.3), (0.575, 0.105, 0.083, 0.002, 2.3), (0.620, 0.101, 0.075, -0.001, 2.4),
        (0.655, 0.087, 0.063, -0.004, 2.3), (0.680, 0.062, 0.050, -0.006, 2.1), (0.694, 0.050, 0.045, -0.006, 2.0)])
    n = 12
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
        steps = [(-0.026, 0.021, 1), (0.018, 0.0440, 1), (0.018 + 1e-6, 0.0455, 0), (0.046, 0.0465, 0),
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
    clay.part = 'arms'
    side = '.L' if s > 0 else '.R'
    m = np.array([s, 1, 1.0])
    d = ARM * m
    start = SHOULDER * m
    f = frame(d, [0, 0, 1])
    t = np.arange(7) / 7 * 2 * math.pi
    long = UPPER + LOWER
    steps = [(0.052, 0.0305), (0.092, 0.0300), (0.122, 0.0284), (0.176, 0.0275), (long - 0.004, 0.0205), (long + 0.012, 0.0195)]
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
        fingers = [([(-0.0175, 0.045, 0.001), (-0.0200, 0.062, 0.003), (-0.0215, 0.076, 0.009)], 0.0098),
                   ([(-0.0005, 0.050, 0.0), (-0.0008, 0.068, 0.002), (-0.0010, 0.086, 0.008)], 0.0105),
                   ([(0.0168, 0.046, 0.001), (0.0190, 0.064, 0.002), (0.0205, 0.080, 0.007)], 0.0102),
                   ([(0.0150, 0.018, 0.006), (0.0290, 0.032, 0.010), (0.0370, 0.050, 0.011)], 0.0110)]
    else:
        fingers = [([(x, 0.046, 0.002), (x * 1.02, 0.064, 0.013), (x, 0.058, 0.030), (x * 0.95, 0.040, 0.033)], r)
                   for x, r in ((-0.0180, 0.0098), (0.0, 0.0106), (0.0180, 0.0102))]
        fingers.append(([(0.0170, 0.012, 0.010), (0.0240, 0.026, 0.024), (0.0140, 0.036, 0.038)], 0.0108))
    lines = [(np.array(p), r) for p, r in fingers]
    mid, half = np.array([0, 0.030, 0.002]), np.array([0.0275, 0.030, 0.0145])
    stem = np.array([[0, -0.012, 0], [0, 0.018, 0]])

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
    q = ball((0, 0, 0), (1, 1, 1), 6, 5)
    c = np.array([0, 0.022, 0.001])
    r = wrap(np.broadcast_to(c, q.shape), unit(q * half), lambda p: soft([shape(p)], 1), 0.06)
    flat = 1 / np.linalg.norm(unit(q * half) / (half * 0.92), axis=-1)
    r = np.where(np.isnan(r), flat, np.minimum(r, np.linalg.norm(unit(q * half) * half * 1.35, axis=-1) + 0.004))
    put(c + unit(q * half) * r[..., None], 70)
    for i, (line, r) in enumerate(lines):
        n = 3 if len(line) == 3 else 4
        path = curve(line, np.linspace(0, 1, n) ** 0.9)
        ring = sweep(path, np.ones(n), np.ones(n), [0, 0, -1.0], 5)
        way = ring - path[:, None]
        hit = wrap(np.broadcast_to(path[:, None], way.shape), way, shape, 0.03)
        hit = np.where(np.isnan(hit), r, np.minimum(hit, r * 1.35))
        q = path[:, None] + way * hit[..., None]
        ahead = unit(path[-1] - path[-2])
        q = np.concatenate([q, (path[-1] + ahead * r * 0.62 + way[-1] * r * 0.72)[None], (path[-1] + ahead * r * 0.98 + way[-1] * 0)[None]])
        put(q, 72 + i, np.linspace(0, 1, len(q))[:, None] ** 2 * np.ones(5))


def legs(clay, look):
    clay.part = 'legs'
    for s, side in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        t = np.arange(7) / 7 * 2 * math.pi
        # Shorts with a turned up hem.
        rows = [(0.430, 0.046, 0.056, 0.078, 0.004), (0.390, 0.054, 0.062, 0.088, 0.003), (0.350, 0.0570, 0.063, 0.087, 0.0),
                (0.268, 0.0600, 0.0655, 0.074, 0.002), (0.268 - 1e-6, 0.0600, 0.0700, 0.079, 0.002),
                (0.240, 0.0610, 0.0725, 0.081, 0.002), (0.236, 0.0610, 0.0670, 0.075, 0.002), (0.252, 0.0600, 0.0560, 0.064, 0.002)]
        q = np.array([np.stack([x + np.cos(t) * rx * (1 + 0.035 * np.sin(3 * t + y * 60)), np.full(7, y), z + np.sin(t) * rz * (1 + 0.03 * np.sin(4 * t + y * 90))], -1)
                      for y, x, rx, rz, z in rows]) * m
        q = q + (noise(q, 26, 4) * 0.002)[..., None] * np.array([1, 0, 1])
        hem = np.arange(len(rows)) >= 5
        w = ramp(-q[..., 1], -0.405, -0.315)
        clay.grid(q, paint(np.where(hem[:, None, None], look['hem'], look['shorts']) * np.ones(q.shape), q, 80 + s), {'hips': 1 - w, 'upperleg' + side: w})
        # Leg.
        rows = [(0.262, 0.053, 0.0430, 0.0450, 0.0), (0.234, 0.053, 0.0415, 0.0430, 0.002), (0.205, 0.053, 0.0380, 0.0400, 0.007), (0.142, 0.0545, 0.0375, 0.0400, -0.006),
                (0.078, 0.055, 0.0280, 0.0290, -0.010), (0.045, 0.055, 0.0280, 0.0310, -0.010)]
        t8 = np.arange(6) / 6 * 2 * math.pi
        q = np.array([np.stack([x + np.cos(t8) * rx, np.full(6, y), z + np.sin(t8) * rz], -1) for y, x, rx, rz, z in rows]) * m
        y = q[..., 1]
        low, end = ramp(-y, -0.235, -0.182), ramp(-y, -0.075, -0.045)
        knee = np.exp(-((y - 0.206) / 0.018) ** 2) * (np.sin(t8) > 0.2)
        clay.grid(q, paint(mix(look['skin'], look['blush'], 0.45 * knee), q, 84 + s), {'upperleg' + side: 1 - low, 'lowerleg' + side: low * (1 - end), 'foot' + side: low * end})
        foot(clay, look, m, side)


def foot(clay, look, m, side):
    toes = [((0.043, 0.0125, 0.080), 0.0140), ((0.0605, 0.0110, 0.0790), 0.0110), ((0.0745, 0.0100, 0.0720), 0.0100), ((0.0860, 0.0095, 0.0620), 0.0092)]
    heel = np.array([[0.055, 0.030, -0.022], [0.055, 0.060, -0.012]])
    sole = np.array([[0.054, 0.020, -0.018], [0.060, 0.019, 0.048]])
    across = np.array([[0.048, 0.017, 0.056], [0.078, 0.014, 0.046]])

    def shape(p):
        d = soft([sausage(p, heel, 0.0285), sausage(p, sole, 0.0235), sausage(p, across, 0.0165)], 0.022)
        return np.maximum(d, 0.0012 - p[..., 1])
    q = ball((0, 0, 0), (1, 1, 1), 8, 5, frame([0, 0.35, 1], [0, 1, 0])[:, [0, 2, 1]])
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
        after = np.array(toes[k + 1][0]) if k < 3 else p + [r * 1.9, 0, -0.022]
        line.append((p + after) / 2 + [0, 0, -0.003])
        size.append(r * 0.55)
    line, size = np.array(line), np.array(size)
    q = np.array([line + np.array([0, math.sin(e), math.cos(e) * 1.25]) * size[:, None] + np.array([0, 0, back]) for e, back in ((1.9, -0.014), (0.7, 0), (-0.9, 0))])
    q[..., 1] = np.maximum(q[..., 1], 0.0008)
    clay.grid(q * m, paint(mix(look['skin'], look['blush'], 0.5), q, 91), 'foot' + side, round_u=False, facing=(0, 0.3, 1))


# Things people wear and carry --------------------------------------------------------------------------

def diving_mask(clay):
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


def bucket(clay, grip):
    clay.part = 'bucket'
    n = 8
    t = np.arange(n) / n * 2 * math.pi
    top = grip + np.array([0, -0.062, 0])
    sun, coral = rgb('#FFC247'), rgb('#FF6B4A')
    rows = [(-0.082, 0.0, sun * 0.8), (-0.082, 0.038, sun * 0.9), (-0.052, 0.0435, sun), (-0.052, 0.0438, coral), (-0.032, 0.0468, coral),
            (-0.032, 0.0466, sun), (-0.004, 0.0505, sun), (0.000, 0.0570, sun), (0.003, 0.0490, sun), (-0.074, 0.0370, sun * 0.7), (-0.074, 0.0, sun * 0.7)]
    q = np.array([top + np.stack([np.cos(t) * r, np.full(n, y), np.sin(t) * r], -1) for y, r, _ in rows])
    clay.grid(q, paint(np.array([np.tile(c, (n, 1)) for *_, c in rows]), q, 110), 'prop', GLAZE)
    a = np.linspace(0, math.pi, 5)
    p = top + np.stack([np.zeros(5), np.sin(a) * 0.062, np.cos(a) * 0.052], -1)
    h = sweep(p, np.full(5, 0.0042), np.full(5, 0.0042), [1, 0, 0], 3)
    clay.grid(h, paint(rgb('#FBF4E6'), h, 112), 'prop', GLAZE)


# Clips -------------------------------------------------------------------------------------------------

class Actor:
    """Turns a few numbers for each moment into a pose: hands and feet are led, the rest follows."""

    def __init__(self, rig, prop=True):
        self.rig, self.prop = rig, prop
        self.rest_hand = {}
        for s, side in ((1, '.L'), (-1, '.R')):
            d = ARM * np.array([s, 1, 1])
            self.rest_hand[side] = np.stack([unit(np.cross(d, unit([-s * 0.766, -0.643, 0]))), d, unit([-s * 0.766, -0.643, 0])], axis=1)

    def stand(self):
        """The quiet pose every clip starts from and comes back to."""
        return dict(
            lift=np.array([0.012, -0.007, 0.0]), hips=np.array([3.0, -4, 2.5]), spine=np.array([-4.0, 2, -3.0]), chest=np.array([1.0, 2, -1.5]),
            neck=np.array([1.0, 0, 1.0]), head=np.array([-2.0, 1, 4.0]),
            shrug_l=0.0, shrug_r=0.0,
            hand_l=np.array([0.184, 0.434, 0.030]), hand_r=np.array([-0.166, 0.428, 0.040]),
            pole_l=np.array([0.5, 0, -1.0]), pole_r=np.array([-0.5, 0, -1.0]),
            finger_l=np.array([0.12, -1, 0.14]), palm_l=np.array([-1.0, -0.12, 0.0]),
            finger_r=np.array([-0.10, -1, 0.22]), palm_r=np.array([1.0, -0.1, -0.25]),
            foot_l=np.array([0.060, 0.052, -0.010]), foot_r=np.array([-0.066, 0.052, 0.016]),
            toe_l=np.array([0, 14.0, 0]), toe_r=np.array([0, 4.0, 0]),
            hair=np.zeros(3), swing=np.zeros(3))

    def pose(self, v):
        rig, p = self.rig, {}
        for n in ('hips', 'spine', 'chest', 'neck', 'head'):
            p[n] = turn(*v[n])
        p['shoulder.L'], p['shoulder.R'] = turn(z=v['shrug_l']), turn(z=-v['shrug_r'])
        place, spin = rig.world(p, v['lift'])
        i = rig.names.index('chest')
        c = qmat(spin[i])
        for side, k in (('.L', '_l'), ('.R', '_r')):
            goal = place[i] + c @ (v['hand' + k] - rig.rest[i])
            f, n = c @ unit(v['finger' + k]), c @ unit(v['palm' + k])
            n = unit(n - f * np.dot(n, f))
            want = np.stack([unit(np.cross(f, n)), f, n], axis=1)
            rig.limb(p, v['lift'], 'upperarm' + side, 'lowerarm' + side, 'hand' + side, goal, c @ unit(v['pole' + k]),
                     matq(want @ self.rest_hand[side].T), 0.55)
            t = turn(*v['toe' + k])
            rig.limb(p, v['lift'], 'upperleg' + side, 'lowerleg' + side, 'foot' + side, v['foot' + k], qmat(quat([0, 1, 0], v['toe' + k][1] * 0.8)) @ np.array([0, 0, 1.0]), t)
        return p

    def film(self, seconds, script, loop):
        """Plays `script(t)` through springs for hair and prop."""
        n = int(round(seconds * FPS))
        hair, drop, frames = Spring(110, 9), Spring(75, 5), []
        last, known = None, {}
        for i in range(-2 * n if loop else -FPS, n + 1):
            t = (i % n if loop else max(i, 0)) / FPS
            key = i % n if loop else max(i, 0)
            if key not in known:
                v = script(t)
                p = self.pose(v)
                known[key] = v, p, self.rig.world(p, v['lift'])
            v, p, (place, spin) = known[key]
            h, g = self.rig.names.index('head'), self.rig.names.index('hand.L')
            here = np.array([place[h], place[g]])
            move = np.zeros((2, 3)) if last is None else (here - last) * FPS
            last = here
            # Moving things lag behind; what hangs stays upright.
            lag = hair.step(np.concatenate([move[0], spin[h][:3] * 2]), 1 / FPS)
            swing = drop.step(move[1], 1 / FPS)
            if i >= 0:
                p = dict(p)
                head_turn = spin[h]
                loose = qmul(turn(x=np.clip(lag[2] * 55, -30, 30), z=np.clip(-lag[0] * 55, -30, 30)), turn())
                up = np.clip(lag[1] * 45, -38, 38)
                for side, s in (('.L', 1), ('.R', -1)):
                    back = slerp(np.array([0, 0, 0, 1.0]), qinv(head_turn), 0.45)
                    p['hair' + side] = qmul(qmul(back, loose), turn(z=-s * up))
                if self.prop:
                    hang = turn(x=np.clip(swing[2] * 50, -40, 40), z=np.clip(-swing[0] * 50, -40, 40))
                    p['prop'] = qmul(qinv(spin[g]), hang)
                frames.append((p, v['lift'].copy()))
        if loop:
            frames[-1] = frames[0]
        return frames


def wave_of(t, seconds, times=1, shift=0.0):
    return math.sin(2 * math.pi * (t / seconds * times + shift))


def alive(v, t, seconds, much=1.0):
    """Breath and small shifts of weight, whole times within `seconds`."""
    breaths = round(seconds / 3)
    b = wave_of(t, seconds, breaths)
    late = wave_of(t, seconds, breaths, -0.10)
    sway = wave_of(t, seconds, 1) * much
    v['lift'] = v['lift'] + np.array([0.011 * sway, 0.0022 * b - 0.002 * abs(sway), 0.0])
    v['hips'] = v['hips'] + np.array([0, 1.5 * sway, 1.6 * sway])
    v['spine'] = v['spine'] + np.array([-1.0 * b, 0, -1.8 * sway])
    v['chest'] = v['chest'] + np.array([-1.3 * b, -1.0 * sway, -1.4 * sway])
    v['head'] = v['head'] + np.array([1.6 * late, 0, 1.2 * wave_of(t, seconds, 1, -0.12) * much])
    v['shrug_l'] += 2.2 * late
    v['shrug_r'] += 2.2 * late
    for k in ('hand_l', 'hand_r'):
        v[k] = v[k] + np.array([0, 0.004 * late, 0.003 * wave_of(t, seconds, 1, -0.2)])
    return v


def idle(a):
    def script(t):
        v = alive(a.stand(), t, 6)
        v['head'] = v['head'] + keys([(0, (0, 0, 0)), (1.2, (1, 3, 2)), (2.2, (-2, -9, -4)), (3.6, (-1, -8, -5)), (4.5, (2, 5, 3)), (5.4, (0, 2, 1))], t, 6)
        v['neck'] = v['neck'] + v['head'] * 0.3
        v['head'] = v['head'] * 0.8
        r = keys([(0, 0), (2.6, 0), (3.3, 1), (3.7, 0.55), (4.1, 1), (4.9, 0)], t, 6)
        v['hand_r'] = v['hand_r'] + np.array([0.012, 0.012, 0.024]) * r
        return v
    return a.film(6, script, True)


def talk(a):
    def script(t):
        v = alive(a.stand(), t, 4, 0.8)
        k = lambda table, late=0.0: keys(table, t - late, 4)
        v['head'] = v['head'] + k([(0, (0, 0, 0)), (0.45, (6, 2, 3)), (0.9, (-3, 4, 5)), (1.5, (4, -5, -2)), (2.1, (-4, -7, -5)), (2.6, (6, -2, -3)), (3.2, (-1, 5, 3)), (3.6, (3, 3, 2))])
        v['neck'] = v['neck'] + v['head'] * 0.3
        v['head'] = v['head'] * 0.8
        v['chest'] = v['chest'] + k([(0, (0, 0, 0)), (0.6, (2, 4, 1)), (1.4, (-1, -4, -1)), (2.2, (0, -7, -2)), (2.8, (3, -2, 0)), (3.4, (0, 3, 1))], 0.0)
        v['hand_r'] = k([(0, (-0.165, 0.530, 0.120)), (0.45, (-0.150, 0.585, 0.155)), (0.75, (-0.155, 0.545, 0.160)), (1.15, (-0.205, 0.590, 0.140)), (1.55, (-0.235, 0.560, 0.120)),
                         (2.0, (-0.165, 0.610, 0.150)), (2.35, (-0.150, 0.560, 0.165)), (2.75, (-0.160, 0.600, 0.155)), (3.3, (-0.190, 0.545, 0.130))], 0.05)
        v['finger_r'] = k([(0, (-0.1, 0.35, 1)), (0.45, (0.2, 0.9, 0.9)), (0.75, (0.2, 0.3, 1)), (1.15, (-0.5, 0.6, 0.8)), (1.55, (-0.9, 0.2, 0.7)), (2.0, (0.1, 1.0, 0.6)), (2.35, (0.2, 0.4, 1)),
                           (2.75, (0.0, 0.9, 0.7)), (3.3, (-0.4, 0.2, 1))], 0.12)
        v['palm_r'] = k([(0, (0.7, 0.7, 0)), (0.45, (0.9, 0.2, 0.3)), (1.15, (0.5, 0.8, 0.3)), (1.55, (0.3, 1.0, 0.3)), (2.0, (0.9, 0.1, 0.4)), (2.75, (0.8, 0.5, 0.2)), (3.3, (0.5, 0.9, 0.1))], 0.12)
        v['pole_r'] = np.array([-0.8, -0.8, -0.5])
        v['hand_l'] = v['hand_l'] + k([(0, (0, 0, 0)), (0.7, (0.008, 0.018, 0.02)), (1.4, (0.0, 0.0, 0.0)), (2.4, (0.012, 0.022, 0.012)), (3.2, (0, 0, 0))])
        return v
    return a.film(4, script, True)


def wave(a):
    def script(t):
        v = a.stand()
        k = lambda table, late=0.0: keys(table, t - late)
        on = k([(0, 0), (0.12, -0.06), (0.55, 1.06), (0.7, 1), (1.95, 1), (2.45, 0), (2.7, 0)])
        flap = math.sin((t - 0.55) * 2 * math.pi * 2.3) * float(ramp(t, 0.45, 0.65) * (1 - ramp(t, 1.8, 2.0)))
        late = math.sin((t - 0.61) * 2 * math.pi * 2.3) * float(ramp(t, 0.5, 0.7) * (1 - ramp(t, 1.8, 2.05)))
        up = np.array([-0.268 - 0.028 * flap, 0.790 - 0.006 * abs(flap), 0.085])
        via = np.array([-0.31, 0.60, 0.13])
        b = float(np.clip(on, -0.1, 1.1))
        v['hand_r'] = v['hand_r'] * (1 - b) ** 2 + via * 2 * b * (1 - b) + up * b * b if 0 <= b <= 1 else mix(v['hand_r'], up, b)
        v['finger_r'] = mix(v['finger_r'], np.array([-0.16 - 0.55 * late, 1, 0.05]), np.clip(b, 0, 1))
        v['palm_r'] = mix(v['palm_r'], np.array([0.05, 0, 1.0]), ramp(b, 0.1, 0.8))
        v['pole_r'] = mix(v['pole_r'], np.array([-0.8, -0.8, -0.35]), np.clip(b * 1.5, 0, 1))
        v['shrug_r'] = 9 * b
        v['spine'] = v['spine'] + np.array([0, 0, 3.0]) * b + np.array([0, 0, 0.8]) * flap
        v['chest'] = v['chest'] + np.array([-2, -5, 3.0]) * b + np.array([0, 0, 0.8]) * flap
        v['lift'] = v['lift'] + np.array([0.012 * b, 0.006 * b, 0]) + np.array([0, 0.003, 0]) * abs(flap)
        h = k([(0, 0), (0.15, 0.3), (0.65, 1), (1.9, 1), (2.55, 0)], 0.06)
        v['neck'] = v['neck'] + np.array([-1.0, 2, -3.0]) * h
        v['head'] = v['head'] + np.array([-3.0, 3, -9.0 + 1.5 * late]) * h
        v['hand_l'] = v['hand_l'] + np.array([0.014, 0.01, 0.0]) * h
        return v
    return a.film(2.7, script, False)


def cheer(a):
    def script(t):
        v = a.stand()
        k = lambda table, late=0.0: keys(table, t - late)
        off, land = 0.46, 0.94
        air = 0.0
        if off < t < land:
            f = (t - off) / (land - off)
            air = 4 * f * (1 - f) * 0.17
        low = k([(0, 0), (0.30, 1), (0.40, 0.5), (off, -0.15), (land, 0.0), (1.06, 0.95), (1.30, 0.05), (1.45, 0.12), (1.65, 0), (2.4, 0)])
        calm = 1 - k([(0, 0), (0.3, 1), (1.7, 1), (2.3, 0)])
        v['lift'] = v['lift'] * np.array([calm, 1, 1]) + np.array([0, -0.062 * low + air + 0.006 * (off < t < land), -0.012 * low])
        v['hips'] = v['hips'] * calm + np.array([13 * low, 0, 0])
        v['spine'] = v['spine'] * calm + np.array([10 * low, 0, 0])
        v['chest'] = v['chest'] * calm + np.array([8 * low - 7 * k([(0, 0), (0.35, 0), (0.55, 1), (1.7, 0.8), (2.2, 0)]), 0, 0])
        v['neck'] = v['neck'] * calm + np.array([-8 * low, 0, 0])
        v['head'] = v['head'] * calm + np.array([-11 * k([(0, 0), (0.3, -0.5), (0.6, 1), (0.98, 0.7), (1.1, -0.2), (1.35, 0.8), (1.8, 0.6), (2.3, 0)], 0.04), 0, 5 * k([(0, 0), (1.2, 0), (1.5, 1), (1.8, -0.6), (2.2, 0)])])
        arms = k([(0, 0), (0.28, -0.35), (0.52, 1.05), (0.70, 1), (1.0, 0.82), (1.12, 0.9), (1.3, 1.02), (1.7, 1), (2.25, 0), (2.4, 0)])
        pump = k([(0, 0), (1.1, 0), (1.28, 1), (1.42, -0.4), (1.56, 0.8), (1.72, 0)])
        for s, q in ((1, '_l'), (-1, '_r')):
            up = np.array([s * 0.292, 0.800 + 0.022 * pump, 0.065])
            via = np.array([s * 0.36, 0.60, 0.10])
            back = np.array([s * 0.185, 0.470, -0.075])
            h = v['hand' + q]
            if arms < 0:
                v['hand' + q] = mix(h, back, -arms / 0.35)
            else:
                b = min(arms, 1.0)
                v['hand' + q] = h * (1 - b) ** 2 + via * 2 * b * (1 - b) + up * b * b + np.array([0, 0.05, 0]) * (arms - b)
            b = float(np.clip(arms, 0, 1))
            v['finger' + q] = mix(v['finger' + q], np.array([s * 0.55, 1, 0.05]), b)
            v['palm' + q] = mix(v['palm' + q], np.array([-s * 0.35, 0, 1.0]), ramp(b, 0.05, 0.7))
            v['pole' + q] = mix(v['pole' + q], np.array([s * 0.9, -0.5, -0.2]), np.clip(b * 2, 0, 1))
            v['shrug' + q] = 12 * b
            f = v['foot' + q].copy()
            tuck = float(np.clip(air / 0.17, 0, 1))
            tip = k([(0, 0), (0.38, 0), (off, 1), (0.60, 0.9), (0.86, 0.15), (land, 0.0), (2.4, 0)])
            tilt = 24 * tip
            f += qmat(quat([0, 1, 0], v['toe' + q][1])) @ tilted(tilt) + np.array([0, air * 0.95 + 0.012 * tuck, -0.030 * tuck])
            v['foot' + q] = f
            v['toe' + q] = v['toe' + q] + np.array([tilt, 0, 0])
        return v
    return a.film(2.4, script, False)


def hold(seconds, enter=0.6, leave=0.6, over=0.06):
    """Goes to 1 with a small wind-up and overshoot, stays, and comes back."""
    return [(0, 0), (0.14, -over), (enter, 1 + over), (enter + 0.22, 1), (seconds - leave - 0.15, 1), (seconds - 0.12, 0), (seconds, 0)]


def lead_hand(v, q, on, up, via, finger, palm, pole):
    """Leads a hand on an arc from the quiet pose to a place."""
    b = float(np.clip(on, 0, 1))
    h = v['hand' + q]
    v['hand' + q] = h * (1 - b) ** 2 + np.asarray(via) * 2 * b * (1 - b) + np.asarray(up) * b * b + (np.asarray(up) - h) * (on - b)
    v['finger' + q] = mix(v['finger' + q], np.asarray(finger, float), ramp(b, 0.15, 1))
    v['palm' + q] = mix(v['palm' + q], np.asarray(palm, float), ramp(b, 0.1, 0.85))
    v['pole' + q] = mix(v['pole' + q], np.asarray(pole, float), min(b * 1.6, 1))


def think(a):
    """A hand at the chin, the eyes would go up; tips the fingers twice."""
    def script(t):
        v = alive(a.stand(), t, 4, 0.5)
        on, late = keys(hold(4), t), keys(hold(4, 0.75, 0.5), t - 0.08)
        tap = keys([(0, 0), (1.5, 0), (1.62, 1), (1.76, 0), (1.90, 1), (2.06, 0), (4, 0)], t)
        lead_hand(v, '_r', on, (-0.072, 0.694 + 0.004 * tap, 0.176), (-0.22, 0.54, 0.22), (0.16, 1, 0.02 + 0.22 * tap), (0.55, 0.1, -1.0), (-0.7, -1, 0.1))
        v['hand_l'] = v['hand_l'] + np.array([-0.006, 0.020, 0.030]) * late
        v['shrug_r'] += 5 * on
        v['spine'] = v['spine'] + np.array([-2, 3, 2.5]) * on
        v['chest'] = v['chest'] + np.array([1, 4, 2.0]) * on
        look = keys([(0, 0), (0.7, 1), (2.2, 1), (2.8, -0.6), (3.3, -0.4), (3.8, 0)], t, None)
        v['neck'] = v['neck'] + np.array([-1.0, 3 * look, 2]) * late
        v['head'] = v['head'] + np.array([-5.0, 8 * look, -8 * look]) * late
        v['lift'] = v['lift'] + np.array([0.006, 0, 0]) * on
        return v
    return a.film(4, script, False)


def listen(a):
    """Leans over and holds a hand behind the ear."""
    def script(t):
        v = alive(a.stand(), t, 3, 0.4)
        on, late = keys(hold(3, 0.5, 0.5), t), keys(hold(3, 0.65, 0.42), t - 0.07)
        nod = keys([(0, 0), (1.3, 0), (1.5, 1), (1.75, 0), (1.95, 0.7), (2.2, 0), (3, 0)], t)
        lead_hand(v, '_r', on, (-0.262, 0.822, 0.030), (-0.34, 0.60, 0.13), (0.10, 1, -0.02), (0.55, 0, 0.9), (-1, -0.5, -0.1))
        v['shrug_r'] += 13 * on
        v['hips'] = v['hips'] + np.array([4, 0, -2]) * on
        v['lift'] = v['lift'] + np.array([-0.020, -0.004, 0]) * on
        v['spine'] = v['spine'] + np.array([4, 5, 4]) * on
        v['chest'] = v['chest'] + np.array([3, 6, 3]) * on
        v['neck'] = v['neck'] + np.array([2, 5, 0]) * late
        v['head'] = v['head'] + np.array([1 + 4 * nod, 12, -5]) * late
        v['hand_l'] = v['hand_l'] + np.array([0.022, 0.016, -0.02]) * late
        return v
    return a.film(3, script, False)


def give(a):
    """Hands a thing forward on the open hand, waits, and takes the hand back."""
    def script(t):
        v = alive(a.stand(), t, 3, 0.3)
        on = keys([(0, 0), (0.22, 0.30), (0.42, 0.24), (0.80, 1.05), (1.0, 1), (1.95, 1), (2.15, 0.96), (2.85, 0), (3, 0)], t)
        near_ = keys([(0, 0), (0.22, 0.6), (0.42, 1), (0.75, 0), (3, 0)], t)
        late = keys([(0, 0), (0.35, -0.25), (0.90, 1), (2.0, 1), (2.8, 0), (3, 0)], t)
        dip = keys([(0, 0), (0.95, 0), (1.12, 1), (1.32, 0), (3, 0)], t)
        lead_hand(v, '_r', on, (-0.075, 0.612 - 0.008 * dip, 0.228), (-0.185, 0.47, 0.10), (0.12, 0.10, 1), (0.05, 1, -0.05), (-0.8, -1, -0.2))
        v['hand_r'] = v['hand_r'] + np.array([0.0, 0.035, -0.02]) * near_
        v['hips'] = v['hips'] + np.array([5, 3, 0]) * late
        v['lift'] = v['lift'] + np.array([-0.010, -0.004, 0.012]) * late
        v['spine'] = v['spine'] + np.array([5, 5, 0]) * late
        v['chest'] = v['chest'] + np.array([4, 6, 1]) * late
        v['neck'] = v['neck'] + np.array([-3, -4, 0]) * late
        v['head'] = v['head'] + np.array([-6 + 6 * dip + 7 * near_, -6, 5]) * keys([(0, 0), (1.0, 1), (2.1, 1), (2.8, 0), (3, 0)], t) + np.array([6, -4, 0]) * near_
        v['hand_l'] = v['hand_l'] + np.array([0.010, 0.010, -0.035]) * late
        return v
    return a.film(3, script, False)


def sad(a):
    """Everything sinks, one long sigh, then up again."""
    def script(t):
        v = alive(a.stand(), t, 4, 0.4)
        on = keys([(0, 0), (0.35, -0.10), (1.1, 1), (3.1, 1), (3.85, 0), (4, 0)], t)
        late = keys([(0, 0), (0.45, -0.12), (1.35, 1), (3.15, 1), (3.9, 0), (4, 0)], t)
        sigh = keys([(0, 0), (1.5, 0), (1.95, 1), (2.6, -0.25), (3.0, 0), (4, 0)], t)
        v['lift'] = v['lift'] + np.array([0, -0.016 + 0.006 * sigh, -0.006]) * on
        v['hips'] = v['hips'] + np.array([-3, 0, 0]) * on
        v['spine'] = v['spine'] + np.array([10 - 4 * sigh, 0, 1]) * on
        v['chest'] = v['chest'] + np.array([9 - 6 * sigh, 0, 1]) * on
        v['shrug_l'] += (-5 + 12 * sigh) * on
        v['shrug_r'] += (-5 + 12 * sigh) * on
        v['neck'] = v['neck'] + np.array([7, 0, 0]) * late
        v['head'] = v['head'] + np.array([13 - 4 * sigh, 6 * keys([(0, 0), (1.6, 0), (2.2, -1), (2.9, 1), (3.9, 0), (4, 0)], t), 3]) * late
        for q, s in (('_l', 1), ('_r', -1)):
            v['hand' + q] = v['hand' + q] + np.array([-0.012 * s, -0.006 + 0.010 * sigh, 0.034]) * on
            v['finger' + q] = v['finger' + q] + np.array([0, 0, -0.10]) * on
        v['toe_r'] = v['toe_r'] + np.array([0, 12, 0]) * 0
        return v
    return a.film(4, script, False)


def point(a, s):
    """Shows to the puppet's own left (1) or right (-1), looks there and back at the player."""
    across = s > 0 and a.prop

    def script(t):
        v = alive(a.stand(), t, 3, 0.3)
        q = '_r' if across or s < 0 else '_l'
        on, late = keys(hold(2.6, 0.48, 0.55, 0.10), t), keys(hold(2.6, 0.62, 0.45, 0.04), t - 0.05)
        jab = keys([(0, 0), (1.05, 0), (1.18, -1), (1.34, 0.6), (1.5, 0), (2.6, 0)], t)
        look = keys([(0, 0), (0.32, 1), (1.05, 1), (1.4, 0.05), (1.9, 0.05), (2.5, 0), (2.6, 0)], t)
        if across:
            lead_hand(v, q, on, (0.075 + 0.014 * jab, 0.640, 0.185), (-0.17, 0.58, 0.24), (1, 0.12, 0.05), (0.05, 0.25, -1), (-0.5, -1, 0.5))
        else:
            lead_hand(v, q, on, (s * (0.318 + 0.012 * jab), 0.705, 0.090), (s * 0.24, 0.56, 0.24), (s * 1, 0.12, 0.22), (0.1 * s, -0.75, 0.6), (s * 0.3, -1, -0.5))
        other = '_l' if q == '_r' else '_r'
        v['hand' + other] = v['hand' + other] + np.array([0.0, 0.010, -0.018]) * late
        v['lift'] = v['lift'] + np.array([s * 0.014, 0.002, 0]) * on
        v['hips'] = v['hips'] + np.array([0, 5 * s, -1.5 * s]) * on
        v['spine'] = v['spine'] + np.array([-1, 6 * s, -2 * s]) * on
        v['chest'] = v['chest'] + np.array([-1, 8 * s, -2 * s]) * on
        v['shrug' + q] += 7 * on
        v['neck'] = v['neck'] + np.array([0, 12 * s, 0]) * look - np.array([0, 5 * s, 0]) * (late - look)
        v['head'] = v['head'] + np.array([-2, 20 * s, 2 * s]) * look - np.array([0, 8 * s, 0]) * (late - look) + np.array([5, 0, 0]) * abs(jab)
        return v
    return a.film(2.6, script, False)


STEP, PACE = 28 / FPS, 0.42
HEEL, TOES = np.array([0, -0.050, -0.040]), np.array([0, -0.0505, 0.094])


def tilted(tilt):
    """Where the ankle goes when the foot rolls on its heel or its toes, which stay where they are."""
    pivot = HEEL if tilt < 0 else TOES
    return pivot - qmat(turn(x=tilt)) @ pivot


def walk(a):
    """In place: the ground goes back at PACE metres a second."""
    stance = 0.60
    way = PACE * STEP * stance

    def step(u):
        """Ankle height and place, and tilt of the foot, u from 0 to 1 beginning when the heel comes down."""
        def on_ground(u):
            ground = way / 2 - way * u / stance
            tilt = float(keys([(0, -17), (0.10, 0), (0.36, 0), (0.60, 30)], u))
            return np.array([0, 0.052, ground]) + tilted(tilt), tilt
        if u <= stance:
            return on_ground(u)
        (p0, a0), (p1, a1) = on_ground(stance), on_ground(0)
        f = (u - stance) / (1 - stance)
        # Leaves with the speed of the ground, swings through, comes down with it.
        back = -PACE * STEP * (1 - stance)
        z = (p0[2] * (2 * f ** 3 - 3 * f ** 2 + 1) + back * (f ** 3 - 2 * f ** 2 + f) + p1[2] * (3 * f ** 2 - 2 * f ** 3) + back * (f ** 3 - f ** 2))
        y = mix(p0[1], p1[1], f) + 0.034 * math.sin(math.pi * f) ** 1.2 * (1 - 0.3 * f)
        return np.array([0, y, z]), float(keys([(0, a0), (0.20, 27), (0.62, -4), (1, a1)], f))

    def script(t):
        v = a.stand()
        u = (t / STEP) % 1
        w = lambda shift, times=1: math.sin(2 * math.pi * (u * times + shift))
        for q, s, shift in (('_l', 1, 0.0), ('_r', -1, 0.5)):
            p, tilt = step((u + shift) % 1)
            v['foot' + q] = np.array([s * 0.046, 0, 0]) + p
            v['toe' + q] = np.array([tilt, s * 7.0, 0])
        # The left heel comes down at u = 0: the hips are low just after, high when the leg is upright.
        v['lift'] = np.array([0.013 * w(-0.05), -0.016 - 0.010 * w(0.13, 2), 0.004 * w(0.3, 2)])
        v['hips'] = np.array([3.0, 7 * w(-0.25) * -1, 2.8 * w(0.0)])
        v['spine'] = np.array([1.5 + 1.0 * w(0.05, 2), 5 * w(-0.25), -2.2 * w(-0.03)])
        v['chest'] = np.array([1.0 + 1.2 * w(0.0, 2), 7 * w(-0.27), -2.0 * w(-0.05)])
        v['neck'] = np.array([-1.5 - 1.2 * w(-0.04, 2), -3 * w(-0.27), 0.4 * w(-0.1)])
        v['head'] = np.array([-3.0 - 1.8 * w(-0.10, 2), -3 * w(-0.30), 2.4 * w(-0.10)])
        v['shrug_l'] = v['shrug_r'] = 1.5 + 1.8 * w(-0.05, 2)
        for q, s, shift, much in (('_l', 1, 0.0, 0.45 if a.prop else 1.0), ('_r', -1, 0.5, 1.0)):
            swing = -math.cos(2 * math.pi * (u + shift - 0.04)) * much
            lag = -math.cos(2 * math.pi * (u + shift - 0.13)) * much
            v['hand' + q] = np.array([s * (0.180 - 0.012 * swing), 0.442 + 0.030 * max(swing, 0) + 0.012 * max(-swing, 0), 0.026 + 0.105 * swing])
            v['finger' + q] = np.array([s * 0.10, -1, 0.18 + 0.55 * lag])
        return v
    return a.film(STEP, script, True)


# People ------------------------------------------------------------------------------------------------

def lia():
    skin = rgb('#D9A074')
    look = dict(
        skin=skin, blush=rgb('#E2795C'), lip=rgb('#CB7459'), line=rgb('#6E2F2A'), iris=(rgb('#B5763A'), rgb('#5A3019')),
        lash=rgb('#2B1A18'), brow=rgb('#3E2620'), hair=rgb('#5A372B'), stripe=rgb('#1FA6A0'), shirt=rgb('#FBF1DC'),
        shorts=rgb('#35549E'), hem=rgb('#6E8BC9'))
    grip_at = SHOULDER + ARM * (UPPER + LOWER) + ARM * 0.050 + unit(np.array([-0.766, -0.643, 0])) * 0.019
    root = on_head(aim(106, 15), 0.022)
    bones = BONES + [('hair.L', 'head', root), ('hair.R', 'head', root * np.array([-1, 1, 1])), ('prop', 'hand.L', grip_at)]
    clay = Clay(MORPHS)
    head(clay, look)
    for s in (1, -1):
        eye(clay, look, s)
        clay.part = 'ears and nose'
        ear(clay, look, s)
        for y, p in ((26, -10.5), (32, -13.5), (37.5, -10)):
            t = np.arange(4) / 4 * 2 * math.pi
            dot = np.array([on_head(near((s * y, p), np.cos(t) * r, np.sin(t) * r), 0.0016) for r in (1.0, 0.0)])
            clay.grid(dot, look['skin'] * np.array([0.62, 0.45, 0.38]), 'head', facing=aim(s * y, p), ao=0.95)
    nose = ball(on_head(aim(0, -11), 0.001), (0.0205, 0.0170, 0.0185), 9, 5)
    clay.grid(nose, paint(mix(look['skin'], look['blush'], 0.42), nose, 16), 'head')
    neck = loft([(0.665, 0.040, 0.038, -0.006, 2), (0.700, 0.038, 0.036, -0.006, 2), (0.735, 0.040, 0.038, -0.004, 2), (0.765, 0.044, 0.042, 0, 2)], 6)
    k = ramp(neck[..., 1], 0.69, 0.75)
    clay.grid(neck, look['skin'] * 0.92, {'chest': 0.4 * (1 - k), 'neck': 0.6 * (1 - k) + 0.3 * k, 'head': 0.7 * k})
    bunches(clay, look)
    diving_mask(clay)
    shirt(clay, look)
    arm(clay, look, 1, 'grip')
    arm(clay, look, -1, 'open')
    legs(clay, look)
    bucket(clay, grip_at)
    rig = Rig(bones)
    actor = Actor(rig)
    return clay, rig, clips(actor)


CLIPS = {'idle': idle, 'talk': talk, 'wave': wave, 'cheer': cheer, 'think': think, 'sad': sad, 'listen': listen, 'give': give,
         'point-left': lambda a: point(a, 1), 'point-right': lambda a: point(a, -1), 'walk': walk}


def clips(a):
    return dict(zip(CLIPS, many(lambda name: CLIPS[name](a), list(CLIPS))))


PEOPLE = {'lia': lia}


def arms_out(rig):
    """A pose that lets light in under the arms."""
    return {'upperarm.L': turn(z=62), 'upperarm.R': turn(z=-62), 'upperleg.L': turn(z=9), 'upperleg.R': turn(z=-9)}


def worn(mesh):
    """Dust and shade in the corners belong to the paint."""
    low = np.clip(1 - mesh['ao'] * 1.35, 0, 1)[:, None]
    mesh['col'] = mesh['col'] * (1 - low * np.array([0.22, 0.34, 0.36]))
    return mesh


def main():
    names = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    draft = '--draft' in names
    names = [n for n in names if n != '--draft']
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../generated/models')
    os.makedirs(out, exist_ok=True)
    for name in names or PEOPLE:
        clay, rig, films = PEOPLE[name]()
        poses = [rig.shape({}), rig.shape(arms_out(rig))]
        for frames in films.values():
            poses.append(rig.shape(*frames[len(frames) * 2 // 5]))
        mesh = worn(clay.finish(rig.names, poses[1], () if draft else poses))
        path = os.path.normpath(os.path.join(out, name + '.glb'))
        write_glb(path, name, mesh, rig, films, FPS)
        print('%s: %d triangles, %d points, %d bones, %d morphs, clips %s, %d kB' % (
            path, len(mesh['tri']), len(mesh['pos']), len(rig.names), len(mesh['morph']), ' '.join(films), os.path.getsize(path) // 1000))
        print('   ', ', '.join('%s %d' % k for k in clay.tally.items()))


main()
