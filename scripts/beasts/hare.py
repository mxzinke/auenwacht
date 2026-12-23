"""A brown hare, crouched as it rests: the back one arch rising to the
haunches, hardly any neck, a round head with a short blunt muzzle and big
eyes on the sides, spoon ears a little longer than the head with black
tips, powerful thighs over long hind feet flat on the ground, short
straight forelegs, a small white scut. Metres, +z ahead; head and body
about 0.5 m."""

import numpy as np
from sdf import Body, rot
import mesh as M

H = {
    "root": (0, 0, 0),
    "body": (0, 0.12, -0.02),
    "hips": (0, 0.165, -0.1),
    "spine": (0, 0.19, -0.03),
    "chest": (0, 0.16, 0.06),
    "neck1": (0, 0.15, 0.11),
    "neck2": (0, 0.16, 0.15),
    "head": (0, 0.168, 0.175),
    "jaw": (0, 0.13, 0.215),
    "ear_l": (0.017, 0.205, 0.172),
    "tail1": (0, 0.135, -0.215),
    "tail2": (0, 0.15, -0.235),
    "tail3": (0, 0.165, -0.24),
    # hip joint, knee forward and down, the heel on the ground behind, the
    # long foot flat ahead to the toes
    "thigh_l": (0.045, 0.125, -0.125),
    "shin_l": (0.055, 0.075, -0.045),
    "hock_l": (0.05, 0.022, -0.165),
    "hoof_l": (0.05, 0.013, -0.04),
    # shoulder, elbow by the chest, wrist, toes: the forearm upright
    "scap_l": (0.028, 0.16, 0.06),
    "upper_l": (0.034, 0.12, 0.085),
    "fore_l": (0.034, 0.068, 0.075),
    "cannon_l": (0.03, 0.022, 0.1),
    "toe_l": (0.03, 0.011, 0.115),
}
NOSE = (0, 0.146, 0.27)
FEET = {"fore": (0.03, 0, 0.135), "hind": (0.05, 0, -0.005)}
EYE = (0.026, 0.172, 0.208)


def body():
    B = Body()
    # trunk: one egg, highest over the haunches, the belly near the ground
    B.ell((0, 0.118, -0.065), (0.062, 0.08, 0.15), "spine", k=0.03)
    B.ell((0, 0.172, -0.1), (0.05, 0.048, 0.1), "spine", k=0.04)
    B.ell((0, 0.13, -0.145), (0.058, 0.08, 0.08), "hips", k=0.035)
    B.ell((0, 0.105, 0.05), (0.045, 0.056, 0.065), "chest", k=0.03)
    B.ell((0, 0.135, 0.04), (0.038, 0.038, 0.06), "chest", k=0.03)
    # the haunches: wide thighs bulging out behind and down to the knee
    B.ell((0.042, 0.105, -0.115), (0.036, 0.06, 0.068), "thigh_l", k=0.025, R=rot(pitch=0.5), mirror=True)
    B.ell((0.05, 0.072, -0.06), (0.024, 0.032, 0.04), ("thigh_l", "shin_l"), k=0.02, mirror=True)
    # shank down to the heel, hidden but for its back edge
    B.cone((0.055, 0.075, -0.05), (0.05, 0.03, -0.155), 0.02, 0.012, "shin_l", k=0.015, mirror=True)
    # the long hind foot flat on the ground, toes ahead
    B.cone((0.05, 0.02, -0.165), (0.05, 0.014, -0.05), 0.012, 0.011, "hock_l", k=0.008, mirror=True)
    B.ell((0.05, 0.011, -0.022), (0.012, 0.011, 0.03), "hoof_l", k=0.008, mirror=True)
    # forelegs: thin and upright under the chest
    B.ell((0.03, 0.115, 0.07), (0.02, 0.04, 0.03), "upper_l", k=0.02, mirror=True)
    B.cone(H["fore_l"], H["cannon_l"], 0.011, 0.008, "fore_l", k=0.008, mirror=True)
    B.cone(H["cannon_l"], (0.03, 0.01, 0.112), 0.0075, 0.007, "cannon_l", k=0.005, mirror=True)
    B.ell((0.03, 0.009, 0.122), (0.009, 0.008, 0.016), "toe_l", k=0.005, mirror=True)
    # neck: short and thick, hardly set off from the head
    B.cone((0, 0.125, 0.09), (0, 0.155, 0.16), 0.046, 0.036, ("neck1", "neck2"), k=0.03)
    # head: round skull, full cheeks, a short blunt muzzle with a split lip
    B.ell((0, 0.17, 0.195), (0.03, 0.032, 0.044), "head", k=0.018)
    B.ell((0.018, 0.152, 0.2), (0.019, 0.022, 0.03), "head", k=0.014, mirror=True)
    B.cone((0, 0.163, 0.215), (0, 0.15, 0.255), 0.027, 0.019, "head", k=0.012)
    B.ell((0, 0.148, 0.262), (0.016, 0.014, 0.011), "head", k=0.006)
    B.ell((0.009, 0.139, 0.255), (0.012, 0.011, 0.011), "head", k=0.006, mirror=True)
    B.ell((0, 0.13, 0.232), (0.013, 0.01, 0.024), "jaw", k=0.01, R=rot(pitch=0.2))
    B.box((0, 0.138, 0.268), (0.0012, 0.008, 0.006), "head", k=0.002, rnd=0.0008, sub=True)
    for s in (-1, 1):
        B.ell((0.006 * s, 0.149, 0.272), (0.004, 0.0025, 0.004), "head", k=0.002, sub=True)
    # the eyes sit high on the sides in shallow sockets
    B.ell(EYE, (0.011, 0.01, 0.012), "head", k=0.004, sub=True, R=rot(yaw=0.5), mirror=True)
    # the scut, held up against the rump
    B.chain([(0, 0.13, -0.205), (0, 0.145, -0.228), (0, 0.162, -0.236)], [0.016, 0.019, 0.013],
            ["tail1", "tail2", "tail3"], k=0.012)
    return B


