# SPDX-License-Identifier: Apache-2.0
"""Every word of the course that can be picked up, as a small thing, and the pieces the exercises need.

    blender -b --factory-startup -P tools/models/things.py -- [CHAPTER ...] [pieces] [out=DIR] [jobs=N]

writes generated/models/things-1.glb to things-8.glb, one file for a chapter of three units, with a node for each
word that has `drawn = true`, and pieces.glb. A thing stands on its foot at the origin, its front to +Z, 0.30 m at most.
"""
import multiprocessing
import os
import sys
import time
import tomllib
import traceback
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from mathutils.geometry import convex_hull_2d

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True
import kit  # noqa: E402
import things_body  # noqa: E402,F401
import things_desk  # noqa: E402,F401
import things_food  # noqa: E402,F401
import things_home  # noqa: E402,F401
import things_nature  # noqa: E402,F401
import things_town  # noqa: E402,F401
import things_wear  # noqa: E402,F401
from things_kit import THINGS, Thing  # noqa: E402
from things_pieces import PIECES  # noqa: E402
from things_thin import thin  # noqa: E402

SIZE = 0.30
# Things are painted at four times their size, so that brush marks and dents have the measure of a thumb.
BIG = 4.0


def words(chapter):
    out = []
    for unit in range(chapter * 3 - 2, chapter * 3 + 1):
        with open(os.path.join(HERE, "../../content/a1/units/u%02d.toml" % unit), "rb") as f:
            out += [w["id"] for w in tomllib.load(f)["words"] if w.get("drawn")]
    return out


# What people lift from the counter is seen from below for a moment.
LIFTED = {*words(2), "bottle", "glass-of-water", "olive", "packet", "basket"}
# No thing has more triangles than this; most need far fewer.
MOST = 990
SLACK = 0.0020


def evening(g):
    """Pale things would take on the cold of the evening sky, so they get a trace of lamp light of their own.
    What shines by itself is held back, most of all what is red, green or blue: the light added is yellow."""
    for c, glow, kind in zip(g.c, g.glow, g.kind):
        warm = np.clip((np.minimum(c[:, 0], c[:, 1]) / np.maximum(c.max(1), 1e-3) - 0.38) / 0.15, 0, 1)
        warm[(kind == kit.GLASS) & (glow <= 0.6)] = 1
        glow *= 0.035 + 0.17 * warm
        glow += 0.055 * np.clip((c.min(1) - 0.35) / 0.4, 0, 1) * (glow < 0.05)


def close_foot(g):
    """A floor under everything open that touches the table."""
    low = min(v[:, 2].min() for v in g.v)
    near = low + 0.012
    first = 0
    whole = np.concatenate(g.v)
    closed = {f[0] for f in g.f if (whole[f, 2] < near).all()}
    for v, c in list(zip(g.v, g.c)):
        mine = range(first, first + len(v))
        first += len(v)
        ring = v[:, 2] < near
        if ring.sum() < 5 or closed & set(mine):
            continue
        p = v[ring]
        hull = [p[i] for i in convex_hull_2d([tuple(q[:2]) for q in p.tolist()])]
        g.add([(q[0], q[1], low + 0.001) for q in hull], [[0, i, i + 1] for i in range(1, len(hull) - 1)], c[ring].mean(0), face=(0, 0, -1))


def finish(g, size=None, hand=0.35, lifted=False):
    """Brings a thing to its size, with its foot at the origin, and paints it."""
    evening(g)
    if lifted:
        close_foot(g)
    v = np.concatenate(g.v)
    lo, hi = v.min(0), v.max(0)
    k = BIG if size is None else BIG * size / (hi - lo).max()
    middle = np.array([(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]])
    g.v = [(p - middle) * k for p in g.v]
    m = kit.Mesh(g, hand=hand, rays=28, ground=0.0)
    m.v = m.v / BIG
    full = m.tris()
    moved = thin(m, MOST, SLACK, below=lifted)
    m.v[:, 2] -= m.v[m.loop, 2].min()
    print(f"thin {g.name}: {full} to {m.tris()}, {moved * 1000:.1f} mm", flush=True)
    m.geo = None
    return m


def make(name):
    piece = name.startswith("piece:")
    g = Thing(name.split(":")[-1])
    if piece:
        PIECES[g.name](g)
        return finish(g, None, 0.2)
    THINGS[name](g)
    return finish(g, SIZE, lifted=name in LIFTED)


def attempt(name):
    try:
        return make(name)
    except Exception as e:
        where = traceback.extract_tb(e.__traceback__)[-1]
        return f"{name}: {type(e).__name__}: {e} ({os.path.basename(where.filename)}:{where.lineno})"


def main():
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    options = dict(a.split("=", 1) for a in args if "=" in a)
    asked = [a for a in args if "=" not in a] or [*"12345678", "pieces"]
    out = os.path.abspath(options.get("out", "generated/models"))
    os.makedirs(out, exist_ok=True)
    began = time.time()
    files = {}
    for a in asked:
        if a == "pieces":
            files["pieces"] = ["piece:" + n for n in PIECES]
        else:
            files["things-" + a] = words(int(a))
    lost = [w for names in files.values() for w in names if ":" not in w and w not in THINGS]
    if lost:
        raise SystemExit("nobody has drawn: " + " ".join(lost))
    todo = [w for names in files.values() for w in names]
    with ProcessPoolExecutor(int(options.get("jobs", 6)), multiprocessing.get_context("fork")) as pool:
        made = dict(zip(todo, pool.map(attempt, todo)))
    faults = [m for m in made.values() if isinstance(m, str)]
    if faults:
        raise SystemExit("\n".join(faults))
    for file, names in files.items():
        nodes = []
        for n in names:
            word = n.split(":")[-1]
            # Whatever is called water is painted as the sea, so a word of that name holds its shape in a node inside.
            sea = word.startswith("water")
            nodes += [(word, (0, 0, 0), None, None), ("thing-" + word, made[n], None, word)] if sea else [(word, made[n], None, None)]
        kit.write_glb(f"{out}/{file}.glb", nodes)
    print(f"{len(todo)} things in {time.time() - began:.0f} s")


if __name__ == "__main__":
    main()
