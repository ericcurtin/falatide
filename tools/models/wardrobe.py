# SPDX-License-Identifier: Apache-2.0
"""Clothes, hats, hair and beards for the grown-ups. Measures are those of the child in parts.py."""

import math

import numpy as np

import parts
from parts import *  # noqa: F403
from puppet import *  # noqa: F403


def me():
    return parts.P


# The trunk ---------------------------------------------------------------------------------------------

BODY = np.array([  # height, half width, half depth, middle in z, squareness
    (0.360, 0.118, 0.096, 0.002, 2.3), (0.430, 0.119, 0.100, 0.006, 2.3), (0.470, 0.115, 0.099, 0.008, 2.3), (0.520, 0.110, 0.092, 0.006, 2.3),
    (0.575, 0.106, 0.084, 0.002, 2.3), (0.620, 0.101, 0.075, -0.001, 2.4), (0.655, 0.087, 0.063, -0.004, 2.3), (0.680, 0.062, 0.050, -0.006, 2.1),
    (0.694, 0.050, 0.045, -0.006, 2.0)])


def skirt(y0, wide, deep):
    """The trunk with a skirt or the tails of a coat down to y0."""
    k = np.linspace(0, 1, 4)[:-1]
    low = np.stack([mix(y0, 0.430, k), mix(wide, 0.119, k ** 0.8), mix(deep, 0.100, k ** 0.8), mix(0.0, 0.006, k), np.full(3, 2.2)], -1)
    return np.vstack([low, BODY[1:]])


def cloth(shape, a, y, out=0.0, folds=1.0, hem=0.36):
    """A point of the cloth at angle a from the front and height y."""
    a, y = np.broadcast_arrays(np.asarray(a, float), np.asarray(y, float))
    rx, rz, z, sq = (np.interp(y, shape[:, 0], shape[:, k]) for k in range(1, 5))
    s, c = np.sin(a), np.cos(a)
    k = (np.abs(s) ** sq + np.abs(c) ** sq) ** (-1 / sq)
    p = np.stack([rx * s * k, y, z + rz * c * k], -1)
    push = 0.0045 * np.sin(a * 3 + 0.6) * (1 - ramp(y, hem, hem + 0.12)) + 0.0032 * np.sin(y * 150 + 2.2 * np.sin(a * 2 + 1)) * np.exp(-((y - 0.475) / 0.035) ** 2)
    push = push + 0.0030 * np.sin(y * 105 + np.abs(a) * 5) * np.exp(-((y - 0.60) / 0.035) ** 2) * np.abs(s)
    if hem < 0.3:
        push = push + 0.007 * np.sin(a * 6 + 1.0) * (1 - ramp(y, hem, 0.42))
    return p + np.stack([s, 0 * s, c], -1) * (push * folds + out)[..., None]


def garment(clay, shape, bands, n=14, name='clothes', collar=None, seed=50, folds=1.0, inner=0.6):
    """Rings of cloth. `bands`: lower and upper height, colour, rows between. The hem turns in."""
    clay.part, clay.space = name, me().trunk
    a = np.arange(n) / n * 2 * math.pi
    rows, cols = [], []

    def ring(y, col, out=0.0):
        rows.append(cloth(shape, a, np.full(n, y), out, folds, bands[0][0]))
        cols.append(np.tile(col, (n, 1)))
    y0 = bands[0][0]
    # Closed inside, a little way up, so nobody looks through a skirt from below.
    rows.append(np.tile([0, y0 + 0.045, 0.0], (n, 1)))
    cols.append(np.tile(bands[0][2] * 0.35, (n, 1)))
    ring(y0 + 0.010, bands[0][2] * inner, -0.012)
    for lo, hi, col, more in bands:
        for k in np.linspace(0, 1, more + 2):
            ring(mix(lo, hi, k) + (1e-6 if k == 0 else 0), col)
    if collar is not None:
        col, high = collar
        ring(bands[-1][1] + 1e-6, col, 0.002)
        ring(bands[-1][1] + high * 0.6, col, 0.010)
        ring(bands[-1][1] + high, col, 0.004)
        ring(bands[-1][1] + high * 0.5, col * 0.6, -0.006)
    else:
        ring(bands[-1][1] - 0.004, bands[-1][2] * inner, -0.010)
    q = np.array(rows)
    clay.grid(q, paint(np.clip(cols, 0, 1), q, seed), torso_weight(q))


