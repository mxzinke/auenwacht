"""Paint a beast into its UV cell: coat colour from the species, short
offset brush strokes along the lie of the hair, and a normal map with the
fine shape of the volumes (lids, nostrils, muscles) and the strokes."""

import numpy as np
from PIL import Image

import mesh as M
from rig import NAMES

SIZE = 512


def h3(ix, iy, iz, seed):
    n = (ix * 73856093) ^ (iy * 19349663) ^ (iz * 83492791) ^ (seed * 2654435761)
    n = (n ^ (n >> 13)) * 1274126177
    n = n ^ (n >> 16)
    return (n & 0xFFFFFF) / float(0xFFFFFF)


def noise(P, f, seed=0):
    Q = P * f
    i = np.floor(Q).astype(np.int64)
    t = Q - i
    t = t * t * (3 - 2 * t)
    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                v = h3(i[:, 0] + dx, i[:, 1] + dy, i[:, 2] + dz, seed)
                w = (t[:, 0] if dx else 1 - t[:, 0]) * (t[:, 1] if dy else 1 - t[:, 1]) * (t[:, 2] if dz else 1 - t[:, 2])
                out = out + v * w
    return out


def fbm(P, f, octaves=4, seed=0):
    s, a, tot = 0, 1, 0
    for o in range(octaves):
        s = s + a * noise(P, f * 2**o, seed + o * 17)
        tot += a
        a *= 0.5
    return s / tot


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def rasterise(uv, F, S):
    """Triangle id and barycentrics for every texel centre."""
    tid = -np.ones((S, S), np.int32)
    bary = np.zeros((S, S, 3), np.float32)
    X = uv[:, 0] * S - 0.5
    Y = (1 - uv[:, 1]) * S - 0.5
    for t, (a, b, c) in enumerate(F):
        xs = np.array([X[a], X[b], X[c]])
        ys = np.array([Y[a], Y[b], Y[c]])
        x0, x1 = int(max(0, np.floor(xs.min()))), int(min(S - 1, np.ceil(xs.max())))
        y0, y1 = int(max(0, np.floor(ys.min()))), int(min(S - 1, np.ceil(ys.max())))
        if x1 < x0 or y1 < y0:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        d = (ys[1] - ys[2]) * (xs[0] - xs[2]) + (xs[2] - xs[1]) * (ys[0] - ys[2])
        if abs(d) < 1e-12:
            continue
        w0 = ((ys[1] - ys[2]) * (gx - xs[2]) + (xs[2] - xs[1]) * (gy - ys[2])) / d
        w1 = ((ys[2] - ys[0]) * (gx - xs[2]) + (xs[0] - xs[2]) * (gy - ys[2])) / d
        w2 = 1 - w0 - w1
        e = -0.03
        m = (w0 >= e) & (w1 >= e) & (w2 >= e)
        # let a triangle claim a texel only if it is free or this one is inside
        free = tid[y0 : y1 + 1, x0 : x1 + 1] < 0
        strict = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        m &= free | strict
        if not m.any():
            continue
        tid[y0 : y1 + 1, x0 : x1 + 1][m] = t
        bary[y0 : y1 + 1, x0 : x1 + 1][m] = np.stack([w0[m], w1[m], w2[m]], 1)
    return tid, bary


def dilate(img, mask, rounds):
    img = img.copy()
    mask = mask.copy()
    for _ in range(rounds):
        if mask.all():
            break
        acc = np.zeros_like(img)
        cnt = np.zeros(mask.shape, np.float32)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)):
            m = np.roll(np.roll(mask, dy, 0), dx, 1)
            acc += np.roll(np.roll(img, dy, 0), dx, 1) * m[..., None]
            cnt += m
        grow = (~mask) & (cnt > 0)
        img[grow] = acc[grow] / cnt[grow, None]
        mask |= grow
    return img


def cotangents(V, F, uv):
    """Per triangle the surface gradients of u and of v, as the renderer's
    derivative frame sees them."""
    e1 = V[F[:, 1]] - V[F[:, 0]]
    e2 = V[F[:, 2]] - V[F[:, 0]]
    du = uv[F, 0]
    dv = uv[F, 1]
    g11 = np.einsum("ij,ij->i", e1, e1)
    g12 = np.einsum("ij,ij->i", e1, e2)
    g22 = np.einsum("ij,ij->i", e2, e2)
    det = np.maximum(g11 * g22 - g12 * g12, 1e-20)

    def grad(q):
        a1 = q[:, 1] - q[:, 0]
        a2 = q[:, 2] - q[:, 0]
        x = (g22 * a1 - g12 * a2) / det
        y = (g11 * a2 - g12 * a1) / det
        return x[:, None] * e1 + y[:, None] * e2

    return grad(du), grad(dv)


