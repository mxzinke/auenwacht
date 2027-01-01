"""Pose construction in metres. +Z ahead, +X anatomical left."""

import json
from math import acos, atan2, cos, pi, sin, sqrt, tau

import numpy as np
from scipy.spatial.transform import Rotation

from alltag import ball
from arbeit import ARBEIT, HAMMER, SAEGEGANG, SCHIEBER, ZANGE, anbau, kniefuss
from bau import DACH, LEITER, knien, schuh
from dieb import DIEB, FLUG, beute
from folgen import AUCH_KIND, EINMAL, KAMPF, NEU, Folge
from kampf import VOR
from gelenke import E, einheit, griff, hieb, kurve, norm, rahmen, rx, ry, rz, weich
from geraete import AUSLAGE, ZUSATZ, X, Y, Z, geraete
from glb import ZIEL, Figur, animation, leute
from helfen import EIMER, EIMER_STEHT, FREI, HAENGT, LATERNE, eimer, faust, flach
from pruefen import pruefen
from ramme import RAMME
from tracht import grundfarben
from tiere import tiere
from tragen import ARME, LANG, STUETZE, TRAGEN, WECHSEL
from tragen import last as ladung
from waren import waren
from werkstueck import TEILE, werkstueck

# Duration, speed, prop, mounting point, contacts in seconds.
CLIPS = {
    "bahre": (1.18, 0.95),
    "bahre_liegen": (4.39, 0),
    "gehen": (1.04, 1.30),
    "rennen": (0.74, 2.52),
    "axt_warten": (1.9, 0, "axt", "rechts"),
    "gehen_axt": (1.14, 1.16, "axt", "rechts"),
    "faellen": (3.4, 0, "axt", "rechts", [1.14, 2.96]),
    "graben": (3.2, 0, "spaten", "rechts", [0.88]),
    "angeln": (12, 0, "angel", "rechts"),
    "jaeten": (2.8, 0),
    "setzen": (2.8, 0),
    "sitzen": (4, 0),
    "essen": (3.6, 0, "schuessel", "links"),
    "essen_stehen": (3.6, 0, "schuessel", "links"),
    "essen_boden": (3.6, 0, "schuessel", "links"),
    "liegen": (5, 0),
    "frieren": (2.8, 0),
    "krank": (1.6, 0.57),
    "gehen_matt": (1.16, 1.12),
    "stehen_matt": (5.2, 0),
    "stehen": (4.8, 0),
    "reden": (3.9, 0),
    "spielen": (1.6, 0),
}
KIND = {"gehen_matt", "stehen_matt", "gehen", "rennen", "stehen", "sitzen", "liegen", "essen", "essen_stehen", "essen_boden", "spielen"}
# On a bench, on two feet, in the grass: how far the bowl is from where it is on the bench.
ESSEN = {"essen": 0.0, "essen_stehen": 0.27, "essen_boden": -0.4}
# Nothing in the hands, arms hanging.
LOSE = {"stehen", "stehen_2", "gehen", "gehen_matt", "stehen_matt"}
CLIPS.update(NEU)
CLIPS.update(TRAGEN)
KIND.update(AUCH_KIND)


