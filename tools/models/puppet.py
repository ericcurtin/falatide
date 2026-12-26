# SPDX-License-Identifier: Apache-2.0
"""Building blocks for clay puppets: shapes with paint, weights and morph targets, a skeleton with clips,
and a writer for .glb files.

Everything is in metres, Y up, the puppet looks along +Z and its left hand is at +X. Bones have no rest
rotation, so a pose is written in world axes relative to the parent bone.
"""

import json
import math
import multiprocessing
import struct

import numpy as np

CLAY, WOOD, GLAZE, GLASS, METAL = 0.0, 0.25, 0.5, 0.75, 1.0


# Colour ------------------------------------------------------------------------------------------------

def rgb(code):
    """#RRGGBB as linear light."""
    c = np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)]) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def mix(a, b, t):
    t = np.asarray(t, float)
    if t.ndim and np.ndim(a) and np.shape(a)[-1] == 3:
        t = t[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def ease(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def ramp(x, a, b):
    return ease((np.asarray(x, float) - a) / (b - a))


# Noise -------------------------------------------------------------------------------------------------

def _hash(i, seed):
    i = i.astype(np.int64)
    h = (i[..., 0] * 374761393 + i[..., 1] * 668265263 + i[..., 2] * 2147483647 + seed * 974634777) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 32767.5 - 1.0


def noise(p, scale=1.0, seed=0):
    """Smooth noise from -1 to 1 at points in space."""
    q = np.asarray(p, float) * scale
    i = np.floor(q)
    f = q - i
    f = f * f * (3 - 2 * f)
    out = 0.0
    for c in range(8):
        o = np.array([c & 1, c >> 1 & 1, c >> 2 & 1])
        w = np.prod(np.where(o == 1, f, 1 - f), axis=-1)
        out = out + w * _hash(i + o, seed)
    return out


# Vectors and turns -------------------------------------------------------------------------------------

def unit(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def quat(axis, degrees):
    a = math.radians(degrees) / 2
    return np.append(unit(axis) * math.sin(a), math.cos(a))


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return np.array([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz])


def qinv(q):
    return q * np.array([-1, -1, -1, 1])


def qmat(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def matq(m):
    t = np.trace(m)
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2, 1] - m[1, 2]) / s, (m[0, 2] - m[2, 0]) / s, (m[1, 0] - m[0, 1]) / s, s / 4]
    else:
        i = int(np.argmax(np.diag(m)))
        j, k = (i + 1) % 3, (i + 2) % 3
        s = math.sqrt(max(1 + m[i, i] - m[j, j] - m[k, k], 1e-12)) * 2
        q = [0, 0, 0, (m[k, j] - m[j, k]) / s]
        q[i], q[j], q[k] = s / 4, (m[j, i] + m[i, j]) / s, (m[k, i] + m[i, k]) / s
    return unit(np.array(q))


def slerp(a, b, t):
    d = float(np.dot(a, b))
    if d < 0:
        b, d = -b, -d
    if d > 0.9995:
        return unit(a + (b - a) * t)
    o = math.acos(d)
    return (a * math.sin((1 - t) * o) + b * math.sin(t * o)) / math.sin(o)


def turn(x=0, y=0, z=0):
    """Nod by x (down is positive), look to the left by y, lean by z (head to the right side is positive)."""
    return qmul(quat([0, 1, 0], y), qmul(quat([1, 0, 0], x), quat([0, 0, 1], z)))


def between(a, b):
    """The shortest turn from direction a to direction b."""
    a, b = unit(a), unit(b)
    d = float(np.dot(a, b))
    if d < -0.9999:
        return np.append(unit(np.cross(a, [0.3, 1, 0.2])), 0)
    return unit(np.append(np.cross(a, b), 1 + d))


def frame(ahead, up):
    """Columns: side, up, ahead."""
    z = unit(ahead)
    x = unit(np.cross(up, z))
    return np.stack([x, np.cross(z, x), z], axis=1)


def curve(points, t):
    """A smooth line through points, at t from 0 to 1."""
    p = np.asarray(points, float)
    if p.ndim == 1:
        p = p[:, None]
    n = len(p)
    t = np.clip(np.asarray(t, float), 0, 1) * (n - 1)
    i = np.minimum(t.astype(int), n - 2)
    f = (t - i)[..., None]
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    a, b, c, d = q[i], q[i + 1], q[i + 2], q[i + 3]
    out = 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f ** 2 + (3 * b - a - 3 * c + d) * f ** 3)
    return out[..., 0] if np.ndim(points) == 1 else out


