"""Clothes of about 1400, cut from MakeHuman's helper geometry.

The tights helper gives a bodice with sleeves, the skirt helper a hanging
skirt. Both are fitted by the same targets as the body. The skirt is
widened at the hem and dropped by a cloth simulation against the legs, so
the cloth falls into its own folds instead of painted ones.
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import bl


def subset(P, F, keep_face):
    """Keep faces for which keep_face(vertex positions) is true."""
    F = np.asarray(F)
    mask = np.array([keep_face(P[f]) for f in F])
    F2 = F[mask]
    vs = np.unique(F2.ravel())
    remap = -np.ones(len(P), dtype=np.int64)
    remap[vs] = np.arange(len(vs))
    return P[vs], remap[F2], vs, mask


def vertex_normals(P, F):
    N = np.zeros_like(P)
    for f in F:
        a, b, c = P[f[0]], P[f[1]], P[f[2]]
        n = np.cross(b - a, c - a)
        if len(f) == 4:
            n += np.cross(c - a, P[f[3]] - a)
        for i in f:
            N[i] += n
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)


def neighbours(F, n):
    adj = [set() for _ in range(n)]
    for f in F:
        for i in range(len(f)):
            a, b = f[i], f[(i + 1) % len(f)]
            adj[a].add(b)
            adj[b].add(a)
    return [np.array(sorted(s)) for s in adj]


def smooth_field(values, adj, rounds=4):
    v = np.array(values, dtype=np.float64)
    for _ in range(rounds):
        v = np.array([v[a].mean(0) if len(a) else v[i] for i, a in enumerate(adj)]) * 0.5 + v * 0.5
    return v


def laplacian(P, adj, rounds, lock=None, amount=0.5):
    P = P.copy()
    for _ in range(rounds):
        avg = np.array([P[a].mean(0) if len(a) else P[i] for i, a in enumerate(adj)])
        step = (avg - P) * amount
        if lock is not None:
            step[lock] = 0
        P += step
    return P


def boundary(F, n):
    from collections import Counter

    E = Counter()
    for f in F:
        for i in range(len(f)):
            E[tuple(sorted((f[i], f[(i + 1) % len(f)])))] += 1
    out = np.zeros(n, dtype=bool)
    for (a, b), c in E.items():
        if c == 1:
            out[a] = out[b] = True
    return out


def inflate(P, F, offset, rounds=3):
    """Move along smoothed normals by a per-vertex offset (metres)."""
    N = vertex_normals(P, F)
    adj = neighbours(F, len(P))
    N = smooth_field(N, adj, rounds)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    return P + N * np.asarray(offset)[:, None]


def drape(ob, body, pin, frames=80, stiff=8.0, bend=0.08, mass=0.3, thickness=0.005):
    """Cloth simulation against the body; returns the settled object."""
    vg = ob.vertex_groups.new(name='pin')
    for i, w in enumerate(pin):
        if w > 0:
            vg.add([i], float(w), 'REPLACE')
    m = ob.modifiers.new('cloth', 'CLOTH')
    s = m.settings
    s.quality = 8
    s.mass = mass
    s.tension_stiffness = stiff
    s.compression_stiffness = stiff * 0.15
    s.shear_stiffness = stiff * 0.4
    s.bending_stiffness = bend
    s.vertex_group_mass = 'pin'
    s.air_damping = 3
    s.use_internal_springs = False
    m.collision_settings.use_self_collision = False
    m.collision_settings.self_distance_min = 0.003
    m.collision_settings.distance_min = thickness
    m.point_cache.frame_end = frames
    if not any(x.type == 'COLLISION' for x in body.modifiers):
        body.modifiers.new('collision', 'COLLISION')
        body.collision.thickness_outer = 0.004
        body.collision.cloth_friction = 8
    sc = bpy.context.scene
    sc.frame_start, sc.frame_end = 1, frames
    for f in range(1, frames + 1):
        sc.frame_set(f)
    settled = bl.evaluated(ob)
    sc.frame_set(1)
    bpy.data.objects.remove(ob)
    body.modifiers.clear()
    return settled


def ring(P_surface, z, centre, width, out=0.006, n=56, slope=0.0):
    """A band hugging a surface at height z: returns verts and quad faces."""
    pts = []
    near = P_surface[np.abs(P_surface[:, 2] - z) < 0.02]
    for i in range(n):
        a = 2 * math.pi * i / n
        d = np.array([math.sin(a), -math.cos(a)])
        rel = near[:, :2] - centre[:2]
        along = rel @ d
        across = np.abs(rel @ np.array([-d[1], d[0]]))
        sel = (across < 0.025) & (along > 0)
        r = along[sel].max() if sel.any() else 0.12
        pts.append((centre[:2] + d * (r + out), d))
    V, F = [], []
    h = width / 2
    for (p, d) in pts:
        tilt = slope * d[1]
        V += [(p[0], p[1], z - h + tilt), (p[0], p[1], z + h + tilt)]
    for i in range(n):
        j = (i + 1) % n
        F.append((2 * i, 2 * j, 2 * j + 1, 2 * i + 1))
    return np.array(V), F


def rounded_box(c, size, segments=2):
    """A soft leather pouch or a buckle: a cube rounded by subdivision."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * size[0], v.co.y * size[1], v.co.z * size[2])) + Vector(c)
    bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=segments, use_grid_fill=True, smooth=1.0)
    V = np.array([v.co[:] for v in bm.verts])
    F = [[v.index for v in f.verts] for f in bm.faces]
    bm.free()
    return V, F


