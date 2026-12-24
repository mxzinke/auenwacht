"""One catch, hand shearing and drawing water."""

from math import cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import E, griff, kurve, norm, rx, ry, rz, weich
from geraete import X, Y, Z

ARBEIT = {
    "fang": (2.5, 0, "angel", "rechts", [0.39, 1.52, 2.06]),
    "scheren": (3.47, 0, "schere", "rechts", [0.27, 0.55, 0.83, 1.11, 1.42, 2.0, 2.28, 2.56, 2.84, 3.15]),
    "schoepfen": (3.83, 0, "eimer", "rechts", [1.39, 3.15]),
    "pflastern": (3.6, 0, "hammer", "rechts", [1.15, 1.6, 2.05, 2.6]),
}
HAMMER = -0.6


def kniefuss(f, b, hip):
    tiefe = hip[1] - 0.08 * f.mass
    knie = hip - tiefe * Y + sqrt(norm(f.lokal[b + 1]) ** 2 - tiefe**2) * Z
    fuss = knie + 0.052 * f.mass * Y - sqrt(norm(f.lokal[b + 2]) ** 2 - (0.052 * f.mass) ** 2) * Z
    return fuss, rx(1.82), knie - hip


def arbeit(f, name, t, u, m, hand):
    a = tau * u
    if name == "fang":
        zug = kurve(
            u, (0, 0), (0.103, 0.14), (0.271, 1), (0.4, 0.874), (0.634, 0.82), (0.834, 0.464), (1, 0.19)
        )
        frei = weich((u - 0.784) / 0.216)
        her = weich((u - 0.395) / 0.216)
        f.becken = (0.025 * sin(a), 0.894 - 0.052 * her + 0.022 * frei, 0.041 + 0.047 * her)
        f.rumpf = (
            0.058 * zug,
            0.019 * sin(a),
            0.12 - 0.182 * zug + 0.264 * her,
            -0.21 * zug + 0.32 * her,
            0.025 * zug,
        )
        f.kopf = (0.114 + sin(a) * 0.14, 0.29 - 0.184 * zug + 0.336 * her)
        hand(
            -1,
            -0.063 - 0.122 * zug + 0.096 * her - 0.184 * frei,
            1.073 + 0.182 * zug - 0.148 * her,
            0.438 - 0.038 * zug - 0.088 * frei,
            ry(-0.304 * zug) @ rx(1.16 - 1.11 * zug - 0.161 * her),
        )
        hand(
            1,
            0.119 + (0.108 - 0.119) * her + 0.123 * sin(pi * her) - 0.052 * frei,
            1.066 - 0.031 * her - 0.077 * frei,
            0.515 + 0.076 * sin(pi * her) - 0.115 * her - 0.05 * frei,
            E,
        )
    elif name == "scheren":
        f.stand = (0.179, 0.0)
        f.becken = (0, 0.455, -0.136)
        q = (u * 2) % 1
        schnitt = kurve(q, (0, 0), (0.143, 0.15), (0.714, 1), (0.833, 0.955), (1, 0))
        flocke = weich((q - 0.675) / 0.14) * weich((1 - q) / 0.136)
        k = sin(5 * a + 0.11)
        f.rumpf = (0, 0, 0.589 - 0.223 * schnitt + 0.037 * sin(a), -0.294 + 0.463 * schnitt, 0.077 * cos(a))
        f.kopf = (-0.23 + 0.259 * schnitt, 1.08 - 0.306 * schnitt)
        hand(
            -1,
            -0.271 + 0.235 * schnitt,
            (0.576 + 0.155 * schnitt + 0.015 * k + 0.033 * sin(a)) / m,
            0.424 / m,
            ry(0.425) @ rx(1.101 + 0.276 * schnitt),
        )
        hand(
            1,
            0.214 + 0.124 * flocke,
            (0.739 + 0.058 * schnitt + 0.044 * flocke) / m,
            (0.437 - 0.137 * flocke) / m,
            E,
        )
        f.oeffnen = 0.21 + 0.193 * k
        f.flocke = flocke
    elif name == "pflastern":
        # Lay a flagstone with the left hand, knock it flush, reach for the next one.
        f.stand = (0.172, 0.0)
        f.becken = (0.012 * sin(a), 0.405, -0.07)
        treffer = ARBEIT[name][4]
        punkte = [(0, 0.35), (0.22, 0.8)]
        for vor, h in zip([0.9, *treffer], treffer):
            punkte += [((vor + 0.62 * (h - vor)) / 3.6, 1.0 if h != 2.6 else 1.25), (h / 3.6, 0)]
        hub = kurve(u, *punkte, (0.83, 0.42), (1, 0.35))
        legen = weich((u - 0.02) / 0.2) * (1 - weich((u - 0.8) / 0.18))
        tief = sum(weich((t - h) / 0.05) for h in treffer) / len(treffer) * (1 - weich((u - 0.9) / 0.09))
        weg = weich((u - 0.8) / 0.12)
        f.rumpf = (0, 0.03 * sin(a), 1.36 - 0.07 * hub, 0.3 * (1 - legen) - 0.08 * legen, 0.03 * sin(a))
        f.kopf = (0.34 * (1 - legen) - 0.05, 1.34)
        x, z = 0.33 - 0.37 * legen, 0.4 + 0.18 * legen
        hoch = 0.16 * sin(pi * legen) * (u < 0.5) + 0.1 * sin(pi * legen) * (u >= 0.5)
        f.stein = np.array([x - 0.02, 0.052 + hoch - (0.034 * tief + 0.09 * weg) * (u < 0.96), z])
        if 0.5 < u < 0.96:
            f.stein[[0, 2]] = [-0.06, 0.58]
        f.stein_dreh = ry(0.7 - 0.7 * legen if u < 0.5 else 0.7 * (u >= 0.96)) @ rz(-0.3 * hoch / 0.16 if u < 0.5 else 0.0)
        f.stein_mass = 0.002 + weich((u - 0.015) / 0.03) * (1 - weich((u - 0.9) / 0.05))
        hand(1, (x + 0.09) / m, (0.13 + hoch) / m, (z - 0.12) / m, rx(1.3))
        r = rx(1.66 - 0.62 * hub)
        kopf = r @ np.array([0, 0.31, 0.093])
        ort = np.array([-0.075, 0.062 - 0.034 * tief, 0.585]) + hub * np.array([-0.03, 0.25, -0.05]) - kopf
        hand(-1, *(ort / m), r)
    else:
        tief = kurve(u, (0, 0), (0.23, 0.82), (0.365, 1), (0.48, 0.98), (0.82, 0), (1, 0))
        f.becken = (-0.032 * sin(a), 0.854 - 0.108 * tief, 0.067 + 0.06 * tief)
        f.rumpf = (-0.035 * sin(a), 0.02 * sin(a), 0.18 + 0.377 * tief, 0.096 * sin(2 * a), 0.02 * sin(a))
        f.kopf = (0.082 * sin(a), 0.54 + 0.343 * tief)
        hub = 0.122 * cos(2 * a - 0.41)
        hand(-1, -0.028, 1.17 - 0.083 * tief + hub, 0.512 + 0.139 * tief, E)
        hand(1, 0.011, 1.419 - 0.073 * tief + hub, 0.583 + 0.138 * tief, E)
        f.eimer = np.array(
            [0.018 * sin(2 * a), 1.565 - 1.032 * tief, 1.101 + 0.168 * tief + 0.054 * sin(2 * a)]
        )
        f.pendel = 0.104 * sin(2 * a - 0.24)


