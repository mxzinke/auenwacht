"""Volumes most beasts share, laid out on the skeleton heads: legs with
their muscles and joints, hooves, trotters and paws, tails. Each species
spells out trunk and head itself; that is where they differ."""

import numpy as np
from sdf import rot

v = lambda p: np.array(p, float)


def pitch(a, b):
    """The pitch that stands an ellipsoid's y axis along a -> b."""
    d = v(b) - v(a)
    return float(np.arctan2(d[2], d[1]))


def foreleg(B, H, r, muscle=1.0):
    """r: radii at the top of the arm, elbow, knee, cannon and fetlock."""
    up, fo, ca, to = (v(H[n]) for n in ("upper_l", "fore_l", "cannon_l", "toe_l"))
    B.cone(up, fo, r[0], r[1], "upper_l", k=r[1] * 0.8, mirror=True)
    # the point of the elbow behind, the forearm swelling in front
    B.ell(fo + v([0, r[1] * 0.5, -r[1] * 0.55]), (r[1] * 0.75, r[1] * 1.1, r[1] * 0.8), "upper_l", k=r[1] * 0.5,
          mirror=True)
    m = fo + (ca - fo) * 0.28 + v([0, 0, r[1] * 0.2])
    L = np.linalg.norm(ca - fo)
    B.ell(m, (r[1] * 0.85 * muscle, L * 0.3, r[1] * 0.9 * muscle), "fore_l", k=r[1] * 0.6,
          R=rot(pitch=pitch(fo, ca) + np.pi), mirror=True)
    B.cone(fo, ca, r[1] * 0.8, r[2] * 0.9, "fore_l", k=r[2] * 0.8, mirror=True)
    B.ell(ca, (r[2], r[2] * 1.1, r[2] * 1.05), ("fore_l", "cannon_l"), k=r[2] * 0.6, mirror=True)
    B.cone(ca, to, r[3], r[4], "cannon_l", k=r[3] * 0.5, mirror=True)


def hindleg(B, H, r, haunch=1.0):
    """r: radii at the hip, stifle, hock, cannon and fetlock."""
    th, sh, ho, hf = (v(H[n]) for n in ("thigh_l", "shin_l", "hock_l", "hoof_l"))
    L = np.linalg.norm(sh - th)
    # the haunch: a broad mass from the hip down over the stifle, deepest behind
    c = th + (sh - th) * 0.45 + v([-0.15 * r[0], 0, -0.35 * r[0]])
    B.ell(c, (r[0] * 0.85 * haunch, L * 0.62, r[0] * 1.15 * haunch), "thigh_l", k=r[0] * 0.6,
          R=rot(pitch=pitch(th, sh) + np.pi), mirror=True)
    B.cone(th, sh, r[0], r[1], "thigh_l", k=r[1] * 0.7, mirror=True)
    # the gaskin, then the point of the hock standing out behind
    Ls = np.linalg.norm(ho - sh)
    g = sh + (ho - sh) * 0.3 + v([0, 0, -r[1] * 0.25])
    B.ell(g, (r[1] * 0.75, Ls * 0.33, r[1] * 0.85), "shin_l", k=r[1] * 0.5, R=rot(pitch=pitch(sh, ho) + np.pi),
          mirror=True)
    B.cone(sh, ho, r[1] * 0.75, r[2] * 0.85, "shin_l", k=r[2] * 0.8, mirror=True)
    B.ell(ho + v([0, r[2] * 0.5, -r[2] * 0.7]), (r[2] * 0.6, r[2] * 0.9, r[2] * 0.7), "shin_l", k=r[2] * 0.4,
          mirror=True)
    B.ell(ho, (r[2] * 0.9, r[2], r[2]), ("shin_l", "hock_l"), k=r[2] * 0.5, mirror=True)
    B.cone(ho, hf, r[3], r[4], "hock_l", k=r[3] * 0.5, mirror=True)


def hoof(B, x, z, bone, r, h, dew=True, front=1.0):
    """Two claws under a fetlock of radius r, hoof height h, toes ahead."""
    for s in (-1, 1):
        B.ell((x + s * r * 0.55, h * 0.5, z + r * 0.15 * front), (r * 0.58, h * 0.62, r * 1.25), bone, k=r * 0.25,
              R=rot(pitch=-0.25, yaw=s * 0.08), mirror=True)
    B.box((x, h * 0.5, z + r * 0.9), (r * 0.06, h * 1.2, r * 1.0), bone, k=r * 0.12, rnd=r * 0.04, sub=True,
          mirror=True)
    B.ell((x, h + r * 0.4, z - r * 0.2), (r * 1.05, r * 0.9, r * 1.05), bone, k=r * 0.4, mirror=True)
    if dew:
        for s in (-1, 1):
            B.ell((x + s * r * 0.6, h + r * 1.6, z - r * 1.7), (r * 0.28, r * 0.25, r * 0.34), bone, k=r * 0.2,
                  mirror=True)


def paw(B, x, z, bone, r, toes=True):
    """A pad of four toes under a wrist of radius r, toes ahead."""
    B.ell((x, r * 0.85, z), (r * 1.15, r * 0.85, r * 1.5), bone, k=r * 0.35, mirror=True)
    B.ell((x, r * 1.2, z - r * 0.6), (r * 0.95, r * 0.9, r * 1.0), bone, k=r * 0.4, mirror=True)
    if toes:
        for s in (-1, 1):
            B.box((x + s * r * 0.3, r * 0.8, z + r * 1.1), (r * 0.05, r * 0.5, r * 0.45), bone, k=r * 0.12,
                  rnd=r * 0.04, sub=True, mirror=True)


def tail(B, pts, radii, k=0.03):
    n = len(pts)
    bones = ["tail1"] * 2 + ["tail2"] * max(1, (n - 2) // 2) + ["tail3"] * n
    B.chain([v(p) for p in pts], radii, bones[:n], k=k)


def eye_socket(B, c, r, lids=True, yaw=0.0, side=1.0):
    """A socket for a ball eye of radius r at c (left side) with lids."""
    B.ell(c, (r * 1.15, r * 0.85, r * 1.2), "head", k=r * 0.4, sub=True, R=rot(yaw=yaw), mirror=True)
    if lids:
        x, y, z = c
        B.ell((x + r * 0.15, y + r * 0.75, z), (r * 0.75, r * 0.38, r * 1.15), "head", k=r * 0.35,
              R=rot(yaw=yaw, pitch=0.2), mirror=True)
        B.ell((x + r * 0.1, y - r * 0.8, z + r * 0.1), (r * 0.65, r * 0.3, r * 1.0), "head", k=r * 0.35,
              R=rot(yaw=yaw, pitch=-0.15), mirror=True)
