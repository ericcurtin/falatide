# SPDX-License-Identifier: Apache-2.0
"""Fewer triangles for the small things: what no camera sees goes, then points whose loss shows least.

Points are never moved, only merged into a neighbour, so paint and soft normals stay those of the full model.
"""
import heapq
import math

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

# Directions a thing is looked at from: (degrees round it from the front, degrees up).
FRONT = [(a, h) for h in (4, 28, 58) for a in (-100, -70, -45, -20, 0, 20, 45, 70, 100)] + [(0, 88)]
BELOW = [(a, h) for h in (-14, -35) for a in (-70, -25, 25, 70)]
BACK = [(a, h) for h in (10, 45) for a in (130, 180, 230)]


def _ways(angles):
    out = []
    for a, h in angles:
        a, h = math.radians(a), math.radians(h)
        out.append(Vector((math.sin(a) * math.cos(h), -math.cos(a) * math.cos(h), math.sin(h))))
    return out


def sight(v, tris, reach, below=False):
    """For each triangle 1 when it is seen from the front half, less when only from behind, 0 when never."""
    tree = BVHTree.FromPolygons(v.tolist(), tris.tolist())
    front, back = _ways(FRONT), _ways(BACK + BELOW if below else BACK)
    out = np.zeros(len(tris))
    p = v[tris]
    n = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    size = np.linalg.norm(n, axis=1)
    n /= np.maximum(size, 1e-15)[:, None]
    few = np.array([[1, 1, 1], [8, 1, 1], [1, 8, 1], [1, 1, 8], [5, 5, .4], [5, .4, 5], [.4, 5, 5]])
    many = np.array([[i + .15, j + .15, 6 - i - j + .15] for i in range(7) for j in range(7 - i)])
    few, many = (w / w.sum(1)[:, None] for w in (few, many))
    big = (reach * 0.12) ** 2
    r = np.sqrt(np.random.default_rng(3).random((160, 2)))
    # Large faces are looked at again closely: a slit between two doors is enough to be seen.
    more = np.stack([1 - r[:, 0], r[:, 0] * (1 - r[:, 1] ** 2), r[:, 0] * r[:, 1] ** 2], 1)

    def look(i, weights, side=1):
        a = Vector(n[i] * side)
        spots = [Vector(q) for q in weights @ p[i] + n[i] * side * reach * 4e-4]
        for ways, worth in ((front, 1.0), (back, 0.2)):
            ways = [w for w in ways if w.dot(a) > 0.03]
            if any(tree.ray_cast(q, w, reach * 3)[0] is None for w in ways for q in spots):
                return worth
        return 0

    wrong = np.zeros(len(tris))
    for i in range(len(tris)):
        if size[i] < 1e-14:
            continue
        large = size[i] > big
        out[i] = look(i, many if large else few) or (look(i, more) if large else 0)
        if not out[i] and look(i, few, -1):
            wrong[i] = size[i]
    return out, wrong


