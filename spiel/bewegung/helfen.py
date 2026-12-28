"""Buckets, lanterns, the stretcher and an embrace between equals."""

from math import asin, atan2, cos, pi, sin, sqrt, tau

import numpy as np

from anliegen import fenster
from gelenke import E, griff, kurve, rahmen, rx, ry, rz, weich

Y = np.array([0.0, 1.0, 0.0])
HELFEN = {
    "umarmen_paar": (3, 0),
    "gehen_eimer": (1.12, 1.16),
    "gehen_eimer2": (1.16, 1.08),
    "eimer_ab": (1.1, 0),
    "eimer_auf": (1.1, 0),
    "giessen": (3.6, 0, "", "", [1.06]),
    "lachen_eimer": (1.84, 0),
    "wachgang_tag": (1.24, 0.92, "spiess", "rechts"),
    "wache_stehen_tag": (5.28, 0, "spiess", "rechts"),
    "gehen_laterne": (1.14, 1.12),
    "gehen_stab": (1.14, 1.12, "pilgerstab", "rechts"),
    # Up and down the field, a throw with every other step.
    "gehen_saat": (1.62, 0.78, "saattuch", "links", [0.79]),
    "leuchten": (5.46, 0),
    "bahre_heben": (1.4, 0),
    "umbetten_l": (3.6, 0),
    "umbetten_r": (3.6, 0),
}
HELFEN_EINMAL = {"umarmen_paar", "eimer_ab", "eimer_auf", "giessen", "lachen_eimer", "bahre_heben", "umbetten_l", "umbetten_r"}
# One arm or both swing as in walking and hang as in standing.
FREI = {"gehen_eimer", "gehen_laterne", "gehen_stab", "gehen_saat", "wachgang_tag", "ramme_tragen", "ramme_tragen_2"}
HAENGT = {"wache_stehen_tag"}
EIMER = {"gehen_eimer", "gehen_eimer2", "eimer_ab", "eimer_auf", "giessen", "lachen_eimer", "schoepfen", "kurbeln"}
# They stand beside the feet meanwhile.
EIMER_STEHT = {"schoepfen", "kurbeln"}
LATERNE = {"gehen_laterne", "leuchten"}
ARMABSTAND = 0.53
# Side, way and height of the body between the bearers, as in regeln/src/trage.rs.
SEITE = 0.78
STEHT = np.array([0.36, 0.451, 0.05])


def seitwaerts(t):
    return SEITE * weich((t - 1.2) / 1.2)


