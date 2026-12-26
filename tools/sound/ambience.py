# SPDX-License-Identifier: Apache-2.0
"""The harbour without music. Everything wraps round the end of its loop."""
import numpy as np

from dsp import FS, Loop, band, bell, curves, drift, fade, high_cut, hz, in_room, low_cut, seconds, shape, smooth, times, wrap_noise
from instruments import bubble


def _wind(rng, n, gusts, bright):
    """Three colours of air whose balance moves with the gusts."""
    t = np.arange(n) / n
    g = np.zeros(n)
    for k, a in gusts:
        g += a * np.sin(2 * np.pi * (k * t + rng.random()))
    g = (g - g.min()) / (g.max() - g.min())
    deep = wrap_noise(rng, n, curves(low_cut(60), high_cut(180, 1)))
    # The note of the wind wanders between three pitches.
    mid = np.zeros(n)
    for i, f0 in enumerate((290, 430, 620)):
        near = np.exp(-((g + 0.12 * drift(rng, n, .5, True) - i * 0.42) / 0.34) ** 2)
        mid += near * wrap_noise(rng, n, curves(bell(f0, 22, .5), high_cut(1200, 1.2), low_cut(120)))
    high = wrap_noise(rng, n, curves(bell(1100, 20, .6), high_cut(2600, 1.5), low_cut(400)))
    return 0.35 * deep * (0.6 + 0.4 * g) + 0.55 * mid * (0.35 + 0.65 * g) + bright * high * g ** 2


def _wave(rng, length, weight, stone):
    """Water comes, slaps a wall, and runs out of the gaps between the stones."""
    n = seconds(length)
    u = np.arange(n) / n
    come = np.clip(u / 0.34, 0, 1)
    env = np.where(u < 0.34, come ** 2.4, np.exp(-(u - 0.34) * 5.2)) * np.clip((1 - u) / .25, 0, 1)
    low = band(rng.standard_normal(n), 120, 520, 1)
    top = band(rng.standard_normal(n), 500, 2600, 1)
    x = env * (1.0 * low + 0.55 * top * np.clip(env * 1.2, 0, 1)) * (1 + 0.25 * drift(rng, n, 9))
    out = np.zeros(n + FS)
    out[:n] = x
    hit = int(n * 0.33)
    clop = np.exp(-times(seconds(.5)) / .07)
    for f, g in ((165, .5), (242, .32), (371, .18)):
        out[hit:hit + len(clop)] += stone * g * fade(np.sin(2 * np.pi * f * rng.uniform(.95, 1.05) * times(len(clop))) * clop, .02, .1)
    for _ in range(int(26 * weight * length)):
        s = hit + int(rng.exponential(0.22) * n * .8)
        f = np.exp(rng.uniform(np.log(320), np.log(1500)))
        b = bubble(f, rng.uniform(.4, 1.6), rng.uniform(.010, .034) * (600 / f) ** .3, rng)
        if s + len(b) < len(out):
            out[s:s + len(b)] += b * .13 * rng.random() ** 1.5 * np.exp(-(s - hit) / n * 2.2)
    return out * weight


def grey(seed=21):
    """24 s, mono: soft wind and slow water against stone."""
    rng = np.random.default_rng(seed)
    n = 24 * FS
    out = Loop(n, 1)
    out.x[0] += _wind(rng, n, [(1, .6), (2, .8), (3, .5), (5, .3)], .10) * .34
    t = 0.4
    for length, weight, stone in ((6.2, 1.0, .5), (5.4, .72, .3), (6.6, 1.1, .6), (5.8, .8, .35)):
        out.put(_wave(rng, length, weight, stone), t * FS, .78)
        out.put(_wave(rng, length * .6, weight * .35, .15), (t + length * .55) * FS, .78)
        t += length - .02
    x = shape(out.x, curves(low_cut(70), high_cut(5200, 1.2)))
    return in_room(x, .12)


def _gull(rng, f, length, power):
    """One cry: up quickly, then a long fall, with a rough edge."""
    n = seconds(length)
    u = np.arange(n) / n
    curve = np.interp(u, [0, .12, .3, .75, 1], [.78, 1.12, 1.16, .92, .74])
    phase = 2 * np.pi * np.cumsum(f * curve * (1 + .012 * drift(rng, n, 30))) / FS
    x = sum(g * np.sin(h * phase + h) for h, g in ((1, .8), (2, 1.0), (3, .55), (4, .22), (5, .08)))
    rough = 1 + .22 * np.sin(2 * np.pi * np.cumsum(55 + 12 * u) / FS)
    env = np.interp(u, [0, .1, .4, .8, 1], [0, 1, .85, .45, 0])
    return fade(x * rough * smooth(env, .02), .01, .05) * power


