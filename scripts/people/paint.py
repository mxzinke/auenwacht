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


def skin(P, N, L, male, seed=1, split=False):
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
        c = mix(c, c * np.array([0.86, 0.8, 0.82]), socket * 0.1)
        rim = np.exp(-(((d - L['eye_radius'] * 1.06) / 0.0018) ** 2)) * (P[..., 2] > L[k][2] + 0.001)
        c = mix(c, np.array([0.22, 0.13, 0.1]), rim * 0.22)
    # Brows.
    for k in ('brow_l', 'brow_r'):
        rel = (P - L[k]) * np.array([1 / 0.024, 1 / 0.03, 1 / (0.005 if not male else 0.0065)])
        # nearly level, the inner end not drawn down: a friendly face
        rel[..., 2] += 0.03 * (rel[..., 0] * np.sign(L[k][0]))
        brow = np.exp(-np.sum(rel**2, -1))
        hairs = 0.6 + 0.4 * fbm(P * np.array([600, 600, 2000]), 1, 2, seed + 9)
        c = mix(c, np.array([0.3, 0.2, 0.13]), np.clip(brow * hairs * 0.95, 0, 0.75))
    stubble = np.zeros(P.shape[:-1])
    if male:
        # the shaved jaw; with split it is returned apart, so the game can
        # leave it off for boys
        stubble = L['jaw_mask'] * (0.4 + 0.25 * fbm(P, 300, 2, seed + 13))
        if not split:
            c = mix(c, c * np.array([0.62, 0.56, 0.52]), stubble)
    # Light palms and nails.
    for k in ('palm_l', 'palm_r'):
        c = mix(c, c * np.array([1.08, 1.04, 1.02]), blob(P, L[k], 0.03) * 0.6)
    return (np.clip(c, 0, 1), stubble) if split else np.clip(c, 0, 1)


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


def hair(P, rim, crown, seed=0, coarse=1.0, beard=False):
    """Painted hair: coarse locks running away from the crown (for a beard
    downwards from the nose), dark gaps between them, lighter strand tips.
    Returns colour and coverage; coverage below 1 near the rim lets the
    game blend the hair dye into the skin tone instead of cutting it."""
    d = P - crown
    if beard:
        # strands hang down; locks follow the angle round the chin
        az = np.arctan2(d[..., 0], -d[..., 1]) * 1.6
        el = -d[..., 2] * 9
    else:
        az = np.arctan2(d[..., 0], -d[..., 1])
        el = np.arctan2(-d[..., 2], np.hypot(d[..., 0], d[..., 1]))
    warp = 0.35 * (noise(P, 22, seed) - 0.5)
    a = az + warp
    k = 7 / coarse
    q = np.stack([np.cos(a) * k, np.sin(a) * k, el * 1.2], -1)
    locks = fbm(q, 1.0, 2, seed + 1)
    strands = 0.5 + 0.5 * np.sin(a * 90 / coarse + 5 * noise(P, 70, seed + 3))
    v = 0.56 + 0.30 * (locks - 0.5) + 0.07 * (strands - 0.5)
    gaps = smoothstep(0.42, 0.25, locks)
    v = v * (1 - 0.28 * gaps)
    tips = smoothstep(0.62, 0.85, locks)
    v = v + 0.08 * tips
    c = np.stack([v, v * 0.93, v * 0.85], -1)
    width = 0.03 if beard else 0.01
    cover = smoothstep(0.0, width, rim - 0.004 * (strands - 0.5) - 0.003 * (noise(P, 200, seed + 4) - 0.5))
    return np.clip(c, 0, 1), cover


def braid(P, seed=0):
    """Three strands crossing: diagonal ridges alternating left and right."""
    t = P[..., 2] * 90
    side = np.sign(np.sin(t * np.pi))
    ridge = 0.5 + 0.5 * np.cos((P[..., 0] * 160 * side - t * np.pi * 0.5) * 2)
    v = 0.48 + 0.2 * ridge + 0.05 * (noise(P, 120, seed) - 0.5)
    gap = smoothstep(0.85, 1.0, np.abs(np.sin(t * np.pi)))
    v = v * (1 - 0.3 * gap)
    return np.clip(np.stack([v, v * 0.93, v * 0.85], -1), 0, 1)


