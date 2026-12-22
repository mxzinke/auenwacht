"""Painting the atlas from rasterised positions, normals and slots.

Colours are kept warm and slightly broken, like gouache over a base tone.
Cloth, linen, hose and hair are painted in light neutral values; the game
multiplies them with each person's dyes (madder, woad, walnut, weld or
undyed wool). Skin carries its own colour and is only shaded per person.
"""

import numpy as np


def _hash(ix, iy, iz, seed):
    h = (ix * 73856093) ^ (iy * 19349663) ^ (iz * 83492791) ^ (seed * 2654435761)
    h = (h ^ (h >> 13)) * 1274126177
    h = h ^ (h >> 16)
    return (h & 0xFFFFFF).astype(np.float64) / 0xFFFFFF


def noise(P, freq, seed=0):
    """Smooth value noise in [0,1]."""
    Q = P * freq
    i = np.floor(Q).astype(np.int64)
    f = Q - i
    f = f * f * (3 - 2 * f)
    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = (f[..., 0] if dx else 1 - f[..., 0]) * (f[..., 1] if dy else 1 - f[..., 1]) * (f[..., 2] if dz else 1 - f[..., 2])
                out = out + w * _hash(i[..., 0] + dx, i[..., 1] + dy, i[..., 2] + dz, seed)
    return out


def fbm(P, freq, octaves=4, seed=0):
    total, amp, norm = 0, 1, 0
    for o in range(octaves):
        total = total + amp * noise(P, freq * 2**o, seed + o * 17)
        norm += amp
        amp *= 0.5
    return total / norm


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def blob(P, c, r):
    d = np.linalg.norm(P - c, axis=-1) / r
    return np.exp(-d * d)


def mix(a, b, t):
    t = np.asarray(t)[..., None] if np.ndim(t) == np.ndim(a) - 1 else t
    return a * (1 - t) + b * t


def skin(P, N, L, male, seed=1):
    """Skin with blood: red cheeks, nose and ears, cooler under the eyes and
    on a shaved jaw, lighter palms. L holds facial landmarks."""
    base = np.array([0.80, 0.58, 0.45])
    c = np.broadcast_to(base, P.shape).copy()
    mott = fbm(P, 140, 3, seed) - 0.5
    c *= 1 + mott[..., None] * np.array([0.10, 0.12, 0.12])
    red = np.array([0.80, 0.42, 0.36])
    flush = (
        0.55 * blob(P, L['cheek_l'], 0.022)
        + 0.55 * blob(P, L['cheek_r'], 0.022)
        + 0.15 * blob(P, L['nose'], 0.012)
        + 0.6 * blob(P, L['ear_l'], 0.02)
        + 0.6 * blob(P, L['ear_r'], 0.02)
        + 0.35 * blob(P, L['chin'], 0.016)
    )
    for k in ('knuckles_l', 'knuckles_r'):
        flush += 0.45 * blob(P, L[k], 0.02)
    flush = np.clip(flush * (0.8 + 0.4 * fbm(P, 60, 2, seed + 3)), 0, 1)
    c = mix(c, red, flush * 0.45)
    # Lips: a soft, darker rose.
    lips = blob(P * np.array([1, 2.2, 3.2]), L['mouth'] * np.array([1, 2.2, 3.2]), 0.022)
    lips = smoothstep(0.35, 0.8, lips)
    c = mix(c, np.array([0.62, 0.30, 0.28]), lips * 0.75)
    # Eye sockets and lids: cooler and darker, lashes as a dark rim.
    for k in ('eye_l', 'eye_r'):
        d = np.linalg.norm((P - L[k]) * np.array([1, 0.8, 1.5]), axis=-1)
        socket = np.exp(-(d / 0.02) ** 2)
        c = mix(c, c * np.array([0.72, 0.62, 0.66]), socket * 0.6)
        rim = np.exp(-(((d - L['eye_radius'] * 1.08) / 0.0025) ** 2)) * (P[..., 2] > L[k][2] - 0.002)
        c = mix(c, np.array([0.18, 0.11, 0.09]), rim * 0.75)
    # Brows.
    for k in ('brow_l', 'brow_r'):
        rel = (P - L[k]) * np.array([1 / 0.024, 1 / 0.03, 1 / (0.005 if not male else 0.0065)])
        rel[..., 2] -= 0.35 * (rel[..., 0] * np.sign(L[k][0])) ** 2 * 0.2
        brow = np.exp(-np.sum(rel**2, -1))
        hairs = 0.6 + 0.4 * fbm(P * np.array([600, 600, 2000]), 1, 2, seed + 9)
        c = mix(c, np.array([0.22, 0.14, 0.09]), np.clip(brow * hairs * 1.2, 0, 0.9))
    if male:
        jaw = L['jaw_mask']
        c = mix(c, c * np.array([0.62, 0.56, 0.52]), jaw * (0.4 + 0.25 * fbm(P, 300, 2, seed + 13)))
    # Light palms and nails.
    for k in ('palm_l', 'palm_r'):
        c = mix(c, c * np.array([1.08, 1.04, 1.02]), blob(P, L[k], 0.03) * 0.6)
    return np.clip(c, 0, 1)


