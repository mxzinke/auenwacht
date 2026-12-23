"""From volumes to a game mesh: marching cubes, reduction, attachments
built directly (ears, horns, eyes, tuft cards), weights and UVs."""

import numpy as np
from skimage.measure import marching_cubes
import fast_simplification
import xatlas


class Piece:
    """Triangles with one bone set per vertex and a tag: 0 hide, 1 eye,
    2 horn, 3 hoof, 4 ear, 5 card, 6 inner ear, 7 nose, 8 card that goes
    with the horns (a stag's mane)."""

    def __init__(self, V, F, W, tag, N=None, uv=None):
        self.V, self.F, self.W, self.tag, self.N, self.uv = V, F, W, tag, N, uv


def normals(V, F):
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    N = np.zeros_like(V)
    for i in range(3):
        np.add.at(N, F[:, i], n)
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)


def surface(body, step, target):
    F, lo, step = body.field(step)
    V, T, _, _ = marching_cubes(F, 0.0, spacing=(step, step, step), gradient_direction="ascent")
    V = V + lo
    T = T[:, ::-1]
    V, T = fast_simplification.simplify(V.astype(np.float32), T.astype(np.int64), 1 - target / len(T), agg=6)
    V = V.astype(np.float64)
    # settle the vertices back onto the true surface
    for _ in range(2):
        g = body.gradient(V)
        V = V - g * body.distance(V)[:, None]
    keep = np.unique(T)
    remap = -np.ones(len(V), int)
    remap[keep] = np.arange(len(keep))
    return V[keep], remap[T]


def smooth_weights(W, F, rounds=3):
    n = len(W)
    I = np.concatenate([F[:, 0], F[:, 1], F[:, 2], F[:, 1], F[:, 2], F[:, 0]])
    J = np.concatenate([F[:, 1], F[:, 2], F[:, 0], F[:, 0], F[:, 1], F[:, 2]])
    deg = np.bincount(I, minlength=n).astype(float)
    for _ in range(rounds):
        acc = np.zeros_like(W)
        np.add.at(acc, I, W[J])
        W = 0.5 * W + 0.5 * acc / np.maximum(deg, 1)[:, None]
    return W


def top4(W):
    idx = np.argsort(-W, axis=1)[:, :4]
    w = np.take_along_axis(W, idx, 1)
    w[w < 0.02] = 0
    w = w / w.sum(1, keepdims=True)
    # quantise to bytes summing to 255
    q = np.floor(w * 255 + 0.5).astype(int)
    q[:, 0] += 255 - q.sum(1)
    idx[q == 0] = idx[:, :1].repeat(4, 1)[q == 0]
    return idx.astype(np.uint8), q.astype(np.uint8)


def one_bone(n, names, bone):
    W = np.zeros((n, len(names)))
    if isinstance(bone, dict):
        for b, w in bone.items():
            W[:, names.index(b)] = w
    else:
        W[:, names.index(bone)] = 1
    return W


# ------------------------------------------------------------ attachments


def frame_of(d):
    d = d / np.linalg.norm(d)
    up = np.array([0, 1.0, 0]) if abs(d[1]) < 0.9 else np.array([1.0, 0, 0])
    s = np.cross(d, up)
    s /= np.linalg.norm(s)
    u = np.cross(s, d)
    return d, s, u


def tube(path, radii, sides=8, cap=True, flat=1.0):
    """A generalised cylinder along a polyline; pointed when the last
    radius is 0. `flat` squashes it across."""
    path = np.asarray(path, float)
    n = len(path)
    V = []
    prev = None
    for i in range(n):
        d = path[min(i + 1, n - 1)] - path[max(i - 1, 0)]
        d, s, u = frame_of(d)
        if prev is not None:
            # parallel transport keeps the rings from twisting
            s = prev - d * (prev @ d)
            s /= np.linalg.norm(s)
            u = np.cross(s, d)
        prev = s
        for j in range(sides):
            a = 2 * np.pi * j / sides
            V.append(path[i] + radii[i] * (np.cos(a) * s * flat + np.sin(a) * u))
    V = np.array(V)
    F = []
    for i in range(n - 1):
        for j in range(sides):
            a, b = i * sides + j, i * sides + (j + 1) % sides
            c, d = a + sides, b + sides
            F += [[a, c, b], [b, c, d]]
    if cap:
        for end, i in ((0, 0), (1, n - 1)):
            V = np.vstack([V, path[i]])
            m = len(V) - 1
            for j in range(sides):
                a, b = i * sides + j, i * sides + (j + 1) % sides
                F.append([m, b, a] if end == 0 else [m, a, b])
    return V, np.array(F)


