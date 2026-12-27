# SPDX-License-Identifier: Apache-2.0
"""Shapes, paint, light and export for the miniature town. Runs inside Blender.

Work in metres with Z up and the viewer at -Y; the exporter turns everything to Y up. A Geo collects
shapes; each vertex keeps its paint, kind of surface and glow, each face a chart for the light map.
"""
import json
import math
import random
import struct
from contextlib import contextmanager

import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

CLAY, WOOD, GLAZE, GLASS, METAL = 0.0, 0.25, 0.5, 0.75, 1.0
# Stones worn smooth by many feet: the game lets what has just this value glint.
POLISHED = 0.375
# Relief that only the light map knows, by name.
RELIEF = ["clay", "plaster", "woodx", "woody", "woodz", "cobble", "leaf", "sand", "rock", "smooth", "mosaic", "setts"]

SUN_DIR = Vector((-0.55, -0.56, 0.62)).normalized()
SUN = (1.0, 0.90, 0.74)
SKY = (0.62, 0.74, 0.92)
SUN_LIGHT, SKY_LIGHT = 1.35, 0.46


def lin(h):
    """A linear colour from sRGB hex. What is linear already stays as it is."""
    if not isinstance(h, str):
        return np.asarray(h, float)
    h = h.lstrip("#")
    c = np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def mix(a, b, t):
    a, b = (lin(x) if isinstance(x, str) else np.asarray(x) for x in (a, b))
    return a + (b - a) * t


NAVY, CORAL, SUNNY, SEA, DEEP = "#1B2350", "#FF6B4A", "#FFC247", "#1FA6A0", "#0F6E78"
SAND, CHALK, BLUE, TERRA, LEAF = "#F3DFB4", "#FBF4E6", "#2F5FB3", "#D9774F", "#7FA650"
PLUM, TIMBER, STONES = "#7A3E6E", "#A8703F", "#CDBFAE"


# ---- noise -------------------------------------------------------------------------------------

def _hash(i, j, k, seed):
    n = (i * 374761393 + j * 668265263 + k * 2147483647 + seed * 1274126177) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 32767.5 - 1


def noise(p, scale=1.0, seed=0):
    """Smooth value noise from -1 to 1 at the points p (n, 3)."""
    p = np.asarray(p, float) * scale
    i = np.floor(p).astype(np.int64)
    f = p - i
    f = f * f * (3 - 2 * f)
    out = np.zeros(len(p))
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = (f[:, 0] if dx else 1 - f[:, 0]) * (f[:, 1] if dy else 1 - f[:, 1]) * (f[:, 2] if dz else 1 - f[:, 2])
                out += w * _hash(i[:, 0] + dx, i[:, 1] + dy, i[:, 2] + dz, seed)
    return out


def warp(p, big=0.028, small=0.007):
    """The unsteady hand: one field for a whole scene, so that what touches keeps touching."""
    p = np.asarray(p, float)
    q = p.copy()
    for a in range(3):
        q[:, a] += big * noise(p, 0.75, 11 + a) + small * noise(p, 3.1, 21 + a)
    return q


# ---- geometry ----------------------------------------------------------------------------------

