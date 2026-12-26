# SPDX-License-Identifier: Apache-2.0
"""The vocabulary of the small things: everything a word can name is put together from these pieces.

Z is up and the front looks to -Y. Any size will do while drawing, things are brought to one size at the end.
"""
import math
import zlib
from contextlib import contextmanager

import numpy as np
from mathutils import Vector
from mathutils.geometry import tessellate_polygon

from kit import BLUE, CHALK, CLAY, CORAL, DEEP, GLASS, GLAZE, LEAF, METAL, NAVY, PLUM, SAND, SEA, SUNNY, TERRA, TIMBER, WOOD  # noqa: F401
from kit import Geo, lin, mix

PI = math.pi
RED, GREEN, BROWN, CREAM, CRUST = "#D63F2E", "#5B8A3C", "#5A3422", "#FFE9C4", "#C98545"
PINK, ICE, WATER, STEEL, INK = "#F08C96", "#CFE8EA", "#3F9FD0", "#B4B9C9", "#2A3160"
PALE, STONE, GOLD, WHITE = "#EFE0C4", "#A9A4B4", "#E3A32F", "#FFF9EC"

THINGS = {}


def thing(*names):
    """Marks a function that draws the thing of these names."""
    def keep(f):
        for n in names:
            assert n not in THINGS, n
            THINGS[n] = f
        return f
    return keep


# Outlines in a plane, against the clock -----------------------------------------------------------------

def circle(r, n=14, x=0, y=0, ry=None, a0=0.0):
    return [(x + r * math.cos(a0 + 2 * PI * i / n), y + (ry or r) * math.sin(a0 + 2 * PI * i / n)) for i in range(n)]


def rect(w, h, r=0.0, x=0, y=0, k=3):
    """A rectangle round its middle, with round corners."""
    if not r:
        return [(x - w / 2, y - h / 2), (x + w / 2, y - h / 2), (x + w / 2, y + h / 2), (x - w / 2, y + h / 2)]
    out = []
    for cx, cy, a in ((1, -1, -PI / 2), (1, 1, 0), (-1, 1, PI / 2), (-1, -1, PI)):
        for i in range(k):
            t = a + PI / 2 * i / (k - 1)
            out.append((x + cx * (w / 2 - r) + r * math.cos(t), y + cy * (h / 2 - r) + r * math.sin(t)))
    return out


def star(big, small, k=5, x=0, y=0, a0=PI / 2):
    return [(x + (small if i % 2 else big) * math.cos(a0 + PI * i / k), y + (small if i % 2 else big) * math.sin(a0 + PI * i / k)) for i in range(2 * k)]


def cross(w, t, x=0, y=0):
    a, b = w / 2, t / 2
    return [(x + p, y + q) for p, q in ((-b, -a), (b, -a), (b, -b), (a, -b), (a, b), (b, b), (b, a), (-b, a), (-b, b), (-a, b), (-a, -b), (-b, -b))]


def heart(w, x=0, y=0, n=20):
    """An outline w wide, with its middle at x, y."""
    out = []
    for i in range(n):
        t = 2 * PI * i / n
        out.append((x + w * 0.5 * math.sin(t) ** 3, y + w * (0.4063 * math.cos(t) - 0.1563 * math.cos(2 * t) - 0.0625 * math.cos(3 * t) - 0.0313 * math.cos(4 * t) + 0.05)))
    return out[::-1]


def fish_mark(w, x=0, y=0):
    """The outline of a fish that swims to the left."""
    pts = [(-0.10 + 0.40 * math.cos(a), 0.24 * math.sin(a)) for a in np.linspace(0.42, 2 * PI - 0.42, 13)] + [(0.5, -0.24), (0.42, 0.0), (0.5, 0.24)]
    return [(x + w * p, y + w * q) for p, q in pts]


def arc(x, z, r, a0, a1, n=8, y=0.0, rz=None):
    """Points of a bow that faces the viewer, for handles and wires. Angles in turns of 360."""
    return [(x + r * math.cos(math.radians(a)), y, z + (rz or r) * math.sin(math.radians(a))) for a in np.linspace(a0, a1, n)]


