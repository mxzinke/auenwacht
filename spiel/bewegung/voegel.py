"""Feather groups follow the wing and wrist independently."""

from math import cos, pi, sin, tau

from gelenke import kurve, rx, ry, rz, weich
from werk import Y, Z
from tierbau import Haltung, Tier


class Vogel(Tier):
    def __init__(self, d, art, vorlage):
        self.huhn = art == "huhn"
        super().__init__(d, art, vorlage)

    def weg(self, name):
        return {"gehen": 0.361 if self.huhn else 0.28, "rennen": 0.43, "flattern": 0.43, "huepfen": 0.30,
                "fliegen": 2.52, "gleiten": 5.04}.get(name, 0)


class Flug(Haltung):
    def __init__(self, f, name, u):
        super().__init__(f)
        if name in ("auffliegen", "fliegen", "gleiten", "landen"):
            self.flug(name, u)
            return
        a = tau * u
        hopst = name == "huepfen"
        rennt = name in ("rennen", "flattern")
        tritt = name == "gehen" or rennt
        schluck = 0
        if name == "picken":
            schluck = kurve(
                u, (0, 0), (0.171, 1), (0.264, 0.7), (0.345, 1), (0.6, 0.05), (0.744, 0.99), (1, 0)
            )
        offen = schlag = hand = 0
        if name == "flattern":
            # Kicking up dust: the wingbeat accompanies a full stride, even when hardly moving.
            offen = 0.85 + 0.15 * sin(a)
            schlag, hand = 1.05 * sin(a), -0.38 * cos(a)
        elif rennt:
            # Neck out, wings a hand off the flanks, and off it goes.
            offen = 0.16 + 0.05 * sin(2 * a)
        # Reach with the neck and point the bill down, keeping the breast off the ground.
        hub = 0.008 * cos(2 * a) * rennt - 0.028 * schluck + 0.006 * sin(2 * a) * (1 - schluck)
        nick = 0.13 * rennt + 0.78 * schluck + 0.088 * sin(2 * a) * tritt + 0.195 * offen
        if hopst:
            # Both feet push off together. Only the body dips before take-off and on impact.
            v = min(1, max(0, (u - 0.20) / 0.60))
            bogen = 4 * v * (1 - v)
            hub = 0.079 * bogen + kurve(u, (0, 0), (0.12, -0.028), (0.2, 0), (0.8, 0), (0.9, -0.035), (1, 0))
            nick = 0.17 * sin(a)
        self.p[0] = hub * Y
        self.fk(1, rx(nick))
        self.fk(2, rx(0.36 * rennt + 1.12 * schluck + 0.087 * sin(a) * (1 - schluck)) @ ry(0.197 * sin(a) * (1 - schluck)))
        if tritt:
            self.p[2, 2] += 0.022 * sin(2 * a - 0.22 * sin(2 * a))
        self.fk(3, rx(-0.42 * rennt - 0.23 * schluck - 0.195 * offen - nick * hopst) @ ry(0.211 * sin(2 * a + 0.13) * (1 - schluck)))
        self.fk(4, rx(0.099 * sin(a) - 0.24 * schluck))
        self.fluegel(offen, schlag, hand)
        for i, phase in [(9, 0), (12, 0.5)]:
            z = luft = 0
            if hopst:
                z = f.weg(name) * (weich(v) - u)
                luft = 0.111 * bogen
            elif tritt:
                stand = 0.42 if rennt else 0.55
                q = (u + phase) % 1
                v = max(0, (q - stand) / (1 - stand))
                z = f.weg(name) * (0.5 * stand - q + weich(v))
                luft = (0.062 if rennt else 0.051 if f.huhn else 0.038) * sin(pi * v) ** 1.4
            self.fuss(i, luft, z, luft * 6.2)

    def flug(self, name, u):
        # The same level pose joins a beat, a glide, departure and approach.
        a = tau * u
        offen = bein = 1
        hoehe = 0.716
        neig = 0.195
        schlag = 0.12
        hand = -0.26
        steuer = vor = 0
        if name == "auffliegen":
            # Crouch, reach up before the feet leave the ground, then three strong downstrokes.
            offen = weich((u - 0.055) / 0.16)
            bein = weich((u - 0.20) / 0.26)
            hoehe = kurve(u, (0, 0), (0.13, -0.043), (0.20, 0), (0.38, 0.245),
                          (0.49, 0.302), (0.67, 0.535), (0.78, 0.573), (1, 0.716))
            schlag = kurve(u, (0, 0), (0.21, 1.19), (0.36, -0.76), (0.50, 1.13),
                           (0.65, -0.89), (0.79, 1.06), (0.94, -0.78), (1, 0.12))
            hand = -0.39 * cos((u - 0.14) * tau / 0.29)
            hand += (-0.26 - hand) * weich((u - 0.94) / 0.06)
            neig = kurve(u, (0, 0), (0.12, 0.18), (0.25, -0.29), (0.58, -0.07), (1, 0.195))
        elif name == "fliegen":
            schlag += 0.94 * sin(2 * a)
            hand *= cos(2 * a)
            hoehe -= 0.024 * sin(2 * a)
            neig += 0.052 * sin(2 * a)
        elif name == "gleiten":
            hand += 0.21 * sin(pi * u) ** 2
            schlag += 0.044 * sin(a)
            steuer = 0.084 * sin(a)
        elif name == "landen":
            # Present the broad wing, swing both feet ahead, yield at the knees and only then fold.
            offen = weich((1 - u) / 0.30)
            bein = 1 - weich((u - 0.09) / 0.32)
            vor = kurve(u, (0, 0), (0.18, 0), (0.47, 0.093), (0.625, 0), (1, 0))
            hoehe = 0.716 * (1 - min(u / 0.625, 1)) ** 1.4
            hoehe += kurve(u, (0, 0), (0.625, 0), (0.72, -0.039), (0.87, 0.004), (1, 0))
            neig = kurve(u, (0, 0.195), (0.43, -0.48), (0.625, -0.20), (0.75, 0.11), (1, 0))
            steuer = -0.38 * sin(pi * u) ** 2
            schlag = kurve(u, (0, 0.12), (0.30, 0.87), (0.51, 0.44), (0.68, 1.08), (1, 0))
            hand = kurve(u, (0, -0.26), (0.32, 0.32), (0.55, 0.16), (0.79, -0.27), (1, 0))
        self.p[0] = hoehe * Y
        self.fk(1, rx(neig))
        self.fk(2, rx(0.38 * bein))
        self.fk(3, rx(-neig - 0.38 * bein) @ ry(0.211 * sin(0.13) * (1 - offen)))
        self.fk(4, rx(steuer))
        self.fluegel(offen, schlag, hand)
        for i in (9, 12):
            self.fuss(i, max(0, hoehe) + 0.10 * bein, vor - 0.116 * bein, 3.03 * bein - 2.5 * vor)

    def fuss(self, i, hub, z, dreh):
        self.fk(i)
        self.bein(i, self.f.ort[i + 2] + hub * Y + z * Z, -Z)
        self.r[i + 2] = rx(dreh)

    def fluegel(self, offen, schlag, hand):
        f = self.f
        zu = 1 - offen
        self.falten = {i: (1, 1, 0.5 + 0.5 * offen) for i in (5, 7)}
        for i, s in [(5, 1), (7, -1)]:
            self.fk(
                i,
                ry(s * (1.50 if f.huhn else 1.55) * zu)
                @ rz(s * (0.03 * zu + offen * schlag))
                @ rx((1.12 if f.huhn else 1.32) * zu),
            )
            self.p[i, 0] += s * (0.013 if f.huhn else 0.016) * zu
            self.fk(i + 1, rz(s * (-0.068 * zu + offen * hand)))