# Shapes ------------------------------------------------------------------------------------------------

class Clay:
    """Triangles with paint, weights and morph targets, put together from many pieces."""

    def __init__(self, morphs=(), smooth=1):
        self.morphs = list(morphs)
        self.pos, self.tri, self.col, self.kind, self.bone, self.group = [], [], [], [], [], []
        self.fixed, self.label, self.glow, self.bias = [], [], [], []
        # How far from the skin light is measured. Pieces of one skin that lie in each other need more.
        self.off = 0.0025
        self.part = 'all'
        # Bends the points of a piece from the drawing to the person.
        self.space = None
        # How often each face of a grid is divided along rounded lines, and where not.
        self.smooth, self.plain, self.coarse = smooth, (), ()
        self.delta = {m: [] for m in self.morphs}
        self.count = 0
        self.pieces = 0

    def add(self, pos, tri, col, bone, kind=CLAY, morph=None, facing=None, ao=None, glow=0.0):
        """`bone` is a name or a dict of names to weights, one for each point. `morph` maps names to points.
        `facing` is the side an open sheet is seen from. A fixed `ao` also keeps the piece from being thinned out."""
        pos = np.asarray(pos, float).reshape(-1, 3)
        morph = {k: np.asarray(v, float).reshape(-1, 3) for k, v in (morph or {}).items()}
        if self.space is not None:
            pos, morph = self.space(pos), {k: self.space(v) for k, v in morph.items()}
        tri = np.asarray(tri, int).reshape(-1, 3)
        n = len(pos)
        a, b, c = (pos[tri[:, k]] - pos.mean(0) for k in range(3))
        side = np.sum(a * np.cross(b, c)) if facing is None else np.sum(np.cross(b - a, c - a) @ np.asarray(facing, float))
        if side < 0:
            tri = tri[:, ::-1]
        self.fixed.append(np.broadcast_to(np.asarray(np.nan if ao is None else ao, float), (n,)).copy())
        self.pos.append(pos)
        self.tri.append(tri + self.count)
        self.col.append(np.broadcast_to(np.asarray(col, float).reshape(-1, 3), (n, 3)).copy())
        self.glow.append(np.full(n, float(glow)))
        self.bias.append(np.full(n, self.off))
        self.kind.append(np.broadcast_to(np.asarray(kind, float), (n,)).copy())
        bone = {bone: 1.0} if isinstance(bone, str) else bone
        self.bone.append({k: np.broadcast_to(np.asarray(v, float).reshape(-1), (n,)).copy() for k, v in bone.items()})
        self.group.append(np.full(n, self.pieces))
        for m in self.morphs:
            moved = morph.get(m)
            self.delta[m].append(np.zeros((n, 3)) if moved is None else moved - pos)
        self.label.append(self.part)
        self.count += n
        self.pieces += 1

    def grid(self, pos, col, bone, kind=CLAY, morph=None, round_u=True, keep=None, facing=None, ao=None, glow=0.0):
        """Rows of points. With `round_u` each row is a closed ring. `keep` says which rows of faces stay."""
        pos = np.asarray(pos, float)
        if self.smooth > 1 and self.part not in self.plain:
            space, self.space = self.space, None
            if space is not None:
                pos, morph = space(pos), {k: space(np.asarray(v, float).reshape(pos.shape)) for k, v in (morph or {}).items()}
            smooth, self.smooth = self.smooth, 1
            self.grid(*rounded(smooth, 1 if self.part in self.coarse else smooth, pos, col, bone, kind, morph, round_u), round_u, keep, facing, ao, glow)
            self.space, self.smooth = space, smooth
            return
        rows, cols = pos.shape[:2]
        tri = []
        for r in range(rows - 1):
            if keep is not None and not keep[r]:
                continue
            for c in range(cols if round_u else cols - 1):
                a, b = r * cols + c, r * cols + (c + 1) % cols
                d, e = a + cols, b + cols
                quad = [(a, b, e), (a, e, d)] if (r + c) % 2 else [(a, b, d), (b, e, d)]
                tri += quad

        def flat(v, k):
            v = np.asarray(v, float)
            return np.broadcast_to(v, (rows, cols, k)) if k else np.broadcast_to(v, (rows, cols))
        bone = bone if isinstance(bone, str) else {k: flat(v, 0) for k, v in bone.items()}
        self.add(pos, tri, flat(col, 3), bone, flat(kind, 0).reshape(-1), morph, facing, ao, glow)

    # Turning the pieces into arrays

    def weights(self, bones):
        weight = np.zeros((self.count, len(bones)))
        at = 0
        for piece in self.bone:
            n = len(next(iter(piece.values())))
            for name, w in piece.items():
                weight[at:at + n, bones.index(name)] += w
            at += n
        order = np.argsort(-weight, axis=1)[:, :4]
        w4 = np.take_along_axis(weight, order, 1)
        w4 = w4 / w4.sum(1, keepdims=True)
        order[w4 == 0] = 0
        return order, w4

    def finish(self, bones, shape=None, poses=(), rays=64, reach=0.35, joints=()):
        """`shape` bends the points into a second pose; light is measured in both. What cannot be seen from
        anywhere in any of the `poses` is left out, but for the skin round `joints`, (place, radius), which other
        poses may open."""
        pos = np.vstack(self.pos)
        tri = np.vstack(self.tri)
        group = np.concatenate(self.group)
        a, b, c = (pos[tri[:, k]] for k in range(3))
        area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
        longest = np.max([np.linalg.norm(a - b, axis=1), np.linalg.norm(b - c, axis=1), np.linalg.norm(c - a, axis=1)], axis=0)
        tri = tri[area > longest * 1e-5]
        nor = normals(pos, tri, group)
        if self.smooth > 1:
            # Thumbs have been here: small dents in the clay.
            soft_ = np.isnan(np.concatenate(self.fixed)) & (np.concatenate(self.kind) < 0.1)
            pos = pos + nor * (soft_ * (0.0008 * noise(pos, 36, 77) + 0.0004 * noise(pos, 85, 78)))[:, None]
            nor = normals(pos, tri, group)
        col = np.vstack(self.col)
        skin = np.zeros(len(pos), bool)
        for at, r in joints:
            skin |= (np.linalg.norm(pos - at, axis=1) < r) & np.isin(group, [g for g, name in enumerate(self.label) if name == 'arms'])
        joints, weights = self.weights(bones)
        off = np.concatenate(self.bias)[:, None]
        ao = openness(pos, nor, tri, rays, reach, off)
        if shape is not None:
            bent = shape(pos, joints, weights)
            ao = 0.3 * ao + 0.7 * openness(bent, normals(bent, tri, group), tri, rays, reach, off)
        # Where hand and arm lie in each other it is dark, until a bend shows it.
        ao = np.where(skin, np.maximum(ao, 0.78), ao)
        fixed = np.concatenate(self.fixed)
        ao = np.where(np.isnan(fixed), ao, fixed)
        if poses:
            tri = tri[visible([bend(pos, joints, weights) for bend in poses], tri) | ~np.isnan(fixed[tri[:, 0]]) | skin[tri].all(1)]
        morph = {}
        for m in self.morphs:
            d = np.vstack(self.delta[m])
            morph[m] = (d, normals(pos + d, tri, group) - nor)
        self.tally = {}
        for g in group[tri[:, 0]]:
            self.tally[self.label[g]] = self.tally.get(self.label[g], 0) + 1
        used = np.unique(tri)
        new = np.full(len(pos), -1)
        new[used] = np.arange(len(used))
        return dict(pos=pos[used], nor=nor[used], col=col[used], ao=ao[used], kind=np.concatenate(self.kind)[used], glow=np.concatenate(self.glow)[used],
                    joints=joints[used], weights=weights[used], tri=new[tri],
                    morph={k: (a[used], b[used]) for k, (a, b) in morph.items()})