class Ctx:
    """What a species' paint sees for each texel."""

    def __init__(self, P, N, W, tag, spec):
        self.P, self.N, self.W, self.tag, self.spec = P, N, W, tag, spec
        self.heads = {k: np.array(v, float) for k, v in spec["heads"].items()}

    def w(self, *bones):
        out = 0
        for b in bones:
            for side in (("l", "r") if b.endswith("_") else ("",)):
                out = out + self.W[:, NAMES.index(b + side if side else b)]
        return out

    def near(self, c, r, mirror=False):
        c = np.array(c, float)
        P = self.P.copy()
        if mirror:
            P[:, 0] = np.abs(P[:, 0])
        return np.clip(1 - np.linalg.norm(P - c, axis=1) / r, 0, 1)


def flow(ctx, spec):
    """The lie of the hair: back along the body, down the legs and flanks,
    from the nose over the face, out along ears and tail."""
    H = ctx.heads
    nose = np.array(spec["nose"], float)
    nrm = lambda v: v / np.linalg.norm(v)
    dirs = {}
    for b in NAMES:
        dirs[b] = np.array([0, -0.35, -1.0])
    for b in ("neck1", "neck2"):
        dirs[b] = nrm(H["chest"] - H["head"]) + np.array([0, -0.3, 0])
    dirs["head"] = dirs["jaw"] = nrm(H["head"] - nose)
    for s in ("_l", "_r"):
        f = 1 if s == "_l" else -1
        e = H["ear_l"] * np.array([f, 1, 1])
        dirs["ear" + s] = nrm(np.array([f, 0, 0.1]))
        for b in ("thigh", "shin", "hock", "hoof", "scap", "upper", "fore", "cannon", "toe"):
            dirs[b + s] = np.array([0, -1.0, -0.1])
    for b in ("tail1", "tail2", "tail3"):
        dirs[b] = np.array([0, -1.0, -0.2])
    dirs.update(spec.get("flow", {}))
    D = np.stack([nrm(np.array(dirs[b], float)) for b in NAMES])
    g = ctx.W @ D + np.array([0, -0.45, 0]) * (1 - np.abs(ctx.N[:, 1:2]))
    g = g - ctx.N * np.einsum("ij,ij->i", g, ctx.N)[:, None]
    bad = np.linalg.norm(g, axis=1) < 1e-4
    g[bad] = np.cross(ctx.N[bad], [1, 0, 0])
    return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)


def strokes(P, N, G, size, length, width, seed=5):
    """Short brush strokes scattered over the surface, each lying along the
    hair. Returns per texel: covered, along (0 root .. 1 tip), across
    (-1..1), and a random value per stroke."""
    B = np.cross(N, G)
    n = len(P)
    best = np.full(n, -1.0)
    along = np.zeros(n)
    across = np.zeros(n)
    tone = np.zeros(n)
    base = np.floor(P / size).astype(np.int64)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                c = base + [dx, dy, dz]
                j = np.stack([h3(c[:, 0], c[:, 1], c[:, 2], seed + k) for k in range(5)], 1)
                Q = (c + j[:, :3]) * size
                d = P - Q
                a = np.einsum("ij,ij->i", d, G) / length + 0.3
                b = np.einsum("ij,ij->i", d, B)
                h = np.einsum("ij,ij->i", d, N)
                # tapered to the tip, a rounded root
                wd = width * (1 - 0.75 * np.clip(a, 0, 1)) * np.where(a < 0.12, np.sqrt(np.clip(a / 0.12, 0, 1)), 1)
                u = b / np.maximum(wd, 1e-6)
                inside = (a >= 0) & (a <= 1) & (np.abs(u) < 1) & (np.abs(h) < size * 1.2)
                pri = j[:, 3]
                take = inside & (pri > best)
                best[take] = pri[take]
                along[take] = a[take]
                across[take] = u[take]
                tone[take] = j[take, 4] * 2 - 1
    return best >= 0, along, across, tone


def locks(P, N, size, seed=9):
    """Wool in locks: the nearest of jittered cell centres. Returns per
    texel the direction out from the lock's middle in the surface, the
    distance as 0 middle .. 1 rim, and a random value per lock."""
    n = len(P)
    d1 = np.full(n, 1e9)
    d2 = np.full(n, 1e9)
    out = np.zeros((n, 3))
    tone = np.zeros(n)
    base = np.floor(P / size).astype(np.int64)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                c = base + [dx, dy, dz]
                j = np.stack([h3(c[:, 0], c[:, 1], c[:, 2], seed + k) for k in range(4)], 1)
                d = P - (c + j[:, :3]) * size
                d = d - N * np.einsum("ij,ij->i", d, N)[:, None]
                r = np.linalg.norm(d, axis=1)
                near = r < d1
                d2 = np.where(near, d1, np.minimum(d2, r))
                d1 = np.where(near, r, d1)
                out[near] = d[near]
                tone[near] = j[near, 3] * 2 - 1
    rim = np.clip(d1 / np.maximum(0.5 * (d1 + d2), 1e-9), 0, 1)
    out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-9)
    return out, rim, tone


