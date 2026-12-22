"""Builds one townsperson: blender -b -P build.py -- <name> <outdir>

Steps: MakeHuman body in a relaxed pose, garments cut from the helper
geometry and draped by cloth simulation, hair and beard shells, eyes. Then
UV atlas, baking (normals of the folds, ambient occlusion), painting in
numpy, three levels of detail and a compact binary for the game.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from mathutils import kdtree

import bl
import garments as G
import mh
from body import Body

# Material slots. The game tints each slot per person.
SKIN, HAIR, EYE, CLOTH1, CLOTH2, CLOTH3, LEATHER, LINEN, HOSE = range(9)
SLOT_NAMES = ['skin', 'hair', 'eye', 'cloth1', 'cloth2', 'cloth3', 'leather', 'linen', 'hose']

FIGURES = {
    'mann': dict(
        macro=dict(gender=1.0, age=0.55, muscle=0.6, weight=0.5, height=0.45, proportions=0.6),
        skirt='knee',
        beard=True,
        hood=False,
    ),
    'frau': dict(
        macro=dict(gender=0.0, age=0.52, muscle=0.5, weight=0.55, height=0.45, proportions=0.6, cup=0.45),
        skirt='floor',
        beard=False,
        apron=True,
        coif=True,
    ),
}


# Upper edge of the beard over the angle round the head (0 = front), in
# metres above the eyes: moustache, down to the mouth corners, up the cheeks
# to the sideburns.
BEARD_LINE = [(0, -0.038), (22, -0.042), (35, -0.052), (55, -0.045), (72, -0.03), (86, -0.005), (95, 0.0)]


class Piece:
    """Geometry with per-vertex bone weights and a material slot."""

    def __init__(self, name, P, F, slot, weights=None, uv=None, keep_uv=False):
        self.name, self.P, self.F, self.slot = name, np.asarray(P, float), [list(f) for f in F], slot
        self.weights = weights
        self.uv = uv
        self.keep_uv = keep_uv
        self.extra = {}


def nearest_weights(body, src_idx, P, smooth=None):
    """Weights of the nearest source vertex for arbitrary points."""
    pts = body.V[src_idx]
    kd = kdtree.KDTree(len(pts))
    for i, p in enumerate(pts):
        kd.insert(p, i)
    kd.balance()
    out = []
    for p in P:
        found = kd.find_n(p, 4)
        acc = {}
        tot = 0
        for co, i, d in found:
            w = 1 / (d + 0.004)
            tot += w
            for name, x in body.weights_of([src_idx[i]])[0]:
                acc[name] = acc.get(name, 0) + x * w
        out.append(sorted(((k, v / tot) for k, v in acc.items()), key=lambda kv: -kv[1])[:4])
    return [normalise(w) for w in out]


def normalise(ws):
    s = sum(w for _, w in ws) or 1
    return [(k, w / s) for k, w in ws]


def skirt_weights(P, waist_z, hem_z, centre, residual=0.3):
    out = []
    for p in P:
        t = min(1, max(0, (waist_z - p[2]) / (waist_z - hem_z)))
        phi = math.atan2(p[0] - centre[0], -(p[1] - centre[1]))
        pel = (1 - t) ** 2 + (1 - (1 - t) ** 2) * residual
        r = 1 - pel
        s, c = math.sin(phi), math.cos(phi)
        ws = [('pelvis', pel)]
        if s > 0:
            ws.append(('thigh_l', r * s * s))
        else:
            ws.append(('thigh_r', r * s * s))
        ws.append(('skirt_front' if c > 0 else 'skirt_back', r * c * c))
        out.append(normalise([w for w in ws if w[1] > 1e-4]))
    return out


def build(name, cfg):
    bl.clear()
    body = Body(**cfg['macro'])
    J = body.joints
    pieces = []
    full_idx = body.base.group_verts('body')

    # --- garments -------------------------------------------------------
    TP, TF, _, tsrc, _ = body.part('helper-tights')
    neck_z = J['neck'][2]
    pelvis_z = J['pelvis'][2]
    belt_z = pelvis_z + 0.075 if cfg['skirt'] == 'knee' else pelvis_z + 0.11
    hand_l, hand_r = J['hand_l'], J['hand_r']

    fore = {}
    for side in 'lr':
        a = J[f'hand_{side}'] - J[f'forearm_{side}']
        fore[side] = (J[f'hand_{side}'], a / np.linalg.norm(a))

    ringz = TP[np.abs(TP[:, 2] - (neck_z - 0.03)) < 0.01]
    ringz = ringz[np.abs(ringz[:, 0]) < 0.07]
    nc = np.array([0.0, ringz[:, 1].mean(), neck_z])

    def z_cut(Q):
        rel = Q[:, :2] - nc[:2]
        front = np.clip(-rel[:, 1] / np.maximum(np.linalg.norm(rel, axis=1), 1e-6), 0, 1)
        return neck_z - 0.028 - 0.035 * front**2

    def neck_radius(Q):
        return np.full(len(Q), 0.1)

    def neckline(Q):
        return z_cut(Q)

    def in_neck(Q):
        return (Q[:, 2] > z_cut(Q)) & (np.linalg.norm(Q[:, :2] - nc[:2], axis=1) < 0.1)

    def bodice_face(Q):
        z = Q[:, 2]
        if in_neck(Q).any() or (z > neck_z).any():
            return False
        if (z < belt_z - 0.012).any():
            return False
        # Sleeves stop just above the wrist.
        for h, a in fore.values():
            if (((Q - h) @ a > -0.012) & (np.linalg.norm(Q - h, axis=1) < 0.12)).any():
                return False
        return True

    P, F, keep, _ = G.subset(TP, TF, bodice_face)
    src = tsrc[keep]
    edge = G.boundary(F, len(P))
    P = P.copy()
    for i in np.nonzero(edge)[0]:
        q = P[i]
        if q[2] > neck_z - 0.1 and np.linalg.norm(q[:2] - nc[:2]) < 0.11:
            q[2] = z_cut(q[None])[0]
        elif q[2] < belt_z + 0.03 and abs(q[0]) < 0.2:
            q[2] = belt_z - 0.008
        for h, a in fore.values():
            d = (q - h) @ a
            if np.linalg.norm(q - h) < 0.12 and d > -0.05:
                q -= a * (d + 0.012)
    loose = cfg['skirt'] == 'knee'
    off = []
    for p in P:
        arm = abs(p[0]) > 0.17
        if arm:
            off.append(0.009 if loose else 0.006)
        else:
            below = max(0, (belt_z + 0.08 - p[2]) / 0.13)
            off.append((0.013 if loose else 0.007) + (0.02 if loose else 0.006) * below)
    P = G.inflate(P, F, np.array(off))
    pieces.append(Piece('bodice', P, F, CLOTH1, body.weights_of(src)))


    # Skirt: helper skirt, cut and widened, then draped.
    SP, SF, _, ssrc, _ = body.part('helper-skirt')
    knee_z = J['calf_l'][2]
    ankle_z = J['foot_l'][2]
    hem_z = knee_z - 0.06 if cfg['skirt'] == 'knee' else ankle_z + 0.01
    top_z = belt_z + 0.015
    P, F, keep, _ = G.subset(SP, SF, lambda Q: (Q[:, 2] > hem_z).all() and (Q[:, 2] < top_z + 0.03).all())
    centre = np.array([0.0, (J['thigh_l'][1] + J['thigh_r'][1]) / 2, 0])
    depth = np.clip((P[:, 2].max() - P[:, 2]) / (P[:, 2].max() - P[:, 2].min()), 0, 1)
    flare = 0.5 if cfg['skirt'] == 'knee' else 0.65
    P = P.copy()
    P[:, :2] = centre[:2] + (P[:, :2] - centre[:2]) * (1 + 0.035 + flare * depth[:, None] ** 1.3)
    sk = bl.mesh('skirt', P, F)
    bl.select_only(sk)
    m = sk.modifiers.new('sub', 'SUBSURF')
    m.levels = 1
    m.subdivision_type = 'SIMPLE'
    bl.apply_modifiers(sk)
    Ps = bl.coords(sk)
    rng = np.random.default_rng(3)
    Ps[:, :2] += rng.normal(0, 0.0006, (len(Ps), 2))
    bl.set_coords(sk, Ps)
    zmax = Ps[:, 2].max()
    pin = np.clip(1 - (zmax - Ps[:, 2]) / 0.05, 0, 1)
    # The collider has no forearms or hands: they would leave dents.
    armish = np.zeros(len(body.V), bool)
    for i, ws in zip(full_idx, body.weights_of(full_idx)):
        armish[i] = sum(w for n_, w in ws if n_[:-2] in ('forearm', 'hand', 'fingers', 'tips', 'thumb')) > 0.2
    cf = [f for f in body.base.faces[body.base.group_faces('body')] if not armish[f].any()]
    bodyob = bl.mesh('collider', body.V[full_idx], [[np.searchsorted(full_idx, v) for v in f] for f in cf])
    sk = G.drape(sk, bodyob, pin, frames=90, stiff=10, bend=0.05, mass=0.35)
    P = bl.coords(sk)
    F = [list(p.vertices) for p in sk.data.polygons]
    bpy.data.objects.remove(sk)
    P = G.smooth_rim(P, F, rounds=10, amount=0.5, axes=(2,), keep=lambda q: q[2] < hem_z + 0.08)
    pieces.append(Piece('skirt', P, F, CLOTH1, skirt_weights(P, top_z, hem_z, centre)))

    if cfg.get('apron'):
        rel_s = P - centre
        ang = np.degrees(np.arctan2(np.abs(rel_s[:, 0]), -rel_s[:, 1]))
        apron_hem = hem_z + 0.12
        fm = [(ang[f] < 62).all() and (P[f, 2] > apron_hem).all() and (P[f, 2] < belt_z + 0.004).all() for f in F]
        F0 = [f for f, k in zip(F, fm) if k]
        vs = np.unique(np.array(F0).ravel())
        rm = {v: i for i, v in enumerate(vs)}
        AP = P[vs].copy()
        AF = [[rm[v] for v in f] for f in F0]
        AP = G.smooth_rim(AP, AF, rounds=12, amount=0.6)
        AP = G.inflate(AP, AF, np.full(len(AP), 0.007))
        pieces.append(Piece('apron', AP, AF, CLOTH3, skirt_weights(AP, top_z, hem_z, centre)))

    # Belt over the seam.
    bodice = pieces[0]
    allP = np.vstack([pc.P for pc in pieces if pc.name in ('bodice', 'skirt', 'apron')])
    allP = allP[np.abs(allP[:, 0]) < 0.2]
    V, F = G.ring(allP, belt_z, centre, 0.032 if loose else 0.024, out=0.004, slope=-0.01)
    pieces.append(Piece('belt', V, F, LEATHER))
    if loose:
        V, F = G.rounded_box((0.11, -0.07, belt_z - 0.07), (0.035, 0.016, 0.05))
        pieces.append(Piece('pouch', V, F, LEATHER))

    # Shoes: the sock of the tights helper, without toes, padded.
    P, F, keep, _ = G.subset(TP, TF, lambda Q: (Q[:, 2] < ankle_z + 0.035).all())
    sadj = G.neighbours(F, len(P))
    edge = G.boundary(F, len(P))
    P = G.laplacian(P, sadj, 3, lock=edge, amount=0.4)
    P = G.inflate(P, F, np.full(len(P), 0.004))
    pieces.append(Piece('shoes', P, F, LEATHER, body.weights_of(tsrc[keep])))
    BP, BF, _, bsrc, _ = body.part('body')
    adj = G.neighbours(BF, len(BP))


    # --- head: hair, beard, coif, eyes ---------------------------------
    HP, HF, huv, hsrc, hfi = body.part('body')
    W0 = [ws[0][0] if ws else '' for ws in body.weights_of(hsrc)]
    headish = np.array([w in ('head', 'neck') for w in W0])
    eyes = [body.V[body.base.group_verts(f'helper-{s}-eye')] for s in 'lr']
    eye_c = [e.mean(0) for e in eyes]
    z_eye = (eye_c[0][2] + eye_c[1][2]) / 2
    z_mouth = body.V[body.base.group_verts('joint-mouth')].mean(0)[2]
    hc = HP[headish & (HP[:, 2] > z_eye - 0.02)].mean(0)
    rel = HP - hc
    phi = np.degrees(np.arctan2(np.abs(rel[:, 0]), -rel[:, 1]))  # 0 front, 180 back
    dz = HP[:, 2] - z_eye

    def curve(points, x):
        xs, ys = zip(*points)
        return np.interp(x, xs, ys)

    def shell(name, mask, offset_fn, slot, fringe=0.02, smooth=0):
        """Faces of the body whose vertices all pass mask, lifted off."""
        fmask = np.array([mask[f].all() for f in HF])
        F0 = HF[fmask]
        vs = np.unique(F0.ravel())
        remap = -np.ones(len(HP), dtype=np.int64)
        remap[vs] = np.arange(len(vs))
        F = remap[F0]
        P = G.smooth_rim(HP[vs].copy(), F, rounds=14, amount=0.6)
        edge = G.boundary(F, len(P))
        adj = G.neighbours(F, len(P))
        # distance to the rim in metres, along edges
        dist = np.where(edge, 0.0, 1.0)
        for _ in range(40):
            for i in range(len(P)):
                if len(adj[i]):
                    d = (dist[adj[i]] + np.linalg.norm(P[adj[i]] - P[i], axis=1)).min()
                    if d < dist[i]:
                        dist[i] = d
        off = np.array([offset_fn(i_src, d) for i_src, d in zip(vs, dist)])
        P = G.inflate(P, F, off)
        if smooth:
            # cloth spans the ear instead of following its whorls
            P = G.laplacian(P, adj, smooth, lock=edge, amount=0.5)
        pc = Piece(name, P, F, slot, body.weights_of(hsrc[vs]))
        pc.extra['rim'] = dist
        pc.extra['src'] = vs
        return pc

    if cfg.get('coif'):
        # a married woman's linen coif hides all of the hair
        top = curve([(0, 0.05), (40, 0.047), (70, 0.02), (90, -0.035), (130, -0.07), (180, -0.08)], phi)
        mask = headish & (dz > top)
        ear = HP[headish & (np.abs(HP[:, 2] - z_eye + 0.015) < 0.02)]
        ears = [ear[np.argmax(ear[:, 0])], ear[np.argmin(ear[:, 0])]]
        def coif_off(i, d):
            q = HP[i]
            back = np.clip((phi[i] - 60) / 100, 0, 1)
            low = np.clip((z_eye - q[2]) / 0.14, 0, 1)
            crown = np.clip((q[2] - z_eye - 0.03) / 0.08, 0, 1) * np.clip(-(q[1] - hc[1]) / -0.08, 0, 1)
            over_ear = max(np.exp(-(np.linalg.norm(q - e) / 0.03) ** 2) for e in ears)
            return 0.009 + 0.007 * back * low + 0.010 * crown + 0.004 * over_ear + 0.003 * min(1, d / 0.01)
        pieces.append(shell('coif', mask, coif_off, LINEN, smooth=12))
    else:
        line = curve([(0, 0.066), (30, 0.058), (55, 0.042), (78, 0.012), (88, 0.0), (98, 0.022), (118, -0.035), (150, -0.075), (180, -0.088)], phi)
        mask = headish & (dz > line)
        def hair_off(i, d):
            q = HP[i]
            crown = np.clip((q[2] - z_eye - 0.05) / 0.06, 0, 1)
            return (0.004 + 0.008 * crown) * np.clip(d / 0.015, 0.15, 1)
        hair = shell('hair', mask, hair_off, HAIR)
        pieces.append(hair)
        V, Q, R = G.cards(hair.P, hair.F, lambda p: 0.024 if p[2] > z_eye + 0.03 else 0.017, width=0.009, every=1, seed=4)
        pc = Piece('hair_cards', V, Q, HAIR, nearest_weights(body, hsrc, V))
        pc.extra['rim'] = R
        pieces.append(pc)
    if cfg.get('beard'):
        line = curve(BEARD_LINE, phi)
        lips = (np.abs(rel[:, 0]) < 0.028) & (np.abs(HP[:, 2] - z_mouth) < 0.009) & (phi < 40)
        chin_under = (HP[:, 2] > z_mouth - 0.10)
        mask = headish & (phi < 96) & (dz < line) & chin_under & ~lips
        mask &= ~((HP[:, 2] > z_mouth + 0.022) & (phi < 25))  # nose
        def beard_off(i, d):
            return 0.0035 * np.clip(d / 0.012, 0.1, 1) + 0.002
        beard = shell('beard', mask, beard_off, HAIR)
        pieces.append(beard)
        V, Q, R = G.cards(beard.P, beard.F, lambda p: 0.013, width=0.008, every=1, seed=7, down=0.85, keep=lambda p: p[2] < z_mouth - 0.015)
        pc = Piece('beard_cards', V, Q, HAIR, nearest_weights(body, hsrc, V))
        pc.extra['rim'] = R
        pieces.append(pc)
    for s, c in zip('lr', eye_c):
        r = np.linalg.norm(eyes['lr'.index(s)] - c, axis=1).mean() * 0.98
        V, F, uv = [], [], []
        nu, nv = 14, 10
        for j in range(nv + 1):
            th = math.pi * j / nv
            for i in range(nu):
                a = 2 * math.pi * i / nu
                d = np.array([math.sin(th) * math.cos(a), -math.cos(th), math.sin(th) * math.sin(a)])
                V.append(c + d * r)
        for j in range(nv):
            for i in range(nu):
                a, b = j * nu + i, j * nu + (i + 1) % nu
                F.append([a, b, b + nu, a + nu])
        V = np.array(V)
        pc = Piece('eye_' + s, V, F, EYE, nearest_weights(body, hsrc, V))
        pc.extra['centre'] = c
        pc.extra['radius'] = r
        pieces.append(pc)

    # --- body remains ---------------------------------------------------
    objs = []
    for pc in pieces:
        o = bl.mesh(pc.name, pc.P, pc.F)
        objs.append(o)
    hide = G.covered(bodyob, objs, reach=0.08)
    hide |= BP[:, 2] < ankle_z + 0.02
    # keep a margin of one ring around anything visible
    vis = ~hide
    for _ in range(2):
        vis = vis | np.array([vis[a].any() if len(a) else False for a in adj])
    keepf = [not all(~vis[v] for v in f) for f in BF]
    keepf = np.array(keepf)
    # Legs under the skirt are never seen, but where the draped cloth grazes
    # a thigh they would poke through once the legs move: drop them.
    bw = body.weights_of(bsrc)
    legish = np.array([sum(w for n_, w in ws if n_[:-2] in ('thigh', 'calf') or n_ == 'pelvis') > 0.6 for ws in bw])
    under = legish & (BP[:, 2] > hem_z + 0.05) & (BP[:, 2] < belt_z - 0.01)
    keepf &= np.array([not under[list(f)].all() for f in BF])
    fi = body.base.group_faces('body')[keepf]
    P, F, uv, src, _ = body.part('body', fi)
    legs = np.array([p[2] < pelvis_z - 0.02 for p in P])
    for o in objs:
        bpy.data.objects.remove(o)
    bpy.data.objects.remove(bodyob)
    skin = Piece('body', P, F, SKIN, body.weights_of(src), uv=uv, keep_uv=True)
    skin.extra['legs'] = legs
    face_slot = np.array([HOSE if all(P[v, 2] < pelvis_z - 0.02 for v in f) else SKIN for f in F])
    if cfg['skirt'] == 'floor':
        face_slot[:] = np.where(face_slot == HOSE, HOSE, SKIN)
    skin.extra['face_slot'] = face_slot
    pieces.insert(0, skin)

    # Landmarks for painting.
    def surface(p, along=np.array([0, -1, 0])):
        d = np.linalg.norm(HP - p, axis=1)
        return HP[np.argmin(d)]

    def front_most(zc, xc=0.0, tol=0.006):
        sel = headish & (np.abs(HP[:, 2] - zc) < tol) & (np.abs(HP[:, 0] - xc) < tol)
        return HP[sel][np.argmin(HP[sel, 1])]

    L = {}
    L['eye_l'], L['eye_r'] = eye_c
    L['eye_radius'] = float(np.linalg.norm(eyes[0] - eye_c[0], axis=1).mean())
    L['nose'] = front_most(z_eye - 0.032)
    L['mouth'] = front_most(z_mouth)
    L['chin'] = front_most(z_mouth - 0.035)
    for s_, c in zip('lr', eye_c):
        L['cheek_' + s_] = surface(c + np.array([np.sign(c[0]) * 0.012, -0.005, -0.03]))
        L['brow_' + s_] = surface(c + np.array([np.sign(c[0]) * 0.004, -0.01, 0.018]))
        side = headish & (np.abs(HP[:, 2] - (z_eye - 0.012)) < 0.01) & (np.sign(HP[:, 0]) == np.sign(c[0]))
        L['ear_' + s_] = HP[side][np.argmax(np.abs(HP[side, 0]))]
        L['knuckles_' + s_] = J['fingers_' + s_]
        L['palm_' + s_] = (J['hand_' + s_] + J['fingers_' + s_]) / 2
    L['z_eye'], L['z_mouth'], L['hc'] = z_eye, z_mouth, hc
    L['crown'] = np.array([0, hc[1] + 0.025, HP[headish, 2].max()])
    L['belt_z'], L['hem_z'] = belt_z, hem_z
    return body, pieces, L


def finish_figure(name, cfg, body, pieces, L, out, size=1024):
    import finish as X
    import paint
    import raster

    male = cfg['macro']['gender'] > 0.5
    J = body.joints
    for pc in pieces:
        P = pc.P
        det = np.zeros(len(P))
        if pc.name in ('hair', 'beard', 'coif', 'eye_l', 'eye_r', 'collar', 'hair_cards', 'beard_cards'):
            det[:] = 1
        elif pc.name == 'body':
            for s_ in 'lr':
                det = np.maximum(det, (np.linalg.norm(P - J['hand_' + s_], axis=1) < 0.12).astype(float))
            det = np.maximum(det, (P[:, 2] > L['z_mouth'] - 0.08).astype(float))
        pc.extra['detail'] = det
        if pc.slot in (CLOTH1, CLOTH2, CLOTH3) or pc.name in ('apron', 'skirt', 'bodice'):
            pc.extra['hem'] = P[:, 2] - P[:, 2].min()
        else:
            pc.extra['hem'] = np.full(len(P), 1.0)
        if 'rim' not in pc.extra:
            edge = G.boundary(pc.F, len(P))
            rim = np.where(edge, 0.0, 1.0)
            adj = G.neighbours(pc.F, len(P))
            for _ in range(6):
                for i in range(len(P)):
                    if len(adj[i]):
                        d = (rim[adj[i]] + np.linalg.norm(P[adj[i]] - P[i], axis=1)).min()
                        rim[i] = min(rim[i], d)
            pc.extra['rim'] = rim
        w = pc.weights or nearest_weights(body, body.base.group_verts('body'), P)
        pc.weights = [list(ws) + ([('detail', 1.0)] if det[i] > 0.5 else []) for i, ws in enumerate(w)]
    objs = X.make_objects(pieces, SLOT_NAMES)
    for o, pc in zip(objs, pieces):
        if pc.name in ('bodice', 'skirt', 'apron', 'coif', 'collar'):
            m = o.modifiers.new('rim', 'SOLIDIFY')
            m.thickness = 0.004
            m.offset = -1
            m.use_rim_only = True
            m.use_rim = True
            bl.apply_modifiers(o)
    src = bl.join(objs, name)
    # Texel density: faces and hands larger, eyes larger still.
    bl.select_only(src)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode='OBJECT')
    me = src.data
    det = np.array([d.value for d in me.attributes['fine'].data])
    mats = np.array([p.material_index for p in me.polygons])
    fdet = np.array([det[list(p.vertices)].mean() for p in me.polygons])
    fz = np.array([np.mean([me.vertices[v].co.z for v in p.vertices]) for p in me.polygons])

    def factor(i):
        if mats[i] == EYE:
            return 2.2
        if mats[i] == SKIN and fz[i] > L['z_mouth'] - 0.07:
            return 2.4
        if mats[i] in (HAIR,) or (fdet[i] > 0.5 and mats[i] == SKIN):
            return 1.5
        if mats[i] == LINEN and fz[i] > L['z_mouth']:
            return 1.4
        return 1

    X.scale_islands(src, factor)
    X.pack(src)
    # High-poly for the normal bake: smooth and with fine wrinkles in cloth.
    hi = src.copy()
    hi.data = src.data.copy()
    hi.name = 'hi'
    bpy.context.scene.collection.objects.link(hi)
    m = hi.modifiers.new('sub', 'SUBSURF')
    m.levels = 2
    bl.apply_modifiers(hi)
    HPo = bl.coords(hi)
    HN = bl.normals(hi)
    hm = np.zeros(len(HPo))
    vmat = np.zeros(len(HPo), dtype=int)
    for p in hi.data.polygons:
        vmat[list(p.vertices)] = p.material_index
    clothy = np.isin(vmat, [CLOTH1, CLOTH2, CLOTH3, LINEN])
    k = HPo
    wr = (paint.fbm(k * np.array([1, 1, 0.25]), 60, 3, 5) - 0.5) * 0.004
    wr += (paint.fbm(k, 160, 2, 9) - 0.5) * 0.0015
    near_belt = np.exp(-((k[:, 2] - L['belt_z']) / 0.05) ** 2)
    wr += near_belt * np.sin(k[:, 2] * 260 + 6 * paint.noise(k, 30, 3)) * 0.0025
    for s_ in 'lr':
        e = np.linalg.norm(k - J['forearm_' + s_], axis=1)
        wr += np.exp(-(e / 0.05) ** 2) * np.sin(k[:, 2] * 300 + 4 * paint.noise(k, 40, 4)) * 0.002
    HPo = HPo + HN * (wr * clothy)[:, None]
    bl.set_coords(hi, HPo)
    tris_all = sum(len(p.vertices) - 2 for p in src.data.polygons)
    near = X.decimated(src, min(1, 9500 / tris_all), 'near', protect=0)
    mid = X.decimated(src, 1, 'mid0', drop_slots=(EYE,))
    tris_src = sum(len(p.vertices) - 2 for p in mid.data.polygons)
    bpy.data.objects.remove(mid)
    mid = X.decimated(src, 1600 / tris_src, 'mid', drop_slots=(EYE,), protect=0)
    far = X.decimated(src, 340 / tris_src, 'far', drop_slots=(EYE,), protect=0)
    print('tris', [sum(len(p.vertices) - 2 for p in o.data.polygons) for o in (near, mid, far)])
    # Arms swing, so they must not darken the clothes nor lend the skirt
    # their normals: bake AO with forearms and hands held out to the sides.
    def arms_out(ob):
        keep = bl.coords(ob)
        moved = keep.copy()
        gi = {g.index: g.name for g in ob.vertex_groups}
        for v in ob.data.vertices:
            for e in v.groups:
                n_ = gi[e.group]
                if n_[:-2] in ('forearm', 'hand', 'fingers', 'tips', 'thumb'):
                    moved[v.index, 0] += (1 if n_.endswith('_l') else -1) * 0.35 * e.weight
        bl.set_coords(ob, moved)
        return keep
    kept = [arms_out(o) for o in (src, hi, near)]
    for o in (hi, near, mid, far):
        o.hide_render = False
    nrm = X.bake('NORMAL', near, size, samples=1, high=hi, cage=0.012)
    for o in (hi, near, mid, far):
        o.hide_render = True
    ao = X.bake('AO', src, size, samples=48)
    for o, k in zip((src, hi, near), kept):
        bl.set_coords(o, k)
    for o in (near, mid, far):
        o.hide_render = False
    import pickle

    np.savez(os.path.join(out, name + '_bake.npz'), nrm=nrm, ao=ao)
    pickle.dump(dict(L=L, J=J, cfg=cfg), open(os.path.join(out, name + '_meta.pkl'), 'wb'))
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, name + '.blend'))
    paint_export(name, out, size)


def paint_export(name, out, size=1024):
    import pickle

    import finish as X
    import paint
    import raster

    if name + '.blend' not in bpy.data.filepath:
        bpy.ops.wm.open_mainfile(filepath=os.path.join(out, name + '.blend'))
    meta = pickle.load(open(os.path.join(out, name + '_meta.pkl'), 'rb'))
    L, J, cfg = meta['L'], meta['J'], meta['cfg']
    male = cfg['macro']['gender'] > 0.5
    bk = np.load(os.path.join(out, name + '_bake.npz'))
    nrm, ao = bk['nrm'], bk['ao']
    src = bpy.data.objects[name]
    near, mid, far = (bpy.data.objects[k] for k in ('near', 'mid', 'far'))
    # Rasterise attributes of the full mesh.
    A = X.loops_arrays(src)
    attrs = np.concatenate(
        [A['P'], A['N'], A['slot'][:, None], A['attrs']['rim'][:, None], A['attrs']['hem'][:, None]], 1
    ).astype(np.float32)
    img, mask, _ = raster.rasterise(A['UV'], A['tris'], attrs, size)
    img, mask2 = raster.dilate(img, mask, 3)
    P, N = img[..., 0:3].astype(np.float64), img[..., 3:6].astype(np.float64)
    slot = np.round(img[..., 6]).astype(int)
    rim, hem = img[..., 7], img[..., 8]
    col = np.ones(P.shape) * 0.5
    alpha = np.ones(P.shape[:2])
    # shaved or bearded skin below the beard line, shading softly into the cheek
    rel = P - L['hc']
    phi = np.degrees(np.arctan2(np.abs(rel[..., 0]), -rel[..., 1]))
    xs, ys = zip(*BEARD_LINE)
    under = np.interp(phi, xs, ys) - (P[..., 2] - L['z_eye'])
    jaw = paint.smoothstep(-0.002, 0.012, under) * (phi < 100) * (P[..., 2] > L['z_mouth'] - 0.11)
    L['jaw_mask'] = jaw
    sel = slot == SKIN
    col[sel] = paint.skin(P[sel], N[sel], {k: (v[sel] if isinstance(v, np.ndarray) and v.shape == P.shape[:2] else v) for k, v in L.items()}, male)
    sel = np.isin(slot, [CLOTH1, CLOTH2, CLOTH3])
    patches = cfg.get('patches', [])
    col[sel] = paint.cloth(P[sel], N[sel], hem[sel], rim[sel], 'wool', patches=patches)
    sel = slot == LINEN
    col[sel] = paint.linen(P[sel], N[sel], rim[sel])
    sel = slot == LEATHER
    col[sel] = paint.leather(P[sel], N[sel])
    sel = slot == HOSE
    col[sel] = paint.hose(P[sel], N[sel])
    sel = slot == HAIR
    beardy = P[..., 2] < L['z_eye'] - 0.02
    c, a = paint.hair(P[sel & ~beardy], N[sel & ~beardy], rim[sel & ~beardy], L['crown'], seed=2)
    col[sel & ~beardy], alpha[sel & ~beardy] = c, a
    c, a = paint.hair(P[sel & beardy], N[sel & beardy], rim[sel & beardy], L['nose'] + np.array([0, -0.03, 0.03]), seed=5, coarse=0.8)
    col[sel & beardy], alpha[sel & beardy] = c, a
    for s_ in 'lr':
        sel = (slot == EYE) & (np.sign(P[..., 0]) == np.sign(L['eye_' + s_][0]))
        col[sel] = paint.eye(P[sel], L['eye_' + s_], L['eye_radius'])
    occ = ao[::-1, :, 0] if False else ao[..., 0]
    occ = np.clip(occ, 0, 1)
    # Hair cards and eyes sit inside other surfaces: only a hint of AO.
    occ = np.where(slot == HAIR, 0.6 + 0.4 * occ, occ)
    occ = np.where(slot == EYE, 0.75 + 0.25 * occ, occ)
    occ = np.where(slot == SKIN, occ ** 0.7, occ)
    # gentle painted light: darker towards the feet, AO with a warm tint
    shade = 0.78 + 0.22 * np.clip(P[..., 2] / 1.6, 0, 1)
    occ_t = occ[..., None] * np.array([1, 0.97, 0.93]) + (1 - occ[..., None]) * np.array([0.32, 0.24, 0.2])
    col = col * occ_t * shade[..., None]
    col = np.clip(col, 0, 1)
    rgba = np.concatenate([col, alpha[..., None]], -1)
    rgba[~mask2] = [0.5, 0.5, 0.5, 1]
    # Blender images start at the bottom row.
    rgba_img = (rgba[::-1] * 255).round().astype(np.uint8)
    # Thin layers (hair cards over the shell, eyes behind lids) catch the
    # wrong surface in the bake: keep their own smooth normals, and drop any
    # baked normal that turns away from the surface.
    nrm = nrm.copy()
    flat = np.isin(slot, [HAIR, EYE]) | (nrm[..., 2] < 0.6)
    nrm[flat, :3] = [0.5, 0.5, 1.0]
    nrm_img = (np.clip(nrm[::-1, :, :3], 0, 1) * 255).round().astype(np.uint8)
    np.save(os.path.join(out, name + '_c.npy'), rgba_img)
    np.save(os.path.join(out, name + '_n.npy'), nrm_img)
    # Bones in the game frame.
    import finish as X2
    bones = []
    for bname, parent in mh.BONES:
        bones.append({'name': bname, 'parent': parent, 'head': X2.to_three(J[bname]).round(5).tolist()})
    extra = {k: X2.to_three(J[k]).round(5).tolist() for k in J if k not in dict(mh.BONES)}
    bone_index = {b: i for i, (b, _) in enumerate(mh.BONES)}
    chunks, lods, offset = [], [], 0
    for o in (near, mid, far):
        Ld = X.loops_arrays(o)
        info, parts = X.lod_chunks(Ld, bone_index, offset)
        offset += sum(len(p) for p in parts)
        chunks += parts
        lods.append(info)
    header = dict(
        name=name,
        female=not male,
        slots=SLOT_NAMES,
        bones=bones,
        points=extra,
        lods=lods,
        height=float(X2.to_three(np.array([0, 0, L['crown'][2]]))[1]),
    )
    X.pack_binary(os.path.join(out, name + '.bin'), header, chunks)
    print('wrote', name, [l['triangles'] for l in lods], os.path.getsize(os.path.join(out, name + '.bin')))


def preview_pieces(pieces, path, **kw):
    colours = {
        SKIN: (0.75, 0.5, 0.38, 1),
        CLOTH1: (0.45, 0.16, 0.1, 1),
        LEATHER: (0.25, 0.15, 0.08, 1),
        LINEN: (0.85, 0.82, 0.72, 1),
        HAIR: (0.2, 0.12, 0.07, 1),
    }
    for pc in pieces:
        o = bl.mesh(pc.name, pc.P, pc.F)
        bl.smooth_shade(o)
        c = colours.get(pc.slot, (0.5, 0.5, 0.5, 1))
        if pc.name == 'body':
            c = (0.75, 0.5, 0.38, 1)
        o.data.materials.append(bl.material(pc.name, c))
    for k in ('a', 'b'):
        bl.preview(path + k + '.png', yaw=0.5 if k == 'a' else 2.9, **kw)


if __name__ == '__main__':
    args = sys.argv[sys.argv.index('--') + 1 :] if '--' in sys.argv else ['mann', '/var/tmp/werk/out']
    name, out = args[0], args[1]
    if '--repaint' in sys.argv:
        paint_export(name, out)
        sys.exit(0)
    body, pieces, L = build(name, FIGURES[name])
    if '--preview' in sys.argv:
        preview_pieces(pieces, os.path.join(out, name), target=(0, 0.85, 0), distance=3.2, pitch=0.1)
    else:
        finish_figure(name, FIGURES[name], body, pieces, L, out)
