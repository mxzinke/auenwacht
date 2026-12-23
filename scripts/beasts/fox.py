"""A red fox, 0.38 m at the shoulder: a light body with a smooth belly
line on slim black-stockinged legs, a narrow head with a short pointed
muzzle, white cheeks and throat, broad triangular ears dark only behind,
and the brush: thick, carried low, nearly as long as the body, with a
white tip. Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.27, -0.02),
    "hips": (0, 0.33, -0.2),
    "spine": (0, 0.35, -0.05),
    "chest": (0, 0.34, 0.1),
    "neck1": (0, 0.35, 0.19),
    "neck2": (0, 0.4, 0.24),
    "head": (0, 0.43, 0.27),
    "jaw": (0, 0.395, 0.32),
    "ear_l": (0.035, 0.47, 0.27),
    "tail1": (0, 0.325, -0.26),
    "tail2": (0, 0.25, -0.41),
    "tail3": (0, 0.175, -0.535),
    "thigh_l": (0.042, 0.3, -0.21),
    "shin_l": (0.048, 0.19, -0.15),
    "hock_l": (0.04, 0.085, -0.24),
    "hoof_l": (0.038, 0.02, -0.22),
    "scap_l": (0.035, 0.34, 0.11),
    "upper_l": (0.045, 0.28, 0.16),
    "fore_l": (0.045, 0.18, 0.11),
    "cannon_l": (0.04, 0.045, 0.13),
    "toe_l": (0.038, 0.016, 0.14),
}
NOSE = (0, 0.404, 0.398)
FEET = {"fore": (0.038, 0, 0.155), "hind": (0.038, 0, -0.205)}
EYE = (0.023, 0.441, 0.316)
BRUSH = [(0, 0.33, -0.245), (0, 0.297, -0.325), (0, 0.25, -0.417), (0, 0.198, -0.509), (0, 0.156, -0.595),
         (0, 0.13, -0.67)]


def body():
    B = Body()
    # trunk: a deep chest, the belly running up in one smooth line
    B.ell((0, 0.27, 0.07), (0.058, 0.085, 0.12), "chest", k=0.04)
    B.ell((0, 0.33, 0.07), (0.044, 0.034, 0.1), "chest", k=0.03)
    B.ell((0, 0.29, -0.085), (0.049, 0.056, 0.13), "spine", k=0.045)
    B.ell((0, 0.292, -0.2), (0.054, 0.058, 0.07), "hips", k=0.04)
    B.ell((0, 0.23, 0.15), (0.04, 0.05, 0.04), "chest", k=0.03)
    B.ell((0.04, 0.29, 0.11), (0.02, 0.055, 0.035), "scap_l", k=0.025, R=rot(pitch=0.5), mirror=True)
    # neck, with a ruff of the throat
    B.cone((0, 0.3, 0.15), (0, 0.41, 0.26), 0.055, 0.04, ("neck1", "neck2"), k=0.035)
    B.ell((0, 0.33, 0.2), (0.038, 0.05, 0.045), "neck1", k=0.03, R=rot(pitch=-0.5))
    # head: a broad skull with full cheeks, a slender pointed muzzle
    B.ell((0, 0.436, 0.28), (0.038, 0.032, 0.044), "head", k=0.02)
    B.ell((0.028, 0.418, 0.292), (0.022, 0.022, 0.03), "head", k=0.016, mirror=True)
    B.ell((0.016, 0.447, 0.31), (0.013, 0.009, 0.014), "head", k=0.01, mirror=True)
    B.cone((0, 0.419, 0.31), (0, 0.405, 0.385), 0.023, 0.011, "head", k=0.012)
    B.ell((0, 0.405, 0.392), (0.0095, 0.0085, 0.008), "head", k=0.005)
    B.box((0, 0.393, 0.345), (0.011, 0.007, 0.038), "jaw", k=0.012, R=rot(pitch=0.08), rnd=0.006)
    B.ell(EYE, (0.009, 0.0065, 0.009), "head", k=0.004, sub=True, R=rot(yaw=0.4, roll=-0.3), mirror=True)
    # legs: slim, on small oval paws
    Q.foreleg(B, H, (0.029, 0.019, 0.012, 0.011, 0.011))
    Q.hindleg(B, H, (0.039, 0.025, 0.012, 0.0105, 0.011), haunch=1.05)
    Q.paw(B, 0.038, 0.145, "toe_l", 0.0125)
    Q.paw(B, 0.038, -0.212, "hoof_l", 0.012)
    # the brush, thickest in its middle
    Q.tail(B, BRUSH, [0.024, 0.042, 0.052, 0.05, 0.038, 0.016], k=0.025)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        # broad triangles, upright, opening forward
        along = np.array([0.28 * s, 1, 0.02])
        front = np.array([0.3 * s, -0.05, 1])
        V, F, inner = M.leaf(np.array([0.034 * s, 0.458, 0.27]), along, np.cross(front, along), 0.051, 0.03, 0.012,
                             0.004, rows=5, cols=4, tip=1.0, tri=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.88, EYE[1], EYE[2] - 0.003]), 0.0078, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    """Long hair breaking the outline of the brush."""
    rng = np.random.default_rng(5)
    out = []
    path = np.array(BRUSH)
    for s in (1, -1):
        for t in np.linspace(0.15, 0.85, 5):
            i = min(int(t * 5), 4)
            f = t * 5 - i
            c = path[i] * (1 - f) + path[i + 1] * f
            d = path[i + 1] - path[i]
            root = M.surface_point(body, c, [s, -0.2, 0.05]) - np.array([s * 0.006, 0, 0])
            out.append(dict(root=root, along=d / np.linalg.norm(d) + np.array([s * 0.35, -0.1, 0]),
                            side=np.array([0, 1, 0]), length=0.07 * rng.uniform(0.85, 1.15), width=0.06,
                            variant=3 if t > 0.75 else 0, bend=0.1))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    rust = np.array([0.72, 0.38, 0.15])
    col = rust * (0.88 + 0.24 * fbm(P, 14.0, 3, 2))[:, None]
    col *= (1 - 0.15 * ss(0.3, 0.8, N[:, 1]) * ss(0.25, 0.3, P[:, 1]))[:, None]
    # white chin, cheeks, throat and chest; a paler belly
    white = np.array([0.9, 0.87, 0.8])
    under = ss(-0.3, -0.7, N[:, 1]) * c.w("chest", "neck1", "neck2") * 0.9
    belly = ss(-0.4, -0.8, N[:, 1]) * c.w("spine", "hips") * 0.45
    jaw = c.w("jaw") * ss(0.1, -0.4, N[:, 1]) + c.near((0.03, 0.41, 0.3), 0.03, mirror=True) * 0.9
    lip = c.near((0.012, 0.402, 0.36), 0.025, mirror=True) * ss(0.2, -0.3, N[:, 1])
    throat = c.w("neck1", "neck2") * ss(0.1, -0.5, N[:, 1])
    pale = np.clip(under + belly + jaw + lip + throat, 0, 1)
    col = col * (1 - pale)[:, None] + white * pale[:, None]
    # dark stockings, the brush grizzled darker with a white tip
    black = np.array([0.09, 0.07, 0.06])
    sock = ss(0.15, 0.08, P[:, 1]) * c.w("fore_", "cannon_", "toe_", "shin_", "hock_", "hoof_")
    sock = np.maximum(sock, ss(0.6, 0.9, N[:, 2]) * c.w("fore_", "cannon_") * 0.6)
    col = col * (1 - sock)[:, None] + black * sock[:, None]
    brush = c.w("tail2", "tail3") * ss(0.5, 0.7, fbm(P, 60.0, 2, 4)) * 0.35
    col *= (1 - brush)[:, None]
    tip = ss(-0.61, -0.645, P[:, 2]) * c.w("tail3")
    col = col * (1 - tip)[:, None] + white * tip[:, None]
    nose = ss(0.4, 0.75, c.near(NOSE, 0.012))
    col = col * (1 - nose)[:, None] + black * nose[:, None]
    pads = ss(0.006, 0.002, P[:, 1])
    col = col * (1 - pads)[:, None] + black * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.72, 0.48, 0.12])
    e = np.array([EYE[0] * 0.88, EYE[1], EYE[2] - 0.003])
    Qe = P.copy()
    Qe[:, 0] = np.abs(Qe[:, 0])
    rel = Qe - e
    pupil = eye & (np.abs(rel[:, 0] - 0.002) < 0.0018) & (np.abs(rel[:, 1]) < 0.005) & (rel[:, 2] > 0.004)
    col[pupil] = 0.03
    # ears: rust in front, dark only on the back towards the tip
    ear = tag == 4
    up = ss(0.48, 0.502, P[:, 1])
    col[ear] = (rust * 0.85 * (1 - up)[:, None] + black * up[:, None])[ear]
    # inner ear: pale hair over dark skin, never paper white
    col[tag == 6] = np.array([0.62, 0.55, 0.47])
    alpha = np.zeros(n)
    fur = dict(size=0.009, length=2.6, width=0.5, strength=1.2, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


SPEC = dict(name="fox", paint=paint, cards=cards,
            tufts=[((0.6, 0.3, 0.1), (0.82, 0.48, 0.2)), ((0.85, 0.8, 0.72), (0.95, 0.93, 0.88)),
                   ((0.85, 0.8, 0.72), (0.95, 0.93, 0.88)), ((0.85, 0.8, 0.72), (0.95, 0.93, 0.88))],
            scale=0.58, heads=H, body=body, attachments=attachments, step=0.0018, target=2900, nose=NOSE, feet=FEET,
            height=0.38, headzoom=2200, headat=(0, 0.42, 0.32), levels=(900, 300))