def helfen(f, name, t, u, m, hand):
    a = tau * u
    x, y, z = 0.018 * sin(a), 0.903 + 0.006 * sin(2 * a), 0
    huefte, roll, beuge, dreh, neige = 0, 0.021 * sin(a), 0.06, -0.06 * sin(a), 0
    blick, nick = 0.1 * cos(a), 0.09
    if name == "umarmen_paar":
        rein = fenster(t, 0, 0.72, 2.42, 3)
        fest = fenster(t, 0.42, 1.02, 2.2, 2.76)
        weit = fenster(t, 0.0, 0.42, 0.74, 1.06) + fenster(t, 2.24, 2.6, 2.68, 2.98)
        wiege = sin(a * 2 - 0.5) * fest
        f.stand = 0.128, 0.03
        f.fuss[-1] = np.array([0, 0.05 * sin(pi * weich(t / 0.5)), 0.075 * rein])
        x = 0.052 * rein + 0.013 * wiege
        y -= 0.012 * rein
        z = 0.062 * rein
        beuge = 0.05 + 0.1 * rein
        neige = -0.085 * rein - 0.02 * wiege
        blick = 0.42 * rein
        nick = 0.08 + 0.24 * fest
        for s in (-1, 1):
            offen = np.array([s * (0.25 + 0.2 * weit), 0.86 + 0.3 * weit, 0.07 + 0.2 * weit])
            # The right arm over the shoulder, the left one around the waist.
            lang = 0.548 if m > 0.95 else 0.49
            ziel = np.array([-0.15, 1.29, lang] if s < 0 else [0.15, 1.1, lang - 0.013]) / m
            if m < 0.95:
                # Her arms end at his flanks.
                ziel = np.array([-0.225, 1.2, 0.405] if s < 0 else [0.215, 1.08, 0.4]) / m
            hand(s, *(offen * (1 - fest) + ziel * fest))
        f.hin, f.fest = rein, fest
    elif name == "giessen":
        hol = fenster(t, 0.08, 0.6, 0.62, 1.05)
        wurf = kurve(t, (0, 0), (0.64, 0), (1.12, 1), (1.72, 0.94), (2.3, 0), (9, 0))
        lach = fenster(t, 1.9, 2.3, 3.2, 3.6)
        stoss = lach * (0.5 + 0.5 * sin(5 * a))
        f.stand = 0.151, 0.05
        f.fuss[1] = np.array([0, 0.08 * sin(pi * weich((t - 0.5) / 0.42)), 0.19 * weich((t - 0.5) / 0.42) * (1 - weich((t - 2.2) / 0.5))])
        f.fuss[1][1] += 0.05 * sin(pi * weich((t - 2.2) / 0.5))
        x, y, z = -0.02 * hol, 0.9 - 0.045 * hol - 0.03 * wurf - 0.03 * stoss, -0.05 * hol + 0.1 * wurf
        beuge = 0.07 + 0.16 * hol + 0.24 * wurf - 0.16 * lach + 0.2 * stoss
        dreh = -0.42 * hol + 0.28 * wurf
        blick, nick = 0.16 * hol - 0.1 * wurf, 0.18 + 0.34 * wurf - 0.28 * lach + 0.24 * stoss
        neige = 0.05 * lach
        # The bucket flies past the hip, outside the arm that holds it, its mouth a little inwards.
        steil = -0.35 * hol + 1.5 * wurf
        r = ry(pi / 2 * (1 - max(hol, wurf)) + 0.36 * wurf) @ rx(steil)
        p = np.array([-0.29, 0.9, 0.02]) * (1 - max(hol, wurf))
        p = p + np.array([-0.25, 0.93, 0.05]) * max(0, hol - wurf * hol) + np.array([-0.24, 0.93, 0.58]) * wurf
        anteil = 1 - max(hol, wurf) + max(0, hol - wurf * hol) + wurf
        p = p / anteil
        f.eimer = r
        hand(-1, *p)
        an = fenster(t, 0.28, 0.62, 1.5, 1.86)
        unten = p + r @ np.array([0.1 + 0.08 * wurf, -0.34 + 0.14 * wurf, -0.17 * (1 - wurf)]) / m
        ruhe = np.array([0.245 - 0.1 * lach, 0.83 + 0.2 * lach, 0.05 + 0.18 * lach])
        hand(1, *(ruhe * (1 - an) + unten * an))
    elif name == "lachen_eimer":
        # As in "lachen", but one hand has the bucket and only the other holds the belly.
        lach = sin(pi * u) ** 2
        stoss = lach * (0.51 + 0.49 * sin(4 * a + 0.48 * sin(a)))
        beuge = 0.07 - 0.19 * lach + 0.24 * stoss
        nick = 0.1 - 0.43 * lach + 0.35 * stoss
        y -= 0.05 * stoss
        neige = 0.1 * lach
        pendel = 0.02 * lach * sin(4 * a)
        hand(-1, -0.3 - 0.01 * lach, 0.835 - 0.035 * stoss, 0.03 + pendel, E)
        f.eimer = ry(pi / 2) @ rz(4 * pendel)
        hand(1, 0.245 - 0.175 * lach, 0.84 + 0.25 * lach + 0.06 * stoss, 0.05 + 0.18 * lach)
    elif name in ("eimer_ab", "eimer_auf"):
        q = u if name == "eimer_ab" else 1 - u
        tief = weich(q / 0.62)
        los = weich((q - 0.7) / 0.3)
        f.stand = 0.115, 0.04
        y = 0.878 - 0.26 * tief + 0.1 * los
        z = -0.17 * tief + 0.06 * los
        beuge = 0.1 + 0.58 * tief - 0.27 * los
        nick = 0.16 + 0.5 * tief - 0.2 * los
        x = 0
        dreh = blick = roll = 0
        for s in (-1, 1):
            oben = np.array([s * 0.3, 0.835, 0.03])
            unten = STEHT * [s, 1, 1] / m
            f_ = oben * (1 - tief) + unten * tief
            hand(s, *(f_ + np.array([-s * 0.03, 0.14, 0.02]) * los), E)
        f.los = los
    elif name in ("gehen_eimer", "gehen_eimer2"):
        for s in (-1, 1) if name == "gehen_eimer2" else (-1,):
            hand(s, s * 0.3 + 0.008 * sin(a), 0.835 + 0.008 * cos(2 * a - 0.5), 0.03 + s * 0.024 * cos(a - 0.3), E)
    elif name == "wachgang_tag":
        schritt = sin(a)
        hand(-1, -0.314 + 0.034 * schritt, 1.422 + 0.033 * cos(2 * a), 0.263 - 0.052 * schritt, rx(0.207 + 0.052 * schritt))
    elif name == "wache_stehen_tag":
        # Weight on one leg, then on the other, the free thumb in the belt for a while.
        lehne = np.tanh(2 * sin(a - 0.4))
        gurt = fenster(u, 0.3, 0.42, 0.78, 0.92)
        x, roll, huefte = 0.042 * lehne, 0.045 * lehne, -0.06 * lehne
        blick = 0.62 * sin(a - 0.12) + 0.144 * sin(3 * a)
        dreh = 0.15 * sin(a - 0.38)
        nick = 0.07 + 0.026 * sin(2 * a)
        hand(-1, -0.314, 1.12 / m, 0.263, rx(0))
        hand(1, 0.25 - 0.048 * gurt + x * 0.7, 0.842 + 0.115 * gurt, 0.04 + 0.1 * gurt)
    elif name == "gehen_stab":
        # Set down beside the left heel, it stays there while he walks past, then swings on to the next place.
        weg = HELFEN[name][0] * HELFEN[name][1] * (0.96 * 0.88 if m < 1 else 1) / m
        frei = max(0.0, (u - 0.54) / 0.46)
        fuss = np.array([-0.35, 0.075 * sin(pi * frei) ** 2, 0.42 - weg * (0.54 * (1 - weich(frei)) if frei else u)])
        oben = np.array([-0.31, 0, 0.27 + 0.32 * (fuss[2] - 0.1)])
        d = oben - fuss
        oben[1] = fuss[1] + sqrt((1.12 / m) ** 2 - d[0] ** 2 - d[2] ** 2)
        d = (oben - fuss) * m / 1.12
        hand(-1, *oben, rx(atan2(d[2], d[1])) @ rz(-asin(d[0])))
    elif name == "gehen_saat":
        aus = kurve(u, (0, 0), (0.19, 0.084), (0.323, 0), (0.50, 0.77), (0.614, 1), (0.93, 0), (1, 0))
        hand(1, 0.206, 1.051 + 0.008 * cos(2 * a), 0.282, E)
        hand(-1, 0.014 - 0.467 * aus, 1.067 + 0.124 * aus, 0.31 + 0.247 * sin(pi * aus))
    elif name == "gehen_laterne":
        hand(1, 0.29 + 0.02 * sin(a), 1.3 + 0.02 * cos(2 * a), 0.38 + 0.03 * cos(a), E)
    elif name == "leuchten":
        seite = kurve(u, (0, 0), (0.17, 1), (0.36, 0.92), (0.58, -0.8), (0.77, -0.7), (1, 0))
        tief = fenster(u, 0.1, 0.24, 0.34, 0.5) + 0.7 * fenster(u, 0.52, 0.64, 0.74, 0.92)
        f.stand = 0.15, 0.06
        x, y, z = 0.05 * seite, 0.9 - 0.075 * tief, 0.02
        huefte, dreh = 0.14 * seite, 0.4 * seite
        beuge = 0.1 + 0.3 * tief
        blick, nick = 0.72 * seite, 0.16 + 0.36 * tief
        hand(1, 0.25 + 0.13 * seite, 1.36 - 0.22 * tief, 0.41 - 0.03 * abs(seite), rx(0.05 * sin(3 * a)))
        hand(-1, -0.21, 0.93 - 0.02 * tief, 0.13 + 0.08 * tief)
        schirm = fenster(u, 0.36, 0.46, 0.55, 0.64)
        f.gesicht = {-1: (schirm, (-0.078, 0.03, 0.178))}
    elif name == "bahre_heben":
        q = weich(u)
        f.stand = 0.128, 0.02
        x = 0
        y = 0.29 + 0.57 * weich(u)
        z = -0.27 * (1 - q)
        beuge = 1.12 - 0.99 * q
        nick = 0.86 - 0.67 * q
        roll = dreh = blick = 0
        for s in (-1, 1):
            hand(s, s * 0.35 / m, (0.06 + 0.74 * q) / m, 0, E)
    else:
        links = 1 if name.endswith("_l") else -1
        auf = weich((t - 0.55) / 0.6) * weich((3.25 - t) / 0.8)
        hock = weich(t / 0.5) * weich((4.0 - t) / 0.75)
        d = seitwaerts(t)
        f.stand = 0.15, 0.03
        for s in (-1, 1):
            k = 0 if s == links else 1
            v = 0.0
            hoch = 0.0
            for beginn, ende in [(1.12, 1.46), (1.8, 2.1)] if k == 0 else [(1.46, 1.8), (2.1, 2.46)]:
                w = weich((t - beginn) / (ende - beginn))
                v += SEITE / 2 * w
                hoch += 0.055 * sin(pi * w)
            f.fuss[s] = np.array([links * (v - d) / m, hoch, 0])
        x = 0
        y = 0.9 - 0.43 * hock + 0.2 * auf
        z = -0.24 * hock + 0.05 * auf
        beuge = 0.06 + 0.86 * hock - 0.24 * auf
        nick = 0.1 + 0.68 * hock - 0.2 * auf
        dreh = blick = roll = 0
        for s in (-1, 1):
            ziel = np.array([s * 0.17, 0.13 + 0.34 * auf, 0.36]) / m
            ruhe = np.array([s * 0.24, 0.84, 0.05])
            hand(s, *(ruhe * (1 - hock) + ziel * hock))
    f.becken = x, y, z
    f.rumpf = huefte, roll, beuge, dreh, neige
    f.kopf = blick, nick


