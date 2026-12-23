"""A red deer, about 1.15 m at the withers: a long-legged, deep-chested
runner with a tucked waist, a pale rump patch, a strong neck and a long
narrow head with big ears. The antlers and the mane show on the stag
only; does are the same beast drawn smaller with bigger ears, fawns are
does with spots. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.85, 0.0),
    "hips": (0, 1.08, -0.42),
    "spine": (0, 1.1, -0.05),
    "chest": (0, 1.1, 0.33),
    "neck1": (0, 1.1, 0.55),
    "neck2": (0, 1.32, 0.71),
    "head": (0, 1.45, 0.8),
    "jaw": (0, 1.36, 0.87),
    "ear_l": (0.055, 1.49, 0.8),
    "tail1": (0, 1.1, -0.62),
    "tail2": (0, 1.04, -0.66),
    "tail3": (0, 0.98, -0.67),
    "thigh_l": (0.14, 0.98, -0.5),
    "shin_l": (0.16, 0.65, -0.33),
    "hock_l": (0.12, 0.44, -0.6),
    "hoof_l": (0.11, 0.08, -0.53),
    "scap_l": (0.12, 1.12, 0.36),
    "upper_l": (0.14, 0.85, 0.5),
    "fore_l": (0.14, 0.62, 0.4),
    "cannon_l": (0.12, 0.34, 0.43),
    "toe_l": (0.115, 0.08, 0.455),
}
NOSE = (0, 1.265, 1.125)
FEET = {"fore": (0.115, 0, 0.48), "hind": (0.11, 0, -0.51)}
EYE = (0.06, 1.418, 0.93)


def body():
    B = Body()
    # trunk: deep ribs, a tucked waist, a sloping croup
    B.ell((0, 0.9, 0.18), (0.18, 0.28, 0.38), "chest", k=0.1)
    B.ell((0, 0.92, -0.17), (0.17, 0.19, 0.33), "spine", k=0.1)
    B.ell((0, 1.05, -0.2), (0.15, 0.1, 0.3), "spine", k=0.08)
    B.ell((0, 1.03, -0.48), (0.155, 0.12, 0.18), "hips", k=0.08)
    B.ell((0.12, 1.08, -0.42), (0.04, 0.035, 0.04), "hips", k=0.04, mirror=True)
    B.ell((0, 1.13, 0.3), (0.07, 0.07, 0.2), "chest", k=0.07)
    B.ell((0.13, 0.93, 0.42), (0.05, 0.17, 0.1), "scap_l", k=0.06, R=rot(pitch=0.45), mirror=True)
    B.ell((0, 0.74, 0.45), (0.11, 0.13, 0.11), "chest", k=0.07)
    B.ell((0.19, 0.83, -0.36), (0.05, 0.08, 0.06), "spine", k=0.07, sub=True, mirror=True)
    # neck: slim; the stag's mane is a fringe of cards
    B.cone((0, 1.02, 0.5), (0, 1.36, 0.76), 0.115, 0.072, ("neck1", "neck2"), k=0.07)
    B.ell((0, 1.02, 0.6), (0.07, 0.12, 0.09), "neck1", k=0.07, R=rot(pitch=-0.6))
    # head: a long narrow face, big eyes, the tear glands, a dark muzzle
    B.ell((0, 1.44, 0.83), (0.064, 0.06, 0.07), "head", k=0.04)
    B.ell((0, 1.43, 0.885), (0.058, 0.048, 0.07), "head", k=0.04, R=rot(pitch=0.5))
    B.cone((0, 1.42, 0.885), (0, 1.29, 1.08), 0.056, 0.034, "head", k=0.035)
    B.ell((0, 1.272, 1.1), (0.035, 0.038, 0.038), "head", k=0.02)
    B.ell((0.016, 1.27, 1.135), (0.007, 0.006, 0.008), "head", k=0.005, R=rot(yaw=0.5), sub=True, mirror=True)
    B.ell((0, 1.27, 0.98), (0.034, 0.028, 0.1), "jaw", k=0.035, R=rot(pitch=0.5))
    B.ell((0.045, 1.36, 0.88), (0.025, 0.05, 0.06), "jaw", k=0.035, mirror=True)
    B.ell((0.05, 1.39, 0.975), (0.007, 0.012, 0.016), "head", k=0.006, R=rot(pitch=0.6), sub=True, mirror=True)
    Q.eye_socket(B, EYE, 0.017, yaw=0.45)
    # legs: long and fine
    Q.foreleg(B, H, (0.07, 0.045, 0.026, 0.018, 0.02))
    Q.hindleg(B, H, (0.1, 0.055, 0.028, 0.018, 0.02))
    Q.hoof(B, 0.115, 0.47, "toe_l", 0.021, 0.05)
    Q.hoof(B, 0.11, -0.52, "hoof_l", 0.021, 0.05)
    Q.tail(B, [(0, 1.1, -0.6), (0, 1.05, -0.655), (0, 0.98, -0.67)], [0.03, 0.03, 0.018], k=0.03)
    return B


def antler(s):
    """One side, ten points: the beam leaves the burr outwards and back,
    sweeps wide and swings in again at the top; brow and bez tines low and
    forward, the trez halfway, a crown of three. About 0.8 m of beam."""
    beam = [(0.04, 1.5, 0.83), (0.08, 1.57, 0.8), (0.15, 1.66, 0.74), (0.23, 1.77, 0.67), (0.29, 1.89, 0.62),
            (0.3, 2.0, 0.61), (0.26, 2.09, 0.64), (0.21, 2.15, 0.68)]
    tines = [
        # brow tine: forward and up, curving up at the point
        ([(0.065, 1.545, 0.815), (0.095, 1.565, 0.9), (0.11, 1.6, 0.97), (0.115, 1.655, 1.0)], 0.015),
        # bez just above it, shorter
        ([(0.09, 1.585, 0.79), (0.125, 1.6, 0.86), (0.14, 1.635, 0.9)], 0.012),
        # trez from the middle of the beam, forward and in
        ([(0.24, 1.79, 0.665), (0.25, 1.83, 0.75), (0.24, 1.87, 0.79)], 0.012),
        # the crown: one back and out, one up and forward
        ([(0.3, 2.0, 0.61), (0.36, 2.07, 0.56), (0.38, 2.12, 0.55)], 0.011),
        ([(0.28, 2.05, 0.625), (0.31, 2.12, 0.67), (0.31, 2.16, 0.7)], 0.01),
    ]
    m = np.array([s, 1, 1])
    out = [M.tube(np.array(beam) * m, [0.028, 0.025, 0.022, 0.02, 0.018, 0.016, 0.013, 0.0], sides=7)]
    # the burr where the antler meets the pedicle
    out.append(M.tube(np.array([(0.035, 1.49, 0.835), (0.045, 1.515, 0.826)]) * m, [0.036, 0.034], sides=8))
    for path, r in tines:
        n = len(path)
        out.append(M.tube(np.array(path) * m, list(np.linspace(r, 0, n)), sides=5))
    return out


def attachments(names):
    out = []
    for s in (1, -1):
        along = np.array([0.8 * s, 0.6, -0.15])
        front = np.array([0.3 * s, 0, 1])
        V, F, inner = M.leaf(np.array([0.055 * s, 1.48, 0.8]), along, np.cross(front, along), 0.17, 0.055, 0.03, 0.01,
                             rows=6, cols=5, tip=0.85)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.92, EYE[1], EYE[2]]), 0.016, rows=6, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
        for V, F in antler(s):
            out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 2)))
    return out


def cards(body):
    rng = np.random.default_rng(8)
    out = []
    # the stag's mane, shaggy under the throat and down the sides of the
    # neck; it folds away with the antlers on does and fawns
    for k in range(8):
        t = k / 7
        c = np.array([0, 1.03 + 0.22 * t, 0.55 + 0.17 * t])
        for s in (-1, 1):
            for a, l in ((0.35, 0.12), (0.9, 0.085)):
                root = M.surface_point(body, c, (s * a, -1, 0.3)) - np.array([0, -0.004, 0])
                out.append(dict(root=root, along=np.array([s * 0.25 * a, -1, -0.2]), side=np.array([1, 0, 0.3 * s]),
                                length=l * rng.uniform(0.85, 1.25) * (1.1 - 0.35 * t), width=0.075, variant=0,
                                bend=0.25, tag=8))
    return out


def paint(c):
    from paint import fbm, smoothstep

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    red = np.array([0.5, 0.31, 0.19])
    col = red * (0.9 + 0.2 * fbm(P, 5.0, 3, 2))[:, None]
    # a darker neck and legs, paler belly, the cream rump patch round the tail
    neck = c.w("neck1", "neck2") * 0.45
    legs = smoothstep(0.55, 0.3, P[:, 1]) * 0.25
    col *= (1 - neck - legs)[:, None]
    belly = smoothstep(-0.5, -0.85, N[:, 1]) * c.w("chest", "spine", "hips") * 0.5
    col = col * (1 - belly)[:, None] + np.array([0.72, 0.62, 0.48]) * belly[:, None]
    # the rump patch: pale and broad round the tail, edged darker
    rp = c.near((0, 0.98, -0.6), 0.24)
    rump = smoothstep(0.3, 0.6, rp) * smoothstep(-0.1, -0.5, N[:, 2])
    edge = smoothstep(0.1, 0.3, rp) * (1 - rump) * smoothstep(-0.1, -0.5, N[:, 2]) * 0.35
    col *= (1 - edge)[:, None]
    col = col * (1 - rump)[:, None] + np.array([0.86, 0.78, 0.62]) * rump[:, None]
    # pale chin and eye ring, the dark nose
    chin = smoothstep(0.3, 0.7, c.near((0, 1.24, 1.06), 0.05))
    ring = smoothstep(0.35, 0.8, c.near(EYE, 0.035, mirror=True)) * 0.6
    pale = np.clip(chin + ring, 0, 1)
    col = col * (1 - pale)[:, None] + np.array([0.78, 0.7, 0.58]) * pale[:, None]
    nose = smoothstep(0.45, 0.8, c.near((0, 1.27, 1.125), 0.05)) * smoothstep(0.2, 0.6, N[:, 2])
    col = col * (1 - nose)[:, None] + np.array([0.1, 0.08, 0.075]) * nose[:, None]
    hoof = smoothstep(0.065, 0.05, P[:, 1]) * (tag == 0)
    col = col * (1 - hoof)[:, None] + np.array([0.12, 0.1, 0.09]) * hoof[:, None]
    eye = tag == 1
    col[eye] = np.array([0.08, 0.05, 0.035])
    glint = eye & (c.near((EYE[0] * 0.92 + 0.01, EYE[1] + 0.008, EYE[2] + 0.006), 0.005, mirror=True) > 0.1)
    col[glint] = 0.8
    horn = tag == 2
    # antlers: dark grooved beams, the tines rubbed pale at the points
    hb = (0.45 + 0.55 * fbm(P, 30.0, 2, 4)) * (1 + 0.8 * smoothstep(0.5, 0.9, fbm(P, 9.0, 1, 6)))
    col[horn] = (np.array([0.42, 0.33, 0.24]) * hb[:, None])[horn]
    col[tag == 4] = (red * 0.85)
    col[tag == 6] = np.array([0.56, 0.5, 0.44])
    # the fawns' spots: rows of white dots down the back and flanks
    back = c.w("spine", "chest", "hips") * smoothstep(-0.1, 0.4, N[:, 1])
    dots = smoothstep(0.64, 0.7, fbm(P * np.array([1.6, 1, 0.8]), 22.0, 2, 13))
    marks = dots * back
    alpha = np.zeros(n)
    fur = dict(size=0.022, length=2.2, width=0.45, strength=1.0,
               where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - hoof), marks=marks)
    return col, alpha, fur


SPEC = dict(name="deer", paint=paint, cards=cards,
            tufts=[((0.3, 0.21, 0.14), (0.5, 0.37, 0.25))] * 4,
            scale=0.53, heads=H, body=body, attachments=attachments, step=0.0055, target=3650, nose=NOSE, feet=FEET,
            height=1.15, headzoom=900, headat=(0, 1.42, 0.92))
