"""Small encounters. Local targets in body heights, pair spacing in metres."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import kurve, weich

ANLIEGEN = {
    "verbeugen": (2.4, 0),
    "neigen": (2.4, 0),
    "knicks": (2.4, 0),
    "suchen": (4.38, 0),
    "weinen": (3.17, 0),
    "schlafwandeln": (1.51, 0.6),
    "schlafhalt": (3.83, 0),
    "umarmen": (3, 0),
    "nickerchen": (5.62, 0),
    "kauern": (3.9, 0),
    "aufschrecken": (1.2, 0),
    "staunen": (2.5, 0),
    "bestaunen": (2.5, 0),
    "singen": (5.2, 0),
    "ohren_zu": (3.1, 0),
    "schlittern": (1.9, 0),
    "aufheben": (1.2, 0),
}
ABSTAND = 0.53


def fenster(u, a, b, c, d):
    return weich((u - a) / (b - a)) * weich((d - u) / (d - c))


def anliegen(f, name, t, u, m, hand):
    a = tau * u
    x, y, z = 0.018 * sin(a), 0.903 + 0.006 * sin(2 * a), 0
    huefte, roll, beuge, dreh, neige = 0, 0.021 * sin(a), 0.06, -0.07 * sin(a), 0
    blick, nick = 0.1 * cos(a), 0.09
    f.krempe = 0.0
    if name == "schlittern":
        # One foot ahead, knees soft, arms out like a tightrope walker. Every time it goes wrong, and every time it is caught.
        kippt = 0.7 * sin(a) + 0.3 * sin(3 * a + 0.8)
        f.stand = 0.105, 0.2
        x, y, z = 0.03 * kippt, 0.815 + 0.02 * cos(2 * a), -0.035
        huefte, roll, neige = 0.24, -0.05 * kippt, 0.2 * kippt
        beuge, dreh = 0.24 + 0.06 * cos(2 * a + 0.5), 0.3 - 0.1 * kippt
        blick, nick = -0.06, 0.1 - 0.05 * cos(2 * a)
        for s in (-1, 1):
            hand(s, s * (0.52 + 0.02 * cos(2 * a)), 1.2 + 0.17 * s * kippt + 0.03 * sin(4 * a), 0.1 - 0.13 * s + 0.04 * sin(2 * a + s))
    elif name == "aufheben":
        # Down in the knees for something small, and up again with it. The other hand keeps the balance.
        tief = kurve(u, (0, 0), (0.12, 0.08), (0.42, 1), (0.56, 0.97), (0.88, 0.02), (1, 0))
        f.stand = 0.134, 0.095
        x *= 1 - tief
        y -= 0.4 * tief
        z = -0.1 * tief
        beuge, dreh = 0.06 + 0.95 * tief, 0.32 * tief
        blick, nick = -0.1 * tief, 0.09 + 0.86 * tief
        hand(-1, -0.24 + 0.13 * tief, 0.84 - 0.73 * tief, 0.06 + 0.3 * tief)
        hand(1, 0.24 + 0.05 * tief, 0.84 - 0.3 * tief, 0.05 + 0.13 * tief)
    elif name == "verbeugen":
        griff = fenster(u, 0, 0.219, 0.764, 1)
        f.krempe = fenster(u, 0.214, 0.31, 0.663, 0.766)
        tief = kurve(u, (0, 0), (0.21, 0.045), (0.465, 1), (0.572, 0.951), (0.864, 0))
        y -= 0.084 * tief
        z = -0.08 * tief
        beuge = 0.055 + 0.76 * tief
        nick = 0.067 + 0.92 * tief + 0.135 * f.krempe
        blick = 0.055 - 0.25 * tief
        dreh = 0.12 * griff
        # The wrist stays outside the brim: fingers above its edge, the thumb below.
        f.gesicht = {-1: (griff, (-0.232, 0.02 + 0.03 * f.krempe, 0.21))}
        hand(1, 0.24 - 0.182 * tief, 0.84 + 0.034 * tief, 0.096 + 0.244 * tief)
    elif name == "neigen":
        # A cap or a hood stays on: two fingers to its edge, and a nod.
        griff = fenster(u, 0.04, 0.27, 0.6, 0.9)
        tief = kurve(u, (0, 0), (0.22, 0.05), (0.42, 1), (0.52, 0.94), (0.82, 0), (1, 0))
        y -= 0.02 * tief
        z = -0.03 * tief
        beuge = 0.055 + 0.23 * tief
        nick = 0.08 + 0.36 * tief
        blick = 0.05
        dreh = 0.1 * griff
        f.gesicht = {-1: (griff, (-0.165, 0.05, 0.2))}
        hand(1, 0.245 - 0.05 * tief, 0.842 - 0.01 * tief, 0.05 + 0.05 * tief)
    elif name == "knicks":
        # The skirt between the fingers, one foot behind the other, down and up again.
        griff = fenster(u, 0, 0.2, 0.78, 1)
        tief = kurve(u, (0, 0), (0.2, 0.03), (0.45, 1), (0.55, 0.96), (0.83, 0), (1, 0))
        f.stand = 0.105, 0.13
        x *= 0.4
        y -= 0.105 * tief
        z = 0.012 * tief
        beuge = 0.05 + 0.15 * tief
        nick = 0.07 + 0.33 * tief
        blick = 0.12 * griff
        dreh = 0
        for s in (-1, 1):
            hand(s, s * (0.25 + 0.075 * griff), 0.84 - 0.02 * griff - 0.06 * tief, 0.05 + 0.03 * griff)
    elif name == "suchen":
        fern = fenster(u, 0, 0.118, 0.537, 0.668)
        ruf = fenster(u, 0.552, 0.694, 0.871, 1)
        seite = kurve(u, (0, 0), (0.214, -1), (0.276, -0.94), (0.485, 1), (0.68, 0.27), (0.84, 0.126), (1, 0))
        x = 0.062 * seite
        beuge = 0.12 + 0.103 * fern - 0.087 * ruf
        dreh = 0.519 * seite
        huefte = 0.205 * seite
        blick = 0.97 * seite
        nick = 0.059 - 0.18 * ruf + 0.034 * sin(4 * a)
        f.gesicht = {
            -1: (fern + ruf, (-0.078, 0.028 * fern - 0.078 * ruf, 0.178)),
            1: (ruf, (0.089, -0.078, 0.18)),
        }
        hand(1, 0.225 + 0.066 * fern, 0.864 + 0.175 * fern, 0.049 + 0.068 * fern)
    elif name in ("schlafwandeln", "schlafhalt"):
        if name == "schlafhalt":
            x = 0.043 * sin(a)
            neige = 0.068 * sin(a - 0.51)
            beuge = 0.144 + 0.036 * sin(a)
            nick = 0.419 + 0.108 * cos(a)
            blick = -0.059 * cos(a - 0.39)
        for s in (-1, 1):
            hand(
                s,
                0.249 * s + 0.074 * sin(a - 0.66),
                1.146 + s * 0.068 + 0.041 * sin(2 * a + 0.41 * s),
                0.424 + 0.061 * s * cos(a - 0.77),
            )
    elif name == "weinen":
        atem = sin(2 * a)
        stoss = fenster(u, 0.018, 0.12, 0.324, 0.423) * (0.5 + 0.5 * cos(8 * a))
        wischen = fenster(u, 0.404, 0.548, 0.836, 0.961)
        f.stand = 0.126, 0.037
        x, y, z = 0.026 * sin(a), 0.189 + 0.019 * stoss, -0.105
        beuge = 0.384 + 0.114 * stoss - 0.155 * wischen + 0.043 * atem
        blick = -0.092 + 0.147 * sin(a)
        nick = 0.821 - 0.34 * wischen + 0.093 * atem + 0.122 * stoss
        for s in (-1, 1):
            f.fuss[s][2] = 0.378
            hand(s, 0.174 * s, 0.496 + 0.026 * stoss, 0.227)
        f.gesicht = {-1: (wischen, (-0.074 - 0.049 * sin(3 * a), 0.029 + 0.014 * cos(3 * a), 0.159))}
    elif name == "umarmen":
        rein = fenster(t, 0, 0.853, 2.4, 3)
        fest = fenster(t, 0.644, 1.116, 2.19, 2.69)
        weichheit = sin(a * 2 - 0.48) * fest
        weit = fenster(t, 0.015, 0.51, 0.904, 1.18) + fenster(t, 2.13, 2.57, 2.66, 2.98)
        kind = m < 0.8
        if kind:
            # Alternate the planted foot over the last two little steps.
            f.stand = 0.127, 0.008
            v = weich(t / 0.365)
            w = weich((t - 0.302) / 0.387)
            for s, k in ((-1, v), (1, w)):
                f.fuss[s] = np.array([0, 0.148 * sin(pi * k), -0.608 * (1 - k)])
            z = -0.608 + 0.287 * v + 0.321 * w + 0.211 * rein
            y = 0.885 + 0.024 * sin(pi * v) + 0.015 * sin(pi * w) - 0.046 * fest
            x = 0.125 * rein - 0.047 * sin(pi * v) + 0.023 * sin(pi * w)
            beuge = 0.164 * rein + 0.043
            neige = -0.127 * rein
            blick = -0.508 * fest
            nick = 0.126 - 0.22 * rein + 0.103 * fest
        else:
            f.stand = 0.195, 0.051
            x = 0.08 * rein + 0.009 * weichheit
            y = 0.904 - (0.904 - (0.514 if m > 0.95 else 0.566)) * rein - 0.017 * weichheit
            z = -0.012 * rein
            beuge = 0.058 + 0.288 * rein + 0.041 * weichheit
            dreh = -0.15 * rein
            neige = -0.133 * rein
            blick = -0.284 * rein
            nick = 0.52 + 0.236 * rein - 0.461 * fest
        for s in (-1, 1):
            offen = np.array([s * (0.244 + 0.215 * weit), 0.87 + 0.28 * weit, 0.09 + 0.186 * weit])
            if kind:
                offen += [x, 0, z]
                ziel = np.array([0.109 * s - 0.027, 0.938 + 0.031 * s, 0.429]) / m
            else:
                # Wrists place the palms flat at opposite shoulder blades.
                if m > 0.95:
                    ziel = np.array([-0.188, 0.737, 0.373] if s < 0 else [0.033, 0.785, 0.397])
                else:
                    ziel = np.array([-0.166, 0.736, 0.388] if s < 0 else [0.012, 0.799, 0.397]) / m
                ziel[1] += 0.005 * weichheit
            hand(s, *(offen * (1 - fest) + fest * ziel))
    elif name == "kauern":
        # As small as he gets: arms round the shins, the chin on the knees, and the breath held short.
        f.stand = 0.108, 0.02
        atem = sin(3 * a)
        x, y, z = 0.012 * sin(a), 0.337 + 0.006 * atem, -0.158
        beuge, dreh, nick = 1.05 + 0.03 * atem, 0.05 * sin(a), 1.12 + 0.05 * sin(a)
        for s in (-1, 1):
            hand(s, s * 0.115, 0.36 + 0.03 * s, 0.3)
    elif name in ("nickerchen", "aufschrecken"):
        wacht = name == "aufschrecken"
        hoch = weich((u - 0.246) / 0.641) if wacht else 0
        schreck = fenster(u, 0, 0.129, 0.19, 0.602) if wacht else 0
        druck = fenster(u, 0.032, 0.361, 0.427, 0.84) if wacht else 0
        atem = 0 if wacht else sin(a) + 0.21 * sin(2 * a)
        zuck = 0 if wacht else fenster(u, 0.623, 0.649, 0.66, 0.752)
        f.stand = 0.141, 0.009
        x = 0.024 * atem + 0.045 * druck
        y = 0.131 + 0.778 * hoch + 0.007 * atem + 0.037 * schreck
        z = -0.134 * (1 - hoch) + 0.28 * druck
        ruhe = 1 - weich(u / 0.164) if wacht else 1.0
        beuge = -0.04 + 0.107 * hoch + 0.92 * druck + 0.021 * atem + 0.09 * zuck + 0.928 * ruhe
        blick = 0.19 + 0.43 * schreck + 0.068 * atem
        nick = 0.837 + 0.503 * ruhe - 0.743 * hoch - 0.82 * schreck + 0.039 * atem - 0.17 * zuck
        neige = 0.04 * atem - 0.11 * schreck
        for s in (-1, 1):
            rueck = weich((u - (0.172 if s > 0 else 0.267)) / 0.387) if wacht else 0
            f.fuss[s] = np.array([0, 0.046 * sin(pi * rueck), (0.415 + 0.022 * s) * (1 - rueck)])
            hand(
                s,
                s * (0.243 + 0.196 * schreck - 0.223 * ruhe),
                0.326 + (0.053 + s * 0.031) * ruhe + 0.512 * hoch + 0.472 * schreck + 0.019 * atem,
                0.195 + 0.239 * ruhe + 0.362 * druck - 0.106 * hoch,
            )
    elif name == "staunen":
        bueckt = fenster(u, 0, 0.283, 0.752, 1)
        kratzen = fenster(u, 0.116, 0.294, 0.533, 0.69)
        hin = fenster(u, 0.46, 0.693, 0.869, 1)
        y -= 0.128 * bueckt
        z = -0.048 * bueckt
        beuge = 0.058 + 0.633 * bueckt - 0.21 * kratzen
        dreh = -0.281 * hin
        blick = 0.082 - 0.148 * sin(a)
        nick = 0.133 + 0.812 * bueckt - 0.144 * kratzen
        f.gesicht = {-1: (kratzen, (-0.136, 0.052 + 0.034 * sin(8 * a), 0.017))}
        hand(1, 0.263 - 0.169 * hin, 0.883 - 0.341 * hin, 0.154 + 0.532 * hin)
    elif name == "bestaunen":
        # Something high up or far off: weight on the heels, chin up, a scratch at the temple. Staunen bends over a find.
        hoch = fenster(u, 0, 0.27, 0.74, 1)
        kratzen = fenster(u, 0.08, 0.42, 0.62, 0.92)
        x = 0.031 * hoch
        z = -0.022 * hoch
        beuge = 0.058 - 0.1 * hoch
        neige = 0.05 * kratzen
        blick = 0.082 * cos(a) - 0.12 * hoch
        nick = 0.09 - 0.47 * hoch
        f.gesicht = {-1: (kratzen, (-0.136, 0.052 + 0.026 * sin(8 * a), 0.017))}
        hand(1, 0.25 + 0.03 * hoch, 0.872 + 0.03 * hoch, 0.06 + 0.05 * hoch)
    elif name == "singen":
        # A hand on the heart, the other one paints the tune. Up on the toes for the high note, which takes its time.
        ton = kurve(u, (0, 0), (0.17, 0.42), (0.3, 0.2), (0.52, 1), (0.74, 0.93), (0.88, 0.12), (1, 0))
        wiegen = sin(2 * a)
        x = 0.041 * wiegen
        y += 0.012 * ton
        roll, neige = 0.05 * wiegen, -0.045 * wiegen
        beuge = 0.05 - 0.13 * ton
        dreh = 0.1 * wiegen - 0.13 * ton
        blick = 0.17 * wiegen
        nick = 0.05 - 0.36 * ton + 0.03 * sin(9 * a) * ton
        hand(-1, -0.035 + 0.012 * wiegen, 1.17 + 0.02 * ton, 0.168)
        hand(1, 0.27 + 0.24 * ton + 0.04 * wiegen, 1.0 + 0.36 * ton + 0.03 * sin(4 * a), 0.25 + 0.05 * wiegen)
    elif name == "ohren_zu":
        # Shoulders up, head in, away from it. Now and then a look whether it is over.
        horcht = fenster(u, 0.45, 0.58, 0.68, 0.82)
        y -= 0.03
        beuge = 0.24 - 0.1 * horcht
        dreh = 0.11 * sin(a)
        neige = 0.06 * sin(a)
        blick = 0.2 * sin(2 * a) * (1 - horcht) + 0.3 * horcht
        nick = 0.5 - 0.33 * horcht
        f.gesicht = {s: (1, (s * (0.112 + 0.022 * horcht), 0.03, 0.008)) for s in (-1, 1)}
    f.becken = x, y, z
    f.rumpf = huefte, roll, beuge, dreh, neige
    f.kopf = blick, nick