def anschluss(f, name):
    if (name in DIEB or name in RAMME or name == "fiedeln") and f.art != "mann":
        return
    if name not in KIND and f.art == "kind":
        return
    if name in ("huepfen", "fangen", "abschlagen", "aufheben") and f.art != "kind":
        return
    dauer, tempo, *last = CLIPS[name]
    if tempo and name not in ("kind_an_hand", "schlafwandeln", "bahre") and name not in LEITER:
        dauer = round(dauer * {"mann": 1.0, "frau": 0.96, "kind": 0.83}[f.art], 3)
        tempo = round(tempo * {"mann": 1.0, "frau": 0.88, "kind": 0.76}[f.art], 4)
    geraet, hand = last[:2] if last else ("", "")
    treffer = last[2] if len(last) > 2 else []
    h = 10 if hand == "links" else 17
    ort, basis = griff(f, h)
    winkel = {"faellen": -0.41, "axt_warten": -0.41, "gehen_axt": -0.41, "hacken": -1.22, "entasten": -1.22, "graben": 2.22, "haemmern": -1.75, "angeln": -0.97}.get(
        name, 0.0
    )
    winkel = {
        "schmieden": -1.08,
        "brechen": -1.22,
        "brechen_halde": -1.22,
        "eishacken": -1.22,
        "dreschen": -1.22,
        "schustern": -1.5,
        "schmieren": -1.2,
        "naehen": -1.75,
        "gabeln": -1.92,
        "schippen": -2.7,
        "abfuellen": 0.88,
        "trinken": -0.51,
        "sitzen_trinken": -0.51,
        "sicheln": -1.04,
        "fegen": 0.24,
        "ruehren": 0.24,
        "einschiessen": -1.2,
        "ausbacken": -1.2,
        "abschieben": -1.75,
        "gehen_schieber": -1.2,
        "halten_schieber": -1.2,
        "saeen": 0.55,
        "gehen_saat": 0.55,
        "kaufen": 0.39,
        "schlag": -1.39,
        "schlag_2": -1.39,
        "kampf_stehen": -1.26,
        "getroffen": -1.39,
        "getroffen_2": -1.39,
        "stoss": -0.45,
        "schuss": 0.05,
        "bogen_stehen": 0.05,
        "wachgang": -0.68,
        "wache_stehen": -0.24,
        "wachgang_tag": -0.68,
        "gehen_stab": -0.4,
        "fiedeln": 0.2,
        "wache_stehen_tag": -0.24,
        "anstossen": -0.16,
        "verkaufen": 0.24,
        "musizieren": 0.24,
        "tragen_eimer": -0.65,
        "decken": 0.48,
        "decken_2": 0.48,
        "abwehr": -1.39,
        "abwehr_stoss": -1.11,
        "ausweichen": -1.39,
        "schoepfen": 0.53,
        "fang": -0.864,
        "scheren": -0.89,
        "pflastern": HAMMER,
    }.get(name, winkel)
    drehung = rx(winkel) @ basis.T
    if name == "schippen":
        # The fist lies round the shaft in line with the forearm.
        drehung = ry(0.75) @ drehung
    if name in ESSEN:
        drehung = ry(pi) @ ry(-0.37) @ basis.T
    if not geraet:
        ort, drehung = np.zeros(3), E
    clip = dict(
        dauer=dauer,
        schleife=name not in EINMAL and name not in WECHSEL and name != "axt_warten",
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

    if name == "stoss":
        # Slide the rear grip up the shaft to the opponent at 1.35 m.
        clip["ort"] = (ort - drehung.T @ Y * ((0.7435 if f.art == "mann" else 0.6757) + VOR)).tolist()
    if geraet == "krug" and f.art == "kind":
        clip["geraet"] = "kinderkrug"
    if name in TRAGEN:
        clip.update(teil(geraet, "ladung"))
    if geraet == "sack":
        clip.update(teil("sack", "beute"))
    if name == "fang":
        clip.update(zusatz=teil("fisch", "ladung"))
    if name in SCHIEBER:
        clip["zusatz"] = {k: clip[k] for k in ("knochen", "ort", "drehung")} | dict(geraet="teiglinge")
    if name == "schoepfen":
        clip.update(teil("eimer", "ladung"))
    if name == "ausschlagen":
        clip.update(zusatz=teil("korn", "ladung"))
    if name == "abfuellen":
        clip.update(zusatz=teil("bierstrahl", "ladung"))
    if name == "dreschen":
        clip.update(zusatz=teil("flegelholz", "ladung"))
    if name == "gabeln":
        clip.update(zusatz=teil("strohbausch", "ladung"))
    if name == "schippen":
        clip.update(zusatz=teil("schneeklumpen", "ladung"))
    if name == "binden":
        clip.update(zusatz=teil("korn", "ladung"))
    if name == "schmieren":
        clip.update(zusatz=teil("schmiertopf", "ladung"))
    if name == "weben":
        clip.update(zusatz=teil("schiffchen", "ladung"))
    if name in ("naehen", "schustern"):
        clip.update(zusatz=teil("flickzeug" if name == "naehen" else "leistenschuh", "ladung"))
    if name == "naehen":
        clip.update(dritter=teil("faden", "eimer_r"))
    if name == "scheren":
        clip.update(zusatz=teil("scherenblatt", "eimer_r"), dritter=teil("vlies", "ladung"))
    if name == "pflastern":
        clip.update(zusatz=teil("pflasterstein", "ladung"))
    if name == "haemmern":
        ort, basis = griff(f, 10)
        clip.update(
            zusatz=teil("werkbalken", f.namen[0], [0, 0, 0.62]),
            dritter=teil("stemmeisen", "hand_l", ort) | dict(drehung=Rotation.from_matrix(basis).as_quat().tolist()),
        )
    if name in TEILE:
        for i, geraet_teil in enumerate(TEILE[name]):
            feld = "dritter" if i or name in ZANGE else "zusatz"
            clip[feld] = teil(geraet_teil, ("ladung", "eimer_r")[i])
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
    if name in EIMER:
        for feld, i in [("zusatz", 31), ("dritter", 32)][: 1 if name in ("gehen_eimer", "giessen", "lachen_eimer") else 2]:
            clip[feld] = teil("eimer", f.namen[i])
    if name.removesuffix("_tag") in ("wachgang", "wache_stehen", "gehen_stab"):
        clip["ort"] = (ort - drehung.T @ Y * 0.49).tolist()
    if name in KAMPF or name in ZANGE or name in ("wachgang", "wache_stehen", "bogen_stehen", "fiedeln") or name in LATERNE:
        ort, basis = griff(f, 10)
        clip["zusatz"] = dict(
            geraet="zange" if name in ZANGE else {
                "schuss": "bogen",
                "bogen_stehen": "bogen",
                "fiedeln": "fiedel",
                "wachgang": "laterne",
                "wache_stehen": "laterne",
            }.get(name, "laterne" if name in LATERNE else "schild"),
            hand="links",
            knochen=f.art + "_hand_l",
            ort=ort.tolist(),
            drehung=Rotation.from_matrix(basis).as_quat().tolist(),
        )
    return clip


class Pose:
    def __init__(self, f, name, clip, t):
        self.f = f
        self.groesse = {}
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
        sitzen = name in ("essen", "sitzen", "sitzen_trinken", "sitzen_reden", "naehen", "schustern")
        last = name in ARME
        laufen = name in ("rennen", "rennen_last", "fangen")
        schwer = name in LANG
        # The head keeps clear of what lies on the shoulder.
        weicht = 0.2 if schwer else 0
        gewicht = name.endswith("_schwer")
        krank, matt = name == "krank", name.endswith("_matt")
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
            if name in ("gehen", "rennen"):
                # The pelvis vaults over the supporting shoe when walking.
                # At a run it is lowest under load, highest in flight.
                kind = f.art == "kind"
                x = (0.021 if laufen else 0.045) * sin(a - 0.18)
                huefte = -(0.16 if laufen else 0.125) * cos(a + 0.10)
                dreh = (0.237 if laufen else 0.166) * cos(a - 0.23)
                roll = 0.049 * sin(a + 0.48)
                neige = -0.035 * sin(a - 0.29)
                if laufen:
                    y = 0.881 - 0.032 * cos(2 * a - 1.91)
                    beuge = 0.235 + 0.036 * cos(2 * a - 2.34)
                    blick, nick = 0.055 * cos(a - 0.51), 0.105 + 0.045 * cos(2 * a - 2.85)
                else:
                    y = 0.904 - (0.041 if kind else 0.032) * cos(2 * a - 0.62)
                    beuge = 0.077 + 0.017 * cos(2 * a - 1.19)
                    blick, nick = 0.044 * cos(a - 0.48), 0.058 + 0.023 * cos(2 * a - 1.65)
            if schwer:
                x += 0.025
                y += 0.012
                neige, beuge, dreh = -0.122 + 0.019 * sin(a), 0.14 + 0.021 * cos(2 * a - 0.64), dreh * 0.33
                blick, nick = 0.15 + 0.06 * sin(a), 0.17 + 0.045 * cos(2 * a)
            if last:
                y += 0.008
                beuge, dreh = -0.043, dreh * 0.61
            if gewicht:
                x, y = 1.5 * x, y - 0.034 - 0.006 * cos(2 * a - 0.55)
                beuge, roll, dreh = -0.128 + 0.024 * cos(2 * a - 0.6), roll * 1.4, dreh * 0.7
                blick, nick = 0.03 * sin(a), 0.03 + 0.03 * cos(2 * a - 0.8)
            if krank:
                y -= 0.042 + 0.028 * sin(a)
                beuge, neige, nick = 0.39 + 0.07 * sin(a), 0.105, 0.59 + 0.09 * sin(a)
            if matt:
                # Tired and hungry: the head hangs, the back is round, hardly a turn in the shoulders.
                y -= 0.019
                beuge, nick, blick, dreh = 0.215 + 0.022 * cos(2 * a), 0.49 + 0.05 * cos(2 * a - 0.6), 0.05 * sin(a), dreh * 0.5
        if f.art == "kind":
            y -= 0.047
        if name == "faellen":
            # Time since nearest impact, periodic even for uneven blows.
            dt = min(
                ((t - h + clip["dauer"] / 2) % clip["dauer"] - clip["dauer"] / 2 for h in clip["treffer"]),
                key=abs,
            )
            k = 0.91
            # A lighter second wind-up, with constant contact at the target.
            variante = 0.5 + 0.5 * cos(a - 0.52)
            schlag = hieb(
                dt,
                (-0.29 * k, 0.05 * variante),
                (0, 1),
                (0.083 * k, 0.916),
                (0.152 * k, 0.939),
                (0.36 * k, 0.842),
                (0.74 * k, 0.36),
                vor=((-0.85 * k, 0.36),),
            )
            # Load the back leg, then turn the hips over the forward foot.
            breit, versatz = 0.195, 0.16
            x = -0.073 + 0.077 * schlag
            # Low, or a man's height of stump would be left standing.
            y, z = 0.891 - 0.145 * schlag, 0.105 * schlag - 0.081
            # The wind-up goes back over the right shoulder, not only to the side.
            hol = weich((0.34 - schlag) / 0.28)
            dreh = -0.71 + 0.83 * schlag - 0.3 * hol
            huefte = dreh * 0.48
            beuge = 0.125 + 0.54 * schlag
            blick, nick = -0.14, 0.31 + 0.22 * schlag
        if name == "axt_warten":
            # Take the weight back and follow the falling crown with the eyes.
            # It begins with the axe in the notch, where the last stroke has left it.
            frei = weich(t / 0.95)
            breit, versatz = 0.195, 0.16
            x, y, z = -0.034 * frei, 0.746 + 0.129 * frei, 0.024 - 0.085 * frei
            beuge, dreh, huefte = 0.665 - 0.545 * frei, 0.12 - 0.24 * frei, 0.058 - 0.138 * frei
            blick = -0.14 * (1 - frei)
            nick = 0.53 - 0.83 * frei + 0.55 * weich((t - 1.18) / 0.72)
        if name.startswith("halten"):
            y = 0.892 + 0.007 * cos(a)
            if schwer:
                neige, beuge = -0.121 + 0.012 * sin(a), 0.136 + 0.018 * cos(a)
                x += 0.023
            elif gewicht:
                y, beuge = y - 0.026, -0.112 + 0.013 * cos(a)
            else:
                beuge = -0.036
        if name in WECHSEL:
            q = u if name.startswith("heben") else 1 - u
            heben = weich((q - 0.26) / 0.696)
            breit, versatz = 0.217, 0.017
            x, y, z = 0.012 * sin(a), 0.384 + 0.514 * heben, -0.129 * (1 - heben)
            beuge, nick = 1.31 * (1 - heben) + 0.02, 1.22 - 0.92 * heben
            weicht *= heben
            if schwer:
                x = -0.091 + 0.115 * heben
                neige = -0.113 * heben
                beuge += 0.11 * heben
                blick = -0.34 * (1 - heben)
                if name.endswith("schulter"):
                    dreh = -0.48 * (1 - heben)
                    x -= 0.045 * (1 - heben)
                    y -= 0.06 * sin(pi * heben) ** 2
            if name.startswith("ablegen"):
                los = weich((u - 0.861) / 0.139)
                y += 0.072 * los
                beuge -= 0.194 * los
        if name == "graben":
            stich = kurve(u, (0, 0), (0.275, 1), (0.45, 0.87), (0.72, 0.15), (1, 0))
            breit, versatz = 0.17, 0.205
            y, z, beuge, nick = 0.864 - 0.126 * stich, 0.093 * stich, 0.27 + 0.36 * stich, 0.62 + 0.15 * stich
            wurf = kurve(u, (0, 0), (0.408, 0), (0.69, 1), (0.812, 0.74), (1, 0))
            x = -0.067 * stich + 0.068 * wurf
            y -= 0.053 * stich * (1 - stich)
            z -= 0.097 * wurf
            dreh = -0.47 * sin(a) * (0.5 + 0.5 * cos(a)) + 0.255 * wurf
            huefte = 0.36 * dreh
            blick = 0.52 * dreh
        if name == "angeln":
            # Waiting from one leg to the other, a look at the neighbour, a stretch of the back, and once a try whether something bites.
            zug = kurve(u, (0, 0), (0.75, 0), (0.8, 1), (0.86, 0.56), (0.94, 0), (1, 0))
            lehne, ruhe = np.tanh(2 * sin(a - 0.4)), 1 - zug
            seite, reckt = kurve(u, (0, 0), (0.27, 0), (0.33, 1), (0.42, 1), (0.48, 0), (1, 0)), kurve(u, (0, 0), (0.5, 0), (0.58, 1), (0.64, 0.9), (0.72, 0), (1, 0))
            x, roll, huefte = 0.036 * lehne * ruhe, 0.042 * lehne * ruhe, -0.05 * lehne * ruhe
            y -= 0.008 * abs(lehne)
            dreh, neige = 0.05 * sin(a) + 0.1 * seite - 0.22, -0.015 * lehne
            beuge, nick = 0.119 - 0.213 * zug - 0.13 * reckt, 0.31 - 0.23 * zug - 0.12 * seite - 0.2 * reckt
            blick = 0.2 + 0.07 * sin(3 * a) + 0.75 * seite
        if name in ("jaeten", "setzen"):
            breit, versatz = 0.231, 0.054
            y, z, beuge, nick = 0.385 + 0.023 * sin(2 * a), -0.116, 1.30 + 0.106 * sin(2 * a), 1.41
            dreh, blick = 0.18 * cos(a), 0.23 * cos(a)
        if sitzen:
            y, z, beuge, nick = 0.556 + 0.005 * sin(a), -0.063, 0.16 + 0.052 * sin(a), 0.23 + 0.085 * sin(a)
        if name == "essen_stehen":
            beuge, nick, dreh = 0.05 + 0.03 * sin(a), 0.24 + 0.085 * sin(a), 0.05 * sin(a)
        if name == "essen_boden":
            y, z, beuge, nick = 0.128, -0.15, 0.2 + 0.05 * sin(a), 0.2 + 0.085 * sin(a)
            # Men and children cross their legs, a skirt lies over drawn-up knees.
            breit, versatz, huefte = 0.141 if f.art == "frau" else 0.085, 0.0, 0
        if name == "stehen_matt":
            # A sigh once in a while: the chest lifts and sinks, the head shakes a little.
            seufzer = max(0, sin(a - 0.6)) ** 3
            y -= 0.012
            beuge, nick, blick = 0.2 - 0.07 * seufzer, 0.5 - 0.1 * seufzer, 0.13 * sin(a) + 0.04 * sin(4 * a)
        if name == "frieren":
            beuge, nick, neige = 0.25 + 0.019 * sin(11 * a), 0.37 + 0.042 * sin(11 * a), 0.037 * sin(3 * a)
        if name == "reden":
            blick, nick = 0.25 * cos(a), 0.09 + 0.13 * sin(3 * a) + 0.043 * sin(5 * a)
            dreh = 0.14 * cos(a)
        if name == "spielen":
            sprung = max(0, -cos(a))
            y, beuge = 0.86 + 0.24 * sprung - 0.14 * sin(a) ** 6, 0.19 - 0.19 * sprung
        if name in ("liegen", "bahre_liegen"):
            self.p[0] = Y * 0.145 * m + Z * 0.91 * m
            self.r[0] = rx(-pi / 2)
            x, y, z = 0, 0.91, 0
            beuge, blick, nick = 0.021 + 0.014 * sin(a), 0.63, 0.085
            dreh, roll, huefte = -0.08, 0, 0
            if name == "bahre_liegen":
                breit = 0.102
                self.p[0] = Y * 0.126 + Z * 0.865 * m
                blick, nick = 0.28, 0.049
        if name == "bahre":
            x *= 0.56
            y -= 0.043
            beuge = 0.131 + 0.027 * sin(a)
            dreh *= 0.5
            nick = 0.185 + 0.041 * sin(a - 0.21)
        folge = Folge(name, t, u, m) if name in NEU else None
        if folge:
            if not schritt or name in DIEB and name != "rennen_last":
                x, y, z = folge.becken
                if f.art == "kind":
                    y -= 0.047
                huefte, roll, beuge, dreh, neige = folge.rumpf
                blick, nick = folge.kopf
                breit, versatz = folge.stand
                self.r[0] = rx(folge.fall)
                self.p[0] = np.array([0, y, z]) * m - self.r[0] @ (np.array([0, y, z]) * m)
            elif name == "schlafwandeln":
                x += 0.029 * sin(a - 0.31)
                neige = 0.099 * sin(a - 0.69)
                dreh = 0.117 * cos(a)
                beuge = 0.137 + 0.026 * sin(2 * a)
                nick = 0.359 + 0.094 * cos(a - 0.16)
            elif name == "schieben":
                beuge, dreh, nick = 0.215 + 0.012 * sin(2 * a), 0.046 * cos(a), 0.21
            elif name == "reigen":
                # Upright and springy, leaning out against the ribbon.
                y -= 0.022 * cos(2 * a - 0.55)
                beuge, neige, dreh = 0.02 + 0.03 * cos(2 * a), -0.05 + 0.05 * sin(a), 0.2 * cos(a - 0.34)
                blick, nick = 0.3 + 0.16 * sin(a), -0.05 + 0.05 * cos(2 * a - 0.8)
            elif name == "tragen_eimer":
                beuge, dreh, neige = 0.156, 0.048 * cos(a), 0.038 * sin(a)
            elif name in ("gehen_eimer", "gehen_eimer2"):
                neige = -0.095 if name == "gehen_eimer" else 0.02 * sin(a)
                beuge, dreh = 0.1 + 0.014 * cos(2 * a), dreh * 0.45
                nick = 0.13 + 0.024 * cos(2 * a - 0.8)
            elif name.startswith("ramme_tragen"):
                seite = 1 if name.endswith("_2") else -1
                neige = 0.08 * seite
                x -= 0.02 * seite
                y -= 0.076
                beuge, dreh = 0.38 + 0.02 * cos(2 * a), seite * 0.48 + dreh * 0.25
                nick = 0.1 + 0.03 * cos(2 * a - 0.8)
            elif name == "gehen_schieber":
                beuge, nick = 0.12 + 0.012 * cos(2 * a), 0.2 + 0.024 * cos(2 * a - 0.8)
                dreh, huefte = -0.74 + 0.05 * cos(a - 0.34), huefte * 0.5 - 0.2
                blick = -0.05
            elif name == "gehen_laterne":
                beuge, nick, dreh = 0.13 + 0.015 * cos(2 * a), 0.21 + 0.03 * cos(2 * a), dreh * 0.6
                blick = 0.21 * sin(a - 0.3)
            elif name in ("wachgang", "wachgang_tag"):
                blick = 0.247 * sin(a - 0.12)
            elif name == "fangen":
                beuge, dreh, nick = 0.28, 0.18 * cos(a), -0.05 + 0.05 * sin(2 * a)
        self.p[1] = self.p[0] + self.r[0] @ (np.array([x, y, z]) * m)
        self.r[1] = self.r[0] @ ry(huefte) @ rz(roll)
        for i in [2, 3, 4]:
            self.fk(i, ry((dreh - huefte) / 3) @ rx(beuge / 3) @ rz((neige - roll) / 3))
        for i in [5, 6]:
            self.fk(i, rx((nick - beuge) / 2) @ ry((blick - dreh) / 2) @ rz(-neige * 0.36 - weicht / 2))
        if f.art != "kind":
            self.fk(39)
            if name == "verbeugen":
                self.r[39] = self.r[6] @ rx(-0.17 * folge.krempe)
                self.p[39] += self.r[6] @ [0.0, 0.028 * folge.krempe, 0.012 * folge.krempe]
        schuhe = {}
        tanz = name.startswith(("tanzen", "paartanz")) or name == "reigen"
        if schritt or tanz:
            # The hip must be low enough even at the end of double support.
            for s, b in [(1, 21), (-1, 25)]:
                phase = (u + (0 if s == 1 else 0.5)) % 1
                if tanz:
                    ziel, r = self.tanzschritt(s, u, schritt)
                else:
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
            if schritt or tanz:
                ziel, r = schuhe[s]
            else:
                ort = np.array([s * breit, 0, s * versatz])
                if sitzen:
                    ort[2] += 0.405
                if name == "spielen":
                    ort[1] += 0.194 * sprung
                if name == "essen_boden":
                    ort[2] = 0.415 + 0.022 * s if f.art == "frau" else 0.265 + 0.055 * s
                if folge:
                    ort += folge.fuss[s]
                ziel = ort * m + Y * f.sohle
                r = ry(s * 0.12)
                if folge and folge.fall:
                    r = rx(folge.fall) @ ry(s * 0.12)
                    ziel[1] = f.sohle * cos(folge.fall) + m * (0.195 if folge.fall > 0 else 0.082) * abs(
                        sin(folge.fall)
                    )
                if name == "aufrappeln":
                    ziel[1] += 0.036 * m * weich((t - 0.615) / 0.15) * weich((1.028 - t) / 0.185)
                if name in ("liegen", "bahre_liegen"):
                    ziel = self.p[0] + self.r[0] @ (
                        ort * X * m
                        + Y * (0.132 + 0.058 * s) * m
                        - Z * ((0.046 if m == 1 else 0.066) if name == "bahre_liegen" else 0.077) * m
                    )
                    r = self.r[0] @ rz(-s * 0.37) @ rx(0.44)
            pol = self.r[0] @ np.array([s * (0.55 if breit > 0.2 else 0.13), 0.0, 1.0])
            if name in ("weinen", "nickerchen", "aufschrecken", "hinlegen", "hochkommen") or name == "essen_boden" and f.art == "frau":
                _, dy, dz = ziel - self.p[b]
                pol = np.array([0.032 * s, max(0.0, dz), max(0.05, -dy)])
            if name == "essen_boden" and f.art != "frau":
                pol, r = np.array([s * 1.3, 0.42, 0.5]), ry(s * 0.75)
            if name in LEITER:
                ziel, r = schuh(name, u, s, f)
                pol = np.array([s * 1.12, -0.16, 1.0])
            if name in ("scheren", "pflastern"):
                ziel, r, pol = kniefuss(f, b, self.p[b])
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
            if laufen:
                # The knee carries the front and the high heel catches the
                # back of the skirt well above the hem.
                vorn = min(0.78, 0.46 * vorn + 0.54 * max(0, *saum) + 0.076)
                hinten = min(-0.41, hinten, min(saum) - 0.088)
            else:
                vorn = min(1.04, 0.28 * vorn + 0.72 * max(0, *saum) + 0.046)
            hinten = min(hinten, min(saum) - 0.021)
            if name in WECHSEL or name in ("jaeten", "setzen"):
                vorn *= 0.73
            elif sitzen:
                vorn = 0.84
                hinten = min(hinten, -0.28 * (1 - y))
            if name in ("weinen", "nickerchen", "aufschrecken", "essen_boden"):
                unten = weich((0.712 - y) / 0.42)
                vorn += (1.68 - vorn) * unten
                hinten += (1.38 - hinten) * unten
        if name == "weinen" and f.art == "kind":
            vorn, hinten = 1.04, -0.24
        if name in DACH:
            vorn, hinten = -0.55, -0.56
        schwung = E
        if tanz:
            # The hem lags behind the transfer of weight and fans out in a turn.
            takt = a if schritt else 3 * a
            schwung = rz(-0.085 * sin(takt - 0.96)) @ ry(0.11 * cos(takt - 0.6))
            vorn += 0.055
            hinten -= 0.06
        if f.art == "frau" and schritt and not tanz:
            # The panels bridge both legs. Follow the leading knee and
            # trailing heel rather than twisting with the pelvis.
            schwung = self.r[1].T @ self.r[0]
        self.fk(29, schwung @ rx(-vorn - (0.08 if sitzen else 0)))
        self.fk(30, schwung @ rx(-hinten))
        if f.art == "frau":
            if schritt and not tanz:
                links, rechts = self.p[23], self.p[27]
                seite = sin(0.5 * pi * np.clip((links[2] - rechts[2]) / (0.48 * m), -1, 1))
                self.p[29, 0] = 0.059 * seite
                self.p[30, 0] = -0.129 * seite
                self.p[29, 2] += 0.057
                self.p[30, 2] -= 0.184
            # Lift cloth panels where the hem meets the ground.
            delta, j, w = f.saum
            hoehe = ((np.einsum("ijk,ijk->ij", delta, self.r[j][:, :, 1, :]) + self.p[j][:, :, 1]) * w).sum(
                axis=1
            )
            if name not in DACH and name not in LEITER:
                self.p[29:31, 1] += max(0.0, (0.006 - hoehe.min()) / 0.77)
        for s, b in [(1, 8), (-1, 15)]:
            self.fk(b - 1, rx(0.16) @ rz(-s * 0.2) if matt else rz(s * (0.043 + 0.045 * sin(2 * a - 0.75) if schwer and s < 0 else -0.074)))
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
            elif name in FREI:
                ziel = np.array([s * 0.239 + x * 0.75, y - 0.064 + 0.047 * arm**2, 0.033 - 0.216 * arm])
            elif name == "gehen_matt":
                ziel = np.array([s * 0.222 + x * 0.75, y - 0.086 + 0.02 * arm**2, 0.118 - 0.105 * arm])
            elif name == "stehen_matt":
                ziel = np.array([s * 0.216 + x * 0.7, y - 0.088 + 0.01 * seufzer, 0.128 + 0.012 * sin(a + s)])
            elif name == "rennen_last":
                ziel = np.array([s * 0.231, y + 0.166 - 0.086 * arm, 0.159 - 0.266 * arm])
            if f.art == "mann" and name in LOSE:
                # Clear of the skirt of the tunic.
                ziel[0] += s * 0.03
            if name in TRAGEN and s < 0:
                ziel, r = ladung(self, name, u, a, bool(schritt))
                self.p[38], self.r[38] = self.ladung
                ziel = ziel / m
            if last and s > 0:
                ziel, r = (self.p[38] + 0.36 * X + self.los * (0.148 * Y + 0.069 * X)) / m, E
            if schwer and s > 0 and name in WECHSEL:
                ziel = np.array([0.329, 0.396 + 0.411 * heben, 0.424 - 0.246 * heben])
                if name.endswith("schulter"):
                    frei = weich((heben - 0.67) / 0.327)
                    stutz = self.p[38] + self.r[38] @ STUETZE + self.los * (0.089 * X + 0.09 * Y)
                    ziel = stutz / m * (1 - frei) + ziel * frei + 0.196 * Z * sin(pi * frei)
                    r = E
            if name == "faellen":
                # First down to the height of the notch, then round and into it with the edge ahead.
                tief = schlag * (2 - schlag)
                r = ry(-1.35 - 0.5 * hol + 0.976 * schlag) @ rx(1.27 - 0.6 * hol + 0.7 * tief) @ ry(1.47)
                ziel = np.array([-0.294 + 0.24 * schlag, 1.304 + 0.12 * hol - 0.46 * tief, 0.275 - 0.03 * hol + 0.12 * schlag])
                ziel += (1 - m) * (0.5 * (1 - schlag) * X + sin(pi * schlag) * np.array([0.25, 0.0, -0.3]))
                if s > 0:
                    ziel += (r @ Y) * (0.192 - 0.027 * schlag)
            if name in ("gehen_axt", "axt_warten"):
                # The blade faces away from the knees. Both fists stay on the shaft.
                geht = name == "gehen_axt"
                schwung = 0.035 * cos(a) if geht else 0.
                an = 1. if geht else frei
                r = ry(1.35 + schwung) @ rx(1.77) @ ry(-1.91)
                ziel = np.array([-0.19 + schwung, 1.09 + schwung, 0.27])
                if an < 1:
                    # Out of the notch of "faellen", the edge turning over on the way.
                    kerbe = ry(-0.374) @ rx(1.97) @ ry(1.47)
                    r = Rotation.from_rotvec(an * Rotation.from_matrix(r @ kerbe.T).as_rotvec()).as_matrix() @ kerbe
                    ziel = an * ziel + (1 - an) * np.array([-0.054, 0.844, 0.395])
                if s > 0:
                    ziel += (r @ Y) * (0.18 * an + 0.165 * (1 - an))
            if name == "graben":
                r = ry(dreh) @ rx(2.62 + 0.31 * stich - 0.39 * wurf)
                ziel = np.array(
                    [
                        -0.145 + 0.167 * wurf,
                        1.376 - 0.151 * stich - 0.067 * wurf,
                        0.369 + 0.181 * stich - 0.094 * wurf,
                    ]
                )
                # Both fists below the breast, or the handle would go through the face that bends over it.
                ziel += (r @ Y) * (0.21 - 0.12 * wurf) - 0.08 * Z - 0.08 * stich * X
                if s > 0:
                    ziel += (r @ Y) * (0.18 * m)
            if name == "angeln":
                r = ry(2.2 * (1 - m)) @ rx(1.16 - 0.91 * zug + 0.03 * sin(4 * a) - 0.05 * reckt)
                ziel = np.array([-0.2 + 0.65 * (1 - m) + 0.7 * x, 1.053 + 0.2 * zug + 0.02 * reckt, 0.36 + 0.15 * (1 - m) + 0.05 * zug - 0.05 * reckt - 0.02 * seite])
                # Both fists around the rod, the left one further up.
                if s > 0:
                    ziel += (r @ Y) * (0.19 * m)
            if name in ("jaeten", "setzen"):
                ziel = np.array(
                    [
                        s * (0.17 + 0.065 * max(0.0, sin(2 * a + s)) ** 2),
                        0.103 + 0.149 * (1 + sin(2 * a + s)),
                        0.486 + 0.035 * cos(a),
                    ]
                )
            if sitzen:
                ziel = np.array(
                    [
                        s * (0.158 + 0.027 * sin(a + s)),
                        0.667 + 0.024 * cos(a + s),
                        0.267 + 0.039 * s + 0.022 * sin(a + s),
                    ]
                )
            if name in ESSEN:
                bissen = kurve(u, (0, 0), (0.14, 0), (0.39, 1), (0.53, 0.97), (0.81, 0), (1, 0))
                ziel = (
                    np.array([0.082, 0.877 + 0.032 * sin(a), 0.39])
                    if s > 0
                    else np.array(
                        [
                            -0.088 + 0.036 * bissen,
                            0.92 + 0.28 * bissen + 0.028 * sin(a),
                            0.354 - 0.129 * bissen,
                        ]
                    )
                )
                ziel[1] += ESSEN[name]
                if s > 0:
                    r = ry(pi)
            if name == "frieren":
                a = tau * u + 0.106 * sin(3 * tau * u) + 0.087 * sin(tau * u)
                reib = 0.59 + 0.37 * cos(a + 0.61) + 0.16 * sin(2 * a)
                ziel = np.array(
                    [
                        -s * (0.049 + 0.047 * reib * cos(8 * a)),
                        1.134 + 0.049 * s + 0.016 * reib * sin(8 * a) + 0.057 * sin(a - 0.75),
                        0.231 + 0.014 * reib * cos(8 * a),
                    ]
                )
            if name == "reden":
                ziel = np.array(
                    [
                        s * (0.223 + 0.084 * cos(2 * a + s) + 0.049 * sin(a)),
                        1.006 + 0.184 * sin((2 if s < 0 else 1) * a + s) + 0.055 * cos(3 * a),
                        0.373 + 0.055 * sin(3 * a),
                    ]
                )
            if name == "spielen":
                ziel = np.array(
                    [
                        s * (0.33 + 0.112 * sprung + 0.049 * sin(a + s * 0.68)),
                        y + 0.23 + (0.39 + s * 0.14) * sprung + 0.077 * s * sin(a),
                        0.162 + 0.093 * s * sin(a - 0.49 * s) + 0.087 * sprung * (1 + s),
                    ]
                )
            if name in ("liegen", "bahre_liegen"):
                ziel = np.array([s * (0.295 + 0.091 * s), 1.059 + 0.232 * s, -0.017 + 0.064 * s])
            if name == "bahre_liegen":
                ziel = np.array([0.123, 1.109, 0.164 + 0.008 * cos(a)] if s > 0 else [-0.239, 0.861, 0.035])
            if name == "bahre":
                ziel = np.array([s * 0.35, 0.8, 0]) / m
                r = E
            if folge and s in folge.hand:
                ziel, r = folge.hand[s]
            ziel = self.p[0] + self.r[0] @ (ziel * m)
            if name == "aufrappeln":
                an = folge.stemmen if s > 0 else 0.43 * folge.stemmen
                ziel = (1 - an) * ziel + an * m * np.array([s * 0.329, 0.214 if m == 1 else 0.193, -0.724])
            if name in ESSEN and s < 0:
                mund = self.p[6] + self.r[6] @ np.array([-0.012, -0.012, 0.133 if f.art != "kind" else 0.112])
                ziel += (mund - ziel) * bissen**3
                self.bissen = bissen
            if folge and s in getattr(folge, "gesicht", {}):
                anteil, punkt = folge.gesicht[s]
                ziel = ziel * (1 - anteil) + (self.p[6] + self.r[6] @ (np.array(punkt) * m)) * anteil
                ziel += np.array([s * 0.128, 0.0, 0.27]) * sin(pi * anteil) * m
            if folge and s in getattr(folge, "boden", {}):
                anteil, punkt = folge.boden[s]
                ziel = ziel * (1 - anteil) + np.array(punkt) * m * anteil
            self.offen = getattr(folge, "offen", 0.0)
            self.hin, self.fest = getattr(folge, "hin", 0.0), getattr(folge, "fest", 0.0)
            self.frei = getattr(folge, "frei", 0.0)
            if name in ("eimer_ab", "eimer_auf"):
                self.los = folge.los
            if name in ("gehen", "rennen"):
                ziel, self.ellenbogen = self.pendeln(b, s, a, laufen)
            self.arm(b, s, ziel, r, clip)
        if name == "kneten":
            self.teig = folge.teig
        if name in ARBEIT:
            anbau(self, clip, folge, name, t, u)
        eimer(self, f, name, clip, folge, u)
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
            elif name == "einsacken":
                self.p[37], self.r[37] = folge.sack
                self.groesse[37] = np.array([0.55 + 0.45 * folge.voll, 0.55 + 0.45 * folge.voll, folge.voll])
            else:
                self.p[37] = self.p[17] + self.r[17] @ griff(f, 17)[0]
                self.r[37] = rx(0.065 * sin(a - 0.53)) if name in ("schleichen_last", "rennen_last") else E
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
                if "zusatz" in clip and self.name not in (
                    "hacken",
                    "graben",
                    "sicheln",
                    "saeen",
                    "jaeten",
                    "setzen",
                    "dreschen",
                    "gabeln",
                    "schippen",
                    "gehen_saat",
                ):
                    hand = r @ basis.T
                elif self.name == "musizieren":
                    hand = r @ rx(0.14) @ basis.T
                elif self.name in ("fegen", "ruehren", "tragen_eimer", "dreschen", "gabeln", "schippen"):
                    hand = rahmen(ziel - self.p[b], Y) @ basis.T
                elif self.name in SAEGEGANG:
                    hand = r @ basis.T
                elif clip["geraet"] in ("axt", "spitzhacke", "spaten", "angel"):
                    hand = rahmen(ziel - self.p[b], Y) @ basis.T
                else:
                    hand = rx(0.93 if self.name in ("heben", "ablegen") else 0.0) @ basis.T
            if self.name == "jonglieren":
                hand = rahmen(ziel - self.p[b], Y) @ basis.T
            if not clip["geraet"]:
                hand = r @ basis.T
            if self.name == "laeuten":
                # The fist lies in line with the forearm, half way between it and the rope.
                self.ik(b, ziel, np.array([s * 0.82, -1.0, -0.45]))
                hand = rahmen(einheit(ziel - self.p[b + 1]) + r[:, 2] * 0.5, Y) @ basis.T
            if (
                self.name.startswith("paartanz")
                or self.name == "schoepfen"
                or self.name == "sicheln" and s > 0
                or self.name in ("fang", "scheren")
                and s > 0
            ):
                self.ik(b, ziel, np.array([s * 0.82, -1.0, -0.45]))
                hand = rahmen(ziel - self.p[b + 1], Y) @ basis.T
            if self.name in ("bahre", "bahre_heben") or self.name in EIMER - EIMER_STEHT:
                hand = faust(self.name, s) @ basis.T
            if self.name in ARME:
                hand = rx(0.93 if self.name in WECHSEL else 0.0) @ basis.T
            if self.name in LANG and s > 0:
                self.ik(b, ziel, np.array([1.0, -0.74, -0.31]))
                hand = rahmen(ziel - self.p[b + 1], Y) @ basis.T
            if self.name in LANG and s < 0:
                self.ik(b, ziel, np.array([-1.0, -0.66 + 0.48 * self.hoch, -0.14]))
                oben = weich((self.hoch - 0.69) / 0.298)
                achse = einheit(ziel - self.p[b + 1]) * (1 - oben) + oben * (
                    r @ np.array([0.574, 0.78, 0.316])
                )
                hand = rahmen(achse, (1 - oben) * X - oben * Z) @ basis.T
            if self.name in LEITER:
                hand = rahmen(np.array([0.0, 0.61 * (ziel[1] - self.p[b, 1]), 0.41]), s * X) @ basis.T
            if self.name in DIEB:
                self.ik(b, ziel, np.array([-0.65, -0.88, -1.0]))
                hand = rahmen(ziel - self.p[b + 1], -X) @ basis.T
            if self.name in SCHIEBER and s > 0:
                # The front hand carries the pole from below.
                self.ik(b, ziel, np.array([1.0, -0.9, -0.3]))
                hand = rahmen(ziel - self.p[b + 1], r[:, 1]) @ basis.T
            if self.name == "decken_2" and s > 0:
                self.ik(b, ziel, np.array([1.0, -0.51, -1.0]))
                hand = rahmen(ziel - self.p[b + 1], Y) @ basis.T
            if self.name == "kind_an_hand":
                hand = ry(0.63 * s) @ rx(1.07 if s > 0 else -0.28) @ basis.T
            ende = ziel - hand @ ort
            pol = np.array([s * 0.82, -1.0, -0.45])
            if self.name in ("bahre", "bahre_heben") or self.name in EIMER - EIMER_STEHT:
                pol = np.array([0.54 * s, -0.69, -1.23])
            if self.name == "decken_2" and s > 0:
                pol = np.array([1.0, -0.51, -1.0])
            if self.name in DIEB:
                pol = np.array([-0.65, -0.88, -1.0])
            if self.name in ("faellen", "fegen", "ruehren", "dreschen", "gabeln", "schippen") and s > 0:
                pol = np.array([1.36 if self.name == "faellen" else 1.13, -1.0, -0.45])
            if (self.name in KAMPF or self.name == "bogen_stehen") and s < 0:
                pol = np.array([-1.0, -0.64, -1.56])
            if self.name == "graben":
                pol = np.array([s * 0.5, -1.4, -0.36])
            if self.name in LANG and s > 0:
                pol = np.array([1.0, -0.74, -0.31])
            if self.name in LANG and s < 0:
                pol = np.array([-1.0, -0.66 + 0.48 * self.hoch, -0.14])
        else:
            ende = ziel
            pol = self.r[0] @ np.array([s * 0.37, -0.49, -1.0])
            if self.name in NEU and self.name not in FREI and self.name not in HAENGT:
                pol = self.r[0] @ np.array([s * 0.87, -0.86, -0.55])
            if self.name == "umarmen_paar":
                pol = np.array([s * 1.3, -0.5 - 0.3 * (s > 0), -0.3 + 0.35 * self.hin])
            if self.name in ("aufschrecken", "nickerchen"):
                pol = np.array([s * 1.04, -0.82, -0.19])
            if self.name in ("hinlegen", "hochkommen"):
                pol = self.r[0] @ np.array([s * 1.3, -0.1, -0.35])
            if self.name == "suchen":
                pol = self.r[4] @ np.array([s * 1.26, -0.77, -0.32])
            if self.name.startswith("sturz") or self.name == "aufrappeln":
                pol = self.r[0] @ np.array([s * 1.17, -1.23, -0.17])
                if s < 0 and self.name in ("sturz_2", "aufrappeln"):
                    pol += (-X * 0.94 + Y * 0.23) * max(0, self.r[0, 1, 2])
                if s > 0 and self.name == "aufrappeln":
                    pol += (X * 0.31 + Y * 1.72 - Z * 0.28) * weich((self.zeit - 0.1) / 0.166)
            if self.name in ESSEN or self.name in ("reden", "frieren", "spielen", "angeln"):
                pol = np.array([s * 0.86, -1.0, -0.31])
            if self.name in ("gehen", "rennen"):
                pol = self.ellenbogen
        if self.name in RAMME or self.name == "haspeln":
            # The fist follows the forearm along the swing.
            pol = np.array([s * 1.1, -0.7, -0.6])
            for _ in range(6):
                self.ik(b, ende, pol)
                hand = rahmen(self.p[h] - self.p[b + 1], Z - s * 0.6 * X) @ basis.T
                ende = ziel - hand @ ort
        if self.name == "kurbeln":
            # The bar lies across: thumbs inwards, the fists follow the forearms round.
            pol = np.array([s * 1.2, -0.9, -0.5])
            for _ in range(6):
                self.ik(b, ende, pol)
                hand = rahmen(self.p[h] - self.p[b + 1], -s * X) @ basis.T
                ende = ziel - hand @ ort
        self.ik(b, ende, pol)
        if r is None:
            hand = self.r[h - 1]
            if self.name in LOSE:
                hand = self.r[0] @ rz(s * 0.16) @ self.r[0].T @ hand
            if self.name in ESSEN and s < 0:
                # The wrist bends, the fingertips meet the lips.
                an = weich(self.bissen / 0.62)
                zu = self.r[6] @ einheit(np.array([0.3, 0.42, -0.86]))
                for _ in range(8):
                    hand = self.r[h - 1]
                    lang = (hand @ basis)[:, 2]
                    knick = min(1.0, 0.95 / max(1e-6, acos(max(-1.0, min(1.0, lang @ zu)))))
                    richtung = einheit(lang * (1 - an * knick) + zu * an * knick)
                    hand = rahmen(richtung, (hand @ basis)[:, 1]) @ basis.T
                    self.ik(b, ziel - (hand @ ort + richtung * 0.075 * self.m) * an, pol)
            if self.name == "umarmen_paar":
                an = flach(s, self.m) @ basis.T
                hand = Rotation.from_rotvec(self.fest * Rotation.from_matrix(an @ hand.T).as_rotvec()).as_matrix() @ hand
            if self.name == "bahre_liegen":
                richtung = [-1.0, 0.092, 0.241] if s > 0 else [-0.123, -0.42, 1.0]
                hand = rahmen(np.array(richtung), Z if s > 0 else X) @ basis.T
            if self.name == "aufrappeln" and s > 0:
                q = weich((self.zeit - 0.211) / 0.143) * weich((0.82 - self.zeit) / 0.178)
                an = rahmen(np.array([0.23, -0.88, 0.117]), X) @ basis.T
                hand = (
                    Rotation.from_rotvec(q * Rotation.from_matrix(an @ hand.T).as_rotvec()).as_matrix() @ hand
                )
            if self.name == "winken" and s < 0:
                hand = rz(0.429 * sin(3 * 6.283185 * self.zeit / clip["dauer"] - 1.071)) @ hand
        elif norm(self.p[h] + hand @ ort - ziel) > 0.02:
            raise ValueError(
                f"{self.f.art}_{self.name} {s}: Griffziel außerhalb der Reichweite {norm(self.p[h] + hand @ ort - ziel):.4f}"
            )
        self.r[h] = hand
        curl = 1.4 if r is not None else 0.49
        if self.name in WECHSEL and r is not None:
            curl -= self.los * 1.173
        if self.name == "hacken" and s > 0:
            curl -= self.frei * 0.62
        if self.name == "erwischt":
            curl = 0.156 if s > 0 else 1.4 - 1.244 * weich((self.zeit - 0.251) / 0.221)
        if self.name == "einsacken" and s < 0:
            curl -= 0.8 * self.offen
        if self.name in ("stehen", "stehen_2", "gehen", "rennen", "gehen_matt", "stehen_matt"):
            curl = 0.36 if self.name != "rennen" else 0.86
        if self.name in FREI | HAENGT and r is None:
            curl = 0.36
        if self.name in ("eimer_ab", "eimer_auf"):
            curl -= 1.1 * self.los
        if self.name.startswith("umbetten") or self.name == "umarmen_paar":
            curl = 0.62 if self.name != "umarmen_paar" else 0.3
        if self.name in ("giessen", "lachen_eimer") and s < 0:
            curl = 1.3
        if self.name.startswith("paartanz"):
            curl = 0.82
        if self.name in ("jonglieren", "verkaufen"):
            curl = 0.56
        if self.name == "fiedeln" and s > 0:
            curl = 1.05 + 0.2 * sin(7 * tau * self.zeit / clip["dauer"])
        if self.name == "musizieren":
            curl += 0.026 * (1 + sin((9 + s) * tau * self.zeit / clip["dauer"]))
        if self.name == "sicheln" and s > 0:
            curl = 0.22 + 1.1 * weich((self.zeit - 0.41) / 0.17) * weich((1.71 - self.zeit) / 0.13)
        if self.name == "saeen" and s < 0:
            curl = 0.22 + 0.93 * weich((1.015 - self.zeit) / 0.2)
            curl += 0.93 * weich((self.zeit - 1.7) / 0.37)
        if self.name == "gehen_saat" and s < 0:
            u = self.zeit / clip["dauer"]
            curl = 0.22 + 0.93 * weich((0.49 - u) / 0.1) + 0.93 * weich((u - 0.82) / 0.18)
        if self.name in ("jaeten", "setzen"):
            curl = 0.62 + 0.54 * cos(2 * tau * self.zeit / clip["dauer"] + s)
        if self.name in ("klopfen", "trauern"):
            curl = 1.23
        if self.name in ("winken", "fangen", "tanzen", "tanzen_2", "sturz", "sturz_2", "aufrappeln"):
            curl = 0.16
        if self.name == "winken":
            curl = -0.08
        self.fk(h + 1, basis @ ry(-s * curl) @ basis.T)
        self.fk(h + 2, basis @ ry(-s * curl * (1.25 - 0.33 * weich((curl - 0.5) / 0.7))) @ basis.T)
        # Round a shaft the thumb closes across, at rest it lies along the index finger.
        an = weich((curl - 0.16) / 0.2)
        daumen = ry(s * 0.35) @ rx(0.95) if r is not None else rx(0.16 + 0.19 * an) @ ry(s * (0.2 + 0.36 * an))
        self.fk(h + 3, basis @ daumen @ basis.T)

    def tanzschritt(self, s, u, weg):
        # The next foothold is on the same circle. Undo the body's arc about
        # the partner or pole, including the yaw of the whole sole.
        q = (u if weg else 3 * u) + (0.5 if s < 0 else 0)
        phase = q % 1
        flug = max(0., (phase - 0.54) / 0.46)
        hoch = sin(pi * flug) ** 2
        weiter = weich((flug - 0.12) / 0.76)
        if weg:
            mitte, bogen = 2.3 * X, weg / 2.3
        elif self.name.startswith("paar"):
            mitte, bogen = 0.425 * Z, tau / 9
        else:
            mitte, bogen = 0 * X, 0
        winkel = bogen * (0.27 - phase + weiter)
        p = self.m * (s * (0.106 if weg else 0.139) * X + s * 0.033 * Z)
        if not bogen:
            # Three different landings: out to the side, forward, then close.
            k = int(q) + (1 if self.name.endswith("_2") else 0)
            def tritt(n):
                return [s * 0.055 * X, 0.115 * Z, -0.048 * Z][n % 3]
            p += self.m * ((1 - weiter) * tritt(k) + weiter * tritt(k + 1))
        p = mitte + ry(winkel) @ (p - mitte)
        p += Y * self.f.sohle + self.m * hoch * (0.096 * Y + (0 if weg else 0.084) * Z)
        return p, ry(winkel + s * 0.105) @ rx(0.21 * hoch * cos(pi * flug))

    def pendeln(self, b, s, a, laufen):
        # Swing about the shoulder. The forearm follows a little later and
        # folds towards the chest on the forward swing.
        kind = self.f.art == "kind"
        vor = -s * cos(a - 0.29)
        nach = -s * cos(a - 0.56)
        if laufen:
            oben = -0.34 + (0.78 if kind else 0.71) * vor
            beugung = 1.55 + 0.18 * nach
            aus, ein = 0.23, -0.32 - 0.16 * vor
        else:
            oben = -0.13 + (0.45 if kind else 0.35) * vor
            beugung = (0.44 if kind else 0.34) + 0.15 * nach
            aus, ein = 0.20, 0.075 - 0.065 * vor

        def richtung(w, seite):
            return np.array([s * sin(seite), -cos(w) * cos(seite), sin(w) * cos(seite)])

        arm = richtung(oben, aus)
        unterarm = richtung(oben + beugung, ein)
        ziel = self.p[b] + norm(self.f.lokal[b + 1]) * arm + norm(self.f.lokal[b + 2]) * unterarm
        return ziel, arm

    def schritt(self, s, u, weg, laufen, krank):
        stand = 0.36 if laufen else 0.59
        m = self.m
        t = max(0, (u - stand) / (1 - stand))
        z = weg * (stand * 0.5 - u + weich(t))
        if laufen:
            # Push off behind the hips, fold the heel up early, then
            # reach down and back under the body to take the weight.
            z -= weg * kurve(u, (0, 0.049), (stand, 0.049), (0.65, 0.012), (0.90, 0.062), (1, 0.049))
            h = kurve(u, (0, 0), (stand, 0), (0.60, 0.206), (0.86, 0.106), (1, 0))
            winkel = kurve(u, (0, -0.11), (0.094, 0), (stand - 0.126, 0),
                           (stand, 0.58), (0.49, 0.96), (0.83, -0.04), (0.95, -0.17), (1, -0.11))
        else:
            # Heel, flat sole, ball. Flex early, then bring the toes past
            # the other ankle nearly level and clear the heel for landing.
            h = kurve(u, (0, 0), (stand, 0), (0.692, 0.048), (0.801, 0.023), (0.908, 0.037), (1, 0))
            winkel = kurve(u, (0, -0.22), (0.094, 0), (stand - 0.126, 0),
                           (stand, 0.51), (0.674, 0.83), (0.815, 0.012), (0.962, -0.29), (1, -0.22))
            if krank or self.name == "gehen_matt":
                winkel *= 0.68
                h *= 0.83
        if self.name in DIEB and not laufen:
            h = 0.122 * sin(pi * t) ** 2
            winkel = kurve(
                u, (0, 0.398), (0.194, 0.247), (0.42, 0.287), (0.616, 0.59), (0.841, 0.538), (1, 0.398)
            )
        r = ry(s * 0.074) @ rx(winkel)
        # Swing the shoe in towards the line of travel under a long skirt.
        spur = 0.104 * m - (0.042 * sin(pi * t) ** 2 if self.f.art == "frau" else 0)
        fuss = np.array([s * spur, self.f.sohle + h * m, z])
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
    if f.art != "kind":
        verschieben.append(39)
    if name in TRAGEN:
        verschieben.append(38)
    if name in ARBEIT:
        verschieben.extend([34, 35, 38])
    if name in EIMER:
        verschieben.extend([31, 32])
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
    if name == "aufrappeln":
        for beginn, ziel in [(True, "sturz_2"), (False, "krank")]:
            pose = Pose(f, ziel, anschluss(f, ziel), 1.1 if beginn else 0.0)
            for t, b in zip(zeiten, bilder):
                q = weich(1 - t / 0.157 if beginn else (t - 1.241) / 0.459)
                if q:
                    schuhe = b.p[[23, 27]].copy()
                    stiefel = b.r[[23, 27]].copy()
                    b.p += (pose.p - b.p) * q
                    r = Rotation.from_matrix(pose.r @ b.r.transpose(0, 2, 1))
                    b.r = Rotation.from_rotvec(q * r.as_rotvec()).as_matrix() @ b.r
                    if not beginn and q < 1:
                        for i, bein in enumerate([21, 25]):
                            # Place the leading foot before the trailing heel lifts.
                            w = weich(2 * q - i)
                            b.fk(bein)
                            punkt = (1 - w) * schuhe[i] + w * pose.p[bein + 2] + Y * 0.053 * sin(pi * w)
                            b.ik(bein, punkt, np.array([0.13 if i == 0 else -0.13, 0, 1]), True)
                            dr = Rotation.from_matrix(pose.r[bein + 2] @ stiefel[i].T)
                            b.r[bein + 2] = Rotation.from_rotvec(w * dr.as_rotvec()).as_matrix() @ stiefel[i]
    if name in TEILE:
        werkstueck(f, name, clip, zeiten, bilder)
        verschieben.extend(bilder[0].groesse)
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
            **AUSLAGE,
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
            "fisch": "+X Kopf, +Y Rücken",
        },
        clips=clips,
        farben=grundfarben(),
    )
    (ZIEL / "clips.json").write_text(json.dumps(info, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    bauen()
