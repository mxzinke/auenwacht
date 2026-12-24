"""Stealth walk and the release of a stolen sack."""

from math import cos, sin, sqrt, tau

import numpy as np

from gelenke import E, kurve, rx, rz, weich
from geraete import Y, Z

DIEB = {
    "schleichen": (1.22, 0.95),
    "schleichen_last": (1.22, 0.95, "sack", "schulter"),
    "erwischt": (1.2, 0, "sack", "schulter", [0.35]),
}
MITTE = -0.097 * Y - 0.504 * Z
LOS = np.array([-0.235, 1.496, 0.162])
BODEN = 0.239
FLUG = (0.53 + sqrt(0.53**2 + 19.62 * (LOS[1] + MITTE[1] - BODEN))) / 9.81


def beute(t):
    # The centre of mass follows a parabola after release.
    q = t - 0.35
    u = min(FLUG, q)
    auf = max(0, q - FLUG)
    sprung = max(0, 0.74 * auf - 4.905 * auf**2)
    p = (
        LOS
        + MITTE
        + np.array([-0.146 * u, 0.53 * u - 4.905 * u * u + sprung, -0.846 * u - 0.066 * weich(auf / 0.164)])
    )
    r = rz(0.215 * weich(q / 0.64)) @ rx(-0.891 * weich(q / FLUG) - 0.334 * weich(auf / 0.194))
    return p - r @ MITTE, r


def dieb(f, name, t, u, hand):
    a = tau * u
    f.kopf = (0.71 * sin(a - 0.216), 0.195 + 0.072 * sin(2 * a + 0.41))
    x = 0.062 * sin(a - 0.18)
    y = 0.723 - 0.033 * cos(2 * a - 0.41)
    f.becken = x, y, -0.089
    f.rumpf = (
        -0.149 * cos(a),
        0.072 * sin(a - 0.154),
        0.536 + 0.038 * cos(2 * a),
        0.171 * cos(a - 0.35),
        0.03 * sin(a),
    )
    for s in (-1, 1):
        arm = s * cos(a - 0.296)
        hand(s, s * 0.214 + x, y + 0.357 - 0.054 * arm, 0.411 - 0.093 * arm)
    if name == "schleichen_last":
        f.kopf = 0.49 * sin(a - 0.216), 0.221 + 0.058 * sin(2 * a + 0.41)
        hand(-1, -0.221 + x, y + 0.517 - 0.029 * sin(a), 0.274 + 0.021 * cos(a), E)
    if name != "erwischt":
        return
    tief = kurve(t, (0, 0), (0.143, 1), (0.29, 0), (0.682, 0), (0.79, 0.723), (1.2, 0))
    sprung = max(0, t - 0.28)
    hub = max(0, 2.014 * sprung - 4.905 * sprung**2)
    hoch = kurve(t, (0, 0), (0.153, 0.04), (0.297, 1), (0.68, 0.982), (0.773, 0.574), (0.961, 1), (1.2, 0.82))
    schreck = kurve(
        t,
        (0, 0),
        (0.093, 0.229),
        (0.241, 0.936),
        (0.38, 1),
        (0.459, 0.947),
        (0.631, 0.88),
        (0.993, 0.162),
        (1.2, 0),
    )
    f.becken = (
        x * (1 - hoch),
        0.701 + 0.188 * hoch + hub - 0.082 * tief,
        -0.089 + 0.057 * hoch - 0.055 * tief,
    )
    f.rumpf = (
        -0.149 + 0.216 * hoch,
        0.071 * sin(a),
        0.547 - 0.557 * hoch + 0.247 * tief,
        -0.17 * sin(a),
        0.081 * schreck,
    )
    f.kopf = (
        -0.103 - 0.72 * schreck + 0.86 * weich((t - 0.615) / 0.411),
        0.214 - 0.518 * schreck + 0.211 * tief,
    )
    f.stand = 0.104, 0.211
    for s in (-1, 1):
        f.fuss[s] = np.array([s * 0.036 * hub, hub * (1.231 - 0.152 * s), -hub * (0.513 - 0.358 * s)])
    hebe = kurve(
        t, (0, 0), (0.118, -0.098), (0.35, 1), (0.496, 1.669), (0.74, 1.101), (0.941, 0.642), (1.2, -0.028)
    )
    weg = weich((t - 0.35) / 0.158)
    rechts = LOS + np.array(
        [
            -0.215 * weg + 0.174 * weich((t - 0.755) / 0.44),
            0.251 * (hebe - 1),
            0.093 * (1 - hebe) + 0.077 * weg,
        ]
    )
    rechts[1] += 0.334 * weg * (1 - weich((t - 0.591) / 0.188)) - 0.312 * tief * weg
    hand(-1, *rechts, E)
    hand(1, 0.223 + 0.162 * schreck, 1.025 + 0.778 * schreck + hub - 0.166 * tief, 0.322 - 0.143 * schreck)
