"""A small medieval ewe, about 0.66 m at the withers, in a full fleece:
a round woolly barrel on clean thin legs, a long bare face, ears held out
level. Black sheep are the same ewe with a dark tint. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.5, 0.0),
    "hips": (0, 0.62, -0.28),
    "spine": (0, 0.64, -0.02),
    "chest": (0, 0.62, 0.2),
    "neck1": (0, 0.62, 0.33),
    "neck2": (0, 0.7, 0.43),
    "head": (0, 0.765, 0.5),
    "jaw": (0, 0.69, 0.54),
    "ear_l": (0.045, 0.765, 0.515),
    "tail1": (0, 0.61, -0.43),
    "tail2": (0, 0.5, -0.47),
    "tail3": (0, 0.38, -0.48),
    "thigh_l": (0.08, 0.55, -0.32),
    "shin_l": (0.1, 0.36, -0.21),
    "hock_l": (0.075, 0.21, -0.36),
    "hoof_l": (0.07, 0.055, -0.32),
    "scap_l": (0.07, 0.64, 0.2),
    "upper_l": (0.085, 0.47, 0.28),
    "fore_l": (0.085, 0.33, 0.2),
    "cannon_l": (0.075, 0.17, 0.22),
    "toe_l": (0.072, 0.055, 0.235),
}
NOSE = (0, 0.655, 0.705)
FEET = {"fore": (0.072, 0, 0.255), "hind": (0.07, 0, -0.3)}
EYE = (0.046, 0.738, 0.578)


def fleece(B):
    """The fleece: a barrel over ribs and loin, carried down over the arms
    and thighs, with locks standing out of the outline."""
    B.ell((0, 0.53, -0.05), (0.205, 0.195, 0.43), "spine", k=0.1)
    B.ell((0, 0.53, 0.17), (0.18, 0.2, 0.2), "chest", k=0.1)
    B.ell((0, 0.54, -0.3), (0.19, 0.18, 0.17), "hips", k=0.08)
    B.ell((0, 0.67, -0.08), (0.14, 0.06, 0.3), "spine", k=0.08)
    B.ell((0.1, 0.43, 0.24), (0.06, 0.1, 0.07), "upper_l", k=0.07, mirror=True)
    B.ell((0.11, 0.44, -0.28), (0.075, 0.12, 0.11), "thigh_l", k=0.08, mirror=True)
    B.cone((0, 0.57, 0.26), (0, 0.71, 0.44), 0.14, 0.085, ("neck1", "neck2"), k=0.08)
    B.ell((0, 0.6, 0.36), (0.1, 0.12, 0.1), "neck1", k=0.07)
    # big uneven tufts standing out of the outline, a few small between
    rng = np.random.default_rng(2)
    for i in range(58):
        a, b = rng.uniform(0, 2 * np.pi), rng.uniform(-0.48, 0.3)
        c = np.array([0, 0.53, b])
        d = np.array([np.cos(a), np.sin(a) * 1.05, rng.uniform(-0.2, 0.2)])
        if d[1] < -0.65:
            continue
        p = M.surface_point(B, c, d)
        bone = "chest" if b > 0.1 else "spine" if b > -0.2 else "hips"
        r = rng.uniform(0.04, 0.068) if i % 3 else rng.uniform(0.025, 0.035)
        e = rng.uniform(0.7, 1.15, 3)
        B.ell(p - d / np.linalg.norm(d) * r * 0.55, (r * e[0], r * 0.8 * e[1], r * e[2]), bone, k=0.035,
              R=rot(yaw=rng.uniform(0, np.pi)))


def body():
    B = Body()
    fleece(B)
    # head: a woolly poll, a long bare face, the muzzle, lids and nostrils
    B.ell((0, 0.765, 0.505), (0.055, 0.045, 0.05), "head", k=0.035)
    # a cap of wool on the poll, reaching down the forehead
    B.ell((0, 0.778, 0.528), (0.05, 0.03, 0.05), "head", k=0.03, R=rot(pitch=0.4))
    B.ell((0, 0.768, 0.562), (0.04, 0.024, 0.04), "head", k=0.025, R=rot(pitch=0.55))
    B.ell((0, 0.738, 0.545), (0.048, 0.05, 0.055), "head", k=0.035)
    B.cone((0, 0.735, 0.56), (0, 0.672, 0.678), 0.042, 0.028, "head", k=0.03)
    B.ell((0, 0.718, 0.6), (0.032, 0.022, 0.05), "head", k=0.02, R=rot(pitch=0.5))
    B.ell((0, 0.668, 0.688), (0.03, 0.03, 0.026), "head", k=0.018)
    B.ell((0.012, 0.67, 0.71), (0.006, 0.004, 0.006), "head", k=0.004, R=rot(yaw=0.4), sub=True, mirror=True)
    B.ell((0, 0.652, 0.615), (0.027, 0.02, 0.06), "jaw", k=0.025, R=rot(pitch=0.45))
    B.ell((0.033, 0.705, 0.575), (0.018, 0.03, 0.035), "jaw", k=0.025, mirror=True)
    Q.eye_socket(B, EYE, 0.0135, yaw=0.5)
    # legs: slender and clean below the fleece
    Q.foreleg(B, H, (0.045, 0.03, 0.019, 0.014, 0.014), muscle=0.9)
    Q.hindleg(B, H, (0.06, 0.036, 0.02, 0.014, 0.014), haunch=0.8)
    Q.hoof(B, 0.072, 0.245, "toe_l", 0.016, 0.03)
    Q.hoof(B, 0.07, -0.31, "hoof_l", 0.016, 0.03)
    # a long woolly tail
    Q.tail(B, [(0, 0.62, -0.42), (0, 0.55, -0.47), (0, 0.45, -0.49), (0, 0.36, -0.49)], [0.035, 0.04, 0.035, 0.025],
           k=0.03)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        V, F, inner = M.leaf(np.array([0.045 * s, 0.765, 0.515]), np.array([s, -0.05, -0.15]),
                             np.array([0, s, 0.35 * s]), 0.085, 0.026, 0.012, 0.006, rows=5, cols=4, tip=0.8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.94, EYE[1], EYE[2]]), 0.013, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def paint(c):
    from paint import fbm, smoothstep

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    # where the fleece grows: not on the face, ears and lower legs
    face = smoothstep(0.3, 0.8, c.w("head", "jaw")) * smoothstep(0.53, 0.6, P[:, 2])
    cap = smoothstep(0.738, 0.76, P[:, 1]) * smoothstep(0.615, 0.585, P[:, 2]) * smoothstep(0.2, 0.6, N[:, 1] + N[:, 2])
    face = face * (1 - cap)
    lower = smoothstep(0.37, 0.3, P[:, 1]) * c.w("fore_", "cannon_", "toe_", "shin_", "hock_", "hoof_")
    wool = np.clip(1 - face - lower, 0, 1) * (tag == 0)
    cream = np.array([0.86, 0.79, 0.64])
    dirt = np.array([0.66, 0.56, 0.42])
    low = smoothstep(0.55, 0.36, P[:, 1])
    col = cream * (0.93 + 0.14 * fbm(P, 9.0, 3, 3))[:, None]
    col = col * (1 - 0.6 * low)[:, None] + dirt * (0.6 * low)[:, None]
    # tips of the locks sun-bleached on the back, grey-brown in the creases
    col *= (1 + 0.06 * np.clip(N[:, 1], 0, 1))[:, None]
    skin = np.array([0.78, 0.7, 0.6]) * (0.92 + 0.12 * fbm(P, 20.0, 2, 4))[:, None]
    bare = 1 - wool
    col = col * wool[:, None] + skin * bare[:, None]
    nose = smoothstep(0.35, 0.8, c.near((0, 0.668, 0.705), 0.04))
    col = col * (1 - nose)[:, None] + np.array([0.52, 0.42, 0.4]) * nose[:, None]
    mouth = smoothstep(0.004, 0.0, np.abs(P[:, 1] - 0.645)) * smoothstep(0.6, 0.66, P[:, 2])
    col *= (1 - 0.5 * mouth)[:, None]
    hoof = smoothstep(0.04, 0.03, P[:, 1]) * (tag == 0)
    col = col * (1 - hoof)[:, None] + np.array([0.22, 0.18, 0.15]) * hoof[:, None]
    eye = tag == 1
    col[eye] = np.array([0.55, 0.42, 0.2])
    pupil = eye & (c.near((EYE[0] * 0.94 + 0.012, EYE[1], EYE[2] + 0.002), 0.006, mirror=True) > 0.02)
    col[pupil] = 0.04
    glint = eye & (c.near((EYE[0] * 0.94 + 0.01, EYE[1] + 0.005, EYE[2] + 0.004), 0.003, mirror=True) > 0.1)
    col[glint] = 0.8
    col[tag == 4] = skin[tag == 4]
    col[tag == 6] = np.array([0.72, 0.56, 0.5])
    alpha = np.zeros(n)
    hair = ((tag == 0) | (tag == 4)) * (1 - nose) * (1 - hoof)
    fur = dict(size=0.012, length=2.0, width=0.45, strength=0.8, where=hair * bare, curls=wool, lock=0.022, clump=0.07)
    return col, alpha, fur


SPEC = dict(name="sheep", paint=paint, scale=0.57, heads=H, body=body, attachments=attachments, step=0.0034,
            target=3900, nose=NOSE, feet=FEET, height=0.66, headzoom=1400, headat=(0, 0.72, 0.58), levels=(1300, 380),
            flow={"spine": (0, -0.6, -0.8), "chest": (0, -0.7, -0.6)})
