"""A brown hare, about 0.25 m at the shoulder as it stands: a long arched
back, heavy haunches over long hind feet, short fine forelegs, a blunt
head with big side eyes and long black-tipped ears. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.15, 0.0),
    "hips": (0, 0.2, -0.14),
    "spine": (0, 0.225, -0.03),
    "chest": (0, 0.2, 0.08),
    "neck1": (0, 0.2, 0.14),
    "neck2": (0, 0.235, 0.18),
    "head": (0, 0.258, 0.2),
    "jaw": (0, 0.225, 0.235),
    "ear_l": (0.014, 0.282, 0.205),
    "tail1": (0, 0.17, -0.23),
    "tail2": (0, 0.183, -0.255),
    "tail3": (0, 0.19, -0.267),
    "thigh_l": (0.045, 0.17, -0.15),
    "shin_l": (0.055, 0.1, -0.08),
    "hock_l": (0.045, 0.07, -0.19),
    "hoof_l": (0.04, 0.014, -0.12),
    "scap_l": (0.03, 0.21, 0.09),
    "upper_l": (0.035, 0.15, 0.11),
    "fore_l": (0.035, 0.1, 0.085),
    "cannon_l": (0.03, 0.04, 0.1),
    "toe_l": (0.03, 0.012, 0.11),
}
NOSE = (0, 0.236, 0.297)
FEET = {"fore": (0.03, 0, 0.125), "hind": (0.04, 0, -0.075)}
EYE = (0.028, 0.258, 0.24)


def body():
    B = Body()
    # trunk: an egg rising to the haunches, the back arched over it
    B.ell((0, 0.17, -0.05), (0.064, 0.072, 0.15), "spine", k=0.03)
    B.ell((0, 0.17, 0.06), (0.052, 0.06, 0.07), "chest", k=0.03)
    B.ell((0, 0.205, -0.08), (0.055, 0.042, 0.12), "spine", k=0.03)
    B.ell((0, 0.17, -0.17), (0.058, 0.06, 0.065), "hips", k=0.03)
    # neck and head: blunt, a cleft lip, big eyes on the sides
    B.cone((0, 0.18, 0.11), (0, 0.24, 0.185), 0.046, 0.036, ("neck1", "neck2"), k=0.025)
    B.ell((0, 0.258, 0.215), (0.031, 0.03, 0.04), "head", k=0.015)
    B.cone((0, 0.252, 0.23), (0, 0.237, 0.287), 0.03, 0.02, "head", k=0.015)
    B.ell((0, 0.238, 0.293), (0.015, 0.013, 0.011), "head", k=0.006)
    B.ell((0.021, 0.236, 0.24), (0.018, 0.021, 0.026), "jaw", k=0.012, mirror=True)
    B.ell((0, 0.219, 0.265), (0.014, 0.01, 0.025), "jaw", k=0.01, R=rot(pitch=0.3))
    B.box((0, 0.229, 0.302), (0.0012, 0.008, 0.006), "head", k=0.002, rnd=0.0008, sub=True)
    Q.eye_socket(B, EYE, 0.0095, yaw=0.6)
    # legs: fine in front; behind, a heavy thigh over a long foot
    Q.foreleg(B, H, (0.016, 0.011, 0.0075, 0.006, 0.006))
    Q.hindleg(B, H, (0.03, 0.017, 0.009, 0.008, 0.009), haunch=1.35)
    Q.paw(B, 0.03, 0.118, "toe_l", 0.0075)
    B.cone((0.04, 0.014, -0.125), (0.04, 0.01, -0.07), 0.01, 0.009, "hoof_l", k=0.006, mirror=True)
    Q.paw(B, 0.04, -0.07, "hoof_l", 0.009, toes=False)
    Q.tail(B, [(0, 0.17, -0.215), (0, 0.183, -0.245), (0, 0.19, -0.262)], [0.02, 0.022, 0.014], k=0.012)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        along = np.array([0.22 * s, 1, -0.45])
        front = np.array([0.6 * s, 0, 1])
        V, F, inner = M.leaf(np.array([0.014 * s, 0.278, 0.205]), along, np.cross(front, along), 0.125, 0.021, 0.011,
                             0.004, rows=7, cols=4, tip=0.6)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 1.02, EYE[1], EYE[2]]), 0.0092, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    brown = np.array([0.54, 0.41, 0.27])
    col = brown * (0.85 + 0.3 * fbm(P, 60.0, 2, 2))[:, None]
    # darker back, warmer flanks, white belly and chin, a pale ring round the eye
    col *= (1 - 0.25 * ss(0.3, 0.9, N[:, 1]) * (1 - c.w("head")))[:, None]
    belly = ss(-0.35, -0.75, N[:, 1]) * (1 - c.w("hoof_", "toe_"))
    chin = c.w("jaw") * ss(0.0, -0.5, N[:, 1])
    ring = ss(0.4, 0.8, c.near(EYE, 0.016, mirror=True)) * 0.7
    pale = np.clip(belly + chin + ring, 0, 1)
    col = col * (1 - pale)[:, None] + np.array([0.88, 0.85, 0.78]) * pale[:, None]
    # the tail: black above, white below
    tail = c.w("tail1", "tail2", "tail3")
    top = ss(-0.2, 0.3, N[:, 1] - N[:, 2] * 0.3)
    col = col * (1 - tail)[:, None] + (np.array([0.1, 0.09, 0.08]) * top[:, None] + np.array([0.9, 0.88, 0.84])
                                       * (1 - top)[:, None]) * tail[:, None]
    nose = ss(0.45, 0.85, c.near(NOSE, 0.012))
    col = col * (1 - nose)[:, None] + np.array([0.45, 0.33, 0.3]) * nose[:, None]
    eye = tag == 1
    col[eye] = np.array([0.6, 0.38, 0.1])
    pupil = eye & (c.near((EYE[0] * 1.02 + 0.008, EYE[1], EYE[2] + 0.002), 0.005, mirror=True) > 0.05)
    col[pupil] = 0.03
    glint = eye & (c.near((EYE[0] * 1.02 + 0.007, EYE[1] + 0.004, EYE[2] + 0.004), 0.002, mirror=True) > 0.1)
    col[glint] = 0.85
    # ears: the coat behind, pale inside, black at the tips
    ear = (tag == 4) | (tag == 6)
    tipk = ss(0.37, 0.39, P[:, 1])
    ec = np.where((tag == 6)[:, None], np.array([0.75, 0.68, 0.58]), brown * 0.95)
    ec = ec * (1 - tipk)[:, None] + np.array([0.07, 0.06, 0.05]) * tipk[:, None]
    col[ear] = ec[ear]
    alpha = np.zeros(n)
    fur = dict(size=0.008, length=2.3, width=0.5, strength=1.2, where=((tag == 0) | (tag == 4)) * (1 - nose))
    return col, alpha, fur


SPEC = dict(name="hare", paint=paint, scale=0.6, heads=H, body=body, attachments=attachments, step=0.0015,
            target=2300, nose=NOSE, feet=FEET, height=0.25, headzoom=3000, headat=(0, 0.26, 0.24), levels=(800, 260))