class Geo:
    def __init__(self, name, seed=1):
        self.name = name
        self.rng = random.Random(seed)
        self.v, self.c, self.kind, self.glow, self.edge = [], [], [], [], []
        self.f, self.relief, self.chart, self.uv, self.group = [], [], [], [], []
        self.n = 0
        self.charts = 0
        self.m = Matrix()
        self.zone = 0
        # Faces made while this is set stay in the file even if no sampled ray finds them, as behind narrow joints.
        self.forced, self.always = False, set()
        # The same for faces that show as mere slits: they borrow the light of a neighbour and need no room in the light map.
        self.slit, self.slits = False, set()
        self.dense = 1.0
        self.arc = 3
        self.weights = []
        self.weld, self.welds = None, []
        # What the faces made now belong to, by name: the crab, the bakery. It gets its colour back as a whole.
        self.piece, self.pieces = "", []
        # The same for the roof of a house, where it gets its colour at another time than the walls.
        self.roof = ""
        self.lifts = {}

    @contextmanager
    def at(self, x=0, y=0, z=0, rx=0, ry=0, rz=0, s=1):
        old = self.m
        scale = Matrix.Diagonal((*(s if isinstance(s, (tuple, list)) else (s, s, s)), 1))
        self.m = old @ Matrix.Translation((x, y, z)) @ Euler((rx, ry, rz)).to_matrix().to_4x4() @ scale
        yield self
        self.m = old

    @contextmanager
    def welded(self):
        """Shapes added inside shade as one where they touch."""
        old, self.weld = self.weld, len(self.v)
        yield self
        self.weld = old

    @contextmanager
    def polished(self):
        """Shapes added inside glint a little."""
        first = len(self.kind)
        yield self
        self.kind[first:] = [np.full(len(k), POLISHED) for k in self.kind[first:]]

    @contextmanager
    def lifted(self, name, x=0, y=0, z=0, whole=False, light=1.0):
        """Shapes added inside are the part `name`, which moves and turns at this point. They stay here for the light map
        and for their paint. whole: with the faces that nobody sees while it is at rest. light: what the light map has
        there beside the open light in which the game draws a part, three numbers for red, green and blue."""
        old, self.piece = self.piece, "part:" + name
        self.lifts[name] = (np.array(self.m @ Vector((x, y, z))), whole, light)
        yield self
        self.piece = old

    def tint(self, color, amount=0.06):
        """The colour, a little lighter or darker and warmer or colder, as from another mix of paint."""
        c = lin(color) if isinstance(color, str) else np.asarray(color, float)
        r = self.rng
        k = 1 + r.uniform(-amount, amount) * 1.6
        return np.clip(c * k * np.array([1 + r.uniform(-amount, amount) * 0.5, 1, 1 + r.uniform(-amount, amount) * 0.7]), 0, 1)

    def add(self, verts, faces, color, kind=CLAY, relief="clay", glow=0.0, edge=None, uv=None, axis=None, face=None):
        """Faces are lists of 3 or 4 indices. uv: per vertex, in metres, one chart. axis: project all along it.
        face: turn every face so that it looks this way."""
        v = np.asarray(verts, float).reshape(-1, 3)
        if face is not None:
            faces = [f if np.cross(v[f[1]] - v[f[0]], v[f[2]] - v[f[0]]) @ np.asarray(face, float) >= 0 else list(f)[::-1] for f in faces]
        color = lin(color) if isinstance(color, str) else np.asarray(color, float)
        n = len(v)
        c = np.broadcast_to(color, (n, 3)).copy()
        flip = self.m.determinant() < 0
        w = np.asarray(self.m)
        self.welds.append(len(self.v) if self.weld is None else self.weld)
        self.v.append(v @ w[:3, :3].T + w[:3, 3])
        self.c.append(c)
        self.kind.append(np.full(n, kind))
        self.glow.append(np.broadcast_to(np.asarray(glow, float), (n,)).copy())
        self.edge.append(np.zeros(n) if edge is None else np.asarray(edge, float))
        r = RELIEF.index(relief)
        scale = np.cbrt(abs(self.m.determinant()))
        base = self.charts
        if uv is not None:
            uv = np.asarray(uv, float) * scale
            pick = lambda f: (0, uv[list(f)])
            used = 1
        elif axis is not None:
            a = Vector(axis).normalized()
            t = Vector((1, 0, 0)) if abs(a.x) < 0.9 else Vector((0, 1, 0))
            b1 = np.array(a.cross(t).normalized())
            b2 = np.array(a.cross(Vector(b1)))
            flat = np.stack([v @ b1, v @ b2], 1) * scale
            pick = lambda f: (0, flat[list(f)])
            used = 1
        else:
            def pick(f):
                p = v[list(f)]
                q = np.cross(p[1] - p[0], p[2] - p[0]) + (np.cross(p[2] - p[0], p[3] - p[0]) if len(f) == 4 else 0)
                a = int(np.argmax(np.abs(q)))
                return a * 2 + (q[a] > 0), p[:, [(1, 2), (0, 2), (0, 1)][a]] * scale
            used = 6
        for f in faces:
            k, q = pick(f)
            idx = [i + self.n for i in f]
            if flip:
                idx, q = idx[::-1], q[::-1]
            self.f.append(idx)
            self.uv.append(q)
            self.relief.append(r)
            self.chart.append(base + k)
            self.group.append(self.zone)
            self.pieces.append(self.piece)
            if self.forced:
                self.always.add(base + k)
            if self.slit:
                self.slits.add(base + k)
        self.charts += used
        self.weights += [self.dense] * used
        self.n += n

    def relabel(self, old, new, where):
        """Faces of the piece `old` belong to `new` where where(x, y, z) of their middle holds."""
        v = np.concatenate(self.v)
        for i, name in enumerate(self.pieces):
            if name == old and where(*v[self.f[i]].mean(0)):
                self.pieces[i] = new

    # -- solids --

    def box(self, x0, x1, y0, y1, z0, z1, color, r=0.02, skip="", **kw):
        """A box with one soft bevel. skip: sides that nobody sees, such as "-z+y"."""
        lo, hi = np.array([x0, y0, z0], float), np.array([x1, y1, z1], float)
        mid, h = (lo + hi) / 2, (hi - lo) / 2
        r = min(r, h.min() * 0.9)
        gone = {("xyz".index(skip[i + 1]), 1 if skip[i] == "+" else -1) for i in range(0, len(skip), 2)}
        signs = [(sx, sy, sz) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        verts, idx = [], {}
        for s in signs:
            for a in range(3):
                p = [s[b] * (h[b] if b == a or (b, s[b]) in gone else h[b] - r) for b in range(3)]
                idx[s, a] = len(verts)
                verts.append(mid + p)
        faces = []
        for a in range(3):
            b, c = [k for k in range(3) if k != a]
            for sa in (-1, 1):
                if (a, sa) in gone:
                    continue
                ring = []
                for sb, sc in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    s = [0, 0, 0]
                    s[a], s[b], s[c] = sa, sb, sc
                    ring.append(idx[tuple(s), a])
                faces.append(ring)
            # The bevels along axis a.
            for sb in (-1, 1):
                for sc in (-1, 1):
                    if (b, sb) in gone or (c, sc) in gone:
                        continue
                    s, t = [0, 0, 0], [0, 0, 0]
                    s[a], s[b], s[c] = -1, sb, sc
                    t[a], t[b], t[c] = 1, sb, sc
                    s, t = tuple(s), tuple(t)
                    faces.append([idx[s, b], idx[t, b], idx[t, c], idx[s, c]])
        for s in signs:
            if not any((a, s[a]) in gone for a in range(3)):
                faces.append([idx[s, 0], idx[s, 1], idx[s, 2]])
        self._out(verts, faces, mid, color, **kw)

    def block(self, x0, x1, y0, y1, z0, z1, color, r=0.06, div=(1, 1, 1), skip="", taper=0.0, **kw):
        """A box with rounder edges and divided sides, for walls. taper: how much narrower the top is."""
        lo, hi = np.array([x0, y0, z0], float), np.array([x1, y1, z1], float)
        mid, h = (lo + hi) / 2, (hi - lo) / 2
        gone = {("xyz".index(skip[i + 1]), 1 if skip[i] == "+" else -1) for i in range(0, len(skip), 2)}
        lines = []
        for a in range(3):
            inner = np.linspace(-(h[a] - (0 if (a, -1) in gone else r)), h[a] - (0 if (a, 1) in gone else r), div[a] + 1)
            line = ([] if (a, -1) in gone else [-h[a]]) + list(inner) + ([] if (a, 1) in gone else [h[a]])
            lines.append(line)
        verts, idx, edge, faces = [], {}, [], []

        def vert(i):
            if i not in idx:
                p = np.array([lines[a][i[a]] for a in range(3)])
                room = np.array([[h[a] - (0 if (a, s) in gone else r) for a in range(3)] for s in (-1, 1)])
                q = np.clip(p, -room[0], room[1])
                d = p - q
                n = np.linalg.norm(d)
                many = np.count_nonzero(np.abs(d) > 1e-9)
                if n > 1e-9:
                    q = q + d / n * r
                k = 1 - taper * (q[2] + h[2]) / (2 * h[2])
                q[0] *= k
                q[1] *= k
                idx[i] = len(verts)
                verts.append(mid + q)
                edge.append(1.0 if many > 1 else 0.0)
            return idx[i]

        for a in range(3):
            b, c = [k for k in range(3) if k != a]
            for sa in (-1, 1):
                if (a, sa) in gone:
                    continue
                ia = 0 if sa < 0 else len(lines[a]) - 1
                for ib in range(len(lines[b]) - 1):
                    for ic in range(len(lines[c]) - 1):
                        ring = []
                        for jb, jc in ((ib, ic), (ib + 1, ic), (ib + 1, ic + 1), (ib, ic + 1)):
                            i = [0, 0, 0]
                            i[a], i[b], i[c] = ia, jb, jc
                            ring.append(vert(tuple(i)))
                        faces.append(ring)
        self._out(verts, faces, mid, color, edge=edge, **kw)

    def _out(self, verts, faces, mid, color, **kw):
        """Adds a convex shape with every face looking away from mid."""
        v = np.asarray(verts)
        good = []
        for f in faces:
            p = v[f]
            n = np.cross(p[1] - p[0], p[2] - p[0])
            if len(f) == 4:
                n = n + np.cross(p[2] - p[0], p[3] - p[0])
            good.append(f if n @ (p.mean(0) - mid) >= 0 else f[::-1])
        self.add(v, good, color, **kw)

    def lathe(self, profile, color, n=16, caps=True, wobble=0.0, turn=1.0, whole=False, **kw):
        """Turns (radius, height) pairs, from the bottom up, round Z. color: one, or one for each step.
        whole: keep all steps of one paint in one piece, for those who paint the points later."""
        rings = len(profile)
        many = isinstance(color, (list, tuple)) and len(color) == rings - 1 and not isinstance(color[0], float)
        length = np.concatenate([[0], np.cumsum([math.dist(profile[i], profile[i + 1]) for i in range(rings - 1)])])
        around = np.linspace(0, 2 * math.pi * turn, n + 1)
        wide = max(r for r, _ in profile)
        steps = [(i, i + 1, color[i]) for i in range(rings - 1)] if many else [(0, rings - 1, color)]
        # Steps of the same paint stay one smooth piece.
        merged = []
        for a, b, c in steps:
            if merged and merged[-1][2] is c:
                merged[-1] = (merged[-1][0], b, c)
            else:
                merged.append((a, b, c))
        with self.welded():
            for a, b, c in merged:
                # Flat steps are laid out as they lie; unrolled, a disc would fall into thin points.
                flat = lambda i: math.copysign(1, profile[i + 1][0] - profile[i][0]) * (abs(profile[i + 1][1] - profile[i][1]) < 0.5 * abs(profile[i + 1][0] - profile[i][0]))
                runs = [[a, a + 1]]
                for i in range(a + 1, b):
                    if whole or flat(i) == flat(i - 1):
                        runs[-1][1] = i + 1
                    else:
                        runs.append([i, i + 1])
                for a, b in runs:
                    v, uv, f = [], [], []
                    for i in range(a, b + 1):
                        q, z = profile[i]
                        for t in around:
                            v.append((q * math.cos(t), q * math.sin(t), z))
                            uv.append((t * wide, length[i]))
                    m = n + 1
                    for i in range(b - a):
                        for j in range(n):
                            q = [i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j]
                            if profile[a + i][0] < 1e-6:
                                q = [q[0], q[2], q[3]]
                            elif profile[a + i + 1][0] < 1e-6:
                                q = q[:3]
                            f.append(q)
                    if flat(a) and not whole:
                        self.add(v, f, c, axis=(0, 0, 1), **kw)
                    else:
                        self.add(v, f, c, uv=uv, **kw)
        if caps:
            for i, up in ((0, False), (rings - 1, True)):
                r, z = profile[i]
                if r > 1e-6:
                    v = [(r * math.cos(t), r * math.sin(t), z) for t in around[:-1]] + [(0, 0, z)]
                    f = [[j, (j + 1) % n, n] if up else [(j + 1) % n, j, n] for j in range(n)]
                    self.add(v, f, color[-1 if up else 0] if many else color, axis=(0, 0, 1), **kw)

    def tube(self, points, radius, color, n=8, caps=True, closed=False, **kw):
        """A rope, rail or limb along points. radius: one, or one for each point."""
        p = [Vector(q) for q in points]
        m = len(p)
        rad = list(radius) if isinstance(radius, (list, tuple)) else [radius] * m
        side = None
        v, uv, f, run = [], [], [], 0.0
        total = m + 1 if closed else m
        for i in range(total):
            q = p[i % m]
            before, after = p[(i - 1) % m] if closed or i else q, p[(i + 1) % m] if closed or i < m - 1 else q
            d = (after - before).normalized()
            if side is None:
                side = d.cross(Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0))).normalized()
            side = (side - d * side.dot(d)).normalized()
            up = d.cross(side)
            if i:
                run += (q - p[i - 1]).length
            for j in range(n + 1):
                t = 2 * math.pi * j / n
                v.append(q + (side * math.cos(t) + up * math.sin(t)) * rad[i % m])
                uv.append((run, t * max(rad)))
        for i in range(total - 1):
            for j in range(n):
                a = i * (n + 1) + j
                f.append([a, a + 1, a + n + 2, a + n + 1])
        self.add([tuple(q) for q in v], f, color, uv=uv, **kw)
        if caps and not closed:
            for i, sign in ((0, -1), (m - 1, 1)):
                if rad[i] < 1e-4:
                    continue
                ring = [tuple(v[i * (n + 1) + j]) for j in range(n)]
                d = (p[1] - p[0] if i == 0 else p[-1] - p[-2]).normalized()
                tip = tuple(p[i] + d * sign * rad[i] * 0.45)
                face = [[j, (j + 1) % n, n] if sign > 0 else [(j + 1) % n, j, n] for j in range(n)]
                self.add(ring + [tip], face, color, axis=tuple(d), **kw)

    def grid(self, fn, nu, nv, color, flip=False, **kw):
        """A sheet from fn(u, v) with u and v from 0 to 1. color may be a function of the point."""
        us = nu if isinstance(nu, (list, np.ndarray)) else np.linspace(0, 1, nu + 1)
        vs = nv if isinstance(nv, (list, np.ndarray)) else np.linspace(0, 1, nv + 1)
        v = [fn(a, b) for b in vs for a in us]
        m = len(us)
        f = [[j * m + i, j * m + i + 1, (j + 1) * m + i + 1, (j + 1) * m + i] for j in range(len(vs) - 1) for i in range(m - 1)]
        if flip:
            f = [q[::-1] for q in f]
        first = len(self.v)
        self.add(v, f, (1, 1, 1) if callable(color) else color, **kw)
        if callable(color):
            self.c[first] = np.array([color(*p) for p in v])

    def blob(self, size, color, rings=7, n=10, rough=0.12, seed=0, flat=None, under=False, **kw):
        """A lump of clay. flat: cut away what is lower than this part of the height. under: close it there."""
        sx, sy, sz = size if isinstance(size, (tuple, list)) else (size,) * 3
        v, f = [], []
        low = -math.pi / 2 if flat is None else math.asin(max(-1, flat))
        for i in range(rings + 1):
            a = low + (math.pi / 2 - low) * i / rings
            for j in range(n):
                t = 2 * math.pi * (j + 0.5 * (i % 2)) / n
                v.append((math.cos(a) * math.cos(t), math.cos(a) * math.sin(t), math.sin(a)))
        v = np.array(v)
        k = 1 + rough * noise(v * 1.7 + seed * 7.3, 1.0, seed) + rough * 0.4 * noise(v * 4 + seed, 1.0, seed + 5)
        v = v * k[:, None] * np.array([sx, sy, sz])
        for i in range(rings):
            for j in range(n):
                a, b = i * n + j, i * n + (j + 1) % n
                c, d = a + n, b + n
                f += [[a, b, c], [b, d, c]] if i % 2 == 0 else [[a, b, d], [a, d, c]]
        if under:
            v = np.vstack([v, v[:n].mean(0)])
            f += [[(j + 1) % n, j, len(v) - 1] for j in range(n)]
        used = [q for q in f if len({tuple(np.round(v[i], 6)) for i in q}) == 3]
        self.add(v, used, color, **kw)

    def ring(self, w, h, t, depth, color, r=0.015, top=None, **kw):
        """A frame facing -Y round an opening w by h that stands on z = 0, t wide. top: rise of an arch."""
        def loop(grow):
            if top is None:
                a, b = w / 2 + grow, h + grow
                return [(-a, -grow), (a, -grow), (a, b), (-a, b)]
            a = w / 2 + grow
            arch = [(a * math.cos(s), h - top + (top + grow) * math.sin(s)) for s in np.linspace(0, math.pi, 9)]
            return [(-a, 0), (a, 0)] + arch
        layers = [(t, 0), (t, -depth + r), (t - r, -depth), (r, -depth), (0, -depth + r), (0, 0)]
        # The reveal inside gets charts of its own, for seen from the front it has no width. On thin mouldings that does not matter.
        with self.welded():
            for part in (layers[:4], layers[3:]) if depth > 0.03 else (layers,):
                v, f = [], []
                for grow, y in part:
                    v += [(x, y, z) for x, z in loop(grow)]
                m = len(v) // len(part)
                for i in range(len(part) - 1):
                    for j in range(m):
                        if top is not None and j == 0:
                            continue
                        a, b = i * m + j, i * m + (j + 1) % m
                        f.append([a, b, b + m, a + m])
                self.add(v, f, color, axis=None if depth > 0.03 else (0, 1, 0.0001), **kw)

    def tiles(self, origin, along, up, cols, rows, colors, arch=0.045, lap=0.035, **kw):
        """Clay roof tiles over the slope spanned by along and up from origin, with a lip on every row."""
        o, a, b = Vector(origin), Vector(along), Vector(up)
        n = a.cross(b).normalized()
        if n.z < 0:
            n = -n
        look = tuple(n * 1.0 - b.normalized() * 0.9)
        k = self.arc if self.dense >= 1 else 2
        angles = np.linspace(0, math.pi, k + 1)
        for i in range(rows):
            for j in range(cols):
                v, f = [], []
                shift = self.rng.uniform(-0.012, 0.012)
                lift = self.rng.uniform(0, 0.012)
                for end in (0, 1):
                    for t in angles:
                        q = o + a * ((j + 0.5 - 0.5 * math.cos(t)) / cols) + b * ((i + end) / rows)
                        q += n * (arch * math.sin(t) + (lap + lift) * (1 - end)) + b.normalized() * shift * (1 - end)
                        v.append(tuple(q))
                for t in angles:
                    q = o + a * ((j + 0.5 - 0.5 * math.cos(t)) / cols) + b * (i / rows) + n * (arch * 0.45 * math.sin(t) - 0.01)
                    v.append(tuple(q + b.normalized() * (shift + 0.01)))
                right = a.cross(b).dot(n) > 0
                for e in range(k):
                    top = [e, e + 1, e + k + 2, e + k + 1]
                    lip = [e + 2 * k + 2, e + 2 * k + 3, e + 1, e]
                    f += [top, lip] if right else [top[::-1], lip[::-1]]
                # One chart a tile keeps the light sharp where rows overlap.
                self.add(v, f, self.tint(self.rng.choice(colors), 0.09), axis=look, **kw)


