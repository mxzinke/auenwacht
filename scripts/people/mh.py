"""MakeHuman hm08 base mesh, macro targets, joints and skin weights.

Everything read here comes from the CC0 asset folder of MPFB2
(makehumancommunity/mpfb2, src/mpfb/data). Pass that folder in MH_DATA.
Coordinates stay in the OBJ frame: decimetres, y up, the face looks to +z.
"""

import gzip
import json
import os
from collections import defaultdict

import numpy as np

DATA = os.environ.get('MH_DATA', '/var/tmp/werk/dl/mpfb2/src/mpfb/data')


class Base:
    def __init__(self):
        verts, uvs, faces, fuv, groups = [], [], [], [], []
        group = None
        with open(os.path.join(DATA, '3dobjs/base.obj')) as f:
            for line in f:
                if line.startswith('v '):
                    verts.append([float(x) for x in line.split()[1:4]])
                elif line.startswith('vt '):
                    uvs.append([float(x) for x in line.split()[1:3]])
                elif line.startswith('g '):
                    group = line.split()[1]
                elif line.startswith('f '):
                    parts = [t.split('/') for t in line.split()[1:]]
                    faces.append([int(p[0]) - 1 for p in parts])
                    fuv.append([int(p[1]) - 1 for p in parts])
                    groups.append(group)
        self.rest = np.array(verts, dtype=np.float64)
        self.uvs = np.array(uvs, dtype=np.float64)
        self.faces = np.array(faces, dtype=np.int64)
        self.fuv = np.array(fuv, dtype=np.int64)
        self.groups = np.array(groups)
        self.verts = self.rest.copy()

    def group_faces(self, name):
        return np.nonzero(self.groups == name)[0]

    def group_verts(self, name):
        return np.unique(self.faces[self.group_faces(name)].ravel())

    def joint(self, name):
        return self.verts[self.group_verts(name)].mean(0)


def read_target(path):
    idx, delta = [], []
    with gzip.open(os.path.join(DATA, 'targets', path + '.target.gz'), 'rt') as f:
        for line in f:
            s = line.split()
            if len(s) == 4 and not line.startswith('#'):
                idx.append(int(s[0]))
                delta.append([float(s[1]), float(s[2]), float(s[3])])
    return np.array(idx, dtype=np.int64), np.array(delta, dtype=np.float64)


def apply(base, path, weight):
    if abs(weight) < 1e-6:
        return
    try:
        idx, delta = read_target(path)
    except FileNotFoundError:
        return
    if len(idx):
        base.verts[idx] += delta * weight


def blend(value, parts):
    """Linear weights of a MakeHuman macro slider, e.g. age 0.5 -> young."""
    out = defaultdict(float)
    for lo, hi, a, b in parts:
        if lo <= value <= hi:
            t = (value - lo) / (hi - lo)
            out[a] += 1 - t
            out[b] += t
            break
    return out


def macro(base, gender=1.0, age=0.5, muscle=0.5, weight=0.5, height=0.5, proportions=0.5, race=None, cup=0.5):
    """MakeHuman's macro modifier: products of slider weights over the
    universal, race, height, proportion and breast targets."""
    race = race or {'caucasian': 1.0}
    g = {'female': 1 - gender, 'male': gender}
    if age < 0.1875:
        a = {'baby': 1 - age / 0.1875, 'child': age / 0.1875}
    elif age < 0.5:
        t = (age - 0.1875) / (0.5 - 0.1875)
        a = {'child': 1 - t, 'young': t}
    else:
        t = (age - 0.5) / 0.5
        a = {'young': 1 - t, 'old': t}
    m = (
        {'minmuscle': 1 - muscle * 2, 'averagemuscle': muscle * 2}
        if muscle < 0.5
        else {'averagemuscle': 2 - muscle * 2, 'maxmuscle': muscle * 2 - 1}
    )
    w = (
        {'minweight': 1 - weight * 2, 'averageweight': weight * 2}
        if weight < 0.5
        else {'averageweight': 2 - weight * 2, 'maxweight': weight * 2 - 1}
    )
    for gk, gv in g.items():
        for ak, av in a.items():
            for rk, rv in race.items():
                apply(base, f'macrodetails/{rk}-{gk}-{ak}', gv * av * rv)
            for mk, mv in m.items():
                for wk, wv in w.items():
                    k = gv * av * mv * wv
                    apply(base, f'macrodetails/universal-{gk}-{ak}-{mk}-{wk}', k)
                    if height < 0.5:
                        apply(base, f'macrodetails/height/{gk}-{ak}-{mk}-{wk}-minheight', k * (1 - height * 2))
                    elif height > 0.5:
                        apply(base, f'macrodetails/height/{gk}-{ak}-{mk}-{wk}-maxheight', k * (height * 2 - 1))
                    if proportions < 0.5:
                        apply(
                            base,
                            f'macrodetails/proportions/{gk}-{ak}-{mk}-{wk}-uncommonproportions',
                            k * (1 - proportions * 2),
                        )
                    elif proportions > 0.5:
                        apply(
                            base,
                            f'macrodetails/proportions/{gk}-{ak}-{mk}-{wk}-idealproportions',
                            k * (proportions * 2 - 1),
                        )
                    if gk == 'female' and cup != 0.5:
                        c = {'mincup': 1 - cup * 2} if cup < 0.5 else {'maxcup': cup * 2 - 1}
                        for ck, cv in c.items():
                            apply(
                                base, f'breast/female-{ak}-{mk}-{wk}-{ck}-averagefirmness', k * cv
                            )


