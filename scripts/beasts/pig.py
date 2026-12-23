"""Pigs: the wild boar, about 0.8 m at the withers, heavy in front with a
bristle mane, a long wedge of a head carried low, tusks; and the medieval
house pig from the same volumes, leggy and long-snouted, fuller behind,
with lop ears and black patches. Striped piglets are young boars. Both
laid out at boar size in metres, +z ahead; the pig is scaled down."""

import numpy as np
from sdf import Body, rot
import mesh as M
import quad as Q

H = {
    "root": (0, 0, 0),
    "body": (0, 0.55, 0.0),
    "hips": (0, 0.66, -0.38),
    "spine": (0, 0.72, -0.08),
    "chest": (0, 0.76, 0.2),
    "neck1": (0, 0.7, 0.36),
    "neck2": (0, 0.66, 0.45),
    "head": (0, 0.65, 0.52),
    "jaw": (0, 0.53, 0.6),
    "ear_l": (0.06, 0.7, 0.52),
    "tail1": (0, 0.64, -0.56),
    "tail2": (0, 0.53, -0.59),
    "tail3": (0, 0.42, -0.6),
    "thigh_l": (0.1, 0.58, -0.42),
    "shin_l": (0.11, 0.38, -0.31),
    "hock_l": (0.085, 0.2, -0.45),
    "hoof_l": (0.08, 0.05, -0.42),
    "scap_l": (0.09, 0.74, 0.22),
    "upper_l": (0.1, 0.5, 0.3),
    "fore_l": (0.1, 0.34, 0.24),
    "cannon_l": (0.085, 0.16, 0.26),
    "toe_l": (0.082, 0.05, 0.28),
}
FEET = {"fore": (0.082, 0, 0.3), "hind": (0.08, 0, -0.4)}
EYE = (0.075, 0.655, 0.625)