def anbau(b, clip, f, name, t, u):
    def punkt(i):
        return b.p[i] + b.r[i] @ griff(b.f, i)[0]

    if name == "schoepfen":
        b.p[38], b.r[38] = f.eimer, rx(f.pendel)
        b.p[34], b.p[35] = punkt(17), punkt(10)
    if name == "fang":
        land = weich((u - 0.096) / 0.493)
        frei = weich((u - 0.774) / 0.175)
        b.p[38] = (1 - land) * np.array([0.11, -1.06, 2.174]) + land * punkt(10) + 0.14 * sin(pi * land) * X
        b.r[38] = rz(pi / 2 + 0.24 * sin(u * 44) * land - 1.74 * frei) @ ry(0.344 * sin(u * 51))
        maul = b.p[38] + b.r[38] @ (0.244 * X)
        b.p[34] = (1 - frei) * maul + frei * (punkt(17) - 0.054 * Y)
    if name == "scheren":
        from scipy.spatial.transform import Rotation

        r = b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
        b.p[34] = punkt(17) + 0.094 * r @ Y
        b.r[34] = r @ rz(f.oeffnen)
        b.p[38] = punkt(10) - 0.084 * Y + 0.034 * Z
        b.r[38] = rz(-0.297 * f.flocke)
    if name == "pflastern":
        b.p[38], b.r[38], b.groesse[38] = f.stein, f.stein_dreh, f.stein_mass
