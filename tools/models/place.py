# SPDX-License-Identifier: Apache-2.0
"""Runs the making of a place: what stands still, what moves, where people and things go, light, files and previews.

A script of a place gives a Place to run(). Options as in harbour.py; people=NAME,NAME puts finished people on
spot-a and spot-b of the previews, things=yes puts blocks on the slots and finds. light=quick bakes nothing and
shows everything as if it stood in the open, which is enough to judge shapes.
"""
import math
import os
import sys
import time
import tomllib

import bpy
import numpy as np

import kit
import look
from kit import Geo, Mesh, Spot

TALL, WIDE = (720, 1640, 49.3), (1600, 900, 34.4)


class Place:
    """name; zones: names of the static meshes by Geo.zone; build(g): what stands still; parts(): (name, Mesh or Spot, parent)
    list of what moves; spots: name to Spot; shots: "wide", "talk", "table" to two of (looked at with Y up, away, yaw, pitch), for
    an upright and a wide screen; lamps: (point, strength) list; fill: see look.bake_light. What comes back with the colour, and how it moves, is in places/NAME.toml.
    water(solid): the Mesh of the water, which gets the shade of the solid ones."""

    def __init__(self, name, zones, build, parts, spots, shots, lamps, people=(), hand=1.0, fill=(), water=None):
        self.fill, self.water, self.sheet = fill, water, None
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "places", f"{name}.toml"), "rb") as file:
            self.habits = tomllib.load(file)
        self.name, self.zones, self.build, self.parts, self.spots = name, zones, build, parts, spots
        self.shots, self.lamps, self.people, self.hand = shots, lamps, people, hand


def eye(shot, yaw=0.0, pitch=0.0, away=1.0):
    """Where the camera of a shot is, with Z up."""
    (x, y, z), far, a, p = shot
    a, p, far = a + yaw, p + pitch, far * away
    return x + far * math.cos(p) * math.sin(a), -z - far * math.cos(p) * math.cos(a), y + far * math.sin(p)


def eyes(place):
    """All about where a camera can be: each shot as the finger turns it, and half way between shots."""
    out = [eye(s, y, p) for pair in place.shots.values() for s in pair for y, p in ((0, 0), (0.36, 0), (-0.36, 0), (0.18, 0.08), (-0.18, -0.06))]
    still = [eye(s) for pair in place.shots.values() for s in pair]
    out += [tuple((np.array(a) + b) / 2) for i, a in enumerate(still) for b in still[i + 1:]]
    return out


def slots(x, y, z, apart=0.42, turn=0.0):
    """Two rows of four on a level surface, 1 to 4 in the row further back. (x, y) is their middle."""
    out = {}
    for i in range(8):
        out[f"slot-{i + 1}"] = Spot((x + (i % 4 - 1.5) * apart, y + (0.5 if i < 4 else -0.5) * apart * 0.9, z), turn)
    return out


def options():
    return dict(a.split("=", 1) for a in sys.argv[sys.argv.index("--") + 1:]) if "--" in sys.argv else {}


