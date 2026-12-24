"""Pose construction in metres. +Z ahead, +X anatomical left."""

import json
from math import atan2, cos, pi, sin, sqrt, tau

import numpy as np
from scipy.spatial.transform import Rotation

from alltag import ball
from bau import DACH, LEITER, knien, schuh
from dieb import DIEB, FLUG, beute
from folgen import AUCH_KIND, EINMAL, KAMPF, NEU, Folge
from gelenke import E, einheit, griff, kurve, norm, rahmen, rx, ry, rz, weich
from geraete import ZUSATZ, X, Y, Z, geraete
from glb import ZIEL, Figur, animation, leute
from pruefen import pruefen
from tiere import tiere
from waren import waren

# Duration, speed, prop, mounting point, contacts in seconds.
CLIPS = {
    "gehen": (1.04, 1.30),
    "gehen_schulter": (1.28, 0.80, "stamm", "schulter"),
    "gehen_arme": (1.16, 1.02, "korb", "arme"),
    "rennen": (0.74, 2.52),
    "faellen": (3.4, 0, "axt", "rechts", [1.14, 2.96]),
    "hacken": (3.8, 0, "axt", "rechts", [1.32, 3.32]),
    "saegen": (2.1, 0, "saege", "rechts", [0.48, 1.58]),
    "haemmern": (2.2, 0, "hammer", "rechts", [0.49, 1.16, 1.98]),
    "graben": (3.2, 0, "spaten", "rechts", [0.88]),
    "angeln": (6, 0, "angel", "rechts"),
    "heben": (1.62, 0, "brennholz", "arme"),
    "ablegen": (1.46, 0, "brennholz", "arme"),
    "jaeten": (2.8, 0),
    "sitzen": (4, 0),
    "essen": (3.6, 0, "schuessel", "links"),
    "liegen": (5, 0),
    "frieren": (2.8, 0),
    "krank": (1.6, 0.57),
    "stehen": (4.8, 0),
    "reden": (3.9, 0),
    "spielen": (1.6, 0),
}
KIND = {"gehen", "rennen", "stehen", "sitzen", "liegen", "essen", "spielen"}
CLIPS.update(NEU)
KIND.update(AUCH_KIND)


def anschluss(f, name):
    if name in DIEB and f.art != "mann":
        return
    if name not in KIND and f.art == "kind":
        return
    if name in ("huepfen", "fangen") and f.art != "kind":
        return
    dauer, tempo, *last = CLIPS[name]
    if tempo and name != "kind_an_hand" and name not in LEITER:
        dauer = round(dauer * {"mann": 1.0, "frau": 0.96, "kind": 0.83}[f.art], 3)
        tempo = round(tempo * {"mann": 1.0, "frau": 0.88, "kind": 0.76}[f.art], 4)
    geraet, hand = last[:2] if last else ("", "")
    treffer = last[2] if len(last) > 2 else []
    h = 10 if hand == "links" else 17
    ort, basis = griff(f, h)
    winkel = {"faellen": -0.41, "hacken": -1.22, "graben": 2.22, "haemmern": -0.37, "angeln": -0.97}.get(
        name, 0.0
    )
    winkel = {
        "schmieden": -0.91,
        "trinken": -0.51,
        "sitzen_trinken": -0.51,
        "sicheln": -1.42,
        "fegen": 0.24,
        "saeen": 0.55,
        "kaufen": 0.39,
        "schlag": -1.39,
        "schlag_2": -1.39,
        "kampf_stehen": -1.39,
        "getroffen": -1.39,
        "getroffen_2": -1.39,
        "stoss": -0.45,
        "schuss": 0.05,
        "bogen_stehen": 0.05,
        "wachgang": -0.68,
        "wache_stehen": -0.24,
        "anstossen": -0.16,
        "verkaufen": 0.24,
        "musizieren": 0.24,
        "tragen_eimer": -0.65,
        "decken": 0.48,
        "decken_2": 0.48,
        "abwehr": -1.39,
        "kneten": 0.67,
        "schoepfen": 0.79,
    }.get(name, winkel)
    drehung = rx(winkel) @ basis.T
    if name == "gehen_schulter":
        drehung = rx(-1.32) @ ry(1.12) @ basis.T
    if name == "essen":
        drehung = ry(pi) @ ry(-0.37) @ basis.T
    if name in ("heben", "ablegen"):
        drehung = rx(0.93) @ basis.T
    if not geraet:
        ort, drehung = np.zeros(3), E
    clip = dict(
        dauer=dauer,
        schleife=name not in EINMAL,
        tempo=tempo,
        treffer=treffer,
        geraet=geraet,
        hand=hand,
        knochen=f.art + "_" + f.namen[h] if geraet else "",
        ort=ort.tolist(),
        drehung=Rotation.from_matrix(drehung.T).as_quat().tolist(),
    )

    m = f.mass

    def teil(name, knochen, ort=(0, 0, 0)):
        return dict(geraet=name, knochen=f.art + "_" + knochen, ort=list(ort), drehung=[0, 0, 0, 1])

    if geraet == "sack":
        clip.update(teil("sack", "beute"))
    if name == "steigen_last":
        clip.update(teil("schindelbund", "chest", [-0.148 * m, 0.219 * m, -0.146 * m]))
    if name == "decken_2":
        clip.update(
            zusatz=teil("schindel", "schindel"),
            dritter=teil("beutel", "pelvis", [0.262 * m, 0.004 * m, 0.103 * m]),
        )
    if name == "tragen_eimer":
        clip.update(zusatz=teil("haengeeimer", "eimer_r"), dritter=teil("haengeeimer", "eimer_l"))
    if name == "jonglieren":

        def kugel(farbe):
            return dict(geraet=farbe, knochen=f.art + "_" + farbe, ort=[0, 0, 0], drehung=[0, 0, 0, 1])

        clip.update(kugel("ball_rot"), zusatz=kugel("ball_blau"), dritter=kugel("ball_gelb"))
    if name in ("wachgang", "wache_stehen"):
        clip["ort"] = (ort - drehung.T @ Y * 0.49).tolist()
    if name in KAMPF - {"stoss"} or name in ("schmieden", "wachgang", "wache_stehen", "bogen_stehen"):
        ort, basis = griff(f, 10)
        clip["zusatz"] = dict(
            geraet={
                "schmieden": "zange",
                "schuss": "bogen",
                "bogen_stehen": "bogen",
                "wachgang": "laterne",
                "wache_stehen": "laterne",
            }.get(name, "schild"),
            hand="links",
            knochen=f.art + "_hand_l",
            ort=ort.tolist(),
            drehung=Rotation.from_matrix(basis).as_quat().tolist(),
        )
    return clip


