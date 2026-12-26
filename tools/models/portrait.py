# SPDX-License-Identifier: Apache-2.0
"""Portraits of a finished person, to judge the model like a film still.

    blender -b --factory-startup -P tools/models/portrait.py -- FILE.glb OUT SHOT [SHOT ...] [samples=N] [scale=N]

A shot is CLIP:SECONDS:VIEW with face shapes after it if wanted, as `idle:1.5:face:smile=1,mouth-a=0.5`.
Views: `still` (head and shoulders), `face`, `full`, or a number of degrees for a turntable. Writes OUT-0.png and so on.
"""

import math
import sys

import bpy
from mathutils import Matrix, Vector


def material(name, build):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    build(m.node_tree.nodes, m.node_tree.links, m.node_tree.nodes['Principled BSDF'])
    return m


def clay(paint):
    def build(n, l, b):
        color = n.new('ShaderNodeVertexColor')
        color.layer_name = paint
        l.new(color.outputs[0], b.inputs['Base Color'])
        # The kind of surface lies in the first texture coordinate: matte, wood, glaze, glass, metal.
        uv, part = n.new('ShaderNodeUVMap'), n.new('ShaderNodeSeparateXYZ')
        l.new(uv.outputs[0], part.inputs[0])
        rough = n.new('ShaderNodeMapRange')
        for i, v in ((1, 0.0), (2, 0.5), (3, 0.62), (4, 0.13)):
            rough.inputs[i].default_value = v
        l.new(part.outputs[0], rough.inputs[0])
        l.new(rough.outputs[0], b.inputs['Roughness'])
        b.inputs['Subsurface Weight'].default_value = 0.14
        b.inputs['Subsurface Radius'].default_value = (0.020, 0.007, 0.004)
        b.inputs['Subsurface Scale'].default_value = 0.6
        place = n.new('ShaderNodeTexCoord')
        last = None
        for scale, far in ((45, 0.0030), (190, 0.0008)):
            grain, bump = n.new('ShaderNodeTexNoise'), n.new('ShaderNodeBump')
            grain.inputs['Scale'].default_value = scale
            grain.inputs['Detail'].default_value = 3
            bump.inputs['Strength'].default_value = 0.16
            bump.inputs['Distance'].default_value = far
            l.new(place.outputs['Object'], grain.inputs[0])
            l.new(grain.outputs[0], bump.inputs['Height'])
            if last:
                l.new(last.outputs[0], bump.inputs['Normal'])
            last = bump
        l.new(last.outputs[0], b.inputs['Normal'])
    return material('clay', build)


def flat(name, color, rough=0.8):
    def build(n, l, b):
        b.inputs['Base Color'].default_value = (*color, 1)
        b.inputs['Roughness'].default_value = rough
    return material(name, build)


def up(p):
    """From Y up, as in the game, to Blender."""
    return Vector((p[0], -p[2], p[1]))


def stage():
    """A sweep of warm paper, a low sun from the left behind the camera, the sky, and a light on the hair."""
    points = [(-7, 6)] + [(-1.6 - 1.4 * math.sin(a), 1.4 - 1.4 * math.cos(a)) for a in (math.radians(d) for d in range(0, 91, 10))] + [(-3.0, 7)]
    points[0] = (6, 0)
    verts = [up((x, y, z)) for x in (-9, 9) for z, y in points]
    n = len(points)
    mesh = bpy.data.meshes.new('paper')
    mesh.from_pydata(verts, [], [(i, i + 1, n + i + 1, n + i) for i in range(n - 1)])
    for f in mesh.polygons:
        f.use_smooth = True
    paper = bpy.data.objects.new('paper', mesh)
    bpy.context.scene.collection.objects.link(paper)
    mesh.materials.append(flat('paper', (0.66, 0.40, 0.27)))
    world = bpy.data.worlds.new('sky')
    bpy.context.scene.world = world
    world.use_nodes = True
    world.node_tree.nodes['Background'].inputs[0].default_value = (0.62, 0.74, 0.92, 1)
    world.node_tree.nodes['Background'].inputs[1].default_value = 0.50

    def light(kind, power, color, at, size):
        lamp = bpy.data.lights.new(kind, kind)
        lamp.energy, lamp.color = power, color
        if kind == 'SUN':
            lamp.angle = size
        else:
            lamp.size = size
        thing = bpy.data.objects.new(kind, lamp)
        thing.location = up(at)
        thing.rotation_euler = (up(at) - up((0, 0.9, 0))).to_track_quat('Z', 'Y').to_euler()
        bpy.context.scene.collection.objects.link(thing)
    light('SUN', 4.2, (1.0, 0.88, 0.70), (-5.5, 7.1, 5.6), 0.10)
    light('AREA', 34, (1.0, 0.80, 0.62), (2.2, 2.4, -2.0), 0.9)
    light('AREA', 12, (0.80, 0.90, 1.0), (2.6, 1.0, 2.4), 1.6)


