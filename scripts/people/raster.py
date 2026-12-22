"""Rasterise per-vertex attributes of a triangle mesh into UV space."""

import numpy as np


def rasterise(uv, tris, attrs, size, pad=3):
    """uv: (n,2) per corner-vertex, tris: (m,3) indices into uv and attrs.
    attrs: (n,k). Returns (size,size,k) image and a coverage mask. Texel
    centres are sampled; islands are padded afterwards by dilation."""
    k = attrs.shape[1]
    img = np.zeros((size, size, k), dtype=np.float32)
    mask = np.zeros((size, size), dtype=bool)
    tri_id = -np.ones((size, size), dtype=np.int32)
    P = uv * size - 0.5
    for t, (a, b, c) in enumerate(tris):
        pa, pb, pc = P[a], P[b], P[c]
        x0 = int(max(0, np.floor(min(pa[0], pb[0], pc[0]))))
        x1 = int(min(size - 1, np.ceil(max(pa[0], pb[0], pc[0]))))
        y0 = int(max(0, np.floor(min(pa[1], pb[1], pc[1]))))
        y1 = int(min(size - 1, np.ceil(max(pa[1], pb[1], pc[1]))))
        if x1 < x0 or y1 < y0:
            continue
        xs, ys = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        d = (pb[1] - pc[1]) * (pa[0] - pc[0]) + (pc[0] - pb[0]) * (pa[1] - pc[1])
        if abs(d) < 1e-12:
            continue
        w0 = ((pb[1] - pc[1]) * (xs - pc[0]) + (pc[0] - pb[0]) * (ys - pc[1])) / d
        w1 = ((pc[1] - pa[1]) * (xs - pc[0]) + (pa[0] - pc[0]) * (ys - pc[1])) / d
        w2 = 1 - w0 - w1
        e = -0.02
        inside = (w0 >= e) & (w1 >= e) & (w2 >= e)
        if not inside.any():
            continue
        yy, xx = ys[inside], xs[inside]
        v = w0[inside, None] * attrs[a] + w1[inside, None] * attrs[b] + w2[inside, None] * attrs[c]
        img[yy, xx] = v
        mask[yy, xx] = True
        tri_id[yy, xx] = t
    return img, mask, tri_id


def dilate(img, mask, rounds=4):
    img = img.copy()
    mask = mask.copy()
    for _ in range(rounds):
        acc = np.zeros_like(img)
        cnt = np.zeros(mask.shape, dtype=np.float32)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)):
            m = np.roll(np.roll(mask, dy, 0), dx, 1)
            v = np.roll(np.roll(img, dy, 0), dx, 1)
            acc += v * m[..., None]
            cnt += m
        grow = (~mask) & (cnt > 0)
        img[grow] = acc[grow] / cnt[grow, None]
        mask = mask | grow
    return img, mask
