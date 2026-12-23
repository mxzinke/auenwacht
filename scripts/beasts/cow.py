"""A medieval dual-purpose cow, about 1.28 m at the withers. Metres, +z
ahead, x to her left, ground at y = 0."""

import numpy as np
from sdf import Body, rot
import mesh as M

H = {
    "root": (0, 0, 0),
    "body": (0, 0.92, 0.0),
    "hips": (0, 1.14, -0.5),
    "spine": (0, 1.12, -0.05),
    "chest": (0, 1.08, 0.42),
    "neck1": (0, 1.06, 0.74),
    "neck2": (0, 1.13, 0.95),
    "head": (0, 1.2, 1.1),
    "jaw": (0, 1.1, 1.13),
    "ear_l": (0.1, 1.24, 1.08),
    "tail1": (0, 1.27, -0.8),
    "tail2": (0, 1.1, -0.865),
    "tail3": (0, 0.8, -0.885),
    "thigh_l": (0.19, 1.02, -0.6),
    "shin_l": (0.23, 0.64, -0.42),
    "hock_l": (0.16, 0.47, -0.7),
    "hoof_l": (0.15, 0.12, -0.62),
    "scap_l": (0.15, 1.2, 0.47),
    "upper_l": (0.19, 0.9, 0.7),
    "fore_l": (0.2, 0.64, 0.55),
    "cannon_l": (0.17, 0.36, 0.58),
    "toe_l": (0.165, 0.12, 0.6),
}
NOSE = (0, 0.9, 1.46)
FEET = {"fore": (0.165, 0, 0.66), "hind": (0.15, 0, -0.56)}


