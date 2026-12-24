"""Paints godot/natur/eis.png, the ice of the lake, tileable:  python3 landschaft/eis.py
Red: cracks, light where ice has broken and healed. Green: a number for every floe.
Blue: bubbles frozen in one above the other. Alpha: distance to the nearest edge of a floe."""
from pathlib import Path

import numpy as np
from PIL import Image

N = 1024
z = np.random.default_rng(40712)
y, x = np.mgrid[0:N, 0:N].astype(np.float32)
fx, fy = np.fft.fftfreq(N) * N, (np.fft.fftfreq(N) * N)[:, None]
frq = np.hypot(fx, fy)


def feld(von, bis, steil=1.6):
    w = np.fft.fft2(z.standard_normal((N, N)))
    f = np.where((frq >= von * .5) & (frq <= bis * 2), np.maximum(frq, 1) ** -steil, 0) * np.exp(-(frq / bis) ** 2)
    a = np.fft.ifft2(w * f).real
    return (a / a.std()).astype(np.float32)


def stufe(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def zellen(n, unruhe, krumm, saat):
    """Distance to the edge between the two nearest points in pixels, and the number of the nearest."""
    r = np.random.default_rng(saat)
    p = r.uniform(-unruhe, unruhe, (n, n, 2)) + .5
    nummer = r.permutation(n * n).reshape(n, n) / (n * n - 1)
    u, v = (x + krumm * feld(3, 26, 1.5)) * n / N, (y + krumm * feld(3, 26, 1.5)) * n / N
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    d, wer, ort = [], [], []
    for b in range(-2, 3):
        for a in range(-2, 3):
            q = p[(j + b) % n, (i + a) % n]
            px, py = i + a + q[..., 0], j + b + q[..., 1]
            d.append(np.hypot(u - px, v - py))
            wer.append(nummer[(j + b) % n, (i + a) % n])
            ort.append(np.stack([px, py], -1))
    d, wer, ort = np.array(d), np.array(wer), np.array(ort)
    k = d.argmin(0)[None]
    ich, hier = np.take_along_axis(wer, k, 0)[0], np.take_along_axis(ort, k[..., None], 0)[0]
    rand = np.full((N, N), 99.)
    for q in ort:
        l = np.linalg.norm(q - hier, axis=-1)
        m = (q + hier) / 2
        s = ((m[..., 0] - u) * (q[..., 0] - hier[..., 0]) + (m[..., 1] - v) * (q[..., 1] - hier[..., 1])) / np.maximum(l, 1e-6)
        rand = np.where(l > 1e-6, np.minimum(rand, s), rand)
    return np.maximum(rand, 0) * N / n, ich


schollen, nummer = zellen(7, .38, 7, 5)
# Long cracks that end somewhere, finer ones between them, and white bruises where they meet.
risse = np.exp(-(schollen / 1.5) ** 2) * stufe(-.5, .5, feld(2, 9, 1.2))
hof = np.exp(-schollen / 9) * stufe(.2, 1.6, feld(3, 14, 1.2)) * .42
for n, breit, stark, ab, saat in [(4, 2.2, .95, -.1, 8), (15, 1.05, .62, .35, 13), (31, .85, .38, .8, 21)]:
    r, _ = zellen(n, .42, 11 if n < 10 else 4, saat)
    risse = np.maximum(risse, stark * np.exp(-(r / breit) ** 2) * stufe(ab, ab + .8, feld(2, 12, 1.2)))
    if n < 10:
        hof = np.maximum(hof, .34 * np.exp(-r / 7) * stufe(0, 1.2, feld(4, 18, 1.1)))
risse = np.clip(np.maximum(risse, hof * (.75 + .25 * feld(40, 200, .6))), 0, 1)
# Bubbles rise in columns: discs of many sizes, crowded together, each with a bright rim.
blasen = np.zeros((N, N), np.float32)
for _ in range(46):
    mx, my, weit = *z.uniform(0, N, 2), z.uniform(14, 62)
    for _ in range(int(z.uniform(8, 34))):
        w, l = z.uniform(0, 2 * np.pi), weit * z.uniform(0, 1) ** .8
        r, hell = z.uniform(1.6, 3.2) + 5.6 * z.uniform(0, 1) ** 5, z.uniform(.45, 1)
        cx, cy = mx + l * np.cos(w), my + l * np.sin(w)
        g = int(r + 4)
        ix, iy = np.arange(int(cx) - g, int(cx) + g + 1), np.arange(int(cy) - g, int(cy) + g + 1)
        d = np.hypot(ix[None] - cx, (iy[:, None] - cy) * z.uniform(1, 1.25))
        scheibe = (1 - stufe(r - .9, r + .9, d)) * (.42 + .58 * stufe(r * .35, r, d)) * hell
        f = np.ix_(iy % N, ix % N)
        blasen[f] = np.maximum(blasen[f], scheibe)
aus = np.dstack([risse, nummer, blasen, np.clip(schollen / 40, 0, 1)])
Image.fromarray((np.clip(aus, 0, 1) * 255 + .5).astype(np.uint8), "RGBA").save(Path(__file__).resolve().parents[1] / "godot/natur/eis.png")
