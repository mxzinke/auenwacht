"""From pieces to game files: atlas, bakes, paint, levels of detail, binary.

Output per figure: <name>.bin (geometry, skin, bones) and <name>.webp
(colour with alpha for hair edges), <name>_n.webp (tangent normals).
"""

import json
import math
import os
import struct
import subprocess

import bmesh
import bpy
import numpy as np

import bl
import mh
import raster

MORPHS = ('shape1', 'shape2', 'shape3', 'shape4', 'blink')
GAME = 0.5  # metres to game units: a man of 1.75 m is 0.87 units tall


def to_three(P):
    P = np.asarray(P)
    return np.stack([P[..., 0], P[..., 2], -P[..., 1]], -1) * GAME


def make_objects(pieces, slots):
    objs = []
    mats = [bl.material('slot_' + s) for s in slots]
    for pc in pieces:
        uv = None
        if pc.keep_uv:
            uv = pc.uv
        o = bl.mesh(pc.name, pc.P, pc.F, uv=uv)
        bl.smooth_shade(o)
        for m in mats:
            o.data.materials.append(m)
        face_slot = pc.extra.get('face_slot')
        for i, p in enumerate(o.data.polygons):
            p.material_index = int(face_slot[i]) if face_slot is not None else pc.slot
        if pc.weights:
            bl.groups_from(o, pc.weights)
        # Extra per-vertex scalars: rim distance for alpha edges, region.
        for key in ('rim', 'fine', 'hem'):
            vals = pc.extra.get('detail' if key == 'fine' else key)
            a = o.data.attributes.new(key, 'FLOAT', 'POINT')
            if vals is None:
                vals = np.full(len(pc.P), 1.0 if key == 'rim' else 0.0)
            a.data.foreach_set('value', np.asarray(vals, dtype=np.float32))
        a = o.data.attributes.new('part', 'FLOAT', 'POINT')
        a.data.foreach_set('value', np.full(len(pc.P), float(pc.part), np.float32))
        morph = pc.extra.get('morph', {})
        for k, key in enumerate(MORPHS):
            a = o.data.attributes.new('m%d' % k, 'FLOAT_VECTOR', 'POINT')
            vals = morph.get(key)
            if vals is None:
                vals = np.zeros((len(pc.P), 3))
            a.data.foreach_set('vector', np.asarray(vals, dtype=np.float32).ravel())
        if not pc.keep_uv:
            bl.select_only(o)
            bpy.ops.object.mode_set(mode='EDIT')
            bpy.ops.mesh.select_all(action='SELECT')
            bpy.ops.uv.smart_project(angle_limit=math.radians(55), island_margin=0.01)
            bpy.ops.object.mode_set(mode='OBJECT')
        objs.append(o)
    return objs


def scale_islands(ob, factor_of_face):
    """Scale the UVs of each face region about its centre (texel density)."""
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    uvl = bm.loops.layers.uv.active
    groups = {}
    for f in bm.faces:
        k = factor_of_face(f.index)
        if k != 1:
            groups.setdefault(k, []).append(f)
    for k, faces in groups.items():
        # scale each connected island separately
        seen = set()
        for f0 in faces:
            if f0.index in seen:
                continue
            stack, island = [f0], []
            fs = set(x.index for x in faces)
            while stack:
                f = stack.pop()
                if f.index in seen:
                    continue
                seen.add(f.index)
                island.append(f)
                for l in f.loops:
                    for lf in l.vert.link_faces:
                        if lf.index in fs and lf.index not in seen:
                            stack.append(lf)
            uvs = np.array([l[uvl].uv[:] for f in island for l in f.loops])
            c = uvs.mean(0)
            for f in island:
                for l in f.loops:
                    l[uvl].uv = (c + (np.array(l[uvl].uv[:]) - c) * k).tolist()
    bm.to_mesh(me)
    bm.free()


def pack(ob):
    bl.select_only(ob)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin=0.004, shape_method='CONCAVE')
    bpy.ops.object.mode_set(mode='OBJECT')


def image(name, size, float_buffer=False, alpha=False):
    img = bpy.data.images.new(name, size, size, alpha=alpha, float_buffer=float_buffer)
    img.colorspace_settings.name = 'Non-Color'
    return img


def bake_setup(ob, img):
    for m in ob.data.materials:
        m.use_nodes = True
        nt = m.node_tree
        for n in list(nt.nodes):
            if n.type == 'TEX_IMAGE':
                nt.nodes.remove(n)
        tex = nt.nodes.new('ShaderNodeTexImage')
        tex.image = img
        nt.nodes.active = tex


def bake(kind, ob, size, samples=32, high=None, cage=0.02):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = samples
    img = image(kind, size, float_buffer=True)
    bake_setup(ob, img)
    bl.select_only(ob)
    kw = dict(type=kind, margin=6, use_clear=True)
    if high is not None:
        high.select_set(True)
        bpy.context.view_layer.objects.active = ob
        kw.update(use_selected_to_active=True, cage_extrusion=cage, max_ray_distance=cage * 2)
    if kind == 'NORMAL':
        kw.update(normal_space='TANGENT')
    bpy.ops.object.bake(**kw)
    a = np.array(img.pixels[:], dtype=np.float32).reshape(size, size, 4)
    return a