STRIP = 64


def tuft_strip(spec, S):
    """Four painted tufts along the bottom of the cell for the cards: strands
    from the root up, alpha in the mask channel."""
    colours = spec.get("tufts", [((0.5, 0.45, 0.4), (0.7, 0.65, 0.6))] * 4)
    rgb = np.zeros((STRIP, S, 3), np.float32)
    a = np.zeros((STRIP, S), np.float32)
    rng = np.random.default_rng(11)
    w = S // 4
    ys, xs = np.mgrid[0:STRIP, 0:w]
    for k, (root, tip) in enumerate(colours):
        root, tip = np.array(root), np.array(tip)
        v = 1 - (ys + 0.5) / STRIP
        u = (xs + 0.5) / w
        for _ in range(46):
            x0 = rng.uniform(0.1, 0.9)
            # strands near the edge are shorter: the tuft comes to a point
            reach = rng.uniform(0.55, 1.0) * (1 - 0.45 * abs(x0 - 0.5) * 2)
            lean = rng.uniform(-0.15, 0.15)
            tone = rng.uniform(0.8, 1.18)
            cx = x0 + lean * v * v + (0.5 - x0) * 0.45 * v
            width = rng.uniform(0.018, 0.032) * (1 - v / reach) + 0.004
            m = (np.abs(u - cx) < width) & (v < reach)
            col = (root * (1 - v[..., None]) + tip * v[..., None]) * tone
            sl = rgb[:, k * w : (k + 1) * w]
            sl[m] = col[m]
            a[:, k * w : (k + 1) * w][m] = 1
        # a dense base where the strands spring from the hide
        base = (v < 0.25) & (np.abs(u - 0.5) < 0.38 * (1 - v * 2))
        rgb[:, k * w : (k + 1) * w][base & (a[:, k * w : (k + 1) * w] < 1)] = root
        a[:, k * w : (k + 1) * w][base] = 1
    return rgb, a


