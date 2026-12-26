# SPDX-License-Identifier: Apache-2.0
"""Bakes the light of a place and shows it: with Cycles, and with no more than the game's shader does."""
import math

import bpy
import numpy as np
from mathutils import Vector

import kit

def orbit(target, far, pitch, yaw=0.0):
    """Eye and target of a camera of the game, which counts Y up; angles in degrees."""
    x, y, z = target
    p, q = math.radians(pitch), math.radians(yaw)
    return (x + far * math.cos(p) * math.sin(q), -z - far * math.cos(p) * math.cos(q), y + far * math.sin(p)), (x, -z, y)


ARRIVAL, ROUND = ((0, 1.45, -0.6), 9.6, 8), ((0, 0.62, 0.9), 6.0, 21)
TALL, WIDE = (720, 1600, 49), (1600, 900, 34)
# name: (width, height, field of view in degrees), (eye, target).
VIEWS = {
    "tall": (TALL, orbit(*ARRIVAL)),
    "wide": (WIDE, orbit(*ARRIVAL)),
    "left": (TALL, orbit(*ARRIVAL, -20)),
    "right": (TALL, orbit(*ARRIVAL, 20)),
    "round": (TALL, orbit(*ROUND)),
    "roundwide": (WIDE, orbit(*ROUND)),
    "festival": (TALL, orbit((0, 1.6, -0.6), 9.8, 8)),
    "boat": ((1000, 800, 38), ((0.6, -4.6, 1.7), (1.9, -1.2, 0.5))),
    "crab": ((900, 800, 34), ((0.5, -2.0, 1.2), (0.7, 0.1, 0.75))),
    "bottle": ((1000, 800, 20), orbit((0.1, 0.05, 2.1), 3.0, 24)),
    "shop": ((1000, 900, 38), ((-1.4, -0.4, 1.8), (-1.9, 3, 1.5))),
    "hats": ((900, 900, 38), ((1.4, -0.2, 1.7), (1.8, 3, 1.5))),
    "beach": ((1200, 800, 38), ((-5.0, -5.6, 2.2), (-6.0, 0, 0.5))),
}


