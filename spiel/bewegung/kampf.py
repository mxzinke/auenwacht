"""Attacks timed against a second actor at 1.35 m."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import E, kurve, rx, ry, weich

SCHWERT = {"schlag", "schlag_2", "kampf_stehen", "abwehr", "abwehr_stoss", "ausweichen", "getroffen", "getroffen_2"}
KAMPF = SCHWERT | {"stoss", "schuss"}
# How far up the shaft the hand sits, towards the point.
VOR = 0.28


def gefecht(f, name, t, u, m, hand):
    a = tau * u
    f.stand = 0.185, 0.154
    x, y, z = 0.014 * sin(a), 0.834 + 0.014 * cos(a), 0.018
    huefte, roll, beuge, dreh, neige = -0.112, 0.022 * sin(a), 0.167, -0.237 + 0.034 * sin(a), 0.03
    blick, nick = -0.025, 0.075 + 0.015 * cos(a)
    schwert = np.array([-0.33, 1.10 + 0.014 * sin(a), 0.377])
    schild = np.array([0.25, 1.157 + 0.017 * cos(a), 0.474])
    klinge = ry(0.27) @ rx(0.48)
    deckung = ry(0.16)
    if name == "kampf_stehen":
        schutz = sin(a - 0.37)
        schild += [0.042 * schutz, 0.061 * cos(a), 0.048 * schutz]
        deckung = ry(0.16 + 0.152 * schutz) @ rx(0.116 * cos(a))
        klinge = ry(0.27 - 0.081 * schutz) @ rx(0.48 + 0.047 * sin(a))
        z += 0.032 * schutz
    if name in ("schlag", "schlag_2", "stoss"):
        hoch = name == "schlag"
        stoss = name == "stoss"
        # Wind up over the rear leg. The pelvis leads the shoulders.
        laden = kurve(t, (0, 0), (0.302, 1), (0.55, 0), (1.5, 0))
        tritt = kurve(t, (0, 0), (0.142, 0), (0.483, 1), (0.842, 1), (1.368, 0))
        f.fuss[1] = np.array([0.035 * tritt, 0.108 * sin(pi * tritt), 0.248 * tritt])
        rumpf = kurve(t, (0, 0), (0.284, 0), (0.576, 1), (0.76, 0.914), (1.419, 0))
        schlag = kurve(t, (0, 0), (0.345, 0), (0.473, 0.296), (0.55, 1), (0.694, 0.967), (1.411, 0))
        nach = kurve(t, (0, 0), (0.55, 0), (0.696, 1), (0.81, 0.825), (1.309, 0))
        x, y, z = (
            -0.072 * laden + 0.07 * rumpf,
            0.848 - 0.043 * laden - 0.105 * rumpf + 0.024 * nach,
            0.018 - 0.078 * laden + 0.164 * tritt,
        )
        huefte = -0.112 - 0.346 * laden + 0.448 * rumpf
        dreh = -0.203 - 0.604 * laden + 0.669 * rumpf + 0.209 * nach
        beuge = 0.167 - 0.155 * laden + 0.151 * rumpf + 0.05 * nach
        neige = 0.03 + 0.122 * laden - 0.132 * rumpf
        blick, nick = -0.036, 0.084 + 0.094 * nach
        schild += [0.224 * rumpf - 0.145 * laden, -0.15 * rumpf + 0.07 * laden, -0.16 * rumpf + 0.014 * laden]
        deckung = ry(0.16 + 0.51 * rumpf)
        if stoss:
            # One hand on the shaft, drawn back to the ribs, the shoulder goes with it; the shield stays before the body.
            dreh = -0.33 - 0.3 * laden + 0.72 * schlag
            huefte = -0.18 - 0.08 * laden + 0.3 * schlag
            klinge = ry(0.197) @ rx(1.63 - 0.15 * schlag)
            ruht = np.array([-0.3, 1.03, 0.2])
            ziel = np.array([-0.204, 1.054, 0.416]) + VOR / m * (ry(0.197) @ rx(1.48))[:, 1]
            schwert = ruht + np.array([-0.04, -0.04, -0.12]) * laden + (ziel - ruht) * schlag
        else:
            holen = kurve(t, (0, 0), (0.337, 1), (0.48, 0.58), (0.55, 0), (1.5, 0))
            schwert += np.array([-0.253, 0.191, -0.272] if hoch else [-0.279, -0.121, -0.375]) * holen
            schwert += np.array([0.187, 0.19, 0.238] if hoch else [0.079, -0.04, 0.235]) * schlag
            schwert[2] += ((0.873 if hoch else 0.979) * (1 / m - 1) - (0.051 if hoch else 0.034)) * schlag
            schwert += np.array([0.304, -0.375, 0.011] if hoch else [0.427, 0.037, 0.04]) * nach
            # The blade passes through the marked contact position at 550 ms.
            yaw = (
                0.27 - (1.544 if hoch else 1.69) * holen - (0.045 if hoch else -0.119) * schlag + 0.738 * nach
            )
            pitch = (
                0.48
                + (0.943 if hoch else 0.82) * holen
                + (1.271 if hoch else 0.939) * schlag
                + (-0.045 if hoch else -0.034) * nach
            )
            klinge = ry(yaw) @ rx(pitch)
    elif name == "abwehr_stoss":
        schild_vor = kurve(t, (0, 0), (0.129, 0.05), (0.481, 1), (0.62, 1), (0.843, 0.857), (1.478, 0))
        druck = kurve(t, (0, 0), (0.55, 0), (0.649, 1), (0.781, 0.604), (0.922, 0.726), (1.375, 0))
        tritt = weich((t - 0.186) / 0.342) * weich((1.46 - t) / 0.454)
        f.fuss[-1] = np.array([-0.036 * tritt, 0.096 * sin(pi * tritt), -0.34 * tritt])
        x += 0.046 * schild_vor - 0.039 * druck
        z -= 0.266 * schild_vor + 0.077 * druck
        y -= 0.063 * tritt + 0.066 * druck
        beuge -= 0.103 * druck
        dreh -= 0.194 * schild_vor - 0.238 * druck
        nick += 0.14 * druck
        # The point catches the flat face beside the central boss.
        hoehe = 1.121 if m == 1 else 1.011
        tiefe = 0.10168 if m == 1 else 0.08122
        schild = (1 - schild_vor) * schild + schild_vor * np.array([0.197, hoehe / m, tiefe / m])
        schild += [0.028 * druck, -0.053 * druck, -0.069 * druck]
        deckung = ry(0.16 * (1 - schild_vor) - 0.08 * druck) @ rx(-0.168 * druck)
        schwert += [-0.072 * tritt, 0.058 * druck, -0.294 * tritt]
    elif name == "ausweichen":
        # Out of the way of the blade: hips back, the chest turns off the line, the shield swings wide for balance.
        ahnt = kurve(t, (0, 0), (0.16, 1), (0.34, 0), (1.5, 0))
        weg = kurve(t, (0, 0), (0.2, 0.02), (0.49, 1), (0.71, 0.93), (1.24, 0))
        fangen = kurve(t, (0, 0), (0.6, 0), (0.86, 1), (1.32, 0))
        tritt = weich((t - 0.2) / 0.27) * weich((1.4 - t) / 0.42)
        f.fuss[-1] = np.array([-0.052 * tritt, 0.115 * sin(pi * tritt), -0.336 * tritt])
        x += -0.046 * weg + 0.03 * fangen
        y -= 0.055 * ahnt + 0.112 * weg - 0.03 * fangen
        z -= 0.248 * weg - 0.06 * fangen
        beuge += 0.09 * ahnt - 0.4 * weg + 0.27 * fangen
        neige += -0.05 * ahnt + 0.24 * weg - 0.09 * fangen
        dreh -= 0.42 * weg - 0.2 * fangen
        huefte -= 0.12 * weg
        nick += 0.19 * weg
        schild += [0.128 * weg, -0.06 * weg - 0.05 * fangen, -0.262 * weg]
        deckung = ry(0.16 + 0.42 * weg)
        schwert += [-0.142 * weg, -0.07 * weg + 0.05 * fangen, -0.33 * weg]
        klinge = ry(0.27 - 0.46 * weg) @ rx(0.48 + 0.31 * weg - 0.12 * fangen)
    elif name == "abwehr":
        hoch = kurve(t, (0, 0), (0.158, 0.04), (0.496, 1), (0.641, 1), (0.87, 0.86), (1.43, 0))
        stoss = kurve(t, (0, 0), (0.55, 0), (0.644, 1), (0.79, 0.43), (1.29, 0))
        # Present the raised crossbar to both cuts.
        schild += [
            -0.076 * hoch,
            (-0.0062 + 0.0915 * (1 - m)) * hoch,
            -(0.35636 + 0.2734 * (1 / m - 1)) * hoch - 0.071 * stoss,
        ]
        neigung = -0.3344 + 1.151 * (1 - m)
        deckung = ry(0.16 - 0.16 * hoch) @ rx(neigung * hoch - 0.203 * stoss)
        z -= 0.233 * hoch + 0.069 * stoss
        f.fuss[-1] = np.array([-0.018 * hoch, 0.076 * sin(pi * hoch), -0.314 * hoch])
        y -= 0.09 * stoss
        beuge -= 0.103 * stoss
        schwert += [-0.092 * hoch, 0.032 * hoch, -0.31 * hoch]
    elif name.startswith("getroffen"):
        stark = name.endswith("_2")
        stoss = kurve(
            t, (0, 0), (0.55, 0), (0.666, 1), (0.813, 0.68), (0.961, 0.78), (1.14, 0.425), (1.26, 0.392)
        )
        zurueck = weich((t - 0.615) / 0.356)
        wanken = weich((t - 0.881) / 0.334) if stark else 0
        offen = kurve(t, (0, 0), (0.492, 1), (0.74, 1), (1.26, 0.68))
        f.fuss[-1] = np.array([-0.061 * zurueck, 0.124 * sin(pi * zurueck), -0.277 * zurueck])
        f.fuss[1] = np.array([0.114 * wanken, 0.105 * sin(pi * wanken), -0.265 * wanken])
        z -= 0.151 * zurueck + 0.158 * wanken
        x -= 0.123 * stoss - 0.183 * wanken
        y -= 0.112 * stoss + 0.046 * wanken
        beuge -= 0.416 * stoss - 0.23 * wanken
        dreh += 0.45 * stoss - 0.516 * wanken
        nick -= 0.53 * stoss
        schild += [
            0.159 * offen + 0.054 * wanken,
            -0.187 * offen,
            -0.239 * offen - 0.162 * zurueck - 0.135 * wanken,
        ]
        deckung = ry(0.16 + 0.89 * offen)
        schwert += [
            -0.093 * stoss + 0.193 * wanken,
            0.049 * stoss - 0.057 * wanken,
            -0.17 * stoss - 0.177 * zurueck - 0.15 * wanken,
        ]
        klinge = ry(0.27 - 0.75 * stoss + 0.32 * wanken) @ rx(0.48 + 0.865 * stoss)
    elif name == "schuss":
        spannen = kurve(u, (0, 0), (0.12, 0.08), (0.415, 1), (0.632, 1), (0.716, 0.83), (1, 0))
        loesen = kurve(u, (0, 0), (0.628, 0), (0.673, 1), (0.765, 0.84), (1, 0))
        heben = kurve(u, (0, 0), (0.124, 0.191), (0.313, 1), (0.639, 1), (0.774, 0.92), (1, 0))
        huefte, dreh = -0.39 - 0.308 * heben, -0.459 - 0.681 * heben
        beuge, nick, blick = 0.074 - 0.079 * heben, 0.204 - 0.214 * heben, -0.098
        x, z = 0.034 * spannen, -0.022 * spannen
        schild = np.array([-0.049 - 0.018 * heben, 1.039 + 0.40 * heben, 0.525 + 0.127 * spannen])
        schwert = schild + np.array(
            [
                -0.019 / m - 0.12 * loesen,
                0.05 / m,
                -0.193 / m - (0.532 - 0.193 / m) * spannen - 0.132 * loesen,
            ]
        )
        klinge = deckung = E
    hand(-1, *schwert, klinge)
    hand(1, *schild, deckung)
    f.becken = x, y, z
    f.rumpf = huefte, roll, beuge, dreh, neige
    f.kopf = blick, nick


def sturz(f, name, t, hand):
    vorne = name == "sturz"
    s = 1 if vorne else -1
    knie = weich((t - 0.043) / 0.412)
    kippen = weich((t - 0.35) / 0.474)
    prell = kurve(t, (0, 0), (0.438, 0), (0.529, 1), (0.68, 0))
    boden = kurve(t, (0, 0), (0.815, 0), (0.884, 1), (0.991, 0))
    sinken = weich(t / 0.818)
    f.fall = s * (0.267 * knie + 1.304 * kippen - 0.076 * boden)
    f.stand = 0.185, 0.154
    f.fuss[1] = np.array([-0.047, 0.0, -0.149]) * weich((t - 0.302) / 0.287)
    f.fuss[-1] = np.array([0.047, 0.0, 0.149]) * weich((t - 0.302) / 0.287)
    x = 0.104 * sin(pi * sinken) - 0.062 * sinken
    y = 0.83 - 0.348 * knie - 0.316 * kippen + 0.035 * prell + 0.016 * boden
    z = s * (0.308 * knie + (0.53 if vorne else 0.49) * kippen)
    f.becken = x, y, z
    falte = sin(pi * sinken)
    beuge = 0.164 * (1 - sinken) + 0.38 * falte - 0.07 * prell
    f.rumpf = (
        0.32 * falte,
        0.144 * falte + 0.045 * kippen,
        beuge,
        -0.166 + 0.59 * falte + 0.147 * sinken,
        -0.286 * falte,
    )
    f.kopf = (0.65 * sinken, beuge + 0.174 * falte + 0.035 + 0.057 * boden)
    for seite in (-1, 1):
        q = weich((t - 0.244 - 0.054 * seite) / 0.55)
        hand(
            seite,
            seite * (0.293 + 0.148 * falte + (0.169 + 0.103 * seite) * q),
            y + 0.251 + 0.264 * q + 0.197 * seite * q,
            z
            + 0.317 * (1 - q)
            + s * 0.087 * q
            + 0.161 * falte
            + (0.123 * q if not vorne and seite < 0 else 0),
        )


def aufrappeln(f, t, hand):
    # First draw the knees up, then push the hips over the feet.
    sturz(f, "sturz_2", 1.1, hand)
    setzen = weich((t - 0.052) / 0.777)
    vor = weich((t - 0.670) / 0.465)
    stehen = weich((t - 0.971) / 0.616)
    stemmen = weich((t - 0.153) / 0.274) * weich((0.863 - t) / 0.286)
    f.fall = -1.571 * (1 - setzen)
    f.becken = (
        -0.062 + 0.144 * stemmen + 0.052 * vor - 0.052 * stehen,
        0.166 + 0.018 * setzen + 0.256 * vor + 0.382 * stehen,
        -0.798 + 0.213 * setzen + 0.482 * vor + 0.103 * stehen,
    )
    f.rumpf = (
        0.217 * stemmen,
        0.045 + 0.106 * stemmen,
        0.287 * setzen + 0.676 * vor - 0.474 * stehen,
        -0.019 - 0.406 * stemmen,
        -0.148 * stemmen,
    )
    f.kopf = (0.65 * (1 - setzen), 0.035 + 0.496 * setzen + 0.339 * vor - 0.405 * stehen)
    f.stand = 0.138, 0.005
    for s in (-1, 1):
        tritt = weich((t - 0.23 + 0.085 * s) / 0.38)
        f.fuss[s] = np.array([s * 0.029 * tritt, 0.087 * sin(pi * tritt), -(0.273 - 0.097 * s) * tritt])
        ziel = f.hand[s][0]
        ende = np.array([s * (0.249 + 0.093 * (1 - stehen)), f.becken[1] + 0.067, 0.137 - 0.124 * s])
        hand(s, *(ziel * (1 - setzen) + ende * setzen))
    f.stemmen = stemmen
