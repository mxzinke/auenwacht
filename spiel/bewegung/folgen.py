"""Work, village life and combat. Normalized targets unless divided by m."""

from math import cos, pi, sin, tau

import numpy as np

from alltag import ALLTAG, leben
from anliegen import ANLIEGEN, anliegen
from arbeit import ARBEIT, TISCH, arbeit
from bau import DACH, LEITER, bauen
from dieb import DIEB, DIEB_EINMAL, dieb
from gelenke import E, hieb, kurve, rx, ry, rz, weich
from helfen import HELFEN, HELFEN_EINMAL, helfen
from kampf import KAMPF, aufrappeln, gefecht, sturz
from ramme import RAMME, RAMME_EINMAL, rammen

NEU = {
    **ALLTAG,
    **ANLIEGEN,
    **HELFEN,
    **LEITER,
    **DIEB,
    **DACH,
    **RAMME,
    "kneten": (2.6, 0, "", "", [0.65, 1.95]),
    "schmieden": (2.8, 0, "schmiedehammer", "rechts", [0.69, 1.58, 2.52]),
    "winken": (2.45, 0),
    "paartanz": (2.4, 0),
    "paartanz_2": (2.4, 0),
    "tanzen": (2.4, 0),
    "tanzen_2": (2.4, 0),
    "reden_2": (4.62, 0),
    "stehen_2": (6.7, 0),
    "warten": (4.6, 0),
    "schieben": (1.25, 0.84),
    "fuehren": (1.18, 1.04, "knoten", "rechts"),
    "reigen": (1.04, 0.95),
    "reigen_steht": (2.6, 0),
    **ARBEIT,
    "trinken": (3.21, 0, "krug", "rechts", [1.34, 1.81]),
    "saeen": (2.07, 0, "saattuch", "links", [1.01]),
    "sicheln": (2.2, 0, "sichel", "rechts", [0.9]),
    "fegen": (2.86, 0, "besen", "arme", [0.74, 2.067]),
    "trauern": (4.5, 0, "", "", [2.17]),
    "jubeln": (2.39, 0, "", "", [0.745, 1.46]),
    "klopfen": (2.02, 0, "", "", [0.49, 0.81, 1.24]),
    "rufen": (2.64, 0, "", "", [1.15, 1.66]),
    "kaufen": (3.37, 0, "muenze", "rechts", [2.38]),
    "huepfen": (1.22, 0),
    "fangen": (0.81, 2.23),
    "abschlagen": (1.0, 0, "", "", [0.42]),
    "kippen": (1.2, 0, "", "", [0.5]),
    "kampf_stehen": (2.65, 0, "schwert", "rechts"),
    "schlag": (1.5, 0, "schwert", "rechts", [0.55]),
    "schlag_2": (1.5, 0, "schwert", "rechts", [0.55]),
    "abwehr_stoss": (1.5, 0, "schwert", "rechts", [0.55]),
    "ausweichen": (1.5, 0, "schwert", "rechts", [0.55]),
    "aufrappeln": (1.7, 0),
    "abwehr": (1.5, 0, "schwert", "rechts", [0.55]),
    "getroffen": (1.26, 0, "schwert", "rechts", [0.55]),
    "getroffen_2": (1.26, 0, "schwert", "rechts", [0.55]),
    "schuss": (2.4, 0, "pfeil", "rechts", [1.51]),
    "stoss": (1.5, 0, "spiess", "rechts", [0.55]),
    "sturz": (1.1, 0),
    "sturz_2": (1.1, 0),
}

