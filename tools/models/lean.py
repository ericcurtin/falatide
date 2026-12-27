# SPDX-License-Identifier: Apache-2.0
"""Fewer triangles for a finished place, where nobody can tell: the light maps still fit.

A point is merged into a neighbour only when everything it carried, and all points merged before it, are still found on
the new triangles: the place within about a pixel, the paint, the soft normal and the place in the light map.
"""
import heapq
import math

import numpy as np

# A pixel of a phone is about this many metres wide for each metre from the eye.
PIXEL = 0.00030
# How far off a point may be: paint, openness, kind, glow, normal, and points of the light map.
FAR = np.array([0.022] * 3 + [0.05, 0.05, 0.04] + [0.16] * 3 + [1.0] * 2)


def _corners(mesh, size):
    """What each corner says besides its place, in the order of FAR."""
    q = mesh.loop
    lit = getattr(mesh, "light_uv", None)
    lit = np.zeros((len(q), 2)) if lit is None else lit * size
    return np.column_stack([mesh.c[q], mesh.ao[q], mesh.kind[q], mesh.glow[q], mesh.corner, lit])


def lean(mesh, pick=None, eyes=((0, -9, 2.6),), size=2048, pixel=PIXEL):
    """The faces `pick` of a mesh as a leaner one. eyes: where cameras can be, for what a pixel is."""
    faces, face, first = {}, {}, []
    said = _corners(mesh, size)
    part = np.repeat(mesh.geo.welds, [len(x) for x in mesh.geo.v])
    _, spot = np.unique(np.column_stack([part, np.round(mesh.v, 5)]), axis=0, return_inverse=True)
    spot = spot.ravel()
    place = np.zeros((spot.max() + 1, 3))
    place[spot] = mesh.v
    k = 0
    for i in range(len(mesh.faces)) if pick is None else pick:
        s, n = mesh.start[i], mesh.start[i + 1] - mesh.start[i]
        for j in range(1, n - 1):
            c = (int(s), int(s + j), int(s + j + 1))
            q = tuple(int(spot[mesh.loop[x]]) for x in c)
            if len(set(q)) == 3:
                faces[k], face[k] = q, c
                first.append(i)
                k += 1
    before = len(faces)
    slack = np.min([np.linalg.norm(place - np.array(e), axis=1) for e in eyes], axis=0) * pixel
    face = shrink(place, faces, face, said, slack)
    out = object.__new__(type(mesh))
    out.name, out.geo, out.pivot, out.v = mesh.name, None, mesh.pivot, mesh.v
    out.c, out.ao, out.kind, out.glow = mesh.c, mesh.ao, mesh.kind, mesh.glow
    cor = np.array([face[i] for i in sorted(face)]).ravel()
    out.loop, out.corner = mesh.loop[cor], mesh.corner[cor]
    if getattr(mesh, "light_uv", None) is not None:
        out.light_uv = mesh.light_uv[cor]
    out.faces = [out.loop[x:x + 3] for x in range(0, len(cor), 3)]
    out.start = np.arange(0, len(cor) + 1, 3)
    # Which face of the full mesh each one was.
    out.was = np.array([first[i] for i in sorted(face)])
    return out, before