_job = None


def _call(i):
    return _job(i)


def many(job, items, workers=8):
    """Runs a job for each item in several processes. The order of the results is that of the items."""
    global _job
    _job = job
    with multiprocessing.get_context('fork').Pool(workers) as pool:
        return pool.map(_call, items, 1)


def _spline(p, knots, times, before=None, after=None):
    """Smooth lines through rows of points. `before` and `after` are rows past the ends, if there are any."""
    h = np.diff(knots)
    d = np.diff(p, axis=0) / h.reshape((-1,) + (1,) * (p.ndim - 1))
    m = np.empty_like(p)
    if len(p) > 2:
        w = (h[1:] / (h[:-1] + h[1:])).reshape((-1,) + (1,) * (p.ndim - 1))
        m[1:-1] = d[:-1] * w + d[1:] * (1 - w)
    m[0], m[-1] = d[0], d[-1]
    if before is not None:
        m[0] = (p[1] - before) / (2 * h[0])
    if after is not None:
        m[-1] = (after - p[-2]) / (2 * h[-1])
    i = np.clip(np.searchsorted(knots, times, 'right') - 1, 0, len(h) - 1)
    shape = (-1,) + (1,) * (p.ndim - 1)
    f, g = ((times - knots[i]) / h[i]).reshape(shape), h[i].reshape(shape)
    return (p[i] * (2 * f ** 3 - 3 * f ** 2 + 1) + m[i] * g * (f ** 3 - 2 * f ** 2 + f)
            + p[i + 1] * (3 * f ** 2 - 2 * f ** 3) + m[i + 1] * g * (f ** 3 - f ** 2))


