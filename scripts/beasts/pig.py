"""Pigs: the wild boar, about 0.85 m at the withers, high in front and
falling to a narrow croup, practically no neck, the head one wedge with
deep jowls that ends blunt at the disc, pale tusks, furry upright ears,
grey-brown with paler bristle tips. The medieval house pig from the same
volumes: half-lopped ears, a curled tail, a deep belly on shorter legs,
rosy grey with dark patches. Striped piglets are young boars. Laid out at
boar size in metres, +z ahead; the pig is scaled down."""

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
    "neck2": (0, 0.66, 0.44),
    "head": (0, 0.64, 0.5),
    "jaw": (0, 0.52, 0.58),
    "ear_l": (0.06, 0.71, 0.5),
    "tail1": (0, 0.64, -0.56),
    "tail2": (0, 0.55, -0.59),
    "tail3": (0, 0.47, -0.6),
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
# the house pig stands lower: legs shortened below this height
LEG, SHORT = 0.45, 0.78


def short(p):
    x, y, z = p
    return np.array([x, y * SHORT if y < LEG else y - LEG * (1 - SHORT), z])


def stretch(p):
    return np.array([1, SHORT if p[1] < LEG else 1, 1])


def make(boar):
    snout = 0.842 if boar else 0.848
    disc = np.array([0, 0.464 if boar else 0.478, snout])
    eye = np.array([0.072, 0.618, 0.612] if boar else [0.069, 0.625, 0.615])
    nose = tuple(disc + [0, 0, 0.02])
    tf = (lambda p: np.asarray(p, float)) if boar else short

    def body():
        B = Body()
        if boar:
            # high withers, deep in front, the croup narrow and falling away
            B.ell((0, 0.56, 0.12), (0.165, 0.26, 0.3), "chest", k=0.1)
            B.ell((0, 0.52, -0.18), (0.15, 0.18, 0.28), "spine", k=0.1)
            B.ell((0, 0.55, -0.41), (0.125, 0.14, 0.14), "hips", k=0.08)
            B.ell((0, 0.66, -0.15), (0.105, 0.08, 0.25), "spine", k=0.08)
            # the mane: a ridge from the nape over the withers down the back
            B.chain([(0, 0.76, 0.42), (0, 0.84, 0.22), (0, 0.84, 0.02), (0, 0.77, -0.2), (0, 0.69, -0.36)],
                    [0.05, 0.06, 0.055, 0.04, 0.03], ["neck1", "chest", "spine", "spine", "hips"], k=0.07)
        else:
            # long, the back arched, a deep belly
            B.ell((0, 0.54, 0.12), (0.155, 0.23, 0.28), "chest", k=0.1)
            B.ell((0, 0.5, -0.16), (0.168, 0.235, 0.3), "spine", k=0.1)
            B.ell((0, 0.56, -0.4), (0.15, 0.17, 0.15), "hips", k=0.08)
            B.ell((0, 0.7, -0.12), (0.12, 0.075, 0.32), "spine", k=0.08)
            B.ell((0, 0.73, 0.18), (0.075, 0.06, 0.2), "chest", k=0.08)
        B.ell((0.11, 0.6, 0.24), (0.05, 0.14, 0.09), "scap_l", k=0.06, R=rot(pitch=0.4), mirror=True)
        # no neck to speak of: the head runs straight into the shoulders
        B.ell((0, 0.63, 0.38), (0.135, 0.16, 0.13), ("neck1", "neck2"), k=0.08)
        B.ell((0, 0.5, 0.44), (0.1, 0.09, 0.1), "jaw", k=0.07)
        if boar:
            # a wedge: deep jowls behind, the profile straight to the disc
            B.ell((0, 0.6, 0.52), (0.11, 0.135, 0.125), "head", k=0.07)
            B.ell((0, 0.66, 0.6), (0.07, 0.05, 0.14), "head", k=0.05, R=rot(pitch=0.52))
            B.ell((0, 0.56, 0.66), (0.078, 0.088, 0.13), "head", k=0.05, R=rot(pitch=0.4))
            B.cone((0, 0.52, 0.7), (0, 0.47, 0.822), 0.06, 0.049, "head", k=0.03)
            B.ell((0.07, 0.52, 0.57), (0.05, 0.08, 0.1), "jaw", k=0.05, mirror=True)
            B.ell((0, 0.455, 0.63), (0.07, 0.05, 0.15), "jaw", k=0.05, R=rot(pitch=0.15))
            B.ell((0.045, 0.457, 0.74), (0.025, 0.03, 0.05), "head", k=0.025, mirror=True)
        else:
            B.ell((0, 0.62, 0.52), (0.1, 0.12, 0.12), "head", k=0.07)
            B.ell((0, 0.665, 0.6), (0.066, 0.045, 0.14), "head", k=0.05, R=rot(pitch=0.45))
            B.ell((0, 0.57, 0.66), (0.072, 0.08, 0.13), "head", k=0.05, R=rot(pitch=0.35))
            B.cone((0, 0.53, 0.7), (0, 0.483, 0.828), 0.058, 0.05, "head", k=0.03)
            B.ell((0.065, 0.53, 0.56), (0.045, 0.07, 0.09), "jaw", k=0.05, mirror=True)
            B.ell((0, 0.47, 0.63), (0.065, 0.05, 0.14), "jaw", k=0.05, R=rot(pitch=0.15))
        # the disc: flat and as broad as the snout, the nostrils in it
        B.ell(tuple(disc), (0.053, 0.048, 0.022), "head", k=0.012)
        for s in (-1, 1):
            B.ell((s * 0.017, disc[1] - 0.006, snout + 0.022), (0.009, 0.012, 0.012), "head", k=0.005, sub=True)
        B.ell((0.054, eye[1] + 0.03, eye[2] - 0.005), (0.03, 0.02, 0.035), "head", k=0.02, mirror=True)
        Q.eye_socket(B, tuple(eye), 0.011, yaw=0.4)
        # legs: slim on narrow trotters
        Q.foreleg(B, H, (0.065, 0.042, 0.025, 0.018, 0.018))
        Q.hindleg(B, H, (0.08, 0.046, 0.026, 0.018, 0.018), haunch=1.0 if boar else 1.15)
        Q.hoof(B, 0.082, 0.29, "toe_l", 0.02, 0.04)
        Q.hoof(B, 0.08, -0.41, "hoof_l", 0.02, 0.04)
        if boar:
            Q.tail(B, [(0, 0.63, -0.55), (0, 0.58, -0.59), (0, 0.5, -0.6), (0, 0.42, -0.6)],
                   [0.018, 0.015, 0.012, 0.009], k=0.015)
            # bristles: the ridge broken up so its outline is rough, not smooth
            from paint import fbm

            def bristle(P):
                ridge = np.clip(1 - np.abs(P[:, 0]) / 0.07, 0, 1) * np.clip((P[:, 1] - 0.68) / 0.08, 0, 1)
                return -0.012 * ridge * np.clip(fbm(P * np.array([2.5, 1, 1]), 45.0, 2, 13) * 2 - 0.6, 0, 1)

            B.relief.append(bristle)
        else:
            # the curl of the tail
            Q.tail(B, [(0, 0.64, -0.55), (0, 0.6, -0.6), (0.02, 0.56, -0.618), (0.04, 0.55, -0.6),
                       (0.038, 0.575, -0.575), (0.015, 0.585, -0.585)], [0.017, 0.014, 0.012, 0.011, 0.01, 0.008],
                   k=0.01)
            B.warp(short, stretch)
        return B

    def attachments(names):
        out = []
        for s in (1, -1):
            if boar:
                # upright, pointed and furry, at the back of the head
                along = np.array([0.5 * s, 1, -0.25])
                V, F, inner = M.leaf(np.array([0.062 * s, 0.705, 0.49]), along,
                                     np.cross(np.array([0.5 * s, 0.1, 1]), along), 0.135, 0.052, 0.018, 0.012, rows=5, cols=4,
                                     tip=0.95, tri=True)
            else:
                # half-lopped: up, then falling forward over the eyes
                # the flap faces down over the eye; its tip droops further
                along = np.array([0.6 * s, 0.55, 0.55])
                V, F, inner = M.leaf(tf([0.058 * s, 0.7, 0.515]), along,
                                     np.cross(np.array([0.1 * s, -0.45, 0.9]), along), 0.185, 0.08, 0.024, 0.009,
                                     rows=6, cols=4, tip=0.8, curl=0.5)
            out.append(M.Piece(V, F, M.one_bone(len(V), names, "ear_l" if s > 0 else "ear_r"),
                               np.where(inner > 0, 6, 4)))
            V, F = M.ball(tf(eye * [s * 0.94, 1, 1]), 0.0115, rows=5, cols=8)
            out.append(M.Piece(V, F, M.one_bone(len(V), names, "head"), np.full(len(V), 1)))
            if boar:
                # the tusks: out of the lips, curving up, out and back
                path = [(0.04 * s, 0.448, 0.752), (0.058 * s, 0.476, 0.752), (0.074 * s, 0.508, 0.738),
                        (0.081 * s, 0.532, 0.712)]
                V, F = M.tube(path, [0.015, 0.013, 0.0095, 0.0], sides=7)
                out.append(M.Piece(V, F, M.one_bone(len(V), names, "jaw"), np.full(len(V), 2)))
        return out

    def cards(body):
        out = []
        if boar:
            # the tassel of the tail
            for k in range(3):
                a = k * 2.1
                out.append(dict(root=np.array([0, 0.44, -0.6]), along=np.array([0.1 * np.sin(a), -1, 0.1 * np.cos(a)]),
                                side=np.array([np.cos(a), 0, np.sin(a)]), length=0.07, width=0.04, variant=1, bend=0.1))
        return out

    def paint(c):
        from paint import fbm, smoothstep

        P, N, tag = c.P, c.N, c.tag
        orig = P
        if not boar:
            # paint in the layout before the legs were shortened
            y = P[:, 1]
            P = P.copy()
            P[:, 1] = np.where(y < LEG * SHORT, y / SHORT, y + LEG * (1 - SHORT))
            c.P = P
        n = len(P)
        if boar:
            # grey-brown, every bristle paler at its tip, darker legs and snout
            base = np.array([0.4, 0.34, 0.27])
            col = base * (0.85 + 0.3 * fbm(P, 14.0, 3, 2))[:, None]
            dark = smoothstep(0.35, 0.15, P[:, 1]) + 0.5 * c.w("head") * smoothstep(0.6, 0.78, P[:, 2])
            col *= (1 - 0.45 * np.clip(dark, 0, 1))[:, None]
            # an even grizzle, a little stronger on the back; blotches read as camouflage
            grizzle = (0.24 + 0.18 * smoothstep(0.35, 0.75, fbm(P, 35.0, 2, 3))) * (0.75 + 0.45 * smoothstep(0.5, 0.8, P[:, 1]))
            grizzle *= 1 - 0.7 * np.clip(dark, 0, 1)
            col = col * (1 - grizzle)[:, None] + np.array([0.64, 0.58, 0.49]) * grizzle[:, None]
            # a pale band across the cheek
            cheek = c.near((0.08, 0.52, 0.64), 0.07, mirror=True) * 0.45
            col = col * (1 - cheek)[:, None] + np.array([0.56, 0.51, 0.44]) * cheek[:, None]
        else:
            # rosy grey, a little earthy below
            base = np.array([0.72, 0.58, 0.52])
            col = base * (0.9 + 0.2 * fbm(P, 6.0, 3, 2))[:, None]
            col *= (1 - 0.22 * smoothstep(0.3, 0.12, P[:, 1]))[:, None]
            col = col * (1 - 0.15 * smoothstep(0.6, 0.3, fbm(P, 20.0, 2, 7)))[:, None]
        d = smoothstep(0.35, 0.8, c.near(tuple(disc), 0.055)) * smoothstep(0.3, 0.7, N[:, 2])
        col = col * (1 - d)[:, None] + (np.array([0.3, 0.24, 0.22]) if boar else np.array([0.62, 0.42, 0.4])) * d[:, None]
        hoof = smoothstep(0.05, 0.035, P[:, 1]) * (tag == 0)
        col = col * (1 - hoof)[:, None] + np.array([0.13, 0.11, 0.1]) * hoof[:, None]
        e = tf(eye * [0.94, 1, 1])
        col[tag == 1] = np.array([0.2, 0.12, 0.06])
        Qe = orig.copy()
        Qe[:, 0] = np.abs(Qe[:, 0])
        glint = (tag == 1) & (np.linalg.norm(Qe - (e + [0.008, 0.005, 0.004]), axis=1) < 0.0035)
        col[glint] = 0.75
        col[tag == 2] = np.array([0.9, 0.87, 0.78])
        col[tag == 4] = (col[tag == 4] * 0.9) if boar else base * 0.95
        col[tag == 6] = np.array([0.42, 0.33, 0.28]) if boar else np.array([0.72, 0.52, 0.48])
        # the house pig's dark patches by the coat mask; the piglets' stripes
        blot = fbm(P * np.array([1, 1.2, 0.8]), 4.0, 4, 5)
        alpha = np.zeros(n) if boar else np.clip(3.2 * (blot - 0.5) + 0.62 - 0.5 * c.w("head", "jaw"), 0, 1)
        a = np.arctan2(P[:, 1] - 0.52, np.abs(P[:, 0]) + 1e-3)
        flank = c.w("spine", "chest", "hips", "thigh_", "scap_") * smoothstep(-0.9, -0.3, a) * smoothstep(1.4, 0.9, a)
        marks = smoothstep(0.35, 0.65, np.sin(a * 9.0 + 0.6 * np.sin(P[:, 2] * 9))) * flank if boar else np.zeros(n)
        fur = dict(size=0.02 if boar else 0.016, length=2.8 if boar else 2.0, width=0.35, strength=1.5 if boar else 0.6,
                   where=((tag == 0) | (tag == 4)) * (1 - d) * (1 - hoof), marks=marks)
        return col, alpha, fur

    heads = H if boar else {k: tuple(short(np.array(v))) for k, v in H.items()}
    feet = FEET if boar else {k: tuple(short(np.array(v))) for k, v in FEET.items()}
    name = "boar" if boar else "pig"
    return dict(name=name, paint=paint, cards=cards,
                tufts=[((0.12, 0.1, 0.08), (0.45, 0.4, 0.34)), ((0.12, 0.1, 0.08), (0.3, 0.26, 0.22))] * 2,
                scale=0.55 if boar else 0.55 * 0.82, heads=heads, body=body, attachments=attachments,
                step=0.0042, target=3900, nose=tuple(tf(nose)), feet=feet, height=0.85 if boar else 0.75,
                headzoom=1000, headat=tuple(tf((0, 0.58, 0.68))), levels=(1300, 380))


SPEC = make(False)