class Pose:
    def __init__(self, f, name, clip, t):
        self.f = f
        self.p = f.ort.copy()
        self.r = np.tile(E, (len(self.p), 1, 1))
        self.name = name
        self.zeit = t
        u = t / clip["dauer"]
        a = tau * u
        m = f.mass
        self.m = m
        x, y, z = 0.032 * sin(a), 0.918 + 0.004 * cos(2 * a), 0
        huefte, roll, beuge, dreh, neige = (
            0.04 * sin(a),
            0.036 * sin(a),
            0.045 + 0.015 * sin(2 * a),
            -0.06 * sin(a),
            0,
        )
        blick, nick = 0.14 * sin(a + 0.4), 0.06 + 0.04 * cos(2 * a)
        breit, versatz = 0.139, 0.048
        schritt = 0 if name in LEITER else clip["tempo"] * clip["dauer"]
        sitzen = name in ("essen", "sitzen", "sitzen_trinken", "sitzen_reden")
        last = name in ("gehen_arme", "heben", "ablegen")
        laufen = name in ("rennen", "fangen")
        schwer = name == "gehen_schulter"
        krank = name == "krank"
        if schritt:
            x = (0.019 if laufen else 0.043) * sin(a - 0.2)
            y = 0.878 - 0.024 * cos(2 * a - 0.55)
            huefte, roll = -0.126 * cos(a), 0.056 * sin(a - 0.12)
            dreh = 0.147 * cos(a - 0.34)
            blick, nick = -0.04 * sin(a), 0.083 + 0.024 * cos(2 * a - 0.8)
            beuge = 0.09 + 0.017 * cos(2 * a)
            if laufen:
                y = 0.846 - 0.053 * cos(2 * a - 1.7)
                beuge, dreh = 0.24, 0.24 * cos(a - 0.24)
            if schwer:
                x -= 0.018
                y += 0.012
                neige, beuge, dreh = -0.077, 0.16 + 0.026 * cos(2 * a - 0.64), dreh * 0.45
                blick, nick = 0.15 + 0.06 * sin(a), 0.17 + 0.045 * cos(2 * a)
            if last:
                y += 0.008
                beuge, dreh = -0.043, dreh * 0.61
            if krank:
                y -= 0.042 + 0.028 * sin(a)
                beuge, neige, nick = 0.39 + 0.07 * sin(a), 0.105, 0.59 + 0.09 * sin(a)
        if f.art == "kind":
            y -= 0.047
        if name in ("faellen", "hacken", "haemmern"):
            # Time since nearest impact, periodic even for uneven blows.
            dt = min(
                ((t - h + clip["dauer"] / 2) % clip["dauer"] - clip["dauer"] / 2 for h in clip["treffer"]),
                key=abs,
            )
            hammer = name == "haemmern"
            k = 0.94 if hammer else 0.91
            # A lighter second wind-up, with constant contact at the target.
            variante = 0.5 + 0.5 * cos(a - 0.52)
            schlag = kurve(
                dt,
                (-0.85 * k, 0.36),
                (-0.32 * k, 0.061 * variante),
                (-0.13 * k, 0.34),
                (0, 1),
                (0.083 * k, 0.916),
                (0.18 * k, 0.947),
                (0.74 * k, 0.36),
            )
            if hammer:
                schlag = kurve(
                    dt,
                    (-0.30, 0.08 * variante),
                    (-0.09, 0.24),
                    (0, 1),
                    (0.05, 0.81),
                    (0.10, 0.86),
                    (0.30, 0.08 * variante),
                )
            breit, versatz = 0.188, 0.119
            x = -0.035 + 0.067 * schlag
            y, z = 0.894 - 0.078 * schlag, 0.09 * schlag - 0.05
            dreh = -0.71 + 0.83 * schlag if name == "faellen" else -0.18 + 0.19 * schlag
            huefte = dreh * 0.37
            beuge = 0.125 + 0.24 * schlag if name == "faellen" else -0.066 + 0.598 * schlag
            if hammer:
                y, z, beuge = 0.891, 0.024 + 0.033 * schlag, 0.15 + 0.083 * schlag
            blick, nick = -0.14, 0.10 if hammer else 0.31 + 0.22 * schlag
        if name == "saegen":
            hub = -cos(2 * a + 0.13 * sin(a))
            breit, versatz = 0.18, 0.16
            x, y, z = 0.03, 0.84 - 0.017 * hub, 0.07 * hub
            beuge, dreh, huefte = 0.62 + 0.075 * hub, 0.23 * hub, 0.08 * hub
            blick, nick = -0.115, 0.77 + 0.045 * hub
        if name in ("heben", "ablegen"):
            heben = weich((u if name == "heben" else 1 - u) * 1.24 - 0.1)
            breit, versatz = 0.217, 0.017
            x, y, z = 0.012 * sin(a), 0.384 + 0.514 * heben, -0.129 * (1 - heben)
            beuge, nick = 1.31 * (1 - heben) + 0.02, 1.22 - 0.92 * heben
        if name == "graben":
            stich = kurve(u, (0, 0), (0.275, 1), (0.45, 0.87), (0.72, 0.15), (1, 0))
            breit, versatz = 0.17, 0.205
            y, z, beuge, nick = 0.864 - 0.126 * stich, 0.093 * stich, 0.27 + 0.58 * stich, 0.62 + 0.41 * stich
            dreh = -0.47 * sin(a) * (0.5 + 0.5 * cos(a))
        if name == "angeln":
            zug = kurve(u, (0, 0), (0.61, 0), (0.71, 1), (0.82, 0.56), (1, 0))
            beuge, nick = 0.119 - 0.213 * zug, 0.31 - 0.23 * zug
        if name == "jaeten":
            breit, versatz = 0.231, 0.054
            y, z, beuge, nick = 0.385 + 0.023 * sin(2 * a), -0.116, 1.30 + 0.106 * sin(2 * a), 1.41
            dreh, blick = 0.18 * cos(a), 0.23 * cos(a)
        if sitzen:
            y, z, beuge, nick = 0.556 + 0.005 * sin(a), -0.063, 0.16 + 0.052 * sin(a), 0.23 + 0.085 * sin(a)
        if name == "frieren":
            beuge, nick, neige = 0.25 + 0.019 * sin(11 * a), 0.37 + 0.042 * sin(11 * a), 0.037 * sin(3 * a)
        if name == "reden":
            blick, nick = 0.25 * cos(a), 0.09 + 0.13 * sin(3 * a) + 0.043 * sin(5 * a)
            dreh = 0.14 * cos(a)
        if name == "spielen":
            sprung = max(0, -cos(a))
            y, beuge = 0.86 + 0.24 * sprung - 0.14 * sin(a) ** 6, 0.19 - 0.19 * sprung
        if name == "liegen":
            self.p[0] = Y * 0.145 * m + Z * 0.91 * m
            self.r[0] = rx(-pi / 2)
            x, y, z = 0, 0.91, 0
            beuge, blick, nick = 0.021 + 0.014 * sin(a), 0.63, 0.085
            dreh, roll, huefte = -0.08, 0, 0
        folge = Folge(name, t, u, m) if name in NEU else None
        if folge:
            if not schritt or name in DIEB:
                x, y, z = folge.becken
                if f.art == "kind":
                    y -= 0.047
                huefte, roll, beuge, dreh, neige = folge.rumpf
                blick, nick = folge.kopf
                breit, versatz = folge.stand
                self.r[0] = rx(folge.fall)
                self.p[0] = np.array([0, y, z]) * m - self.r[0] @ (np.array([0, y, z]) * m)
            elif name == "schieben":
                beuge, dreh, nick = 0.215 + 0.012 * sin(2 * a), 0.046 * cos(a), 0.21
            elif name == "tragen_eimer":
                beuge, dreh, neige = 0.156, 0.048 * cos(a), 0.038 * sin(a)
            elif name == "wachgang":
                blick = 0.247 * sin(a - 0.12)
            elif name == "fangen":
                beuge, dreh, nick = 0.28, 0.18 * cos(a), -0.05 + 0.05 * sin(2 * a)
        self.p[1] = self.p[0] + self.r[0] @ (np.array([x, y, z]) * m)
        self.r[1] = self.r[0] @ ry(huefte) @ rz(roll)
        for i in [2, 3, 4]:
            self.fk(i, ry((dreh - huefte) / 3) @ rx(beuge / 3) @ rz((neige - roll) / 3))
        for i in [5, 6]:
            self.fk(i, rx((nick - beuge) / 2) @ ry((blick - dreh) / 2) @ rz(-neige * 0.36))
        schuhe = {}
        if schritt:
            # The hip must be low enough even at the end of double support.
            for s, b in [(1, 21), (-1, 25)]:
                phase = (u + (0 if s == 1 else 0.5)) % 1
                ziel, r = self.schritt(s, phase, schritt, laufen, krank)
                schuhe[s] = ziel, r
                fuss = ziel - self.r[1] @ f.lokal[b]
                reichweite = 0.997 * (norm(f.lokal[b + 1]) + norm(f.lokal[b + 2]))
                dy = sqrt(max(0.01, reichweite**2 - sum((fuss[[0, 2]] - self.p[1, [0, 2]]) ** 2)))
                self.p[1, 1] = min(self.p[1, 1], fuss[1] + dy)
            y = self.p[1, 1] / m
            for i in [2, 3, 4, 5, 6]:
                self.p[i] = self.p[i - 1] + self.r[i - 1] @ f.lokal[i]
        winkel = []
        saum = []
        for s, b in [(1, 21), (-1, 25)]:
            self.fk(b)
            if schritt:
                ziel, r = schuhe[s]
            else:
                ort = np.array([s * breit, 0, s * versatz])
                if sitzen:
                    ort[2] += 0.405
                if name == "spielen":
                    ort[1] += 0.194 * sprung
                if folge:
                    ort += folge.fuss[s]
                ziel = ort * m + Y * f.sohle
                r = ry(s * 0.12)
                if folge and folge.fall:
                    r = rx(folge.fall) @ ry(s * 0.12)
                    ziel[1] = f.sohle * cos(folge.fall) + m * (0.195 if folge.fall > 0 else 0.082) * abs(
                        sin(folge.fall)
                    )
                if name == "liegen":
                    ziel = self.p[0] + self.r[0] @ (ort * X * m + Y * 0.077 * m - Z * 0.077 * m)
                    r = self.r[0] @ rz(-s * 0.37) @ rx(0.44)
            pol = self.r[0] @ np.array([s * (0.55 if breit > 0.2 else 0.13), 0.0, 1.0])
            if name in LEITER:
                ziel, r = schuh(name, u, s, f)
                pol = np.array([s * 1.12, -0.16, 1.0])
            if name in DACH:
                ziel, r, pol = knien(f, b, self.p[b])
            self.ik(b, ziel, pol, True)
            if name == "sturz" and self.p[b + 1, 1] < 0.075 * m:
                # The boot trails on its toe while the knee bears weight.
                lo, hi = ziel[2] - 0.26 * m, ziel[2]
                for _ in range(10):
                    ziel[2] = 0.5 * (lo + hi)
                    self.ik(b, ziel, pol, True)
                    if self.p[b + 1, 1] < 0.075 * m:
                        hi = ziel[2]
                    else:
                        lo = ziel[2]
            self.r[b + 2] = r
            self.fk(b + 3, rx(-max(0, atan2(r[1, 2] * -1, r[1, 1])) * 0.62) if schritt else E)
            v = self.r[0].T @ (self.p[b + 1] - self.p[b])
            winkel.append(atan2(v[2], -v[1]))
            knoechel = self.r[0].T @ (self.p[b + 2] - self.p[b])
            saum.append(atan2(knoechel[2], -knoechel[1]))
        vorn, hinten = max(0, *winkel), min(0, *winkel)
        if f.art == "frau":
            vorn = min(1.04, 0.28 * vorn + 0.72 * max(0, *saum) + 0.046)
            hinten = min(hinten, min(saum) - 0.021)
            if name in ("heben", "ablegen", "jaeten"):
                vorn *= 0.73
            elif sitzen:
                vorn = 0.84
                hinten = min(hinten, -0.28 * (1 - y))
        if name in DACH:
            vorn, hinten = -0.55, -0.56
        self.fk(29, rx(-vorn - (0.08 if sitzen else 0)))
        self.fk(30, rx(-hinten))
        if f.art == "frau":
            # Lift cloth panels where the hem meets the ground.
            delta, j, w = f.saum
            hoehe = ((np.einsum("ijk,ijk->ij", delta, self.r[j][:, :, 1, :]) + self.p[j][:, :, 1]) * w).sum(
                axis=1
            )
            if name not in DACH and name not in LEITER:
                self.p[29:31, 1] += max(0.0, (0.006 - hoehe.min()) / 0.77)
        for s, b in [(1, 8), (-1, 15)]:
            self.fk(b - 1, rz(s * (0.055 if schwer and s < 0 else -0.074)))
            self.fk(b)
        for s, b in [(-1, 15), (1, 8)]:
            arm = s * cos(a - 0.24)
            ziel = np.array([s * 0.245, y - 0.079, 0.113])
            if schritt:
                ziel = np.array([s * 0.248 + x, y - 0.08 + 0.09 * arm**2, 0.084 - 0.258 * arm])
                if laufen:
                    ziel = np.array([s * 0.232, y + 0.244 - 0.134 * arm, 0.22 - 0.266 * arm])
                if krank:
                    ziel[2] = 0.236 - 0.124 * arm
            r = None
            if name in ("stehen", "stehen_2"):
                ziel = np.array(
                    [s * 0.246 + x * 0.7, y - 0.061 + 0.008 * sin(a + s), 0.037 + 0.014 * sin(a + s)]
                )
            elif name == "gehen":
                ziel = np.array([s * 0.239 + x * 0.75, y - 0.064 + 0.047 * arm**2, 0.033 - 0.216 * arm])
            elif name == "rennen":
                ziel = np.array([s * 0.231, y + 0.166 - 0.086 * arm, 0.159 - 0.266 * arm])
            if schwer and s < 0:
                ziel = np.array([-0.24 + x, y + 0.738 + 0.025 * (1 / m - 1), 0.266])
                r = rx(-0.043 + 0.032 * cos(2 * a - 0.4)) @ ry(dreh * 0.65)
            if last:
                ziel = np.array([s * 0.18 / m + x * 0.47, y + 0.087, 0.371])
                if not schritt:
                    ziel[1:] = [0.104 / m + (0.985 - 0.104 / m) * heben**0.79, 0.482 - 0.111 * heben]
                r = E
            if name in ("faellen", "hacken"):
                if name == "faellen":
                    r = ry(-1.35 + 1.41 * schlag) @ rx(1.27 + 0.405 * schlag) @ ry(1.47)
                    ziel = np.array([-0.294 + 0.24 * schlag, 1.304 - 0.324 * schlag, 0.246 + 0.149 * schlag])
                else:
                    r = ry(-0.266 * (1 - schlag)) @ rx(-0.52 + 2.18 * schlag)
                    ziel = np.array([-0.124 + 0.109 * schlag, 1.635 - 0.753 * schlag, 0.277 + 0.156 * schlag])
                if s > 0:
                    ziel += (r @ Y) * (0.153 - 0.035 * schlag)
            if name == "haemmern" and s < 0:
                ziel = np.array([-0.19, 1.271 + 0.022 * schlag, 0.364 + 0.306 * schlag])
                r = rx(-0.97 + 1.123 * schlag)
            if name == "saegen":
                ziel = (
                    np.array([0.151, 1.007, 0.542]) if s > 0 else np.array([-0.17, 1.03, 0.403 + 0.21 * hub])
                )
                r = E
            if name == "graben":
                r = ry(dreh) @ rx(2.62 + 0.31 * stich)
                ziel = np.array([-0.145, 1.376 - 0.151 * stich, 0.369 + 0.181 * stich])
                if s > 0:
                    ziel += (r @ Y) * (0.236 * m)
            if name == "angeln":
                r = rx(1.16 - 0.91 * zug + 0.036 * sin(2 * a))
                ziel = np.array([-0.063, 1.073 + 0.231 * zug, 0.438 - 0.077 * zug])
                if s > 0:
                    ziel += [0.138, 0.047 * sin(5 * a) * zug, 0.062]
                    r = None
            if name == "jaeten":
                ziel = np.array([s * 0.17, 0.157 + 0.083 * (1 + sin(2 * a + s)), 0.486 + 0.035 * cos(a)])
            if sitzen:
                ziel = np.array([s * 0.177, 0.704, 0.287])
            if name == "essen":
                bissen = kurve(u, (0, 0), (0.14, 0), (0.39, 1), (0.53, 0.97), (0.81, 0), (1, 0))
                ziel = (
                    np.array([0.082, 0.877 + 0.032 * sin(a), 0.39])
                    if s > 0
                    else np.array([-0.119, 0.875 + 0.208 * bissen, 0.327 - 0.129 * bissen])
                )
                if s > 0:
                    r = ry(pi)
            if name == "frieren":
                ziel = np.array(
                    [
                        -s * (0.041 + 0.036 * cos(8 * a)),
                        1.126 + 0.065 * s + 0.016 * sin(8 * a),
                        0.237 + 0.014 * cos(8 * a),
                    ]
                )
            if name == "reden":
                ziel = np.array(
                    [
                        s * (0.223 + 0.084 * cos(2 * a + s)),
                        1.065 + 0.153 * sin(2 * a + s),
                        0.373 + 0.055 * sin(3 * a),
                    ]
                )
            if name == "spielen":
                ziel = np.array([s * 0.421, y + 0.28 + 0.43 * sprung, 0.162])
            if name == "liegen":
                ziel = np.array([s * 0.254, 0.868, -0.063])
            if folge and s in folge.hand:
                ziel, r = folge.hand[s]
            ziel = self.p[0] + self.r[0] @ (ziel * m)
            self.arm(b, s, ziel, r, clip)
        if name == "tragen_eimer":
            ort = self.p[17] + self.r[17] @ clip["ort"]
            r = self.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
            for s, i in [(-1, 34), (1, 35)]:
                self.p[i] = ort + r @ [0.31 + s * 0.63, 0, -0.127]
                self.r[i] = rx(0.089 * s * sin(a - 0.73) + 0.028 * sin(2 * a - 0.52)) @ rz(
                    0.054 * sin(a - 0.95) + s * 0.021
                )
        if clip["geraet"] == "sack":
            if name == "erwischt" and t > 0.35:
                self.p[37], self.r[37] = beute(t)
            else:
                self.p[37] = self.p[17] + self.r[17] @ griff(f, 17)[0]
                self.r[37] = rx(0.065 * sin(a - 0.53)) if name == "schleichen_last" else E
        if name == "decken_2":
            self.p[36] = folge.schindel
            self.r[36] = folge.hand[1][1]
        if name == "jonglieren":
            for i in range(3):
                self.p[31 + i] = ball(t, i) * m
                self.r[31 + i] = rx(2 * a + i)

    def fk(self, i, r=E):
        v = self.f.vater[i]
        self.p[i] = self.p[v] + self.r[v] @ self.f.lokal[i]
        self.r[i] = self.r[v] @ r

    def ik(self, b, ziel, pol, bein=False):
        f = self.f
        delta = ziel - self.p[b]
        v = einheit(delta)
        u = einheit(pol - v * (v @ pol))
        a, c = norm(f.lokal[b + 1]), norm(f.lokal[b + 2])
        d = min((a + c) * 0.998, max(norm(delta), sqrt(a * a + c * c + 2 * a * c * cos(2.59))))
        l = (a * a + d * d - c * c) / (2 * d)
        gelenk = l * v + sqrt(max(0, a * a - l * l)) * u
        for i, richtung in [(b, gelenk), (b + 1, d * v - gelenk)]:
            self.r[i] = rahmen(richtung, u) @ rahmen(f.lokal[i + 1], Z if bein else -Z).T
            self.fk(i + 1)

    def arm(self, b, s, ziel, r, clip):
        h = b + 2
        ort, basis = griff(self.f, h)
        if r is not None:
            hand = r @ Rotation.from_quat(clip["drehung"]).as_matrix().T
            if s > 0 and clip["hand"] != "links":
                if "zusatz" in clip:
                    hand = r @ basis.T
                elif self.name == "musizieren":
                    hand = r @ rx(0.14) @ basis.T
                elif self.name in ("fegen", "stoss", "tragen_eimer"):
                    hand = rahmen(ziel - self.p[b], Y) @ basis.T
                elif self.name == "kneten":
                    hand = rx(0.67) @ basis.T
                elif self.name == "saegen":
                    hand = rx(0.34) @ rz(-1.28) @ basis.T
                elif clip["geraet"] in ("axt", "spaten"):
                    hand = rahmen(ziel - self.p[b], Y) @ basis.T
                else:
                    hand = rx(0.93 if self.name in ("heben", "ablegen") else 0.0) @ basis.T
            if self.name == "jonglieren":
                hand = rahmen(ziel - self.p[b], Y) @ basis.T
            if not clip["geraet"]:
                hand = r @ basis.T
            if self.name in LEITER:
                hand = rahmen(np.array([0.0, 0.61 * (ziel[1] - self.p[b, 1]), 0.41]), s * X) @ basis.T
            if self.name in DIEB:
                self.ik(b, ziel, np.array([-0.65, -0.88, -1.0]))
                hand = rahmen(ziel - self.p[b + 1], -X) @ basis.T
            if self.name == "decken_2" and s > 0:
                self.ik(b, ziel, np.array([1.0, -0.51, -1.0]))
                hand = rahmen(ziel - self.p[b + 1], Y) @ basis.T
            if self.name == "kind_an_hand":
                hand = ry(0.63 * s) @ rx(1.07 if s > 0 else -0.28) @ basis.T
            ende = ziel - hand @ ort
            pol = np.array([s * 0.82, -1.0, -0.45])
            if self.name == "decken_2" and s > 0:
                pol = np.array([1.0, -0.51, -1.0])
            if self.name in DIEB:
                pol = np.array([-0.65, -0.88, -1.0])
            if self.name in ("faellen", "fegen") and s > 0:
                pol = np.array([1.13, -1.0, -0.45])
            if (self.name in KAMPF or self.name == "bogen_stehen") and s < 0:
                pol = np.array([-1.0, -0.64, -1.56])
            if self.name == "graben":
                pol = np.array([s * 0.72, -1.0, -0.36])
            if self.name == "gehen_schulter":
                pol = np.array([-1.0, -0.86, 0.26])
        else:
            ende = ziel
            pol = self.r[0] @ np.array([s * 0.37, -0.49, -1.0])
            if self.name in NEU:
                pol = self.r[0] @ np.array([s * 0.87, -0.86, -0.55])
            if self.name.startswith("sturz"):
                pol = self.r[0] @ np.array([s * 1.17, -1.23, -0.17])
            if self.name in ("essen", "reden", "frieren", "spielen", "angeln", "rennen"):
                pol = np.array([s * 0.86, -1.0, -0.31])
        self.ik(b, ende, pol)
        if r is None:
            hand = self.r[h - 1]
        elif norm(self.p[h] + hand @ ort - ziel) > 0.02:
            raise ValueError(
                f"{self.f.art}_{self.name} {s}: Griffziel außerhalb der Reichweite {norm(self.p[h] + hand @ ort - ziel):.4f}"
            )
        self.r[h] = hand
        curl = 1.4 if r is not None else 0.49
        if self.name == "erwischt":
            curl = 0.156 if s > 0 else 1.4 - 1.244 * weich((self.zeit - 0.251) / 0.221)
        if self.name in ("stehen", "stehen_2", "gehen", "rennen"):
            curl = 0.802 if self.name != "rennen" else 1.025
        if self.name in ("jonglieren", "verkaufen"):
            curl = 0.56
        if self.name in ("klopfen", "trauern"):
            curl = 1.23
        if self.name in ("winken", "fangen", "tanzen", "tanzen_2", "sturz", "sturz_2"):
            curl = 0.16
        self.fk(h + 1, basis @ ry(-s * curl) @ basis.T)
        self.fk(h + 2, basis @ ry(-s * curl * 0.92) @ basis.T)
        self.fk(h + 3, basis @ rx(0.62 if r is not None else 0.437 if curl > 0.7 else 0.16) @ basis.T)

    def schritt(self, s, u, weg, laufen, krank):
        stand = 0.36 if laufen else 0.59
        m = self.m
        t = max(0, (u - stand) / (1 - stand))
        z = weg * (stand * 0.5 - u + weich(t))
        h = (0.266 if laufen else 0.053 if krank else 0.122) * sin(pi * t) ** 2
        winkel = kurve(
            u,
            (0, -0.17),
            (0.094, 0),
            (stand - 0.126, 0),
            (stand, 0.39),
            (0.76, 0.64),
            (0.94, -0.155),
            (1, -0.17),
        )
        if self.name in DIEB:
            winkel = kurve(
                u, (0, 0.398), (0.194, 0.247), (0.42, 0.287), (0.616, 0.59), (0.841, 0.538), (1, 0.398)
            )
        r = ry(s * 0.074) @ rx(winkel)
        fuss = np.array([s * 0.104 * m, self.f.sohle + h * m, z])
        punkt = np.array([0, -self.f.sohle, (0.142 if winkel > 0 else -0.046) * m])
        fuss += (ry(s * 0.074) - r) @ punkt
        return fuss, r


