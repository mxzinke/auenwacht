"""A medieval nanny goat, about 0.72 m at the withers: lean and angular,
hip bones and spine showing over a full belly, scimitar horns, a beard, a
short tail turned up. Chamois coloured: brown with a black eel stripe,
black legs and face bands. Kids are the same goat, spotted. Metres, +z
ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.55, 0.0),
    "hips": (0, 0.7, -0.3),
    "spine": (0, 0.71, -0.02),
    "chest": (0, 0.69, 0.22),
    "neck1": (0, 0.68, 0.33),
    "neck2": (0, 0.78, 0.42),
    "head": (0, 0.86, 0.47),
    "jaw": (0, 0.79, 0.53),
    "ear_l": (0.042, 0.862, 0.48),
    "tail1": (0, 0.71, -0.43),
    "tail2": (0, 0.735, -0.47),
    "tail3": (0, 0.755, -0.495),
    "thigh_l": (0.08, 0.62, -0.33),
    "shin_l": (0.1, 0.42, -0.22),
    "hock_l": (0.075, 0.24, -0.37),
    "hoof_l": (0.07, 0.06, -0.33),
    "scap_l": (0.07, 0.71, 0.22),
    "upper_l": (0.08, 0.53, 0.3),
    "fore_l": (0.082, 0.37, 0.22),
    "cannon_l": (0.072, 0.19, 0.24),
    "toe_l": (0.07, 0.06, 0.255),
}
NOSE = (0, 0.728, 0.685)
FEET = {"fore": (0.07, 0, 0.27), "hind": (0.07, 0, -0.31)}
EYE = (0.042, 0.832, 0.548)
# laid out long, then the trunk drawn together: behind CUT shortened
CUT, SHORT = 0.3, 0.88


def f(p):
    x, y, z = p
    return np.array([x, y, CUT + (z - CUT) * SHORT if z < CUT else z]) - [0, 0, (1 - SHORT) * 0.17]


def unf(P):
    Q = P.copy()
    z = Q[:, 2] + (1 - SHORT) * 0.17
    Q[:, 2] = np.where(z < CUT, CUT + (z - CUT) / SHORT, z)
    return Q


def S(p):
    return np.array([1, 1, SHORT if p[2] < CUT else 1])


def body():
    B = Body()
    # trunk: a narrow chest, the rumen swelling low behind it, a bony back
    B.ell((0, 0.57, 0.13), (0.125, 0.165, 0.22), "chest", k=0.07)
    B.ell((0, 0.53, -0.12), (0.15, 0.165, 0.24), "spine", k=0.08)
    B.ell((0, 0.665, -0.15), (0.095, 0.065, 0.2), "spine", k=0.06)
    B.ell((0, 0.665, -0.33), (0.1, 0.075, 0.12), "hips", k=0.06)
    B.ell((0.085, 0.705, -0.27), (0.03, 0.025, 0.03), "hips", k=0.03, mirror=True)
    B.ell((0.045, 0.69, -0.42), (0.025, 0.025, 0.025), "hips", k=0.025, mirror=True)
    B.ell((0, 0.715, -0.04), (0.035, 0.025, 0.33), "spine", k=0.04)
    # square across the back and loins
    B.box((0, 0.61, -0.1), (0.115, 0.09, 0.24), "spine", k=0.05, rnd=0.06)
    B.ell((0, 0.72, 0.2), (0.045, 0.05, 0.12), "chest", k=0.05)
    B.ell((0.075, 0.6, 0.25), (0.035, 0.11, 0.07), "scap_l", k=0.04, R=rot(pitch=0.45), mirror=True)
    B.ell((0, 0.47, 0.3), (0.065, 0.075, 0.07), "chest", k=0.05)
    # the hollow before the hip
    B.ell((0.135, 0.6, -0.24), (0.04, 0.06, 0.05), "spine", k=0.05, sub=True, mirror=True)
    # neck: flat-sided, the throat in front
    B.cone((0, 0.63, 0.29), (0, 0.79, 0.44), 0.075, 0.05, ("neck1", "neck2"), k=0.05)
    B.ell((0, 0.68, 0.38), (0.05, 0.085, 0.06), "neck1", k=0.05, R=rot(pitch=-0.6))
    # head: a narrow skull, straight face, a soft muzzle, beard on the chin
    B.ell((0, 0.857, 0.49), (0.048, 0.042, 0.05), "head", k=0.03)
    B.ell((0, 0.842, 0.53), (0.043, 0.038, 0.05), "head", k=0.03)
    B.cone((0, 0.83, 0.535), (0, 0.745, 0.66), 0.038, 0.025, "head", k=0.025)
    B.ell((0, 0.733, 0.668), (0.025, 0.025, 0.024), "head", k=0.016)
    B.ell((0.011, 0.735, 0.69), (0.005, 0.004, 0.006), "head", k=0.004, R=rot(yaw=0.5), sub=True, mirror=True)
    B.ell((0, 0.718, 0.605), (0.023, 0.018, 0.066), "jaw", k=0.022, R=rot(pitch=0.55))
    B.ell((0.03, 0.79, 0.545), (0.016, 0.028, 0.034), "jaw", k=0.022, mirror=True)
    B.ell((0, 0.69, 0.585), (0.014, 0.035, 0.018), "jaw", k=0.02, R=rot(pitch=0.2))
    Q.eye_socket(B, EYE, 0.012, yaw=0.45)
    # legs: long, dry, knobbly
    Q.foreleg(B, H, (0.04, 0.027, 0.018, 0.012, 0.013))
    Q.hindleg(B, H, (0.055, 0.033, 0.019, 0.012, 0.013), haunch=0.85)
    Q.hoof(B, 0.07, 0.265, "toe_l", 0.015, 0.03)
    Q.hoof(B, 0.07, -0.32, "hoof_l", 0.015, 0.03)
    Q.tail(B, [(0, 0.7, -0.42), (0, 0.72, -0.46), (0, 0.74, -0.485)], [0.02, 0.02, 0.012], k=0.02)
    B.warp(f, S)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        V, F, inner = M.leaf(f([0.04 * s, 0.865, 0.482]), np.array([s, 0.12, -0.3]),
                             np.array([0, s, 0.2 * s]), 0.085, 0.024, 0.012, 0.006, rows=5, cols=4, tip=0.8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        # strong scimitar horns sweeping back
        path = [f(p) for p in [(0.022 * s, 0.878, 0.497), (0.032 * s, 0.935, 0.478), (0.047 * s, 0.976, 0.432),
                               (0.063 * s, 0.99, 0.376), (0.079 * s, 0.984, 0.322), (0.088 * s, 0.968, 0.284)]]
        V, F = M.tube(path, [0.025, 0.021, 0.017, 0.012, 0.007, 0.0], sides=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 2)))
        V, F = M.ball(f([EYE[0] * s * 0.93, EYE[1], EYE[2]]), 0.0115, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    out = []
    for k in range(3):
        a = (k - 1) * 0.6
        out.append(dict(root=f([0.006 * (k - 1), 0.672, 0.588]), along=np.array([np.sin(a) * 0.3, -1, -0.15]),
                        side=np.array([np.cos(a), 0, np.sin(a)]), length=0.07, width=0.035, variant=0, bend=0.15))
    for k in range(2):
        a = k * 1.57
        out.append(dict(root=f([0, 0.75, -0.5]), along=np.array([0, 0.6, -1]),
                        side=np.array([np.cos(a), np.sin(a) * 0.5, 0]), length=0.06, width=0.04, variant=0, bend=0.3))
    return out


def paint(c):
    from paint import fbm, smoothstep

    c.P = unf(c.P)
    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    brown = np.array([0.5, 0.33, 0.19])
    col = brown * (0.9 + 0.2 * fbm(P, 7.0, 3, 2))[:, None]
    black = np.array([0.09, 0.075, 0.065])
    # the eel stripe, belly, legs below knee and hock, bands down the face
    eel = smoothstep(0.03, 0.012, np.abs(P[:, 0])) * smoothstep(0.66, 0.7, P[:, 1]) * (1 - c.w("head", "jaw", "neck2"))
    belly = smoothstep(-0.55, -0.8, N[:, 1]) * c.w("spine", "chest", "hips")
    legs = smoothstep(0.3, 0.24, P[:, 1]) * c.w("fore_", "cannon_", "toe_", "shin_", "hock_", "hoof_")
    front = smoothstep(0.3, 0.7, N[:, 2]) * c.w("fore_", "cannon_") * 0.8
    face = np.clip(c.near((0.025, 0.8, 0.6), 0.075, mirror=True) * 1.6, 0, 1) * smoothstep(0.2, 0.7, np.abs(N[:, 0])) \
        * c.w("head", "jaw")
    beard = c.near((0, 0.685, 0.585), 0.04)
    dark = np.clip(eel + belly + legs + front + face + beard, 0, 1)
    col = col * (1 - dark)[:, None] + black * dark[:, None]
    pale = smoothstep(0.2, 0.6, c.near((0, 0.733, 0.68), 0.035)) * 0.6
    col = col * (1 - pale)[:, None] + np.array([0.55, 0.45, 0.4]) * pale[:, None]
    hoof = smoothstep(0.04, 0.03, P[:, 1]) * (tag == 0)
    col = col * (1 - hoof)[:, None] + np.array([0.12, 0.1, 0.09]) * hoof[:, None]
    eye = tag == 1
    col[eye] = np.array([0.7, 0.55, 0.2])
    pupil = eye & (np.abs(P[:, 1] - EYE[1]) < 0.0035) & (c.near((EYE[0] * 0.93 + 0.011, EYE[1], EYE[2] + 0.002), 0.009,
                                                                 mirror=True) > 0.02)
    col[pupil] = 0.03
    horn = tag == 2
    hb = np.clip((P[:, 1] - 0.88) / 0.1, 0, 1)
    # ridged horn, rings across it, paler towards the points
    ring = 0.85 + 0.15 * np.sin(np.linalg.norm(P - [0, 0.88, 0.497], axis=1) * 260)
    col[horn] = (np.array([0.36, 0.3, 0.24]) * (1 - 0.4 * hb[:, None]) * ring[:, None] + 0.12 * hb[:, None])[horn]
    col[tag == 4] = brown * 0.85
    col[tag == 6] = np.array([0.62, 0.48, 0.42])
    # the kids' spots
    body_bones = c.w("spine", "chest", "hips", "neck1", "thigh_", "scap_")
    marks = smoothstep(0.6, 0.66, fbm(P * np.array([1, 1.4, 1]), 26.0, 2, 9)) * body_bones * smoothstep(-0.3, 0.2, N[:, 1])
    alpha = np.zeros(n)
    fur = dict(size=0.018, length=2.4, width=0.45, strength=1.1,
               where=((tag == 0) | (tag == 4)) * (1 - hoof) * (1 - pale), marks=marks)
    return col, alpha, fur


SPEC = dict(name="goat", paint=paint, cards=cards,
            tufts=[((0.08, 0.07, 0.06), (0.22, 0.18, 0.15))] * 4,
            scale=0.57, heads={k: tuple(f(v)) for k, v in H.items()}, body=body, attachments=attachments, step=0.0032,
            target=3800, nose=tuple(f(NOSE)), feet={k: tuple(f(v)) for k, v in FEET.items()},
            height=0.72, headzoom=1400, headat=tuple(f((0, 0.8, 0.57))), levels=(1300, 380))