def rounded(times, down, pos, col, bone, kind, morph, round_u):
    """A grid with more rows and columns on rounded lines through the old ones. Rows that lie on each other
    part two colours and stay sharp."""
    rows, cols = pos.shape[:2]
    col = np.broadcast_to(np.asarray(col, float), (rows, cols, 3))
    names = [] if isinstance(bone, str) else list(bone)
    rest = np.stack([np.broadcast_to(np.asarray(v, float), (rows, cols)) for v in [kind] + [bone[k] for k in names]], -1)
    flat = np.concatenate([col, rest], -1)
    # Rows
    gap = np.linalg.norm(np.diff(pos, axis=0), axis=-1).mean(1)
    first = np.flatnonzero(np.append(True, gap > 2e-5))
    last = np.append(first[1:] - 1, rows - 1)
    p = pos[first]
    wide = np.linalg.norm(np.diff(p, axis=0), axis=-1).mean(1)
    knots = np.append(0, np.cumsum(np.sqrt(np.maximum(wide, 1e-6))))
    parts = np.where(wide < 0.0035, 1, np.where((wide > 0.075) & (down > 1), down + 1, down))
    at, paint_ = [], []
    for i in range(len(first)):
        at.append(knots[i])
        paint_.append(flat[first[i]])
        if first[i] != last[i] and i < len(first):
            at.append(knots[i])
            paint_.append(flat[last[i]])
        if i < len(first) - 1:
            for j in range(1, parts[i]):
                f = j / parts[i]
                at.append(mix(knots[i], knots[i + 1], f))
                paint_.append(flat[last[i]] * (1 - f) + flat[first[i + 1]] * f)
    at, paint_ = np.array(at), np.array(paint_)
    point = [round_u and np.ptp(p[k], axis=0).max() < 1e-5 for k in (0, -1)]
    ring = len(p) > 3 and np.linalg.norm(p[0] - p[-1], axis=-1).max() < 1e-4

    def along(q):
        q = q[first]
        turned = lambda r: np.roll(r, cols // 2, 0) if cols % 2 == 0 else (np.roll(r, cols // 2, 0) + np.roll(r, cols // 2 + 1, 0)) / 2
        before = q[-2] if ring else turned(q[1]) if point[0] else None
        after = q[1] if ring else turned(q[-2]) if point[1] else None
        return _spline(q, knots, at, before, after)

    # Columns
    n = cols + 1 if round_u else cols
    span = np.linalg.norm(np.diff(np.concatenate([pos, pos[:, :1]], 1) if round_u else pos, axis=1), axis=-1).mean(0)
    line = np.append(0, np.cumsum(np.sqrt(np.maximum(span, 1e-6))))
    step = np.where(span < (0.0008 if round_u else 0.0035), 1, times)
    side = np.concatenate([line[i] + (line[i + 1] - line[i]) * np.arange(step[i]) / step[i] for i in range(n - 1)] + ([] if round_u else [line[-1:]]))

    def across(q, smooth=True):
        q = np.swapaxes(q, 0, 1)
        if round_u:
            q = np.concatenate([q, q[:1]])
        if smooth:
            out = _spline(q, line, side, q[-2] if round_u else None, q[1] if round_u else None)
        else:
            i = np.clip(np.searchsorted(line, side, 'right') - 1, 0, n - 2)
            f = ((side - line[i]) / (line[i + 1] - line[i])).reshape((-1, 1, 1))
            out = q[i] * (1 - f) + q[i + 1] * f
        return np.swapaxes(out, 0, 1)
    paint_ = across(paint_, False)
    done = lambda q: across(along(np.asarray(q, float).reshape(pos.shape)))
    bone = bone if isinstance(bone, str) else {k: paint_[..., 4 + i] for i, k in enumerate(names)}
    return done(pos), paint_[..., :3], bone, paint_[..., 3], {k: done(v) for k, v in (morph or {}).items()}


def normals(pos, tri, group):
    """Smooth normals, also over points that lie on each other in the same piece."""
    key = np.round(np.column_stack([pos * 20000, group]), 0).astype(np.int64)
    _, same = np.unique(key, axis=0, return_inverse=True)
    same = same.reshape(-1)
    a, b, c = pos[tri[:, 0]], pos[tri[:, 1]], pos[tri[:, 2]]
    face = np.cross(b - a, c - a)
    total = np.zeros((same.max() + 1, 3))
    for k, (p, q, r) in enumerate(((a, b, c), (b, c, a), (c, a, b))):
        angle = np.arccos(np.clip(np.sum(unit(q - p) * unit(r - p), 1), -1, 1))
        np.add.at(total, same[tri[:, k]], unit(face) * angle[:, None])
    return unit(total[same])


def openness(pos, nor, tri, rays, reach, off=0.0025):
    """How much of the sky each point sees, 1 for all of it."""
    k = np.arange(rays) + 0.5
    z = np.sqrt(1 - k / rays)
    a = k * math.pi * (1 + 5 ** 0.5)
    local = np.column_stack([np.cos(a) * np.sqrt(1 - z * z), np.sin(a) * np.sqrt(1 - z * z), z])
    side = unit(np.cross(nor, np.where(np.abs(nor[:, :1]) > 0.8, [[0, 1.0, 0]], [[1.0, 0, 0]])))
    other = np.cross(nor, side)
    start = pos + nor * off
    try:
        from mathutils.bvhtree import BVHTree
    except ImportError:
        return _openness_plain(start, side, other, nor, local, pos, tri, reach)
    tree = BVHTree.FromPolygons(pos.tolist(), tri.tolist())

    def some(part):
        out = []
        for i in part:
            lost = 0.0
            for d in (local @ np.stack([side[i], other[i], nor[i]])).tolist():
                hit = tree.ray_cast(start[i].tolist(), d, reach)
                if hit[0] is not None:
                    lost += (1 - hit[3] / reach) ** 0.5
            out.append(1 - lost / rays)
        return out
    return np.concatenate(many(some, np.array_split(np.arange(len(pos)), 16)))


def visible(shapes, tri):
    """Which triangles can be seen from outside, but for from far below."""
    from mathutils.bvhtree import BVHTree
    k = np.arange(240) + 0.5
    y = 1 - 1.45 * k / 240
    a = k * math.pi * (1 + 5 ** 0.5)
    ways = np.column_stack([np.cos(a) * np.sqrt(1 - y * y), y, np.sin(a) * np.sqrt(1 - y * y)])
    ways = ways[np.random.default_rng(5).permutation(240)]
    spots = np.array([[1, 1, 1], [20, 1, 1], [1, 20, 1], [1, 1, 20], [9, 9, 1], [1, 9, 9], [9, 1, 9],
                      [5, 2, 2], [2, 5, 2], [2, 2, 5]], float)
    spots /= spots.sum(1, keepdims=True)
    seen = np.zeros(len(tri), bool)
    for pos in shapes:
        tree = BVHTree.FromPolygons(pos.tolist(), tri.tolist())

        def some(part):
            return [i for i in part if clear(i)]

        def clear(i):
            corner = pos[tri[i]]
            n = unit(np.cross(corner[1] - corner[0], corner[2] - corner[0]))
            out = [w.tolist() for w in ways[ways @ n > 0.02]]
            for p in spots @ corner + n * 0.0004:
                p = p.tolist()
                if any(tree.ray_cast(p, w)[0] is None for w in out):
                    return True
            return False
        for found in many(some, np.array_split(np.flatnonzero(~seen), 16)):
            seen[found] = True
    return seen


def _openness_plain(start, side, other, nor, local, pos, tri, reach):
    v0 = pos[tri[:, 0]].astype(np.float32)
    e1 = pos[tri[:, 1]].astype(np.float32) - v0
    e2 = pos[tri[:, 2]].astype(np.float32) - v0
    out = np.ones(len(start))
    for i in range(len(start)):
        d = (local[::3] @ np.stack([side[i], other[i], nor[i]])).astype(np.float32)
        s = start[i].astype(np.float32) - v0
        q = np.cross(s, e1)
        h = np.cross(d[:, None], e2[None])
        det = np.einsum('tk,rtk->rt', e1, h)
        with np.errstate(all='ignore'):
            u = np.einsum('tk,rtk->rt', s, h) / det
            v = d @ q.T / det
            t = np.sum(e2 * q, 1)[None] / det
        t = np.where((np.abs(det) > 1e-14) & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0) & (t < reach), t, reach)
        out[i] = 1 - np.mean((1 - t.min(1) / reach) ** 0.5)
    return out