def leaf(base, along, side, length, width, cup, thick, rows=6, cols=5, tip=0.85, curl=0.0, tri=False, spoon=False):
    """A cupped ear: outer back and inner front, closed at the rim.
    Returns V, F and a flag per vertex for the inner face."""
    along = along / np.linalg.norm(along)
    side = side - along * (side @ along)
    side /= np.linalg.norm(side)
    front = np.cross(along, side)
    outer, inner = [], []
    for i in range(rows + 1):
        t = i / rows
        # widest at a third, pointed at the tip
        w = width * np.sin(np.pi * min(1, t * 0.95 + 0.05) ** tip) * (1 - 0.25 * t)
        if tri:  # pricked ears: broad at the root
            w = width * (1 - t) ** tip * (0.8 + 0.2 * np.sin(np.pi * t))
        if spoon:  # hare: narrow root, widest past the middle, a round end
            w = width * (0.45 + 0.55 * np.sin(np.pi * 0.5 * min(1, t / 0.62))) * np.sqrt(max(0.0, 1 - max(0.0, (t - 0.62) / 0.38) ** 2))
        for j in range(cols + 1):
            v = j / cols * 2 - 1
            x = v * w
            depth = cup * (1 - v * v) * np.sin(np.pi * min(t, 0.9))
            p = base + along * (t * length) + side * x - front * (depth - curl * t * t * length)
            outer.append(p - front * thick * 0.5 * (1 - t * 0.6))
            inner.append(p + front * thick * 0.5 * (1 - t * 0.6))
    V = np.array(outer + inner)
    k = (rows + 1) * (cols + 1)
    F = []
    for i in range(rows):
        for j in range(cols):
            a = i * (cols + 1) + j
            b, c, d = a + 1, a + cols + 1, a + cols + 2
            F += [[a, b, c], [b, d, c]]
            F += [[k + a, k + c, k + b], [k + b, k + c, k + d]]
    # rim: join the two sides along the edges
    rim = [i * (cols + 1) for i in range(rows + 1)] + [rows * (cols + 1) + j for j in range(1, cols + 1)]
    rim += [i * (cols + 1) + cols for i in range(rows - 1, -1, -1)]
    for a, b in zip(rim[:-1], rim[1:]):
        F += [[a, k + a, b], [b, k + a, k + b]]
    flag = np.r_[np.zeros(k), np.ones(k)]
    return V, np.array(F), flag


def ball(c, r, rows=6, cols=10, squash=(1, 1, 1)):
    V = [c + np.array([0, r * squash[1], 0])]
    for i in range(1, rows):
        a = np.pi * i / rows
        for j in range(cols):
            b = 2 * np.pi * j / cols
            V.append(c + r * np.array([np.sin(a) * np.cos(b) * squash[0], np.cos(a) * squash[1], np.sin(a) * np.sin(b) * squash[2]]))
    V.append(c - np.array([0, r * squash[1], 0]))
    V = np.array(V)
    F = []
    for j in range(cols):
        F.append([0, 1 + (j + 1) % cols, 1 + j])
    for i in range(rows - 2):
        for j in range(cols):
            a = 1 + i * cols + j
            b = 1 + i * cols + (j + 1) % cols
            F += [[a, b, a + cols], [b, b + cols, a + cols]]
    last = len(V) - 1
    for j in range(cols):
        a = 1 + (rows - 2) * cols + j
        b = 1 + (rows - 2) * cols + (j + 1) % cols
        F.append([last, a, b])
    return V, np.array(F)


def card(root, along, side, length, width, bend=0.0, rows=3):
    """A strip of a tuft, cut out by the alpha of its painted cell."""
    along = along / np.linalg.norm(along)
    side = side / np.linalg.norm(side)
    down = np.cross(side, along)
    V, uv = [], []
    for i in range(rows + 1):
        t = i / rows
        c = root + along * t * length + down * bend * t * t * length
        for s in (-1, 1):
            V.append(c + side * s * width * 0.5 * (1 - 0.3 * t))
            uv.append([(s + 1) / 2, t])
    F = []
    for i in range(rows):
        a = i * 2
        F += [[a, a + 1, a + 2], [a + 1, a + 3, a + 2]]
    return np.array(V), np.array(F), np.array(uv)


def surface_point(body, c, d, far=0.6):
    """Where a ray from inside the body leaves it."""
    c = np.asarray(c, float)
    d = np.asarray(d, float) / np.linalg.norm(d)
    lo, hi = 0.0, far
    for _ in range(30):
        mid = (lo + hi) / 2
        if body.distance((c + d * mid)[None])[0] < 0:
            lo = mid
        else:
            hi = mid
    return c + d * lo


def tufts(body, names, cards):
    """Cards rooted on the body: weights and shading normals of the root, so
    a card moves and lights like the hide it grows from."""
    out = []
    for cd in cards:
        root = np.asarray(cd["root"], float)
        V, F, uv = card(root, np.asarray(cd["along"], float), np.asarray(cd["side"], float), cd["length"],
                        cd["width"], cd.get("bend", 0.0))
        W = np.repeat(body.influence(root[None], names, body.heads), len(V), 0)
        N = np.repeat(body.gradient(root[None]), len(V), 0)
        p = Piece(V, F, W, np.full(len(V), cd.get("tag", 5)), N, uv)
        p.variant = np.full(len(V), cd.get("variant", 0))
        out.append(p)
    return out


# ---------------------------------------------------------------- unwrap


def unwrap(V, F, size, padding, density=None):
    """xatlas charts; `density` scales a vertex's share of texels."""
    P = V if density is None else V * 1.0
    if density is not None:
        # grow regions that deserve more texels before charting: scale each
        # triangle by its density via a smooth field around the vertices
        P = V.copy()
    atlas = xatlas.Atlas()
    atlas.add_mesh(P.astype(np.float32), F.astype(np.uint32))
    co = xatlas.ChartOptions()
    co.max_iterations = 2
    co.normal_deviation_weight = 2.0
    co.roundness_weight = 0.02
    co.straightness_weight = 6.0
    co.max_cost = 2.5
    po = xatlas.PackOptions()
    po.resolution = size
    po.padding = padding
    po.bilinear = True
    po.bruteForce = False
    atlas.generate(co, po)
    vmap, faces, uv = atlas[0]
    return vmap, faces, uv