def thin(mesh, most, slack, fair=600, below=False):
    """Thins a painted Mesh to at most `most` triangles, and further while a merge moves the surface by less than
    slack: half as much again where there are more than is fair, half of it where there are few. Returns the largest
    move it needed."""
    g = mesh.geo
    v = mesh.v
    tri, cor = [], []
    for i, f in enumerate(mesh.faces):
        s = mesh.start[i]
        for k in range(1, len(f) - 1):
            tri.append((f[0], f[k], f[k + 1]))
            cor.append((s, s + k, s + k + 1))
    tri = np.array(tri)
    reach = (v.max(0) - v.min(0)).max()
    whole_size = np.ptp(np.concatenate(g.v), 0).max()
    seen, wrong = sight(v, tri, reach, below)
    shell_of = np.repeat(np.arange(len(g.v)), [len(x) for x in g.v])
    for s in set(shell_of[tri[wrong > 0, 0]].tolist()):
        mine = shell_of[tri[:, 0]] == s
        if wrong[mine].sum() > 5e-4 * reach ** 2 and not seen[mine].any():
            print(f"{g.name}: a piece in {np.round(g.c[s][0], 2)} is inside out")
    # Pieces of the same paint count as one where they meet, such as a board and its edge.
    paints = {}
    same = []
    for i, c in enumerate(g.c):
        one = i not in g.kept and np.ptp(c, 0).max() < 1e-9 and np.ptp(g.glow[i]) < 1e-9
        same.append(paints.setdefault((*np.round(c[0], 6), g.kind[i][0], g.glow[i][0]) if one else i, i))
    size = [max(np.ptp(x, 0).max() * reach / whole_size, 1e-9) for x in g.v]
    piece = np.array(same)[shell_of]
    _, spot = np.unique(np.round(v, 5), axis=0, return_inverse=True)
    spot = spot.ravel()
    place = {}
    for i, s in enumerate(spot):
        place.setdefault(int(s), tuple(float(x) for x in v[i]))
    # Which paint and which normals a point offers to each piece it belongs to.
    offer = {}
    for t, c in zip(tri, cor):
        for a, b in zip(t, c):
            offer.setdefault((int(piece[a]), int(spot[a])), []).append((int(a), tuple(mesh.corner[b])))

    faces, shell, around = {}, {}, {}
    for i, t in enumerate(tri):
        q = tuple(int(x) for x in spot[t])
        if seen[i] and len(set(q)) == 3:
            faces[i], shell[i] = q, int(piece[t[0]])
            for p in q:
                around.setdefault(p, set()).add(i)

    def normal(a, b, c):
        ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
        wx, wy, wz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
        x, y, z = uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx
        k = math.sqrt(x * x + y * y + z * z)
        return (x / k, y / k, z / k, k) if k > 1e-14 else (0.0, 0.0, 0.0, 0.0)

    quad = {p: np.zeros(10) for p in around}

    def plane(p, n, q, w):
        a, b, c = n
        d = -(a * q[0] + b * q[1] + c * q[2])
        quad[p] += w * np.array((a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d))

    hem = {}
    for i, q in faces.items():
        x, y, z, k = normal(*(place[p] for p in q))
        for j in range(3):
            plane(q[j], (x, y, z), place[q[0]], float(seen[i]))
            e = (q[j], q[(j + 1) % 3])
            hem.setdefault((min(e), max(e)), []).append((i, (x, y, z)))
    whole = {}
    for t in tri:
        q = [int(x) for x in spot[t]]
        for j in range(3):
            e = (q[j], q[(j + 1) % 3])
            whole[min(e), max(e)] = whole.get((min(e), max(e)), 0) + 1
    for (a, b), fs in hem.items():
        if len(fs) == 2 and shell[fs[0][0]] == shell[fs[1][0]]:
            continue
        # An edge that was open or changes paint is kept in its line; one left where hidden parts went is free.
        w = 0.7 if len(fs) >= 2 or whole[a, b] == len(fs) else 0.12
        pa, pb = place[a], place[b]
        d = [pb[k] - pa[k] for k in range(3)]
        for i, n in fs:
            x, y, z, k = normal((0, 0, 0), d, n)
            if k:
                for p in (a, b):
                    plane(p, (x, y, z), pa, w * float(seen[i]))

    def near(p):
        return {q for i in around[p] for q in faces[i]} - {p}

    def shared(a, b):
        return around[a] & around[b]

    def seam(a, b):
        s = shared(a, b)
        return len(s) != 2 or len({shell[i] for i in s}) != 1

    # A bead may move less than a wall.
    strict = {}
    for i, q in faces.items():
        k = max(1.0, (slack / (0.2 * size[shell_of[tri[i][0]]])) ** 2)
        for p in q:
            strict[p] = max(strict.get(p, 1.0), k)

    # Where paint runs from one colour to another, a merge may not wipe it out.
    tones = {}
    for (s, p), o in offer.items():
        if s not in g.kept and np.ptp(g.c[s], 0).max() > 0.02:
            tones.setdefault(p, []).append(tuple(mesh.c[o[0][0]]))

    def cost(a, b):
        x, y, z = place[b]
        q = quad[a] + quad[b] * 0.5
        e = q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x + q[4] * y * y + 2 * q[5] * y * z + 2 * q[6] * y + q[7] * z * z + 2 * q[8] * z + q[9]
        # Of equal merges the shortest first, which keeps triangles compact.
        if a in tones:
            e += (0.02 * reach) ** 2 * min((sum((p - q) ** 2 for p, q in zip(s, t)) for s in tones[a] for t in tones.get(b, tones[a])), default=0)
        return max(e, 0.0) * strict[a] + 2e-5 * sum((place[a][k] - place[b][k]) ** 2 for k in range(3))

    def allowed(a, b):
        s = shared(a, b)
        if not s or len(s) > 2:
            return False
        for i in around[a]:
            if (shell[i], b) not in offer or shell[i] in g.kept:
                return False
        ring = near(a)
        seams = [q for q in ring if seam(a, q)]
        if seams and (b not in seams or len(seams) != 2):
            return False
        if len(ring & near(b)) != len(s):
            return False
        for i in around[a] - s:
            q = faces[i]
            old = normal(*(place[p] for p in q))
            new = normal(*(place[b if p == a else p] for p in q))
            if new[3] < 1e-10 or old[0] * new[0] + old[1] * new[1] + old[2] * new[2] < 0.45:
                return False
        return True

    stamp = {p: 0 for p in around}
    heap = []

    def push(a, b):
        heapq.heappush(heap, (cost(a, b), a, b, stamp[a], stamp[b]))

    for a in around:
        for b in near(a):
            push(a, b)
    worst = 0.0
    slack2 = slack * slack
    while heap:
        c, a, b, sa, sb = heapq.heappop(heap)
        if a not in around or b not in around or stamp[a] != sa or stamp[b] != sb:
            continue
        n = len(faces)
        if n <= most and c > slack2 * (2.25 if n > fair else 1 if n > fair * 0.75 else 0.2):
            break
        if not allowed(a, b):
            continue
        ring = near(a)
        for i in list(shared(a, b)):
            for p in faces[i]:
                around[p].discard(i)
            del faces[i], shell[i]
        for i in around.pop(a):
            faces[i] = tuple(b if p == a else p for p in faces[i])
            around[b].add(i)
        quad[b] = quad[b] + quad[a]
        worst = max(worst, c)
        touched = [q for q in ring | {b} if q in around]
        for q in touched:
            if not around[q]:
                del around[q]
        touched = [q for q in touched if q in around]
        for q in touched:
            stamp[q] += 1
        done = set()
        for q in touched:
            for r in near(q):
                for e in ((q, r), (r, q)):
                    if e not in done:
                        done.add(e)
                        push(*e)

    # Back to a mesh: each corner takes the paint of its piece and the soft normal nearest to its face.
    keys = list(faces)
    loop, corner = [], []
    for i in keys:
        n = normal(*(place[p] for p in faces[i]))[:3]
        for p in faces[i]:
            at, soft = max(offer[shell[i], p], key=lambda o: o[1][0] * n[0] + o[1][1] * n[1] + o[1][2] * n[2])
            loop.append(at)
            # On matt flat boards the shading of a lost bevel would show; on glaze a hard corner would flash.
            corner.append(soft if soft[0] * n[0] + soft[1] * n[1] + soft[2] * n[2] > (0.75 if mesh.kind[at] == 0 else 0.35) else n)
    mesh.loop, mesh.corner = np.array(loop), np.array(corner)
    mesh.faces = [loop[k:k + 3] for k in range(0, len(loop), 3)]
    mesh.start = np.arange(0, len(loop) + 1, 3)
    return math.sqrt(worst)