def shrink(place, faces, face, said, slack, wrong=FAR, most=0):
    """Merges points until nothing more may go or `most` triangles are left, the least visible first.
    faces: the points of each triangle; face: its corners, whose words are in `said`; slack: metres for each point."""
    _, key = np.unique(np.round(said, 4), axis=0, return_inverse=True)
    key = key.ravel()
    around = {}
    for i, q in faces.items():
        for p in q:
            around.setdefault(p, set()).add(i)
    owed = {i: [] for i in faces}

    def near(p):
        return {q for i in around[p] for q in faces[i]} - {p}

    def rim(p):
        """Neighbours along an open edge."""
        many = {}
        for i in around[p]:
            for q in faces[i]:
                many[q] = many.get(q, 0) + (q != p)
        return [q for q, m in many.items() if m == 1]

    def attempt(a, b):
        """How far off everything is when a goes into b, 1 for as far as allowed, and the new corners."""
        shared = around[a] & around[b]
        if not 1 <= len(shared) <= 2 or len(near(a) & near(b)) != len(shared):
            return None
        edge = rim(a)
        if edge:
            if b not in edge or len(edge) != 2:
                return None
            other = edge[0] if edge[1] == b else edge[1]
            d = place[other] - place[b]
            t = np.clip((place[a] - place[b]) @ d / max(d @ d, 1e-12), 0, 1)
            if np.linalg.norm(place[b] + d * t - place[a]) > slack[a]:
                return None
        elif len(shared) != 2 or len(rim(b)) and len(rim(b)) != 2:
            return None
        # A face takes over the corner that b has on the same side of a seam.
        side = {}
        for i in shared:
            side.setdefault(key[face[i][faces[i].index(a)]], face[i][faces[i].index(b)])
        new = {}
        for i in around[a] - shared:
            j = faces[i].index(a)
            c = side.get(key[face[i][j]])
            if c is None:
                return None
            new[i] = tuple(c if x == j else face[i][x] for x in range(3))
        if not new:
            return None
        ids = list(new)
        old = place[[faces[i] for i in ids]]
        tri = place[[[b if p == a else p for p in faces[i]] for i in ids]]
        n0 = np.cross(old[:, 1] - old[:, 0], old[:, 2] - old[:, 0])
        n1 = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
        l0, l1 = np.linalg.norm(n0, axis=1), np.linalg.norm(n1, axis=1)
        if (l1 < 1e-9).any() or ((n0 * n1).sum(1) < 0.75 * l0 * l1).any():
            return None
        # Slivers flicker.
        long = np.max([np.linalg.norm(tri[:, x] - tri[:, x - 1], axis=1) for x in range(3)], axis=0)
        if (l1 / long < np.minimum(0.06 * long, l0 / long * 0.5)).any():
            return None
        due = [d for i in around[a] for d in owed[i]] + [(place[a], said[c], slack[a]) for c in {face[i][faces[i].index(a)] for i in around[a]}]
        at, tell, may = (np.array(x) for x in zip(*due))
        # The nearest point of each new triangle to each point that is owed.
        e1, e2 = tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
        w = at[:, None] - tri[None, :, 0]
        aa, bb, ab = (e1 * e1).sum(1), (e2 * e2).sum(1), (e1 * e2).sum(1)
        wa, wb = (w * e1).sum(2), (w * e2).sum(2)
        den = aa * bb - ab * ab
        u, v = (bb * wa - ab * wb) / den, (aa * wb - ab * wa) / den
        bary = np.maximum(np.stack([1 - u - v, u, v], 2), 0)
        bary /= bary.sum(2, keepdims=True)
        off = np.linalg.norm((bary[..., None] * tri[None]).sum(2) - at[:, None], axis=2) / may[:, None]
        words = np.array([[said[c] for c in new[i]] for i in ids])
        lies = np.abs((bary[..., None] * words[None]).sum(2) - tell[:, None]) / wrong
        worst = np.maximum(off, lies.max(2))
        best = worst.argmin(1)
        far = worst[np.arange(len(at)), best].max()
        return (far, new, shared, [(due[x], ids[y]) for x, y in enumerate(best)]) if far <= 1 else None

    stamp = dict.fromkeys(around, 0)
    heap = []

    def push(a, b):
        r = attempt(a, b)
        if r:
            heapq.heappush(heap, (r[0] + 0.02 * float(np.linalg.norm(place[a] - place[b])), a, b, stamp[a], stamp[b]))

    for a in list(around):
        for b in near(a):
            push(a, b)
    while heap and len(faces) > most:
        _, a, b, sa, sb = heapq.heappop(heap)
        if a not in around or b not in around or stamp[a] != sa or stamp[b] != sb:
            continue
        r = attempt(a, b)
        if not r:
            continue
        _, new, shared, due = r
        ring = near(a)
        for i in shared:
            for p in faces[i]:
                around[p].discard(i)
            del faces[i], face[i], owed[i]
        for i in around.pop(a):
            faces[i] = tuple(b if p == a else p for p in faces[i])
            face[i], owed[i] = new[i], []
            around[b].add(i)
        for d, i in due:
            owed[i].append(d)
        touched = [q for q in ring | {b} if around.get(q)]
        for q in ring:
            if q in around and not around[q]:
                del around[q]
        for q in touched:
            stamp[q] += 1
        done = set()
        for q in touched:
            for r in near(q):
                done |= {(q, r), (r, q)}
        for e in done:
            push(*e)
    return face


def joined(name, meshes, pivot=None):
    """Several meshes as one, which is drawn at once."""
    out = object.__new__(type(meshes[0]))
    out.name, out.geo = name, None
    out.pivot = np.array(meshes[0].pivot if pivot is None else pivot, float)
    first = np.cumsum([0] + [len(m.v) for m in meshes])
    for k in ("v", "c", "ao", "kind", "glow", "corner"):
        setattr(out, k, np.concatenate([getattr(m, k) for m in meshes]))
    out.loop = np.concatenate([m.loop + f for m, f in zip(meshes, first)])
    if all(getattr(m, "light_uv", None) is not None for m in meshes):
        out.light_uv = np.concatenate([m.light_uv for m in meshes])
    ends = np.cumsum([0] + [len(m.loop) for m in meshes])
    out.start = np.concatenate([[0]] + [m.start[1:] + e for m, e in zip(meshes, ends)])
    out.faces = [out.loop[a:b] for a, b in zip(out.start, out.start[1:])]
    if all(getattr(m, "piece", None) is not None for m in meshes):
        out.piece = np.concatenate([m.piece for m in meshes])
    return out


def side(mesh, eyes, turns=False):
    """Which faces of a part somebody can see. turns: from all around and not only from the eyes."""
    import kit
    if turns:
        r = 9.0
        at = mesh.v.mean(0)
        eyes = [at + r * np.array([math.cos(a) * math.cos(h), math.sin(a) * math.cos(h), math.sin(h)]) for h in np.radians((-25, 5, 35, 65)) for a in np.linspace(0, 2 * math.pi, 13)[:-1]]
    if not hasattr(mesh, "seen"):
        kit.seen_from(mesh, eyes)
    return [i for i, s in enumerate(mesh.seen) if s]