# ---- meshes for export and light ---------------------------------------------------------------

class Spot:
    """An empty node: a point, the way it faces (0 is towards the viewer) and numbers for the game."""

    def __init__(self, point, turn=0.0, **extras):
        self.pivot, self.turn, self.extras = np.array(point, float), turn, extras


class Shade:
    """An empty node at the feet of one of several things in one mesh: as wide and deep as its soft shade in the game."""

    def __init__(self, point, wide, deep):
        self.pivot, self.size = np.array(point, float), (wide, deep)


class Mesh:
    """Finished numbers of a Geo: corners with smooth normals, triangles, paint."""

    def __init__(self, geo, hand=1.0, smooth=62, vary=1.0, pivot=(0, 0, 0), rays=40, ground=None):
        self.name, self.geo, self.pivot = geo.name, geo, np.array(pivot, float)
        v = np.concatenate(geo.v)
        self.v = warp(v, 0.028 * hand, 0.007 * hand) if hand else v
        self.faces = geo.f
        self._normals(math.cos(math.radians(smooth)))
        self._paint(vary, rays, ground)

    def _normals(self, limit):
        v, faces = self.v, self.faces
        size = np.array([len(f) for f in faces])
        self.start = np.concatenate([[0], np.cumsum(size)])
        self.loop = np.concatenate([np.array(f) for f in faces])
        four = np.array([(*f, f[-1])[:4] for f in faces])
        p = v[four]
        fn = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]) + np.cross(p[:, 2] - p[:, 0], p[:, 3] - p[:, 0])
        self.fn = unit = fn / np.maximum(np.linalg.norm(fn, axis=1), 1e-12)[:, None]
        # Corners at the same place are one point, so seams of a turned shape stay smooth.
        part = np.repeat(self.geo.welds, [len(x) for x in self.geo.v])
        _, spot = np.unique(np.column_stack([part, np.round(v, 5)]), axis=0, return_inverse=True)
        at, of = spot.ravel()[self.loop], np.repeat(np.arange(len(faces)), size)
        order = np.argsort(at, kind="stable")
        _, first, many = np.unique(at[order], return_index=True, return_counts=True)
        self.corner = np.zeros((len(self.loop), 3))
        for k in np.unique(many):
            idx = order[first[many == k][:, None] + np.arange(k)]
            near = unit[of[idx]]
            keep = near @ near.transpose(0, 2, 1) > limit
            keep |= np.eye(k, dtype=bool)
            self.corner[idx] = keep.astype(float) @ fn[of[idx]]
        long = np.linalg.norm(self.corner, axis=1)
        flat = long < 1e-12
        self.corner[flat] = unit[of[flat]]
        self.corner /= np.where(flat, 1, long)[:, None]

    def _paint(self, vary, rays, ground):
        g, v = self.geo, self.v
        self.kind, self.glow = np.concatenate(g.kind), np.concatenate(g.glow)
        c, edge = np.concatenate(g.c), np.concatenate(g.edge)
        shade = open_sky(self, rays, ground) if rays else np.ones(len(v))
        self.ao = shade
        k = 1 + vary * (0.075 * noise(v, 1.3, 3) + 0.05 * noise(v, 5.0, 4))
        warm = vary * 0.035 * noise(v, 0.9, 5)
        c = c * k[:, None] * np.stack([1 + warm, np.ones(len(v)), 1 - warm], 1)
        worn = np.clip(edge * (0.5 + 0.5 * noise(v, 4.0, 6)), 0, 1)[:, None] * 0.22 * vary
        c = c * (1 - worn) + np.minimum(c * 1.5 + 0.06, 1) * worn
        c = c * (0.72 + 0.28 * shade)[:, None]
        self.c = np.clip(c, 0, 1)

    def tris(self):
        return sum(len(f) - 2 for f in self.faces)

    def part(self, name, keep, pivot, light=1.0):
        """Some of the faces as a mesh of their own, with the paint that they have here, in more or less light."""
        out = Mesh.__new__(Mesh)
        out.name, out.pivot, out.geo = name, np.array(pivot, float), Geo(name)
        keep = [i for i, k in enumerate(keep) if k]
        used, spot = np.unique(np.concatenate([self.faces[i] for i in keep]), return_inverse=True)
        for k in ("v", "c", "ao", "kind", "glow"):
            setattr(out, k, getattr(self, k)[used])
        out.c = np.clip(out.c * light, 0, 1)
        size = [len(self.faces[i]) for i in keep]
        out.start, out.loop = np.concatenate([[0], np.cumsum(size)]), spot.ravel()
        out.faces = [[int(i) for i in out.loop[a:b]] for a, b in zip(out.start, out.start[1:])]
        out.corner = np.concatenate([self.corner[self.start[i]:self.start[i + 1]] for i in keep])
        if self.geo:
            out.fn, out.geo.relief = self.fn[keep], [self.geo.relief[i] for i in keep]
        return out

    def lifted(self, hand=0.0):
        """What was made to be lifted out of this mesh, each as its own."""
        out = []
        for name, (at, whole, light) in self.geo.lifts.items():
            keep = np.array([p == "part:" + name for p in self.geo.pieces])
            if not whole and hasattr(self, "seen"):
                keep &= self.seen
            out.append(self.part(name, keep, warp(at[None], 0.028 * hand, 0.007 * hand)[0] if hand else at, light))
        return out

    @classmethod
    def joined(cls, name, meshes, pivot):
        """Several finished meshes as one, each with the paint and the light that it had alone."""
        out = cls.__new__(cls)
        out.name, out.pivot = name, np.array(pivot, float)
        out.geo = Geo(name)
        out.geo.relief = [r for m in meshes for r in m.geo.relief]
        for k in ("v", "c", "ao", "kind", "glow", "corner", "fn"):
            setattr(out, k, np.concatenate([getattr(m, k) for m in meshes]))
        before = [sum(len(m.v) for m in meshes[:i]) for i in range(len(meshes))]
        out.faces = [[i + n for i in f] for m, n in zip(meshes, before) for f in m.faces]
        out.loop = np.concatenate([m.loop + n for m, n in zip(meshes, before)])
        out.start = np.concatenate([[0], np.cumsum([len(f) for f in out.faces])])
        return out


