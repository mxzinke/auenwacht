"""A quick offline look at a mesh: orthographic views, lit, optionally
textured. Only for working on the shapes; the game is the real test."""

import numpy as np
from PIL import Image


def view(V, F, C, yaw, pitch, size, scale, centre, N=None):
    cy, sy = np.cos(yaw), np.sin(yaw)
    cp, sp = np.cos(pitch), np.sin(pitch)
    Ry = np.array([[cy, 0, -sy], [0, 1, 0], [sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    R = Rx @ Ry
    P = (V - centre) @ R.T
    w, h = size
    X = P[:, 0] * scale + w / 2
    Y = -P[:, 1] * scale + h / 2
    Z = P[:, 2]
    if N is None:
        n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
        N = np.zeros_like(V)
        for i in range(3):
            np.add.at(N, F[:, i], n)
        N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)
    Nv = N @ R.T
    light = np.array([-0.45, 0.7, 0.55])
    light /= np.linalg.norm(light)
    sh = 0.35 + 0.65 * np.clip(Nv @ light, 0, 1) + 0.12 * np.clip(Nv[:, 1], 0, 1)
    img = np.full((h, w, 3), 0.82)
    zb = np.full((h, w), -1e9)
    for a, b, c in F:
        xs = np.array([X[a], X[b], X[c]])
        ys = np.array([Y[a], Y[b], Y[c]])
        x0, x1 = int(max(0, xs.min())), int(min(w - 1, xs.max() + 1))
        y0, y1 = int(max(0, ys.min())), int(min(h - 1, ys.max() + 1))
        if x1 < x0 or y1 < y0:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        d = (ys[1] - ys[2]) * (xs[0] - xs[2]) + (xs[2] - xs[1]) * (ys[0] - ys[2])
        if abs(d) < 1e-9:
            continue
        w0 = ((ys[1] - ys[2]) * (gx - xs[2]) + (xs[2] - xs[1]) * (gy - ys[2])) / d
        w1 = ((ys[2] - ys[0]) * (gx - xs[2]) + (xs[0] - xs[2]) * (gy - ys[2])) / d
        w2 = 1 - w0 - w1
        m = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        if not m.any():
            continue
        z = w0 * Z[a] + w1 * Z[b] + w2 * Z[c]
        sub = zb[y0 : y1 + 1, x0 : x1 + 1]
        m &= z > sub
        if not m.any():
            continue
        sub[m] = z[m]
        col = (w0[..., None] * C[a] * sh[a] + w1[..., None] * C[b] * sh[b] + w2[..., None] * C[c] * sh[c])
        img[y0 : y1 + 1, x0 : x1 + 1][m] = col[m]
    return img


def sheet(path, V, F, C=None, N=None, views=((1.5708, 0), (0.6, 0.25), (-0.5, 0.15), (3.1416, 0.1), (2.4, 0.3)),
          size=(520, 420), zoom=None, centre=None):
    if C is None:
        C = np.full((len(V), 3), 0.8)
    lo, hi = V.min(0), V.max(0)
    centre = (lo + hi) / 2 if centre is None else np.asarray(centre)
    scale = zoom or 0.9 * min(size) / np.max(hi - lo)
    imgs = [view(V, F, C, y, p, size, scale, centre, N) for y, p in views]
    out = np.concatenate(imgs, 1)
    Image.fromarray((np.clip(out, 0, 1) ** (1 / 1.6) * 255).astype(np.uint8)).save(path)