def patch(clay, shape, left, right, ys, col, out=0.004, thick=0.004, cols=5, name='clothes', seed=57, edge=0.8, hem=0.36, kind=CLAY, lined=False):
    """A piece of cloth lying on the trunk between two angles (which may change with height), with its edge."""
    clay.part, clay.space = name, me().trunk
    ys = np.asarray(ys, float)
    left, right = np.broadcast_to(np.radians(left), ys.shape), np.broadcast_to(np.radians(right), ys.shape)
    k = np.linspace(0, 1, cols)
    a = right[:, None] + (left - right)[:, None] * k
    top = cloth(shape, a, ys[:, None], out + thick, 1.0, hem)
    q = np.zeros((len(ys) + 2, cols + 2, 3))
    q[1:-1, 1:-1] = top
    low = cloth(shape, a, ys[:, None], out - 0.004, 1.0, hem)
    q[1:-1, 0], q[1:-1, -1] = low[:, 0], low[:, -1]
    q[0], q[-1] = np.vstack([low[:1, 0], low[0], low[:1, -1]]), np.vstack([low[-1:, 0], low[-1], low[-1:, -1]])
    col = np.asarray(col, float)
    if col.ndim == 2:  # a colour for each height
        col = np.vstack([col[:1], col, col[-1:]])[:, None]
    c = np.broadcast_to(col, q.shape).copy()
    c[0], c[-1], c[:, 0], c[:, -1] = c[0] * edge, c[-1] * edge, c[:, 0] * edge, c[:, -1] * edge
    clay.grid(q, paint(c, q, seed), torso_weight(q), kind, round_u=False, facing=np.array([math.sin(np.mean(a)), 0, math.cos(np.mean(a))]))
    if lined:
        clay.grid(low, paint(c[1:-1, 1:-1] * 0.72, low, seed), torso_weight(low), kind, round_u=False, facing=-np.array([math.sin(np.mean(a)), 0, math.cos(np.mean(a))]))


def button(clay, shape, a, y, r, col, out=0.007, kind=GLAZE, hem=0.36):
    clay.part, clay.space = 'buttons', me().trunk
    p = cloth(shape, math.radians(a), y, out, 1.0, hem)
    q = ball(p, (r, r, r * 0.6), 6, 4, qmat(turn(y=a)))
    clay.grid(q, col, torso_weight(np.broadcast_to(p, q.shape)), kind)


def tube_on(clay, pts, wide, thick, col, up, weight, sides=5, n=8, seed=59, kind=CLAY, closed=False):
    """A soft roll through points."""
    n, sides = pick(n, 2 * n), pick(sides, sides + 1)
    pts = np.asarray(pts, float)
    path = curve(pts, np.linspace(0, 1, n))
    ring = np.linalg.norm(pts[0] - pts[-1]) < 0.02 and len(pts) > 6
    if ring:  # The end is the beginning.
        path = path[:-1]
        path = np.vstack([path[-1:], path, path[:2]])
    wide, thick = (curve(np.broadcast_to(w, 3) if np.ndim(w) == 0 else np.asarray(w, float), np.linspace(0, 1, len(path))) for w in (wide, thick))
    up = up(path) if callable(up) else up
    q = sweep(path, wide, thick, up, sides)
    if ring:
        q = q[1:-1]
    clay.grid(q, paint(col, q, seed), weight(q) if callable(weight) else weight, kind)