# Skeleton and clips ------------------------------------------------------------------------------------

class Rig:
    def __init__(self, bones):
        """`bones`: name, parent or None, place in the world. Parents come first."""
        self.names = [b[0] for b in bones]
        self.parent = [None if b[1] is None else self.names.index(b[1]) for b in bones]
        self.rest = np.array([b[2] for b in bones], float)

    def at(self, name):
        return self.rest[self.names.index(name)]

    def world(self, pose, lift=(0, 0, 0)):
        """Place and turn of every bone for the turns in `pose`, given relative to the parent."""
        place, spin = [], []
        for i, name in enumerate(self.names):
            q = pose.get(name, np.array([0, 0, 0, 1.0]))
            p = self.parent[i]
            if p is None:
                place.append(self.rest[i] + np.asarray(lift, float))
                spin.append(q)
            else:
                place.append(place[p] + qmat(spin[p]) @ (self.rest[i] - self.rest[p]))
                spin.append(qmul(spin[p], q))
        return place, spin

    def shape(self, pose, lift=(0, 0, 0)):
        """A function that bends points into a pose."""
        place, spin = self.world(pose, lift)
        turns = np.array([qmat(q) for q in spin])
        moves = np.array(place) - np.einsum('bij,bj->bi', turns, self.rest)

        def bend(pos, joints, weights):
            each = np.einsum('vkij,vj->vki', turns[joints], pos) + moves[joints]
            return np.einsum('vk,vki->vi', weights, each)
        return bend

    def limb(self, pose, lift, upper, lower, end, goal, pole, turn_end=None, roll=0.0):
        """Bend two bones so that `end` reaches `goal`, the joint pointing to `pole`. Sets three turns in `pose`."""
        for n in (upper, lower, end):
            pose.pop(n, None)
        place, spin = self.world(pose, lift)
        i, j, k = (self.names.index(n) for n in (upper, lower, end))
        base = spin[self.parent[i]]
        start = place[i]
        a = np.linalg.norm(self.rest[j] - self.rest[i])
        b = np.linalg.norm(self.rest[k] - self.rest[j])
        way = np.asarray(goal, float) - start
        far = np.clip(np.linalg.norm(way), abs(a - b) + 1e-4, (a + b) * 0.998)
        way = unit(way)
        out = unit(np.asarray(pole, float) - way * np.dot(pole, way))
        x = (a * a - b * b + far * far) / (2 * far)
        joint = start + way * x + out * math.sqrt(max(a * a - x * x, 0))
        tip = start + way * far
        first = qmul(between(qmat(base) @ (self.rest[j] - self.rest[i]), joint - start), base)
        second = qmul(between(qmat(first) @ (self.rest[k] - self.rest[j]), tip - joint), first)
        if turn_end is not None:
            # The lower arm takes part of the twist of the hand.
            axis = unit(tip - joint)
            rest = qmul(turn_end, qinv(second))
            twist = 2 * math.atan2(float(np.dot(rest[:3], axis)), float(rest[3]))
            twist = (twist + math.pi) % (2 * math.pi) - math.pi
            second = qmul(quat(axis, math.degrees(twist) * roll), second)
        pose[upper] = qmul(qinv(base), first)
        pose[lower] = qmul(qinv(first), second)
        pose[end] = qmul(qinv(second), turn_end if turn_end is not None else second)
        return tip