def loops_arrays(ob):
    """Per-corner arrays of a triangulated mesh, split at UV/material seams."""
    me = ob.data
    me.calc_loop_triangles()
    uvl = me.uv_layers.active.data
    nv = len(me.vertices)
    groups = {g.index: g.name for g in ob.vertex_groups}
    vw = [[(groups[e.group], e.weight) for e in v.groups if e.weight > 0.001] for v in me.vertices]
    attrs = {k: np.array([d.value for d in me.attributes[k].data]) for k in ('rim', 'fine', 'hem', 'part') if k in me.attributes}
    for k in range(len(MORPHS)):
        key = 'm%d' % k
        if key in me.attributes:
            v = np.zeros(nv * 3, np.float32)
            me.attributes[key].data.foreach_get('vector', v)
            attrs[key] = v.reshape(nv, 3)
    me_normals = np.array([v.normal[:] for v in me.vertices])
    key_to_index, verts, tris = {}, [], []
    for lt in me.loop_triangles:
        tri = []
        for li, vi in zip(lt.loops, lt.vertices):
            uv = tuple(np.round(uvl[li].uv[:], 6))
            key = (vi, uv, lt.material_index)
            j = key_to_index.get(key)
            if j is None:
                j = key_to_index[key] = len(verts)
                verts.append((vi, uv, lt.material_index))
            tri.append(j)
        tris.append(tri)
    vi = np.array([v[0] for v in verts])
    P = np.array([me.vertices[i].co[:] for i in vi])
    N = me_normals[vi]
    UV = np.array([v[1] for v in verts])
    slot = np.array([v[2] for v in verts])
    W = [vw[i] for i in vi]
    A = {k: a[vi] for k, a in attrs.items()}
    return dict(P=P, N=N, UV=UV, slot=slot, W=W, tris=np.array(tris), attrs=A)


def decimated(ob, ratio, name, drop_slots=(), protect=4.0, group='detail'):
    o = ob.copy()
    o.data = ob.data.copy()
    o.name = name
    bpy.context.scene.collection.objects.link(o)
    if drop_slots:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in drop_slots], context='FACES')
        bm.to_mesh(o.data)
        bm.free()
    if ratio < 1:
        m = o.modifiers.new('dec', 'DECIMATE')
        m.decimate_type = 'COLLAPSE'
        m.ratio = ratio
        m.use_collapse_triangulate = True
        if group in o.vertex_groups and protect:
            m.vertex_group = group
            m.vertex_group_factor = protect
            m.invert_vertex_group = True
        bl.apply_modifiers(o)
    m = o.modifiers.new('tri', 'TRIANGULATE')
    bl.apply_modifiers(o)
    return o


def pack_binary(path, header, chunks):
    blob = b''.join(chunks)
    h = json.dumps(header, separators=(',', ':')).encode()
    h += b' ' * ((4 - len(h) % 4) % 4)
    with open(path, 'wb') as f:
        f.write(b'HUM1')
        f.write(struct.pack('<I', len(h)))
        f.write(h)
        f.write(blob)


def lod_chunks(L, bone_index, offset):
    P = to_three(L['P'])
    N = to_three(L['N']) / GAME
    lo, hi = P.min(0), P.max(0)
    q = np.round((P - lo) / (hi - lo) * 65535 - 32768).astype(np.int16)
    n = np.round(np.clip(N, -1, 1) * 127).astype(np.int8)
    n4 = np.concatenate([n, np.zeros((len(n), 1), np.int8)], 1)
    uv = np.round(np.clip(L['UV'], 0, 1) * 65535).astype(np.uint16)
    si = np.zeros((len(P), 4), np.uint8)
    sw = np.zeros((len(P), 4), np.uint8)
    for i, ws in enumerate(L['W']):
        ws = sorted(((bone_index[g], w) for g, w in ws if g in bone_index), key=lambda x: -x[1])[:4]
        tot = sum(w for _, w in ws) or 1
        if not ws:
            ws = [(bone_index['pelvis'], 1.0)]
            tot = 1
        vals = [round(w / tot * 255) for _, w in ws]
        vals[0] += 255 - sum(vals)
        for k, ((b, _), v) in enumerate(zip(ws, vals)):
            si[i, k] = b
            sw[i, k] = v
    slot = L['slot'].astype(np.uint8)
    part = np.round(L['attrs']['part']).astype(np.uint8)
    # face shapes and blink: offsets in game units, int8 with one scale each
    morph, mscale = [], []
    for k in range(len(MORPHS)):
        D = to_three(L['attrs']['m%d' % k])
        s = float(np.abs(D).max()) or 1e-6
        m = np.round(D / s * 127).astype(np.int8)
        morph.append(np.concatenate([m, np.zeros((len(m), 1), np.int8)], 1))
        mscale.append(round(s, 7))
    idx = L['tris'].astype(np.uint16 if len(P) < 65536 else np.uint32).ravel()
    parts = [q.tobytes(), n4.tobytes(), uv.tobytes(), si.tobytes(), sw.tobytes(), slot.tobytes(), part.tobytes()]
    parts += [m.tobytes() for m in morph]
    # parts lying over each vertex, 24 bits in three bytes
    cover = L.get('cover', np.zeros(len(P), np.uint32)).astype(np.uint32)
    parts.append(np.stack([cover & 255, (cover >> 8) & 255, (cover >> 16) & 255, np.zeros_like(cover)], 1).astype(np.uint8).tobytes())
    pad = lambda b: b + b'\0' * ((4 - len(b) % 4) % 4)
    parts = [pad(p) for p in parts] + [pad(idx.tobytes())]
    info = dict(
        vertices=len(P),
        indices=len(idx),
        triangles=len(L['tris']),
        min=lo.round(5).tolist(),
        max=hi.round(5).tolist(),
        index32=bool(len(P) >= 65536),
        offset=offset,
        morphs=list(MORPHS),
        morph_scale=mscale,
        cover=True,
        sizes=[len(p) for p in parts],
    )
    return info, parts


def webp(path, rgba, quality=88):
    from PIL import Image  # noqa: E402  (system python fallback below)

    Image.fromarray(rgba).save(path, 'WEBP', quality=quality, method=6)
