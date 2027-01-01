"""One catch, hand shearing and drawing water."""

from math import asin, cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import E, einheit, griff, hieb, kurve, norm, rx, ry, rz, schlagfolge, weich
from geraete import X, Y, Z

ARBEIT = {
    "fang": (2.5, 0, "angel", "rechts", [0.39, 1.52, 2.06]),
    "scheren": (3.47, 0, "schere", "rechts", [0.27, 0.55, 0.83, 1.11, 1.42, 2.0, 2.28, 2.56, 2.84, 3.15]),
    "schoepfen": (3.83, 0, "eimer", "rechts", [1.39, 3.15]),
    # Three strokes, and with the cut one step to the right; at last the saw is drawn back out of it to the left.
    "saegen": (4.2, 0, "klobsaege", "rechts", [0.25, 1.65, 3.05]),
    "saegen_zurueck": (1.0, 0, "klobsaege", "rechts"),
    "pflastern": (3.6, 0, "hammer", "rechts", [1.15, 1.6, 2.05, 2.6]),
    "haemmern": (2.2, 0, "kluepfel", "rechts", [0.49, 1.16, 1.98]),
    "hacken": (4.7, 0, "axt", "rechts", [1.32]),
    "entasten": (2.35, 0, "axt", "rechts", [1.02]),
    "ruehren": (2.9, 0, "maischholz", "arme", [0.9, 2.35]),
    "salzen": (2.7, 0),
    # The peel goes in with dough and comes out bare, or in bare and out with bread.
    "einschiessen": (4.2, 0, "schieber", "arme", [1.9]),
    "ausbacken": (4.2, 0, "schieber", "arme", [2.1]),
    "abschieben": (4.2, 0, "schieber", "arme", [1.95]),
    "gehen_schieber": (1.16, 1.0, "schieber", "arme"),
    "halten_schieber": (3.6, 0, "schieber", "arme"),
    "formen": (4.6, 0, "", "", [0.7, 3.5]),
    # At the forge between two rounds with the hammer.
    "gluehen": (3.2, 0, "", "", [2.1]),
    "halten_zange": (3.4, 0),
    "abschrecken": (5.2, 0, "", "", [0.95]),
    "ausschlagen": (1.8, 0, "", "", [1.02]),
    "abfuellen": (5.0, 0, "kelle", "rechts", [1.72, 4.22]),
    "absacken": (5.0, 0, "", "", [1.2, 3.4]),
    "brechen": (2.6, 0, "spitzhacke", "rechts", [1.12]),
    # Lower: the heap before the gallery is only up to the knee.
    "brechen_halde": (2.6, 0, "spitzhacke", "rechts", [1.12]),
    # The same pick down into the ice before the feet.
    "eishacken": (2.6, 0, "spitzhacke", "rechts", [1.12]),
    # At the wheel of the crane: half a turn for each hand.
    "haspeln": (2.8, 0, "", "", [0.0, 1.4]),
    # At the crank of a well: a round and a half down, the same up again, see tief() in regeln/src/brunnen.rs.
    "kurbeln": (5.75, 0, "", "", [0.7, 1.22, 3.4, 4.0, 4.6]),
    # At the rope of the bell tower, one pull and back up with it.
    "laeuten": (2.2, 0, "", ""),
    # On the threshing floor. Two of them strike by turns, half a round apart.
    "dreschen": (1.8, 0, "flegel", "rechts", [1.2]),
    "gabeln": (3.4, 0, "mistgabel", "rechts", [0.8]),
    # Clearing snow: along the ground, up with it and off to the left.
    "schippen": (3.2, 0, "schneeschippe", "rechts", [0.55, 1.62]),
    # The cut corn is set up on its foot, the band goes round it and is pulled tight.
    "binden": (4.0, 0),
    # Before the workshop: at the upright loom, and on the bench with needle and with last and hammer.
    "weben": (4.4, 0, "", "", [1.0, 3.2]),
    "naehen": (2.6, 0, "nadel", "rechts", [0.5]),
    "schustern": (2.4, 0, "schusterhammer", "rechts", [0.55, 1.0, 1.45]),
    # Straps on the yoke, and grease for a hub.
    "schirren": (2.6, 0),
    "schmieren": (6.4, 0, "schmierpinsel", "rechts"),
}
# Between the hands on the flail and on the fork, the length of the staff to its strap, and when the straw leaves the tines.
FLEGEL = 0.24, 1.22
GABEL = 0.36, 1.92
SCHIPPE = 0.34, 1.62
# The sheaf stands so far before the one who ties it. Also in regeln/src/not.rs.
BINDET = 0.5
ZANGE = {"schmieden", "gluehen", "halten_zange", "abschrecken"}
# The grip on the bellows' rope: beside, its middle, before the smith, and how far it goes. Also in bild/src/gewerk.rs.
ZUG = -0.36, 1.35, 0.28, 0.17
# The two casks beside the brewer: across, and along.
FAESSER = -0.58, (0.27, 0.75)
SCHIEBER = {"einschiessen", "ausbacken", "abschieben", "gehen_schieber", "halten_schieber"}
# Shaping a loaf: where the lump waits, where the finished one is pushed to, and when. Also in bild/src/geraetschaft.rs.
FORMEN = -0.3, 0.42, 0.62, 0.18
TISCH = 0.935
HAMMER = -0.6
# The wheel of the crane: how high its hub is, how far out the grips, and how far before the one who turns it. Also in zimmerei/src/bruch.rs.
HASPEL = 1.12, 0.54, 0.36
# The crank: how high its axle is, how long the arm, how far before the one who turns it. The first two also in zimmerei/src/brunnen.rs,
# the third in regeln/src/brunnen.rs.
KURBEL = 1.28, 0.2, 0.41
# The bell's rope: the middle of its way at the hands, how far it goes up and down, how far before the ringer, and between the fists.
# Also in regeln/src/gelaeut.rs, zimmerei/src/glockenturm.rs and bild/src/glockenturm.rs.
GLOCKENSEIL = 1.34, 0.25, 0.31, 0.13
# The left hand is off the axe: down to the next log, onto the block with it, back to the handle.
NACHLEGEN = 1.72, 2.12, 2.62, 3.32, 3.56, 4.16
KLOTZ = np.array([0.0, 0.601, 1.055])
STAPEL = np.array([0.42, 0.25, 0.7])
MEISSEL = np.array([0.07, 0.99, 0.62])
# So far from the right the handle of the mallet points at the chisel.
KLUEPFEL = 0.8


# So fast the sawyer goes along the trunk, metres a second to his right. Also in bild/src/leute/ablauf.rs.
SAEGEGANG = {"saegen": 0.0286, "saegen_zurueck": -0.2333}
# Between his fists on the bar of the saw.
SAEGEHOLM = 0.34


def seitschritt(q, weit, hub):
    """One foot of somebody who goes sideways, seen from himself: it stays behind on the ground, then comes after."""
    q %= 1
    if q >= hub:
        return weit * (q - hub - (1 - hub) / 2), 0.0
    return weit * (1 - hub) * (0.5 - weich(q / hub)), 0.045 * sin(pi * q / hub)