def run(place):
    args = options()
    out = os.path.abspath(args.get("out", "generated/models"))
    os.makedirs(out, exist_ok=True)
    began = time.time()
    lap = lambda what: print(f"[{time.time() - began:.0f} s] {what}", flush=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    g = Geo(place.name, 7)
    for make in place.build:
        before = sum(len(f) - 2 for f in g.f)
        make(g)
        print(f"  {make.__name__}: {sum(len(f) - 2 for f in g.f) - before}")
    static = Mesh(g, hand=place.hand, rays=int(args.get("rays", 24)))
    size = int(args.get("size", 2048))
    if args.get("light") == "quick":
        static.seen, static.light_uv = np.ones(len(static.faces), bool), np.zeros((len(static.loop), 2))
    else:
        kit.seen_from(static, eyes(place))
        kit.pack(static, size, eye=eye(place.shots["wide"][0]))
    lap(f"static: {sum(len(f) - 2 for f, s in zip(static.faces, static.seen) if s)} of {static.tris()} triangles are seen")
    parts = list(place.parts())
    if place.water:
        place.sheet = place.water([static] + [m for n, m, _ in parts if isinstance(m, Mesh) and "back" not in place.habits.get(n, {})])
    parts += [(n, s, None) for n, s in place.spots.items()]
    for name, pair in place.shots.items():
        for end, ((x, y, z), away, yaw, pitch) in zip(("", "-wide"), pair):
            parts.append((f"shot-{name}{end}", Spot((x, -z, y), away=away, yaw=yaw, pitch=pitch), None))
    lost = set(place.habits) - {p[0] for p in parts}
    if lost:
        raise RuntimeError(f"places/{place.name}.toml names parts that are not there: {lost}")
    if args.get("light", "bake") == "bake":
        look.bake_light(place.name, static, out, size, int(args.get("samples", 128)), place.lamps, sea=place.water is not None, fill=place.fill)
        lap("light")
    nodes = [(name, static, [k for k, z in enumerate(g.group) if z == i and static.seen[k]], None) for i, name in enumerate(place.zones)]
    nodes = [n for n in nodes if n[2]] + ([("water", place.sheet, None, None)] if place.sheet else [])
    kit.write_glb(f"{out}/{place.name}.glb", nodes)
    kit.write_glb(f"{out}/{place.name}-parts.glb", [(n, m, None, p) for n, m, p in parts])
    lap("written")
    for view in args.get("view", "").split(","):
        if view:
            show(place, static, parts, out, view, args)
            lap(view)
    # Blender sometimes goes round for ever while it tidies up.
    sys.stdout.flush()
    os._exit(0)


def show(place, static, parts, out, view, args):
    """view: wide, talk or table, with -wide after it for a wide screen and grey-, evening- or film- before it."""
    kind, _, name = view.partition("-") if view.split("-")[0] in ("grey", "evening", "film") else ("", "", view)
    shot, broad = (name[:-5], 1) if name.endswith("-wide") else (name, 0)
    turn = 0.0
    if shot in ("left", "right"):
        shot, turn = "wide", -0.34 if shot == "left" else 0.34
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    solid = [(n, m) for n, m, _ in parts if isinstance(m, Mesh)]
    s = kit.cycles(48 if kind == "film" else 12)
    evening = f"{out}/{place.name}-lamps.png" if kind == "evening" else None
    if kind == "film":
        mats = [kit.relief_material(n) for n in kit.RELIEF]
        kit.wire(mats, "paint")
        kit.to_blender(static, mats)
        for _, m in solid:
            kit.to_blender(m, mats)
        look.sea_plane(kit.mix(kit.SAND, kit.STONES, 0.6))
        kit.daylight()
    else:
        grey = kind == "grey"
        lit = None if args.get("light") == "quick" else f"{out}/{place.name}-light.png"
        kit.to_blender(static, [look.shader("static", lit, grey, evening)], static.light_uv)
        paint = look.shader("moving", None, grey, evening)
        for n, m in solid:
            if not grey or "back" not in place.habits.get(n, {}):
                kit.to_blender(m, [paint])
        colour = look.shader("moving", None, False, evening) if grey else paint
        if args.get("things") == "yes":
            blocks(place, colour, shot)
        for who, spot in zip(args.get("people", ",".join(place.people)).split(","), ("spot-a", "spot-b")):
            if who and spot in place.spots and shot != "table":
                person(who, place.spots[spot], out, evening)
        if place.sheet:
            kit.to_blender(place.sheet, [look.water_shader(evening)])
        look.sky(kind == "evening")
        s.cycles.max_bounces, s.cycles.transparent_max_bounces = 0, 12
    (x, y, z), *_ = pick = place.shots[shot][broad]
    w, h, wide = WIDE if broad else TALL
    look.shoot(eye(pick, turn), (x, -z, y), w, h, wide, f"{out}/{place.name}-view-{view}.png")


def blocks(place, paint, shot):
    """Simple things of the right size where the game will put things."""
    g = Geo("blocks", 3)
    colors = (kit.CORAL, kit.SUNNY, kit.LEAF, kit.CHALK, kit.PLUM, kit.TERRA, kit.SEA, kit.BLUE)
    for i, (name, spot) in enumerate(place.spots.items()):
        if not name.startswith(("slot", "find")):
            continue
        with g.at(*spot.pivot):
            if i % 3 == 0:
                g.lathe([(0, 0), (0.09, 0), (0.12, 0.12), (0.13, 0.26), (0.11, 0.27), (0, 0.25)], colors[i % 8], n=14, caps=False)
            elif i % 3 == 1:
                with g.at(0, 0, 0.13):
                    g.blob(0.14, colors[i % 8], rings=7, n=12, rough=0.05)
            else:
                g.box(-0.13, 0.13, -0.1, 0.1, 0, 0.24, colors[i % 8], r=0.03)
    if g.v:
        kit.to_blender(Mesh(g, hand=0, rays=0), [paint])


def person(who, spot, out, evening):
    """A finished person on a spot, if the file is there."""
    path = next((f"{d}/{who}.glb" for d in (out, "generated/models", "/w/art-places-scratch/people") if os.path.exists(f"{d}/{who}.glb")), None)
    if path is None:
        return
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.abspath(path))
    new = [o for o in bpy.data.objects if o not in before]
    for o in new:
        if o.type == "MESH":
            layer = o.data.color_attributes[0].name if len(o.data.color_attributes) else "Color"
            o.data.materials.clear()
            o.data.materials.append(look.shader(f"alive-{who}", None, False, evening, layer=layer))
    for o in new:
        if o.parent is None:
            o.rotation_mode = "XYZ"
            o.location = [float(a) for a in spot.pivot]
            o.rotation_euler = (0, 0, spot.turn)