class Spring:
    """A hanging thing that follows late and swings on."""

    def __init__(self, stiff=60.0, damp=6.0):
        self.stiff, self.damp = stiff, damp
        self.x = self.v = None

    def step(self, goal, dt):
        goal = np.asarray(goal, float)
        if self.x is None:
            self.x, self.v = goal.copy(), np.zeros_like(goal)
        for _ in range(8):
            self.v += ((goal - self.x) * self.stiff - self.v * self.damp) * dt / 8
            self.x = self.x + self.v * dt / 8
        return self.x


def keys(table, t, length=None):
    """Values between keys (time, value). With `length` the end meets the start again."""
    times = np.array([k[0] for k in table], float)
    vals = np.array([np.atleast_1d(np.asarray(k[1], float)) for k in table])
    if length:
        t = t % length
        times = np.concatenate([[times[-1] - length], times, times[:2] + length])
        vals = np.vstack([vals[-1:], vals, vals[:2]])
    t = float(np.clip(t, times[0], times[-1]))
    i = int(np.clip(np.searchsorted(times, t, 'right') - 1, 0, len(times) - 2))
    n = len(times)

    def slope(j):
        if j in (0, n - 1):
            return np.zeros(vals.shape[1])
        a = (vals[j] - vals[j - 1]) / (times[j] - times[j - 1])
        b = (vals[j + 1] - vals[j]) / (times[j + 1] - times[j])
        # No swing past a key that is a turning point.
        return np.where(a * b <= 0, 0, 2 * a * b / np.where(a + b == 0, 1, a + b))
    h = times[i + 1] - times[i]
    f = (t - times[i]) / h
    out = (vals[i] * (2 * f ** 3 - 3 * f ** 2 + 1) + slope(i) * h * (f ** 3 - 2 * f ** 2 + f)
           + vals[i + 1] * (3 * f ** 2 - 2 * f ** 3) + slope(i + 1) * h * (f ** 3 - f ** 2))
    return out if len(out) > 1 else float(out[0])