AUCH_KIND = {
    "bestaunen",
    "singen",
    "ohren_zu",
    "weinen",
    "umarmen",
    "kind_an_hand",
    "strecken",
    "hinsetzen",
    "aufstehen",
    "trinken",
    "trauern",
    "jubeln",
    "klopfen",
    "rufen",
    "kaufen",
    "winken",
    "tanzen",
    "tanzen_2",
    "reigen",
    "reigen_steht",
    "reden",
    "reden_2",
    "lachen",
    "zeigen",
    "suchen",
    "frieren",
    "stehen_2",
    "huepfen",
    "fangen",
    "abschlagen",
    "schlittern",
    "lachen",
    "zeigen",
    "suchen",
    "frieren",
    "reden",
    "krank",
    "aufheben",
    "aufschrecken",
    "neigen",
}
EINMAL = KAMPF - {"kampf_stehen"} | HELFEN_EINMAL | DIEB_EINMAL | RAMME_EINMAL | {
    "verbeugen",
    "neigen",
    "knicks",
    "staunen",
    "bestaunen",
    "aufschrecken",
    "abschlagen",
    "kippen",
    "umarmen",
    "fang",
    "binden",
    "lachen",
    "heben",
    "ablegen",
    "aufheben",
    "aufstehen",
    "hinsetzen",
    "sturz",
    "sturz_2",
    "aufrappeln",
}