def sleeve(clay, s, col, cuff, end=1.0, r=0.0375, n=6, bump=1.0):
    """From the shoulder to a part of the arm, 1 is the wrist. Folds at the elbow, a cuff."""
    clay.part, clay.space = 'clothes', me().limb(s)
    side = '.L' if s > 0 else '.R'
    d = ARM * np.array([s, 1, 1.0])
    start = SHOULDER * np.array([s, 1, 1.0])
    f = frame(d, [0, 0, 1])
    t = np.arange(n) / n * 2 * math.pi
    long = (UPPER + LOWER) * end
    steps = [(-0.036, 0.0, 0), (-0.018, r * 0.62, 0), (0.004, r * 0.96, 0), (0.034, r * 1.07, 0)]
    if end > 0.8:
        steps += [(0.080, r * 1.00, 0), (0.108, r * 1.03, 0), (0.122, r * 0.93, 0), (0.138, r * 1.02, 0), (long - 0.040, r * 0.92, 0)]
    else:
        steps += [(long * 0.6, r * 1.04, 0)]
    steps += [(long - 0.026, r * 0.92, 0), (long - 0.026 + 1e-6, r * 1.02, 1), (long, r * 1.04, 1), (long + 0.001, r * 0.90, 1), (long - 0.012, r * 0.72, 2)]
    q, c = [], []
    for x, k, which in steps:
        wav = k * (1 + bump * (0.045 * np.sin(2 * t + x * 90) + 0.03 * np.sin(3 * t + 1 - x * 60)))
        q.append(start + d * x + np.array([0, -0.010, 0]) * (x < -0.02) + np.outer(np.cos(t) * wav * 0.95, f[:, 0]) + np.outer(np.sin(t) * wav, f[:, 1]))
        c.append(np.tile((col, cuff, cuff * 0.5)[which], (n, 1)))
    q = np.array(q)
    x = (q - start) @ d
    w, low, hand = ramp(x, -0.035, 0.022), ramp(x, UPPER - 0.026, UPPER + 0.026), ramp(x, UPPER + LOWER - 0.012, UPPER + LOWER + 0.02) * 0.5
    clay.grid(q, paint(np.array(c), q, 53 + s), {'upperarm' + side: w * (1 - low), 'lowerarm' + side: w * low * (1 - hand), 'hand' + side: w * low * hand,
                                               'shoulder' + side: (1 - w) * 0.6, 'chest': (1 - w) * 0.4})


def trousers(clay, col, cuff, end=0.060, wide=1.0, top=0.43, n=8, tuck=False):
    """Long trousers with a cuff, or tucked into boots."""
    clay.part, clay.space = 'legs', me().trunk
    t = np.arange(n) / n * 2 * math.pi
    for s, side in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        rows = [(0.430, 0.046, 0.056, 0.078, 0.004), (0.370, 0.056, 0.062, 0.086, 0.002), (0.300, 0.0565, 0.057 * wide, 0.068, 0.0),
                (0.225, 0.0560, 0.049 * wide, 0.054, 0.004), (0.196, 0.0560, 0.047 * wide, 0.051, 0.006), (0.130, 0.0560, 0.046 * wide, 0.051, -0.006),
                (end + 0.030, 0.0560, 0.047 * wide, 0.052, -0.006), (end + 0.030 - 1e-6, 0.0560, 0.050 * wide, 0.055, -0.006), (end, 0.0560, 0.052 * wide, 0.058, -0.006),
                (end - 0.002, 0.0560, 0.046 * wide, 0.052, -0.006), (end + 0.014, 0.0560, 0.036 * wide, 0.042, -0.006)]
        if tuck:
            rows = rows[:-6] + [(end + 0.055, 0.0560, 0.040, 0.044, -0.008), (end, 0.0560, 0.034, 0.038, -0.009)]
        rows = [r for r in rows if r[0] <= top]
        y, x, rx, rz, z = rows[0]
        rows[0] = (y, x, rx * 0.90, rz * 0.88, z)
        q = np.array([np.stack([x + np.cos(t) * rx * (1 + 0.04 * np.sin(3 * t + y * 60)), np.full(n, y), z + np.sin(t) * rz * (1 + 0.035 * np.sin(4 * t + y * 90))], -1) for y, x, rx, rz, z in rows]) * m
        q = q + (noise(q, 26, 4) * 0.002)[..., None] * np.array([1, 0, 1])
        y = q[..., 1]
        w, low = ramp(-y, -0.405, -0.315), ramp(-y, -0.240, -0.176)
        c = np.array([np.tile(cuff if i >= len(rows) - 4 and not tuck else col, (n, 1)) for i in range(len(rows))])
        clay.grid(q, paint(c, q, 80 + s), {'hips': 1 - w, 'upperleg' + side: w * (1 - low), 'lowerleg' + side: w * low})