def attachments(names):
    out = []
    for s in (1, -1):
        # spoons: up and back, the opening turned out and forward
        along = np.array([0.18 * s, 1, -0.42])
        front = np.array([0.75 * s, 0.1, 0.65])
        V, F, inner = M.leaf(np.array([0.017 * s, 0.198, 0.172]), along, np.cross(front, along), 0.145, 0.021,
                             0.012, 0.004, rows=10, cols=4, spoon=True)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"), np.where(inner > 0, 6, 4)))
        V, F = M.ball(np.array([EYE[0] * s * 0.98, EYE[1], EYE[2]]), 0.0098, rows=5, cols=8)
        out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
    return out


def paint(c):
    from paint import fbm, smoothstep as ss

    P, N, tag = c.P, c.N, c.tag
    n = len(P)
    # agouti: warm brown, every hair banded, so the coat flecks black and buff
    brown = np.array([0.55, 0.42, 0.28])
    fleck = fbm(P, 140.0, 2, 3)
    col = brown * (0.82 + 0.3 * fbm(P, 30.0, 3, 2))[:, None]
    # fine and soft: the single hairs come from the strokes, this only breaks the tone
    col *= (1 - 0.16 * ss(0.5, 0.8, fleck))[:, None]
    col = col + np.array([0.12, 0.1, 0.06]) * ss(0.6, 0.35, fleck)[:, None] * 0.35
    # darker back, buff flanks and cheeks, white belly and chin, a pale eye ring
    col *= (1 - 0.22 * ss(0.4, 0.95, N[:, 1]) * (1 - c.w("head")))[:, None]
    buff = ss(0.2, -0.3, N[:, 1]) * (1 - c.w("tail1", "tail2", "tail3")) * 0.5
    col = col * (1 - buff)[:, None] + np.array([0.72, 0.6, 0.42]) * buff[:, None]
    belly = ss(-0.45, -0.8, N[:, 1]) * (1 - c.w("hock_", "hoof_", "toe_"))
    chin = c.w("jaw") * ss(-0.1, -0.6, N[:, 1])
    ring = ss(0.35, 0.75, c.near(EYE, 0.019, mirror=True)) * 0.65
    pale = np.clip(belly + chin + ring, 0, 1)
    col = col * (1 - pale)[:, None] + np.array([0.9, 0.87, 0.8]) * pale[:, None]
    # the scut: black above, white below and behind
    tail = c.w("tail1", "tail2", "tail3")
    top = ss(0.1, 0.6, N[:, 1] + N[:, 2] * 0.4)
    scut = np.array([0.1, 0.09, 0.08]) * top[:, None] + np.array([0.94, 0.92, 0.88]) * (1 - top)[:, None]
    col = col * (1 - tail)[:, None] + scut * tail[:, None]
    nose = ss(0.45, 0.85, c.near(NOSE, 0.012))
    col = col * (1 - nose)[:, None] + np.array([0.42, 0.3, 0.27]) * nose[:, None]
    soles = ss(0.008, 0.002, P[:, 1])
    col = col * (1 - soles * 0.5)[:, None]
    eye = tag == 1
    col[eye] = np.array([0.66, 0.42, 0.1])
    e = np.array([EYE[0] * 0.98, EYE[1], EYE[2]])
    pupil = eye & (c.near(e + [0.009, 0, 0.001], 0.005, mirror=True) > 0.05)
    col[pupil] = 0.03
    glint = eye & (c.near(e + [0.008, 0.004, 0.004], 0.002, mirror=True) > 0.1)
    col[glint] = 0.85
    # ears: the coat behind, pale fur inside, black at the tips
    ear = (tag == 4) | (tag == 6)
    base = np.array([0.017, 0.198, 0.172])
    Q = P.copy()
    Q[:, 0] = np.abs(Q[:, 0])
    tipk = ss(0.114, 0.138, np.linalg.norm(Q - base, axis=1))
    ec = np.where((tag == 6)[:, None], np.array([0.56, 0.48, 0.39]), brown * 0.95)
    ec = ec * (1 - tipk)[:, None] + np.array([0.06, 0.05, 0.045]) * tipk[:, None]
    col[ear] = ec[ear]
    alpha = np.zeros(n)
    fur = dict(size=0.007, length=2.4, width=0.5, strength=1.25, where=((tag == 0) | (tag == 4)) * (1 - nose))
    return col, alpha, fur


SPEC = dict(name="hare", paint=paint, scale=0.6, heads=H, body=body, attachments=attachments, step=0.0014,
            target=2600, nose=NOSE, feet=FEET, height=0.21, headzoom=2600, headat=(0, 0.17, 0.22), levels=(800, 260),
            flow={"hock_l": (0, 0, 1), "hock_r": (0, 0, 1), "hoof_l": (0, 0, 1), "hoof_r": (0, 0, 1)})
