"""Stealth walk and the release of a stolen sack."""

from math import cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import E, kurve, rx, rz, weich
from geraete import Y, Z
from kampf import sturz

DIEB = {
    "schleichen": (1.22, 0.95),
    "schleichen_last": (1.22, 0.95, "sack", "schulter"),
    "erwischt": (1.2, 0, "sack", "schulter", [0.35]),
    # The same length as the lift in nacht.rs.
    "einsacken": (7.0, 0, "sack", "schulter", [1.5, 2.9, 4.3]),
    "erschrecken_last": (1.2, 0, "sack", "schulter"),
    "rennen_last": (0.74, 2.52, "sack", "schulter"),
    "hochstemmen": (1.9, 0),
    "hinlegen": (2.4, 0),
    "hochkommen": (2.2, 0),
}
DIEB_EINMAL = {"erwischt", "erschrecken_last", "einsacken", "hochstemmen", "hinlegen", "hochkommen"}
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


def einsacken(f, t, hand):
    """Down in front of the goods, three armfuls into the sack with a look round after each, tie it and swing it up."""
    hoch = weich((t - 5.2) / 0.85)
    tief = weich(t / 0.75) * (1 - hoch)
    greift, stopft, schaut = 0.0, 0.0, 0.0
    voll = 0.42
    for i, k in enumerate([1.5, 2.9, 4.3]):
        greift += weich((t - k + 0.75) / 0.36) * weich((k - 0.1 - t) / 0.3)
        stopft += weich((t - k + 0.28) / 0.28) * weich((k + 0.3 - t) / 0.3)
        schaut += [1, -1, 0.7][i] * weich((t - k - 0.12) / 0.2) * weich((k + 0.62 - t) / 0.2)
        voll += [0.24, 0.2, 0.14][i] * weich((t - k) / 0.22)
    f.voll = voll
    bindet = weich((t - 4.62) / 0.3)
    schwung = weich((t - 6.05) / 0.62)
    hol = weich((t - 5.75) / 0.28) * (1 - weich((t - 6.0) / 0.3))
    ruck = kurve(t, (0, 0), (6.6, 0), (6.76, 1), (7.0, 0))
    f.stand = 0.14, 0.08
    y = 0.86 - 0.44 * tief - 0.125 * hoch - 0.028 * ruck
    f.becken = -0.03 * stopft * tief, y, -0.13 * tief - 0.089 * hoch
    beuge = 0.1 + 0.62 * tief + 0.42 * hoch + 0.2 * greift + 0.09 * stopft + 0.05 * ruck
    f.rumpf = 0.0, 0.0, beuge, -0.32 * greift - 0.1 * stopft + 0.2 * schwung * (1 - hoch) + 0.25 * hol, -0.06 * greift
    f.kopf = 0.95 * schaut - 0.3 * greift, 0.35 + 0.5 * tief * (1 - abs(schaut)) - 0.16 * hoch
    # The sack stands before him and grows, then hangs from the fist, swings forward once and lands on the back.
    steht = np.array([0.03, 0.045 + 0.7 * voll + 0.02 * stopft, 0.47])
    haengt = np.array([-0.3, 0.98, 0.34 + 0.08 * hol])
    traegt = np.array([-0.232, y + 0.517, 0.292])
    ueber = np.array([-0.4, 1.36, 0.2])
    q = schwung
    k = steht * (1 - hoch) + haengt * hoch
    k = (1 - q) ** 2 * k + 2 * q * (1 - q) * ueber + q * q * traegt
    f.sack = k, rz(-0.75 * sin(pi * q)) @ rx(-pi / 2 * (1 - q) - 0.42 * hol - 0.033 * q)
    beute = np.array([-0.33, 0.5, 0.55])
    frei = np.array([-0.24, 0.62, 0.36])
    mund = steht + [-0.05, 0.05 - 0.1 * stopft, -0.02]
    rechts = frei * (1 - greift - stopft) + beute * greift + mund * stopft if greift + stopft < 1 else beute * greift + mund * (1 - greift)
    neben = np.array([-0.27, y - 0.06, 0.06])
    rechts = neben * (1 - weich(t / 0.75)) + rechts * weich(t / 0.75)
    hand(-1, *(rechts * (1 - bindet) + k * bindet), E)
    f.offen = 1 - bindet
    links = steht + [0.05, 0.0, -0.02]
    ruhig = np.array([0.214, y + 0.33, 0.35])
    an = weich((t - 0.2) / 0.6) * (1 - weich((t - 5.2) / 0.4))
    unten = np.array([0.27, y - 0.06, 0.06]) if t < 1 else ruhig
    hand(1, *(unten * (1 - an) + links * an))