def main():
    args = sys.argv[sys.argv.index('--') + 1:]
    options = dict(a.split('=') for a in args if '=' in a and ':' not in a)
    args = [a for a in args if '=' not in a or ':' in a]
    path, out, shots = args[0], args[1], args[2:]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.data.shape_keys)
    bones = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
    for o in list(bpy.data.objects):
        if o.type == 'MESH' and o != body:
            bpy.data.objects.remove(o)
    body.data.materials.clear()
    body.data.materials.append(clay(body.data.color_attributes[0].name))
    stage()
    scene = bpy.context.scene
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = int(options.get('samples', 160))
    scene.cycles.use_denoising = False
    scene.cycles.sample_clamp_indirect = 2
    scene.view_settings.view_transform = 'Filmic'
    scene.view_settings.look = 'High Contrast'
    scene.view_settings.exposure = 0.30
    scene.render.resolution_percentage = int(100 * float(options.get('scale', 1)))
    camera = bpy.data.cameras.new('camera')
    eye = bpy.data.objects.new('camera', camera)
    scene.collection.objects.link(eye)
    scene.camera = eye
    face = bones.data.bones['head'].head_local.z + 0.19
    tall = max((body.matrix_world @ Vector(c)).z for c in body.bound_box)
    keys = body.data.shape_keys
    home = bones.matrix_world.copy()
    if keys.animation_data:
        keys.animation_data_clear()
    bones.animation_data_create()
    for track in bones.animation_data.nla_tracks:
        track.mute = True
    for i, shot in enumerate(shots):
        clip, second, view = shot.split(':')[:3]
        for k in keys.key_blocks[1:]:
            k.value = 0
        for pair in filter(None, ''.join(shot.split(':')[3:]).split(',')):
            name, value = pair.split('=')
            keys.key_blocks[name].value = float(value)
        found = [a for a in bpy.data.actions if a.name == clip or a.name.startswith(clip + '_')]
        bones.animation_data.action = found[0] if found else None
        scene.frame_set(round(float(second) * scene.render.fps))
        spin = 0.0
        if view == 'still':
            at, aim, angle, size = (0.72, face + 0.05, 1.72), (0.0, face - 0.09, 0.0), 24, (760, 950)
        elif view == 'face':
            at, aim, angle, size = (0.14, face + 0.05, 2.0), (0, face - 0.005, 0), 17.5, (640, 640)
        else:
            turn = math.radians(16 if view == 'full' else float(view))
            at, aim, angle, size = (0, tall * 0.85, 4.6), (0, tall * 0.50, 0), 17 * tall / 1.2, (420, 620)
            spin = -turn
        # The puppet turns, the light stays.
        bones.matrix_world = Matrix.Rotation(spin, 4, 'Z') @ home
        eye.location = up(at)
        eye.rotation_euler = (up(at) - up(aim)).to_track_quat('Z', 'Y').to_euler()
        camera.angle = math.radians(angle)
        camera.dof.use_dof = view in ('still', 'face')
        camera.dof.focus_distance = (up(at) - up((0, face, 0.19))).length
        camera.dof.aperture_fstop = 4.0
        scene.render.resolution_x, scene.render.resolution_y = size
        scene.render.filepath = '%s-%d.png' % (out, i)
        bpy.ops.render.render(write_still=True)


main()
