"""A red fox, about 0.38 m at the shoulder: the wolf's frame on shorter,
finer legs, a slimmer body, a long narrow muzzle, big ears and a brush
nearly as long as the body. Laid out at wolf size, scaled down."""

import numpy as np
import mesh as M
import wolf as W

LEG = 0.5


def f(p):
    x, y, z = p
    y2 = y * 0.74 if y < LEG else y - LEG * 0.26
    # the muzzle drawn out and narrowed
    if z > 0.8:
        z = z + (z - 0.8) * 0.12
    return np.array([x * (0.88 if z < 0.75 else 0.8 if z < 0.84 else 0.7), y2, z])


def S(p):
    x, y, z = p
    return np.array([0.86 if z < 0.75 else 0.78 if z < 0.82 else 0.66, 0.74 if y < LEG else 1.0 if z < 0.82 else 0.85, 1.0 if z < 0.8 else 1.06]) * (
        0.8 if y < LEG else 1.0)


H = {k: tuple(f(np.array(v))) for k, v in W.SPEC["heads"].items()}
H["tail1"], H["tail2"], H["tail3"] = (0, 0.585, -0.5), (0, 0.47, -0.68), (0, 0.33, -0.84)
NOSE = tuple(f(np.array(W.SPEC["nose"])))
FEET = {k: tuple(f(np.array(v))) for k, v in W.FEET.items()}
EYE = f(W.g(W.EYE))


def body():
    B = W.body()
    B.drop("tail")
    B.warp(f, S)
    # the brush: thick, carried low and straight out
    B.chain([(0, 0.585, -0.47), (0, 0.53, -0.58), (0, 0.45, -0.7), (0, 0.37, -0.81), (0, 0.31, -0.9), (0, 0.28, -0.96)],
            [0.03, 0.06, 0.08, 0.08, 0.06, 0.02], ["tail1", "tail1", "tail2", "tail2", "tail3", "tail3"], k=0.04)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        base = f(W.g([0.045 * s, 0.9, 0.672]))
        V, F, inner = M.leaf(base, np.array([0.3 * s, 1, -0.05]), np.array([-s, 0.3 * s, 0.35 * s]), 0.15, 0.058, 0.03,
                             0.008, rows=5, cols=4, tip=0.9, tri=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        e = EYE * np.array([s, 1, 1])
        V, F = M.ball(np.array([e[0] * 0.85, e[1], e[2] - 0.006]), 0.0118, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    rng = np.random.default_rng(5)
    out = []
    path = np.array([[0, 0.585, -0.47], [0, 0.53, -0.58], [0, 0.45, -0.7], [0, 0.37, -0.81], [0, 0.31, -0.9]])
    for s in (1, -1):
        for t in np.linspace(0.15, 0.95, 5):
            i = min(int(t * 4), 3)
            u = t * 4 - i
            c = path[i] * (1 - u) + path[i + 1] * u
            d = path[i + 1] - path[i]
            root = M.surface_point(body, c, [s, 0.1, 0])
            out.append(dict(root=root, along=d / np.linalg.norm(d) + np.array([s * 0.35, 0, 0]),
                            side=np.array([0, 1, 0]), length=0.09 * rng.uniform(0.85, 1.15), width=0.08,
                            variant=1 if t > 0.85 else 0, bend=0.1))
        # cheek tufts
        c = f(W.g([0.06 * s, 0.81, 0.69]))
        root = M.surface_point(body, c - np.array([0.04 * s, 0, 0]), [s, -0.3, -0.2])
        out.append(dict(root=root, along=np.array([s * 0.6, -0.6, -0.6]), side=np.array([0, 0.5, -1]), length=0.05,
                        width=0.04, variant=2, bend=0.3))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    rust = np.array([0.72, 0.37, 0.13])
    col = rust * (0.88 + 0.24 * fbm(P, 6.0, 3, 2))[:, None]
    col *= (1 - 0.18 * ss(0.3, 0.8, N[:, 1]) * ss(0.5, 0.6, P[:, 1]))[:, None]
    # white chin, throat, chest and belly
    white = np.array([0.9, 0.87, 0.8])
    under = ss(-0.25, -0.65, N[:, 1]) * (1 - c.w("tail1", "tail2", "tail3")) * (1 - c.w("thigh_", "shin_", "hock_"))
    jaw = c.w("jaw") * ss(0.0, -0.5, N[:, 1]) + c.near(f(W.g((0.06, 0.8, 0.74))), 0.07, mirror=True) * 0.8
    throat = c.w("neck1", "neck2") * ss(0.1, -0.5, N[:, 1])
    pale = np.clip(under + jaw + throat, 0, 1)
    col = col * (1 - pale)[:, None] + white * pale[:, None]
    # black stockings, black backs of the ears, a white tail tip
    black = np.array([0.08, 0.065, 0.06])
    sock = ss(0.26, 0.16, P[:, 1]) * c.w("fore_", "cannon_", "toe_", "shin_", "hock_", "hoof_")
    col = col * (1 - sock)[:, None] + black * sock[:, None]
    tip = ss(0.33, 0.28, P[:, 1]) * c.w("tail3")
    col = col * (1 - tip)[:, None] + white * tip[:, None]
    nose = ss(0.4, 0.75, c.near(NOSE, 0.03))
    col = col * (1 - nose)[:, None] + black * nose[:, None]
    pads = ss(0.012, 0.004, P[:, 1])
    col = col * (1 - pads)[:, None] + black * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.72, 0.48, 0.12])
    pupil = eye & (np.abs(P[:, 1] - EYE[1]) < 0.012) & (c.near(EYE * np.array([0.85, 1, 1]) + [0.01, 0, 0.004], 0.008,
                                                                 mirror=True) > 0.05)
    col[pupil] = 0.03
    col[tag == 4] = black
    col[tag == 6] = white * 0.92
    alpha = np.zeros(n)
    fur = dict(size=0.02, length=2.6, width=0.5, strength=1.2, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="fox", paint=paint, cards=cards,
            tufts=[((0.6, 0.3, 0.1), (0.82, 0.48, 0.2)), ((0.85, 0.8, 0.72), (0.95, 0.93, 0.88)),
                   ((0.85, 0.8, 0.72), (0.95, 0.93, 0.88)), ((0.6, 0.3, 0.1), (0.82, 0.48, 0.2))],
            scale=0.34, heads=H, body=body, attachments=attachments, step=0.0028, target=2600, nose=NOSE, feet=FEET,
            height=0.64, headzoom=1100, headat=tuple(f(np.array([0, 0.85, 0.8]))), levels=(900, 300))
