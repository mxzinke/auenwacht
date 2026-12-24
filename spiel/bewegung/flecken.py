"""Paints the ox as a red pied one: white face, belly, socks and big patches, laid over the body and not over the sheet.
Works on vorlage/hof.png and leaves alone what is already white:  ~/.cache/auenwacht-py/bin/python flecken.py"""

from pathlib import Path

import numpy as np
from PIL import Image

ORT = Path(__file__).parent / "vorlage"
d = np.load(ORT / "tiere.npz")
bild = np.asarray(Image.open(ORT / "hof.png")).astype(float).copy()
hoch, breit = bild.shape[:2]
ecken = d["ochse_0"].reshape(-1, 3)
p, uv = d["ochse_p"].astype(float), d["ochse_uv"] / 65535.0
uv = np.column_stack([uv[:, 0] * breit, (1 - uv[:, 1]) * hoch])
ort = np.full((hoch, breit, 3), np.nan)
for t in ecken:
    q = uv[t]
    lo, hi = np.floor(q.min(0) - 2).astype(int), np.ceil(q.max(0) + 2).astype(int)
    if (hi - lo).max() > 400:
        continue
    x, y = np.meshgrid(np.arange(max(lo[0], 0), min(hi[0], breit - 1) + 1), np.arange(max(lo[1], 0), min(hi[1], hoch - 1) + 1))
    e = np.array([q[1] - q[0], q[2] - q[0]]).T
    if abs(np.linalg.det(e)) < 1e-6:
        continue
    b = np.linalg.solve(e, np.stack([x + 0.5 - q[0, 0], y + 0.5 - q[0, 1]]).reshape(2, -1))
    # A little over the edge, so that no seam shows.
    rand = 2.5 / np.sqrt(abs(np.linalg.det(e)))
    ok = (b[0] > -rand) & (b[1] > -rand) & (b.sum(0) < 1 + rand)
    w = np.stack([1 - b.sum(0), b[0], b[1]], 1)[ok]
    ort[y.ravel()[ok], x.ravel()[ok]] = w @ p[t]
da = np.isfinite(ort[..., 0])
o = np.nan_to_num(ort)
mitte = p[ecken.ravel()]
print("x", mitte[:, 0].min(), mitte[:, 0].max(), "y", mitte[:, 1].min(), mitte[:, 1].max(), "z", mitte[:, 2].min(), mitte[:, 2].max())
kopf = d["ochse_ort"][7]
print("Kopf", kopf, [str(n) for n in d["ochse_namen"]])


def welle(q, s):
    z = np.random.default_rng(s)
    f = 0
    for k, a in ((3.1, 1.0), (5.7, 0.5), (13.0, 0.16)):
        for _ in range(4):
            r = z.normal(size=3)
            f = f + a * np.sin(q @ (r / np.linalg.norm(r)) * k + z.uniform(0, 6.28))
    return f / 3.2


h = mitte[:, 1].max()
n = welle(o, 5)
weiss = np.maximum.reduce([
    (n - 0.30) * 5,
    # Blaze down the forehead and the muzzle.
    (0.062 + 0.012 * n - abs(o[..., 0])) * 40 * (o[..., 2] > kopf[2] + 0.04) * (o[..., 1] > 0.62 * h),
    # Belly and socks.
    (0.50 * h + 0.035 * n - o[..., 1]) * 30 * (abs(o[..., 0]) < 0.17) * (o[..., 1] > 0.38 * h),
    (0.26 * h + 0.04 * n - o[..., 1]) * 30,
])
weiss = np.clip(weiss, 0, 1) * da
rgb = bild[..., :3]
rot = np.clip((rgb[..., 0] - rgb[..., 2] * 1.6 - 12) / 30, 0, 1)
hell = rgb @ [0.4, 0.45, 0.15]
neu = np.stack([hell / 75 * c for c in (222, 208, 182)], -1).clip(0, 248)
m = (weiss * rot)[..., None]
bild[..., :3] = rgb + (neu - rgb) * m
Image.fromarray(bild.round().astype("B")).save(ORT / "hof.png")
print("gefleckt", round(float((m[..., 0] > 0.5).sum() / max(1, da.sum())), 2))
