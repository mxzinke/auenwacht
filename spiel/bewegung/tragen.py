"""Shoulder loads, two-handed bundles and the pause at the destination."""

from math import asin, atan2, cos, hypot, pi, sin

import numpy as np

from gelenke import E, rx, ry, weich
from geraete import X, Y, Z

LANG = {
    "gehen_schulter": (1.28, 0.80, "stamm", "schulter"),
    "halten_schulter": (3.47, 0, "stamm", "schulter"),
    "gehen_bretter": (1.15, 1.08, "tragbretter", "schulter"),
    "halten_bretter": (3.19, 0, "tragbretter", "schulter"),
}
for art, geraet, dauer in [("schulter", "stamm", 1.8), ("bretter", "tragbretter", 1.2)]:
    for aktion in ["heben", "ablegen"]:
        LANG[aktion + "_" + art] = (dauer, 0, geraet, "schulter")
ARME = {
    "gehen_arme": (1.16, 1.02, "korb", "arme"),
    "halten": (3.34, 0, "korb", "arme"),
    # Stone, iron, a full cask: leaning back under it, with short steps and soft knees.
    "gehen_schwer": (1.10, 0.95, "korb", "arme"),
    "halten_schwer": (2.94, 0, "korb", "arme"),
    "heben": (1.2, 0, "brennholz", "arme"),
    "ablegen": (1.2, 0, "brennholz", "arme"),
}
TRAGEN = LANG | ARME
WECHSEL = {name for name in TRAGEN if name.startswith(("heben", "ablegen"))}


def kante(name):
    return np.array([-0.078, 0.01, 0.0]) if name.endswith("bretter") else np.array([-0.116, -0.036, 0.0])


STUETZE = np.array([0.114, -0.106, 0.094])


def last(f, name, u, a, geht):
    m = f.m
    abl = name.startswith("ablegen")
    q = (1 - u if abl else u) if name in WECHSEL else 1.0
    frei = 1 - weich((q - 0.06) / 0.196)
    hoch = weich((q - 0.26) / 0.696)
    f.los = frei
    if name in LANG:
        brett = name.endswith("bretter")
        schulter = f.p[15]
        neigung = (0.102 if brett else 0.043) + (0.023 * cos(2 * a - 1.08) if geht else 0.011 * sin(a))
        r = ry(0.025 * cos(a - 0.73) * geht) @ rx(hoch * neigung)
        abstand = 0.085 if brett else 0.119
        dicke = 0.10 if brett else 0.257
        ort = (
            schulter
            - abstand * X
            + (0.055 * m + dicke - 0.226 * neigung + 0.007 * sin(2 * a - 0.9)) * Y
            + 0.226 * Z
        )
        boden = np.array([-0.394 * m, dicke, 0.27 * m])
        p = boden + (ort - boden) * hoch - 0.099 * sin(pi * hoch) * X
        if name in WECHSEL and not brett:
            # First lever the near end up, keeping the far end grounded.
            ende = 1.49
            kippen = atan2(dicke, ende) - asin(min(1.0, p[1] / hypot(ende, dicke)))
            auflegen = weich((hoch - 0.404) / 0.529)
            r = rx(kippen * (1 - auflegen) + neigung * auflegen)
            anker = np.array([0, -dicke, -ende])
            p[2] += (boden[2] + anker[2] - (p + r @ anker)[2]) * (1 - auflegen)
            p[0] += (boden[0] - p[0]) * (1 - auflegen)
        f.ladung = p, r
        f.hoch = hoch
        return p + r @ kante(name) + frei * (0.111 * Y - 0.039 * X), r
    schwer = name.endswith("_schwer")
    p = np.array(
        [
            -0.18 + f.p[1, 0] * 0.47,
            0.985 * m if name in WECHSEL else f.p[1, 1] + (0.052 if schwer else 0.087) * m,
            (0.302 if schwer else 0.371) * m,
        ]
    )
    boden = np.array([-0.18, 0.104, 0.482 * m])
    p = boden + (p - boden) * hoch**0.79
    f.ladung = p, E
    return p + frei * (0.148 * Y - 0.069 * X), E