def shoes(clay, col, sole, high=0.0, trim=None, cap=None, long=1.0, fat=1.0):
    """Shoes, or boots `high` above the ankle."""
    clay.part = 'shoes'
    heel = np.array([[0.055, 0.034, -0.026], [0.055, 0.058, -0.012]])
    body = np.array([[0.055, 0.026, -0.022], [0.059, 0.026, 0.040 * long], [0.062, 0.023, 0.066 * long]])

    def shape(p):
        d = soft([sausage(p, heel, 0.034 * fat), sausage(p, body, 0.0335 * fat)], 0.025)
        return np.maximum(d, 0.0005 - p[..., 1])
    m_ = pick(7, 9)
    q = ball((0, 0, 0), (1, 1, 1), *pick((7, 6), (8, 7)), frame([0, 0.20, 1], [0, 1, 0])[:, [0, 2, 1]])
    c = np.array([0.057, 0.026, 0.012])
    r = wrap(np.broadcast_to(c, q.shape), unit(q), shape, 0.13, 60)
    q = c + unit(q) * np.nan_to_num(r, nan=0.03)[..., None]
    k = np.tile(col, q.shape[:-1] + (1,))
    if cap is not None:
        k = mix(k, cap, ramp(q[..., 2], 0.052 * long, 0.060 * long))
    for s, side in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        clay.space = me().ground(s)
        clay.grid(q * m, paint(k, q, 90), 'foot' + side)
        # Sole.
        t = np.arange(m_) / m_ * 2 * math.pi
        x = 0.0585 + np.cos(t) * 0.0375 * fat * (1 + 0.10 * np.sin(t)) + 0.003 * np.sin(t)
        z = 0.018 * long + np.sin(t) * (0.082 * long + 0.002)
        band = np.array([np.stack([(x - 0.058) * g + 0.058, np.full(m_, y), (z - 0.018) * g + 0.018], -1) for y, g in ((0.0008, 0.96), (0.0165, 1.0), (0.0185, 0.90))])
        clay.grid(band * m, paint(sole, band, 92), 'foot' + side)
        if high:
            rows = [(0.050, 0.034, 0.038, -0.010), (0.085, 0.034, 0.038, -0.012), (0.052 + high, 0.039, 0.043, -0.010),
                    (0.052 + high + 1e-6, 0.042, 0.046, -0.010), (0.066 + high, 0.043, 0.047, -0.010), (0.066 + high, 0.036, 0.040, -0.010), (0.050 + high, 0.030, 0.034, -0.010)]
            t = np.arange(7) / 7 * 2 * math.pi
            b = np.array([np.stack([0.055 + np.cos(t) * rx * fat, np.full(7, y), z + np.sin(t) * rz * fat], -1) for y, rx, rz, z in rows])
            w = ramp(-b[..., 1], -0.095, -0.055)
            c2 = np.array([np.tile(col if i < 3 else (trim if trim is not None else col), (7, 1)) for i in range(7)])
            clay.grid(b * m, paint(c2, b, 94), {'lowerleg' + side: 1 - w, 'foot' + side: w})


# On the head -------------------------------------------------------------------------------------------

def tilt_line(front, back):
    """Pitch of a line round the head, by yaw."""
    return lambda yaw: back + (front - back) * (0.5 + 0.5 * np.cos(np.radians(yaw)))


def shell(clay, line, lifts, col, top=(180, 86), n=18, name='hat', seed=120, kind=CLAY, shape=None, ao=None):
    """A cap over the head from a line up to the crown: heights above the skull from the rim inwards."""
    clay.part, clay.space = name, me().skullward
    yaw = np.arange(n) / n * 360
    rim = aim(yaw, line(yaw))
    peak = aim(*top)
    if not FINE:
        # More rows, for a round outline.
        far = np.array([t for t, _ in lifts])
        more = np.concatenate([[t] if i == 0 or t - far[i - 1] < 0.2 else np.linspace(far[i - 1], t, 1 + int(math.ceil((t - far[i - 1]) / 0.19)))[1:] for i, t in enumerate(far)])
        high = np.array([l for _, l in lifts])
        k = np.append(0, np.cumsum(np.maximum(np.diff(far), 1e-9)))
        lifts = [(t, high[i] if i < 2 else np.interp(t, k[1:], high[1:])) for i, t in enumerate(more)]
    rows = []
    for t, lift in lifts:
        d = unit(rim * (1 - t) + peak * t) if t < 1 else np.tile(peak, (n, 1))
        rows.append(on_head(d, np.full(n, lift)))
    q = np.array(rows)
    if shape is not None:
        q = shape(q)
    col = np.asarray(col, float)
    c = np.tile(col, (len(rows), n, 1)) if col.ndim == 1 else np.repeat(col[:, None], n, 1)
    clay.grid(q, paint(c, q, seed), 'head', kind, ao=ao)


