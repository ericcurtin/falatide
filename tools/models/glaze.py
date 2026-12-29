# SPDX-License-Identifier: Apache-2.0
"""Paints like a tile painter: washes of glaze that are darker where they pool, brush lines in cobalt, all on white.

Colours lie over each other like coloured glass. What stands before something else is first wiped free, as a painter leaves it
white. Beside the colours a height is kept, for the relief."""
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, zoom

COBALT, BLUE, PALE, OCHRE, CORAL, GREEN, LEAF, PLUM, TERRA, SAND, ROSE = (
    "#1B2F86", "#2F62C4", "#A9CBEF", "#F6B21F", "#EF6440", "#159C93", "#5E9A4A", "#6B3A6E", "#CC6A3E", "#F4DFAE", "#F3A98F")
WHITE = np.array([0.965, 0.955, 0.925])


def rgb(c):
    return np.array([int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)]) if isinstance(c, str) else np.asarray(c, float)


def curve(pts, closed=False, n=14):
    """A smooth line through the points."""
    p = np.asarray(pts, float)
    p = np.vstack([p[-1], p, p[0], p[1]]) if closed else np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    out = [0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3)
           for a, b, c, d in zip(p, p[1:], p[2:], p[3:])]
    return np.vstack(out + ([] if closed else [p[-2:-1]]))


def oval(x, y, a, b=None, turn=0.0, n=48, start=0.0, end=2 * np.pi):
    t = np.linspace(start, end, n, endpoint=end - start < 6.28)
    b = a if b is None else b
    u, v = a * np.cos(t), b * np.sin(t)
    return np.stack([x + u * np.cos(turn) - v * np.sin(turn), y + u * np.sin(turn) + v * np.cos(turn)], 1)


def box(x0, y0, x1, y1):
    return np.array([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], float)