def open_sky(mesh, rays, ground=None):
    """How much of the half space over each vertex is open, by casting rays at the mesh itself."""
    tree = BVHTree.FromPolygons([tuple(p) for p in mesh.v], [tuple(f) for f in mesh.faces])
    normal = np.zeros_like(mesh.v)
    np.add.at(normal, mesh.loop, mesh.corner)
    normal /= np.maximum(np.linalg.norm(normal, axis=1), 1e-9)[:, None]
    rng = np.random.default_rng(5)
    d = rng.normal(size=(rays, 3))
    d /= np.linalg.norm(d, axis=1)[:, None]
    reach = 1.2
    out = np.ones(len(mesh.v))
    for i, (p, n) in enumerate(zip(mesh.v, normal)):
        e = d + n * 1.05
        e /= np.linalg.norm(e, axis=1)[:, None]
        o = Vector(p + n * 0.006)
        hit = 0.0
        for q in e:
            _, _, _, far = tree.ray_cast(o, Vector(q), reach)
            if far is not None:
                hit += 1 - far / reach * 0.6
            elif ground is not None and q[2] < -0.05 and (o.z - ground) / -q[2] < reach:
                hit += 0.6
        out[i] = 1 - hit / rays
    # Corners that stick inside something would drag whole sides into the dark.
    return np.clip(out * 1.12, 0.25, 1)