# At the oven: the rear grip across, up and forward, its way, and how far the trunk is turned.
OFEN = [-0.24, 1.112, 0.02, 0.38, -0.8, 0.05]
ZWEITER = 0.3


def kniefuss(f, b, hip):
    tiefe = hip[1] - 0.08 * f.mass
    knie = hip - tiefe * Y + sqrt(norm(f.lokal[b + 1]) ** 2 - tiefe**2) * Z
    fuss = knie + 0.052 * f.mass * Y - sqrt(norm(f.lokal[b + 2]) ** 2 - (0.052 * f.mass) ** 2) * Z
    return fuss, rx(1.82), knie - hip


def gabel(t):
    """The rear hand and the staff: under the straw, up with it, a shake and off to the left."""
    ein = kurve(t, (0, 0.1), (0.45, 0.25), (0.8, 1), (1.0, 1), (1.35, 0), (3.4, 0.1))
    hoch = kurve(t, (0, 0.18), (0.8, 0), (1.0, 0.02), (1.5, 0.8), (1.66, 0.66), (1.92, 1), (2.3, 0.72), (3.4, 0.18))
    wurf = kurve(t, (0, 0), (1.5, 0), (1.92, 0.8), (2.15, 1), (2.9, 0), (3.4, 0))
    ort = np.array([-0.27 + 0.05 * wurf, 0.98 - 0.12 * ein - 0.02 * hoch, 0.16 + 0.13 * ein])
    vorn = np.array([-0.1 + 0.2 * wurf, 0.8 - 0.175 * ein + 0.33 * hoch, 0.46 + 0.14 * ein])
    achse = einheit(vorn - ort)
    quer = einheit(np.cross(achse, Y))
    return ort, np.column_stack((quer, achse, np.cross(quer, achse))), ein, hoch, wurf


