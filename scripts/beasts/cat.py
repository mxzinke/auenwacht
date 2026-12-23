"""A tabby farm cat, 0.25 m at the shoulder: a long supple back a little
higher over the haunches, a round head with a very short muzzle and big
eyes facing forward, triangular ears set wide apart, slim straight
forelegs on round paws, a thin tail as long as two thirds of the body.
Metres, +z ahead."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.17, -0.02),
    "hips": (0, 0.215, -0.14),
    "spine": (0, 0.218, -0.04),
    "chest": (0, 0.205, 0.07),
    "neck1": (0, 0.215, 0.125),
    "neck2": (0, 0.24, 0.155),
    "head": (0, 0.258, 0.178),
    "jaw": (0, 0.226, 0.212),
    "ear_l": (0.027, 0.288, 0.185),
    "tail1": (0, 0.205, -0.205),
    "tail2": (0, 0.165, -0.29),
    "tail3": (0, 0.125, -0.37),
    "thigh_l": (0.034, 0.198, -0.16),
    "shin_l": (0.04, 0.128, -0.105),
    "hock_l": (0.034, 0.058, -0.19),
    "hoof_l": (0.032, 0.012, -0.168),
    "scap_l": (0.026, 0.222, 0.085),
    "upper_l": (0.034, 0.172, 0.118),
    "fore_l": (0.034, 0.112, 0.083),
    "cannon_l": (0.03, 0.03, 0.098),
    "toe_l": (0.03, 0.012, 0.108),
}
# the head is laid out small and drawn larger about its middle
HC, K = np.array([0, 0.245, 0.185]), 1.18


def g(p):
    return tuple(HC + (np.array(p, float) - HC) * K)


NOSE = g((0, 0.243, 0.252))
FEET = {"fore": (0.03, 0, 0.122), "hind": (0.032, 0, -0.152)}
EYE = g((0.019, 0.257, 0.233))
TAIL = [(0, 0.205, -0.2), (0, 0.18, -0.255), (0, 0.15, -0.31), (0, 0.128, -0.37), (0, 0.13, -0.43), (0, 0.15, -0.47)]


def body():
    B = Body()
    # trunk: oval chest, a long loin, the haunches a little higher
    B.ell((0, 0.168, 0.055), (0.048, 0.064, 0.08), "chest", k=0.03)
    B.ell((0, 0.172, -0.055), (0.046, 0.054, 0.105), "spine", k=0.035)
    B.ell((0, 0.198, -0.04), (0.036, 0.028, 0.11), "spine", k=0.03)
    B.ell((0, 0.19, -0.15), (0.045, 0.05, 0.065), "hips", k=0.03)
    B.ell((0, 0.14, -0.1), (0.034, 0.03, 0.055), "spine", k=0.03)
    B.ell((0.022, 0.205, 0.085), (0.018, 0.035, 0.03), "scap_l", k=0.02, R=rot(pitch=0.45), mirror=True)
    # neck, short and thick under the fur
    B.cone((0, 0.19, 0.1), (0, 0.24, 0.17), 0.042, 0.036, ("neck1", "neck2"), k=0.03)
    # head: a round skull, full cheeks, a very short muzzle with whisker pads
    B.ell((0, 0.262, 0.195), (0.036, 0.033, 0.04), "head", k=0.018)
    B.ell((0.025, 0.24, 0.212), (0.026, 0.023, 0.026), "head", k=0.016, mirror=True)
    B.ell((0, 0.264, 0.222), (0.024, 0.014, 0.017), "head", k=0.014, R=rot(pitch=0.6))
    B.ell((0.012, 0.233, 0.232), (0.014, 0.011, 0.012), "head", k=0.012, mirror=True)
    B.ell((0, 0.242, 0.243), (0.0075, 0.0065, 0.0065), "head", k=0.005)
    B.ell((0, 0.224, 0.228), (0.009, 0.0065, 0.011), "jaw", k=0.008)
    B.box((0, 0.231, 0.25), (0.0008, 0.005, 0.004), "head", k=0.0015, rnd=0.0006, sub=True)
    B.ell((0.019, 0.257, 0.233), (0.0095, 0.0085, 0.009), "head", k=0.004, sub=True, R=rot(yaw=0.3), mirror=True)
    B.grow(("head", "jaw"), HC, K)
    # legs: slim and straight in front, a muscled thigh behind, round paws
    Q.foreleg(B, H, (0.021, 0.016, 0.0105, 0.0095, 0.0095), muscle=1.0)
    Q.hindleg(B, H, (0.03, 0.02, 0.011, 0.0095, 0.0095), haunch=1.1)
    Q.paw(B, 0.03, 0.116, "toe_l", 0.0105)
    Q.paw(B, 0.032, -0.157, "hoof_l", 0.0105)
    # the tail: thin, down from the root and lifting at the tip
    Q.tail(B, TAIL, [0.017, 0.013, 0.0115, 0.011, 0.0105, 0.009], k=0.008)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        # triangles, broad at the root, upright and turned a little out
        along = np.array([0.32 * s, 1, 0.08])
        front = np.array([0.35 * s, -0.05, 1])
        V, F, inner = M.leaf(np.array(g((0.029 * s, 0.281, 0.186))), along, np.cross(front, along), 0.046, 0.024, 0.009,
                             0.003, rows=5, cols=4, tip=1.05, tri=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.9, EYE[1], EYE[2] - 0.004]), 0.0088, rows=6, cols=10)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def cards(body):
    out = []
    # cheek ruffs behind the jaw
    for s in (1, -1):
        root = M.surface_point(body, g((0.015 * s, 0.24, 0.2)), (s, -0.35, -0.3))
        out.append(dict(root=root, along=np.array([s * 0.7, -0.5, -0.6]), side=np.array([0, 0.6, -1]), length=0.022,
                        width=0.02, variant=0, bend=0.3))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    base = np.array([0.56, 0.49, 0.4])
    col = base * (0.9 + 0.2 * fbm(P, 30.0, 3, 2))[:, None]
    # mackerel tabby: fine broken stripes a shade darker running down the
    # flanks, faint bars on the legs, rings fading along the tail, the M
    # on the brow, a darker line along the spine
    dark = base * 0.62
    wob = fbm(P, 22.0, 2, 4)
    brk = ss(0.38, 0.55, fbm(P, 55.0, 2, 8))
    body = c.w("spine", "chest", "hips", "neck1", "neck2", "scap_", "thigh_")
    flank = ss(0.55, 0.85, np.sin(P[:, 2] * 150 + P[:, 1] * 40 + wob * 7)) * body * brk
    legs = ss(0.6, 0.85, np.sin(P[:, 1] * 170 + wob * 5)) * c.w("upper_", "fore_", "shin_", "hock_") * 0.6 * brk
    tail = ss(0.5, 0.8, np.sin(np.linalg.norm(P - np.array(TAIL[0]), axis=1) * 120)) * c.w("tail2", "tail3") * 0.8
    spine = ss(0.012, 0.004, np.abs(P[:, 0])) * ss(0.1, 0.6, N[:, 1]) * (1 - c.w("head", "tail1", "tail2", "tail3"))
    brow = ss(0.6, 0.9, np.sin(P[:, 0] * 330)) * c.near(g((0, 0.278, 0.215)), 0.026) * ss(0.3, 0.7, N[:, 1])
    cheek = ss(0.65, 0.9, np.sin(P[:, 1] * 260)) * c.near(g((0.03, 0.245, 0.205)), 0.024, mirror=True) * 0.7
    stripe = np.clip(flank + legs + tail + spine * 0.8 + brow + cheek, 0, 1) * ss(-0.5, 0.0, N[:, 1])
    col = col * (1 - 0.75 * stripe)[:, None] + dark * (0.75 * stripe)[:, None]
    tip = c.w("tail3") * ss(-0.43, -0.46, P[:, 2])
    col = col * (1 - tip * 0.8)[:, None] + dark * 0.6 * (tip * 0.8)[:, None]
    # pale chin, throat, belly and the insides of the legs
    pale = np.clip(ss(-0.3, -0.75, N[:, 1]) + c.w("jaw") + ss(0.3, 0.8, c.near(g((0.011, 0.233, 0.238)), 0.019,
                                                                               mirror=True)), 0, 1) * 0.8
    col = col * (1 - pale)[:, None] + np.array([0.84, 0.79, 0.7]) * pale[:, None]
    # dark lids round the eye and the line running back from its outer corner
    lid = ss(0.15, 0.45, c.near(EYE, 0.0135, mirror=True)) * 0.8
    line = c.near(EYE + np.array([0.008, -0.004, -0.016]), 0.009, mirror=True) * ss(0.3, 0.8, np.abs(N[:, 0])) * 0.6
    col *= (1 - 0.6 * np.clip(lid + line, 0, 1))[:, None]
    nose = ss(0.4, 0.75, c.near(NOSE, 0.007))
    col = col * (1 - nose)[:, None] + np.array([0.6, 0.38, 0.35]) * nose[:, None]
    pads = ss(0.006, 0.002, P[:, 1])
    col = col * (1 - pads)[:, None] + np.array([0.3, 0.22, 0.2]) * pads[:, None]
    eye = tag == 1
    col[eye] = np.array([0.66, 0.62, 0.22])
    e = np.array([EYE[0] * 0.9, EYE[1], EYE[2] - 0.004])
    Qe = P.copy()
    Qe[:, 0] = np.abs(Qe[:, 0])
    rel = Qe - e
    # a slit pupil looking ahead, a glint above it
    pupil = eye & (np.abs(rel[:, 0] - 0.0025) < 0.0016) & (np.abs(rel[:, 1]) < 0.006) & (rel[:, 2] > 0.006)
    col[pupil] = 0.03
    glint = eye & (np.linalg.norm(rel - [0.002, 0.004, 0.008], axis=1) < 0.0018)
    col[glint] = 0.85
    col[tag == 4] = base * 0.75
    col[tag == 6] = np.array([0.72, 0.56, 0.52])
    alpha = np.zeros(n)
    fur = dict(size=0.0055, length=2.4, width=0.5, strength=1.0, where=((tag == 0) | (tag == 4)) * (1 - nose) * (1 - pads))
    return col, alpha, fur


HEADS = {**H, "head": g(H["head"]), "jaw": g(H["jaw"]), "ear_l": g(H["ear_l"])}
SPEC = dict(name="cat", paint=paint, cards=cards,
            tufts=[((0.5, 0.42, 0.33), (0.75, 0.7, 0.6))] * 4,
            scale=0.66, heads=HEADS, body=body, attachments=attachments, step=0.0012, target=2800, nose=NOSE, feet=FEET,
            height=0.25, headzoom=3200, headat=(0, 0.25, 0.21), levels=(900, 300))