def shade_on(points, meshes, soft=9.0, suns=48, skies=48):
    """The light left at points of a level surface, from 0 to 1, where meshes stand before the sun and the sky."""
    trees = [BVHTree.FromPolygons([tuple(p) for p in m.v], [tuple(f) for f in m.faces]) for m in meshes]
    side = SUN_DIR.cross(Vector((0, 0, 1))).normalized()
    up = SUN_DIR.cross(side)
    rays = []
    golden = math.pi * (3 - math.sqrt(5))
    for i in range(suns):
        r, t = math.tan(math.radians(soft)) * math.sqrt((i + 0.5) / suns), i * golden
        rays.append(((SUN_DIR + side * r * math.cos(t) + up * r * math.sin(t)).normalized(), SUN_LIGHT * SUN_DIR.z / suns))
    for i in range(skies):
        r, t = math.sqrt((i + 0.5) / skies), i * golden
        rays.append((Vector((r * math.cos(t), r * math.sin(t), math.sqrt(1 - r * r))), SKY_LIGHT / skies))
    whole = sum(w for _, w in rays)
    out = []
    for p in points:
        if p is None:
            out.append(1.0)
            continue
        start = Vector(p) + Vector((0, 0, 0.004))
        out.append(sum(w for d, w in rays if all(t.ray_cast(start, d, 14)[0] is None for t in trees)) / whole)
    return out


def seen_from(mesh, eyes):
    """Which faces a camera can see from at least one of its places. The others still throw shadows."""
    tree = BVHTree.FromPolygons([tuple(p) for p in mesh.v], [tuple(f) for f in mesh.faces])
    eyes = [np.asarray(e, float) for e in eyes]
    seen = np.zeros(len(mesh.faces), bool)
    for i, f in enumerate(mesh.faces):
        p, n = mesh.v[f], mesh.fn[i]
        middle = p.mean(0)
        ahead = [e for e in eyes if (e - middle) @ n > -0.04 * np.linalg.norm(e - middle)]
        spots = [middle] + [middle + (q - middle) * 0.85 for q in p]
        wide = max(np.linalg.norm(p[k] - p[k - 1]) for k in range(len(p)))
        if wide > 0.15:
            # A large face may show only a corner.
            a, b, c, d = (*p, p[-1])[:4]
            ends = np.linspace(0.06, 0.94, min(7, 2 + int(wide / 0.12)))
            spots += [(a * (1 - s) + b * s) * (1 - t) + (d * (1 - s) + c * s) * t for s in ends for t in ends]
        for q in spots:
            start = Vector(q + n * 0.004)
            for e in ahead:
                way = Vector(e) - start
                if tree.ray_cast(start, way.normalized(), way.length)[0] is None:
                    seen[i] = True
                    break
            if seen[i]:
                break
    if mesh.geo.always:
        seen |= np.isin(mesh.geo.chart, list(mesh.geo.always))
    mesh.seen = seen