def lacing(P, c, nc, belt_z, kind, wams, seed=0):
    """Front lacing of the kirtle, front buttons of the doublet: a dark seam
    down the middle with eyelets or buttons."""
    front = P[..., 1] < nc[1] - 0.02
    x = P[..., 0]
    z = P[..., 2]
    seam = np.exp(-(x / 0.0025) ** 2) * front
    out = c * (1 - 0.35 * seam[..., None])
    if not np.any(front):
        return out
    wams = np.broadcast_to(np.asarray(wams, bool), x.shape)
    step = np.where(wams, 0.024, 0.02)
    ph = (z - belt_z) / step
    dz = (ph - np.round(ph)) * step
    # doublet: buttons right of the seam, small and round
    btn = smoothstep(0.0045, 0.003, np.hypot(x - 0.006, dz)) * front * wams
    out = mix(out, out * np.array([0.55, 0.45, 0.35]), btn * 0.9)
    out = mix(out, out * 1.25, smoothstep(0.003, 0.0015, np.hypot(x - 0.0052, dz - 0.001)) * front * wams * 0.6)
    # kirtle: eyelets and a light lace crossing between them
    laced = front * ~wams
    for sx in (-0.008, 0.008):
        out = mix(out, out * 0.4, smoothstep(0.0028, 0.0015, np.hypot(x - sx, dz)) * laced)
    frac = ph - np.floor(ph)
    lace = np.minimum(np.abs(x - (-0.008 + 0.016 * frac)), np.abs(x - (0.008 - 0.016 * frac)))
    on = smoothstep(0.0016, 0.0008, lace) * laced * (np.abs(x) < 0.008)
    out = mix(out, np.array([0.86, 0.82, 0.72]), on * 0.85)
    return np.clip(out, 0, 1)


def straw(P, centre, seed=0):
    """Plaited straw in rings round the hat, golden, with dark gaps."""
    d = P - centre
    r = np.hypot(d[..., 0], d[..., 1])
    ring = (r * 260 + d[..., 2] * 260) % 1.0
    az = np.arctan2(d[..., 0], d[..., 1])
    plait = 0.5 + 0.5 * np.sin(az * 70 + np.floor(r * 260 + d[..., 2] * 260) * 1.7)
    v = 0.82 + 0.1 * (plait - 0.5) + 0.06 * (noise(P, 90, seed) - 0.5)
    v = v * (1 - 0.3 * smoothstep(0.8, 1.0, ring))
    return np.clip(np.stack([v, v * 0.84, v * 0.5], -1), 0, 1)


def felt(P, rim, seed=0):
    """Fulled felt: soft, light, with a sheen and a darker edge."""
    v = 0.8 + 0.08 * (fbm(P, 50, 3, seed) - 0.5) + 0.03 * (noise(P, 300, seed + 2) - 0.5)
    c = np.stack([v, v * 0.97, v * 0.93], -1)
    c *= 1 - 0.15 * smoothstep(0.008, 0, rim)[..., None]
    return np.clip(c, 0, 1)


def eye(P, centre, radius):
    """Sclera, iris and pupil, seen from the front (-y). The sclera is never
    white, and the upper lid shades the top of the ball."""
    rel = (P - centre) / radius
    r = np.hypot(rel[..., 0], rel[..., 2] + 0.06)
    front = -rel[..., 1] > 0
    sclera = np.array([0.9, 0.87, 0.82])
    iris = np.array([0.40, 0.30, 0.19])
    c = np.broadcast_to(sclera, P.shape).copy()
    inside = ((r < 0.52) & front).astype(float)
    c = mix(c, iris * (0.7 + 0.5 * np.clip(r / 0.52, 0, 1))[..., None], inside)
    c = mix(c, iris * 0.45, (((r > 0.47) & (r < 0.53)) & front).astype(float) * 0.7)
    c = mix(c, np.array([0.03, 0.025, 0.025]), ((r < 0.21) & front).astype(float))
    shade = smoothstep(0.1, 0.85, rel[..., 2])
    c = c * (1 - 0.28 * shade[..., None])
    corner = smoothstep(0.6, 0.98, np.abs(rel[..., 0]))
    c = c * (1 - 0.2 * corner[..., None])
    # a point of light up and to the side, the same in both eyes
    hl = np.hypot(rel[..., 0] - 0.16, rel[..., 2] - 0.18)
    c = mix(c, np.array([1.0, 0.98, 0.94]), smoothstep(0.13, 0.07, hl) * front)
    return np.clip(c, 0, 1)


def iron(P, N, seed=0):
    """Forged iron: dark grey, lighter where it is rubbed, a few rivets."""
    v = 0.62 + 0.1 * (fbm(P, 40, 3, seed) - 0.5) + 0.05 * (noise(P, 200, seed + 1) - 0.5)
    rub = smoothstep(0.55, 0.8, fbm(P, 18, 2, seed + 4))
    v = v + 0.18 * rub
    spec = np.clip(N[..., 2], 0, 1) ** 4 * 0.15
    v = v + spec
    return np.clip(np.stack([v * 0.96, v * 0.98, v], -1), 0, 1)


def quilting(P, c, seed=0):
    """Stitched padding: vertical channels and a sunk seam between them."""
    x = np.arctan2(P[..., 0], -P[..., 1]) * 0.12 / 0.025
    ridge = np.abs((x % 1.0) - 0.5) * 2
    seam = smoothstep(0.85, 1.0, ridge)
    puff = 1 - 0.18 * (1 - np.sin(np.clip(1 - ridge, 0, 1) * np.pi / 2))
    out = c * puff[..., None]
    return np.clip(out * (1 - 0.3 * seam[..., None]), 0, 1)