def schippe(t, m):
    """As gabel, but the blade slides over the ground before it comes up."""
    schub = kurve(t, (0, 0.1), (0.25, 0), (0.95, 1), (1.9, 1), (3.2, 0.1))
    hoch = kurve(t, (0, 0.06), (0.25, 0), (0.95, 0), (1.55, 1), (1.72, 0.94), (2.5, 0.3), (3.2, 0.06))
    wurf = kurve(t, (0, 0), (1.15, 0), (1.62, 1), (1.85, 1), (2.7, 0), (3.2, 0))
    ort = np.array([-0.31 + 0.5 * (1 - m) + 0.02 * wurf, 0.72 + 0.1 * hoch, -0.02 + 0.14 * schub])
    spitze = np.array([0.08 + 0.55 * wurf, 0.02 + 0.44 * hoch, 0.92 + 0.3 * schub - 0.14 * wurf])
    achse = einheit(spitze - ort)
    quer = einheit(np.cross(achse, Y))
    r = np.column_stack((quer, achse, np.cross(quer, achse)))
    return ort, r @ ry(-0.45 * wurf * weich((t - 1.35) / 0.3)), schub, hoch, wurf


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
            -0.2 - 0.05 * zug + 0.06 * her - 0.1 * frei,
            1.073 + 0.182 * zug - 0.148 * her,
            0.438 - 0.02 * zug + 0.05 * her - 0.088 * frei,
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
    elif name in SAEGEGANG:
        # Up to the chin and down to the belt, with the weight of the back. The blade stands on the middle of the trunk, 0.68 m before the feet.
        zurueck = name == "saegen_zurueck"
        w = 3 * a
        hub = 0.02 * sin(a) if zurueck else cos(w + 0.22 * sin(w)) * (1 - 0.06 * sin(a) ** 2)
        tief = 0.5 - 0.5 * hub
        f.stand = (0.165, 0.05)
        for s, ab in ((-1, 0.03), (1, 0.53)) if not zurueck else ((1, 0.03), (-1, 0.53)):
            x, y = seitschritt(u - ab, SAEGEGANG[name] * ARBEIT[name][0], 0.36 if zurueck else 0.13)
            f.fuss[s] = np.array([x / m, y, 0.0])
        f.becken = (0.012 * sin(a), 0.905 - 0.05 * tief, -0.02 - 0.05 * tief + 0.55 * (1 - m))
        f.rumpf = (0.01 * sin(a), 0.014 * sin(a), 0.1 + 0.3 * tief, 0.02 * sin(a), 0)
        f.kopf = (-0.08, 0.42 + 0.14 * tief)
        r = rz(-0.05 * tief)
        ort = np.array([-SAEGEHOLM / 2, 1.26 + 0.17 * hub, 0.4])
        hand(-1, *(ort / m), r @ np.column_stack((-Y, X, Z)))
        hand(1, *((ort + SAEGEHOLM * r[:, 0]) / m), r @ np.column_stack((Y, -X, Z)))
    elif name == "haemmern":
        # A mortise in the beam on the trestles: the left hand holds the chisel, the mallet comes from above.
        treffer = ARBEIT[name][4]
        dt = min(((t - h + 1.1) % 2.2 - 1.1 for h in treffer), key=abs)
        hoch = 0.8 + 0.1 * cos(a - 0.5)
        # Up beside the right ear, never before the face, and down on the chisel with all the speed of the arm.
        hub = hoch * (1 - hieb(dt, (-0.19, 0), (0, 1), (0.05, 0.86), (0.1, 0.9), (0.33, 0), vor=((-0.33, 0),)))
        f.stand = (0.158, 0.07)
        f.becken = (-0.02, 0.872 - 0.012 * (1 - hub), 0.02 + 0.016 * (1 - hub) + 0.55 * (1 - m))
        f.rumpf = (0.03 * (1 - hub), 0.012 * sin(a), 0.34 + 0.09 * (1 - hub), -0.3 * hub + 0.06 * (1 - hub), 0)
        f.kopf = (0.1 + 0.22 * hub + 0.03 * sin(a), 0.6 + 0.05 * (1 - hub))
        tief = sum(weich((t - h) / 0.04) for h in treffer) * 0.007 - 0.021 * weich((t - 2.06) / 0.14)
        eisen = MEISSEL - tief * Y
        hand(1, *(eisen / m), rz(0.05 * sin(a)))
        r = ry(KLUEPFEL * (1 - hub)) @ rz(0.3 * hub) @ rx(pi / 2 - 1.75 * hub)
        trifft = eisen + 0.098 * Y - ry(KLUEPFEL) @ rx(pi / 2) @ np.array([0, 0.24, 0.0925])
        ort = trifft * (1 - hub) + np.array([-0.38, 1.4, 0.27]) * hub + pi * hub * (1 - hub) ** 4 * np.array([0.085, 0.0, -0.013])
        # On its last stretch the face comes straight down on the chisel.
        hand(-1, *(ort / m), r)
    elif name == "hacken":
        ab, unten, greift, oben, los, an = NACHLEGEN
        frei = weich((t - ab) / 0.4) * (1 - weich((t - los) / (an - los)))
        schlag = hieb(
            t, (1.04, 0.0), (1.32, 1), (1.4, 0.93), (1.46, 0.945), (1.7, 0.72), (ab + 0.5, 0.33), (4.7, 0.33), vor=((0, 0.33),)
        )
        bueck = weich((t - ab) / (unten - ab)) * (1 - weich((t - greift) / (oben - greift)))
        legt = weich((t - greift) / (oben - greift)) * (1 - weich((t - los) / (an - los)))
        f.frei = frei
        f.stand = (0.19, 0.12)
        f.becken = (-0.03 + 0.06 * schlag + 0.05 * bueck, 0.894 - 0.078 * schlag - 0.27 * bueck - 0.06 * legt, 0.09 * schlag - 0.05 + 0.06 * bueck + 0.19 * legt + 1.15 * (1 - m) * (bueck + legt))
        f.rumpf = (
            0.07 * (schlag - 0.4),
            0.03 * bueck,
            -0.066 + 0.598 * schlag + 1.0 * bueck + 0.86 * legt,
            -0.18 + 0.19 * schlag + 0.1 * bueck - 0.3 * legt,
            0,
        )
        f.kopf = (-0.1 + 0.42 * bueck, 0.31 + 0.22 * schlag + 0.6 * bueck + 0.62 * legt)
        r = ry(-0.266 * (1 - schlag)) @ rx(-0.52 + 2.18 * schlag)
        axt = np.array(
            [
                -0.124 + 0.109 * schlag,
                1.635 * (1 - schlag) + 0.931 / m * schlag,
                0.277 * (1 - schlag) + 0.395 / m * schlag,
            ]
        )
        stiel = axt + (r @ Y) * (0.192 - 0.027 * schlag)
        # Meanwhile the axe leans at the right shoulder.
        ruht = np.array([-0.37, 1.1 - 0.5 * bueck - 0.22 * legt, 0.27 + 0.26 * bueck + 0.31 * legt])
        dreh, kipp = -0.266 * (1 - schlag), -0.52 + 2.18 * schlag
        r = ry(dreh + (-0.18 - dreh) * frei) @ rx(kipp + (0.2 + 0.6 * bueck + 0.8 * legt - kipp) * frei) @ rz(0.18 * frei)
        hand(-1, *(axt * (1 - frei) + ruht * frei + np.array([-0.08, -0.05, 0.13]) * sin(pi * frei)), r)
        q = weich((t - greift) / (oben - greift))
        f.scheit = STAPEL * (1 - q) + KLOTZ * q + 0.26 * sin(pi * q) * Y
        griffort = (f.scheit + np.array([0.035, 0.232, -0.02])) / m
        if t > los or t < unten:
            griffort = griffort + 0.09 * Y * weich(abs(t - (los if t > los else unten)) / 0.16)
        links = stiel * (1 - frei) + griffort * frei
        links = links + np.array([0.13, 0.05, 0.05]) * sin(pi * frei) * (t < 3)
        hand(1, *links, r)
    elif name == "entasten":
        # Down on a trunk that lies on the ground, bent over it with wide feet.
        schlag = hieb(t, (0.68, 0.0), (1.02, 1), (1.1, 0.93), (1.18, 0.95), (1.45, 0.76), (2.35, 0.36), vor=((0, 0.36),))
        f.stand = (0.235, 0.1)
        f.becken = (-0.02 + 0.03 * schlag, 0.88 - (0.165 + 0.35 * (1 - m)) * schlag, -0.05 - (0.05 - 0.5 * (1 - m)) * schlag)
        f.rumpf = (0.07 * (schlag - 0.4), 0, -0.05 + 0.98 * schlag, -0.2 + 0.24 * schlag, 0)
        f.kopf = (-0.08, 0.5 + 0.42 * schlag)
        r = ry(-0.25 * (1 - schlag)) @ rx(-0.5 + 2.3 * schlag)
        axt = np.array([-0.12 + 0.1 * schlag, 1.6 * (1 - schlag) + 0.65 / m * schlag, 0.28 * (1 - schlag) + 0.4 / m * schlag])
        hand(-1, *axt, r)
        hand(1, *(axt + (r @ Y) * (0.19 - 0.02 * schlag)), r)
    elif name == "ruehren":
        # The paddle goes round through the mash, the arms lead it and the back follows.
        blatt = np.array([0.16 * cos(a), 0.17, 0.75 + 0.15 * sin(a)])
        oben = np.array([-0.19 + 0.6 * (1 - m) + 0.08 * cos(a + 0.35), 1.02, 0.5 + 0.1 * sin(a + 0.35)])
        achse = einheit(oben - blatt)
        quer = einheit(np.cross(achse, Z))
        r = np.column_stack((quer, achse, np.cross(quer, achse)))
        ort = blatt + 0.95 * achse
        f.stand = (0.17, 0.1)
        f.becken = (0.05 * cos(a + 0.2), 0.872 + 0.01 * sin(2 * a), 0.03 + 0.05 * sin(a + 0.2))
        f.rumpf = (0.05 * cos(a), 0.05 * cos(a), 0.3 + 0.1 * sin(a + 0.2), 0.16 * cos(a + 0.5), 0.02 * cos(a))
        f.kopf = (0.08 * cos(a), 0.6 + 0.05 * sin(a))
        hand(-1, *(ort / m), r)
        hand(1, *((ort + 0.233 * achse) / m), r)
    elif name == "gehen_schieber":
        r = rx(pi / 2 - 0.1 - 0.012 * sin(2 * a))
        ort = np.array([OFEN[0], OFEN[1] + 0.012 * sin(2 * a - 0.6), OFEN[2]])
        hand(-1, *(ort / m), r)
        hand(1, *((ort + ZWEITER * r[:, 1]) / m), r)
    elif name == "halten_schieber":
        # Waits at the mouth, the peel ready, and looks at the crust.
        f.stand = (0.15, 0.03)
        f.fuss[1] = np.array([0.02, 0.0, 0.12])
        f.becken = (0.02 + 0.02 * sin(a), 0.9 + 0.004 * sin(2 * a), -0.01)
        f.rumpf = (0.03 * sin(a), 0.03 * sin(a), 0.1 + 0.05 * sin(a - 0.6), OFEN[4] + 0.04 * sin(a), 0.03 * sin(a))
        f.kopf = (0.3 + 0.12 * sin(a), 0.24 + 0.08 * sin(a - 0.6))
        r = rx(pi / 2 - 0.05 - 0.015 * sin(a))
        ort = np.array([OFEN[0] + 0.02 * sin(a), OFEN[1] - 0.04 + 0.008 * sin(2 * a), OFEN[2] - 0.02])
        hand(-1, *(ort / m), r)
        hand(1, *((ort + ZWEITER * r[:, 1]) / m), r)
    elif name == "formen":
        # Tear a piece off the lump, round it under both palms, push it over to the others.
        lager, ziel, ab, weg = FORMEN
        holt = kurve(u, (0, 0.6), (0.06, 1), (0.13, 1), (0.23, 0), (0.86, 0), (1, 0.6))
        rollt = weich((u - 0.2) / 0.07) * (1 - weich((u - 0.56) / 0.06))
        schiebt = weich((u - ab) / weg)
        zurueck = weich((u - ab - weg) / 0.16)
        w = 5 * tau * (u - 0.2)
        f.stand = (0.16, 0.05)
        f.becken = (-0.03 * holt + 0.05 * schiebt * (1 - zurueck) + 0.012 * rollt * cos(w), 0.892 - 0.01 * rollt, 0.03 + 0.01 * rollt * sin(w))
        seite = schiebt * (1 - zurueck)
        f.rumpf = (0.1 * seite, 0.02 * sin(a), 0.3 + 0.06 * rollt + 0.05 * seite, -0.12 * holt + 0.42 * seite, -0.03 * holt)
        f.kopf = (-0.16 * holt + 0.3 * seite, 0.62 + 0.03 * sin(2 * a))
        x = lager * weich(1 - (u - 0.13) / 0.1) + ziel * schiebt
        if u > ab + weg:
            x = lager
        f.laib = np.array([x, TISCH, 0.47]), 0.002 + weich((u - 0.08) / 0.07) * (u < ab + weg - 0.001), 4 * weich((u - 0.2) / 0.4) * pi
        rechts = np.array([-0.082 + 0.03 * rollt * cos(w), TISCH + 0.075 + 0.02 * (1 - rollt), 0.455 + 0.03 * rollt * sin(w)])
        rechts[0] += ziel * schiebt * (1 - zurueck) - 0.01 * seite
        rechts[0] += (lager + 0.06) * holt
        rechts[1] += 0.05 * holt + 0.13 * sin(pi * zurueck) + 0.04 * sin(pi * weich((u - 0.1) / 0.12))
        hand(-1, *(rechts / m))
        links = np.array([0.095 + 0.03 * rollt * cos(w), TISCH + 0.075, 0.475 + 0.03 * rollt * sin(w)])
        beiseite = weich((u - 0.54) / 0.07) * (1 - weich((u - 0.88) / 0.1))
        links += beiseite * np.array([0.13, 0.12, -0.2]) + (1 - rollt) * (1 - beiseite) * np.array([0.02, 0.03, -0.02])
        hand(1, *(links / m))
    elif name in ("einschiessen", "ausbacken", "abschieben"):
        # In with a long push from the back leg, down on the floor of the oven or on the table. The dough stays behind with a jerk,
        # under the loaves the blade goes in flat from this side. Into the baskets it is tipped, and pulled away from under them.
        kippt = 0.0
        if name == "ausbacken":
            rein = kurve(u, (0, 0), (0.1, -0.25), (0.19, -0.35), (0.42, 1), (0.5, 1), (0.8, 0), (1, 0))
            tief = kurve(u, (0, 0), (0.19, 0.7), (0.32, 1), (0.48, 1), (0.6, 0), (1, 0))
        elif name == "einschiessen":
            rein = kurve(u, (0, 0), (0.12, 0), (0.38, 1), (0.45, 0.98), (0.5, 0.72), (0.56, 0.7), (0.78, 0), (1, 0))
            tief = kurve(u, (0, 0), (0.2, 0), (0.4, 1), (0.52, 1), (0.66, 0), (1, 0))
        else:
            rein = kurve(u, (0, 0), (0.12, 0), (0.36, 0.72), (0.45, 0.68), (0.51, 0.1), (0.6, 0.1), (0.78, 0), (1, 0))
            tief = 0.0
            kippt = kurve(u, (0, 0), (0.16, 0), (0.4, 1), (0.52, 1), (0.72, 0), (1, 0))
        f.stand = (0.15, 0.03)
        f.fuss[1] = np.array([0.02, 0.0, 0.2])
        f.fuss[-1] = np.array([-0.03, 0.0, -0.1])
        f.becken = (0.02 - 0.02 * rein, 0.882 - 0.032 * abs(rein) + 0.004 * sin(2 * a), -0.02 + 0.16 * rein)
        f.rumpf = (0, 0.01 * sin(a), 0.12 + 0.24 * rein, OFEN[4] + OFEN[5] * rein, 0.02 * sin(a))
        f.kopf = (0.42 - 0.3 * rein, 0.26 + 0.1 * rein)
        r = rx(pi / 2 - 0.13 + 0.215 * tief + 0.33 * kippt)
        ort = np.array([OFEN[0], OFEN[1] - 0.047 * tief + 0.158 * kippt, OFEN[2] + OFEN[3] * rein])
        hand(-1, *(ort / m), r)
        hand(1, *((ort + ZWEITER * r[:, 1]) / m), r)
    elif name == "gluehen":
        # Left the iron in the coals, right the rope of the bellows, down with the weight of the shoulder.
        x, hoch, z, weit = ZUG
        zug = 0.5 - 0.5 * cos(a)
        f.stand = (0.17, 0.12)
        f.becken = (-0.03 * zug, 0.89 - 0.03 * zug, 0.06 + 0.6 * (1 - m))
        f.rumpf = (0.03 * zug, -0.03 * zug, 0.2 + 0.06 * zug, 0.12 - 0.16 * zug, -0.05 * zug)
        f.kopf = (-0.1 + 0.05 * sin(a), 0.5 + 0.05 * zug)
        hand(-1, x / m, (hoch + weit * cos(a)) / m, z / m, rx(-0.2))
        hand(1, (0.2 + 0.012 * sin(a)) / m, (1.09 + 0.012 * sin(2 * a)) / m, (0.58 + 0.015 * sin(a)) / m, rx(0.1) @ rz(0.35 * sin(a)))
    elif name == "halten_zange":
        f.stand = (0.16, 0.08)
        f.becken = (0.02 * sin(a), 0.905 + 0.004 * sin(2 * a), 0.0)
        f.rumpf = (0.02 * sin(a), 0.02 * sin(a), 0.1, 0.03 * sin(a), 0)
        f.kopf = (0.12, 0.36 + 0.03 * sin(a))
        hand(-1, -0.27, 0.9 + 0.01 * sin(a), 0.1 + 0.01 * sin(2 * a))
        hand(1, 0.21, 1.02 + 0.012 * sin(a), 0.4, rx(-0.05))
    elif name == "abschrecken":
        # Down into the trough, stir until it stops hissing, up again and a look along it.
        tief = kurve(t, (0, 0), (0.35, 0), (1.05, 1), (3.3, 1), (4.1, 0), (5.2, 0))
        schaut = weich((t - 3.7) / 0.6) * (1 - weich((t - 4.7) / 0.5))
        rund = tief * weich((t - 1.0) / 0.5)
        w = 2.6 * tau * (t - 1.0) / 2.3
        f.stand = (0.17, 0.14)
        f.becken = (0.02 * tief, 0.895 - 0.08 * tief, 0.03 + (0.07 + 0.6 * (1 - m)) * tief)
        f.rumpf = (-0.05 * tief, 0, 0.12 + 0.42 * tief, -0.18 * tief + 0.1 * schaut, 0)
        f.kopf = (0.1, 0.36 + 0.3 * tief - 0.12 * schaut)
        # The free hand shields the face from the steam.
        schirm = weich((t - 0.9) / 0.4) * (1 - weich((t - 3.0) / 0.7))
        hand(-1, -0.27 + 0.16 * schirm, 0.9 + 0.35 * schirm, 0.1 + 0.52 * schirm)
        hand(
            1,
            (0.21 - 0.09 * tief + 0.03 * rund * cos(w)) / m,
            (1.02 - 0.2 * tief + 0.16 * schaut) / m,
            (0.4 + 0.22 * tief + 0.03 * rund * sin(w) + 0.03 * schaut) / m,
            ry(-0.5 * schaut) @ rx(-0.05 + 1.0 * tief - 0.25 * schaut),
        )
    elif name == "ausschlagen":
        # The sheaf over the shoulder and down on the rim, a shake until the last grain has fallen.
        schlag = kurve(t, (0, 0.55), (0.55, 0), (0.82, 0.25), (1.02, 1), (1.12, 0.9), (1.22, 0.97), (1.32, 0.9), (1.8, 0.55))
        f.stand = (0.17, 0.11)
        f.becken = (-0.02 + 0.02 * schlag, 0.9 - 0.05 * schlag, -0.03 + 0.07 * schlag)
        f.rumpf = (0.04 * schlag, 0, 0.02 + 0.4 * schlag, -0.2 + 0.22 * schlag, 0)
        f.kopf = (-0.05, 0.4 + 0.22 * schlag)
        kipp = -0.75 + 2.6 * schlag
        f.garbe = np.array([-0.06 + 0.05 * schlag, 1.5 - 0.62 * schlag + 0.1 * sin(pi * schlag), 0.24 + 0.17 * schlag + 0.02 * sin(pi * schlag)]), rx(kipp)
        for s in (-1, 1):
            hand(s, *((f.garbe[0] + f.garbe[1] @ np.array([0.075 * s, 0.1 + 0.02 * s, 0.0])) / m), None)
    elif name == "abfuellen":
        # Out of the tun into the funnel, first the far cask and then the near one.
        v = (2 * u) % 1
        ziel = FAESSER[1][1] if u < 0.5 else FAESSER[1][0]
        taucht = kurve(v, (0, 0), (0.12, 0.8), (0.2, 1), (0.36, 0), (1, 0))
        hin = kurve(v, (0, 0), (0.3, 0), (0.56, 1), (0.82, 1), (1, 0))
        kipp = kurve(v, (0, 0), (0.58, 0), (0.7, 1), (0.82, 1), (0.92, 0), (1, 0))
        nah = 1 - ziel / FAESSER[1][1]
        f.stand = (0.19, 0.08)
        f.becken = (-0.02 - (0.08 + 0.5 * (1 - m)) * hin, 0.825 - 0.05 * taucht - 0.02 * hin, 0.1 + 0.04 * taucht + (0.05 + 0.7 * (1 - m) - (0.3 + 0.7 * (1 - m)) * nah) * hin)
        f.rumpf = (-0.12 * hin, 0.05 * hin, 0.47 + 0.23 * taucht + 0.16 * hin, 0.12 * taucht - 0.12 * (1 - hin) - (0.3 + 0.6 * nah) * hin, 0.2 * hin)
        f.kopf = (-0.5 * hin, 0.62 + 0.12 * taucht)
        r = rz(0.9 * kipp + 0.4 * (1 - kipp)) @ rx(-0.62 + 0.17 * hin)
        becher = np.array([-0.04, 0.72 - 0.27 * taucht, 0.62]) * (1 - hin) + np.array([FAESSER[0] + 0.02 + 0.09 * kipp, 0.73, ziel - 0.03 + 0.06 * nah]) * hin + 0.05 * sin(pi * hin) * Y
        f.becher = becher, kipp
        hand(-1, *((becher + 0.3 * r[:, 1]) / m), r)
        # The left one rests on the rim of the tun and slides along it.
        x = 0.15 - 0.2 * hin
        hand(1, x / m, 0.69 / m, (0.75 - sqrt(0.38**2 - x * x)) / m, ry(-0.9 * hin - asin(x / 0.38)) @ rx(0.3) @ rz(pi / 2))
    elif name == "absacken":
        # Both hands hold the mouth open under the slide, shake it down, and pat it.
        ruck = max(kurve(((t - h) % 5.0), (0, 1), (0.16, 0), (0.3, 0.5), (0.45, 0), (4.8, 0), (5, 1)) for h in ARBEIT[name][4])
        f.stand = (0.2, 0.1)
        f.becken = (0.012 * sin(a), 0.68 + 0.03 * ruck, 0.02 + 0.5 * (1 - m))
        f.rumpf = (0, 0.012 * sin(a), 0.98 - 0.05 * ruck, 0.04 * sin(a), 0)
        f.kopf = (0.05 * sin(a), 0.95 - 0.12 * sin(a) ** 2)
        for s in (-1, 1):
            hand(s, (0.125 * s) / m, (0.64 + 0.035 * ruck) / m, (0.6 + 0.012 * sin(2 * a)) / m)
    elif name in ("brechen", "brechen_halde"):
        # The pick from over the right shoulder into the face of the rock, and a jerk to get it out.
        halde = name == "brechen_halde"
        schlag = hieb(t, (0.82, 0.0), (1.12, 1), (1.34, 1), (1.5, 0.93), (1.62, 0.97), (1.9, 0.72), (2.6, 0.4), vor=((0, 0.4),))
        ruck = weich((t - 1.34) / 0.14) * (1 - weich((t - 1.6) / 0.2))
        f.stand = (0.2, 0.14)
        f.becken = (-0.03 + 0.04 * schlag, 0.894 - 0.085 * schlag, 0.09 * schlag - 0.05 - 0.05 * ruck)
        f.rumpf = (0.07 * (schlag - 0.4), 0.02 * ruck, -0.066 + (0.598 + 0.16 * halde) * schlag - 0.06 * ruck, -0.18 + 0.19 * schlag, 0)
        f.kopf = (-0.08, 0.3 + 0.24 * schlag)
        r = ry(-0.266 * (1 - schlag)) @ rx(-0.52 + (2.05 + 0.3 * halde) * schlag)
        axt = np.array([-0.124 + 0.109 * schlag, 1.635 * (1 - schlag) + (0.79 - 0.02 * halde) / m * schlag, 0.277 * (1 - schlag) + (0.36 + 0.06 * halde) / m * schlag - 0.04 * ruck])
        hand(-1, *axt, r)
        hand(1, *(axt + (r @ Y) * (0.192 - (0.027 + 0.03 * halde) * schlag)), r)
    elif name == "eishacken":
        # Bent far down, for the ice lies as low as the soles; then the shaft is pressed down and the point lifts a floe.
        schlag = hieb(t, (0.8, 0.0), (1.12, 1), (1.4, 1), (1.6, 0.96), (1.95, 0.72), (2.6, 0.42), vor=((0, 0.42),))
        ruck = weich((t - 1.36) / 0.18) * (1 - weich((t - 1.66) / 0.22))
        f.stand = (0.24, 0.17)
        f.becken = (-0.03 + 0.04 * schlag, 0.894 - 0.17 * schlag, 0.05 * schlag - 0.05 - 0.05 * ruck)
        f.rumpf = (0.07 * (schlag - 0.4), 0.02 * ruck, -0.066 + 0.93 * schlag - 0.07 * ruck, -0.18 + 0.19 * schlag, 0)
        f.kopf = (-0.08, 0.3 + 0.3 * schlag)
        r = ry(-0.266 * (1 - schlag)) @ rx(-0.52 + 2.62 * schlag - 0.13 * ruck)
        axt = np.array([-0.124 + 0.109 * schlag, 1.6 * (1 - schlag) + 0.6 / m * schlag, 0.277 * (1 - schlag) + 0.35 / m * schlag - 0.04 * ruck])
        hand(-1, *axt, r)
        hand(1, *(axt + (r @ Y) * (0.192 - 0.03 * schlag)), r)
    elif name == "haspeln":
        # The right hand draws a grip down on its side, the left one pushes one up on its own, always one of them holds the wheel.
        zug = 0.5 - 0.5 * cos(a)
        f.stand = (0.24, 0.13)
        f.becken = (0.05 * cos(a), 0.86 - 0.05 * zug, 0.05 + 0.02 * sin(a))
        f.rumpf = (-0.1 * cos(a), 0.02 * sin(a), 0.28 + 0.16 * sin(a) ** 2, 0.2 * cos(a), 0)
        f.kopf = (-0.05 * cos(a), 0.12 + 0.12 * zug)
        d = ARBEIT[name][0]
        halb = d / 2
        for s, v in ((-1, t), (1, (t - halb) % d)):
            # Down with the wheel at its even pace, then free of it and up in a bow to the next grip.
            zieht = v < halb
            u = v / halb if zieht else 1 - weich((v - halb) / halb)
            w = (1 - 2 * u) * pi / 4 * -s
            los = 0 if zieht else sin(pi * (v - halb) / halb) ** 2
            hand(s, s * (HASPEL[1] * cos(w) + 0.03 * los) / m, (HASPEL[0] + HASPEL[1] * sin(w)) / m, (HASPEL[2] - 0.13 * los) / m, rx(1.5) @ ry(1.2 * s))
    elif name == "kurbeln":
        # Both fists on the bar. It comes up close to the chest and goes down away from it when the bucket rises.
        w = -tau * 1.5 * (weich((t - 0.25) / 2.2) - weich((t - 2.75) / 2.8))
        hebt = weich((t - 2.6) / 0.4) * (1 - weich((t - 5.2) / 0.5))
        hoch, vor = -cos(w), -sin(w)
        f.stand = (0.15, 0.16)
        f.becken = (0.012 * vor, 0.87 + 0.012 * hoch - 0.014 * vor - 0.012 * hebt, 0.02 + 0.045 * vor + (1 - m) * (0.4 + 0.3 * vor))
        f.rumpf = (0.03 * vor, 0.01 * hoch, 0.24 + 0.19 * vor - 0.05 * hoch + (1 - m) * (0.7 + 0.9 * vor + 0.1 * hoch) + 0.05 * hebt, 0.02 * hoch, 0)
        # The eye goes with the bucket.
        f.kopf = (-0.34 - 0.06 * vor, 0.24 - 0.1 * vor)
        for s in (-1, 1):
            hand(s, 0.1 * s / m, (KURBEL[0] + KURBEL[1] * hoch) / m, (KURBEL[2] + KURBEL[1] * vor) / m, E)
    elif name == "laeuten":
        # The rope draws him up onto his toes, then he goes down with it from the knees and lets his weight do the work.
        hoch = 0.5 + 0.5 * cos(a)
        kraft = max(0.0, sin(a))
        f.stand = (0.21, 0.13)
        f.becken = (0.012 * sin(a), 0.79 + 0.12 * hoch, -0.04 + 0.1 * hoch - 0.04 * kraft)
        f.rumpf = (0.03, 0.02 * sin(a), 0.2 - 0.12 * hoch + 0.05 * kraft, 0.05 * sin(a), 0)
        # The eyes go up the rope with the bell.
        f.kopf = (0.03 * sin(a), 0.16 - 0.5 * hoch)
        for s in (-1, 1):
            hand(s, 0, (GLOCKENSEIL[0] + GLOCKENSEIL[1] * cos(a) - s * GLOCKENSEIL[3] / 2) / m, GLOCKENSEIL[2] / m, ry(-0.35 * s))
    elif name == "dreschen":
        # The staff comes down from over the right shoulder, the swipple turns over it once and falls flat on the straw.
        # The hips start down before the wrists. The hinge leads the loose
        # wood until it whips over and comes to rest across the straw.
        rumpf = kurve(t, (0, 0.48), (0.63, 0), (1.19, 1), (1.31, 0.97), (1.8, 0.48))
        schlag = hieb(t, (0.68, 0.), (1.2, 1.), (1.28, 0.988), (1.8, 0.47), vor=((0, 0.47),))
        f.stand = (0.19, 0.15)
        f.becken = (-0.051 + 0.09 * rumpf, 0.895 - 0.10 * rumpf, -0.062 + 0.135 * rumpf)
        f.rumpf = (0.15 * (rumpf - 0.63), -0.04 * (1 - rumpf), -0.065 + 0.81 * rumpf, -0.45 + 0.38 * rumpf, 0)
        f.kopf = (-0.06 + 0.085 * rumpf, 0.17 + 0.39 * rumpf)
        r = ry(0.22) @ rx(-0.19 + 2.385 * schlag)
        ort = np.array([-0.235 + 0.044 * schlag + 0.36 * (1 - m), 1.28 - 0.445 * schlag, 0.205 + 0.135 * schlag + 0.096 * sin(pi * schlag)])
        hand(-1, *(ort / m), r)
        hand(1, *((ort + FLEGEL[0] * r[:, 1]) / m), r)
        f.kloeppel = kurve(t, (0, 2.58), (0.69, 3.48), (0.96, 4.65), (1.2, tau + pi / 2),
                           (1.27, tau + 1.62), (1.8, tau + 2.58))
    elif name == "gabeln":
        ort, r, ein, hoch, wurf = gabel(t)
        f.stand = (0.19, 0.17)
        f.becken = (-0.02 + 0.05 * wurf, 0.87 - 0.1 * ein, 0.02 + 0.07 * ein - 0.03 * hoch)
        f.rumpf = (0.05 * wurf, 0, 0.5 + 0.3 * ein - 0.3 * hoch, -0.3 + 0.1 * ein + 0.34 * wurf, 0)
        f.kopf = (0.2 + 0.1 * wurf, 0.4 - 0.12 * hoch)
        hand(-1, *(ort / m), r)
        hand(1, *((ort + GABEL[0] * r[:, 1]) / m), r)
    elif name == "schippen":
        ort, r, schub, hoch, wurf = schippe(t, m)
        f.stand = (0.17, 0.2)
        f.becken = (-0.02 + 0.06 * wurf, 0.8 + 0.07 * hoch, -0.02 + 0.13 * schub - 0.05 * hoch)
        f.rumpf = (0.06 * wurf, 0, 0.9 + 0.1 * schub - 0.46 * hoch, -0.34 + 0.02 * schub + 0.46 * wurf, 0)
        f.kopf = (0.12 + 0.24 * wurf, 0.3 - 0.06 * hoch)
        hand(-1, *(ort / m), r)
        hand(1, *((ort + SCHIPPE[0] * r[:, 1]) / m), r)
    elif name == "binden":
        # Up on its foot, round it with the band, two pulls, and a pat for the finished sheaf.
        auf = weich((t - 0.35) / 0.75)
        um = weich((t - 1.1) / 0.9)
        zieht = sin(pi * weich((t - 2.0) / 0.55)) ** 2 + sin(pi * weich((t - 2.6) / 0.55)) ** 2
        los = weich((t - 3.3) / 0.6)
        f.stand = (0.19, 0.12)
        f.becken = (0, 0.52 + 0.3 * los, -0.12 + 0.05 * los)
        f.rumpf = (0, 0.02 * sin(a), 0.86 - 0.14 * auf - 0.14 * zieht - 0.4 * los, 0.05 * sin(2 * a), 0)
        f.kopf = (0.05 * sin(a), 0.5 - 0.3 * los)
        for s in (-1, 1):
            am = np.array([s * 0.17, 0.12 + 0.14 * auf, BINDET - 0.07])
            herum = np.array([s * (0.13 - 0.09 * um), 0.25, BINDET - 0.02 + 0.16 * sin(pi * um) - 0.13 * um])
            fest = herum + zieht * np.array([s * 0.13, 0.02, -0.06])
            ruhe = np.array([s * 0.24, 0.62, 0.24])
            ziel = am * (1 - weich((t - 0.95) / 0.3)) + fest * weich((t - 0.95) / 0.3)
            hand(s, *((ziel * (1 - los) + ruhe * los) / m))
        f.garbe = np.array([0.0, 0.02 + 0.1 * (1 - auf), BINDET + 0.16 * (1 - auf)]), rx(-1.35 * (1 - auf)) @ rz(0.03 * zieht), 0.002 + weich(t / 0.25)
    elif name == "schirren":
        # Both hands at the neck of the ox: one holds, the other pulls the strap tight.
        zieht = 0.5 - 0.5 * cos(2 * a)
        f.stand = (0.17, 0.15)
        f.becken = (0.02 * sin(a), 0.89 - 0.012 * zieht, 0.03 - 0.03 * zieht)
        f.rumpf = (0.02 * sin(a), 0.03 * sin(a), 0.2 - 0.09 * zieht, 0.08 * sin(a), 0)
        f.kopf = (0.06 * sin(a), 0.2 + 0.05 * sin(a))
        hand(1, 0.17 / m, (1.27 + 0.015 * sin(a)) / m, 0.46 / m, rx(-0.6) @ rz(0.3))
        hand(-1, (-0.1 - 0.1 * zieht) / m, (1.24 + 0.07 * zieht) / m, (0.47 - 0.13 * zieht) / m, rx(-0.6) @ rz(-0.4 * zieht))
    elif name == "schmieren":
        # Round and round with the brush, then both hands on the rim: does it wobble?
        fasst = kurve(t, (0, 0), (3.9, 0), (4.5, 1), (5.8, 1), (6.4, 0))
        r = 1 - fasst
        f.stand = (0.2, 0.13)
        f.becken = (0.012 * sin(a), 0.5 + 0.008 * sin(2 * a), -0.12)
        f.rumpf = (0.01 * sin(a), 0.02 * sin(a), 0.5 + 0.04 * fasst * sin(10 * a), 0, 0)
        f.kopf = (0.1 * sin(a), 0.42)
        ruck = 0.022 * fasst * sin(10 * a)
        hand(-1, (-0.04 * r - 0.22 * fasst + 0.045 * r * cos(5 * a)) / m, (0.56 * r + 0.72 * fasst + 0.045 * r * sin(5 * a)) / m, (0.36 + 0.03 * fasst + ruck) / m, rx(1.2 - 0.9 * fasst))
        hand(1, 0.23 / m, 0.72 / m, (0.39 + ruck) / m, rx(0.3))
    elif name == "weben":
        # The shuttle goes through from hand to hand and back; after each throw the weft is beaten up.
        hin = kurve(t, (0, 0), (0.35, 0), (1.0, 1), (2.55, 1), (3.2, 0), (4.4, 0))
        schlag = max(kurve(t, (0, 0), (v + 0.25, 0), (v + 0.5, 1), (v + 0.62, 0.55), (v + 0.8, 1), (v + 1.05, 0), (4.4, 0)) for v in (1.0, 3.2))
        greift = kurve(t, (0, 0), (0.35, 1), (1.0, 1), (1.3, 0), (2.2, 0), (2.55, 1), (3.2, 1), (3.5, 0), (4.4, 0))
        f.stand = (0.16, 0.06)
        f.becken = (0.05 * (hin - 0.5), 0.9 - 0.012 * schlag, 0.02 + 0.02 * schlag)
        f.rumpf = (0.07 * (hin - 0.5), 0.02 * sin(a), 0.12 + 0.05 * schlag, 0.34 * (hin - 0.5), 0.05 * (hin - 0.5))
        f.kopf = (0.3 * (hin - 0.5), 0.2 + 0.06 * sin(a))
        hoch = 1.2 + 0.09 * schlag
        x = -0.27 + 0.2 * hin * greift
        hand(-1, x / m, (hoch - 0.05 * (1 - greift)) / m, (0.44 + 0.03 * greift) / m, ry(0.2) @ rz(pi / 2))
        hand(1, (0.27 - 0.2 * (1 - hin) * greift) / m, (hoch - 0.05 * (1 - greift)) / m, (0.44 + 0.03 * greift) / m)
        f.schiff = np.array([-0.2 + 0.4 * hin, hoch, 0.5])
    elif name in ("naehen", "schustern"):
        f.stand = 0.139, 0.048
        f.becken = (0.01 * sin(a), 0.556 + 0.003 * sin(a), -0.063)
        if name == "naehen":
            # In, through, and out to the side at arm's length.
            zieht = kurve(u, (0, 0.05), (0.2, 0), (0.32, 0.1), (0.62, 1), (0.74, 0.96), (1, 0.05))
            f.rumpf = (0, 0.01 * sin(a), 0.3 - 0.05 * zieht, -0.12 * zieht, 0)
            f.kopf = (0.06 - 0.16 * zieht, 0.74 - 0.12 * zieht)
            hand(1, 0.11 / m, (0.8 + 0.006 * sin(2 * a)) / m, 0.33 / m, rx(0.2))
            # The point goes down into the seam, and comes out of it first.
            hand(-1, (-0.034 - 0.27 * zieht) / m, (0.8 + 0.24 * zieht) / m, (0.33 + 0.04 * zieht) / m, rz(0.5 + 0.7 * zieht) @ rx(2.35 - 0.9 * zieht))
        else:
            # The shoe upside down on the last between the knees, three pegs and a look at the sole.
            hub = schlagfolge(t, ARBEIT[name][4], (1.0, 0.8, 0.8), 0.14, 0.5, 2.4)
            f.rumpf = (0, 0, 0.4 + 0.03 * (1 - hub), -0.05 * hub, 0)
            f.kopf = (0.02, 0.8)
            hand(1, 0.1 / m, 0.7 / m, 0.43 / m, rx(0.3))
            r = ry(0.35) @ rx(pi / 2 - 0.95 * hub)
            kopf = np.array([-0.005, 0.78 + 0.13 * hub, 0.45 - 0.02 * hub])
            hand(-1, *((kopf - r @ np.array([0, 0.2, 0.05])) / m), r)
    elif name == "salzen":
        # A pinch from the bowl, a throw over the fish, the left hand turns it.
        holt = kurve(u, (0, 1), (0.1, 1), (0.36, 0), (0.7, 0), (0.92, 1), (1, 1))
        streut = weich((u - 0.34) / 0.05) * (1 - weich((u - 0.66) / 0.06))
        dreht = weich((u - 0.72) / 0.12) * (1 - weich((u - 0.9) / 0.09))
        f.stand = (0.15, 0.05)
        f.becken = (-0.02 * holt + 0.01 * sin(a), 0.89, 0.03)
        f.rumpf = (0.02 * sin(a), 0.02 * sin(a), 0.3 + 0.05 * holt, -0.1 * holt + 0.05 * dreht, 0)
        f.kopf = (-0.14 * holt, 0.62 + 0.04 * sin(2 * a))
        reibt = 0.012 * sin(14 * a) * streut
        hand(-1, -0.27 * holt - 0.03 * (1 - holt) + reibt, (0.885 * holt + 1.03 * (1 - holt)) / m, (0.5 * holt + 0.535 * (1 - holt) + reibt) / m)
        hand(1, 0.17 + 0.02 * dreht, (0.868 + 0.02 * dreht) / m, 0.5 / m)
        f.dreht = dreht
    elif name == "pflastern":
        # Lay a flagstone with the left hand, knock it flush, reach for the next one.
        f.stand = (0.172, 0.0)
        f.becken = (0.012 * sin(a), 0.405, -0.07)
        treffer = ARBEIT[name][4]
        hub = schlagfolge(t, treffer, (1.0, 1.0, 1.0, 1.25), 0.19, 0.35, 3.6)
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
        r = ry(0.7 - 2.5 * (1 - m)) @ rx(1.66 - 0.75 * hub)
        kopf = r @ np.array([0, 0.31, 0.093])
        ort = np.array([-0.075, 0.062 - 0.034 * tief, 0.585]) + hub * np.array([-0.05, 0.25, 0.0]) - kopf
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
    if name == "weben":
        # Out of one hand into the other, behind the threads.
        b.p[38], b.r[38] = f.schiff, rz(pi / 2)
    if name == "schmieren":
        b.p[38], b.r[38] = np.array([0.42, 0.0, 0.2]), ry(0.0)
    if name in ("naehen", "schustern"):
        b.p[38], b.r[38] = np.array([0.03, 0.735, 0.34 if name == "naehen" else 0.43]), ry(0.2)
    if name == "naehen":
        from scipy.spatial.transform import Rotation

        # From the edge of the patch to the eye of the needle, always taut.
        naht = b.p[38] + b.r[38] @ np.array([-0.044, 0.019, 0.008])
        faden = punkt(17) - 0.018 * b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix() @ Y - naht
        achse = einheit(faden)
        quer = einheit(np.cross(achse, Z))
        b.p[34], b.r[34] = naht, np.column_stack((quer, achse, np.cross(quer, achse)))
        b.groesse[34] = np.array([1, norm(faden), 1])
    if name in ("dreschen", "gabeln"):
        from scipy.spatial.transform import Rotation

        r = b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
        spitze = punkt(17) + r @ (Y * (FLEGEL[1] if name == "dreschen" else 1.33))
        b.p[38] = spitze
        if name == "dreschen":
            b.r[38] = ry(0.05) @ rx(f.kloeppel)
        else:
            # It hangs on the tines, then flies in a low arc and falls apart on the ground.
            los = GABEL[1]
            flug = max(0.0, t - los)
            b.r[38] = E
            b.groesse[38] = 0.002 + weich((t - 0.78) / 0.12) * (1 - weich((flug - 0.38) / 0.12))
            if flug > 0:
                ort, r0 = gabel(los)[:2]
                weit = min(flug, 0.5)
                liegt = ort + r0 @ (1.33 * Y) + weit * np.array([0.9, 0.3 - 4.905 * weit, 0.45])
                # Out of sight it goes back to the tines.
                her = weich((flug - 0.6) / 0.7)
                b.p[38] = liegt * (1 - her) + spitze * her
                b.r[38] = rx(1.1 * weit * (1 - her))
    if name == "schippen":
        from scipy.spatial.transform import Rotation

        r = b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
        # Gathered on the blade, off it in one lump, and part of the bank beside the way.
        los = SCHIPPE[1]
        flug = max(0.0, t - los)
        b.p[38], b.r[38] = punkt(17) + r @ np.array([0, 1.08, 0.05]), r
        b.groesse[38] = 0.002 + (0.25 + 0.75 * weich((t - 0.3) / 0.6)) * weich((t - 0.22) / 0.12) * (1 - weich((flug - 0.42) / 0.14))
        if flug > 0:
            ort, r0 = schippe(los, b.m)[:2]
            weit = min(flug, 0.46)
            liegt = ort + r0 @ np.array([0, 1.08, 0.05]) + weit * np.array([2.0, 1.1 - 4.905 * weit, 0.55])
            her = weich((flug - 0.6) / 0.6)
            b.p[38] = liegt * (1 - her) + b.p[38] * her
            b.r[38] = rz(-2.5 * weit * (1 - her)) @ r0 if her < 1 else r
    if name == "binden":
        b.p[38], b.r[38], b.groesse[38] = f.garbe
    if name == "hacken":
        b.scheit = f.scheit
    if name == "salzen":
        b.dreht = f.dreht
    if name == "formen":
        b.laib = f.laib
    if name == "ausschlagen":
        b.p[38], b.r[38] = f.garbe
    if name == "abfuellen":
        # From the lip of the ladle straight down, as long as it is tilted.
        ort, kipp = f.becher
        b.p[38] = ort + rz(0.9 * kipp) @ rx(-0.45) @ np.array([-0.07, 0.035, 0.0])
        b.groesse[38] = 0.002 + 0.998 * weich((kipp - 0.55) / 0.3)
    if name == "pflastern":
        b.p[38], b.r[38], b.groesse[38] = f.stein, f.stein_dreh, f.stein_mass