def body():
    B = Body()
    # trunk: ribs, belly, loin, pelvis
    B.ell((0, 0.9, 0.22), (0.31, 0.37, 0.48), "chest", k=0.12)
    B.ell((0, 0.8, -0.2), (0.34, 0.33, 0.46), "spine", k=0.12)
    B.ell((0, 1.12, -0.3), (0.23, 0.14, 0.38), "spine", k=0.1)
    B.ell((0, 1.12, -0.62), (0.25, 0.16, 0.26), "hips", k=0.08)
    B.ell((0.23, 1.22, -0.5), (0.065, 0.055, 0.07), "hips", k=0.06, mirror=True)
    B.ell((0.1, 1.15, -0.86), (0.055, 0.05, 0.05), "hips", k=0.05, mirror=True)
    B.ell((0, 1.24, -0.72), (0.09, 0.06, 0.16), "hips", k=0.05)
    # withers and back line
    B.ell((0, 1.19, 0.4), (0.11, 0.09, 0.26), "chest", k=0.08)
    B.ell((0, 1.17, 0.05), (0.17, 0.08, 0.3), "spine", k=0.1)
    # shoulder blade and brisket
    B.ell((0.2, 0.95, 0.58), (0.075, 0.2, 0.13), "scap_l", k=0.06, R=rot(pitch=0.45), mirror=True)
    # the hollow in front of the hip
    B.ell((0.33, 1.02, -0.36), (0.08, 0.12, 0.1), "spine", k=0.1, sub=True, mirror=True)
    B.ell((0, 0.7, 0.68), (0.19, 0.2, 0.17), "chest", k=0.08)
    # dewlap
    B.ell((0, 0.74, 0.86), (0.045, 0.17, 0.15), "neck1", k=0.06, R=rot(pitch=0.4))
    # neck: deep, flat-sided
    B.ell((0, 1.06, 0.84), (0.145, 0.23, 0.22), ("neck1", "neck2"), k=0.08, R=rot(pitch=-0.5))
    B.ell((0, 1.15, 0.99), (0.12, 0.17, 0.14), "neck2", k=0.06, R=rot(pitch=-0.4))
    # head: a broad flat forehead, the orbits standing out, the face
    # narrowing to the nose and widening again at the muzzle
    hd = rot(pitch=0.95)
    B.box((0, 1.2, 1.155), (0.105, 0.05, 0.085), "head", k=0.05, R=hd, rnd=0.04)
    B.box((0, 1.06, 1.29), (0.07, 0.065, 0.17), "head", k=0.05, R=hd, rnd=0.05)
    B.ell((0, 1.29, 1.11), (0.105, 0.035, 0.045), "head", k=0.03)
    B.ell((0.105, 1.17, 1.19), (0.038, 0.036, 0.042), "head", k=0.03, mirror=True)
    B.ell((0.13, 1.168, 1.2), (0.022, 0.018, 0.026), "head", k=0.008, sub=True, mirror=True)
    # lids: the upper one heavy, over the top of the eye
    B.ell((0.128, 1.181, 1.198), (0.017, 0.011, 0.03), "head", k=0.006, R=rot(pitch=0.3), mirror=True)
    B.ell((0.127, 1.153, 1.203), (0.014, 0.008, 0.024), "head", k=0.006, R=rot(pitch=-0.2), mirror=True)
    B.ell((0, 0.935, 1.41), (0.088, 0.07, 0.08), "head", k=0.045)
    B.ell((0.047, 0.935, 1.476), (0.016, 0.012, 0.02), "head", k=0.012, sub=True, mirror=True)
    B.ell((0.06, 1.03, 1.22), (0.033, 0.072, 0.17), "jaw", k=0.04, R=rot(pitch=0.95, yaw=-0.08), mirror=True)
    B.ell((0.072, 1.085, 1.16), (0.035, 0.075, 0.075), "jaw", k=0.035, mirror=True)
    B.ell((0, 0.88, 1.36), (0.05, 0.035, 0.06), "jaw", k=0.03)
    B.box((0, 0.895, 1.43), (0.09, 0.004, 0.05), "head", k=0.01, R=rot(pitch=0.6), rnd=0.003, sub=True)
    # front legs
    B.cone((0.19, 0.92, 0.72), (0.2, 0.66, 0.55), 0.11, 0.085, "upper_l", k=0.06, mirror=True)
    B.ell((0.19, 0.78, 0.5), (0.08, 0.13, 0.09), "upper_l", k=0.06, mirror=True)
    B.cone((0.2, 0.66, 0.55), (0.165, 0.36, 0.58), 0.075, 0.045, "fore_l", k=0.04, mirror=True)
    B.ell((0.195, 0.56, 0.575), (0.065, 0.11, 0.065), "fore_l", k=0.04, mirror=True)
    B.ell((0.165, 0.36, 0.585), (0.05, 0.05, 0.048), ("fore_l", "cannon_l"), k=0.03, mirror=True)
    B.cone((0.165, 0.36, 0.58), (0.165, 0.12, 0.6), 0.04, 0.036, "cannon_l", k=0.025, mirror=True)
    B.ell((0.165, 0.115, 0.6), (0.045, 0.05, 0.045), ("cannon_l", "toe_l"), k=0.025, mirror=True)
    B.cone((0.165, 0.11, 0.6), (0.165, 0.05, 0.635), 0.04, 0.042, "toe_l", k=0.02, mirror=True)
    claws(B, 0.165, 0.645, "toe_l")
    # hind legs
    B.ell((0.18, 0.92, -0.62), (0.13, 0.26, 0.22), "thigh_l", k=0.09, R=rot(pitch=-0.3), mirror=True)
    B.cone((0.19, 1.02, -0.6), (0.23, 0.64, -0.42), 0.14, 0.1, "thigh_l", k=0.07, mirror=True)
    B.ell((0.22, 0.64, -0.44), (0.07, 0.07, 0.07), ("thigh_l", "shin_l"), k=0.05, mirror=True)
    B.cone((0.22, 0.62, -0.46), (0.16, 0.47, -0.7), 0.085, 0.045, "shin_l", k=0.05, mirror=True)
    B.ell((0.2, 0.6, -0.55), (0.065, 0.1, 0.075), "shin_l", k=0.05, R=rot(pitch=-0.9), mirror=True)
    B.ell((0.16, 0.49, -0.75), (0.035, 0.045, 0.04), "shin_l", k=0.03, mirror=True)
    B.ell((0.16, 0.47, -0.7), (0.045, 0.05, 0.05), ("shin_l", "hock_l"), k=0.03, mirror=True)
    B.cone((0.16, 0.46, -0.7), (0.15, 0.12, -0.62), 0.042, 0.036, "hock_l", k=0.025, mirror=True)
    B.ell((0.15, 0.115, -0.62), (0.045, 0.05, 0.045), ("hock_l", "hoof_l"), k=0.025, mirror=True)
    B.cone((0.15, 0.11, -0.62), (0.15, 0.05, -0.585), 0.04, 0.042, "hoof_l", k=0.02, mirror=True)
    claws(B, 0.15, -0.575, "hoof_l")
    # udder and teats
    B.ell((0, 0.56, -0.45), (0.15, 0.12, 0.19), "hips", k=0.08)
    for x, z in ((0.06, -0.38), (0.06, -0.52)):
        B.cone((x, 0.48, z), (x, 0.4, z), 0.016, 0.011, "hips", k=0.012, mirror=True)
    # tail
    B.chain([(0, 1.27, -0.8), (0, 1.18, -0.86), (0, 0.95, -0.885), (0, 0.6, -0.89)], [0.04, 0.032, 0.022, 0.016],
            ["tail1", "tail1", "tail2", "tail3"], k=0.03)
    return B