def smooth(points, n):
    """n points on a soft line through the given ones."""
    p = np.asarray(points, float)
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for t in np.linspace(0, len(p) - 1, n):
        i = min(int(t), len(p) - 2)
        f = t - i
        a, b, c, d = q[i:i + 4]
        out.append(tuple(0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f ** 2 + (3 * b - a - 3 * c + d) * f ** 3)))
    return out


class Thing(Geo):
    def __init__(self, name):
        super().__init__(name, zlib.crc32(name.encode()) % 9973)
        self.kept = set()

    @contextmanager
    def firm(self):
        """What is drawn inside keeps all its points when the thing is thinned: thin bent wires, twists."""
        first = len(self.v)
        yield self
        self.kept |= set(range(first, len(self.v)))

    # Solids

    def b(self, x, y, z, w, d, h, color, r=0.03, **kw):
        """A box by the middle of its foot."""
        self.box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z, z + h, color, r=r, **kw)

    def ball(self, x, y, z, r, color, n=10, rings=6, rough=0.03, rx=0, ry=0, rz=0, **kw):
        with self.at(x, y, z, rx, ry, rz):
            self.blob(r, color, rings=rings, n=n, rough=rough, seed=self.rng.randrange(99), **kw)

    def rod(self, points, r, color, n=6, **kw):
        self.tube(points, r, color, n=n, **kw)

    def cyl(self, x, y, z, r, h, color, n=12, top=None, bev=0.02, **kw):
        """A drum by the middle of its foot. top: radius above."""
        t = r if top is None else top
        with self.at(x, y, z):
            self.lathe([(r - bev, 0), (r, bev), (t, h - bev), (t - bev, h)], color, n=n, **kw)

    @contextmanager
    def facing(self, x=0, y=0, z=0, rz=0):
        """What is turned round Z inside looks to the viewer; Y inside is up."""
        with self.at(x, y, z, rz=rz):
            with self.at(rx=PI / 2):
                yield self

    @contextmanager
    def aside(self, x=0, y=0, z=0):
        """What is turned round Z inside lies along X."""
        with self.at(x, y, z, ry=PI / 2):
            yield self

    @contextmanager
    def lean(self, degrees=20, x=0, y=0, z=0, rz=0):
        """Leaning back from the viewer."""
        with self.at(x, y, z, rz=rz):
            with self.at(rx=-math.radians(degrees)):
                yield self

    def _slab(self, pts, lo, hi, color, place, bev, side, back, kw):
        p = np.asarray(pts, float)
        area = np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])
        if area < 0:
            p = p[::-1]
        n = len(p)
        e = np.roll(p, -1, 0) - p
        e = e / np.maximum(np.linalg.norm(e, axis=1), 1e-9)[:, None]
        out = np.stack([e[:, 1], -e[:, 0]], 1)
        m = out + np.roll(out, 1, 0)
        m = m / np.maximum(np.sum(m * m, 1), 0.35)[:, None] * 2
        small = p - m * bev
        tri = [list(t) for t in tessellate_polygon([[Vector((*q, 0)) for q in small]])]
        look = np.asarray(place(0, 0, 1)) - np.asarray(place(0, 0, 0))
        self.add([place(*q, hi) for q in small], tri, color, face=tuple(look), **kw)
        if back:
            self.add([place(*q, lo) for q in p], tri, color if side is None else side, face=tuple(-look), **kw)
        rows = [place(*q, hi) for q in small] + [place(*q, hi - bev) for q in p] + [place(*q, lo) for q in p]
        quads = [[(k + 1) * n + i, (k + 1) * n + (i + 1) % n, k * n + (i + 1) % n, k * n + i] for k in range(2) for i in range(n)]
        self.add(rows, quads, color if side is None else side, **kw)

    def plate(self, pts, front, back, color, bev=0.012, side=None, hidden=False, **kw):
        """An outline in x and z, cut from a board that reaches from y=front to y=back."""
        self._slab(pts, -back, -front, color, lambda u, v, w: (u, -w, v), bev, side, not hidden, kw)

    def deck(self, pts, low, high, color, bev=0.012, side=None, hidden=False, **kw):
        """An outline in x and y, from z=low to z=high."""
        self._slab(pts, low, high, color, lambda u, v, w: (u, v, w), bev, side, not hidden, kw)

    def disc(self, x, z, y, r, color, thick=0.02, n=12, **kw):
        self.plate(circle(r, n, x, z), y, y + thick, color, bev=min(0.01, thick / 2), hidden=True, **kw)

    def lines(self, x, z, y, wide, color, gap=0.09, h=0.026, left=True):
        """Lines of writing nobody can read. wide: one length for each line."""
        for i, w in enumerate(wide):
            cx = x + w / 2 if left else x
            self.plate(rect(w, h, 0, cx, z - i * gap), y, y + 0.012, color, bev=0.004, hidden=True)

    def cone(self, x, y, z, r, h, color, n=10, tip=0.0, **kw):
        with self.at(x, y, z):
            self.lathe([(r, 0), (tip, h)], color, n=n, **kw)

    # Paint and light

    def shaded(self, first, paint):
        """Paints all points drawn since `first` anew: paint(points, colours) gives the colours."""
        for i in range(first, len(self.v)):
            self.c[i] = np.clip(paint(self.v[i], self.c[i]), 0, 1)

    def gleam(self, profile, turn, wide, low, high, color=WHITE, out=0.009, glow=0.0):
        """Light on the side of something turned, as a painter puts it: a stroke that is thin at both ends.
        turn: degrees, 0 is the front, less is further left."""
        r, z = (np.array(q, float) for q in zip(*profile))
        up = np.linspace(0, 1, 7)
        v = []
        for t in up:
            h = low + (high - low) * t
            half = math.radians(wide) / 2 * math.sin(PI * (0.06 + 0.88 * t)) ** 0.6
            for a in (-half, 0, half):
                q = math.radians(turn - 90) + a
                d = float(np.interp(h, z, r)) + out
                v.append((d * math.cos(q), d * math.sin(q), h))
        f = [[i * 3 + j, i * 3 + j + 1, i * 3 + j + 4, i * 3 + j + 3] for i in range(6) for j in range(2)]
        a = math.radians(turn)
        with self.firm():
            self.add(v, f, color, kind=GLASS, glow=glow, face=(math.sin(a), -math.cos(a), 0))

    # Pieces that come back

    def leaf(self, x, y, z, long, wide, color=GREEN, rx=0, ry=0, rz=0, **kw):
        """A thick leaf that starts here and points up before it is turned."""
        with self.at(x, y, z, rx, ry, rz):
            with self.at(z=long / 2):
                self.blob((wide / 2, wide * 0.16, long / 2), color, rings=4, n=6, rough=0.02, **kw)

    def wheel(self, x, y, z, r, wide=0.1, tyre=INK, hub=STEEL, n=12):
        with self.facing(x, y, z):
            self.lathe([(r * 0.8, -wide / 2), (r, -wide / 2 + 0.02), (r, wide / 2 - 0.02), (r * 0.8, wide / 2), (r * 0.62, wide / 2 - 0.015)], tyre, n=n, caps=False)
            self.lathe([(r * 0.66, wide / 2 - 0.03), (r * 0.45, wide / 2 - 0.01), (r * 0.18, wide / 2 + 0.02), (0, wide / 2 + 0.025)], hub, n=n, caps=False, kind=METAL)

    def base(self, r=0.36, h=0.07, color=TIMBER, n=16):
        """The round foot of what cannot stand."""
        self.lathe([(r, 0), (r, h * 0.6), (r * 0.94, h)], color, n=n, caps=True, kind=WOOD, relief="woodx")

    def easel(self, w=0.7, color=TIMBER):
        """A ledge that holds a flat thing up."""
        self.b(0, -0.02, 0, w, 0.22, 0.06, color, r=0.02, kind=WOOD, relief="woodx")
        self.b(0, -0.10, 0.05, w, 0.05, 0.05, color, r=0.015, kind=WOOD, relief="woodx")

    def steam(self, x, y, z, h=0.35, r=0.022):
        """Steam as an animator makes it: a curl of pale clay."""
        with self.firm():
            self.rod(smooth([(x, y, z), (x + 0.05, y, z + h * 0.3), (x - 0.04, y, z + h * 0.65), (x + 0.03, y, z + h)], 9), [r * k for k in (0.4, 0.85, 1.1, 1.15, 1.1, 1.0, 0.8, 0.5, 0.1)], "#EDEAF0", n=4, caps=False)

    def bowl(self, r, h, color, inside=None, lip=None, n=24, fill=None, level=0.8, **kw):
        """An open bowl. fill: the colour of what is in it."""
        c = inside or color
        prof = [(r * 0.42, 0), (r * 0.46, h * 0.08), (r * 0.80, h * 0.42), (r, h), (r * 0.94, h * 1.03), (r * (0.62 + 0.3 * level), h * level), (0, h * level * (1 if fill else 0.55))]
        cols = [color, color, color, lip or color, c, fill or c]
        self.lathe(prof, cols, n=n, caps=False, kind=GLAZE, **kw)

    def dish(self, r, color=CHALK, ry=None, n=26, rim=None):
        with self.at(s=(1, (ry or r) / r, 1)):
            self.lathe([(r * 0.6, 0), (r * 0.7, 0.02), (r, 0.075), (r * 0.97, 0.095), (r * 0.7, 0.05), (0, 0.045)], [color, color, rim or color, color, color], n=n, caps=False, kind=GLAZE)

    def flat_eye(self, x, y, z, r, rz=0):
        self.ball(x, y, z, (r, r * 0.6, r * 1.15), WHITE, n=8, rings=4, rough=0, rz=rz)
        k = 0.55
        self.ball(x + math.sin(rz) * r * 0.45, y - math.cos(rz) * r * 0.45, z, (r * k, r * 0.35, r * k * 1.1), NAVY, n=7, rings=3, rough=0, rz=rz)

    def bead(self, x, y, z, r, color=NAVY):
        self.ball(x, y, z, r, color, n=6, rings=4, rough=0, kind=GLAZE)

    def pulse(self, x, z, y, w, color=WHITE, r=0.012):
        """The line of a heartbeat, for whatever has to do with a doctor."""
        p = ((-0.5, 0), (-0.22, 0), (-0.12, 0.17), (0.04, -0.20), (0.16, 0.09), (0.24, 0), (0.5, 0))
        self.rod([(x + a * w, y, z + b * w) for a, b in p], r, color, n=4)

    # Buildings

    def walls(self, w, d, h, color, r=0.03, z=0, x=0, y=0):
        self.b(x, y, z, w, d, h, color, r=r, relief="plaster")

    def gable(self, w, d, z, h, color, wall=None, out=0.07, thick=0.06, x=0, y=0):
        """A roof whose ridge runs from front to back, over walls w wide."""
        a = w / 2 + out
        s = h / (w / 2)
        if wall is not None:
            self.plate([(x - w / 2 + 0.01, z - 0.02), (x + w / 2 - 0.01, z - 0.02), (x, z + h - 0.02)], y - d / 2, y + d / 2, wall, bev=0.01)
        low = z - out * s
        self.plate([(x - a, low), (x, z + h), (x + a, low), (x + a, low + thick), (x, z + h + thick * 1.35), (x - a, low + thick)], y - d / 2 - out, y + d / 2 + out, color, bev=0.015)

    def long_roof(self, w, d, z, h, color, wall=None, out=0.07, thick=0.06, x=0, y=0):
        """A roof whose ridge runs from left to right."""
        with self.at(x, y, 0, rz=PI / 2):
            self.gable(d, w, z, h, color, wall, out, thick)

    def pane(self, x, y, z, w, h, color="#7FC4D6", frame=CHALK, sill=True):
        self.b(x, y, z, w, 0.03, h, frame, r=0.01)
        self.b(x, y - 0.012, z + 0.02, w - 0.04, 0.02, h - 0.04, color, r=0.005, kind=GLASS, glow=0.5)
        if sill:
            self.b(x, y - 0.02, z - 0.02, w + 0.04, 0.06, 0.025, frame, r=0.008)

    def gate(self, x, y, z, w, h, color=SEA, arch=False):
        if arch:
            pts = [(x - w / 2, z), (x + w / 2, z)] + [(x + w / 2 * math.cos(a), z + h - w / 2 + w / 2 * math.sin(a)) for a in np.linspace(0, PI, 7)]
        else:
            pts = rect(w, h, 0, x, z + h / 2)
        self.plate(pts, y - 0.03, y + 0.01, color, kind=WOOD, hidden=True)
        self.bead(x + w * 0.3, y - 0.035, z + h * 0.45, 0.014, SUNNY)

    def awning(self, x, y, z, w, out, drop, colors=(CORAL, CHALK), k=6):
        """Striped cloth over a front, with a scalloped edge."""
        for i in range(k):
            a, e = x - w / 2 + w * i / k, x - w / 2 + w * (i + 1) / k
            m = (a + e) / 2
            v = [(a, y, z), (e, y, z), (e, y - out, z - drop), (a, y - out, z - drop), (e - 0.01, y - out, z - drop - 0.05), (m, y - out, z - drop - 0.08), (a + 0.01, y - out, z - drop - 0.05)]
            f = [[0, 3, 2, 1], [3, 6, 5], [3, 5, 2], [2, 5, 4]]
            self.add(v, f, colors[i % len(colors)], face=None)
            low = [(p[0], p[1] + 0.012, p[2] - 0.02) for p in v]
            self.add(low, [q[::-1] for q in f], mix(colors[i % len(colors)], NAVY, 0.25))

    def column(self, x, y, z, h, r=0.05, color=CHALK):
        with self.at(x, y, z):
            self.lathe([(r * 1.4, 0), (r * 1.4, h * 0.06), (r, h * 0.1), (r * 0.85, h * 0.9), (r * 1.4, h * 0.94), (r * 1.4, h)], color, n=8, caps=False)

    def tree(self, x, y, z, h, color=LEAF, trunk=TIMBER, n=9):
        self.rod([(x, y, z), (x, y, z + h * 0.45)], [h * 0.075, h * 0.05], trunk, n=5, caps=False)
        self.ball(x, y, z + h * 0.66, (h * 0.30, h * 0.30, h * 0.34), color, n=n, rings=5, rough=0.16, relief="leaf")

    def fir(self, x, y, z, h, color=GREEN):
        self.rod([(x, y, z), (x, y, z + h * 0.2)], h * 0.06, TIMBER, n=5, caps=False)
        with self.at(x, y, z):
            self.lathe([(h * 0.27, h * 0.16), (h * 0.12, h * 0.44), (h * 0.21, h * 0.42), (h * 0.08, h * 0.70), (h * 0.14, h * 0.68), (0, h)], color, n=8, caps=False, relief="leaf")

    def cloud(self, x, y, z, s, color="#E8ECF4"):
        for dx, dz, r in ((-0.30, 0.0, 0.20), (-0.08, 0.10, 0.27), (0.20, 0.05, 0.23), (0.38, -0.03, 0.15)):
            self.ball(x + dx * s, y + 0.02 * dx, z + dz * s, (r * s, r * s * 0.8, r * s * 0.88), color, n=9, rings=5, rough=0.05)

    def flag(self, x, y, z, h, color=CORAL):
        self.rod([(x, y, z), (x, y, z + h)], 0.012, TIMBER, n=5)
        self.plate([(x, z + h * 0.55), (x + h * 0.5, z + h * 0.62), (x + h * 0.5, z + h * 0.94), (x, z + h)], y - 0.012, y + 0.012, color, bev=0.004)


__all__ = [n for n in dir() if not n.startswith("_")]