def make(boar):
    snout = 0.85 if boar else 0.81
    nose = (0, 0.42 if boar else 0.44, snout + 0.005)

    def body():
        B = Body()
        if boar:
            # wedge-shaped: a deep front, the mane, light hindquarters
            B.ell((0, 0.56, 0.12), (0.17, 0.25, 0.3), "chest", k=0.1)
            B.ell((0, 0.51, -0.18), (0.155, 0.18, 0.28), "spine", k=0.1)
            B.ell((0, 0.55, -0.41), (0.135, 0.14, 0.14), "hips", k=0.08)
            B.ell((0, 0.79, 0.14), (0.065, 0.08, 0.26), "chest", k=0.08)
            B.ell((0, 0.75, 0.36), (0.055, 0.07, 0.12), "neck1", k=0.07)
            B.ell((0, 0.66, -0.15), (0.11, 0.08, 0.25), "spine", k=0.08)
        else:
            B.ell((0, 0.55, 0.12), (0.155, 0.21, 0.28), "chest", k=0.1)
            B.ell((0, 0.53, -0.18), (0.165, 0.19, 0.29), "spine", k=0.1)
            B.ell((0, 0.56, -0.4), (0.15, 0.16, 0.15), "hips", k=0.08)
            B.ell((0, 0.7, -0.1), (0.12, 0.07, 0.32), "spine", k=0.08)
            B.ell((0, 0.73, 0.2), (0.07, 0.06, 0.2), "chest", k=0.08)
        B.ell((0.11, 0.6, 0.24), (0.05, 0.14, 0.09), "scap_l", k=0.06, R=rot(pitch=0.4), mirror=True)
        # neck: short and thick, jowls under it
        B.ell((0, 0.63, 0.38), (0.135, 0.16, 0.13), ("neck1", "neck2"), k=0.08)
        B.ell((0, 0.52, 0.46), (0.1, 0.08, 0.09), "jaw", k=0.07)
        # head: a long wedge to the disc of the snout
        B.ell((0, 0.62, 0.54), (0.1, 0.11, 0.11), "head", k=0.07)
        B.cone((0, 0.6, 0.57), (0, nose[1] + 0.03, snout - 0.06), 0.095, 0.052, "head", k=0.05)
        B.ell((0, 0.5, 0.52), (0.105, 0.1, 0.1), "jaw", k=0.07)
        B.ell((0, 0.675, 0.56), (0.05, 0.03, 0.08), "head", k=0.04, R=rot(pitch=0.5))
        B.cone((0, nose[1] + 0.022, snout - 0.05), (0, nose[1], snout), 0.041, 0.04, "head", k=0.015)
        for s in (-1, 1):
            B.ell((s * 0.014, nose[1] - 0.004, snout + 0.036), (0.008, 0.011, 0.012), "head", k=0.005, sub=True)
        B.ell((0, 0.5, snout - 0.2), (0.06, 0.045, 0.14), "jaw", k=0.05, R=rot(pitch=0.55))
        B.ell((0.075, 0.555, 0.61), (0.045, 0.075, 0.085), "jaw", k=0.05, mirror=True)
        Q.eye_socket(B, EYE, 0.0095, yaw=0.35)
        # legs: slim on narrow trotters
        Q.foreleg(B, H, (0.065, 0.042, 0.025, 0.018, 0.018))
        Q.hindleg(B, H, (0.08, 0.046, 0.026, 0.018, 0.018), haunch=1.0 if boar else 1.15)
        Q.hoof(B, 0.082, 0.29, "toe_l", 0.02, 0.04)
        Q.hoof(B, 0.08, -0.41, "hoof_l", 0.02, 0.04)
        Q.tail(B, [(0, 0.63, -0.55), (0, 0.58, -0.59), (0, 0.5, -0.6), (0, 0.42, -0.6)], [0.018, 0.015, 0.012, 0.009],
               k=0.015)
        return B

    def attachments(names):
        out = []
        for s in (1, -1):
            if boar:
                V, F, inner = M.leaf(np.array([0.058 * s, 0.69, 0.51]), np.array([0.5 * s, 1, -0.25]),
                                     np.array([-s, 0.4 * s, 0.4 * s]), 0.105, 0.042, 0.016, 0.008, rows=5, cols=4,
                                     tip=0.9, tri=True)
            else:
                V, F, inner = M.leaf(np.array([0.055 * s, 0.7, 0.535]), np.array([0.45 * s, 0.5, 0.75]),
                                     np.array([s, 0, -0.5 * s]), 0.12, 0.05, 0.02, 0.008, rows=5, cols=4, tip=0.8,
                                     curl=0.35)
            out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"),
                               np.where(inner > 0, 6, 4)))
            V, F = M.ball(np.array([EYE[0] * s * 0.96, EYE[1], EYE[2]]), 0.0105, rows=5, cols=8)
            out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
            if boar:
                path = [(0.04 * s, 0.455, 0.765), (0.052 * s, 0.48, 0.758), (0.06 * s, 0.505, 0.738), (0.062 * s, 0.52, 0.72)]
                V, F = M.tube(path, [0.009, 0.008, 0.006, 0.0], sides=6)
                out.append(M.Piece(V, F, M.one_bone(len(V), names, "jaw"), np.full(len(V), 2)))
        return out

    def cards(body):
        rng = np.random.default_rng(6)
        out = []
        # the bristles along the ridge of the back, the tassel of the tail
        n = 16 if boar else 6
        for k in range(n):
            t = k / (n - 1)
            z = 0.45 - t * 0.75
            y = 0.8 - 0.25 * t * t if boar else 0.74 - 0.05 * t
            root = M.surface_point(body, (0, y - 0.15, z), (0, 1, 0.05)) - np.array([0, 0.012, 0])
            for s in (-1, 1):
                # laid back along the ridge, standing a little apart
                out.append(dict(root=root + np.array([s * 0.008, 0, 0]), along=np.array([s * 0.3, 0.55, -1]),
                                side=np.array([1, 0, 0.15 * s]), length=(0.075 if boar else 0.04) *
                                rng.uniform(0.8, 1.2) * (1.15 - 0.4 * t), width=0.05, variant=0, bend=0.35))
        for k in range(3):
            a = k * 2.1
            out.append(dict(root=np.array([0, 0.44, -0.6]), along=np.array([0.1 * np.sin(a), -1, 0.1 * np.cos(a)]),
                            side=np.array([np.cos(a), 0, np.sin(a)]), length=0.07, width=0.04, variant=1, bend=0.1))
        return out

    def paint(c):
        from paint import fbm, smoothstep

        P, N, tag = c.P, c.N, c.tag
        n = len(P)
        if boar:
            base = np.array([0.27, 0.215, 0.17])
            col = base * (0.82 + 0.36 * fbm(P, 14.0, 3, 2))[:, None]
            dark = smoothstep(0.35, 0.15, P[:, 1]) + 0.6 * smoothstep(0.72, 0.8, P[:, 1]) * (1 - c.w("head"))
            col *= (1 - 0.45 * np.clip(dark, 0, 1))[:, None]
            grizzle = smoothstep(0.5, 0.75, fbm(P, 75.0, 2, 3)) * 0.18
            col = col * (1 - grizzle)[:, None] + np.array([0.55, 0.5, 0.44]) * grizzle[:, None]
            # a pale band across the cheek
            cheek = c.near((0.08, 0.53, 0.66), 0.07, mirror=True) * 0.5
            col = col * (1 - cheek)[:, None] + np.array([0.5, 0.45, 0.38]) * cheek[:, None]
        else:
            base = np.array([0.62, 0.45, 0.32])
            col = base * (0.9 + 0.2 * fbm(P, 6.0, 3, 2))[:, None]
            col *= (1 - 0.2 * smoothstep(0.3, 0.15, P[:, 1]))[:, None]
        disc = smoothstep(0.4, 0.8, c.near((0, nose[1], snout), 0.05)) * smoothstep(0.3, 0.7, N[:, 2])
        col = col * (1 - disc)[:, None] + np.array([0.42, 0.3, 0.28]) * disc[:, None]
        hoof = smoothstep(0.05, 0.035, P[:, 1]) * (tag == 0)
        col = col * (1 - hoof)[:, None] + np.array([0.13, 0.11, 0.1]) * hoof[:, None]
        eye = tag == 1
        col[eye] = np.array([0.18, 0.11, 0.06])
        glint = eye & (c.near((EYE[0] * 0.96 + 0.007, EYE[1] + 0.004, EYE[2] + 0.004), 0.003, mirror=True) > 0.1)
        col[glint] = 0.75
        col[tag == 2] = np.array([0.85, 0.8, 0.7])
        col[tag == 4] = (col[tag == 4] * 0.85) if boar else base * 0.95
        col[tag == 6] = np.array([0.4, 0.3, 0.27]) if boar else np.array([0.7, 0.5, 0.45])
        # the house pig's black patches by the coat mask; the piglets' stripes
        blot = fbm(P * np.array([1, 1.2, 0.8]), 3.0, 4, 5)
        alpha = np.zeros(n) if boar else np.clip(2.6 * (blot - 0.5) + 0.35 - 0.6 * c.w("head", "jaw"), 0, 1)
        a = np.arctan2(P[:, 1] - 0.52, np.abs(P[:, 0]) + 1e-3)
        flank = c.w("spine", "chest", "hips", "thigh_", "scap_") * smoothstep(-0.9, -0.3, a) * smoothstep(1.4, 0.9, a)
        marks = smoothstep(0.35, 0.65, np.sin(a * 9.0 + 0.6 * np.sin(P[:, 2] * 9))) * flank if boar else np.zeros(n)
        fur = dict(size=0.02 if boar else 0.016, length=2.8 if boar else 2.0, width=0.35, strength=1.4 if boar else 0.7,
                   where=((tag == 0) | (tag == 4)) * (1 - disc) * (1 - hoof), marks=marks)
        return col, alpha, fur

    name = "boar" if boar else "pig"
    return dict(name=name, paint=paint, cards=cards,
                tufts=[((0.1, 0.08, 0.07), (0.3, 0.26, 0.22)) if boar else ((0.45, 0.32, 0.22), (0.7, 0.56, 0.42)),
                       ((0.1, 0.08, 0.07), (0.22, 0.18, 0.15))] * 2,
                scale=0.55 if boar else 0.55 * 0.8, heads=H, body=body, attachments=attachments,
                step=0.0042, target=3900, nose=nose, feet=FEET, height=0.8, headzoom=1000,
                headat=(0, 0.58, 0.68), levels=(1300, 380))


SPEC = make(False)
