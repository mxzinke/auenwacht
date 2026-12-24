"""Feather groups follow the wing and wrist independently."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import einheit, kurve, rx, ry, rz, weich
from werk import Werk, X, Y, Z
from tierbau import Haltung, Tier


class Vogel(Tier):
    def __init__(self, d, art):
        self.huhn = art == "huhn"
        self.laenge = 0.211 if self.huhn else 0.318
        namen = "wurzel rumpf hals kopf schwanz fluegel_l hand_l fluegel_r hand_r bein_l lauf_l zehen_l bein_r lauf_r zehen_r".split()
        vater = [-1, 0, 1, 2, 1, 1, 5, 1, 7, 1, 9, 10, 1, 12, 13]
        p = [[0, 0, 0], [0, 0.205, 0], [0, 0.241, 0.077], [0, 0.335, 0.132], [0, 0.216, -0.116]]
        if not self.huhn:
            p[3] = [0, 0.295, 0.116]
        for s in (1, -1):
            p.extend([[s * 0.067, 0.248, 0.055], [s * (0.067 + self.laenge * 0.44), 0.248, 0.055]])
        for s in (1, -1):
            p.extend([[0.042 * s, 0.175, 0], [0.042 * s, 0.085, -0.032], [0.042 * s, 0.013, 0.008]])
        super().__init__(d, art, "", np.array(p), namen, np.array(vater))

    def weg(self, name):
        return {"gehen": 0.361, "fliegen": 2.52, "auffliegen": 0.83}.get(name, 0)

    def netz(self, stufe):
        w = Werk(None, self.art, grob=True)
        gelenke = []

        def ende(i):
            gelenke.extend([i] * (len(w.p) - len(gelenke)))

        n = [12, 8, 5][stufe]
        h = self.huhn
        rost = (158, 71, 29) if h else (39, 46, 54)
        ocker = (196, 106, 38) if h else (49, 54, 67)
        schwarz = (47, 38, 33) if h else (24, 27, 38)
        bein = (201, 130, 44) if h else (46, 42, 37)
        kamm = (181, 28, 21)
        w.rund(self.ort[1], [0.105, 0.121, 0.169] if h else [0.085, 0.097, 0.171], rost, n)
        ende(1)
        w.stab(self.ort[2] - 0.032 * Y, self.ort[3], 0.081 if h else 0.069, ocker, 0.046, n)
        ende(2)
        kopf = self.ort[3]
        w.rund(kopf, [0.054, 0.058, 0.063], ocker, n)
        w.stab(kopf + 0.049 * Z, kopf + (0.108 if h else 0.143) * Z - 0.014 * Y, 0.023, bein, 0.002, 6)
        for s in [-1, 1]:
            auge = kopf + 0.046 * s * X + 0.028 * Z + 0.01 * Y
            w.rund(auge, [0.009] * 3, (15, 12, 12), 6 if not stufe else 4)
            if not stufe:
                w.rund(auge + 0.006 * s * X + 0.004 * Y + 0.004 * Z, [0.003] * 3, (244, 225, 172), 4)
        if h:
            w.rund(kopf - 0.043 * Y + 0.04 * Z, [0.018, 0.032, 0.019], kamm, 5)
            for i in range(-1, 2):
                w.rund(
                    kopf + 0.053 * Y + 0.029 * i * Z,
                    [0.012, 0.025 - 0.003 * i, 0.02],
                    kamm,
                    6 if not stufe else 4,
                )
        ende(3)

        def feder(a, b, r, farbe):
            v = b - a
            rechts = einheit(np.cross(v, Y)) * r
            oben = einheit(np.cross(rechts, v)) * 0.008
            rand = [
                a,
                a + v * 0.39 + rechts,
                b - v * 0.095 + rechts * 0.67,
                b,
                b - v * 0.095 - rechts * 0.67,
                a + v * 0.39 - rechts,
            ]
            for i, p in enumerate(rand):
                w.flaeche([p, rand[i - 1], a + v * 0.48 + oben], farbe, 1 + 0.065 * i)
                w.flaeche([rand[i - 1], p, a + v * 0.48 - oben], farbe, 0.82)

        for i in range(-2, 3):
            p = self.ort[4]
            feder(
                p + 0.014 * i * X,
                p
                + ((0.115 - 0.009 * i * i) * Y - 0.125 * Z if h else -0.043 * Y - 0.232 * Z)
                + i * 0.036 * X,
                0.033,
                schwarz if i % 2 else rost,
            )
        ende(4)
        for i, s in [(5, 1), (7, -1)]:
            l = self.laenge
            a = self.ort[i]
            w.rund(a + 0.225 * s * l * X - 0.044 * Z, [0.291 * l, 0.030, 0.091], rost, n)
            ende(i)
            for j in range(10 - stufe * 3):
                q = j / (9 - stufe * 3)
                a = self.ort[i + 1] + (0.024 - 0.122 * q) * Z
                b = a + (0.611 - 0.287 * q * q) * s * l * X - 0.066 * q * Z
                feder(a - 0.025 * s * X, b, 0.023 + 0.011 * stufe, schwarz if j % 2 else ocker)
            ende(i + 1)
        for i in [9, 12]:
            w.stab(self.ort[i], self.ort[i + 1], 0.028, rost, 0.013, 6)
            ende(i)
            w.stab(self.ort[i + 1], self.ort[i + 2], 0.01, bein, 0.007, 6)
            ende(i + 1)
            for j in [-1, 0, 1]:
                a = self.ort[i + 2]
                w.stab(a, a + 0.025 * j * X + 0.061 * Z - 0.009 * Y, 0.006, bein, 0.003, 5)
            w.stab(a, a - 0.027 * Z - 0.009 * Y, 0.006, bein, 0.003, 5)
            ende(i + 2)
        j = np.zeros((len(w.p), 4), dtype="u1")
        j[:, 0] = gelenke
        gewicht = np.zeros_like(j, dtype=float)
        gewicht[:, 0] = 1
        return w.index(), dict(POSITION=w.p, NORMAL=w.n, COLOR_0=w.c, JOINTS_0=j, WEIGHTS_0=gewicht)


class Flug(Haltung):
    def __init__(self, f, name, u):
        super().__init__(f)
        a = tau * u
        sprung = 0
        offen = 0
        schlag = 0
        tritt = name == "gehen"
        schluck = 0
        if name == "picken":
            schluck = kurve(
                u, (0, 0), (0.171, 1), (0.264, 0.7), (0.345, 1), (0.6, 0.05), (0.744, 0.99), (1, 0)
            )
        if name == "flattern":
            offen = weich(u / 0.226) * weich((1 - u) / 0.196)
            schlag = sin(5 * a)
        if name == "fliegen":
            offen = 1
            schlag = sin(2 * a)
            sprung = 0.763 - 0.047 * cos(2 * a)
        if name == "auffliegen":
            offen = weich((u - 0.14) / 0.23)
            schlag = sin(4 * a)
            sprung = -0.058 * sin(pi * min(1, u / 0.286)) + 0.716 * weich((u - 0.238) / 0.762)
        self.p[0] = (sprung - 0.023 * schluck + 0.006 * sin(2 * a) * (1 - schluck)) * Y
        self.fk(1, rx(0.697 * schluck + 0.088 * sin(2 * a) * tritt + 0.195 * offen))
        self.fk(2, rx(0.891 * schluck + 0.087 * sin(a) * (1 - schluck)) @ ry(0.197 * sin(a) * (1 - schluck)))
        if tritt:
            self.p[2, 2] += 0.022 * sin(2 * a - 0.22 * sin(2 * a))
        self.fk(3, rx(-0.573 * schluck - 0.195 * offen) @ ry(0.211 * sin(2 * a + 0.13) * (1 - schluck)))
        self.fk(4, rx(0.099 * sin(a) - 0.24 * schluck))
        if name == "flattern":
            schlag = sin(5 * a + 0.58 * sin(2 * a) + 0.33 * sin(a))
        for i, s in [(5, 1), (7, -1)]:
            self.fk(
                i,
                ry(s * 1.48 * (1 - offen))
                @ rz(s * (-0.248 * (1 - offen) + 0.907 * offen * schlag))
                @ rx(-1.32 * (1 - offen)),
            )
            self.fk(
                i + 1,
                rz(
                    s
                    * (
                        -0.068 * (1 - offen)
                        - 0.439 * offen * cos((2 if name == "fliegen" else 5 if f.huhn else 4) * a)
                    )
                ),
            )
        for i, s in [(9, 1), (12, -1)]:
            self.fk(i)
            q = (u + (0.5 if s < 0 else 0)) % 1
            z = 0
            hub = 0
            if tritt:
                if q < 0.55:
                    z = f.weg(name) * (0.275 - q)
                else:
                    v = (q - 0.55) / 0.45
                    z = f.weg(name) * (0.275 - q + weich(v))
                    hub = 0.051 * sin(pi * v) ** 1.4
            ziel = f.ort[i + 2] + hub * Y + z * Z
            if not f.huhn:
                ziel += max(0, sprung) * Y + offen * (-0.135 * Z + 0.183 * Y)
            self.bein(i, ziel, -Z)
            self.r[i + 2] = rx(3.03 * offen if not f.huhn else (hub * 6.2 if tritt else 0))