def borrow_light(mesh):
    """Gives slits that no camera was found to see, and that have no chart, the light of the nearest face that has one."""
    lost = np.flatnonzero(np.isin(mesh.geo.chart, list(mesh.geo.slits)) & ~mesh.seen)
    if not len(lost):
        return
    has = np.flatnonzero(mesh.seen)
    middle = lambda some: np.array([mesh.v[mesh.faces[i]].mean(0) for i in some])
    there = middle(has)
    for i, at in zip(lost, middle(lost)):
        far = np.linalg.norm(there - at, axis=1) + 9.0 * (mesh.fn[has] @ mesh.fn[i] < 0.3)
        k = has[np.argmin(far)]
        mesh.light_uv[mesh.start[i]:mesh.start[i + 1]] = mesh.light_uv[mesh.start[k]:mesh.start[k + 1]].mean(0)
    mesh.seen[lost] = True


def pack(mesh, size=2048, gap=4, eye=(0, -9, 2.6)):
    """Lays the charts of a mesh out in the light map: finer where the camera is near, coarse where it never looks."""
    g = mesh.geo
    charts = {}
    for i, k in enumerate(g.chart):
        if mesh.seen[i]:
            charts.setdefault(k, []).append(i)
    eye = np.array(eye, float)
    todo = []
    for k, fs in charts.items():
        uv = np.concatenate([g.uv[i] for i in fs])
        pts = np.concatenate([mesh.v[mesh.faces[i]] for i in fs])
        lo, hi = uv.min(0), uv.max(0)
        n = mesh.fn[fs].mean(0)
        to = eye - pts.mean(0)
        far = np.linalg.norm(to)
        near = min(1.25, 10.5 / far)
        w = near * (1 if n @ to / far > -0.25 else 0.3) * g.weights[k]
        todo.append([k, fs, lo, hi - lo, w])

    def place(scale):
        rects = []
        for t in todo:
            w, h = t[3] * t[4] * scale
            turn = h > w
            if turn:
                w, h = h, w
            rects.append((math.ceil(h) + 1 + gap, math.ceil(w) + 1 + gap, turn))
        order = sorted(range(len(rects)), key=lambda i: (-rects[i][0], -rects[i][1]))
        # Shelves, with the rest of each shelf open for lower pieces.
        shelves, y, where = [], 0, [None] * len(rects)
        for i in order:
            h, w, _ = rects[i]
            if w > size:
                return None
            best = None
            for s in shelves:
                if h <= s[1] and s[2] + w <= size and (best is None or s[1] < best[1]):
                    best = s
            if best is not None and h < best[1] * 0.45 and y + h <= size * 0.97:
                best = None
            if best is None:
                if y + h > size:
                    return None
                best = [y, h, 0]
                shelves.append(best)
                y += h
            where[i] = (best[2], best[0], rects[i][2])
            best[2] += w
        return where

    lo, hi = 1.0, 400.0
    for _ in range(18):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if place(mid) else (lo, mid)
    where = place(lo)
    out = np.full((len(mesh.loop), 2), -1.0)
    mesh.rects = [(x, y, *(math.ceil(q) + 1 + gap for q in (t[3] * t[4] * lo)[::-1 if turn else 1])) for t, (x, y, turn) in zip(todo, where)]
    for t, (x, y, turn) in zip(todo, where):
        for i in t[1]:
            q = (g.uv[i] - t[2]) * t[4] * lo
            if turn:
                q = q[:, ::-1]
            out[mesh.start[i]:mesh.start[i + 1]] = (q + (x + gap / 2 + 0.5, y + gap / 2 + 0.5)) / size
    mesh.light_uv = out
    print(f"light map: {lo:.0f} points a metre at 10 m, {len(todo)} charts")