def covered(body_ob, garments, reach=0.07):
    """Body vertices whose outward normal hits a garment within reach."""
    dg = bpy.context.evaluated_depsgraph_get()
    trees = [BVHTree.FromObject(g, dg) for g in garments]
    P = bl.coords(body_ob)
    N = bl.normals(body_ob)
    out = np.zeros(len(P), dtype=bool)
    for i, (p, n) in enumerate(zip(P, N)):
        o = Vector(p) - Vector(n) * 0.002
        for t in trees:
            hit = t.ray_cast(o, Vector(n), reach)
            if hit[0] is not None:
                out[i] = True
                break
    return out


def smooth_rim(P, F, rounds=8, amount=0.5, axes=(0, 1, 2), keep=None):
    """Relax the open border of a shell along itself: stair steps of a cut
    through quads become a smooth line. keep(p) may veto single vertices."""
    from collections import Counter, defaultdict

    E = Counter()
    for f in F:
        for i in range(len(f)):
            E[tuple(sorted((f[i], f[(i + 1) % len(f)])))] += 1
    nb = defaultdict(list)
    for (a, b), c in E.items():
        if c == 1:
            nb[a].append(b)
            nb[b].append(a)
    P = P.copy()
    idx = [v for v, n in nb.items() if len(n) == 2 and (keep is None or keep(P[v]))]
    ax = list(axes)
    for _ in range(rounds):
        new = P.copy()
        for v in idx:
            a, b = nb[v]
            new[v, ax] = P[v, ax] * (1 - amount) + (P[a, ax] + P[b, ax]) * 0.5 * amount
        P = new
    return P


def cards(P, F, length, width=0.014, every=2, seed=1, down=0.5, keep=None):
    """Strips of hair that leave the rim of a hair shell: they break up the
    hard line of the shell into tips. Returns verts, quads and a rim value
    (0 at the tips) for the painter's alpha."""
    from collections import Counter, defaultdict

    rng = np.random.default_rng(seed)
    N = vertex_normals(P, F)
    adj = neighbours(F, len(P))
    E = Counter()
    for f in F:
        for i in range(len(f)):
            E[tuple(sorted((f[i], f[(i + 1) % len(f)])))] += 1
    nb = defaultdict(list)
    for (a, b), c in E.items():
        if c == 1:
            nb[a].append(b)
            nb[b].append(a)
    # walk the loops so that cards are spaced evenly
    seen, loops = set(), []
    for start in nb:
        if start in seen or len(nb[start]) != 2:
            continue
        loop, prev, cur = [], None, start
        while cur not in seen:
            seen.add(cur)
            loop.append(cur)
            nxt = [x for x in nb[cur] if x != prev]
            if not nxt:
                break
            prev, cur = cur, nxt[0]
        loops.append(loop)
    V, Q, R = [], [], []
    for loop in loops:
        for k in range(0, len(loop), every):
            v = loop[k]
            p, n = P[v], N[v]
            if keep is not None and not keep(p):
                continue
            inner = [a for a in adj[v] if a not in nb or len(nb[a]) == 0]
            c = P[inner].mean(0) if inner else P[adj[v]].mean(0)
            t = p - c
            t -= n * (t @ n)
            g = np.array([0, 0, -1.0])
            g -= n * (g @ n)
            t /= max(np.linalg.norm(t), 1e-9)
            g /= max(np.linalg.norm(g), 1e-9)
            d = t * (1 - down) + g * down
            d /= max(np.linalg.norm(d), 1e-9)
            ang = rng.normal(0, 0.25)
            side = np.cross(n, d)
            d, side = d * np.cos(ang) + side * np.sin(ang), side * np.cos(ang) - d * np.sin(ang)
            L = length(p) * rng.uniform(0.7, 1.25)
            w = width * rng.uniform(0.8, 1.3)
            base = len(V)
            # tapered: the tip is a point, so the outline turns into locks
            for j, (s, lift, r, taper) in enumerate(((-0.45, 0.0015, 0.03, 1.0), (0.2, 0.0024, 0.014, 0.7), (0.62, 0.0006, 0.0, 0.08))):
                q = p + d * L * s + n * (lift + 0.25 * L * max(0, s) ** 2 * (1 - down))
                V += [q - side * w * taper / 2, q + side * w * taper / 2]
                R += [r, r]
            for j in range(2):
                a = base + j * 2
                Q.append([a, a + 2, a + 3, a + 1])  # facing out of the shell
    return np.array(V), Q, np.array(R)