def _clink(rng, f, power):
    """A steel shackle against a hollow mast."""
    n = seconds(1.0)
    t = times(n)
    x = np.zeros(n)
    for ratio, tau, g in ((1, .20, 1), (1.503, .15, .5), (2.32, .09, .4), (2.94, .06, .22), (.41, .10, .35)):
        x += g * np.sin(2 * np.pi * f * ratio * t + rng.uniform(0, 6)) * np.exp(-t / tau)
    return fade(x, .0015, .2) * power


def _murmur(rng, length, f0, quick):
    """Somebody talks at the other end of the quay: a voice with no words in it."""
    n = seconds(length)
    k = max(3, int(length * quick))
    knots = np.linspace(0, n - 1, k)
    # Lowest two resonances of a mouth for a, e, i, o, u.
    mouth = np.array([(730, 1250), (480, 1900), (300, 2200), (500, 900), (340, 780)])[rng.integers(0, 5, k)]
    at = np.arange(n)
    f1, f2 = (smooth(np.interp(at, knots, mouth[:, i]), .05) for i in range(2))
    tune = f0 * 2 ** (np.interp(at, knots, rng.normal(0, 1.6, k)) / 12 - 3 * at / n / 12)
    phase = 2 * np.pi * np.cumsum(smooth(tune, .06)) / FS
    x = np.zeros(n)
    for h in range(1, int(2600 / f0)):
        f = h * tune
        gain = 1 / (1 + ((f - f1) / 110) ** 2) + .5 / (1 + ((f - f2) / 170) ** 2) + .02
        x += gain * h ** -.5 * np.sin(h * phase + h * h)
    beat = np.abs(np.sin(np.pi * at / n * k + rng.random())) ** .7 * np.interp(at, knots, rng.uniform(.35, 1, k))
    return fade(x * smooth(beat, .03), .08, .15)


def _tram_bell(rng, f=hz(81)):
    """Two strokes of the foot bell, streets away."""
    n = seconds(3.0)
    out = np.zeros(n)
    for s, v in ((0, 1.0), (.27, .8)):
        i = seconds(s)
        t = times(n - i)
        for ratio, tau, g in ((.5, .8, .25), (1, .75, 1), (1.0025, .6, .5), (2.01, .35, .35), (2.76, .2, .22), (4.1, .1, .07)):
            out[i:] += v * g * np.sin(2 * np.pi * f * ratio * t + rng.uniform(0, 1)) * np.exp(-t / tau)
    return fade(out, .003, .5)


def life(seed=22):
    """40 s, mono: light waves, rigging, gulls, voices, a tram."""
    rng = np.random.default_rng(seed)
    n = 40 * FS
    near, far = Loop(n, 1), Loop(n, 1)
    near.x[0] += _wind(rng, n, [(2, .7), (3, .6), (5, .5), (7, .3)], .07) * .15
    t = 0.2
    while t < 39:
        length = rng.uniform(2.9, 4.3)
        near.put(_wave(rng, length, rng.uniform(.4, .75), .12), t * FS, .62)
        t += length * .78
    for s, power, f, count in ((3.6, .8, 780, 4), (13.4, .45, 690, 3), (24.8, 1.0, 830, 5), (34.2, .5, 720, 3)):
        for i in range(count):
            long = (.55 if i == 0 else .34) * rng.uniform(.9, 1.1)
            far.put(_gull(rng, f * rng.uniform(.96, 1.05) * (1 - .015 * i), long, power * (1 - .13 * i)), s * FS, .062)
            s += long + rng.uniform(.10, .19)
    for s, count, f in ((1.4, 3, 1720), (8.1, 4, 1960), (11.0, 2, 1720), (17.3, 5, 1960), (21.9, 3, 1720), (28.6, 4, 1960),
                        (32.0, 2, 1720), (37.2, 3, 1960)):
        for i in range(count):
            near.put(_clink(rng, f * rng.uniform(.99, 1.01), rng.uniform(.35, 1)), s * FS, .040)
            s += rng.uniform(.22, .62)
    for s, long, f0 in ((6.0, 2.1, 118), (8.5, 1.3, 205), (15.6, 2.6, 124), (18.5, 1.7, 198), (19.9, 1.2, 122),
                        (29.7, 2.0, 210), (31.9, 2.3, 116), (37.9, 1.6, 190)):
        far.put(_murmur(rng, long, f0, 5), s * FS, .085)
    far.put(_tram_bell(rng), 21.0 * FS, .075)
    far.x = shape(far.x, curves(high_cut(2600, 1), low_cut(180, 1)))
    x = near.x + in_room(far.x, .9)
    return in_room(shape(x, curves(low_cut(80), high_cut(6500, 1.2))), .06)