def bake_light(place, static, out, size, samples, spots, sea=True, fill=(), day=True, still=()):
    """fill: soft panels of daylight for rooms, as (middle, looks at, width, light). day: False keeps the day map that is there.
    still: meshes of their own that always stand there, such as lamp posts. They throw shadows by day; their lamps shine through them."""
    image = kit.picture("light", size)
    mats = [kit.relief_material(n, image) for n in kit.RELIEF]
    ob = kit.to_blender(static, mats, static.light_uv)
    sea = sea_plane() if sea else sea_plane(kit.mix(kit.SAND, kit.STONES, 0.6))
    kit.wire(mats, "hollow")
    hollow = kit.fill_gaps(kit.bake(ob, image, 4, "EMIT"))[..., :1]
    kit.wire(mats, "paint")
    normal = kit.fill_gaps(kit.bake(ob, image, 4, "NORMAL"))
    casters = [kit.to_blender(m, mats) for m in still] if day else []
    # The sun alone has hardly any grain, but sharp edges. All other light is soft, so it can be smoothed.
    sun = kit.daylight(sky=False)
    sharp = kit.bake(ob, image, max(48, samples), bounced=False) if day else None
    bpy.data.objects.remove(sun)
    sun = kit.daylight()
    panels = [panel(*f) for f in fill]
    light = kit.bake(ob, image, samples if day else 8)
    # By day some light reaches every point that is not inside another thing. By lamps a point may just be dark.
    free = (light[..., 3] > 0.5) & (light[..., :3].max(-1) > 1e-3)
    light[..., 3] = free
    print("light: mean of the lit texels", light[light[..., 3] > 0.5][:, :3].mean(0), "highest", np.percentile(light[..., :3], 99.5))
    if day:
        sharp[..., :3] = kit.calm(sharp, 1)
        light[..., :3] -= sharp[..., :3]
        light[..., :3] = (kit.smooth_light(light, normal, static.rects, 7) + sharp[..., :3]) * hollow
        kit.save_light(f"{out}/{place}-light.png", kit.fill_gaps(light))
    # The same place by its lamps alone.
    for o in [sun] + panels + casters:
        bpy.data.objects.remove(o)
    kit.daylight(False)
    lamps = []
    for (p, k) in spots:
        data = bpy.data.lights.new("lamp", "POINT")
        data.energy, data.color, data.shadow_soft_size = 70 * k, (1.0, 0.66, 0.34), 0.12
        lamp = bpy.data.objects.new("lamp", data)
        lamp.location = p
        bpy.context.collection.objects.link(lamp)
        lamps.append(lamp)
    # Baked at full size and then halved, so that narrow charts are not lost.
    light = kit.bake(ob, image, max(8, samples // 2))
    light[..., 3] = free
    light[..., :3] = kit.smooth_light(light, normal, static.rects, 7) * hollow
    kit.save_light(f"{out}/{place}-lamps.png", kit.fill_gaps(halve(light)))
    for o in lamps + [ob, sea]:
        bpy.data.objects.remove(o)


def halve(light):
    """Half the size; each point is the mean of those of the four that have alpha."""
    a = (light[..., 3] > 0.5).astype("f4")
    four = lambda x: x[::2, ::2] + x[1::2, ::2] + x[::2, 1::2] + x[1::2, 1::2]
    whole = four(a)
    return np.concatenate([four(light[..., :3] * a[..., None]) / np.maximum(whole, 1)[..., None], (whole > 0)[..., None].astype("f4")], -1)


def panel(middle, target, width, light):
    """A soft panel of warm daylight, as a studio would hang it before a dark room. It is only felt, never seen."""
    data = bpy.data.lights.new("panel", "AREA")
    data.energy, data.color, data.size = light * width * width * math.pi, (1.0, 0.93, 0.82), width
    ob = bpy.data.objects.new("panel", data)
    ob.location = middle
    ob.rotation_euler = (Vector(target) - Vector(middle)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(ob)
    return ob


def sea_plane(color=None):
    bpy.ops.mesh.primitive_plane_add(size=200, location=(0, 0, -0.01 if color is None else -0.12))
    ob = bpy.context.object
    m = bpy.data.materials.new("sea")
    m.use_nodes = True
    m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*(kit.mix(kit.SEA, kit.DEEP, 0.4) if color is None else color), 1)
    ob.data.materials.append(m)
    return ob


def shader(name, light=None, grey=False, evening=None, rim=False, layer="Paint"):
    """Paint times light, as the game does it. light: the baked picture, or none for things that move."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    add, link = t.nodes.new, t.links.new

    def op(kind, a, b=None, vector=True):
        n = add("ShaderNodeVectorMath" if vector else "ShaderNodeMath")
        n.operation = kind
        for i, x in enumerate((a, b)):
            if x is None:
                continue
            if hasattr(x, "is_output"):
                link(x, n.inputs[i])
            else:
                n.inputs[i].default_value = x
        return n.outputs["Value"] if vector and kind == "DOT_PRODUCT" else n.outputs[0]

    paint = add("ShaderNodeVertexColor")
    paint.layer_name = layer
    color, ao = paint.outputs[0], paint.outputs[1]
    if grey:
        tone = op("ADD", op("MULTIPLY", op("DOT_PRODUCT", color, (0.3, 0.6, 0.1)), 0.5, False), 0.72, False)
        color = op("SCALE", (0.43, 0.392, 0.44))
        link(tone, color.node.inputs["Scale"])
    space = add("ShaderNodeNewGeometry")

    def baked(path):
        uv = add("ShaderNodeUVMap")
        uv.uv_map = "Light"
        tex = add("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(path)
        tex.image.colorspace_settings.name = "Non-Color"
        link(uv.outputs[0], tex.inputs[0])
        sq = op("MULTIPLY", tex.outputs[0], tex.outputs[0])
        return op("MULTIPLY", sq, (4, 4, 4))

    if light:
        lit = baked(light)
    else:
        n = space.outputs["Normal"]
        sun = op("MAXIMUM", op("DOT_PRODUCT", n, tuple(kit.SUN_DIR)), 0.0, False)
        a = op("SCALE", tuple(kit.SUN_LIGHT * c for c in kit.SUN))
        link(sun, a.node.inputs["Scale"])
        high = add("ShaderNodeSeparateXYZ")
        link(n, high.inputs[0])
        k = op("MULTIPLY", op("ADD", op("MULTIPLY", high.outputs[2], 0.28, False), 0.72, False), ao, False)
        b = op("SCALE", tuple(kit.SKY_LIGHT * c * 1.1 + 0.05 for c in kit.SKY))
        link(k, b.node.inputs["Scale"])
        lit = op("ADD", a, b)
    if evening:
        lit = op("MULTIPLY", lit, (0.16, 0.19, 0.34))
        if light:
            lit = op("ADD", lit, baked(evening))
        else:
            # Things that move are lit by the lamps from everywhere, as in the game.
            turned = add("ShaderNodeSeparateXYZ")
            link(space.outputs["Normal"], turned.inputs[0])
            k = op("MULTIPLY", op("ADD", op("MULTIPLY", turned.outputs[1], -0.3, False), 0.62, False), ao, False)
            warm = op("SCALE", (1.0, 0.66, 0.36))
            link(k, warm.node.inputs["Scale"])
            lit = op("ADD", lit, warm)
        glow = add("ShaderNodeAttribute")
        glow.attribute_name = "glow"
        g = op("SCALE", (1.5, 0.95, 0.42))
        link(glow.outputs["Fac"], g.node.inputs["Scale"])
    value = op("MULTIPLY", color, lit)
    if evening:
        value = op("ADD", value, g)
    # The film curve of the game.
    c = op("MULTIPLY", value, (0.92, 0.92, 0.92))
    top = op("MULTIPLY", c, op("ADD", op("MULTIPLY", c, (2.51, 2.51, 2.51)), (0.03, 0.03, 0.03)))
    low = op("ADD", op("MULTIPLY", c, op("ADD", op("MULTIPLY", c, (2.43, 2.43, 2.43)), (0.59, 0.59, 0.59))), (0.14, 0.14, 0.14))
    value = op("DIVIDE", top, low)
    glow = add("ShaderNodeEmission")
    link(value, glow.inputs[0])
    # The game does not draw backs, so neither does this.
    wrong = add("ShaderNodeBsdfTransparent")
    pick, out = add("ShaderNodeMixShader"), add("ShaderNodeOutputMaterial")
    if rim:
        # Clear in the middle, bright where the glass turns away.
        edge = add("ShaderNodeLayerWeight")
        edge.inputs[0].default_value = 0.45
        through = op("SUBTRACT", 0.72, op("MULTIPLY", edge.outputs["Facing"], 0.62, False), False)
        link(op("MAXIMUM", through, space.outputs["Backfacing"], False), pick.inputs[0])
    else:
        link(space.outputs["Backfacing"], pick.inputs[0])
    link(glow.outputs[0], pick.inputs[1])
    link(wrong.outputs[0], pick.inputs[2])
    link(pick.outputs[0], out.inputs[0])
    return m


def water_shader(evening):
    m = bpy.data.materials.new("water")
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    paint = t.nodes.new("ShaderNodeVertexColor")
    paint.layer_name = "Paint"
    split = t.nodes.new("ShaderNodeSeparateColor")
    t.links.new(paint.outputs[0], split.inputs[0])
    ramp, foam = t.nodes.new("ShaderNodeMix"), t.nodes.new("ShaderNodeMix")
    for n in (ramp, foam):
        n.data_type = "RGBA"
    dim = np.array([0.25, 0.3, 0.45]) if evening else np.ones(3)
    ramp.inputs[6].default_value = (*(kit.mix(kit.SEA, "#8FE0D0", 0.5) * dim), 1)
    ramp.inputs[7].default_value = (*(kit.mix(kit.SEA, kit.DEEP, 0.55) * dim), 1)
    foam.inputs[7].default_value = (*(kit.lin("#E9FBF4") * dim), 1)
    t.links.new(split.outputs[0], ramp.inputs[0])
    t.links.new(ramp.outputs[2], foam.inputs[6])
    t.links.new(split.outputs[1], foam.inputs[0])
    glow, out = t.nodes.new("ShaderNodeEmission"), t.nodes.new("ShaderNodeOutputMaterial")
    shade = t.nodes.new("ShaderNodeVectorMath")
    shade.operation = "SCALE"
    t.links.new(foam.outputs[2], shade.inputs[0])
    t.links.new(split.outputs[2], shade.inputs["Scale"])
    t.links.new(shade.outputs[0], glow.inputs[0])
    t.links.new(glow.outputs[0], out.inputs[0])
    return m


def sky(evening):
    s = bpy.context.scene
    s.world = bpy.data.worlds.new("dome")
    s.world.use_nodes = True
    t = s.world.node_tree
    where, split, ramp = t.nodes.new("ShaderNodeTexCoord"), t.nodes.new("ShaderNodeSeparateXYZ"), t.nodes.new("ShaderNodeValToRGB")
    t.links.new(where.outputs["Generated"], split.inputs[0])
    t.links.new(split.outputs[2], ramp.inputs[0])
    colors = ("#4A4A7A", "#28305F") if evening else ("#FCE8CB", "#8CC4D8")
    e = ramp.color_ramp.elements
    e[0].position, e[0].color = 0.0, (*kit.lin(colors[0]), 1)
    e[1].position, e[1].color = 0.28, (*kit.lin(colors[1]), 1)
    t.links.new(ramp.outputs[0], t.nodes["Background"].inputs[0])


def clear_glass():
    m = bpy.data.materials.new("bottle")
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*kit.mix("#A9E4D2", kit.SEA, 0.2), 1)
    b.inputs["Transmission Weight"].default_value, b.inputs["Roughness"].default_value, b.inputs["IOR"].default_value = 1, 0.05, 1.2
    return m


def stand_in(paint):
    """Somebody of Lia's height where she stands, to judge the room around her."""
    g = kit.Geo("somebody", 1)
    with g.at(-0.45, 0.36, 0.53):
        g.lathe([(0, 0), (0.17, 0.02), (0.2, 0.2), (0.15, 0.6), (0.08, 0.68)], kit.SEA, n=16, caps=False)
        with g.at(0, 0, 0.91):
            g.blob((0.26, 0.24, 0.29), "#D39A6D", rings=8, n=16, rough=0)
    kit.to_blender(kit.Mesh(g, hand=0, rays=0), [paint])


def preview(static, parts, water, out, view):
    """view: a name of VIEWS, with "film-", "grey-" or "evening-" before it for another way to look at it."""
    kind, _, name = view.rpartition("-")
    (w, h, wide), (eye, at) = VIEWS[name]
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    film, evening = kind == "film", f"{out}/harbour-lamps.png" if kind == "evening" else None
    s = kit.cycles(64 if film else 12)
    if film:
        mats = [kit.relief_material(n) for n in kit.RELIEF]
        kit.wire(mats, "paint")
        kit.to_blender(static, mats)
        for name, m, _ in parts:
            ob = kit.to_blender(m, mats)
            if name == "bottle-glass":
                ob.data.materials.clear()
                ob.data.materials.append(clear_glass())
        sea_plane()
        kit.daylight()
    else:
        kit.to_blender(static, [shader("static", f"{out}/harbour-light.png", kind == "grey", evening)], static.light_uv)
        if kind != "grey":
            paint, glass = shader("moving", None, False, evening), shader("glass", None, False, evening, rim=True)
            for name, m, _ in parts:
                kit.to_blender(m, [glass if name == "bottle-glass" else paint])
            stand_in(paint)
        kit.to_blender(water, [water_shader(evening)])
        sky(evening)
        s.cycles.max_bounces, s.cycles.transparent_max_bounces = 0, 12
    shoot(eye, at, w, h, wide, f"{out}/view-{view}.png")


def shoot(eye, at, w, h, wide, path):
    s = bpy.context.scene
    cam = bpy.data.cameras.new("eye")
    cam.sensor_fit, cam.angle = "VERTICAL", math.radians(wide)
    ob = bpy.data.objects.new("eye", cam)
    ob.location = eye
    ob.rotation_euler = (Vector(at) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    s.collection.objects.link(ob)
    s.camera = ob
    s.render.resolution_x, s.render.resolution_y, s.render.resolution_percentage = w, h, 100
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
