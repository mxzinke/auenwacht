"""A farm dog, 0.55 m at the shoulder: a chest deep to the elbow, the loin
drawn up behind it, a level back to a rounded croup; the head as long as
two fifths of the height, skull and muzzle alike, a marked stop under the
brows, clear eyes, drop ears set on the sides of the skull; the tail set
on at the croup and hanging to the hock. Colours and white markings per
dog come from the coat mask. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.4, -0.02),
    "hips": (0, 0.5, -0.26),
    "spine": (0, 0.52, -0.06),
    "chest": (0, 0.5, 0.15),
    "neck1": (0, 0.52, 0.3),
    "neck2": (0, 0.6, 0.37),
    "head": (0, 0.655, 0.42),
    "jaw": (0, 0.605, 0.5),
    "ear_l": (0.05, 0.69, 0.43),
    "tail1": (0, 0.5, -0.34),
    "tail2": (0, 0.41, -0.41),
    "tail3": (0, 0.3, -0.43),
    "thigh_l": (0.065, 0.46, -0.27),
    "shin_l": (0.075, 0.3, -0.18),
    "hock_l": (0.062, 0.13, -0.33),
    "hoof_l": (0.06, 0.03, -0.29),
    "scap_l": (0.055, 0.51, 0.17),
    "upper_l": (0.07, 0.42, 0.25),
    "fore_l": (0.07, 0.28, 0.17),
    "cannon_l": (0.062, 0.07, 0.2),
    "toe_l": (0.06, 0.025, 0.215),
}
NOSE = (0, 0.638, 0.598)
FEET = {"fore": (0.06, 0, 0.245), "hind": (0.06, 0, -0.265)}
EYE = (0.036, 0.67, 0.474)
TAIL = [(0, 0.505, -0.325), (0, 0.46, -0.385), (0, 0.39, -0.42), (0, 0.31, -0.432), (0, 0.24, -0.42)]


def body():
    B = Body()
    # trunk: the ribcage deep to the elbow, the loin drawn up, a full croup
    B.ell((0, 0.4, 0.11), (0.098, 0.14, 0.175), "chest", k=0.06)
    B.ell((0, 0.5, 0.11), (0.072, 0.055, 0.14), "chest", k=0.05)
    B.ell((0, 0.47, -0.12), (0.072, 0.062, 0.15), "spine", k=0.06)
    B.ell((0, 0.455, -0.265), (0.083, 0.08, 0.1), "hips", k=0.05)
    B.ell((0, 0.355, 0.245), (0.062, 0.08, 0.06), "chest", k=0.05)
    B.ell((0.068, 0.44, 0.19), (0.032, 0.1, 0.06), "scap_l", k=0.04, R=rot(pitch=0.5), mirror=True)
    # neck, carried up, deep where it meets the chest
    B.cone((0, 0.46, 0.24), (0, 0.61, 0.39), 0.088, 0.058, ("neck1", "neck2"), k=0.05)
    B.ell((0, 0.56, 0.3), (0.05, 0.05, 0.08), "neck1", k=0.04, R=rot(pitch=-0.6))
    # head: the skull, cheekbones, brows over a marked stop, a square muzzle
    B.ell((0, 0.666, 0.425), (0.052, 0.048, 0.068), "head", k=0.03)
    B.ell((0.042, 0.645, 0.448), (0.028, 0.034, 0.042), "head", k=0.025, mirror=True)
    B.ell((0.024, 0.683, 0.474), (0.021, 0.015, 0.02), "head", k=0.012, mirror=True)
    B.box((0, 0.632, 0.53), (0.031, 0.034, 0.062), "head", k=0.026, R=rot(pitch=0.08), rnd=0.026)
    B.ell((0.028, 0.627, 0.49), (0.026, 0.032, 0.04), "head", k=0.022, mirror=True)
    B.ell((0, 0.641, 0.59), (0.02, 0.017, 0.013), "head", k=0.008)
    for s in (-1, 1):
        B.ell((0.008 * s, 0.638, 0.602), (0.005, 0.004, 0.005), "head", k=0.003, sub=True)
    B.ell((0.024, 0.612, 0.54), (0.011, 0.018, 0.048), "head", k=0.012, mirror=True)
    B.box((0, 0.603, 0.523), (0.021, 0.011, 0.058), "jaw", k=0.018, rnd=0.01)
    B.ell(EYE, (0.014, 0.011, 0.013), "head", k=0.005, sub=True, R=rot(yaw=0.35), mirror=True)
    # legs on round paws
    Q.foreleg(B, H, (0.046, 0.031, 0.022, 0.019, 0.019))
    Q.hindleg(B, H, (0.062, 0.04, 0.022, 0.018, 0.019), haunch=1.0)
    Q.paw(B, 0.06, 0.226, "toe_l", 0.022)
    Q.paw(B, 0.06, -0.282, "hoof_l", 0.021)
    # the tail, hanging, a slight lift at the tip
    Q.tail(B, TAIL, [0.027, 0.029, 0.025, 0.019, 0.012], k=0.02)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        # drop ears: set high on the side of the skull, the leather falling
        # forward along the cheek
        base = np.array([0.05 * s, 0.7, 0.44])
        # the flap hangs close against the cheek, its inside to the head
        along = np.array([0.12 * s, -0.97, 0.15])
        front = np.array([-0.95 * s, 0.15, 0.05])
        V, F, inner = M.leaf(base, along, np.cross(front, along), 0.125, 0.04, 0.008, 0.007, rows=6, cols=4, tip=0.8,
                             curl=0.12)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.9, EYE[1], EYE[2] - 0.003]), 0.0128, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    out = []
    # feathering under the tail and at the backs of the thighs
    for k in range(4):
        t = k / 3
        c = np.array(TAIL[1]) * (1 - t) + np.array(TAIL[3]) * t
        root = M.surface_point(body, c, [0, -0.3, -1])
        out.append(dict(root=root, along=np.array([0, -1, -0.6]), side=np.array([1, 0, 0]), length=0.045,
                        width=0.04, variant=0, bend=0.2))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    tan = np.array([0.6, 0.43, 0.27])
    col = tan * (0.9 + 0.2 * fbm(P, 9.0, 3, 2))[:, None]
    # darker saddle, ear tips and muzzle top, paler below
    saddle = ss(0.3, 0.8, N[:, 1]) * ss(0.42, 0.5, P[:, 1]) * (1 - c.w("head", "jaw"))
    col *= (1 - 0.32 * saddle)[:, None]
    below = ss(-0.3, -0.75, N[:, 1]) * 0.4
    col = col * (1 - below)[:, None] + np.array([0.76, 0.63, 0.46]) * below[:, None]
    black = np.array([0.07, 0.06, 0.055])
    nose = ss(0.4, 0.75, c.near(NOSE, 0.026))
    col = col * (1 - nose)[:, None] + black * nose[:, None]
    lip = ss(0.004, 0.0, np.abs(P[:, 1] - 0.6)) * ss(0.48, 0.52, P[:, 2])
    col *= (1 - 0.7 * lip)[:, None]
    brow = c.near((0.024, 0.69, 0.476), 0.02, mirror=True) * 0.35
    col *= (1 - brow)[:, None]
    pads = ss(0.012, 0.004, P[:, 1])
    col = col * (1 - pads)[:, None] + black * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.36, 0.21, 0.08])
    e = np.array([EYE[0] * 0.9, EYE[1], EYE[2] - 0.003])
    pupil = eye & (c.near(e + [0.004, 0, 0.01], 0.0055, mirror=True) > 0.05)
    col[pupil] = 0.03
    glint = eye & (c.near(e + [0.005, 0.005, 0.009], 0.0035, mirror=True) > 0.1)
    col[glint] = 0.85
    col[tag == 4] = tan * 0.72
    col[tag == 6] = tan * 0.62
    # where white may show: chest, muzzle and blaze, paws, tail tip; blotches
    chest = ss(0.0, 0.6, c.near((0, 0.36, 0.27), 0.13)) * ss(0.2, 0.7, N[:, 2] - N[:, 1] * 0.5)
    muzzle = c.w("jaw") + ss(0.3, 0.8, c.near(NOSE, 0.06)) + 0.8 * ss(0.012, 0.0, np.abs(P[:, 0])) * c.w("head")
    paws = ss(0.15, 0.09, P[:, 1])
    tip = c.w("tail3") * ss(0.29, 0.25, P[:, 1])
    blot = fbm(P * np.array([1, 1.3, 1]), 5.0, 4, 11)
    alpha = np.clip(0.25 + 0.7 * chest + 0.6 * muzzle + 0.75 * paws + 0.6 * tip + 1.6 * (blot - 0.5), 0, 1)
    alpha *= (1 - nose) * (tag != 1)
    fur = dict(size=0.012, length=2.2, width=0.5, strength=0.9, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="dog", paint=paint, cards=cards,
            tufts=[((0.5, 0.36, 0.22), (0.68, 0.52, 0.36))] * 4,
            scale=0.58, heads=H, body=body, attachments=attachments, step=0.0026, target=3500, nose=NOSE, feet=FEET,
            height=0.55, headzoom=1300, headat=(0, 0.64, 0.48), levels=(1100, 340))