def backen(datei, f, name, clip):
    dauer = clip["dauer"]
    zeiten = np.linspace(0, dauer, round(dauer * 30) + 1)
    for t in clip["treffer"]:
        zeiten[np.argmin(abs(zeiten - t))] = t
    if name == "decken_2":
        zeiten = np.sort(np.r_[zeiten, dauer * np.array([0.96599, 0.96601])])
    if name == "erwischt":
        zeiten = np.sort(np.r_[zeiten, 0.35 + FLUG])
    bilder = [Pose(f, name, clip, t) for t in zeiten]
    verschieben = [0, 1, 29, 30] if f.art == "frau" else [0, 1]
    if name == "jonglieren":
        verschieben.extend([31, 32, 33])
    if clip["geraet"] == "sack":
        verschieben.append(37)
    if name == "erwischt":
        for beginn, ziel in [(True, "schleichen_last"), (False, "rennen")]:
            pose = Pose(f, ziel, anschluss(f, ziel), 0)
            for t, b in zip(zeiten, bilder):
                anteil = weich(1 - t / 0.194 if beginn else (t - 0.88) / 0.32)
                if anteil:
                    b.p[1] += anteil * (pose.p[1] - b.p[1])
                    dreh = Rotation.from_matrix(pose.r[:31] @ b.r[:31].transpose(0, 2, 1))
                    b.r[:31] = Rotation.from_rotvec(anteil * dreh.as_rotvec()).as_matrix() @ b.r[:31]
                    if beginn:
                        b.r[37] = rx(-0.065 * sin(0.53) * anteil)
                        for i in [2, 3, 4, 14, 15, 16, 17]:
                            b.p[i] = b.p[f.vater[i]] + b.r[f.vater[i]] @ f.lokal[i]
                        b.p[37] = b.p[17] + b.r[17] @ griff(f, 17)[0]
    if name == "tragen_eimer":
        verschieben.extend([34, 35])
    if name == "decken_2":
        verschieben.append(36)
    animation(datei, f, name, zeiten, bilder, verschieben)


