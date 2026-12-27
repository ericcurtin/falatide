# SPDX-License-Identifier: Apache-2.0
"""A place gets its colours back in 24 pieces, one for each stage. Which name belongs to which piece is written in
places/NAME.toml; the scripts give each face its name with Geo.piece, and parts go by the name of their node."""
import json
import os
import tomllib

import numpy as np

import kit
from kit import Mesh


def table(place):
    """The pieces by number, and the number of each name."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "places", f"{place}.toml"), "rb") as f:
        all_ = {int(k): v for k, v in tomllib.load(f).get("piece", {}).items()}
    return all_, {name: k for k, v in all_.items() for name in v["of"]}


def belongs(node, names):
    """A part belongs to the name of its node, or to its first word: gull-1 to gull."""
    return node if node in names else node.split("-")[0]


def reach(place, pieces, meshes):
    """How far the pieces reach from their centres. The table has to say the same."""
    faults = []
    for k, own in pieces.items():
        spots = [m.v[m.faces[i]] for m in meshes for i in np.flatnonzero(m.piece == k)]
        if not spots:
            continue
        spots = kit.up(np.concatenate(spots))
        middle = np.array(own.get("centre", np.round((spots.min(0) + spots.max(0)) / 2, 2)))
        far = round(float(np.linalg.norm(spots - middle, axis=1).max()) + 0.005, 2)
        if abs(own.get("far", 0) - far) > 0.03:
            faults.append(f"[piece.{k}] centre = {middle.tolist()} far = {far}")
    print("\n".join([f"places/{place}.toml should say:"] + faults) if faults else f"places/{place}.toml: the pieces reach as far as it says")


def draft(path, static, parts, names, water=None, spots=None, shots=None):
    """Only triangles, their paint and the name of what they belong to, for a drawing of the pieces."""
    rows = []
    for name, m in [("", static)] + [(n, m) for n, m in parts if isinstance(m, Mesh)] + ([("water", water[0])] if water else []):
        for k, f in enumerate(m.faces):
            p = m.v[list(f)]
            own = m.geo.pieces[k] if not name else water[1](*p.mean(0)[:2]) if name == "water" else belongs(name, names)
            rows += [(own or "nothing", p[[0, j, j + 1]], m.c[list(f)].mean(0)) for j in range(1, len(f) - 1)]
    # Where people and things stand, in the axes of the game, and the cameras.
    stand = {n: [float(x) for x in kit.up(np.array([s.pivot]))[0]] for n, s in (spots or {}).items()}
    np.savez(path, about=json.dumps(dict(spots=stand, shots=shots or {})), own=np.array([r[0] for r in rows]), tri=np.array([r[1] for r in rows], np.float32), paint=np.array([r[2] for r in rows], np.float32))
