"""A grey wolf, about 0.78 m at the shoulder: deep narrow chest, tucked
belly, long legs on four toes, a broad head with cheek ruffs, a bushy tail
carried low. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M

H = {
    "root": (0, 0, 0),
    "body": (0, 0.55, 0.0),
    "hips": (0, 0.71, -0.36),
    "spine": (0, 0.73, -0.05),
    "chest": (0, 0.72, 0.27),
    "neck1": (0, 0.74, 0.46),
    "neck2": (0, 0.81, 0.58),
    "head": (0, 0.86, 0.665),
    "jaw": (0, 0.8, 0.72),
    "ear_l": (0.055, 0.925, 0.665),
    "tail1": (0, 0.69, -0.49),
    "tail2": (0, 0.575, -0.545),
    "tail3": (0, 0.44, -0.61),
    "thigh_l": (0.095, 0.65, -0.41),
    "shin_l": (0.11, 0.43, -0.29),
    "hock_l": (0.085, 0.2, -0.47),
    "hoof_l": (0.08, 0.04, -0.41),
    "scap_l": (0.075, 0.76, 0.24),
    "upper_l": (0.095, 0.55, 0.37),
    "fore_l": (0.095, 0.37, 0.24),
    "cannon_l": (0.08, 0.11, 0.27),
    "toe_l": (0.078, 0.035, 0.3),
}
NOSE = (0, 0.82, 0.932)  # before growing the head, see g()
FEET = {"fore": (0.078, 0, 0.345), "hind": (0.08, 0, -0.365)}
EYE = (0.045, 0.867, 0.79)
# the head drawn a little larger and higher than first laid out
# and carried level with the back
HEADC, GROW, LIFT = np.array([0, 0.84, 0.68]), 1.22, np.array([0, -0.035, 0.0])
TAIL = [(0, 0.7, -0.47), (0, 0.6, -0.525), (0, 0.5, -0.58), (0, 0.4, -0.63), (0, 0.31, -0.675)]


def g(p):
    return HEADC + (np.array(p, float) - HEADC) * GROW + LIFT


def body():
    B = Body()
    # trunk: deep keel of a chest, belly drawn up, a long loin
    B.ell((0, 0.57, 0.17), (0.14, 0.225, 0.26), "chest", k=0.08)
    B.ell((0, 0.68, 0.22), (0.125, 0.1, 0.2), "chest", k=0.07)
    B.ell((0, 0.655, -0.12), (0.11, 0.105, 0.23), "spine", k=0.09)
    B.ell((0, 0.71, -0.2), (0.095, 0.065, 0.2), "spine", k=0.06)
    B.ell((0, 0.68, -0.39), (0.105, 0.095, 0.14), "hips", k=0.06)
    B.ell((0, 0.755, 0.27), (0.07, 0.05, 0.14), "chest", k=0.06)
    B.ell((0.085, 0.63, 0.3), (0.045, 0.13, 0.085), "scap_l", k=0.05, R=rot(pitch=0.5), mirror=True)
    B.ell((0, 0.47, 0.33), (0.07, 0.09, 0.08), "chest", k=0.06)
    # a strong neck in a thick collar of fur
    B.cone((0, 0.68, 0.4), (0, 0.77, 0.62), 0.135, 0.1, ("neck1", "neck2"), k=0.08)
    B.ell((0, 0.77, 0.47), (0.095, 0.07, 0.14), ("neck1", "neck2"), k=0.07, R=rot(pitch=-0.4))
    B.ell((0, 0.67, 0.49), (0.13, 0.15, 0.11), "neck1", k=0.08, R=rot(pitch=-0.5))
    B.ell((0, 0.74, 0.56), (0.12, 0.11, 0.07), ("neck1", "neck2"), k=0.07, R=rot(pitch=-0.3))
    # head: broad skull and cheekbones, a marked stop under the brows, a
    # long tapering muzzle, the cheek ruff flaring back into the mane
    B.ell((0, 0.872, 0.7), (0.064, 0.056, 0.082), "head", k=0.04)
    B.ell((0.056, 0.842, 0.745), (0.028, 0.03, 0.048), "head", k=0.03, R=rot(yaw=0.35), mirror=True)
    B.ell((0.068, 0.81, 0.685), (0.036, 0.06, 0.05), "head", k=0.04, R=rot(pitch=-0.3), mirror=True)
    B.ell((0.033, 0.893, 0.772), (0.028, 0.019, 0.028), "head", k=0.02, R=rot(yaw=0.3), mirror=True)
    B.ell((0, 0.878, 0.79), (0.03, 0.026, 0.032), "head", k=0.022, R=rot(pitch=0.6))
    B.cone((0, 0.84, 0.79), (0, 0.835, 0.905), 0.04, 0.025, "head", k=0.025)
    B.box((0, 0.843, 0.85), (0.027, 0.026, 0.065), "head", k=0.02, R=rot(pitch=0.1), rnd=0.02)
    B.ell((0, 0.828, 0.918), (0.021, 0.018, 0.016), "head", k=0.01)
    B.ell((0.008, 0.822, 0.93), (0.005, 0.004, 0.006), "head", k=0.004, sub=True, mirror=True)
    B.ell(EYE, (0.014, 0.009, 0.013), "head", k=0.006, sub=True, R=rot(yaw=0.4, roll=-0.25), mirror=True)
    B.box((0, 0.808, 0.79), (0.024, 0.014, 0.075), "jaw", k=0.03, R=rot(pitch=0.06), rnd=0.013)
    B.ell((0.046, 0.879, 0.792), (0.014, 0.006, 0.017), "head", k=0.006, R=rot(yaw=0.4, roll=-0.25), mirror=True)
    # front legs
    B.cone(H["upper_l"], H["fore_l"], 0.072, 0.05, "upper_l", k=0.04, mirror=True)
    B.ell((0.095, 0.42, 0.21), (0.04, 0.065, 0.045), "upper_l", k=0.03, mirror=True)
    B.cone(H["fore_l"], H["cannon_l"], 0.048, 0.033, "fore_l", k=0.025, mirror=True)
    B.ell((0.09, 0.32, 0.25), (0.034, 0.065, 0.034), "fore_l", k=0.02, mirror=True)
    B.ell(H["cannon_l"], (0.026, 0.028, 0.026), ("fore_l", "cannon_l"), k=0.012, mirror=True)
    B.cone(H["cannon_l"], H["toe_l"], 0.028, 0.028, "cannon_l", k=0.012, mirror=True)
    paw(B, 0.078, 0.33, "toe_l")
    # hind legs: a heavy thigh, a slim shank, a long foot
    B.ell((0.088, 0.56, -0.37), (0.078, 0.16, 0.13), "thigh_l", k=0.06, R=rot(pitch=-0.35), mirror=True)
    B.cone(H["thigh_l"], H["shin_l"], 0.07, 0.05, "thigh_l", k=0.04, mirror=True)
    B.cone(H["shin_l"], H["hock_l"], 0.055, 0.028, "shin_l", k=0.03, mirror=True)
    B.ell((0.1, 0.36, -0.37), (0.04, 0.075, 0.05), "shin_l", k=0.03, R=rot(pitch=-0.7), mirror=True)
    B.ell((0.085, 0.205, -0.49), (0.022, 0.028, 0.026), ("shin_l", "hock_l"), k=0.012, mirror=True)
    B.cone(H["hock_l"], H["hoof_l"], 0.027, 0.027, "hock_l", k=0.012, mirror=True)
    paw(B, 0.08, -0.385, "hoof_l")
    # tail: bushy, carried low
    B.grow(("head", "jaw"), HEADC, GROW, LIFT)
    # the tail hangs straight and thick
    B.chain(TAIL, [0.036, 0.056, 0.062, 0.056, 0.03], ["tail1", "tail1", "tail2", "tail3", "tail3"], k=0.03)
    return B


def paw(B, x, z, bone):
    B.ell((x, 0.027, z), (0.034, 0.027, 0.046), bone, k=0.012, mirror=True)
    for s in (-1, 1):
        B.box((x + s * 0.009, 0.03, z + 0.03), (0.0015, 0.016, 0.014), bone, k=0.004, rnd=0.001, sub=True,
              mirror=True)


def attachments(names):
    out = []
    for s in (1, -1):
        along = np.array([0.4 * s, 1, -0.1])
        V, F, inner = M.leaf(g([0.047 * s, 0.9, 0.675]), along, np.cross(np.array([0.35 * s, 0, 1]), along),
                             0.088, 0.042, 0.022, 0.01, rows=5, cols=4, tip=0.85,
                             tri=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(g([EYE[0] * s * 0.84, EYE[1] - 0.001, EYE[2] - 0.006]), 0.0105 * GROW, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    """Tufts at the outline: the ruff and cheeks, chest, belly, britches and
    the brush of the tail."""
    rng = np.random.default_rng(4)
    out = []

    def add(c, d, along, length, width, variant, bend=0.25, lift=0.35):
        root = M.surface_point(body, c, d) - np.asarray(d, float) / np.linalg.norm(d) * 0.006
        n = body.gradient(root[None])[0]
        a = np.asarray(along, float)
        a = a / np.linalg.norm(a)
        side = np.cross(n, a)
        side /= np.linalg.norm(side) + 1e-9
        tilt = rng.uniform(-0.5, 0.5)
        side = side * np.cos(tilt) + n * np.sin(tilt)
        out.append(dict(root=root, along=a + n * lift, side=side, length=length * rng.uniform(0.85, 1.15),
                        width=width, variant=variant, bend=bend))

    for s in (1, -1):
        # the ruff hangs free only under the throat
        for a in np.linspace(2.0, 2.7, 3):
            d = np.array([s * np.sin(a), np.cos(a), 0.25])
            add((0, 0.72, 0.48), d, [s * np.sin(a) * 0.3, -0.6, -1], 0.11, 0.06, 0)
        # britches at the back of the thigh, a fringe under the belly
        for k in range(3):
            add((s * 0.06, 0.55 - 0.04 * k, -0.4), [s * 0.4, 0, -1], [0, -1, -0.5], 0.06, 0.04, 1)
        for k in range(3):
            add((s * 0.03, 0.6, 0.05 - 0.1 * k), [s * 0.4, -1, 0], [0, -1, -0.3], 0.05, 0.05, 1)
        # the brush: tufts along both sides of the tail
        for k, t in enumerate(np.linspace(0.2, 0.9, 5)):
            path = np.array(TAIL)
            i = min(int(t * 4), 3)
            f = t * 4 - i
            c = path[i] * (1 - f) + path[i + 1] * f
            dirn = path[i + 1] - path[i]
            # laid along the tail: standing off, they read as fins
            add(c, [s, 0, 0.1], dirn, 0.075, 0.07, 3 if t > 0.8 else 2, bend=0.1, lift=0.1)
    for k in range(3):
        add((0, 0.5, 0.3 - 0.05 * k), [0, -0.6, 1], [0, -1, 0.1], 0.07, 0.06, 1)
    return out


def paint(c):
    from paint import fbm, smoothstep

    tag = c.tag
    n = len(c.P)
    hw = np.clip(c.w("head", "jaw", "ear_"), 0, 1)[:, None]
    c.P = c.P * (1 - hw) + ((c.P - LIFT - HEADC) / GROW + HEADC) * hw
    P = c.P
    y = P[:, 1]
    # tawny grey sides, a grizzled dark saddle, cream below
    tawny = np.array([0.58, 0.53, 0.46])
    col = tawny * (0.9 + 0.2 * fbm(P, 6.0, 3, 2))[:, None]
    up = np.clip(c.N[:, 1], 0, 1)
    saddle = smoothstep(0.35, 0.85, up) * smoothstep(0.55, 0.72, y) * (1 - c.w("head", "jaw", "neck2") * 0.6)
    grizzle = fbm(P, 22.0, 2, 5)
    col = col * (1 - 0.55 * saddle * (0.6 + 0.8 * grizzle))[:, None]
    cream = np.array([0.86, 0.82, 0.74])
    below = smoothstep(-0.1, -0.55, c.N[:, 1]) * (1 - c.w("tail1", "tail2", "tail3"))
    inner_leg = smoothstep(0.2, 0.7, -np.sign(P[:, 0]) * c.N[:, 0]) * c.w("fore_", "cannon_", "shin_", "hock_",
                                                                         "upper_", "thigh_")
    pale = np.clip(below + inner_leg * 0.8, 0, 1)
    col = col * (1 - pale)[:, None] + cream * pale[:, None]
    # the mask: white cheeks, lips and throat, darker brow and muzzle top
    head = c.w("head", "jaw")
    mask = head * smoothstep(-0.05, -0.5, c.N[:, 1]) + 0.95 * smoothstep(0.2, 0.6, c.near((0.07, 0.81, 0.72), 0.07,
                                                                                          mirror=True))
    # pale brows over the eyes and the sides of the muzzle
    mask += 0.7 * smoothstep(0.3, 0.7, c.near((0.045, 0.884, 0.79), 0.022, mirror=True))
    mask += 0.6 * smoothstep(0.2, 0.6, c.near((0.022, 0.83, 0.86), 0.04, mirror=True)) * smoothstep(0.3, -0.2,
                                                                                                    c.N[:, 1])
    mask += smoothstep(0.2, 0.8, c.near((0, 0.72, 0.6), 0.1)) * smoothstep(0.0, -0.5, c.N[:, 1]) * 0.7
    mask = np.clip(mask, 0, 1)
    col = col * (1 - mask)[:, None] + np.array([0.9, 0.88, 0.82]) * mask[:, None]
    brow = c.near((0, 0.84, 0.86), 0.06) * smoothstep(0.3, 0.8, c.N[:, 1])
    col *= (1 - 0.45 * np.clip(brow, 0, 1))[:, None]
    # dark line down the front of the fore legs, black tail tip and nose
    stripe = c.w("fore_", "cannon_") * smoothstep(0.5, 0.9, c.N[:, 2]) * 0.5
    col *= (1 - stripe)[:, None]
    tip = smoothstep(0.38, 0.32, y) * c.w("tail3")
    col = col * (1 - tip)[:, None] + np.array([0.08, 0.07, 0.065]) * tip[:, None]
    nose = smoothstep(0.4, 0.75, c.near((0, 0.82, 0.925), 0.03))
    col = col * (1 - nose)[:, None] + np.array([0.07, 0.06, 0.06]) * nose[:, None]
    lip = smoothstep(0.5, 0.9, c.near((0, 0.805, 0.86), 0.08)) * smoothstep(0.005, 0.0, np.abs(P[:, 1] - 0.806))
    col *= (1 - 0.8 * lip)[:, None]
    pads = smoothstep(0.012, 0.004, y)
    col = col * (1 - pads)[:, None] + np.array([0.12, 0.1, 0.09]) * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.62, 0.45, 0.16])
    pupil = eye & (c.near((EYE[0] * 0.84 + 0.006, EYE[1], EYE[2] + 0.009), 0.006, mirror=True) > 0.05)
    col[pupil] = 0.03
    glint = eye & (c.near((EYE[0] * 0.84 + 0.007, EYE[1] + 0.004, EYE[2] + 0.008), 0.003, mirror=True) > 0.1)
    col[glint] = 0.8
    ear = tag == 4
    rim = smoothstep(0.95, 0.975, P[:, 1])
    col[ear] = (np.array([0.5, 0.45, 0.38]) * (1 - 0.6 * rim[:, None]))[ear]
    col[tag == 6] = np.array([0.7, 0.64, 0.56])
    alpha = np.zeros(n)
    fur = dict(size=0.022, length=2.6, width=0.5, strength=1.25,
               where=((tag == 0) | (tag == 4) | (tag == 6)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="wolf", paint=paint, cards=cards,
            tufts=[((0.45, 0.4, 0.33), (0.72, 0.68, 0.6)), ((0.75, 0.71, 0.63), (0.92, 0.9, 0.85)),
                   ((0.5, 0.45, 0.38), (0.66, 0.62, 0.55)), ((0.45, 0.4, 0.34), (0.16, 0.14, 0.12))], scale=0.56, heads={**H, "head": tuple(g(H["head"])), "jaw": tuple(g(H["jaw"])), "ear_l": tuple(g(H["ear_l"]))}, body=body, attachments=attachments, step=0.0028,
            target=3900, nose=tuple(g(NOSE)), feet=FEET, height=0.76, headzoom=850, headat=(0, 0.85, 0.78), levels=(1300, 380))