class Folge:
    def __init__(self, name, t, u, m):
        a = tau * u
        self.fall = 0.0
        self.hand = {}
        self.fuss = {s: np.zeros(3) for s in (-1, 1)}
        self.stand = 0.134, 0.056
        x, y, z = 0.026 * sin(a), 0.902 + 0.008 * cos(a), 0
        huefte, roll, beuge, dreh, neige = 0.04 * sin(a), 0.032 * sin(a), 0.054, -0.09 * sin(a), 0
        blick, nick = 0.11 * cos(a), 0.08 + 0.041 * sin(2 * a)

        def hand(s, x, y, z, r=None):
            self.hand[s] = (np.array([x, y, z]), r)

        if name in ANLIEGEN:
            return anliegen(self, name, t, u, m, hand)
        if name in HELFEN:
            return helfen(self, name, t, u, m, hand)
        if name in DIEB:
            dieb(self, name, t, u, hand)
            return
        if name in RAMME:
            return rammen(self, name, u, m, hand)
        if name in LEITER or name in DACH:
            bauen(self, name, t, u, m, hand)
            return
        if name == "bogen_stehen":
            gefecht(self, "schuss", 0.0, 0.0, m, hand)
            self.kopf = (-0.098 + 0.211 * sin(a), 0.204 + 0.051 * sin(2 * a))
            for s in (-1, 1):
                self.hand[s][0][1] += 0.009 * (1 - cos(a))
            return
        if name in ALLTAG:
            return leben(self, name, t, u, m, hand)
        if name == "kneten":
            # Down and away with the weight of the back, fold it over, once more. One hand leads a little.
            v = (2 * u) % 1
            druck = kurve(v, (0, 0), (0.2, 0.06), (0.48, 1), (0.6, 0.94), (0.86, 0), (1, 0))
            hebt = kurve(v, (0, 0.3), (0.12, 0), (0.6, 0), (0.78, 1), (1, 0.3))
            links = sin(a)
            y, z, beuge = 0.885 - 0.045 * druck, 0.01 + 0.085 * druck, 0.3 + 0.27 * druck
            x, roll = 0.018 * links, 0.02 * links
            nick, dreh = 0.66 + 0.1 * druck, 0.09 * links * druck
            self.teig = druck, hebt, links
            for s in (-1, 1):
                fuehrt = 0.02 * s * links
                hand(
                    s,
                    (s * (0.068 - 0.012 * druck) + 0.012 * links) / m,
                    (TISCH + 0.128 - 0.058 * druck + 0.055 * hebt) / m,
                    (0.405 + (0.15 + fuehrt) * druck - 0.02 * hebt) / m,
                )
        elif name == "schmieden":
            dt = min(((t - h + 1.4) % 2.8 - 1.4 for h in NEU[name][4]), key=abs)
            schlag = hieb(
                dt,
                (-0.2, 0.05 + 0.047 * sin(a)),
                (0, 1),
                (0.072, 0.87),
                (0.153, 0.92),
                (0.405, 0.22),
                vor=((-0.405, 0.22),),
            )
            x, y, z = -0.018 + 0.046 * schlag, 0.845 - 0.065 * schlag, 0.145 + 0.102 * schlag
            huefte, beuge, dreh = 0.07 * schlag, 0.264 + 0.33 * schlag, -0.29 + 0.51 * schlag
            self.stand = 0.164, 0.127
            blick, nick = -0.08, 0.56 + 0.11 * schlag
            hand(
                -1,
                -0.31 + 0.226 * schlag,
                1.485 * (1 - schlag) + 0.885 / m * schlag + 0.031 / m * schlag**8,
                0.474 * (1 - schlag) + 0.58 / m * schlag,
                rz(0.2 * (1 - schlag)) @ rx(-0.46 + 2.031 * schlag),
            )
            hand(1, 0.228, 0.827 / m, 0.573 / m, ry(-0.35) @ rx(0.135))
        elif name == "winken":
            hebe = weich(u / 0.226) * weich((1 - u) / 0.241)
            welle = sin(3 * a - 0.64)
            dreh, blick, nick = 0.17 * hebe, -0.23 + 0.085 * welle, 0.068 - 0.087 * hebe
            hand(
                -1,
                -0.264 - hebe * (0.091 + 0.108 * welle),
                0.817 + hebe * (0.741 + 0.055 * cos(3 * a)),
                0.12 + 0.126 * hebe,
            )
        elif name == "stehen_2":
            lehne = np.tanh(2.1 * sin(a))
            x, roll, huefte = 0.059 * lehne, 0.064 * lehne, -0.097 * lehne
            y = 0.89 + 0.016 * lehne**2
            blick, nick = 0.48 * sin(a + 0.41) + 0.14 * sin(2 * a), 0.094 + 0.1 * cos(2 * a)
            dreh = 0.12 * sin(a + 0.12)

        elif name == "warten":
            # From one leg to the other, kneading the hands, an eye on the door.
            lehne = np.tanh(3.2 * sin(a))
            x, roll, huefte = 0.052 * lehne, 0.05 * lehne, -0.06 * lehne
            y, beuge = 0.909, 0.06
            blick, nick = 0.42 * sin(a - 0.9), 0.17 + 0.13 * cos(3 * a)
            for s in (-1, 1):
                self.fuss[s] = np.array([0, 0.03, 0]) * max(0.0, -s * sin(a) - 0.2)
                reibt = 0.017 * sin(6 * a + s)
                hand(s, s * 0.052 + 0.4 * x, 0.965 + reibt, 0.215 + 0.018 * s, None)
        elif name == "reden_2":
            zeig = kurve(u, (0, 0), (0.18, 0.84), (0.33, 0.56), (0.4, 1), (0.73, 0), (1, 0))
            blick, nick = 0.39 * zeig - 0.19, 0.112 + 0.065 * cos(4 * a)
            dreh = 0.18 * sin(a)
            hand(1, 0.232 + 0.149 * zeig, 0.908 + 0.371 * zeig, 0.161 + 0.232 * zeig)
            hand(-1, -0.166 - 0.047 * sin(2 * a), 1.003 + 0.138 * cos(a + 0.3), 0.271 + 0.057 * sin(2 * a))
        elif name.startswith(("tanzen", "paartanz")):
            spiegel = -1 if name.endswith("_2") else 1
            paar = name.startswith("paar")
            # Six steps to the measure. Weight arrives over the planted shoe
            # just after landing, the shoulders follow a little later.
            tritt = 3 * a
            seite = sin(tritt - 0.18)
            x = 0.061 * seite + 0.024 * spiegel * sin(a)
            y = 0.865 - 0.033 * cos(2 * tritt - 0.95) + 0.009 * sin(a)
            huefte, roll = -0.14 * cos(tritt), 0.064 * seite
            dreh = -0.21 * cos(a - 0.21) + 0.1 * cos(tritt - 0.34)
            neige = 0.076 * spiegel * sin(a - 0.33) - 0.035 * seite
            blick, nick = 0.105 * sin(a), 0.04 + 0.057 * sin(2 * a) + 0.023 * sin(2 * tritt)
            for s in (-1, 1):
                q = s * spiegel
                if paar:
                    hand(s, (s * 0.263 + spiegel * 0.065 * sin(a)) / m,
                         (1.163 + 0.095 * q * cos(a) - 0.022 * cos(2 * tritt - 1.2)) / m, 0.425 / m, E)
                elif q > 0:
                    hand(s, x + s * (0.445 + 0.075 * sin(a)), 1.55 + 0.092 * cos(2 * a), 0.14 + 0.113 * sin(2 * a))
                else:
                    hand(s, *(np.array([x, y, 0]) + ry(huefte) @ rz(roll) @ np.array([s * 0.29, 0.135, 0.045])))
        elif name == "schieben":
            for s in (-1, 1):
                hand(s, s * 0.3 / m, 0.85 / m, 0.385 / m, rx(0.49))
        elif name == "reigen":
            # Round the maypole: the left holds the ribbon up, the right swings out with each step.
            hand(1, 0.36 + 0.02 * sin(2 * a), 1.545 + 0.035 * cos(2 * a), 0.2 + 0.03 * sin(a), rx(-0.5))
            hand(-1, -0.36 - 0.05 * cos(2 * a), 0.95 + 0.05 * cos(2 * a + 0.4), 0.02 + 0.13 * sin(a))
        elif name == "reigen_steht":
            # The ribbon in hand, looking whether the others have theirs, a foot already beats time.
            lehne = np.tanh(2.4 * sin(a))
            x, roll, huefte = 0.045 * lehne, 0.05 * lehne, -0.07 * lehne
            y, beuge = 0.905, 0.03
            blick, nick = 0.4 * sin(a - 0.7), -0.08 + 0.09 * cos(2 * a)
            self.fuss[-1] = np.array([0, 0.035, 0.02]) * max(0.0, lehne) * max(0.0, sin(5 * a))
            hand(1, 0.25 + 0.4 * x, 1.45 + 0.03 * sin(2 * a), 0.31, rx(-0.5))
            hand(-1, -0.27 + 0.3 * x, 0.92 + 0.02 * cos(2 * a), 0.07)
        elif name == "kippen":
            # Up with the shafts: the cart turns about its wheels as in bild/src/hof.rs.
            w = 0.02 + 0.36 * kurve(u, (0.1, 0), (0.42, 1), (0.5, 0.86), (0.58, 1), (0.68, 0.97), (1, 0))
            hoch = (w - 0.02) / 0.36
            self.stand = 0.15, 0.17
            x, y, z = 0, 0.85 - 0.01 * hoch, 0.03 + 0.1 * hoch + 0.5 * (1 - m)
            huefte, roll, beuge, dreh, neige = 0, 0, 0.36 + (1.6 * (1 - m) - 0.04) * hoch, 0, 0
            blick, nick = 0, 0.3 + 0.1 * hoch
            for s in (-1, 1):
                hand(s, s * 0.3 / m, (0.73 * cos(w) + 1.53 * sin(w)) / m, (1.915 - 1.53 * cos(w) + 0.73 * sin(w)) / m, rx(0.49 - w))
        elif name == "fuehren":
            hand(-1, -0.292, 1.058 + 0.034 * cos(a), 0.36 + 0.037 * sin(a), rx(0.19))
        elif name in ARBEIT:
            arbeit(self, name, t, u, m, hand)
            return
        elif name == "trinken":
            hebe = kurve(u, (0, 0), (0.106, 0.04), (0.404, 1), (0.591, 1), (0.849, 0.09), (1, 0))
            zug = sin(5 * a) * hebe**4
            blick, nick = -0.14, 0.167 - 0.35 * hebe + 0.025 * zug
            hand(
                -1,
                -0.221 + 0.12 * hebe,
                1.042 + 0.466 * hebe + 0.012 * zug,
                0.331 - 0.105 * hebe,
                rx(-0.82 * hebe + 0.038 * zug),
            )
        elif name == "saeen":
            aus = kurve(u, (0, 0), (0.19, 0.084), (0.323, 0), (0.50, 0.77), (0.614, 1), (0.93, 0), (1, 0))
            x = -0.044 * aus
            dreh = 0.205 - 0.476 * aus
            blick, nick = -0.403 * aus, 0.436 - 0.21 * aus
            hand(1, 0.206, 1.051, 0.282, E)
            hand(-1, 0.014 - 0.467 * aus, 1.067 + 0.124 * aus, 0.31 + 0.247 * sin(pi * aus))
        elif name == "sicheln":
            # Reach past the ears, close the fist, hook the far side of the
            # stems and pull towards the hip. The left arm leads the recovery.
            greifen = weich(t / 0.53)
            ziehen = weich((t - 0.58) / 0.64)
            heben = weich((t - 1.0) / 0.39)
            legen = weich((t - 1.28) / 0.41)
            heim = weich((t - 1.67) / 0.53)
            tief = greifen - heben + 0.65 * (legen - heim)
            links = heben - heim
            self.stand = 0.175, 0.11
            x, y, z = 0.065 * links - 0.03 * sin(a), 0.79 - 0.104 * tief, 0.064 + 0.073 * tief
            beuge, nick = 0.57 + 0.44 * tief, 0.82 + 0.24 * tief
            dreh = -0.07 - 0.24 * greifen + 0.39 * ziehen + 0.48 * links - 0.15 * heim
            huefte, blick = 0.32 * dreh, 0.05 + 0.61 * links
            hand(1, (0.25 - 0.17 * greifen + 0.27 * heben + 0.2 * legen - 0.3 * heim) / m,
                 (0.87 - 0.19 * greifen + 0.11 * heben - 0.27 * legen + 0.35 * heim) / m,
                 (0.35 + 0.34 * greifen - 0.153 * heben - 0.227 * legen + 0.04 * heim) / m, E)
            hol = weich(t / 0.64)
            fort = weich((t - 0.96) / 0.47)
            aus = hol - fort
            # At the contact frame the inner arc is 274 mm along the handle
            # and 144 mm across it, one stalk length below the left fist.
            r = ry(-0.4 * cos(pi * ziehen)**2 + 0.4 * links) @ rx(1.86 + 0.41 * (1 - aus))
            hand(-1, (-0.365 + 0.301 * sin(pi * ziehen) + 0.105 * links) / m,
                 (0.735 - 0.315 * aus + 0.05 * sin(a) * (1 - aus)) / m,
                 (0.345 + 0.082 * aus + (0.135 if ziehen < 0.5 else 0.018) * sin(tau * ziehen) + 0.098 * links) / m, r)
            # Two short steps in succession. The rules move the body 18 cm.
            for s in (-1, 1):
                q = weich((t - (1.55 if s == 1 else 1.87)) / 0.32)
                self.fuss[s] = np.array([0, 0.069 * sin(pi * q), 0.18 * (q - weich((t - 1.55) / 0.64)) / m])
        elif name == "fegen":
            hub = sin(2 * a + 0.144 * sin(a))
            x, y, z = 0.037 * hub, 0.868 + 0.012 * cos(2 * a), 0.061
            dreh, beuge, nick = 0.246 * hub, 0.29, 0.56
            r = rx(-0.21) @ rz(0.269 * hub)
            p = np.array([-0.18 + 0.086 * hub, 0.965 * (r[1, 1]) / m, 0.451])
            hand(-1, *p, r)
            hand(1, *(p + 0.233 / m * r[:, 1]), r)
        elif name == "trauern":
            atem = 0.023 * sin(3 * a)
            x, roll, beuge, nick = -0.038 + 0.013 * sin(a), -0.051, 0.21 + atem, 0.708 + 0.085 * sin(a)
            for s in (-1, 1):
                hand(s, 0.061 * s, 1.047 + 0.029 * s + atem, 0.288)
        elif name == "jubeln":
            hebe = kurve(
                u, (0, 0), (0.158, 0.139), (0.311, 1), (0.49, 0.761), (0.611, 1), (0.91, 0.18), (1, 0)
            )
            y = 0.857 + 0.058 * hebe - 0.037 * max(0, sin(2 * a))
            nick, beuge = -0.282 * hebe, -0.104 * hebe
            for s in (-1, 1):
                hand(
                    s,
                    s * (0.291 + 0.157 * sin(pi * hebe)),
                    0.93 + 0.847 * hebe + 0.157 * s * sin(a - 0.3) + 0.076 * s * sin(2 * a),
                    0.136 + 0.156 * sin(pi * hebe),
                )
        elif name == "klopfen":
            hebe = weich(t / 0.344) * weich((2.02 - t) / 0.45)
            schlag = max(weich(1 - abs(t - v) / 0.124) for v in NEU[name][4])
            beuge = 0.103 + 0.067 * schlag
            hand(-1, -0.177, 0.872 + 0.451 * hebe - 0.031 * schlag, 0.085 + 0.291 * hebe + 0.136 * schlag)
        elif name == "rufen":
            hoch = weich(u / 0.275) * weich((1 - u) / 0.264)
            nick, blick = 0.098 - 0.258 * hoch, 0.237 * sin(a)
            beuge = 0.043 + 0.096 * hoch
            for s in (-1, 1):
                hand(
                    s,
                    s * (0.25 - 0.125 * hoch) + 0.053 * sin(a) * hoch,
                    0.867 + 0.626 * hoch,
                    0.103 + 0.162 * hoch,
                )
        elif name == "kaufen":
            reich = kurve(
                u, (0, 0), (0.199, 0.038), (0.47, 0.956), (0.659, 0.981), (0.706, 1), (0.937, 0.055), (1, 0)
            )
            z, beuge, dreh = (0.111 + (0.067 if 0.8 < m < 1.0 else 0.0)) * reich, 0.251 * reich, 0.263 * reich
            nick = 0.168 + 0.175 * sin(a)
            hand(
                -1,
                -0.214 + 0.26 * reich,
                0.964 + (1.19 / (m if m > 0.8 else 1.0) - 0.964) * reich,
                0.165 + (0.75 / (m if m > 0.8 else 1.0) - 0.165) * reich,
                rx(0.3 * (1 - reich) if m > 0.8 else 0.3),
            )
        elif name == "huepfen":
            sprung = kurve(u, (0, 0), (0.22, 0), (0.42, 1), (0.68, 0), (1, 0))
            knick = kurve(u, (0, 0), (0.14, 1), (0.255, 0), (0.64, 0), (0.752, 0.73), (1, 0))
            y = 0.87 + 0.264 * sprung - 0.151 * knick
            beuge = 0.09 + 0.22 * knick
            for s in (-1, 1):
                self.fuss[s] = np.array([0, (0.289 + s * 0.065) * sprung, -0.203 * sprung])
                hand(
                    s,
                    s * (0.266 + 0.117 * sprung),
                    0.945 + 0.66 * sprung - 0.096 * knick,
                    0.148 + 0.218 * sprung,
                )
        elif name == "fangen":
            for s in (-1, 1):
                hand(
                    s,
                    s * (0.165 + 0.044 * sin(a)),
                    1.116 + 0.208 * s * cos(a) + 0.082 * sin(2 * a),
                    0.354 + 0.152 * s * sin(a),
                )
        elif name == "abschlagen":
            # Out of the run: the arm shoots forward, slaps a shoulder and is drawn back.
            vor = kurve(t, (0, 0.35), (0.42, 1), (0.5, 0.94), (1, 0))
            z, y = 0.13 * vor, 0.9 - 0.05 * vor
            beuge, dreh, huefte = 0.06 + 0.34 * vor, 0.42 * vor, 0.02
            nick = 0.02 - 0.16 * vor
            self.stand = 0.13, 0.17
            hand(-1, -0.2 + 0.13 * vor, 0.9 + 0.42 * vor, 0.1 + 0.66 * vor)
            hand(1, 0.27 + 0.05 * vor, 0.92 + 0.08 * vor, 0.06 - 0.24 * vor)
        elif name in KAMPF:
            return gefecht(self, name, t, u, m, hand)
        elif name == "aufrappeln":
            return aufrappeln(self, t, hand)
        elif name.startswith("sturz"):
            return sturz(self, name, t, hand)
        self.becken = x, y, z
        self.rumpf = huefte, roll, beuge, dreh, neige
        self.kopf = blick, nick