# File --------------------------------------------------------------------------------------------------

def fewest(data, slack):
    """The pictures to keep so that straight lines between them stay within slack of all the others."""
    data = np.asarray(data, float)
    keep, todo = {0, len(data) - 1}, [(0, len(data) - 1)]
    while todo:
        a, b = todo.pop()
        if b - a < 2:
            continue
        t = (np.arange(a + 1, b) - a)[:, None] / (b - a)
        off = np.linalg.norm(data[a + 1:b] - (data[a] * (1 - t) + data[b] * t), axis=1)
        k = int(off.argmax())
        if off[k] > slack:
            keep.add(a + 1 + k)
            todo += [(a, a + 1 + k), (a + 1 + k, b)]
    return tuple(sorted(keep))


def write_glb(path, name, mesh, rig, clips, fps=30):
    """`clips`: name to a list of (pose, lift) for each picture."""
    blob, views, access = bytearray(), [], []

    def put(data, kind, target=None, bounds=False, normalized=False):
        data = np.ascontiguousarray(data)
        comp = {np.dtype('float32'): 5126, np.dtype('uint16'): 5123, np.dtype('uint8'): 5121}[data.dtype]
        while len(blob) % 4:
            blob.append(0)
        view = dict(buffer=0, byteOffset=len(blob), byteLength=data.nbytes)
        if target:
            view['target'] = target
        blob.extend(data.tobytes())
        views.append(view)
        acc = dict(bufferView=len(views) - 1, componentType=comp, count=len(data), type=kind)
        if normalized:
            acc['normalized'] = True
        if bounds:
            flat = data.reshape(len(data), -1)
            acc['min'], acc['max'] = flat.min(0).tolist(), flat.max(0).tolist()
        access.append(acc)
        return len(access) - 1

    f32 = lambda a: np.asarray(a, np.float32)
    attrs = dict(
        POSITION=put(f32(mesh['pos']), 'VEC3', 34962, True),
        NORMAL=put(f32(mesh['nor']), 'VEC3', 34962),
        COLOR_0=put(f32(np.column_stack([mesh['col'], mesh['ao']])), 'VEC4', 34962),
        TEXCOORD_0=put(f32(np.column_stack([mesh['kind'], mesh['glow']])), 'VEC2', 34962),
        JOINTS_0=put(mesh['joints'].astype(np.uint8), 'VEC4', 34962),
        WEIGHTS_0=put(f32(mesh['weights']), 'VEC4', 34962))
    targets = [dict(POSITION=put(f32(d), 'VEC3', 34962, True), NORMAL=put(f32(n), 'VEC3', 34962))
               for d, n in mesh['morph'].values()]
    index = put(mesh['tri'].astype(np.uint16).reshape(-1), 'SCALAR', 34963)
    nodes = []
    for i, bone in enumerate(rig.names):
        p = rig.parent[i]
        node = dict(name=bone, translation=(rig.rest[i] - (0 if p is None else rig.rest[p])).tolist())
        kids = [j for j, q in enumerate(rig.parent) if q == i]
        if kids:
            node['children'] = kids
        nodes.append(node)
    back = np.tile(np.eye(4), (len(rig.names), 1, 1))
    back[:, 3, :3] = -rig.rest
    skin = dict(joints=list(range(len(rig.names))), skeleton=0,
                inverseBindMatrices=put(f32(back).reshape(-1, 16), 'MAT4'))
    nodes.append(dict(name=name, mesh=0, skin=0))
    out = []
    for clip, frames in clips.items():
        times = {}
        channels, samplers = [], []

        def track(node, what, data, kind, slack):
            """Only the pictures between which a straight line would be wrong."""
            keep = fewest(data, slack)
            if keep not in times:
                times[keep] = put(f32(np.array(keep) / fps), 'SCALAR', None, True)
            samplers.append(dict(input=times[keep], output=put(f32(data[list(keep)]), kind), interpolation='LINEAR'))
            channels.append(dict(sampler=len(samplers) - 1, target=dict(node=node, path=what)))
        for i, bone in enumerate(rig.names):
            q = np.array([p.get(bone, [0, 0, 0, 1.0]) for p, _ in frames])
            for k in range(1, len(q)):
                if np.dot(q[k], q[k - 1]) < 0:
                    q[k] = -q[k]
            track(i, 'rotation', unit(q), 'VEC4', 0.0006)
        track(0, 'translation', np.array([rig.rest[0] + np.asarray(l, float) for _, l in frames]), 'VEC3', 0.00015)
        out.append(dict(name=clip, channels=channels, samplers=samplers))
    doc = dict(
        asset=dict(version='2.0', generator='Falatide models'), scene=0,
        scenes=[dict(nodes=[0, len(nodes) - 1])], nodes=nodes, skins=[skin], animations=out,
        meshes=[dict(name=name, weights=[0.0] * len(targets), extras=dict(targetNames=list(mesh['morph'])),
                     primitives=[dict(attributes=attrs, indices=index, material=0, targets=targets)])],
        materials=[dict(name='clay', pbrMetallicRoughness=dict(metallicFactor=0.0, roughnessFactor=0.75))],
        accessors=access, bufferViews=views, buffers=[dict(byteLength=len(blob))])
    text = json.dumps(doc, separators=(',', ':')).encode()
    text += b' ' * (-len(text) % 4)
    blob.extend(b'\0' * (-len(blob) % 4))
    with open(path, 'wb') as f:
        f.write(struct.pack('<III', 0x46546C67, 2, 28 + len(text) + len(blob)))
        f.write(struct.pack('<II', len(text), 0x4E4F534A) + text)
        f.write(struct.pack('<II', len(blob), 0x004E4942) + blob)
