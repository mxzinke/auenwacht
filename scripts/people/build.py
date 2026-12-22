"""Builds one body with its whole wardrobe: blender -b -P build.py -- <name> <outdir>

One MakeHuman body in painted proportions, and every garment and head-dress
it can wear in one mesh. Each vertex carries a part number; the game keeps a
bit mask per person and folds away what that person does not wear, so a
street full of different people stays a handful of draw calls.

Steps: garments cut cleanly from the helper geometry (shirt, tunic, doublet,
kirtle, aprons), skirts draped by cloth simulation, hair, beard and
head-dresses shaped over the skull, eyes. Then UV atlas, baking per outfit
(normals of the folds, ambient occlusion), painting in numpy, three levels of
detail and a compact binary for the game.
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
SKIN, HAIR, EYE, CLOTH1, CLOTH2, CLOTH3, LEATHER, LINEN, HOSE, HAT = range(10)
SLOT_NAMES = ['skin', 'hair', 'eye', 'cloth1', 'cloth2', 'cloth3', 'leather', 'linen', 'hose', 'hat']
# Parts: bit numbers of the per-person mask. src/world/humanAttire.ts has
# the same list.
PARTS = [
    'body', 'shirt', 'shoes', 'belt', 'tunic', 'wams', 'smock', 'pouch', 'beard', 'hair',
    'coif', 'hood', 'felt', 'straw', 'cap', 'veil', 'kerchief', 'braid', 'thighs', 'apron',
    'gown', 'helm', 'gambeson', 'skirt',
]
PART = {n: i for i, n in enumerate(PARTS)}

FIGURES = {
    'mann': dict(
        macro=dict(gender=1.0, age=0.5, muscle=0.62, weight=0.55, height=0.45, proportions=0.6),
        male=True,
        # outfits baked together: each part takes its light from the first
        # pass that contains it
        passes=[
            # the face without a beard first: boys and the shaved have no
            # beard shadow on the chin
            ['body', 'shirt', 'shoes', 'thighs', 'hair'],
            ['body', 'shirt', 'shoes', 'tunic', 'skirt', 'belt', 'pouch', 'beard'],
            ['body', 'shirt', 'shoes', 'wams', 'belt', 'thighs', 'felt', 'hair'],
            ['body', 'shirt', 'shoes', 'tunic', 'skirt', 'belt', 'hood'],
            ['body', 'shirt', 'shoes', 'tunic', 'skirt', 'belt', 'coif', 'beard'],
            ['body', 'shirt', 'shoes', 'wams', 'belt', 'thighs', 'straw', 'hair'],
            ['body', 'shirt', 'shoes', 'wams', 'belt', 'thighs', 'cap', 'hair', 'beard'],
            # aprons last, so the garments under them are lit without
            ['body', 'shirt', 'shoes', 'tunic', 'skirt', 'belt', 'smock', 'hair'],
            # soldiers and the Vogt or a master
            ['body', 'shirt', 'shoes', 'belt', 'gambeson', 'thighs', 'helm'],
            ['body', 'shirt', 'shoes', 'tunic', 'belt', 'gown', 'cap', 'hair', 'beard'],
        ],
    ),
    'frau': dict(
        macro=dict(gender=0.0, age=0.48, muscle=0.5, weight=0.55, height=0.45, proportions=0.6, cup=0.45),
        male=False,
        passes=[
            ['body', 'shirt', 'shoes', 'hair', 'braid'],
            ['body', 'shirt', 'shoes', 'tunic', 'belt', 'coif'],
            ['body', 'shirt', 'shoes', 'tunic', 'belt', 'veil'],
            ['body', 'shirt', 'shoes', 'tunic', 'belt', 'kerchief'],
            ['body', 'shirt', 'shoes', 'tunic', 'belt', 'apron', 'braid', 'hair'],
        ],
    ),
}

# Upper edge of the beard over the angle round the head (0 = front), in
# metres above the eyes: moustache, down to the mouth corners, up the cheeks
# to the sideburns.
BEARD_LINE = [(0, -0.040), (22, -0.046), (35, -0.058), (55, -0.050), (72, -0.032), (86, -0.006), (95, 0.0)]


SHAPE_KEYS = ('shape1', 'shape2', 'shape3', 'shape4')


class Piece:
    """Geometry with per-vertex bone weights, a material slot and a part."""

    def __init__(self, name, P, F, slot, weights=None, uv=None, keep_uv=False, part='body'):
        self.name, self.P, self.F, self.slot = name, np.asarray(P, float), [list(f) for f in F], slot
        self.weights = weights
        self.uv = uv
        self.keep_uv = keep_uv
        self.part = PART[part]
        self.extra = {}


def nearest_weights(body, src_idx, P):
    """Weights of the nearest source vertices for arbitrary points."""
    pts = body.V[src_idx]
    kd = kdtree.KDTree(len(pts))
    for i, p in enumerate(pts):
        kd.insert(p, i)
    kd.balance()
    out = []
    for p in P:
        acc, tot = {}, 0
        for co, i, d in kd.find_n(p, 4):
            w = 1 / (d + 0.004)
            tot += w
            for name, x in body.weights_of([src_idx[i]])[0]:
                acc[name] = acc.get(name, 0) + x * w
        out.append(sorted(((k, v / tot) for k, v in acc.items()), key=lambda kv: -kv[1])[:4])
    return [normalise(w) for w in out]


def normalise(ws):
    ws = [(k, w) for k, w in ws if w > 1e-4]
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
        ws.append(('thigh_l' if s > 0 else 'thigh_r', r * s * s))
        ws.append(('skirt_front' if c > 0 else 'skirt_back', r * c * c))
        out.append(normalise(ws))
    return out


def build(name, cfg):
    bl.clear()
    male = cfg['male']
    body = Body(**cfg['macro'])
    J = body.joints
    pieces = []
    full_idx = body.base.group_verts('body')

    # --- landmarks ------------------------------------------------------
    neck_z = J['neck'][2]
    pelvis_z = J['pelvis'][2]
    knee_z = J['calf_l'][2]
    ankle_z = J['foot_l'][2]
    shoulder_z = J['upperarm_l'][2]
    belt_z = pelvis_z + (0.075 if male else 0.11)
    BPt, BFt, _, _, _ = body.part('body')
    tree = G.body_tree(BPt, BFt)
    TP, TF, _, tsrc, _ = body.part('helper-tights')
    TT = G.triangles(TF)
    TW = body.weights_of(tsrc)

    def bones_w(ws, names):
        return sum(w for n_, w in ws if n_ in names)

    arm_w = {s: np.array([bones_w(ws, (f'forearm_{s}', f'hand_{s}', f'fingers_{s}', f'tips_{s}', f'thumb_{s}')) for ws in TW]) for s in 'lr'}
    upper_w = {s: np.array([bones_w(ws, (f'upperarm_{s}', f'forearm_{s}', f'hand_{s}')) for ws in TW]) for s in 'lr'}
    ringz = TP[np.abs(TP[:, 2] - (neck_z - 0.03)) < 0.01]
    ringz = ringz[np.abs(ringz[:, 0]) < 0.07]
    nc = np.array([0.0, ringz[:, 1].mean(), neck_z])

    def neckline(Q, front, back=0.0, base=0.026):
        rel = Q[:, :2] - nc[:2]
        r = np.maximum(np.linalg.norm(rel, axis=1), 1e-6)
        fr = np.clip(-rel[:, 1] / r, 0, 1)
        bk = np.clip(rel[:, 1] / r, 0, 1)
        return Q[:, 2] - (neck_z - base - front * fr**2 - back * bk**2)

    def wrist(Q, margin, W=None):
        out = np.full(len(Q), -1.0)
        for s in 'lr':
            h = J[f'hand_{s}']
            a = h - J[f'forearm_{s}']
            a /= np.linalg.norm(a)
            w = arm_w[s] if W is None else W[s]
            out = np.maximum(out, (Q - h) @ a + margin - 2 * (1 - np.clip(w * 1.5, 0, 1)))
        return out

    def upper_arm(Q, length):
        out = np.full(len(Q), -1.0)
        for s in 'lr':
            sh = J[f'upperarm_{s}']
            a = J[f'forearm_{s}'] - sh
            a /= np.linalg.norm(a)
            w = np.clip(upper_w[s] * 1.5, 0, 1)
            out = np.maximum(out, (Q - sh) @ a - length - 2 * (1 - w))
        return out

    def wrist_proj(P):
        out = np.full(len(P), -9.0)
        for s_, d in (('l', 1), ('r', -1)):
            h = J[f'hand_{s_}']
            a = h - J[f'forearm_{s_}']
            a /= np.linalg.norm(a)
            out = np.where(P[:, 0] * d > 0, (P - h) @ a, out)
        return out

    def arm_band(P):
        return np.clip((np.abs(P[:, 0]) - 0.15) / 0.04, 0, 1)

    def from_tights(pname, field, offset, slot, part, bands=(), loose=None, rounds=10, after=None):
        """A garment cut from the tights along the zero line of field and
        lifted by offset(P); loose(P) is the least distance to the body after
        smoothing, so the cloth hangs over hollows instead of tracing every
        muscle; after(P, F) adds folds. bands = [(field, slot)] recolour strips."""
        P, F, _, org, _ = G.cut(TP, TT, field(TP))
        W = [normalise(w) for w in G.carry(org, TW)]
        P = G.inflate(P, F, offset(P))
        if loose is not None:
            P = G.loosen(P, F, tree, loose, rounds=rounds)
        if after is not None:
            P = after(P, F)
        face_slot = np.full(len(F), slot)
        for bf, bslot in bands:
            P2, F2, side, org2, parent = G.cut(P, F, bf(P), keep='both')
            W = [normalise(w) for w in G.carry(org2, W)]
            face_slot = np.where(side, bslot, face_slot[parent])
            P, F = P2, F2
        pc = Piece(pname, P, F, slot, W, part=part)
        pc.extra['face_slot'] = face_slot
        return pc

    def sleeve_bell(P, amount, start=0.26):
        """Sleeves widen towards the cuff."""
        return amount * np.clip((wrist_proj(P) + start) / start, 0, 1) * arm_band(P)

    def blouse(P, amount):
        """Cloth gathered over the belt."""
        return amount * np.exp(-(((P[:, 2] - (belt_z + 0.035)) / 0.04) ** 2)) * (1 - arm_band(P))

    def folds(P, F, elbow=0.003, waist=0.004, waves=13):
        """Rings round the elbows, upright folds over the belt."""
        N = G.vertex_normals(P, F)
        disp = np.zeros(len(P))
        for s_ in 'lr':
            e = J['forearm_' + s_]
            a = J['hand_' + s_] - e
            a /= np.linalg.norm(a)
            t = (P - e) @ a
            near = np.exp(-((np.linalg.norm(P - e, axis=1) / 0.07) ** 2))
            disp += elbow * near * np.sin(t * 2 * np.pi / 0.03 + 0.8 * np.sin(P[:, 2] * 90))
        az = np.arctan2(P[:, 0], -(P[:, 1] - nc[1]))
        disp += waist * np.sin(az * waves + 1.3 * np.sin(az * 2)) * np.exp(-(((P[:, 2] - (belt_z + 0.03)) / 0.035) ** 2)) * (1 - arm_band(P))
        return P + N * disp[:, None]

    def drape_skirt(pname, hem, flare, slot, part, band=None, out=0.0, top_z=None, folds=0):
        SP, SF, _, ssrc, _ = body.part('helper-skirt')
        top = belt_z + 0.015 if top_z is None else top_z
        P, F, keep, _ = G.subset(SP, SF, lambda Q: (Q[:, 2] > hem - 0.03).all() and (Q[:, 2] < top + 0.03).all())
        centre = np.array([0.0, (J['thigh_l'][1] + J['thigh_r'][1]) / 2, 0])
        depth = np.clip((P[:, 2].max() - P[:, 2]) / (P[:, 2].max() - P[:, 2].min()), 0, 1)
        P = P.copy()
        P[:, :2] = centre[:2] + (P[:, :2] - centre[:2]) * (1 + 0.04 + flare * depth[:, None] ** 1.3)
        sk = bl.mesh(pname, P, F)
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
        col = collider()
        sk = G.drape(sk, col, pin, frames=90, stiff=10, bend=0.05, mass=0.35)
        bpy.data.objects.remove(col)
        P = bl.coords(sk)
        F = G.triangles([list(p.vertices) for p in sk.data.polygons])
        bpy.data.objects.remove(sk)
        # a clean, level hem
        P, F, _, org, _ = G.cut(P, F, hem - P[:, 2])
        P = G.smooth_rim(P, F, rounds=6, amount=0.4, axes=(0, 1))
        if out:
            # over another skirt: pushed out from the legs, more towards the hem
            rel = P[:, :2] - centre[:2]
            r = np.maximum(np.linalg.norm(rel, axis=1, keepdims=True), 1e-6)
            down = np.clip((top - P[:, 2]) / max(top - hem, 1e-3), 0, 1)[:, None]
            P[:, :2] += rel / r * out * (0.4 + 0.6 * down)
        if folds:
            # falling folds, deeper towards the hem
            rel = P[:, :2] - centre[:2]
            r = np.maximum(np.linalg.norm(rel, axis=1, keepdims=True), 1e-6)
            az = np.arctan2(rel[:, 0], -rel[:, 1])
            down = np.clip((top - P[:, 2]) / max(top - hem, 1e-3), 0, 1)
            wave = np.sin(az * folds + 1.7 * np.sin(az * 3 + 1.1)) * (0.004 + 0.008 * down**1.3)
            P[:, :2] += rel / r * wave[:, None]
        face_slot = np.full(len(F), slot)
        if band is not None:
            P, F2, side, org, _ = G.cut(P, F, P[:, 2] - (hem + band), keep='both')
            face_slot = np.where(side, CLOTH2, slot)
            F = F2
        pc = Piece(pname, P, F, slot, skirt_weights(P, top, hem, centre), part=part)
        pc.extra['face_slot'] = face_slot
        pc.extra['centre'] = centre
        return pc

    _collider = {}

    def collider():
        # no forearms or hands: they would leave dents in the cloth
        armish = np.zeros(len(body.V), bool)
        for i, ws in zip(full_idx, body.weights_of(full_idx)):
            armish[i] = sum(w for n_, w in ws if n_[:-2] in ('forearm', 'hand', 'fingers', 'tips', 'thumb')) > 0.2
        cf = [f for f in body.base.faces[body.base.group_faces('body')] if not armish[f].any()]
        return bl.mesh('collider', body.V[full_idx], [[np.searchsorted(full_idx, v) for v in f] for f in cf])

    # --- garments -------------------------------------------------------
    if male:
        shirt = from_tights(
            'shirt',
            lambda Q: np.maximum.reduce([neckline(Q, 0.012, 0.0, -0.002), wrist(Q, 0.012), (pelvis_z - 0.05) - Q[:, 2]]),
            lambda P: np.where(np.abs(P[:, 0]) > 0.17, 0.0045, 0.003),
            LINEN,
            'shirt',
            loose=lambda P: 0.004 + 0.006 * arm_band(P) + sleeve_bell(P, 0.008, 0.3),
            rounds=8,
            after=lambda P, F: folds(P, F, 0.0025, 0.0),
        )
        pieces.append(shirt)

        def tunic_off(P):
            arm = np.abs(P[:, 0]) > 0.17
            below = np.clip((belt_z + 0.08 - P[:, 2]) / 0.13, 0, 1)
            return np.where(arm, 0.009, 0.011 + 0.016 * below)

        tunic = from_tights(
            'tunic',
            lambda Q: np.maximum.reduce([neckline(Q, 0.02, 0.004, 0.006), wrist(Q, 0.105), (belt_z - 0.012) - Q[:, 2]]),
            tunic_off,
            CLOTH1,
            'tunic',
            loose=lambda P: tunic_off(P) + 0.004 + sleeve_bell(P, 0.012) + blouse(P, 0.012),
            after=lambda P, F: folds(P, F),
            bands=[
                (lambda P: -(wrist_proj(P) + 0.105 + 0.03) + 2 * (1 - arm_band(P)), CLOTH2),
                (lambda P: -(neckline(P, 0.02, 0.004, 0.006) + 0.014), CLOTH2),
            ],
        )
        pieces.append(tunic)
        hem = knee_z - 0.035
        skirt = drape_skirt('tunic_skirt', hem, 0.45, CLOTH1, 'skirt', band=0.045, folds=11)
        pieces.append(skirt)

        def wams_off(P):
            arm = np.abs(P[:, 0]) > 0.17
            below = np.clip((belt_z + 0.04 - P[:, 2]) / 0.16, 0, 1)
            return np.where(arm, 0.008, 0.008 + 0.012 * below)

        wams = from_tights(
            'wams',
            lambda Q: np.maximum.reduce([neckline(Q, 0.008, 0.0, 0.004), upper_arm(Q, 0.1), (pelvis_z - 0.1) - Q[:, 2]]),
            wams_off,
            CLOTH1,
            'wams',
            loose=lambda P: wams_off(P) + 0.003 + blouse(P, 0.006),
            rounds=8,
            after=lambda P, F: folds(P, F, 0.0, 0.003, 11),
            bands=[
                (lambda P: P[:, 2] - (pelvis_z - 0.1 + 0.035) + 2 * (np.abs(P[:, 0]) > 0.2), CLOTH2),
                (lambda P: -(neckline(P, 0.008, 0.0, 0.004) + 0.018), CLOTH2),
            ],
        )
        pieces.append(wams)
        # leather apron of smiths and tanners: bib and a panel over the skirt
        centre = skirt.extra['centre']
        rel = skirt.P - centre
        ang = np.degrees(np.arctan2(np.abs(rel[:, 0]), -rel[:, 1]))
        F = [f for f in skirt.F if (ang[f] < 50).all() and (skirt.P[f, 2] > hem + 0.02).all()]
        vs = np.unique(np.array(F).ravel())
        rm = {v: i for i, v in enumerate(vs)}
        AP, AF = skirt.P[vs].copy(), [[rm[v] for v in f] for f in F]
        AP = G.smooth_rim(AP, AF, rounds=12, amount=0.6)
        AP = G.inflate(AP, AF, np.full(len(AP), 0.012))
        pieces.append(Piece('smock', AP, AF, LEATHER, skirt_weights(AP, belt_z + 0.015, hem, centre), part='smock'))
        bib = from_tights(
            'bib',
            lambda Q: np.maximum.reduce([Q[:, 1] - (nc[1] - 0.02), np.abs(Q[:, 0]) - 0.11, Q[:, 2] - (neck_z - 0.13), (belt_z - 0.01) - Q[:, 2]]),
            lambda P: np.full(len(P), 0.024),
            LEATHER,
            'smock',
        )
        pieces.append(bib)
        # the long gown of the Vogt and the masters, over the tunic
        pieces.append(drape_skirt('gown', ankle_z + 0.03, 0.6, CLOTH1, 'gown', band=0.07, out=0.014, top_z=belt_z, folds=14))

        # gambeson of the soldiers: padded, to the wrist and mid-thigh
        def gamb_off(P):
            arm = np.abs(P[:, 0]) > 0.17
            return np.where(arm, 0.014, 0.019)

        pieces.append(
            from_tights(
                'gambeson',
                lambda Q: np.maximum.reduce([neckline(Q, 0.004, 0.0, 0.0), wrist(Q, 0.03), (belt_z - 0.03) - Q[:, 2]]),
                gamb_off,
                CLOTH1,
                'gambeson',
                loose=lambda P: gamb_off(P) + 0.003,
                rounds=8,
                bands=[(lambda P: -(neckline(P, 0.004, 0.0, 0.0) + 0.022), CLOTH2)],
            )
        )
        # a small standing collar
        pieces.append(
            from_tights(
                'gambeson_collar',
                lambda Q: np.maximum(-neckline(Q, 0.004, 0.0, 0.004), Q[:, 2] - (neck_z + 0.024)),
                lambda P: np.full(len(P), 0.011),
                CLOTH2,
                'gambeson',
                rounds=4,
            )
        )
        pieces.append(drape_skirt('gambeson_skirt', knee_z + 0.1, 0.32, CLOTH1, 'gambeson', band=0.03, out=0.01, folds=9))
    else:
        shirt = from_tights(
            'chemise',
            lambda Q: np.maximum.reduce([neckline(Q, 0.022, 0.0, 0.012), wrist(Q, 0.012), (belt_z + 0.03) - Q[:, 2]]),
            lambda P: np.where(np.abs(P[:, 0]) > 0.16, 0.004, 0.0028),
            LINEN,
            'shirt',
            loose=lambda P: 0.0035 + 0.005 * arm_band(P) + sleeve_bell(P, 0.008, 0.3),
            rounds=8,
            after=lambda P, F: folds(P, F, 0.002, 0.0),
        )
        pieces.append(shirt)
        tunic = from_tights(
            'kirtle',
            lambda Q: np.maximum.reduce([neckline(Q, 0.05, 0.02, 0.012), wrist(Q, 0.13), (belt_z - 0.012) - Q[:, 2]]),
            lambda P: np.where(np.abs(P[:, 0]) > 0.16, 0.007, 0.0065),
            CLOTH1,
            'tunic',
            loose=lambda P: np.where(np.abs(P[:, 0]) > 0.16, 0.009, 0.0085) + sleeve_bell(P, 0.012) + blouse(P, 0.006),
            after=lambda P, F: folds(P, F, 0.0025, 0.0025, 15),
            bands=[
                (lambda P: -(wrist_proj(P) + 0.13 + 0.035) + 2 * (1 - arm_band(P)), CLOTH2),
                (lambda P: -(neckline(P, 0.05, 0.02, 0.012) + 0.012), CLOTH2),
            ],
        )
        pieces.append(tunic)
        hem = ankle_z + 0.01
        skirt = drape_skirt('kirtle_skirt', hem, 0.65, CLOTH1, 'tunic', band=0.065, folds=13)
        pieces.append(skirt)
        centre = skirt.extra['centre']
        rel = skirt.P - centre
        ang = np.degrees(np.arctan2(np.abs(rel[:, 0]), -rel[:, 1]))
        F = [f for f in skirt.F if (ang[f] < 62).all() and (skirt.P[f, 2] > hem + 0.12).all()]
        vs = np.unique(np.array(F).ravel())
        rm = {v: i for i, v in enumerate(vs)}
        AP, AF = skirt.P[vs].copy(), [[rm[v] for v in f] for f in F]
        AP = G.smooth_rim(AP, AF, rounds=12, amount=0.6)
        AP = G.inflate(AP, AF, np.full(len(AP), 0.008))
        pieces.append(Piece('apron', AP, AF, CLOTH3, skirt_weights(AP, belt_z + 0.015, hem, centre), part='apron'))

    # Belt over the waist of tunic and doublet alike.
    allP = np.vstack([pc.P for pc in pieces if pc.part in (PART['tunic'], PART['wams']) and 'skirt' not in pc.name])
    allP = allP[np.abs(allP[:, 0]) < 0.2]
    V, F = G.ring(allP, belt_z, centre, 0.03 if male else 0.022, out=0.004, slope=-0.01)
    pieces.append(Piece('belt', V, F, LEATHER, part='belt'))
    if male:
        V, F = G.rounded_box((0.115, -0.075, belt_z - 0.07), (0.036, 0.017, 0.05))
        pieces.append(Piece('pouch', V, F, LEATHER, part='pouch'))

    # Shoes: the sock of the tights helper, without toes, padded.
    P, F, keep, _ = G.subset(TP, TF, lambda Q: (Q[:, 2] < ankle_z + 0.035).all())
    sadj = G.neighbours(F, len(P))
    edge = G.boundary(F, len(P))
    P = G.laplacian(P, sadj, 3, lock=edge, amount=0.4)
    P = G.inflate(P, F, np.full(len(P), 0.0045))
    pieces.append(Piece('shoes', P, F, LEATHER, body.weights_of(tsrc[keep]), part='shoes'))

    # --- head ------------------------------------------------------------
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
    crown_z = HP[headish, 2].max()
    band = headish & (np.abs(HP[:, 2] - (z_eye + 0.03)) < 0.01)
    head_rx = np.abs(HP[band, 0] - hc[0]).max()
    head_ry = (HP[band, 1].max() - HP[band, 1].min()) / 2
    head_cy = (HP[band, 1].max() + HP[band, 1].min()) / 2
    armw = np.array([bones_w(ws, ('upperarm_l', 'upperarm_r', 'forearm_l', 'forearm_r')) for ws in body.weights_of(hsrc)])

    def curve(points, x):
        xs, ys = zip(*points)
        return np.interp(x, xs, ys)

    adj_h = G.neighbours(HF, len(HP))

    # the skull without ears and dents: head-dresses stand off this
    # skull, ears and nape; not the face, nose and brows would dent the rims
    face_front = (phi < 55) & (dz < 0.035)
    hull_src = HP[headish & (HP[:, 2] > z_mouth - 0.04) & ~face_front] - hc
    hull_r = np.linalg.norm(hull_src, axis=1)
    hull_dirs = hull_src / hull_r[:, None]
    ear_band = HP[headish & (np.abs(HP[:, 2] - z_eye + 0.015) < 0.02)]
    ear_pts = [ear_band[np.argmax(ear_band[:, 0])], ear_band[np.argmin(ear_band[:, 0])]]
    near_ear = np.min([np.linalg.norm(HP - e, axis=1) for e in ear_pts], axis=0)

    def rim_distance(P, F, rounds=30):
        edge = G.boundary(F, len(P))
        adj = G.neighbours(F, len(P))
        dist = np.where(edge, 0.0, 1.0)
        for _ in range(rounds):
            for i in range(len(P)):
                if len(adj[i]):
                    d = (dist[adj[i]] + np.linalg.norm(P[adj[i]] - P[i], axis=1)).min()
                    if d < dist[i]:
                        dist[i] = d
        return dist

    def hem_roll(pc, amount=0.005, width=0.008):
        """A turned hem: the cloth thickens towards every open edge."""
        d = rim_distance(pc.P, pc.F, 12)
        pc.P = G.inflate(pc.P, pc.F, amount * np.exp(-((d / width) ** 2)))
        pc.extra['rim'] = d
        return pc

    def shell(pname, mask, offset_fn, slot, part, smooth=0, rim_rounds=14, hull=False):
        """Faces of the body whose vertices all pass mask, lifted off. The
        offset gets the distance to the rim, so a shell can run out into
        the skin instead of ending in a step."""
        fmask = np.array([mask[f].all() for f in HF])
        F0 = HF[fmask]
        vs = np.unique(F0.ravel())
        remap = -np.ones(len(HP), dtype=np.int64)
        remap[vs] = np.arange(len(vs))
        F = remap[F0]
        P = G.smooth_rim(HP[vs].copy(), F, rounds=rim_rounds, amount=0.6)
        edge = G.boundary(F, len(P))
        adj = G.neighbours(F, len(P))
        dist = np.where(edge, 0.0, 1.0)
        for _ in range(40):
            for i in range(len(P)):
                if len(adj[i]):
                    d = (dist[adj[i]] + np.linalg.norm(P[adj[i]] - P[i], axis=1)).min()
                    if d < dist[i]:
                        dist[i] = d
        off = np.array([offset_fn(i_src, d) for i_src, d in zip(vs, dist)])
        P0 = P
        P = G.inflate(P, F, off)
        if hull:
            # over the head: off the hull, so ears and dents vanish under it;
            # directions from the smoothed rim, not the stepped one
            rh, u = G.radial_hull(P0, hull_dirs, hull_r, hc)
            for _ in range(6):
                rh = 0.5 * rh + 0.5 * np.array([rh[a].mean() if len(a) else rh[i] for i, a in enumerate(adj)])
            target = hc + u * (rh + off)[:, None]
            w = np.clip((HP[vs, 2] - (z_mouth - 0.05)) / 0.05, 0, 1)[:, None]
            P = P * (1 - w) + target * w
            P = G.smooth_rim(P, F, rounds=8, amount=0.5)
        if smooth:
            P = G.laplacian(P, adj, smooth, lock=edge, amount=0.5)
        pc = Piece(pname, P, F, slot, body.weights_of(hsrc[vs]), part=part)
        pc.extra['rim'] = dist
        pc.extra['src'] = vs
        return pc

    def trim(pc, f):
        """Cut a shell along the zero line of f(P), keeping f < 0."""
        P, F, _, org, _ = G.cut(pc.P, G.triangles(pc.F), f(pc.P))
        pc.weights = [normalise(w) for w in G.carry(org, pc.weights)]
        pc.P, pc.F = P, [list(t) for t in F]
        for k in ('rim', 'src'):
            pc.extra.pop(k, None)
        return pc

    def face_oval(a, b, c):
        def f(P):
            r = P - hc
            ph = np.degrees(np.arctan2(np.abs(r[:, 0]), -r[:, 1]))
            return 1 - ((ph / a) ** 2 + ((P[:, 2] - z_eye + c) / b) ** 2)
        return f

    def locks(q, amp, seed=0):
        """Coarse locks running away from the crown."""
        d = q - np.array([0, head_cy + 0.02, crown_z])
        az = math.atan2(d[0], -d[1])
        el = math.atan2(-d[2], math.hypot(d[0], d[1]))
        v = math.sin(az * 9 + 1.3 * math.sin(el * 3 + seed)) * 0.6 + math.sin(az * 17 + el * 2 + seed) * 0.4
        return amp * (0.5 + 0.5 * v)

    hairline = curve([(0, 0.066), (30, 0.058), (55, 0.042), (78, 0.012), (88, 0.0), (98, 0.022), (118, -0.035), (150, -0.075), (180, -0.088)], phi)
    # an uneven hairline, the ears left free
    hairline = hairline + 0.004 * np.sin(phi * 0.31 + 0.5) + 0.0025 * np.sin(phi * 0.83 + 2.0)
    ears_free = ~((near_ear < 0.03) & (np.abs(phi - 92) < 26))

    def strands(q, d, amp):
        """Strand groups running from the crown, single tufts at the edge."""
        v = q - np.array([0, head_cy + 0.02, crown_z])
        az = math.atan2(v[0], -v[1])
        el = math.atan2(-v[2], math.hypot(v[0], v[1]))
        groove = math.sin(az * 26 + 3 * math.sin(el * 4 + az * 2))
        tuft = max(0.0, math.sin(az * 11 + 2.1)) ** 3 * math.exp(-(((d - 0.012) / 0.01) ** 2))
        return amp * (0.35 * groove + 1.2 * tuft)

    if male:
        def hair_off(i, d):
            q = HP[i]
            crown = np.clip((q[2] - z_eye - 0.05) / 0.06, 0, 1)
            ramp = np.clip(d / 0.02, 0, 1)
            ramp = ramp * ramp * (3 - 2 * ramp)
            return (0.003 + 0.008 * crown + locks(q, 0.006) + strands(q, d, 0.004)) * ramp + 0.0008
        pieces.append(shell('hair', headish & (dz > hairline) & ears_free, hair_off, HAIR, 'hair'))

        mask = headish & (phi < 96) & (dz < curve(BEARD_LINE, phi)) & (HP[:, 2] > z_mouth - 0.1)
        # the lips stay free, the beard runs round them
        lips = (((rel[:, 0] / 0.033) ** 2 + ((HP[:, 2] - z_mouth) / 0.013) ** 2) < 1) & (phi < 45)
        mask &= ~lips & ~((HP[:, 2] > z_mouth + 0.024) & (phi < 22))

        def beard_off(i, d):
            q = HP[i]
            chin = np.clip((z_mouth - 0.01 - q[2]) / 0.05, 0, 1)
            ramp = np.clip(d / 0.022, 0, 1)
            ramp = ramp * ramp * (3 - 2 * ramp)
            hang = 0.0015 * math.sin(q[0] * 260 + 2 * math.sin(q[2] * 120))
            return (0.004 + 0.009 * chin + locks(q, 0.002, 2) + hang) * ramp + 0.0006
        pieces.append(shell('beard', mask, beard_off, HAIR, 'beard'))
    else:
        def hair_off(i, d):
            q = HP[i]
            crown = np.clip((q[2] - z_eye - 0.05) / 0.06, 0, 1)
            ramp = np.clip(d / 0.016, 0, 1)
            ramp = ramp * ramp * (3 - 2 * ramp)
            return (0.003 + 0.006 * crown + locks(q, 0.002, 1) + strands(q, d, 0.0025)) * ramp + 0.0008
        pieces.append(shell('hair', headish & (dz > hairline + 0.004) & ears_free, hair_off, HAIR, 'hair'))
        # the braid hangs from the nape down the back
        back_pts = HP[(np.abs(HP[:, 0]) < 0.03)]
        top = np.array([0, HP[headish & (np.abs(HP[:, 2] - (z_eye - 0.035)) < 0.01), 1].max() + 0.008, z_eye - 0.035])
        path = [top]
        for k in range(1, 15):
            z = top[2] - k * 0.022
            near = back_pts[np.abs(back_pts[:, 2] - z) < 0.012]
            y = near[:, 1].max() + 0.014 if len(near) else path[-1][1]
            path.append(np.array([0.004 * math.sin(k * 1.7), y, z]))
        V, F = G.tube(np.array(path), lambda t: (0.016 - 0.007 * t) * (0.85 + 0.15 * abs(math.sin(t * 40))), n=10)
        pieces.append(Piece('braid', V, F, HAIR, nearest_weights(body, hsrc, V), part='braid'))

    # Bundhaube / Haube: a linen coif tied under the chin.
    top = curve([(0, 0.05), (40, 0.047), (70, 0.012), (85, -0.05), (100, -0.06), (130, -0.075), (180, -0.08)], phi)
    ear = HP[headish & (np.abs(HP[:, 2] - z_eye + 0.015) < 0.02)]
    ears = [ear[np.argmax(ear[:, 0])], ear[np.argmin(ear[:, 0])]]

    def coif_off(i, d):
        q = HP[i]
        back = np.clip((phi[i] - 60) / 100, 0, 1)
        low = np.clip((z_eye - q[2]) / 0.14, 0, 1)
        crown = np.clip((q[2] - z_eye - 0.03) / 0.08, 0, 1) * np.clip((q[1] - hc[1]) / 0.08, 0, 1)
        over_ear = max(np.exp(-(np.linalg.norm(q - e) / 0.03) ** 2) for e in ears)
        return 0.011 + 0.007 * back * low + 0.010 * crown + 0.004 * over_ear + 0.003 * min(1, d / 0.01)

    pieces.append(hem_roll(shell('coif', headish & (dz > top), coif_off, LINEN, 'coif', smooth=12, hull=True)))
    # two ties hanging below the ears, not across the chin
    for e in ear_pts:
        sx = np.sign(e[0])
        start = e + np.array([-sx * 0.004, -0.012, -0.045])
        path = [start + np.array([sx * 0.006 * math.sin(k * 0.7), -0.004 * k, -0.013 * k]) for k in range(6)]
        V, F = G.tube(np.array(path), lambda t: 0.004 - 0.0015 * t, n=6)
        V[:, 1] = np.array(path)[:, 1].mean() + (V[:, 1] - np.array(path)[:, 1].mean()) * 0.5
        pieces.append(Piece('coif_tie', V, F, LINEN, [[('head', 1.0)]] * len(V), part='coif'))
    # no chin strap: from a few metres it reads as a white beard

    # Hood and veil: head, neck and shoulders, open for the face.
    face = ((phi / 50) ** 2 + ((dz + 0.03) / 0.06) ** 2) < 1
    face_wide = ((phi / 76) ** 2 + ((dz + 0.03) / 0.095) ** 2) < 1
    upper = (HP[:, 2] > shoulder_z - 0.17) & (armw < 0.98)

    def cape(drop, rise):
        return lambda P: (shoulder_z - drop + rise * np.maximum(0, np.abs(P[:, 0]) - 0.12)) - P[:, 2]

    def drape_off(head_off, neck_off):
        def f(i, d):
            q = HP[i]
            h = np.clip((q[2] - (z_mouth - 0.06)) / 0.05, 0, 1)
            return (head_off * h + neck_off * (1 - h)) * (0.6 + 0.4 * min(1, d / 0.02)) + 0.002
        return f

    def cape_folds(pc, below, amp, waves, flare=0.0, depth=0.06):
        """Hanging folds: radial waves that grow downwards from `below`."""
        P = pc.P
        r = P[:, :2] - nc[:2]
        rn = np.linalg.norm(r, axis=1)[:, None] + 1e-6
        ang = np.arctan2(r[:, 0], -r[:, 1])
        w = np.clip((below - P[:, 2]) / depth, 0, 1)
        wave = np.sin(waves * ang + 0.7 * np.sin(3 * ang))
        push = (amp * wave + flare) * w
        pc.P = P + np.concatenate([r / rn * push[:, None], np.zeros((len(P), 1))], 1)
        return pc

    if male:
        hood = shell('hood', upper & ~face, drape_off(0.018, 0.03), CLOTH2, 'hood', smooth=16, hull=True)
        def round_cape(P):
            r = np.hypot(P[:, 0], (P[:, 1] - nc[1]) * 1.15)
            return np.maximum((shoulder_z - 0.11) - P[:, 2], r - 0.19)

        hood = trim(hood, lambda P: np.maximum(round_cape(P), face_oval(74, 0.095, 0.03)(P)))
        # the point at the back of the head
        Pq = hood.P
        peak = np.exp(-(((Pq[:, 2] - (crown_z - 0.02)) / 0.05) ** 2 + ((Pq[:, 1] - (hc[1] + 0.09)) / 0.06) ** 2))
        hood.P = Pq + np.array([0, 0.018, 0.006]) * peak[:, None]
        hood = cape_folds(hood, shoulder_z + 0.02, 0.006, 9, flare=0.006, depth=0.08)
        pieces.append(hem_roll(hood, 0.006, 0.01))
        # the liripipe hanging from the point down the back
        top = np.array([0, hc[1] + 0.085, crown_z - 0.035])
        path = [top + np.array([0.004 * math.sin(k * 0.9), 0.022 * min(k, 2) + 0.004 * k, -0.045 * k + 0.012 * min(k, 2)]) for k in range(7)]
        V, F = G.tube(np.array(path), lambda t: 0.017 - 0.011 * t, n=8)
        pieces.append(Piece('liripipe', V, F, CLOTH2, nearest_weights(body, hsrc, V), part='hood'))
        # hats sit on the brow: felt with a brim, wide straw, soft cap
        base_z = z_eye + 0.048
        R = head_rx + 0.006
        sq = (1.0, head_ry / head_rx)
        ctr = (0, head_cy + 0.004, base_z)
        V, F = G.lathe([(R - 0.004, -0.004), (R + 0.05, -0.003), (R + 0.053, 0.003), (R + 0.012, 0.008), (R + 0.014, 0.055), (R * 0.8, 0.086), (0, 0.092)], ctr, squash=sq, tilt=(-0.1, 0))
        pieces.append(Piece('felt', V, F, HAT, [[('head', 1.0)]] * len(V), part='felt'))
        V, F = G.lathe([(R - 0.004, -0.004), (R + 0.09, -0.016), (R + 0.093, -0.01), (R + 0.016, 0.008), (R + 0.01, 0.055), (R * 0.72, 0.092), (0, 0.1)], ctr, squash=sq, tilt=(-0.08, 0))
        pieces.append(Piece('straw', V, F, LINEN, [[('head', 1.0)]] * len(V), part='straw'))
        V, F = G.lathe([(R - 0.003, -0.002), (R + 0.006, 0.004), (R + 0.03, 0.03), (R + 0.026, 0.045), (R * 0.6, 0.056), (0, 0.059)], (0, head_cy + 0.01, base_z + 0.004), squash=sq, tilt=(-0.16, 0.18))
        pieces.append(Piece('cap', V, F, HAT, [[('head', 1.0)]] * len(V), part='cap'))
        # kettle hat of the soldiers: iron, a wide sloping brim
        V, F = G.lathe([(R - 0.003, -0.006), (R + 0.05, -0.03), (R + 0.054, -0.024), (R + 0.012, 0.004), (R + 0.01, 0.058), (R * 0.62, 0.094), (0, 0.101)], ctr, squash=sq, tilt=(-0.05, 0))
        pieces.append(Piece('helm', V, F, HAT, [[('head', 1.0)]] * len(V), part='helm'))
    else:
        veil_mask = upper & ~face_wide & ((phi > 70) | (HP[:, 2] > z_mouth))
        veil = shell('veil', upper & ~face, drape_off(0.02, 0.026), LINEN, 'veil', smooth=16, hull=True)

        def veil_front(P):
            r = P - hc
            ph = np.degrees(np.arctan2(np.abs(r[:, 0]), -r[:, 1]))
            # open below the jaw at the front, a straight line over the brow
            return np.minimum(z_mouth + 0.005 - 0.0022 * (ph - 70), z_eye + 0.038) - P[:, 2]

        veil = trim(veil, lambda P: np.maximum.reduce([cape(0.06, 0.6)(P), face_oval(84, 0.105, 0.035)(P), veil_front(P)]))
        # falls from the jaw on to the shoulders in a few soft folds
        veil = cape_folds(veil, z_mouth - 0.02, 0.005, 7, flare=0.012, depth=0.1)
        pieces.append(hem_roll(veil, 0.004, 0.008))
        kline = [(0, 0.058), (40, 0.05), (65, 0.03), (80, 0.035), (100, 0.03), (120, -0.03), (150, -0.07), (180, -0.085)]
        kmask = headish & (dz > curve(kline, phi) - 0.02)
        kerchief = shell('kerchief', kmask, lambda i, d: 0.011 + 0.004 * min(1, d / 0.015), CLOTH2, 'kerchief', smooth=8, hull=True)

        def kerchief_edge(P):
            r = P - hc
            ph = np.degrees(np.arctan2(np.abs(r[:, 0]), -r[:, 1]))
            return curve(kline, ph) - (P[:, 2] - z_eye)

        pieces.append(hem_roll(trim(kerchief, kerchief_edge), 0.004, 0.007))
        knot_at = np.array([0, HP[headish & (np.abs(HP[:, 2] - (z_eye - 0.05)) < 0.01), 1].max() + 0.016, z_eye - 0.05])
        V, F = G.rounded_box(tuple(knot_at), (0.022, 0.012, 0.016))
        pieces.append(Piece('kerchief_knot', V, F, CLOTH2, [[('head', 1.0)]] * len(V), part='kerchief'))
        # two tails out of the knot, flat cloth hanging into the neck
        for sx, length in ((1, 6), (-1, 5)):
            path = [knot_at + np.array([sx * (0.006 + 0.005 * k), 0.004 + 0.002 * k, -0.006 - 0.014 * k]) for k in range(length)]
            V, F = G.tube(np.array(path), lambda t: 0.011 - 0.004 * t, n=8)
            c = np.array(path).mean(0)
            V[:, 1] = c[1] + (V[:, 1] - c[1]) * 0.3
            pieces.append(Piece('kerchief_tail', V, F, CLOTH2, nearest_weights(body, hsrc, V), part='kerchief'))

    for s, c in zip('lr', eye_c):
        r = np.linalg.norm(eyes['lr'.index(s)] - c, axis=1).mean() * 0.98
        V, F = [], []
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
        pieces.append(Piece('eye_' + s, V, F, EYE, [[('head', 1.0)]] * len(V)))

    # --- what stays of the body and the shirt ---------------------------
    BP, BF, _, bsrc, _ = body.part('body')
    adj = G.neighbours(BF, len(BP))
    bodyob = bl.mesh('bodyob', BP, BF)

    def objs_of(names):
        return [bl.mesh(pc.name, pc.P, pc.F) for pc in pieces if pc.name in names]

    cover = objs_of(['shirt', 'chemise', 'shoes'])
    hide = G.covered(bodyob, cover, reach=0.08)
    hide |= BP[:, 2] < ankle_z + 0.02
    bw = body.weights_of(bsrc)
    legish = np.array([bones_w(ws, ('thigh_l', 'thigh_r', 'calf_l', 'calf_r', 'pelvis')) > 0.6 for ws in bw])
    if not male:
        hide |= legish & (BP[:, 2] < pelvis_z)
    vis = ~hide
    for _ in range(2):
        vis = vis | np.array([vis[a].any() if len(a) else False for a in adj])
    keepf = np.array([not all(~vis[v] for v in f) for f in BF])
    fi = body.base.group_faces('body')[keepf]
    # thighs only show under the short doublet: a part of their own
    thigh = np.zeros(len(fi), bool)
    if male:
        thigh = np.array([all(knee_z + 0.01 < body.V[v, 2] < pelvis_z + 0.02 for v in body.base.faces[f]) for f in fi])
    for fsel, pname in ((fi[~thigh], 'body'), (fi[thigh], 'thighs')):
        if not len(fsel):
            continue
        P, F, uv, src, _ = body.part('body', fsel)
        pc = Piece(pname, P, F, SKIN, body.weights_of(src), uv=uv, keep_uv=True, part=pname)
        pc.extra['face_slot'] = np.array([HOSE if all(P[v, 2] < pelvis_z - 0.02 for v in f) else SKIN for f in F])
        pc.extra['src'] = src
        pieces.insert(0, pc)
    # the shirt's body under every outer garment goes
    sh = pieces[[pc.name for pc in pieces].index('shirt' if male else 'chemise')]
    sob = bl.mesh('shirt_t', sh.P, sh.F)
    outer = [['tunic', 'tunic_skirt'], ['wams'], ['gambeson', 'gambeson_skirt']] if male else [['kirtle', 'kirtle_skirt']]
    gone = np.ones(len(sh.P), bool)
    for names in outer:
        objs = objs_of(names)
        gone &= G.covered(sob, objs, reach=0.05)
        for o in objs:
            bpy.data.objects.remove(o)
    sadj = G.neighbours(sh.F, len(sh.P))
    vis = ~gone
    for _ in range(2):
        vis = vis | np.array([vis[a].any() if len(a) else False for a in sadj])
    keep_sf = [k for k, f in enumerate(sh.F) if vis[list(f)].any()]
    used = np.unique(np.array([sh.F[k] for k in keep_sf]).ravel())
    rm = -np.ones(len(sh.P), dtype=np.int64)
    rm[used] = np.arange(len(used))
    sh.F = [list(rm[sh.F[k]]) for k in keep_sf]
    sh.P = sh.P[used]
    sh.weights = [sh.weights[i] for i in used]
    sh.extra['face_slot'] = sh.extra['face_slot'][keep_sf]
    for o in cover + [bodyob, sob]:
        bpy.data.objects.remove(o)

    # --- face shapes and the blink as vertex offsets ---------------------
    kd = kdtree.KDTree(len(full_idx))
    for i, v in enumerate(full_idx):
        kd.insert(body.V[v], i)
    kd.balance()
    for pc in pieces:
        m = {}
        if pc.name in ('body', 'thighs'):
            for k in SHAPE_KEYS + ('blink',):
                m[k] = body.morphs[k][pc.extra['src']]
        else:
            stack = np.stack([body.morphs[k][full_idx] for k in SHAPE_KEYS])
            out = np.zeros((len(SHAPE_KEYS), len(pc.P), 3))
            for j, p in enumerate(pc.P):
                acc, tot = np.zeros((len(SHAPE_KEYS), 3)), 0
                for co, i, d in kd.find_n(p, 4):
                    w = 1 / (d + 0.003)
                    tot += w
                    acc += w * stack[:, i]
                fade = np.clip(1 - (kd.find(p)[2] - 0.03) / 0.04, 0, 1)
                out[:, j] = acc / tot * fade
            for n, k in enumerate(SHAPE_KEYS):
                m[k] = out[n]
            m['blink'] = np.zeros((len(pc.P), 3))
        pc.extra['morph'] = m

    # Landmarks for painting.
    def surface(p):
        return HP[np.argmin(np.linalg.norm(HP - p, axis=1))]

    def front_most(zc, xc=0.0, tol=0.006):
        sel = headish & (np.abs(HP[:, 2] - zc) < tol) & (np.abs(HP[:, 0] - xc) < tol)
        return HP[sel][np.argmin(HP[sel, 1])]

    L = {}
    L['eye_l'], L['eye_r'] = eye_c
    L['eye_radius'] = float(np.linalg.norm(eyes[0] - eye_c[0], axis=1).mean())
    L['nose'] = front_most(z_eye - 0.04)
    L['mouth'] = front_most(z_mouth)
    L['chin'] = front_most(z_mouth - 0.04)
    for s_, c in zip('lr', eye_c):
        L['cheek_' + s_] = surface(c + np.array([np.sign(c[0]) * 0.014, -0.005, -0.036]))
        L['brow_' + s_] = surface(c + np.array([np.sign(c[0]) * 0.004, -0.01, 0.026]))
        side = headish & (np.abs(HP[:, 2] - (z_eye - 0.012)) < 0.01) & (np.sign(HP[:, 0]) == np.sign(c[0]))
        L['ear_' + s_] = HP[side][np.argmax(np.abs(HP[side, 0]))]
        L['knuckles_' + s_] = J['fingers_' + s_]
        L['palm_' + s_] = (J['hand_' + s_] + J['fingers_' + s_]) / 2
    L['z_eye'], L['z_mouth'], L['hc'] = z_eye, z_mouth, hc
    L['crown'] = np.array([0, head_cy + 0.02, crown_z])
    L['belt_z'], L['hem_z'], L['neck_z'], L['nc'] = belt_z, hem, neck_z, nc
    # nothing of the workshop may stay in the scene: it would cast light
    # and shadow into the bakes
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    return body, pieces, L


def finish_figure(name, cfg, body, pieces, L, out, size=1536):
    import finish as X

    import paint

    J = body.joints
    for pc in pieces:
        P = pc.P
        det = np.zeros(len(P))
        if pc.name in ('hair', 'beard', 'eye_l', 'eye_r'):
            det[:] = 1
        elif pc.name == 'body':
            for s_ in 'lr':
                det = np.maximum(det, (np.linalg.norm(P - J['hand_' + s_], axis=1) < 0.12).astype(float))
            det = np.maximum(det, (P[:, 2] > L['z_mouth'] - 0.08).astype(float))
        pc.extra['detail'] = det
        if pc.slot in (CLOTH1, CLOTH2, CLOTH3, LINEN):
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
        pc.weights = [normalise(list(ws)) + ([('detail', 1.0)] if det[i] > 0.5 else []) for i, ws in enumerate(w)]
    objs = X.make_objects(pieces, SLOT_NAMES)
    for o, pc in zip(objs, pieces):
        if pc.slot in (CLOTH1, CLOTH2, CLOTH3, LINEN, LEATHER) and pc.name not in ('belt', 'pouch', 'kerchief_knot', 'kerchief_tail', 'coif_tie', 'liripipe', 'shoes', 'felt', 'straw', 'cap', 'helm'):
            # cloth has a thickness at every edge: a turned hem
            m = o.modifiers.new('rim', 'SOLIDIFY')
            m.thickness = 0.0045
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
    part = np.array([d.value for d in me.attributes['part'].data])
    mats = np.array([p.material_index for p in me.polygons])
    fdet = np.array([det[list(p.vertices)].mean() for p in me.polygons])
    fpart = np.array([part[p.vertices[0]] for p in me.polygons])
    fz = np.array([np.mean([me.vertices[v].co.z for v in p.vertices]) for p in me.polygons])

    def factor(i):
        if mats[i] == EYE:
            return 2.4
        if mats[i] == SKIN and fz[i] > L['z_mouth'] - 0.07:
            return 3.4
        if fdet[i] > 0.5 and mats[i] == SKIN:
            return 1.6
        if mats[i] == HAIR:
            return 1.2
        if fpart[i] in (PART['felt'], PART['straw'], PART['cap'], PART['hood'], PART['veil'], PART['smock'], PART['gown'], PART['helm'], PART['gambeson']):
            return 0.6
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
    hairy = vmat == HAIR
    strands = (np.sin(np.arctan2(k[:, 0], -(k[:, 1] - L['hc'][1])) * 60 + paint.noise(k, 80, 7) * 6) * 0.0007) * hairy
    HPo = HPo + HN * (wr * clothy + strands)[:, None]
    bl.set_coords(hi, HPo)
    tris_all = sum(len(p.vertices) - 2 for p in src.data.polygons)
    # hems and colour borders keep their vertices in the near level, or the
    # bands of the garments come out jagged
    seam = np.zeros(len(src.data.vertices))
    owner = {}
    for p in src.data.polygons:
        for k in p.edge_keys:
            owner.setdefault(k, set()).add(p.material_index)
    count = {}
    for p in src.data.polygons:
        for k in p.edge_keys:
            count[k] = count.get(k, 0) + 1
    for k, mats_ in owner.items():
        if len(mats_) > 1 or count[k] == 1:
            seam[list(k)] = 1
    g = src.vertex_groups.new(name='keep')
    for i in np.nonzero(seam)[0]:
        g.add([int(i)], 1.0, 'REPLACE')
    near = X.decimated(src, min(1, cfg.get('near', 24000) / tris_all), 'near', protect=3.0, group='keep')
    mid0 = X.decimated(src, 1, 'mid0', drop_slots=(EYE,))
    tris_src = sum(len(p.vertices) - 2 for p in mid0.data.polygons)
    bpy.data.objects.remove(mid0)
    mid = X.decimated(src, cfg.get('mid', 2600) / tris_src, 'mid', drop_slots=(EYE,), protect=0)
    far = X.decimated(src, cfg.get('far', 600) / tris_src, 'far', drop_slots=(EYE,), protect=0)
    print('tris', [sum(len(p.vertices) - 2 for p in o.data.polygons) for o in (near, mid, far)])

    # Bake each outfit on its own, the others moved out of the way; arms
    # held out to the sides, they swing and must not darken the clothes.
    def parts_of(ob):
        return np.array([d.value for d in ob.data.attributes['part'].data]).round().astype(int)

    def arms_out(ob, P):
        gi = {g.index: g.name for g in ob.vertex_groups}
        for v in ob.data.vertices:
            for e in v.groups:
                n_ = gi[e.group]
                if n_[:-2] in ('forearm', 'hand', 'fingers', 'tips', 'thumb'):
                    P[v.index, 0] += (1 if n_.endswith('_l') else -1) * 0.35 * e.weight
        return P

    objs3 = (src, hi, near)
    rest = [bl.coords(o) for o in objs3]
    out_arms = [arms_out(o, r.copy()) for o, r in zip(objs3, rest)]
    pids = [parts_of(o) for o in objs3]
    nrm = np.zeros((size, size, 4), np.float32)
    ao = np.zeros((size, size, 4), np.float32)
    done = np.zeros(len(PARTS), bool)
    import raster

    A = X.loops_arrays(src)
    pimg, pmask, _ = raster.rasterise(A['UV'], A['tris'], A['attrs']['part'][:, None].astype(np.float32), size)
    pimg, _ = raster.dilate(pimg, pmask, 4)
    texel_part = np.round(pimg[..., 0]).astype(int)
    for names in cfg['passes']:
        want = np.array([PART[n] for n in names])
        new = [p for p in want if not done[p]]
        if not new:
            continue
        for o, P, pid in zip(objs3, out_arms, pids):
            Q = P.copy()
            Q[~np.isin(pid, want), 2] += 100
            bl.set_coords(o, Q)
        for o in (hi, near, mid, far):
            o.hide_render = False
        n_ = X.bake('NORMAL', near, size, samples=1, high=hi, cage=0.012)
        for o in (hi, near, mid, far):
            o.hide_render = True
        a_ = X.bake('AO', src, size, samples=32)
        sel = np.isin(texel_part, new)
        nrm[sel] = n_[sel]
        ao[sel] = a_[sel]
        done[new] = True
        print('pass', names, sel.mean().round(3))
    for o, r in zip(objs3, rest):
        bl.set_coords(o, r)
    for o in (near, mid, far):
        o.hide_render = False
    import pickle

    np.savez(os.path.join(out, name + '_bake.npz'), nrm=nrm, ao=ao)
    pickle.dump(dict(L=L, J=J, cfg=cfg), open(os.path.join(out, name + '_meta.pkl'), 'wb'))
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, name + '.blend'))
    paint_export(name, out, size)


def paint_export(name, out, size=1536):
    import pickle

    import finish as X
    import paint
    import raster

    if name + '.blend' not in bpy.data.filepath:
        bpy.ops.wm.open_mainfile(filepath=os.path.join(out, name + '.blend'))
    meta = pickle.load(open(os.path.join(out, name + '_meta.pkl'), 'rb'))
    L, J, cfg = meta['L'], meta['J'], meta['cfg']
    male = cfg['male']
    bk = np.load(os.path.join(out, name + '_bake.npz'))
    nrm, ao = bk['nrm'], bk['ao']
    src = bpy.data.objects[name]
    near, mid, far = (bpy.data.objects[k] for k in ('near', 'mid', 'far'))
    A = X.loops_arrays(src)
    at = A['attrs']
    attrs = np.concatenate(
        [A['P'], A['N'], A['slot'][:, None], at['rim'][:, None], at['hem'][:, None], at['part'][:, None]], 1
    ).astype(np.float32)
    img, mask, _ = raster.rasterise(A['UV'], A['tris'], attrs, size)
    img, mask2 = raster.dilate(img, mask, 3)
    P, N = img[..., 0:3].astype(np.float64), img[..., 3:6].astype(np.float64)
    slot = np.round(img[..., 6]).astype(int)
    rim, hem = img[..., 7], img[..., 8]
    part = np.round(img[..., 9]).astype(int)
    col = np.ones(P.shape) * 0.5
    # skin below the beard line is a little darker, also when shaved
    rel = P - L['hc']
    phi = np.degrees(np.arctan2(np.abs(rel[..., 0]), -rel[..., 1]))
    xs, ys = zip(*BEARD_LINE)
    under = np.interp(phi, xs, ys) - (P[..., 2] - L['z_eye'])
    L['jaw_mask'] = paint.smoothstep(-0.004, 0.014, under) * (phi < 100) * (P[..., 2] > L['z_mouth'] - 0.11)
    sel = slot == SKIN
    col[sel], stubble = paint.skin(
        P[sel], N[sel], {k: (v[sel] if isinstance(v, np.ndarray) and v.shape == P.shape[:2] else v) for k, v in L.items()}, male, split=True
    )
    sel = np.isin(slot, [CLOTH1, CLOTH2, CLOTH3])
    col[sel] = paint.cloth(P[sel], N[sel], hem[sel], rim[sel], 'wool')
    # worn: hems and the tops of the shoulders a little lighter and greyer
    sh_z = J['upperarm_l'][2]
    wear = 0.7 * np.exp(-((rim / 0.012) ** 2)) + 0.6 * np.clip((N[..., 2] - 0.5) / 0.4, 0, 1) * (P[..., 2] > sh_z - 0.07)
    wear *= 0.75 + 0.5 * paint.noise(P, 90, 13)
    sel = np.isin(slot, [CLOTH1, CLOTH2, CLOTH3]) & (part != PART['helm'])
    grey = col[sel].mean(-1, keepdims=True)
    col[sel] = paint.mix(col[sel], grey * 1.12 + 0.03, np.clip(wear[sel], 0, 1)[:, None] * 0.32)
    sel = np.isin(slot, [CLOTH1]) & np.isin(part, [PART['wams'], PART['tunic']]) & (P[..., 2] > L['belt_z'] + 0.02)
    col[sel] = paint.lacing(P[sel], col[sel], L['nc'], L['belt_z'], 'wams' if male else 'kirtle', part[sel] == PART['wams'])
    sel = (slot == LINEN) & (part != PART['straw'])
    col[sel] = paint.linen(P[sel], N[sel], rim[sel])
    sel = part == PART['straw']
    col[sel] = paint.straw(P[sel], L['hc'])
    sel = (slot == HAT) & (part != PART['helm'])
    col[sel] = paint.felt(P[sel], rim[sel])
    sel = part == PART['helm']
    col[sel] = paint.iron(P[sel], N[sel])
    sel = (part == PART['gambeson']) & (slot == CLOTH1)
    col[sel] = paint.quilting(P[sel], col[sel])
    sel = slot == LEATHER
    col[sel] = paint.leather(P[sel], N[sel])
    sel = slot == HOSE
    col[sel] = paint.hose(P[sel], N[sel])
    # hair coverage goes into alpha: the game blends hair dye into skin tone
    cover = np.ones(P.shape[:2])
    # on skin the alpha holds the shaved jaw: the game darkens it for grown men
    cover[slot == SKIN] = 1 - np.clip(stubble, 0, 1)
    skin_under = np.array([0.80, 0.58, 0.45]) * np.array([0.8, 0.74, 0.7])
    for pn, ctr, kw in (('hair', L['crown'], dict(seed=2)), ('beard', L['nose'] + np.array([0, -0.03, 0.03]), dict(seed=5, coarse=0.8, beard=True))):
        sel = (slot == HAIR) & (part == PART[pn])
        c_, a_ = paint.hair(P[sel], rim[sel], ctr, **kw)
        under = skin_under if pn == 'hair' else np.array([0.80, 0.58, 0.45]) * 0.93
        col[sel] = paint.mix(np.broadcast_to(under, c_.shape), c_, a_)
        cover[sel] = a_
    sel = (slot == HAIR) & (part == PART['braid'])
    col[sel] = paint.braid(P[sel])
    for s_ in 'lr':
        sel = (slot == EYE) & (np.sign(P[..., 0]) == np.sign(L['eye_' + s_][0]))
        col[sel] = paint.eye(P[sel], L['eye_' + s_], L['eye_radius'])
    occ = np.clip(ao[..., 0], 0, 1)
    occ = np.where(slot == EYE, 0.9 + 0.1 * occ, occ)
    occ = np.where(slot == SKIN, occ**0.55, np.where(slot == HAIR, occ**0.45, occ**0.8))
    # painted light: a little darker towards the feet, AO warm, never grey
    shade = 0.86 + 0.14 * np.clip(P[..., 2] / 1.6, 0, 1)
    occ_t = occ[..., None] * np.array([1, 0.98, 0.95]) + (1 - occ[..., None]) * np.array([0.42, 0.3, 0.24])
    col = col * occ_t * shade[..., None]
    col = np.clip(col, 0, 1)
    rgba = np.concatenate([col, cover[..., None]], -1)
    rgba[~mask2] = [0.5, 0.5, 0.5, 1]
    rgba_img = (rgba[::-1] * 255).round().astype(np.uint8)
    nrm = nrm.copy()
    flat = (slot == EYE) | (nrm[..., 2] < 0.6) | ~mask2
    nrm[flat, :3] = [0.5, 0.5, 1.0]
    nrm_img = (np.clip(nrm[::-1, :, :3], 0, 1) * 255).round().astype(np.uint8)
    np.save(os.path.join(out, name + '_c.npy'), rgba_img)
    np.save(os.path.join(out, name + '_n.npy'), nrm_img)
    bones = []
    for bname, parent in mh.BONES:
        bones.append({'name': bname, 'parent': parent, 'head': X.to_three(J[bname]).round(5).tolist()})
    extra = {k: X.to_three(J[k]).round(5).tolist() for k in J if k not in dict(mh.BONES)}
    bone_index = {b: i for i, (b, _) in enumerate(mh.BONES)}
    chunks, lods, offset = [], [], 0
    arrays = [X.loops_arrays(o) for o in (near, mid, far)]
    trees = cover_trees(arrays[0])
    for Ld in arrays:
        Ld['cover'] = cover_mask(Ld, trees)
        info, parts = X.lod_chunks(Ld, bone_index, offset)
        offset += sum(len(p) for p in parts)
        chunks += parts
        lods.append(info)
    header = dict(
        name=name,
        female=not male,
        slots=SLOT_NAMES,
        parts=PARTS,
        bones=bones,
        points=extra,
        lods=lods,
        height=float(X.to_three(np.array([0, 0, L['crown'][2]]))[1]),
    )
    X.pack_binary(os.path.join(out, name + '.bin'), header, chunks)
    print('wrote', name, [l['triangles'] for l in lods], os.path.getsize(os.path.join(out, name + '.bin')))


# Which parts lie over which: a vertex of an inner layer that has an outer
# one right above it is pulled in by the game while that one is worn, so
# skin and shirt never show through closed clothing.
OVER = {
    'body': ['shirt', 'thighs', 'shoes', 'tunic', 'wams', 'gambeson', 'skirt', 'smock', 'apron', 'gown', 'hood', 'veil', 'kerchief', 'coif'],
    'shirt': ['tunic', 'wams', 'gambeson', 'skirt', 'smock', 'apron', 'gown', 'hood', 'veil', 'kerchief'],
    'thighs': ['skirt', 'tunic', 'wams', 'gambeson', 'gown', 'smock', 'apron', 'shoes'],
    'hair': ['felt', 'straw', 'cap', 'helm', 'hood', 'coif', 'veil', 'kerchief'],
    'tunic': ['smock', 'apron', 'gown', 'belt', 'pouch', 'hood', 'veil', 'kerchief'],
    'skirt': ['gown', 'smock', 'apron', 'pouch'],
    'wams': ['belt', 'pouch', 'hood', 'gown'],
    'gambeson': ['belt', 'pouch', 'hood'],
}


def cover_trees(Ld):
    from mathutils.bvhtree import BVHTree

    part = np.round(Ld['attrs']['part']).astype(int)
    P, T = Ld['P'], Ld['tris']
    rim = Ld['attrs']['rim']
    trees = {}
    for name in set(sum(OVER.values(), [])):
        k = PART[name]
        sel = T[(part[T] == k).all(1)]
        if len(sel):
            tree = BVHTree.FromPolygons([tuple(p) for p in P], [tuple(t) for t in sel], all_triangles=True)
            # how far each triangle is from the garment's open edge
            trees[k] = (tree, rim[sel].min(1))
    return trees


def cover_mask(Ld, trees, inside=0.03, outside=0.06):
    """Per vertex the parts lying over it: a ray along the normal from a
    little inside, so cloth that already sinks into the body counts too."""
    from mathutils import Vector

    part = np.round(Ld['attrs']['part']).astype(int)
    out = np.zeros(len(Ld['P']), np.uint32)
    names = {v: k for k, v in PART.items()}
    heads = ('hood', 'veil', 'kerchief', 'coif')
    for i, (p, n) in enumerate(zip(Ld['P'], Ld['N'])):
        over = OVER.get(names[part[i]])
        if not over:
            continue
        # head-dresses cover the neck, never the face or the scalp
        on_head = bool(Ld['W'][i]) and max(Ld['W'][i], key=lambda gw: gw[1])[0] == 'head'
        # skin and shirt are meant to show at cuffs, neckline, hem and the
        # opening of a hood, also when a sleeve slides back on a raised arm
        edge = 0.025 if names[part[i]] in ('body', 'shirt') else 0.012
        nn = Vector(n).normalized()
        o = Vector(p) - nn * inside
        for name in over:
            t = trees.get(PART[name])
            if t is None or (on_head and name in heads and names[part[i]] == 'body'):
                continue
            loc, hn, k, dist = t[0].ray_cast(o, nn, inside + outside)
            # not at the garment's edge: there the layer below is meant to show
            if loc is not None and hn.dot(nn) > 0.2 and t[1][k] > (0.03 if name in heads else edge):
                out[i] |= 1 << PART[name]
    return out


def preview(pieces, path, outfits, head_z=1.62):
    """Flat-coloured stills of some outfits, to check shapes quickly."""
    colours = {
        SKIN: (0.75, 0.5, 0.38, 1),
        HAIR: (0.25, 0.15, 0.08, 1),
        EYE: (0.9, 0.9, 0.9, 1),
        CLOTH1: (0.15, 0.3, 0.6, 1),
        CLOTH2: (0.6, 0.15, 0.1, 1),
        CLOTH3: (0.8, 0.75, 0.6, 1),
        LEATHER: (0.3, 0.18, 0.1, 1),
        LINEN: (0.9, 0.87, 0.78, 1),
        HOSE: (0.2, 0.18, 0.16, 1),
        HAT: (0.35, 0.25, 0.15, 1),
    }
    mats = {k: bl.material('pv%d' % k, c) for k, c in colours.items()}
    for n, names in enumerate(outfits):
        bl_objs = []
        want = {PART[x] for x in names}
        for pc in pieces:
            fs = pc.extra.get('face_slot')
            if pc.part not in want:
                continue
            keepf = list(range(len(pc.F)))
            o = bl.mesh(pc.name, pc.P, [pc.F[i] for i in keepf])
            bl.smooth_shade(o)
            for k in range(10):
                o.data.materials.append(mats[k])
            for j, p in enumerate(o.data.polygons):
                p.material_index = int(fs[keepf[j]]) if fs is not None else pc.slot
            bl_objs.append(o)
        bl.preview(path + '_%d.png' % n, size=(360, 640), target=(0, 0.9, 0), distance=3.0, yaw=0.45, pitch=0.08, samples=12)
        bl.preview(path + '_%dh.png' % n, size=(420, 420), target=(0, head_z, 0), distance=0.75, yaw=0.5, pitch=0.05, samples=12, lens=60)
        for o in bl_objs:
            bpy.data.objects.remove(o)


if __name__ == '__main__':
    args = sys.argv[sys.argv.index('--') + 1 :] if '--' in sys.argv else ['mann', '/var/tmp/werk/out']
    name, out = args[0], args[1]
    if '--repaint' in sys.argv:
        paint_export(name, out)
        sys.exit(0)
    cfg = FIGURES[name]
    body, pieces, L = build(name, cfg)
    if '--preview' in sys.argv:
        import pickle

        dump = [dict(name=pc.name, P=pc.P, F=pc.F, part=pc.part, slot=pc.slot, fs=pc.extra.get('face_slot')) for pc in pieces]
        pickle.dump(dict(pieces=dump, L=L), open(os.path.join(out, name + '_pieces.pkl'), 'wb'))
        preview(pieces, os.path.join(out, name), cfg['passes'][1:] + cfg['passes'][:1], head_z=float(L['crown'][2]) - 0.1)
    else:
        finish_figure(name, cfg, body, pieces, L, out)
