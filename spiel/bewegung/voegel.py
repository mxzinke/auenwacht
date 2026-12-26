"""Feather groups follow the wing and wrist independently."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import einheit, kurve, rx, ry, rz, weich
from werk import Werk, X, Y, Z
from tierbau import Haltung, Tier


class Vogel(Tier):
    def __init__(self, d, art, vorlage):
        self.huhn = art == "huhn"
        self.laenge = 0.211 if self.huhn else 0.318
        super().__init__(d, art, vorlage)

    def weg(self, name):
        return {"gehen": 0.361, "rennen": 0.43, "fliegen": 2.52, "auffliegen": 0.83}.get(name, 0)


class Flug(Haltung):
    def __init__(self, f, name, u):
        super().__init__(f)
        a = tau * u
        sprung = 0
        offen = 0
        schlag = 0
        rennt = name == "rennen"
        tritt = name == "gehen" or rennt
        stand = 0.42 if rennt else 0.55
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
        if rennt:
            # Neck out, wings a hand off the flanks, and off it goes.
            offen = 0.16 + 0.05 * sin(2 * a)
            sprung = 0.008 * cos(2 * a)
        self.p[0] = (sprung - 0.023 * schluck + 0.006 * sin(2 * a) * (1 - schluck)) * Y
        self.fk(1, rx(0.13 * rennt + 0.697 * schluck + 0.088 * sin(2 * a) * tritt + 0.195 * offen))
        self.fk(2, rx(0.36 * rennt + 0.891 * schluck + 0.087 * sin(a) * (1 - schluck)) @ ry(0.197 * sin(a) * (1 - schluck)))
        if tritt:
            self.p[2, 2] += 0.022 * sin(2 * a - 0.22 * sin(2 * a))
        self.fk(3, rx(-0.42 * rennt - 0.573 * schluck - 0.195 * offen) @ ry(0.211 * sin(2 * a + 0.13) * (1 - schluck)))
        self.fk(4, rx(0.099 * sin(a) - 0.24 * schluck))
        if name == "flattern":
            schlag = sin(5 * a + 0.58 * sin(2 * a) + 0.33 * sin(a))
        self.falten = {i: (1, 1, 0.5 + 0.5 * offen) for i in (5, 7)}
        for i, s in [(5, 1), (7, -1)]:
            self.fk(
                i,
                ry(s * (1.50 if f.huhn else 1.66) * (1 - offen))
                @ rz(s * (0.03 * (1 - offen) + 0.907 * offen * schlag))
                # Folded, the leading edge lies low along the flank and the back of the wing looks outward.
                @ rx((1.12 if f.huhn else 0.98) * (1 - offen)),
            )
            self.p[i, 0] += s * (0.013 if f.huhn else 0.016) * (1 - offen)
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
                if q < stand:
                    z = f.weg(name) * (0.5 * stand - q)
                else:
                    v = (q - stand) / (1 - stand)
                    z = f.weg(name) * (0.5 * stand - q + weich(v))
                    hub = (0.062 if rennt else 0.051) * sin(pi * v) ** 1.4
            ziel = f.ort[i + 2] + hub * Y + z * Z
            if not f.huhn:
                ziel += max(0, sprung) * Y + offen * (-0.135 * Z + 0.183 * Y)
            self.bein(i, ziel, -Z)
            self.r[i + 2] = rx(3.03 * offen if not f.huhn else (hub * 6.2 if tritt else 0))
