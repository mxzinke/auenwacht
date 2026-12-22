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


class Body:
    def __init__(self, arm_drop=19, leg_in=4.5, **macro):
        b = mh.Base()
        mh.macro(b, **macro)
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
        self.joints_obj = posed
        self.joints = {k: to_blender(v) for k, v in posed.items()}
        self.V = to_blender(b.verts)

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