def finish(name, spec, body, V, F, W, tag, N, out, bones, cards=None):
    S = spec.get("texture", SIZE)
    is_card = np.isin(tag[F[:, 0]], (5, 8))
    Fb = F[~is_card]
    vmap, F2, uv = M.unwrap(V, Fb, S, spec.get("padding", 3))
    # body charts above the strip of tufts
    uv = uv.copy()
    uv[:, 1] = STRIP / S + uv[:, 1] * (1 - STRIP / S)
    if is_card.any():
        cv = np.unique(F[is_card])
        remap = -np.ones(len(V), int)
        remap[cv] = len(vmap) + np.arange(len(cv))
        w = S // 4
        cu = np.stack([(cards[cv, 2] * w + 3 + cards[cv, 0] * (w - 6)) / S, (2 + cards[cv, 1] * (STRIP - 4)) / S], 1)
        vmap = np.concatenate([vmap, cv])
        uv = np.vstack([uv, cu])
        F2 = np.vstack([F2, remap[F[is_card]]])
    V2, W2, T2, N2 = V[vmap], W[vmap], tag[vmap], N[vmap]
    print(name, "unwrapped", len(V2), "vertices", len(F2), "tris")
    body_faces = ~np.isin(T2[F2[:, 0]], (5, 8))
    idx = np.where(body_faces)[0]
    tid, bary = rasterise(uv, F2[idx], S)
    tid = np.where(tid >= 0, idx[np.maximum(tid, 0)], -1)
    mask = tid >= 0
    ti = tid[mask]
    bw = bary[mask]
    tri = F2[ti]

    def lerp(A):
        return np.einsum("ij,ijk->ik", bw, A[tri])

    P = lerp(V2)
    Nl = lerp(N2)
    Nl /= np.linalg.norm(Nl, axis=1, keepdims=True)
    Wt = lerp(W2)
    tg = T2[tri[:, 0]]
    # the true surface normal from the volumes where they are
    Nh = Nl.copy()
    hide = tg == 0
    Nh[hide] = body.gradient(P[hide])
    ctx = Ctx(P, Nh, Wt, tg, spec)
    G = flow(ctx, spec)
    colour, alpha, fur = spec["paint"](ctx)
    # strokes: lighter tips, darker gaps, each a little different
    size = fur.get("size", 0.02)
    cov, a, u, tone = strokes(P, Nh, G, size, size * fur.get("length", 2.2), size * fur.get("width", 0.42))
    k = fur.get("strength", 1.0) * fur.get("where", np.ones(len(P)))
    shade = np.where(cov, 1 + 0.07 * tone + 0.07 * (a - 0.5) - 0.1 * np.abs(u) ** 3, 0.86)
    colour = colour * (1 + (shade - 1) * k)[:, None]
    # normals: the strand is rounded across and lies down towards its tip
    B = np.cross(Nh, G)
    tilt = np.where(cov, -0.45 * u, 0)[:, None] * B + np.where(cov, 0.22 - 0.3 * a, 0)[:, None] * G
    Nf = Nh + tilt * k[:, None] * fur.get("relief", 1.0)
    if "curls" in fur:
        # each lock a little dome, a twist of light strands, dark between
        wk = fur["curls"]
        R, rim, lt = locks(P, Nh, fur.get("lock", 0.03))
        twist = np.sin(rim * 9 + lt * 3 + np.arctan2(np.einsum("ij,ij->i", R, B), np.einsum("ij,ij->i", R, G)) * 2)
        ls = 1 + 0.08 * lt + 0.05 * twist * (1 - rim) - 0.26 * rim**3
        if "clump" in fur:
            # the locks gather in bigger irregular tufts: each its own shade,
            # parted by dark creases; the curls inside them quieter
            ls = 1 + (ls - 1) * 0.6
            warp = np.stack([fbm(P, 16.0, 2, 21 + i) for i in range(3)], 1) - 0.5
            Rc, rc, tc = locks(P + warp * fur["clump"] * 1.2, Nh, fur["clump"], seed=17)
            ls = ls * (1 + 0.09 * tc - 0.34 * rc**2.2)
            colour = colour + (tc * wk)[:, None] * np.array([0.025, 0.012, -0.03])
            Nf = Nf + Rc * (0.9 * rc**1.5 * wk)[:, None]
        colour = colour * (1 + (ls - 1) * wk)[:, None]
        Nf = Nf + (R * (0.75 * rim**1.5)[:, None] + B * (0.12 * twist)[:, None]) * wk[:, None]
    Nf /= np.linalg.norm(Nf, axis=1, keepdims=True)
    gu, gv = cotangents(V2, F2, uv)
    Tu, Tv = gu[ti], gv[ti]
    sc = 1 / np.sqrt(np.maximum(np.einsum("ij,ij->i", Tu, Tu), np.einsum("ij,ij->i", Tv, Tv)))
    Tu = Tu * sc[:, None]
    Tv = Tv * sc[:, None]
    # solve Tu*x + Tv*y + Nl*z = Nf
    Mx = np.stack([Tu, Tv, Nl], 2)
    enc = np.linalg.solve(Mx + np.eye(3) * 1e-6, Nf[..., None])[..., 0]
    enc /= np.linalg.norm(enc, axis=1, keepdims=True)
    img = np.zeros((S, S, 4), np.float32)
    img[mask, :3] = colour
    img[mask, 3] = alpha
    nmap = np.zeros((S, S, 3), np.float32)
    nmap[mask] = enc * 0.5 + 0.5
    img = dilate(img, mask, S)
    # the young ones' stripes or spots, shown below a size per beast
    marks = np.zeros((S, S), np.float32)
    if "marks" in fur:
        marks[mask] = np.clip(fur["marks"], 0, 1)
        marks = dilate(marks[..., None], mask, S)[..., 0]
    Image.fromarray((marks * 255 + 0.5).astype(np.uint8), "L").save(f"{out}/{name}_m.png")
    nmap = dilate(nmap, mask, S)
    trgb, ta = tuft_strip(spec, S)
    img[S - STRIP :, :, :3] = trgb
    img[S - STRIP :, :, 3] = ta
    nmap[S - STRIP :] = [0.5, 0.5, 1.0]
    Image.fromarray((np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA").save(f"{out}/{name}.png")
    Image.fromarray((np.clip(nmap, 0, 1) * 255 + 0.5).astype(np.uint8), "RGB").save(f"{out}/{name}_n.png")
    joints, weights = M.top4(W2)
    np.savez(f"{out}/{name}.npz", V=V2, N=N2, uv=uv, F=F2, joints=joints, weights=weights, tag=T2,
             bones=np.array([str(bones)]))
    # a preview with the texture sampled at the vertices
    px = np.clip((uv[:, 0] * S).astype(int), 0, S - 1)
    py = np.clip(((1 - uv[:, 1]) * S).astype(int), 0, S - 1)
    import preview

    preview.sheet(f"{out}/{name}-paint.png", V2, F2, img[py, px, :3] ** 2.2, N2)