def hochstemmen(f, t, hand):
    # From flat on the face: hands under the chest, a push, one after the other the knees, and up.
    q = weich((t - 0.42) / 1.4)
    sturz(f, "sturz", 1.1 * (1 - q) + 0.0001, hand)
    druck = weich(t / 0.4)
    f.boden = {s: (druck * weich((0.62 - q) / 0.2), (s * 0.27, 0.075, 1.02 - 0.12 * s)) for s in (-1, 1)}
    los = weich((q - 0.62) / 0.38)
    for s in (-1, 1):
        ziel = np.array([s * 0.25, f.becken[1] - 0.05, f.becken[2] + 0.12])
        hand(s, *(f.hand[s][0] * (1 - los) + ziel * los))
    f.kopf = f.kopf[0] * (1 - druck), f.kopf[1] - 0.35 * druck * (1 - q)


def lager(f, q, hand):
    """Between standing at q = 0 and flat on the back at q = 1: down on the seat, the hands behind, then the back."""
    sitzt = weich(q / 0.5)
    legt = weich((q - 0.5) / 0.5)
    vor = 4 * sitzt * (1 - sitzt)
    f.fall = -pi / 2 * legt
    f.becken = 0.0, 0.9 - 0.77 * sitzt + 0.015 * legt, -0.02 - 0.12 * vor + 0.02 * legt
    f.rumpf = 0.0, 0.0, 0.06 + 0.72 * vor + 0.35 * sitzt * (1 - legt), -0.08 * legt + 0.2 * vor * (1 - legt), 0.0
    f.kopf = 0.63 * legt, 0.1 + 0.45 * vor + 0.35 * sitzt * (1 - legt)
    f.stand = 0.13, 0.04
    for s in (-1, 1):
        tritt = weich((q - (0.2 if s > 0 else 0.32)) / 0.3)
        f.fuss[s] = np.array([0.0, 0.07 * sin(pi * tritt), (0.47 + 0.36 * legt) * tritt])
        steht = np.array([s * 0.26, 0.84, 0.05])
        liegt = np.array([s * (0.295 + 0.091 * s), 0.294 + 0.232 * s, -0.017 + 0.064 * s])
        hand(s, *(steht * (1 - sitzt) + np.array([s * 0.3, 0.3, 0.1]) * sitzt * (1 - legt) + liegt * legt * sitzt))
    stuetz = weich((q - 0.24) / 0.2) * weich((0.86 - q) / 0.24)
    f.boden = {s: (stuetz, (s * 0.3, 0.075, -0.32)) for s in (-1, 1)}


def dieb(f, name, t, u, hand):
    if name == "einsacken":
        return einsacken(f, t, hand)
    if name == "hochstemmen":
        return hochstemmen(f, t, hand)
    if name in ("hinlegen", "hochkommen"):
        return lager(f, u if name == "hinlegen" else 1 - u, hand)
    a = tau * u
    if name == "rennen_last":
        # One fist at the knot, the other arm works for two.
        hand(-1, -0.222, 1.386 - 0.02 * cos(2 * a), 0.256 + 0.02 * cos(a), E)
        return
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
    if name not in ("erwischt", "erschrecken_last"):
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
    if name == "erschrecken_last":
        # What he has he holds.
        fest = f.becken
        rechts = [-0.224 + 0.3 * fest[0], fest[1] + 0.517 + 0.05 * hoch, fest[2] + 0.363 - 0.09 * hoch]
    hand(-1, *rechts, E)
    hand(1, 0.223 + 0.162 * schreck, 1.025 + 0.778 * schreck + hub - 0.166 * tief, 0.322 - 0.143 * schreck)
