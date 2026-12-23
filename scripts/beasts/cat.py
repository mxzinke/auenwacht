"""A tabby farm cat, about 0.27 m at the shoulder: a long supple body on
short legs, a round head with big forward eyes, small upright ears, a
long tail. The wolf's frame warped down, its head and tail replaced. Laid
out at wolf size, scaled down."""

import numpy as np
from sdf import rot
import mesh as M
import quad as Q
import wolf as W

LEG = 0.5


def f(p):
    x, y, z = p
    return np.array([x * 0.9, y * 0.7 if y < LEG else y - LEG * 0.3, z])


def S(p):
    x, y, z = p
    return np.array([0.9, 0.7, 1]) * (0.78 if y < LEG else 1)


H = {k: tuple(f(np.array(v))) for k, v in W.SPEC["heads"].items()}
H.update(head=(0, 0.735, 0.665), jaw=(0, 0.675, 0.72), ear_l=(0.05, 0.8, 0.69))
H["tail1"], H["tail2"], H["tail3"] = (0, 0.56, -0.47), (0, 0.66, -0.7), (0, 0.84, -0.79)
NOSE = (0, 0.703, 0.812)
FEET = {k: tuple(f(np.array(v))) for k, v in W.FEET.items()}
EYE = (0.042, 0.738, 0.772)


def body():
    B = W.body()
    B.drop("tail", "head", "jaw")
    B.warp(f, S)
    # head: round skull, full cheeks, a small muzzle with whisker pads
    B.ell((0, 0.745, 0.7), (0.09, 0.08, 0.085), "head", k=0.04)
    B.ell((0.055, 0.7, 0.725), (0.045, 0.045, 0.045), "head", k=0.04, mirror=True)
    B.ell((0, 0.765, 0.75), (0.06, 0.04, 0.05), "head", k=0.03, R=rot(pitch=0.4))
    B.ell((0, 0.693, 0.775), (0.04, 0.032, 0.035), "head", k=0.02)
    B.ell((0.019, 0.688, 0.79), (0.022, 0.02, 0.02), "head", k=0.012, mirror=True)
    B.ell((0, 0.708, 0.802), (0.011, 0.008, 0.009), "head", k=0.008)
    B.ell((0, 0.665, 0.765), (0.024, 0.014, 0.026), "jaw", k=0.016)
    Q.eye_socket(B, EYE, 0.021, yaw=0.25)
    # a long tail, raised and curving over at the tip
    B.chain([(0, 0.565, -0.44), (0, 0.6, -0.6), (0, 0.69, -0.72), (0, 0.8, -0.78), (0, 0.9, -0.79), (0, 0.95, -0.76)],
            [0.03, 0.028, 0.026, 0.024, 0.021, 0.016], ["tail1", "tail1", "tail2", "tail2", "tail3", "tail3"], k=0.02)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        along = np.array([0.35 * s, 1, 0.05])
        front = np.array([0.35 * s, 0, 1])
        V, F, inner = M.leaf(np.array([0.05 * s, 0.795, 0.69]), along, np.cross(front, along), 0.075, 0.042, 0.018,
                             0.007, rows=5, cols=4, tip=0.9, tri=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.98, EYE[1], EYE[2] - 0.001]), 0.02, rows=6, cols=10)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    out = []
    # cheek ruffs and the tufts in the ears
    for s in (1, -1):
        root = M.surface_point(body, (0.03 * s, 0.7, 0.71), (s, -0.4, -0.2))
        out.append(dict(root=root, along=np.array([s * 0.7, -0.5, -0.5]), side=np.array([0, 0.6, -1]), length=0.04,
                        width=0.035, variant=0, bend=0.3))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    grey = np.array([0.55, 0.47, 0.37])
    col = grey * (0.9 + 0.2 * fbm(P, 9.0, 3, 2))[:, None]
    dark = np.array([0.13, 0.11, 0.09])
    # mackerel stripes down the flanks, rings on legs and tail, the M on the brow
    wob = 0.5 * fbm(P, 6.0, 2, 4)
    flank = ss(0.5, 0.9, np.sin(P[:, 2] * 38 + wob * 6)) * c.w("spine", "chest", "hips", "neck1", "neck2", "scap_",
                                                                 "thigh_")
    legs = ss(0.6, 0.9, np.sin(P[:, 1] * 55 + wob * 4)) * c.w("upper_", "fore_", "shin_", "thigh_") * 0.8
    tail = ss(0.55, 0.85, np.sin(np.linalg.norm(P - [0, 0.56, -0.47], axis=1) * 40)) * c.w("tail1", "tail2", "tail3")
    spine = ss(0.04, 0.01, np.abs(P[:, 0])) * ss(0.5, 0.56, P[:, 1]) * (1 - c.w("head"))
    brow = ss(0.6, 0.9, np.sin(P[:, 0] * 90)) * c.near((0, 0.79, 0.74), 0.04) * ss(0.3, 0.7, N[:, 1])
    stripe = np.clip(flank + legs + tail + spine + brow, 0, 1) * ss(-0.4, 0.1, N[:, 1])
    col = col * (1 - 0.8 * stripe)[:, None] + dark * (0.8 * stripe)[:, None]
    tip = c.w("tail3") * ss(0.9, 0.94, P[:, 1])
    col = col * (1 - tip)[:, None] + dark * tip[:, None]
    # pale chin, belly and inner legs
    pale = np.clip(ss(-0.3, -0.75, N[:, 1]) + c.w("jaw") + ss(0.3, 0.8, c.near((0.02, 0.688, 0.795), 0.03,
                                                                               mirror=True)), 0, 1) * 0.85
    col = col * (1 - pale)[:, None] + np.array([0.82, 0.76, 0.66]) * pale[:, None]
    nose = ss(0.4, 0.75, c.near(NOSE, 0.012))
    col = col * (1 - nose)[:, None] + np.array([0.55, 0.35, 0.32]) * nose[:, None]
    pads = ss(0.01, 0.004, P[:, 1])
    col = col * (1 - pads)[:, None] + np.array([0.3, 0.22, 0.2]) * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.62, 0.6, 0.2])
    pupil = eye & (np.abs(P[:, 0] * np.sign(P[:, 0]) - EYE[0] * 0.98) < 0.004) & (P[:, 2] > EYE[2] + 0.011)
    col[pupil] = 0.03
    col[tag == 4] = grey * 0.8
    col[tag == 6] = np.array([0.7, 0.55, 0.5])
    alpha = np.zeros(n)
    fur = dict(size=0.012, length=2.4, width=0.5, strength=1.0, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="cat", paint=paint, cards=cards,
            tufts=[((0.5, 0.42, 0.33), (0.75, 0.7, 0.6))] * 4,
            scale=0.27, heads=H, body=body, attachments=attachments, step=0.0028, target=2500, nose=NOSE, feet=FEET,
            height=0.61, headzoom=1500, headat=(0, 0.73, 0.74), levels=(900, 300))