def claws(B, x, z, bone):
    for s in (-1, 1):
        B.ell((x + s * 0.024, 0.04, z), (0.026, 0.045, 0.06), bone, k=0.012, R=rot(pitch=-0.25, yaw=s * 0.08),
              mirror=True)
    B.box((x, 0.04, z + 0.04), (0.003, 0.06, 0.05), bone, k=0.006, rnd=0.002, sub=True, mirror=True)
    # dewclaws behind the fetlock
    for s in (-1, 1):
        B.ell((x + s * 0.03, 0.115, z - 0.085), (0.014, 0.012, 0.016), bone, k=0.01, mirror=True)


def attachments(names):
    out = []
    # ears: wide, set below the horns, pointing out
    for s in (1, -1):
        V, F, inner = M.leaf(np.array([0.095 * s, 1.235, 1.085]), np.array([s, -0.32, -0.05]),
                             np.array([0, s, 0.25 * s]), 0.19, 0.07, 0.03, 0.012, rows=6, cols=5, tip=0.7)
        W = M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r")
        out.append(M.Piece(V, F, W, np.where(inner > 0, 6, 4)))
    # horns: short, out and forward then up
    for s in (1, -1):
        path = [(0.08 * s, 1.3, 1.1), (0.15 * s, 1.31, 1.12), (0.2 * s, 1.34, 1.16), (0.22 * s, 1.39, 1.19),
                (0.22 * s, 1.43, 1.2)]
        V, F = M.tube(path, [0.028, 0.024, 0.018, 0.011, 0.0], sides=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 2)))
    # eyes
    for s in (1, -1):
        V, F = M.ball(np.array([0.121 * s, 1.168, 1.2]), 0.021, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    """The switch at the end of the tail and the curls on the poll."""
    out = []
    for k in range(6):
        a = k / 6 * 2 * np.pi
        side = np.array([np.cos(a), 0, np.sin(a)])
        out.append(dict(root=np.array([0.012 * np.sin(a), 0.66, -0.89 + 0.012 * np.cos(a)]),
                        along=np.array([0.15 * np.sin(a), -1, 0.15 * np.cos(a)]), side=side, length=0.24, width=0.07,
                        variant=0, bend=0.1))
    for k in range(4):
        x = (k - 1.5) * 0.04
        out.append(dict(root=np.array([x, 1.305, 1.115]), along=np.array([x, 0.6, 1]), side=np.array([1, 0, 0]),
                        length=0.05, width=0.045, variant=0, bend=0.6))
    return out


def paint(c):
    from paint import fbm, smoothstep

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    # red-brown coat, darker on the legs, a little lighter under the belly
    red = np.array([0.47, 0.235, 0.135])
    col = red * (0.92 + 0.16 * fbm(P, 3.0, 3, 1))[:, None]
    legs = c.w("cannon_", "toe_", "hock_", "hoof_")
    col *= (1 - 0.25 * legs)[:, None]
    col *= (1 + 0.12 * smoothstep(0.75, 0.5, P[:, 1]) * (1 - legs))[:, None]
    # muzzle: a mealy ring round a dark moist nose
    nose = c.near(NOSE, 0.11)
    col = col * (1 - smoothstep(0.1, 0.5, nose))[:, None] + np.array([0.78, 0.66, 0.5]) * smoothstep(0.1, 0.5, nose)[:, None]
    wet = smoothstep(0.62, 0.8, c.near((0, 0.93, 1.47), 0.11))
    col = col * (1 - wet)[:, None] + np.array([0.33, 0.25, 0.24]) * wet[:, None]
    # where white may show: always on the face, belly, udder, legs, switch,
    # in blotches over the body; the threshold per cow picks how much
    face = smoothstep(0.0, 0.25, c.w("head", "jaw"))
    belly = smoothstep(0.88, 0.42, P[:, 1]) * (1 - c.w("upper_", "thigh_") * 0.6)
    blot = fbm(P * np.array([1, 1.3, 1]), 2.2, 4, 7)
    # the edges feathered by the lie of the hair rather than cut
    feather = 0.16 * (fbm(P * np.array([1, 2.5, 1]), 34.0, 2, 9) - 0.5)
    white = np.clip(0.3 + 0.9 * face + 0.5 * belly + 0.55 * legs + 2.0 * (blot - 0.5) + feather, 0, 1)
    white *= 1 - 0.75 * c.near((0, 1.1, 1.2), 0.0001)
    # eyes stay red-rimmed: a dark patch round each eye
    ring = c.near((0.125, 1.168, 1.2), 0.05, mirror=True)
    white = white * (1 - smoothstep(0.2, 0.6, ring)) * (1 - wet)
    tail = c.w("tail3") * smoothstep(0.75, 0.6, P[:, 1])
    white = np.maximum(white, tail)
    # the parts that are not hair
    eye = tag == 1
    col[eye] = np.array([0.06, 0.04, 0.035])
    glint = eye & (c.near((0.135, 1.18, 1.212), 0.011, mirror=True) > 0.2)
    col[glint] = 0.75
    horn = tag == 2
    hb = np.clip((P[:, 1] - 1.3) / 0.13, 0, 1)
    col[horn] = (np.array([0.86, 0.78, 0.62]) * (1 - hb[:, None]) + np.array([0.3, 0.25, 0.2]) * hb[:, None])[horn]
    hoof = smoothstep(0.075, 0.06, P[:, 1]) * (tag == 0)
    col = col * (1 - hoof)[:, None] + np.array([0.17, 0.14, 0.13]) * hoof[:, None]
    inner = tag == 6
    col[inner] = np.array([0.72, 0.52, 0.45])
    alpha = np.where((tag == 0) | (tag == 4) | (tag == 6), white * (1 - hoof), 0)
    fur = dict(size=0.032, length=2.3, width=0.5, where=((tag == 0) | (tag == 4)) * (1 - hoof) * (1 - wet))
    return col, alpha, fur


SPEC = dict(name="cow", paint=paint, cards=cards,
            tufts=[((0.8, 0.76, 0.68), (0.9, 0.87, 0.8)), ((0.42, 0.21, 0.12), (0.55, 0.3, 0.18)),
                   ((0.42, 0.21, 0.12), (0.55, 0.3, 0.18)), ((0.42, 0.21, 0.12), (0.55, 0.3, 0.18))], scale=0.59, heads=H, body=body, attachments=attachments, step=0.0055, target=4330, nose=NOSE, feet=FEET,
            height=1.27)