# Runtime skeleton: game_engine bones merged into 31 bones. Fingers bend in
# two groups, the thumb as one, toes with the ball of the foot.
BONES = [
    ('root', None),
    ('pelvis', 'root'),
    ('spine1', 'pelvis'),
    ('spine2', 'spine1'),
    ('chest', 'spine2'),
    ('neck', 'chest'),
    ('head', 'neck'),
]
for s in 'lr':
    BONES += [
        (f'clavicle_{s}', 'chest'),
        (f'upperarm_{s}', f'clavicle_{s}'),
        (f'forearm_{s}', f'upperarm_{s}'),
        (f'hand_{s}', f'forearm_{s}'),
        (f'fingers_{s}', f'hand_{s}'),
        (f'tips_{s}', f'fingers_{s}'),
        (f'thumb_{s}', f'hand_{s}'),
    ]
for s in 'lr':
    BONES += [
        (f'thigh_{s}', 'pelvis'),
        (f'calf_{s}', f'thigh_{s}'),
        (f'foot_{s}', f'calf_{s}'),
        (f'toes_{s}', f'foot_{s}'),
    ]
BONES += [('skirt_front', 'pelvis'), ('skirt_back', 'pelvis')]
BONE_INDEX = {name: i for i, (name, _) in enumerate(BONES)}

MERGE = {
    'Root': 'root',
    'pelvis': 'pelvis',
    'spine_01': 'spine1',
    'spine_02': 'spine2',
    'spine_03': 'chest',
    'neck_01': 'neck',
    'head': 'head',
}
for s in 'lr':
    MERGE.update(
        {
            f'clavicle_{s}': f'clavicle_{s}',
            f'upperarm_{s}': f'upperarm_{s}',
            f'lowerarm_{s}': f'forearm_{s}',
            f'hand_{s}': f'hand_{s}',
            f'thumb_01_{s}': f'hand_{s}',
            f'thumb_02_{s}': f'thumb_{s}',
            f'thumb_03_{s}': f'thumb_{s}',
            f'thigh_{s}': f'thigh_{s}',
            f'calf_{s}': f'calf_{s}',
            f'foot_{s}': f'foot_{s}',
            f'ball_{s}': f'toes_{s}',
        }
    )
    for f in ('index', 'middle', 'ring', 'pinky'):
        MERGE[f'{f}_01_{s}'] = f'fingers_{s}'
        MERGE[f'{f}_02_{s}'] = f'tips_{s}'
        MERGE[f'{f}_03_{s}'] = f'tips_{s}'


def joints(base):
    """Heads of the runtime bones, from MakeHuman's joint cubes."""
    J = {}
    c = base.joint
    J['root'] = np.array([0.0, c('joint-ground')[1], 0.0])
    J['pelvis'] = c('joint-pelvis')
    J['spine1'] = c('joint-spine-4')
    J['spine2'] = c('joint-spine-3')
    J['chest'] = c('joint-spine-2')
    J['neck'] = c('joint-neck')
    J['head'] = c('joint-head')
    J['head_end'] = c('joint-head-2')
    for s in 'lr':
        J[f'clavicle_{s}'] = c(f'joint-{s}-clavicle')
        J[f'upperarm_{s}'] = c(f'joint-{s}-shoulder')
        J[f'forearm_{s}'] = c(f'joint-{s}-elbow')
        J[f'hand_{s}'] = c(f'joint-{s}-hand')
        k = [c(f'joint-{s}-finger-{i}-2') for i in (2, 3, 4, 5)]
        J[f'fingers_{s}'] = np.mean(k, 0)
        J[f'tips_{s}'] = np.mean([c(f'joint-{s}-finger-{i}-3') for i in (2, 3, 4, 5)], 0)
        J[f'tips_end_{s}'] = np.mean([c(f'joint-{s}-finger-{i}-4') for i in (2, 3, 4, 5)], 0)
        J[f'thumb_{s}'] = c(f'joint-{s}-finger-1-2')
        J[f'thumb_end_{s}'] = c(f'joint-{s}-finger-1-4')
        J[f'thigh_{s}'] = c(f'joint-{s}-upper-leg')
        J[f'calf_{s}'] = c(f'joint-{s}-knee')
        J[f'foot_{s}'] = c(f'joint-{s}-ankle')
        J[f'toes_{s}'] = c(f'joint-{s}-foot-1')
        J[f'toes_end_{s}'] = c(f'joint-{s}-toe-2-4') if len(base.group_verts(f'joint-{s}-toe-2-4')) else c(f'joint-{s}-foot-2')
    J['skirt_front'] = (J['thigh_l'] + J['thigh_r']) / 2
    J['skirt_back'] = J['skirt_front']
    return J


def weights(base):
    """Per vertex dict bone index -> weight for all 19158 base vertices."""
    src = json.load(open(os.path.join(DATA, 'rigs/standard/weights.game_engine.json')))['weights']
    W = defaultdict(lambda: defaultdict(float))
    for bone, pairs in src.items():
        target = BONE_INDEX[MERGE[bone]]
        for v, w in pairs:
            W[v][target] += w
    return W


def top4(wdict):
    items = sorted(wdict.items(), key=lambda kv: -kv[1])[:4]
    total = sum(w for _, w in items) or 1
    return [(b, w / total) for b, w in items]