def combed(clay, look, line, tie, locks=9, per=2, cols=5, light=7, lift=0.020, ridge=0.013, name='hair', seed=12, puff=0.0, reach=1.0):
    """Hair combed from a line round the face and neck to one place. `line`: yaw and pitch from the front to the back."""
    clay.part, clay.space = name, me().skullward
    cols = pick(light, cols)
    n = locks * per * 2
    half = curve(np.array(line, float), np.linspace(0, 1, n // 2 + 1))
    points = np.vstack([half, (half * [-1, 1])[1:-1][::-1]])
    end = aim(*tie)
    rows, shade = [], []
    for i, (y, p) in enumerate(points):
        first = aim(y, p)
        t = np.linspace(0, reach, cols)[:, None]
        d = unit((1 - t) * first + t * end + 0.25 * np.sin(math.pi * t) * unit(first + end))
        up = float(i % per > 0)
        high = lift + ridge * up * np.sin(math.pi * np.clip(t[:, 0] * 0.75 + 0.2, 0, 1)) + puff * np.sin(math.pi * t[:, 0])
        rows.append(np.vstack([on_head(d[:1], -0.004), on_head(d, high)]))
        shade.append(np.append(0.6, (0.68 + 0.42 * up) * (1 + 0.45 * up * np.exp(-((t[:, 0] - 0.40) / 0.22) ** 2))))
    q = np.array(rows + rows[:1])
    q = q + unit(q - HEAD) * (noise(q, 22, seed) * 0.002)[..., None]
    clay.grid(q, paint(np.clip(look['hair'] * np.array(shade + shade[:1])[..., None], 0, 1), q, seed), 'head', round_u=False)


def lock(clay, look, yaws, pitches, wide, lift=0.012, high=0.012, seed=20, sides=5, n=5, col=None, bone='head', flat=0.55):
    """A strand lying on the head through places given by angles."""
    clay.part, clay.space = 'hair', me().skullward
    t = np.linspace(0, 1, n)
    d = aim(curve(yaws, t), curve(pitches, t))
    w = wide * np.interp(t, [0, 0.25, 0.55, 0.8, 1], [0.4, 1.0, 1.0, 0.7, 0.05])
    strand(clay, look, on_head(d, lift + high * np.sin(math.pi * t * 0.9 + 0.1)), w, w * flat, d, bone, seed, sides, col)


def curls(clay, look, places, size=0.036, name='hair', seed=30, col=None, n=6):
    """Round curls stuck side by side."""
    clay.part, clay.space = name, me().skullward
    base = n
    for i, (y, p, k) in enumerate(places):
        n = base + 2 * (not FINE and abs(y) < 60 and p < 60)
        d = aim(y, p)
        spin = qmat(turn(x=i * 37 % 60 - 30, y=y + i * 50 % 40, z=i * 71 % 80 - 40))
        q = ball(on_head(d, size * 0.35 * k), np.array([1.05, 0.9, 1.0]) * size * k, n, 5, spin)
        t = q - on_head(d, 0.0)
        q = q + unit(t) * (0.12 * size * np.sin(np.arange(n) / n * 4 * math.pi + np.arange(5)[:, None] * 1.5) * np.sin(np.linspace(0, math.pi, 5))[:, None])[..., None]
        c = (look['hair'] if col is None else col) * (0.80 + 0.35 * np.linspace(1, 0, 5)[:, None, None])
        clay.grid(q, paint(np.clip(np.broadcast_to(c, q.shape), 0, 1), q, seed + i), 'head')


def follow(rho, turn_, p):
    """Like `lips`, for any distance from the mouth: places on the face that go with mouth and jaw."""
    table = np.array(RINGS)
    rx = table[:, 0]
    f, j = np.interp(rho, rx, table[:, 3]), np.interp(rho, rx, table[:, 4])
    c, s = np.cos(turn_), np.sin(turn_)
    a = c * (rho + 10 * (p['w'] - 1) * f)
    b = s * np.interp(rho, rx, table[:, 1]) + np.where(s > 0, p['up'], p['down']) * s * f
    b = b + p['smile'] * f * (c * c - 0.4) + p['skew'] * f * c - p['jaw'] * j * np.maximum(-s, 0) * (1 - f * 0.4)
    return a, b


def beard(clay, look, col, long=0.045, n=19, ridges=8, side=(76, 14)):
    """A full beard that goes with the jaw: from ear to ear under the mouth, thickest at the chin."""
    clay.part, clay.space = 'beard', me().skullward
    turns = np.linspace(-math.pi - 0.42, 0.42, n)
    down = np.clip(-np.sin(turns), 0, 1)
    far = mix(np.full(n, float(side[0])), 47.0, down ** 0.7)

    def shape(p):
        rows = []
        for k, thick in ((0.0, 0.002), (0.10, 0.60), (0.42, 1.0), (0.78, 0.85), (1.0, -0.15)):
            rho = mix(mix(17.5, 14.6, down), far, k)
            a, b = follow(rho, turns, p)
            wave = 1 + 0.16 * np.cos(np.arange(n) * math.pi)
            high = (0.012 + (long - 0.012) * down ** 1.5) * thick * wave
            d = near((0, me().mouth), a, b)
            q = on_head(d, high + cheeks(d, p) + p['push'] * np.interp(rho, [r[0] for r in RINGS], [r[3] for r in RINGS]))
            q[:, 1] -= long * 0.75 * down ** 2 * k
            rows.append(q)
        return np.array(rows)
    q = shape(REST)
    shade = np.array([0.7, 0.95, 1.12, 1.0, 0.7])[:, None] * (1 + 0.16 * np.cos(np.arange(n) * math.pi))
    clay.grid(q, paint(np.clip(col * shade[..., None], 0, 1), q, 61), 'head', CLAY, {m: shape({**REST, **p}) for m, p in MOUTHS.items()},
              round_u=False, facing=(0, -0.4, 1))


def moustache(clay, look, col, half=15.0, wide=0.012, droop=3.0, up=6.2, curl=0.0):
    clay.part, clay.space = 'beard', me().skullward
    t = np.linspace(0, 1, 6)
    w = wide * np.array([0.75, 1.1, 1.15, 0.9, 0.55, 0.06])
    for s in (1, -1):
        def shape(p):
            a = s * (0.4 + t * half * (0.80 + 0.20 * p['w']))
            b = up - 1.4 * t - droop * t ** 2 + curl * t ** 4 + p['up'] * 0.75 * (1 - 0.6 * t) + p['smile'] * (t ** 2 * 0.75 - 0.35)
            d = near((0, me().mouth), a, b)
            return sweep(on_head(d, 0.0085 + p['push'] * (1 - t)), w, w * 0.8, d, 5)
        q = shape(REST)
        c = np.clip(col * (0.82 + 0.34 * np.linspace(0, 1, 6))[:, None, None] * np.ones((6, 5, 1)), 0, 1)
        clay.grid(q, paint(c, q, 63 + s), 'head', CLAY, {m: shape({**REST, **p}) for m, p in MOUTHS.items()})


def laughter(clay, look, folds=1.0):
    """The lines that much laughing leaves: at the corners of the eyes, and from the nose round the mouth."""
    clay.part, clay.space = 'lines', me().skullward
    tone = np.clip(mix(look['skin'], look['blush'], 0.45) * 0.62, 0, 1)
    yaw, pitch = me().eye
    wide = np.array([0.0006, 0.0024, 0.0026, 0.0006])
    for s in (1, -1):
        for up, far in ((3.6, 6.0), (0.2, 6.6), (-3.2, 5.6)):
            t = np.linspace(0, 1, 4)
            d = aim(s * (yaw + me().eye_size[0] + 2.2 + far * t), pitch - 0.8 + up * (0.55 + 0.75 * t) + 1.2 * np.sin(math.pi * t))
            clay.grid(sweep(on_head(d, 0.0008), wide, wide * 0.7, d, 4), tone, 'head')

        def fold(p):
            k = np.linspace(0, 1, 5)
            a = s * (9.0 + 9.5 * k ** 0.8 + 5 * (p['w'] - 1))
            b = 9.0 - 9.5 * k ** 1.7 + 0.25 * p['smile'] - 0.2 * p['jaw']
            d = near((0, me().mouth), a, b)
            w = np.array([0.0006, 0.0024, 0.0030, 0.0024, 0.0006]) * folds
            return sweep(on_head(d, 0.0008 + cheeks(d, p)), w, w * 0.7, d, 4)
        clay.grid(fold(REST), tone, 'head', CLAY, {m: fold({**REST, **k}) for m, k in MOUTHS.items()})


def goggles(clay, center, half, high, col, glass=('#5FBFC4', '#D9F4F0'), lift=0.05, n=9):
    """Two round glasses on a hat."""
    clay.part, clay.space = 'hat', me().skullward
    for s in (1, -1):
        c = (s * center[0], center[1])
        t = np.arange(n) / n * 2 * math.pi
        a, b = np.cos(t) * half, np.sin(t) * high
        d = near(c, a, b)
        rows = np.array([on_head(near(c, a * k, b * k), lift + z) for k, z in ((1.12, -0.022), (1.10, 0.006), (0.86, 0.010), (0.82, 0.002))])
        clay.grid(rows, paint(col, rows, 101), 'head', METAL)
        g = np.array([on_head(near(c, a * k, b * k), lift + z) for k, z in ((0.84, 0.003), (0.0, 0.008))])
        clay.grid(g, np.array([[rgb(glass[0])] * n, [rgb(glass[1])] * n]), 'head', GLASS, facing=aim(*c), ao=1.0)


# In the hand -------------------------------------------------------------------------------------------

def lantern(clay):
    """A small storm lantern; its flame shines in the evening."""
    clay.part, clay.space = 'prop', me().carried
    n = 7
    t = np.arange(n) / n * 2 * math.pi + 0.2
    top = GRIP + np.array([0, -0.052, 0])
    sea, light = rgb('#1FA6A0'), rgb('#FFD98A')
    rows = [(0.004, 0.0, sea), (-0.004, 0.018, sea), (-0.014, 0.040, sea), (-0.018, 0.036, sea * 0.7), (-0.018, 0.0275, sea * 0.7)]
    lit = [(-0.018, 0.0275, light), (-0.045, 0.0320, light * 1.1), (-0.070, 0.0290, light)]
    foot = [(-0.070, 0.0290, sea * 0.7), (-0.070, 0.0390, sea), (-0.084, 0.0420, sea), (-0.084, 0.0, sea * 0.6)]
    for part, kind, glow in ((rows, METAL, 0), (lit, GLASS, 1), (foot, METAL, 0)):
        q = np.array([top + np.stack([np.cos(t) * r, np.full(n, y), np.sin(t) * r], -1) for y, r, _ in part])
        clay.grid(q, paint(np.array([np.tile(c, (n, 1)) for *_, c in part]), q, 110), 'prop', kind, glow=glow)
    a = np.linspace(0, math.pi, 5)
    p = top + np.stack([np.zeros(5), np.sin(a) * 0.052, np.cos(a) * 0.030], -1)
    h = sweep(p, np.full(5, 0.0036), np.full(5, 0.0036), [1, 0, 0], 3)
    clay.grid(h, rgb('#C9C3D3'), 'prop', METAL)


def satchel(clay):
    """A school bag of leather, held by its handle."""
    clay.part, clay.space = 'prop', me().carried
    n = pick(10, 14)
    t = np.arange(n) / n * 2 * math.pi + math.pi / n
    tan, dark, sun = rgb('#B5713C'), rgb('#7C4524'), rgb('#FFC247')
    k = (np.abs(np.cos(t)) ** 5 + np.abs(np.sin(t)) ** 5) ** (-1 / 5)
    top = GRIP + np.array([0.006, -0.036, 0])
    rows = [(0.0, 0.0, 0.0, dark), (0.0, 0.017, 0.060, dark), (-0.006, 0.0215, 0.066, dark), (-0.048, 0.0235, 0.067, dark), (-0.048, 0.0205, 0.064, tan), (-0.090, 0.0215, 0.064, tan), (-0.099, 0.0165, 0.058, tan), (-0.099, 0.0, 0.0, tan)]
    q = np.array([top + np.stack([np.cos(t) * k * x, np.full(n, y), np.sin(t) * k * z], -1) for y, x, z, _ in rows])
    clay.grid(q, paint(np.array([np.tile(c, (n, 1)) for *_, c in rows]), q, 112), 'prop')
    for z in (-0.034, 0.034):
        strap = np.array([top + np.array([[0.0245, y, z - 0.007], [0.0265, y, z - 0.004], [0.0265, y, z + 0.004], [0.0245, y, z + 0.007]]) for y in (-0.030, -0.070)])
        clay.grid(strap, tan * 1.15, 'prop', round_u=False, facing=(1, 0, 0))
        clay.grid(ball(top + np.array([0.0265, -0.056, z]), (0.005, 0.0085, 0.0085), 6, 4), sun, 'prop', METAL)
    a = np.linspace(0, math.pi, 5)
    p = top + np.stack([np.zeros(5), np.sin(a) * 0.036, np.cos(a) * 0.026], -1)
    clay.grid(sweep(p, np.full(5, 0.0055), np.full(5, 0.0045), [1, 0, 0], pick(4, 5)), dark, 'prop')


def score(clay):
    """Sheets of music, rolled up and tied."""
    clay.part, clay.space = 'prop', me().carried
    n = pick(8, 12)
    t = np.arange(n) / n * 2 * math.pi
    paper, coral = rgb('#FFF4DC'), rgb('#FF6B4A')
    rows = [(0.090, 0.004, paper * 0.55), (0.096, 0.014, paper), (0.094, 0.0165, paper), (0.012, 0.0165, paper), (0.012, 0.0190, coral), (-0.004, 0.0190, coral), (-0.004, 0.0165, paper), (-0.094, 0.0165, paper), (-0.096, 0.014, paper), (-0.090, 0.004, paper * 0.55)]
    way = unit(np.array([0.05, -0.35, 1.0]))
    f = frame(way, [0, 1, 0])
    q = np.array([GRIP + way * z + np.outer(np.cos(t) * r, f[:, 0]) + np.outer(np.sin(t) * r, f[:, 1]) for z, r, _ in rows])
    clay.grid(q, paint(np.array([np.tile(c, (n, 1)) for *_, c in rows]), q, 113), 'prop')


def fish(clay):
    """A fish held by the tail."""
    clay.part, clay.space = 'prop', me().carried
    back, belly, fin = rgb('#3E6C96'), rgb('#DCE6EE'), rgb('#6E93B8')
    y = np.array([0.030, 0.012, -0.004, -0.030, -0.075, -0.120, -0.150, -0.166])
    wide = np.array([0.004, 0.006, 0.008, 0.017, 0.026, 0.024, 0.014, 0.0])
    deep = np.array([0.012, 0.010, 0.009, 0.026, 0.042, 0.038, 0.022, 0.0])
    n = pick(7, 8)
    t = np.arange(n) / n * 2 * math.pi
    bend = 0.012 * np.sin((y + 0.02) * 22)
    q = np.array([GRIP + np.stack([np.cos(t) * w + b, np.full(n, h), np.sin(t) * d], -1) for h, w, d, b in zip(y, wide, deep, bend)])
    c = mix(belly, back, ramp(np.sin(t), -0.25, 0.25))[None] * np.ones(q.shape)
    clay.grid(q, paint(c, q, 115), 'prop', GLASS)
    for z0, z1, h0, h1 in ((0.034, 0.066, -0.055, -0.088), (-0.036, -0.056, -0.060, -0.080)):
        tri = GRIP + np.array([[0.004, h0, z0], [0.004, h1 - 0.02, z0], [0.004, h1 + 0.024, z1], [-0.004, h0, z0], [-0.004, h1 - 0.02, z0], [-0.004, h1 + 0.024, z1]])
        clay.add(tri[:3], [(0, 1, 2)], fin, 'prop', GLASS, facing=(1, 0, 0))
        clay.add(tri[3:], [(0, 1, 2)], fin, 'prop', GLASS, facing=(-1, 0, 0))
    for s in (1, -1):
        e = ball(GRIP + np.array([s * 0.0165 - 0.006, -0.140, 0.008]), (0.005, 0.0065, 0.0065), 5, 4)
        clay.grid(e, rgb('#1A1420'), 'prop', GLASS)
