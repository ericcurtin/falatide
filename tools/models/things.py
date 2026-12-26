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


# No thing has more triangles than this; most need far fewer.
MOST = 990
SLACK = 0.0014


def finish(g, size=None, hand=0.35):
    """Brings a thing to its size, with its foot at the origin, and paints it."""
    v = np.concatenate(g.v)
    lo, hi = v.min(0), v.max(0)
    k = BIG if size is None else BIG * size / (hi - lo).max()
    middle = np.array([(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]])
    g.v = [(p - middle) * k for p in g.v]
    m = kit.Mesh(g, hand=hand, rays=28, ground=0.0)
    m.v = m.v / BIG
    full = m.tris()
    moved = thin(m, MOST, SLACK)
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
    return finish(g, SIZE)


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
        kit.write_glb(f"{out}/{file}.glb", [(n.split(":")[-1], made[n], None, None) for n in names])
    print(f"{len(todo)} things in {time.time() - began:.0f} s")


if __name__ == "__main__":
    main()