def bauen():
    ZIEL.mkdir(parents=True, exist_ok=True)
    geraete()
    waren()
    tiere()
    datei = leute()
    clips = {}
    figuren = {}
    for art in ("mann", "frau", "kind"):
        f = Figur(datei, art)
        figuren[art] = f
        for name in CLIPS:
            clip = anschluss(f, name)
            if clip:
                clips[art + "_" + name] = clip
                backen(datei, f, name, clip)
    datei.schreiben("leute.glb", lambda pfad: pruefen(pfad, clips, figuren, griff))
    info = dict(
        achsen="Meter, +Y oben, +Z vorwärts, +X links. ort und drehung (xyzw) lokal am Knochen.",
        geraete={
            **ZUSATZ,
            "axt": "+Y Stiel, +Z Schneide",
            "hammer": "+Y Stiel, +Z Bahn",
            "saege": "+Y Griff, +Z Blatt, -Y Zähne",
            "spaten": "+Y Stiel, +Z Blattnormale",
            "hacke": "+Y Stiel, +Z Blatt",
            "angel": "+Y Rute, +Z Krümmung",
            "stamm": "+Z längs, Mitte [-0.015,-0.118,-0.29]",
            "korb": "+X zum zweiten Griff, +Y offen",
            "korb_fisch": "+X zum zweiten Griff, +Y offen",
            "brennholz": "+X längs, +Y oben",
            "brett": "+X längs, +Y oben",
            "schuessel": "+X zur Mitte, +Y offen",
            "kohl": "+X zur Mitte, +Y oben",
            "fisch": "+X Kopf, +Y Rücken",
        },
        clips=clips,
    )
    (ZIEL / "clips.json").write_text(json.dumps(info, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    bauen()