class Painter:
    def __init__(self, wide, high, scale, seed=5):
        self.wide, self.high, self.s = wide, high, scale
        self.w, self.h = round(wide * scale), round(high * scale)
        self.ink = np.zeros((self.h, self.w, 3), np.float32)
        self.height = np.zeros((self.h, self.w), np.float32)
        # Only the brush lines: what a painter draws on the plaster first.
        self.lines = np.zeros((self.h, self.w), np.float32)
        self.moved = (1.0, np.zeros(2), np.zeros(2))
        self.rng = np.random.default_rng(seed)
        self.grain = sum(self.noise(k) * a for k, a in ((3, 0.5), (9, 0.3), (40, 0.2)))

    def noise(self, k):
        a = self.rng.normal(size=(round(self.high * k) + 3, round(self.wide * k) + 3))
        z = zoom(a, (self.h / (a.shape[0] - 2), self.w / (a.shape[1] - 2)), order=3)[:self.h, :self.w]
        return (z / z.std()).astype(np.float32)

    def mask(self, *shapes, soft=0.0):
        """Where the shapes are, with smooth edges, and the part of the picture it is in."""
        k, a, b = self.moved
        shapes = [(q - a) * k + b for q in shapes]
        pts = np.vstack(shapes)
        pad = 0.03 + 3 * soft
        x0, x1 = (int(np.clip(v * self.s, 0, self.w)) for v in (pts[:, 0].min() - pad, pts[:, 0].max() + pad))
        y0, y1 = (int(np.clip(self.h - v * self.s, 0, self.h)) for v in (pts[:, 1].max() + pad, pts[:, 1].min() - pad))
        if x1 - x0 < 2 or y1 - y0 < 2:
            return None, None
        im = Image.new("L", ((x1 - x0) * 3, (y1 - y0) * 3))
        d = ImageDraw.Draw(im)
        for p in shapes:
            d.polygon([((x * self.s - x0) * 3, (self.h - y * self.s - y0) * 3) for x, y in p], fill=255)
        m = np.asarray(im.resize((x1 - x0, y1 - y0), Image.BOX), np.float32) / 255
        return (gaussian_filter(m, soft * self.s) if soft else m), (slice(y0, y1), slice(x0, x1))

    def move(self, k=1.0, a=(0, 0), b=(0, 0)):
        """From now on everything is k times as large, and what was at a is at b."""
        self.moved = (k, np.asarray(a, float), np.asarray(b, float))

    def wash(self, shape, colour, deep=1.0, pool=0.5, soft=0.0, over=True, up=0.0, round_=0.03, fade=None, inside=None):
        """One field of glaze. over: what is under it is wiped away. up: how high it stands, round_: how round its edge is.
        fade: (from, to, share): it gets thinner between two points. inside: only where this shape is."""
        shapes = shape if isinstance(shape, list) else [shape]
        m, at = self.mask(*shapes, soft=soft)
        if m is None:
            return
        if inside is not None:
            k, there = self.mask(*(inside if isinstance(inside, list) else [inside]))
            full = np.zeros((self.h, self.w), np.float32)
            full[there] = k
            m = m * full[at]
        if over:
            self.ink[at] *= (1 - m)[..., None]
            self.height[at] *= 1 - m * (up > 0)
            self.lines[at] *= 1 - m
        near = gaussian_filter(m, 0.014 * self.s)
        d = m * (1 + pool * np.clip(m - near, 0, 1) * 2 + 0.13 * self.grain[at])
        if fade is not None:
            a, b, share = np.asarray(fade[0], float), np.asarray(fade[1], float), fade[2]
            y, x = np.mgrid[at]
            p = np.stack([x / self.s - a[0], (self.h - y) / self.s - a[1]], -1) @ (b - a) / ((b - a) ** 2).sum()
            d = d * (1 + (share - 1) * np.clip(p, 0, 1))
        self.ink[at] += (np.clip(d, 0, None) * deep)[..., None] * -np.log(np.clip(rgb(colour), 0.02, 0.995))
        if up:
            r = round_ * self.s
            self.height[at] += up * np.clip(2 * gaussian_filter(m, r) * m - 0.3 * m, 0, None)

    def line(self, pts, wide=0.008, colour=COBALT, deep=0.95, taper=0.7, smooth=True, up=0.0, closed=False, over=False):
        """A brush stroke: thinner at its ends, and never quite even."""
        p = curve(pts, closed) if smooth else np.asarray(pts, float)
        if closed and not smooth:
            p = np.vstack([p, p[0]])
        if not smooth:
            p = np.vstack([np.linspace(a, b, 8, endpoint=False) for a, b in zip(p, p[1:])] + [p[-1:]])
        t = np.linspace(0, 1, len(p))
        d = np.gradient(p, axis=0)
        d /= np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
        w = wide / 2 * (1 - taper * (np.abs(2 * t - 1) ** 3 if not closed else 0 * t))
        w = w * (1 + 0.16 * np.sin(t * self.rng.uniform(9, 17) + self.rng.uniform(0, 6)))
        n = np.stack([-d[:, 1], d[:, 0]], 1) * w[:, None]
        quads = [np.array([p[i] + n[i], p[i + 1] + n[i + 1], p[i + 1] - n[i + 1], p[i] - n[i]]) for i in range(len(p) - 1)]
        dots = [oval(*q, r, n=10) for q, r in zip(p[::2], w[::2])]
        m, at = self.mask(*quads, *dots)
        if m is None:
            return
        if over:
            self.ink[at] *= (1 - m)[..., None]
        if colour == COBALT and deep >= 0.65:
            self.lines[at] = np.maximum(self.lines[at], m)
        self.ink[at] += (m * deep * (1 + 0.16 * self.grain[at]))[..., None] * -np.log(np.clip(rgb(colour), 0.02, 0.995))
        if up:
            self.height[at] += up * m

    def drawn(self, shape, colour, wide=0.009, closed=True, ink=COBALT, **kw):
        """A field and its outline."""
        self.wash(shape, colour, **kw)
        self.line(shape, wide, ink, smooth=False, closed=closed, taper=0)

    def text(self, words, font, x, y, high, colour=COBALT, deep=1.0, up=0.0, most=None):
        """Letters around a middle."""
        from PIL import ImageFont
        f = ImageFont.truetype(font, round(high * self.s * 1.4))
        l, t, r, b = f.getbbox(words)
        if r - l > (most or self.wide) * 0.88 * self.s:
            f = ImageFont.truetype(font, int(f.size * (most or self.wide) * 0.88 * self.s / (r - l)))
            l, t, r, b = f.getbbox(words)
        im = Image.new("L", (r - l + 4, b - t + 4))
        ImageDraw.Draw(im).text((2 - l, 2 - t), words, 255, f)
        m = np.asarray(im, np.float32) / 255
        x0, y0 = round(x * self.s - m.shape[1] / 2), round(self.h - y * self.s - m.shape[0] / 2)
        at = (slice(y0, y0 + m.shape[0]), slice(x0, x0 + m.shape[1]))
        self.ink[at] += (m * deep)[..., None] * -np.log(np.clip(rgb(colour), 0.02, 0.995))
        self.height[at] += up * m
        self.lines[at] = np.maximum(self.lines[at], m)

    def picture(self):
        """Colours from 0 to 1, as on a screen."""
        spots = 0.012 * self.grain[..., None]
        return np.clip(WHITE * (1 - spots) * np.exp(-self.ink), 0, 1)
