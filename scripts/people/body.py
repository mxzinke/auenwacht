"""A posed MakeHuman body in Blender's frame: metres, z up, the face to -y.

The A pose of the base mesh is relaxed towards the pose people spend most
time in: upper arms closer to the body, feet under the hips. Garments are
then draped and bound in that pose, which keeps skinning errors small.
"""

import math

import numpy as np

import mh

M = 0.1  # decimetres to metres


def to_blender(P):
    P = np.asarray(P, dtype=np.float64) * M
    return np.stack([P[..., 0], -P[..., 2], P[..., 1]], -1)


def rot(axis, angle):
    axis = np.asarray(axis, dtype=np.float64)
    axis = axis / np.linalg.norm(axis)
    x, y, z = axis
    c, s = math.cos(angle), math.sin(angle)
    C = 1 - c
    return np.array(
        [
            [c + x * x * C, x * y * C - z * s, x * z * C + y * s],
            [y * x * C + z * s, c + y * y * C, y * z * C - x * s],
            [z * x * C - y * s, z * y * C + x * s, c + z * z * C],
        ]
    )


# A friendly, awake face for everyone: brows up, lids open, mouth corners up.
FRIENDLY = [
    ('eyebrows/eyebrows-trans-up', 0.85),
    ('mouth/mouth-angles-up', 1.0),
    ('eyes/{s}-eye-height2-incr', 0.65),
    ('eyes/{s}-eye-bag-decr', 0.5),
    ('eyes/{s}-eye-scale-incr', 0.25),
    ('mouth/mouth-laugh-lines-out', 0.3),
]
# Two directions of face shape; every person sits somewhere between them.
SHAPES = {
    'shape1': [
        ('head/head-square', 0.7),
        ('chin/chin-width-incr', 0.7),
        ('nose/nose-hump-incr', 0.7),
        ('{s}-cheek-bones-incr', 0.5),
        ('nose/nose-scale-horiz-incr', 0.4),
    ],
    'shape2': [
        ('head/head-oval', 0.7),
        ('{s}-cheek-volume-incr', 0.6),
        ('chin/chin-prominent-incr', 0.5),
        ('nose/nose-compression-compress', 0.5),
        ('nose/nose-base-up', 0.5),
        ('mouth/mouth-scale-horiz-incr', 0.4),
    ],
    # nose and chin: long nose and high chin one way, small and short the other
    'shape3': [
        ('nose/nose-scale-vert-incr', 0.6),
        ('nose/nose-point-width-incr', 0.5),
        ('nose/nose-volume-incr', 0.4),
        ('nose/nose-curve-convex', 0.5),
        ('chin/chin-height-incr', 0.5),
        ('chin/chin-prognathism-incr', 0.3),
    ],
    # age: from thirty to sixty
    'shape4': [
        ('head/head-age-incr', 0.9),
        ('eyes/{s}-eye-bag-incr', 0.35),
        ('{s}-cheek-volume-decr', 0.3),
    ],
}
# Painted realism, not anatomy: a bigger head, hands and feet, broader
# shoulders, so a person reads at a distance (about 6.3 heads tall).
PROPORTION = dict(head=1.24, hand=1.16, foot=1.12, shoulder=0.17, chest=0.07)  # shoulder in decimetres


def _targets(spec):
    out = []
    for path, w in spec:
        if '{s}' in path:
            for side in 'lr':
                p = path.format(s=side)
                out.append((p if '/' in p else 'cheek/' + p, w))
        else:
            out.append((path, w))
    return out