def eimer(b, f, name, clip, folge, u):
    """Buckets hang from the fists or stand beside the feet."""
    if name not in EIMER:
        return
    a = tau * u
    for s, i, h in [(-1, 31, 17), (1, 32, 10)]:
        haengt = b.p[h] + b.r[h] @ griff(f, h)[0]
        steht = STEHT * [s, 1, 1]
        if name in EIMER_STEHT:
            b.p[i], b.r[i] = steht, ry(pi / 2)
        elif name in ("eimer_ab", "eimer_auf"):
            q = u if name == "eimer_ab" else 1 - u
            b.p[i] = haengt if q < 0.62 else steht
            b.r[i] = ry(pi / 2)
        elif name in ("giessen", "lachen_eimer"):
            b.p[i], b.r[i] = haengt, folge.eimer
        else:
            b.p[i] = haengt
            b.r[i] = rx(0.075 * sin(a - 0.7 + (0 if s < 0 else pi))) @ ry(pi / 2)


def faust(name, s):
    """The fist around a handle that lies fore and aft."""
    return rahmen(np.array([0.088 * s, -1.0, 0.092]), np.array([0.0, 0.0, 1.0]))


def flach(s, m):
    """The palm on the back of the other, fingers to the spine."""
    if m < 0.95:
        return rahmen(np.array([-0.5 * s, -0.12, 0.86]), Y)
    return rahmen(np.array([0.79, -0.4, 0.3]) if s < 0 else np.array([-0.95, 0.12, 0.2]), Y)