def cloth(P, N, hem, rim, kind, seed=0, patches=()):
    """Neutral wool: fulled, slightly felted, lighter fibres, seams at the
    rim, dust and mud at the hem, worn spots at elbows and knees."""
    v = 0.86 + 0.07 * (fbm(P, 45, 3, seed) - 0.5) + 0.05 * (noise(P, 400, seed + 5) - 0.5)
    # long folds catch dirt in their hollows; slubs in the yarn
    slub = smoothstep(0.62, 0.9, noise(P * np.array([1, 1, 0.3]), 260, seed + 7))
    v = v + 0.05 * slub
    c = np.stack([v, v * 0.985, v * 0.955], -1)
    dirt = smoothstep(0.16, 0.0, hem) * (0.55 + 0.45 * fbm(P, 50, 3, seed + 11))
    c = mix(c, c * np.array([0.62, 0.55, 0.45]), np.clip(dirt, 0, 1) * 0.8)
    seam = smoothstep(0.012, 0.0, rim)
    c = c * (1 - 0.22 * seam[..., None])
    for centre, radius in patches:
        d = np.abs(P - centre) / radius
        inside = (d.max(-1) < 1).astype(float)
        edge = ((d.max(-1) > 0.86) & (d.max(-1) < 1)).astype(float)
        c = mix(c, c * np.array([1.07, 1.04, 0.98]), inside * 0.9)
        stitch = (noise(P, 700, seed + 31) > 0.45).astype(float)
        c = mix(c, c * 0.62, edge * stitch)
    return np.clip(c, 0, 1)


def linen(P, N, rim, seed=0):
    v = 0.92 + 0.05 * (fbm(P, 70, 3, seed) - 0.5)
    weave = 0.03 * (np.sin(P[..., 0] * 2600) * np.sin(P[..., 2] * 2600))
    v = v + weave
    c = np.stack([v, v * 0.975, v * 0.93], -1)
    c *= 1 - 0.12 * smoothstep(0.01, 0, rim)[..., None]
    return np.clip(c, 0, 1)


def leather(P, N, seed=0):
    v = 0.5 + 0.18 * (fbm(P, 90, 4, seed) - 0.5)
    scuff = smoothstep(0.6, 0.85, fbm(P, 30, 3, seed + 3))
    v = v + 0.15 * scuff
    return np.clip(np.stack([v * 0.98, v * 0.78, v * 0.6], -1), 0, 1)


def hose(P, N, seed=0):
    v = 0.8 + 0.06 * (fbm(P, 80, 3, seed) - 0.5) + 0.03 * np.sin(P[..., 2] * 900 + 3 * noise(P, 40, seed))
    return np.clip(np.stack([v, v * 0.98, v * 0.95], -1), 0, 1)


def hair(P, N, rim, crown, seed=0, coarse=1.0):
    """Strands run away from the crown in locks: stripes in the azimuth
    around the crown, broken by clumps, dark between the locks."""
    d = P - crown
    r = np.linalg.norm(d, axis=-1)
    az = np.arctan2(d[..., 0], -d[..., 1])
    el = np.arctan2(-d[..., 2], np.hypot(d[..., 0], d[..., 1]))
    warp = 0.3 * (noise(P, 25, seed) - 0.5)
    a = az + warp
    k = 30 / (2 * np.pi) / coarse
    q = np.stack([np.cos(a) * k, np.sin(a) * k, (el + r * 2) * k * 0.15], -1)
    locks = fbm(q, 1.0, 2, seed + 1)
    fine = noise(q * np.array([2.6, 2.6, 1.0]), 1.0, seed + 6)
    v = 0.5 + 0.22 * (locks - 0.5) + 0.08 * (fine - 0.5)
    c = np.stack([v, v * 0.93, v * 0.84], -1)
    # strands thin out at the rim and towards the tips of cards
    gaps = 0.5 + 0.5 * np.sin(a * 140 / coarse + 6 * noise(P, 90, seed + 3))
    ragged = rim - 0.010 * gaps - 0.004 * noise(P, 300, seed + 4)
    alpha = smoothstep(-0.006, 0.004, ragged)
    return np.clip(c, 0, 1), alpha


def eye(P, centre, radius):
    """Sclera, iris and pupil, seen from the front (-y). The sclera is never
    white, and the upper lid shades the top of the ball."""
    rel = (P - centre) / radius
    r = np.hypot(rel[..., 0], rel[..., 2] + 0.06)
    front = -rel[..., 1] > 0
    sclera = np.array([0.74, 0.69, 0.64])
    iris = np.array([0.36, 0.27, 0.18])
    c = np.broadcast_to(sclera, P.shape).copy()
    inside = ((r < 0.52) & front).astype(float)
    c = mix(c, iris * (0.7 + 0.5 * np.clip(r / 0.52, 0, 1))[..., None], inside)
    c = mix(c, iris * 0.45, (((r > 0.47) & (r < 0.53)) & front).astype(float) * 0.7)
    c = mix(c, np.array([0.03, 0.025, 0.025]), ((r < 0.21) & front).astype(float))
    shade = smoothstep(-0.1, 0.75, rel[..., 2])
    c = c * (1 - 0.6 * shade[..., None])
    corner = smoothstep(0.55, 0.95, np.abs(rel[..., 0]))
    c = c * (1 - 0.3 * corner[..., None])
    return c