class Body:
    def __init__(self, arm_drop=19, leg_in=4.5, proportion=True, **macro):
        b = mh.Base()
        mh.macro(b, **macro)
        for path, w in _targets(FRIENDLY):
            mh.apply(b, path, w)
        # Face shapes as deltas of the unposed mesh; the head is not reposed.
        shape_deltas = {}
        for key, spec in SHAPES.items():
            before = b.verts.copy()
            for path, w in _targets(spec):
                mh.apply(b, path, w)
            shape_deltas[key] = b.verts - before
            b.verts = before
        ground = b.joint('joint-ground')[1]
        b.verts[:, 1] -= ground
        self.base = b
        J = mh.joints(b)
        W = mh.weights(b)
        self.top = [mh.top4(W[i]) for i in range(len(b.verts))]
        # Pose in the OBJ frame first (y up, +x is the figure's left).
        local = {name: np.eye(3) for name, _ in mh.BONES}
        for s, d in (('l', 1), ('r', -1)):
            local[f'upperarm_{s}'] = rot([0, 0, 1], -d * math.radians(arm_drop))
            local[f'forearm_{s}'] = rot([1, 0, 0], math.radians(-4))
            local[f'thigh_{s}'] = rot([0, 0, 1], -d * math.radians(leg_in))
            local[f'foot_{s}'] = rot([0, 0, 1], d * math.radians(leg_in))
        G = {}
        for name, parent in mh.BONES:
            h = J[name]
            T = np.eye(4)
            T[:3, :3] = local[name]
            T[:3, 3] = h - local[name] @ h
            G[name] = (G[parent] @ T) if parent else T
        names = [n for n, _ in mh.BONES]
        V = b.verts
        out = np.zeros_like(V)
        for i, ws in enumerate(self.top):
            if not ws:
                out[i] = V[i]
                continue
            for bi, w in ws:
                g = G[names[bi]]
                out[i] += w * (g[:3, :3] @ V[i] + g[:3, 3])
        b.verts = out
        parent_of = dict(mh.BONES)
        ends = {
            'head_end': 'head',
            'tips_end_l': 'tips_l',
            'tips_end_r': 'tips_r',
            'thumb_end_l': 'thumb_l',
            'thumb_end_r': 'thumb_r',
            'toes_end_l': 'toes_l',
            'toes_end_r': 'toes_r',
        }
        posed = {}
        for k, p in J.items():
            owner = ends.get(k) or parent_of.get(k)
            g = G[owner] if owner else np.eye(4)
            posed[k] = g[:3, :3] @ p + g[:3, 3]
        # Proportions of the painted figures.
        index = {n: i for i, n in enumerate(names)}

        def wsum(ws, bones):
            return sum(w for bi, w in ws if names[bi] in bones)

        owner_of = {k: (ends.get(k) or parent_of.get(k)) for k in posed}
        jw = {k: ([(index[o], 1.0)] if o else []) for k, o in owner_of.items()}
        Vp = b.verts
        scale_head = np.ones(len(Vp))
        if proportion:
            P = PROPORTION
            pts = list(posed)
            Jp = np.array([posed[k] for k in pts])
            Jw = [jw[k] for k in pts]

            def scaled(X, Wl, bones, centre, s, axes=(1, 1, 1)):
                X = X.copy()
                for i, ws in enumerate(Wl):
                    w = wsum(ws, bones)
                    if w > 0:
                        X[i] = X[i] + w * (s - 1) * (X[i] - centre) * np.array(axes)
                return X

            hc = posed['head']
            Vp = scaled(Vp, self.top, ('head',), hc, P['head'])
            Jp = scaled(Jp, Jw, ('head',), hc, P['head'])
            scale_head = 1 + np.array([wsum(ws, ('head',)) for ws in self.top]) * (P['head'] - 1)
            for side, d in (('l', 1), ('r', -1)):
                hand = ('hand_' + side, 'fingers_' + side, 'tips_' + side, 'thumb_' + side)
                c = posed['hand_' + side].copy()
                Vp = scaled(Vp, self.top, hand, c, P['hand'])
                Jp = scaled(Jp, Jw, hand, c, P['hand'])
                foot = ('foot_' + side, 'toes_' + side)
                c = posed['foot_' + side].copy()
                Vp = scaled(Vp, self.top, foot, c, P['foot'], (1, 1.04 / P['foot'], 1))
                Jp = scaled(Jp, Jw, foot, c, P['foot'], (1, 1.04 / P['foot'], 1))
                # MakeHuman's rest hand spreads the fingers; let them lie together
                kn = Jp[pts.index('fingers_' + side)].copy()
                wr = Jp[pts.index('hand_' + side)].copy()
                th = Jp[pts.index('thumb_' + side)].copy()
                ax = kn - wr
                ax /= np.linalg.norm(ax)
                across = th - kn
                across -= ax * (across @ ax)
                across /= np.linalg.norm(across)
                for i, ws in enumerate(self.top):
                    w = wsum(ws, ('fingers_' + side, 'tips_' + side))
                    if w > 0.05:
                        rel = Vp[i] - kn
                        along = max(0.0, rel @ ax)
                        lat = rel @ across
                        k = 0.55 * min(1.0, along / 0.35) * w
                        Vp[i] = Vp[i] - across * lat * k
                arm = ('upperarm_' + side, 'forearm_' + side) + hand
                for X, Wl in ((Vp, self.top), (Jp, Jw)):
                    for i, ws in enumerate(Wl):
                        w = wsum(ws, arm) + 0.6 * wsum(ws, ('clavicle_' + side,))
                        X[i, 0] += d * P['shoulder'] * w
            # a stronger trunk around the spine
            axis_z = posed['chest'][2]
            for X, Wl in ((Vp, self.top), (Jp, Jw)):
                for i, ws in enumerate(Wl):
                    w = wsum(ws, ('chest', 'spine2')) + 0.5 * wsum(ws, ('spine1', 'neck'))
                    if w > 0:
                        X[i, 0] *= 1 + P['chest'] * w
                        X[i, 2] = axis_z + (X[i, 2] - axis_z) * (1 + 0.6 * P['chest'] * w)
            low = Vp[b.group_verts('body'), 1].min()
            Vp[:, 1] -= low
            Jp[:, 1] -= low
            posed = {k: Jp[i] for i, k in enumerate(pts)}
            b.verts = Vp
        self.joints_obj = posed
        self.joints = {k: to_blender(v) for k, v in posed.items()}
        self.V = to_blender(b.verts)
        self.morphs = {k: to_blender(D) * scale_head[:, None] for k, D in shape_deltas.items()}
        self.morphs['blink'] = self._blink()

    def _blink(self):
        """Upper lids slide down over the eyeballs."""
        D = np.zeros_like(self.V)
        skin = self.base.group_verts('body')
        for side in 'lr':
            E = self.V[self.base.group_verts(f'helper-{side}-eye')]
            c = E.mean(0)
            r = np.linalg.norm(E - c, axis=1).mean()
            rel = self.V[skin] - c
            front = -rel[:, 1]
            R = 1.3 * r
            near = (np.abs(rel[:, 0]) < R) & (front > 0.2 * r) & (np.abs(rel[:, 2]) < 1.6 * r)
            mid = near & (np.abs(rel[:, 0]) < 0.3 * r)
            up = mid & (rel[:, 2] > 0)
            lo = mid & (rel[:, 2] < 0)
            if not up.any() or not lo.any():
                continue
            hu = rel[up, 2].min()
            hl = rel[lo, 2].max()
            u = np.clip(rel[:, 0] / R, -1, 1)
            top = hu * (1 - u**2)
            bottom = hl * (1 - u**2)
            above = rel[:, 2] - top
            f = np.clip(1 - (above - 0.25 * r) / (0.65 * r), 0, 1) * (above > -0.05 * r) * near
            f = f * f * (3 - 2 * f)
            moved = rel.copy()
            moved[:, 2] -= (top - bottom) * 0.97 * f
            # stay on the outside of the eyeball
            d = np.linalg.norm(moved, axis=1)
            inside = (d < 1.06 * r) & (f > 0)
            moved[inside] *= (1.06 * r / np.maximum(d[inside], 1e-9))[:, None]
            D[skin] += moved - rel
        return D

    def part(self, group, faces=None):
        """Vertices, faces, per-corner UVs and source indices of a group."""
        b = self.base
        fi = b.group_faces(group) if faces is None else faces
        F = b.faces[fi]
        vs = np.unique(F.ravel())
        remap = -np.ones(len(b.verts), dtype=np.int64)
        remap[vs] = np.arange(len(vs))
        uv = b.uvs[b.fuv[fi]]
        return self.V[vs], remap[F], uv, vs, fi

    def weights_of(self, source):
        names = [n for n, _ in mh.BONES]
        return [[(names[bi], w) for bi, w in self.top[i]] for i in source]
