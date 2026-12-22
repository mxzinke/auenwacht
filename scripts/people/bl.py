"""Small helpers around bpy for the people workshop (Blender 4.5, headless)."""

import bmesh
import bpy
import numpy as np
from mathutils import Vector


def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def mesh(name, verts, faces, uv=None):
    """uv: per face-corner list (same shape as faces) of (u, v) or None."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(map(float, v)) for v in verts], [], [tuple(map(int, f)) for f in faces])
    if uv is not None:
        layer = me.uv_layers.new(name='UVMap')
        flat = [c for f in uv for c in f]
        for i, l in enumerate(layer.data):
            l.uv = flat[i]
    me.validate()
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def coords(ob):
    me = ob.data
    a = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get('co', a)
    return a.reshape(-1, 3)


def set_coords(ob, P):
    ob.data.vertices.foreach_set('co', np.asarray(P, dtype=np.float64).ravel())
    ob.data.update()


def normals(ob):
    me = ob.data
    a = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get('normal', a)
    return a.reshape(-1, 3)


def select_only(ob):
    for o in bpy.context.scene.objects:
        o.select_set(False)
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob


def apply_modifiers(ob):
    select_only(ob)
    for m in list(ob.modifiers):
        bpy.ops.object.modifier_apply(modifier=m.name)


def evaluated(ob):
    """Mesh data after modifiers, as a new object replacing the old one."""
    dg = bpy.context.evaluated_depsgraph_get()
    e = ob.evaluated_get(dg)
    me = bpy.data.meshes.new_from_object(e, preserve_all_data_layers=True, depsgraph=dg)
    new = bpy.data.objects.new(ob.name + '_e', me)
    bpy.context.scene.collection.objects.link(new)
    return new


def groups_from(ob, weights):
    """weights: list per vertex of [(group name, w)]."""
    names = sorted({g for ws in weights for g, _ in ws})
    vg = {n: ob.vertex_groups.new(name=n) for n in names}
    for i, ws in enumerate(weights):
        for g, w in ws:
            if w > 0:
                vg[g].add([i], float(w), 'REPLACE')


def material(name, colour=(0.8, 0.8, 0.8, 1)):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = colour
    m.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = 0.9
    return m


def smooth_shade(ob):
    for p in ob.data.polygons:
        p.use_smooth = True


def join(objs, name):
    select_only(objs[0])
    for o in objs[1:]:
        o.select_set(True)
    bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    return ob


def bm_from(ob):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    return bm


def preview(path, objs=None, size=(480, 720), target=(0, 0.9, 0), distance=2.6, yaw=0.5, pitch=0.12, samples=24, lens=50):
    """Quick Cycles still (y-up content is rotated into Blender's z-up)."""
    import math

    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = size
    sc.render.film_transparent = False
    if not sc.world:
        sc.world = bpy.data.worlds.new('w')
    sc.world.use_nodes = True
    sc.world.node_tree.nodes['Background'].inputs[0].default_value = (0.42, 0.5, 0.62, 1)
    sc.world.node_tree.nodes['Background'].inputs[1].default_value = 0.9
    for o in list(sc.objects):
        if o.type in ('CAMERA', 'LIGHT'):
            bpy.data.objects.remove(o)
    sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
    sun.data.energy = 3.2
    sun.data.angle = 0.1
    sun.rotation_euler = (math.radians(50), 0, math.radians(35))
    sc.collection.objects.link(sun)
    cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam'))
    cam.data.lens = lens
    sc.collection.objects.link(cam)
    tx, ty, tz = target[0], -target[2], target[1]
    cx = tx + distance * math.sin(yaw) * math.cos(pitch)
    cy = ty - distance * math.cos(yaw) * math.cos(pitch)
    cz = tz + distance * math.sin(pitch)
    cam.location = (cx, cy, cz)
    d = Vector((tx - cx, ty - cy, tz - cz))
    cam.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
    sc.camera = cam
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
