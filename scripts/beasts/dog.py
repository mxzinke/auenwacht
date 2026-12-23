"""A farm dog, about 0.55 m at the shoulder: the wolf's frame on shorter
legs, a shorter, broader muzzle under a marked stop, half-dropped ears, a
tail carried up in a sickle, a smooth coat. Colours and white markings
per dog come from the coat mask. Laid out at wolf size, scaled down."""

import numpy as np
import mesh as M
import wolf as W

LEG, STOP = 0.5, 0.81


def f(p):
    x, y, z = p
    y2 = y * 0.86 if y < LEG else y - LEG * 0.14
    if z > STOP:
        z = STOP + (z - STOP) * 0.72
        x *= 1.08
    return np.array([x * 0.95, y2, z])


def S(p):
    x, y, z = p
    return np.array([0.95 * (1.08 if z > STOP else 1), 0.86 if y < LEG else 1, 0.72 if z > STOP else 1])


H = {k: tuple(f(np.array(v))) for k, v in W.SPEC["heads"].items()}
H["tail1"], H["tail2"], H["tail3"] = (0, 0.64, -0.48), (0, 0.72, -0.57), (0, 0.77, -0.63)
NOSE = tuple(f(np.array(W.SPEC["nose"])))
FEET = {k: tuple(f(np.array(v))) for k, v in W.FEET.items()}
EYE = f(W.g(W.EYE))


def body():
    B = W.body()
    B.drop("tail")
    B.warp(f, S)
    # the brow over a marked stop
    for s in (-1, 1):
        B.ell(f(W.g([0.033 * s, 0.892, 0.775])), (0.03, 0.022, 0.03), "head", k=0.02)
    B.chain([(0, 0.63, -0.46), (0, 0.68, -0.53), (0, 0.735, -0.585), (0, 0.775, -0.635), (0, 0.79, -0.67)],
            [0.03, 0.03, 0.028, 0.022, 0.012], ["tail1", "tail1", "tail2", "tail3", "tail3"], k=0.02)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        # half-dropped: up from the skull, then folded down by the cheek
        base = f(W.g([0.056 * s, 0.905, 0.665]))
        along = np.array([0.75 * s, -0.55, 0.12])
        front = np.array([0.6 * s, 0.5, 0.25])
        V, F, inner = M.leaf(base, along, np.cross(front, along), 0.11, 0.046, 0.016, 0.008, rows=6, cols=4, tip=0.8,
                             curl=-0.3)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        e = EYE * np.array([s, 1, 1])
        V, F = M.ball(np.array([e[0] * 0.86, e[1], e[2] - 0.006]), 0.0128, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    out = []
    # feathering under the tail and on the backs of the thighs
    for k in range(4):
        t = k / 3
        c = np.array([0, 0.66 + 0.1 * t, -0.5 - 0.12 * t])
        root = M.surface_point(body, c, [0, -1, -0.4])
        out.append(dict(root=root, along=np.array([0, -1, -0.6]), side=np.array([1, 0, 0]), length=0.06, width=0.05,
                        variant=0, bend=0.2))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    tan = np.array([0.6, 0.43, 0.27])
    col = tan * (0.9 + 0.2 * fbm(P, 5.0, 3, 2))[:, None]
    # darker saddle and muzzle top, pale below
    saddle = ss(0.3, 0.8, N[:, 1]) * ss(0.5, 0.6, P[:, 1]) * (1 - c.w("head", "jaw"))
    col *= (1 - 0.3 * saddle)[:, None]
    below = ss(-0.3, -0.75, N[:, 1]) * 0.4
    col = col * (1 - below)[:, None] + np.array([0.75, 0.62, 0.45]) * below[:, None]
    black = np.array([0.07, 0.06, 0.055])
    nose = ss(0.4, 0.75, c.near(NOSE, 0.032))
    col = col * (1 - nose)[:, None] + black * nose[:, None]
    lip = ss(0.004, 0.0, np.abs(P[:, 1] - (NOSE[1] - 0.03))) * ss(0.82, 0.86, P[:, 2])
    col *= (1 - 0.7 * lip)[:, None]
    pads = ss(0.012, 0.004, P[:, 1])
    col = col * (1 - pads)[:, None] + black * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.35, 0.2, 0.08])
    glint = eye & (c.near(EYE * np.array([0.86, 1, 1]) + [0.008, 0.006, 0.004], 0.004, mirror=True) > 0.1)
    col[glint] = 0.8
    col[tag == 4] = tan * 0.8
    col[tag == 6] = np.array([0.65, 0.5, 0.42])
    # where white may show: chest, muzzle and blaze, paws, tail tip; blotches
    chest = ss(0.0, 0.6, c.near((0, 0.47, 0.32), 0.14)) * ss(0.2, 0.7, N[:, 2] - N[:, 1] * 0.5)
    muzzle = c.w("jaw") + ss(0.3, 0.8, c.near(NOSE, 0.07)) + 0.8 * ss(0.012, 0.0, np.abs(P[:, 0])) * c.w("head")
    paws = ss(0.17, 0.1, P[:, 1])
    tip = c.w("tail3") * ss(0.755, 0.785, P[:, 1])
    blot = fbm(P * np.array([1, 1.3, 1]), 3.0, 4, 11)
    alpha = np.clip(0.25 + 0.7 * chest + 0.6 * muzzle + 0.75 * paws + 0.6 * tip + 1.6 * (blot - 0.5), 0, 1)
    alpha *= (1 - nose) * (tag != 1)
    fur = dict(size=0.016, length=2.2, width=0.5, strength=0.9, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="dog", paint=paint, cards=cards,
            tufts=[((0.5, 0.36, 0.22), (0.68, 0.52, 0.36))] * 4,
            scale=0.46, heads=H, body=body, attachments=attachments, step=0.0028, target=3300, nose=NOSE, feet=FEET,
            height=0.69, headzoom=1200, headat=tuple(f(np.array([0, 0.85, 0.8]))), levels=(1100, 340))