def relief_material(name, picture=None):
    """Paint from the vertices plus the relief that the light map catches: finger marks, grain, stones."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    add, link = t.nodes.new, t.links.new
    out, diff = add("ShaderNodeOutputMaterial"), add("ShaderNodeBsdfDiffuse")
    paint = add("ShaderNodeVertexColor")
    paint.layer_name = "Paint"
    link(paint.outputs[0], diff.inputs[0])
    link(diff.outputs[0], out.inputs[0])
    where = add("ShaderNodeNewGeometry").outputs["Position"]

    def noise_tex(scale, stretch=(1, 1, 1), detail=2.0, rough=0.5):
        mp = add("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = stretch
        link(where, mp.inputs[0])
        n = add("ShaderNodeTexNoise")
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = detail
        n.inputs["Roughness"].default_value = rough
        link(mp.outputs[0], n.inputs[0])
        return n.outputs[0]

    def voronoi(scale, feature="DISTANCE_TO_EDGE", stretch=(1, 1, 1)):
        mp = add("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = stretch
        link(where, mp.inputs[0])
        n = add("ShaderNodeTexVoronoi")
        n.feature = feature
        n.inputs["Scale"].default_value = scale
        link(mp.outputs[0], n.inputs[0])
        return n.outputs["Distance"]

    def bump(height, distance, after=None, strength=1.0):
        b = add("ShaderNodeBump")
        b.inputs["Distance"].default_value = distance
        b.inputs["Strength"].default_value = strength
        link(height, b.inputs["Height"])
        if after is not None:
            link(after, b.inputs["Normal"])
        return b.outputs[0]

    normal, hollow = None, None
    if name == "clay":
        normal = bump(noise_tex(26, detail=3), 0.006, bump(noise_tex(7), 0.016))
    elif name == "plaster":
        normal = bump(noise_tex(5, (1, 1, 2.6), 3), 0.022, bump(noise_tex(30, detail=2), 0.004))
    elif name.startswith("wood"):
        s = {"x": (0.12, 1, 1), "y": (1, 0.12, 1), "z": (1, 1, 0.12)}[name[-1]]
        normal = bump(noise_tex(20, s, 3, 0.6), 0.02, bump(noise_tex(5), 0.008))
    elif name == "cobble":
        edge = voronoi(4.6)
        ramp = add("ShaderNodeMapRange")
        ramp.interpolation_type = "SMOOTHSTEP"
        ramp.inputs[1].default_value, ramp.inputs[2].default_value = 0.0, 0.22
        link(edge, ramp.inputs[0])
        hollow = ramp.outputs[0]
        normal = bump(hollow, 0.035, bump(noise_tex(18), 0.006))
    elif name == "mosaic":
        ramp = add("ShaderNodeMapRange")
        ramp.interpolation_type = "SMOOTHSTEP"
        ramp.inputs[1].default_value, ramp.inputs[2].default_value = 0.0, 0.16
        link(voronoi(9.5), ramp.inputs[0])
        hollow = ramp.outputs[0]
        normal = bump(hollow, 0.012, bump(noise_tex(18), 0.004))
    elif name == "setts":
        # Small stones as broad as a hand, for patterns in the paving.
        ramp = add("ShaderNodeMapRange")
        ramp.interpolation_type = "SMOOTHSTEP"
        ramp.inputs[1].default_value, ramp.inputs[2].default_value = 0.0, 0.2
        link(voronoi(13.5), ramp.inputs[0])
        hollow = ramp.outputs[0]
        normal = bump(hollow, 0.012, bump(noise_tex(18), 0.005))
    elif name == "leaf":
        ball = voronoi(9, "SMOOTH_F1")
        inv = add("ShaderNodeMath")
        inv.operation = "SUBTRACT"
        inv.inputs[0].default_value = 1
        link(ball, inv.inputs[1])
        normal = bump(inv.outputs[0], 0.07, bump(noise_tex(12), 0.02))
    elif name == "sand":
        normal = bump(noise_tex(9, (0.4, 1.6, 1)), 0.018, bump(noise_tex(45), 0.004))
    elif name == "rock":
        normal = bump(noise_tex(3.2, detail=5, rough=0.62), 0.09)
    if normal is not None:
        link(normal, diff.inputs["Normal"])
    # What lies deep gets less light than the bump alone can show; see wire().
    glow = add("ShaderNodeEmission")
    glow.name = "hollow"
    if hollow is not None:
        ramp = add("ShaderNodeMapRange")
        ramp.inputs[3].default_value = 0.42
        link(hollow, ramp.inputs[0])
        link(ramp.outputs[0], glow.inputs[0])
    else:
        glow.inputs[0].default_value = (1, 1, 1, 1)
    diff.name, out.name = "paint", "out"
    if picture is not None:
        node = add("ShaderNodeTexImage")
        node.image = picture
        node.select = True
        t.nodes.active = node
    return m


def wire(materials, shader):
    """Shows the "paint" or the "hollow" of each material."""
    for m in materials:
        t = m.node_tree
        t.links.new(t.nodes[shader].outputs[0], t.nodes["out"].inputs[0])


def to_blender(mesh, materials, uv=None):
    """The mesh as a Blender object, with the relief of each face as its material."""
    me = bpy.data.meshes.new(mesh.name)
    me.from_pydata([tuple(p) for p in mesh.v], [], [tuple(f) for f in mesh.faces])
    ob = bpy.data.objects.new(mesh.name, me)
    bpy.context.collection.objects.link(ob)
    for m in materials:
        me.materials.append(m)
    if len(materials) > 1:
        me.polygons.foreach_set("material_index", mesh.geo.relief)
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
    paint = me.color_attributes.new("Paint", "FLOAT_COLOR", "POINT")
    paint.data.foreach_set("color", np.column_stack([mesh.c, mesh.ao]).ravel())
    if uv is not None:
        me.uv_layers.new(name="Light").data.foreach_set("uv", uv.ravel())
    for name, value in (("kind", mesh.kind), ("glow", mesh.glow)):
        me.attributes.new(name, "FLOAT", "POINT").data.foreach_set("value", value)
    me.use_auto_smooth = True
    me.normals_split_custom_set([tuple(n) for n in mesh.corner])
    return ob


# ---- export ------------------------------------------------------------------------------------

def up(p):
    """From Z up to Y up."""
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 2], -p[..., 1]], -1)


def write_glb(path, nodes):
    """nodes: (name, Mesh, faces or None, parent or None). A mesh stands at its pivot; a bare point is an empty node."""
    data, views, access, meshes, out = bytearray(), [], [], [], []

    def push(a, kind, comp, target, norm=False, bounds=False):
        while len(data) % 4:
            data.append(0)
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": a.nbytes, "target": target})
        data.extend(a.tobytes())
        entry = {"bufferView": len(views) - 1, "componentType": comp, "count": len(a), "type": kind}
        if norm:
            entry["normalized"] = True
        if bounds:
            entry["min"], entry["max"] = [float(x) for x in a.min(0)], [float(x) for x in a.max(0)]
        access.append(entry)
        return len(access) - 1

    index = {name: i for i, (name, *_) in enumerate(nodes)}
    spot = lambda m: np.asarray(getattr(m, "pivot", m), float)
    total = 0
    for name, m, pick, parent in nodes:
        base = spot(m) - (spot(nodes[index[parent]][1]) if parent else 0)
        node = {"name": name, "translation": [float(x) for x in np.round(up(base), 5)]}
        out.append(node)
        if isinstance(m, Spot):
            # A person of the game looks along -Z when it is not turned; here everybody looks at the viewer, along +Z.
            half = (math.pi + m.turn) / 2
            node["rotation"] = [0.0, round(math.sin(half), 6), 0.0, round(math.cos(half), 6)]
            if m.extras:
                node["extras"] = m.extras
        if isinstance(m, Shade):
            node["scale"] = [m.size[0], 1.0, m.size[1]]
        if not isinstance(m, Mesh):
            continue
        tri, piece = [], []
        faces = range(len(m.faces)) if pick is None else pick
        # The number of a piece hides in the kind of surface, which is never more than 1: kind - 2 * number.
        number = getattr(m, "piece", None)
        for i in faces:
            s, n = m.start[i], m.start[i + 1] - m.start[i]
            for k in range(1, n - 1):
                tri += [s, s + k, s + k + 1]
                piece += [0 if number is None else number[i]] * 3
        tri = np.array(tri)
        q = m.loop[tri]
        parts = [up(m.v[q] - m.pivot), up(m.corner[tri]), m.c[q], m.ao[q][:, None], (m.kind[q] - 2 * np.array(piece))[:, None], m.glow[q][:, None]]
        lit = getattr(m, "light_uv", None)
        if lit is not None:
            parts.append(np.stack([lit[tri][:, 0], 1 - lit[tri][:, 1]], 1))
        rows = np.round(np.concatenate(parts, 1), 5)
        uniq, inv = np.unique(rows, axis=0, return_inverse=True)
        # Keep the order of first use, which is kinder to the vertex cache.
        first = np.full(len(uniq), len(rows))
        np.minimum.at(first, inv.ravel(), np.arange(len(rows)))
        order = np.argsort(first)
        rank = np.empty(len(uniq), int)
        rank[order] = np.arange(len(uniq))
        uniq, ids = uniq[order], rank[inv.ravel()]
        attr = {
            "POSITION": push(uniq[:, 0:3].astype("<f4"), "VEC3", 5126, 34962, bounds=True),
            "NORMAL": push(uniq[:, 3:6].astype("<f4"), "VEC3", 5126, 34962),
            "COLOR_0": push(np.round(np.clip(uniq[:, 6:10], 0, 1) * 65535).astype("<u2"), "VEC4", 5123, 34962, norm=True),
            "TEXCOORD_0": push(uniq[:, 10:12].astype("<f4"), "VEC2", 5126, 34962),
        }
        if lit is not None:
            attr["TEXCOORD_1"] = push(uniq[:, 12:14].astype("<f4"), "VEC2", 5126, 34962)
        wide = len(uniq) > 65535
        ind = push(ids.astype("<u4" if wide else "<u2"), "SCALAR", 5125 if wide else 5123, 34963)
        meshes.append({"name": name, "primitives": [{"attributes": attr, "indices": ind, "material": 0}]})
        node["mesh"] = len(meshes) - 1
        total += len(tri) // 3
        print(f"  {name}: {len(tri) // 3} triangles, {len(uniq)} vertices")
    for i, (_, _, _, parent) in enumerate(nodes):
        if parent:
            out[index[parent]].setdefault("children", []).append(i)
    while len(data) % 4:
        data.append(0)
    head = {
        "asset": {"version": "2.0", "generator": "Falatide models"}, "scene": 0,
        "scenes": [{"nodes": [i for i, n in enumerate(nodes) if not n[3]]}], "nodes": out, "meshes": meshes,
        "materials": [{"name": "town", "pbrMetallicRoughness": {"metallicFactor": 0, "roughnessFactor": 0.8}}],
        "accessors": access, "bufferViews": views, "buffers": [{"byteLength": len(data)}],
    }
    text = json.dumps(head, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    with open(path, "wb") as file:
        file.write(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(data)))
        file.write(struct.pack("<I4s", len(text), b"JSON") + text)
        file.write(struct.pack("<I4s", len(data), b"BIN\0") + data)
    print(f"{path}: {len(meshes)} meshes, {total} triangles, {len(data) // 1024} KB")
    return total


# ---- light -------------------------------------------------------------------------------------

def cycles(samples):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.seed = 1
    s.cycles.max_bounces = 5
    s.cycles.diffuse_bounces = 4
    s.cycles.use_adaptive_sampling = False
    s.cycles.use_denoising = False
    # Single very bright paths would leave sparks in the light map.
    s.cycles.sample_clamp_indirect = 2.0
    s.view_settings.view_transform = "Standard"
    return s


def daylight(on=True, sky=True):
    """The one sun of the game and its sky."""
    s = bpy.context.scene
    world = s.world or bpy.data.worlds.new("sky")
    s.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (*SKY, 1)
    bg.inputs[1].default_value = SKY_LIGHT if on and sky else 0
    if on:
        lamp = bpy.data.lights.new("sun", "SUN")
        lamp.energy, lamp.color, lamp.angle = SUN_LIGHT * math.pi, SUN, math.radians(5)
        ob = bpy.data.objects.new("sun", lamp)
        ob.rotation_euler = SUN_DIR.to_track_quat("Z", "Y").to_euler()
        s.collection.objects.link(ob)
        return ob


def picture(name, size):
    im = bpy.data.images.new(name, size, size, float_buffer=True, alpha=True)
    im.colorspace_settings.name = "Non-Color"
    return im


def bake(ob, image, samples, kind="DIFFUSE", bounced=True):
    """bounced: with the light that comes from other surfaces."""
    s = cycles(samples)
    for m in ob.data.materials:
        node = next(n for n in m.node_tree.nodes if n.type == "TEX_IMAGE")
        node.image = image
        m.node_tree.nodes.active = node
    b = s.render.bake
    b.use_pass_direct, b.use_pass_indirect, b.use_pass_color = True, bounced, False
    b.normal_space = "OBJECT"
    b.margin = 0
    b.use_clear = True
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.bake(type=kind)
    n = image.size[0]
    a = np.empty(n * n * 4, "f4")
    image.pixels.foreach_get(a)
    if not a.any():
        raise RuntimeError(f"the baked picture {image.name} is empty")
    return a.reshape(n, n, 4)


def smooth_light(light, normal, rects, radius):
    """Soft light without grain: in each chart it is fitted, window by window, to where a point lies and how it is turned.
    What the relief does to the light stays, because the turning comes from a picture without grain. rects: (x, y, w, h).
    Points without alpha lie inside another thing; they are black and must not darken their neighbours."""
    from scipy.ndimage import uniform_filter
    out = light[..., :3].copy()
    size = 2 * radius + 1
    for x, y, w, h in rects:
        cut = np.s_[y:y + h, x:x + w]
        m = (light[cut][..., 3] > 0.5).astype("f4")
        if m.sum() < 4:
            continue
        mean = lambda a: uniform_filter(a * m, size, mode="constant")
        here = np.maximum(mean(np.ones_like(m)), 1e-6)
        n = normal[cut][..., :3] * 2 - 1
        n = n - (n * m[..., None]).sum((0, 1)) / m.sum()
        v, u = np.mgrid[:m.shape[0], :m.shape[1]].astype("f4") / radius
        f = [np.ones_like(m), n[..., 0], n[..., 1], n[..., 2], u - u.mean(), v - v.mean()]
        k = len(f)
        a = np.empty((*m.shape, k, k))
        for i in range(k):
            for j in range(i, k):
                a[..., i, j] = a[..., j, i] = mean(f[i] * f[j]) / here
        b = np.stack([np.stack([mean(f[i] * light[cut][..., c]) / here for c in range(3)], -1) for i in range(k)], -2)
        a[..., range(k), range(k)] += [1e-6, 4e-4, 4e-4, 4e-4, 4e-3, 4e-3]
        fit = np.linalg.solve(a, b)
        soft = sum(f[i][..., None] * np.stack([mean(fit[..., i, c]) / here for c in range(3)], -1) for i in range(k))
        out[cut] = np.where(m[..., None] > 0, soft, out[cut])
    return np.maximum(out, 0)


def calm(light, times=2):
    """Takes the grain out of a baked picture without softening edges, and fills the gaps between charts."""
    c, a = light[..., :3].copy(), light[..., 3] > 0.5
    for _ in range(times):
        ref = c.mean(-1)
        total, weight = c * a[..., None], a.astype("f4")
        for dy in (-2, -1, 0, 1, 2):
            for dx in (-2, -1, 0, 1, 2):
                if dx == dy == 0:
                    continue
                q, r, b = (np.roll(x, (dy, dx), (0, 1)) for x in (c, ref, a))
                w = b * np.exp(-((r - ref) / (0.09 * (ref + 0.08))) ** 2 - (dx * dx + dy * dy) / 5)
                total += q * w[..., None]
                weight = weight + w
        c = np.where(a[..., None], total / np.maximum(weight, 1e-6)[..., None], c)
    return fill_gaps(np.concatenate([c, light[..., 3:]], -1))


def fill_gaps(light):
    """Carries the light at the rim of each chart a few points further, so that no dark seam shows."""
    c, a = light[..., :3].copy(), light[..., 3] > 0.5
    for _ in range(8):
        total, weight = np.zeros_like(c), np.zeros(a.shape, "f4")
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)):
            b = np.roll(a, (dy, dx), (0, 1))
            total += np.roll(c, (dy, dx), (0, 1)) * b[..., None]
            weight += b
        new = ~a & (weight > 0)
        c[new] = total[new] / weight[new][:, None]
        a = a | new
    return c


def save_light(path, light):
    """8 bits of sqrt(light / 4)."""
    n = light.shape[0]
    im = bpy.data.images.new("out", n, n, alpha=False)
    im.colorspace_settings.name = "Non-Color"
    a = np.ones((n, n, 4), "f4")
    a[..., :3] = np.sqrt(np.clip(light / 4, 0, 1))
    im.pixels.foreach_set(a.ravel())
    im.filepath_raw, im.file_format = path, "PNG"
    im.save()
    bpy.data.images.remove(im)
