"""Animal skeletons, gaits and actions. Units are metres and seconds."""

import json
from math import cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import kurve, norm, rahmen, rx, ry, rz, weich
from geraete import Y, Z
from glb import VORLAGE, ZIEL, Datei, animation
from pruefen import pruefen
from tierbau import Haltung, Tier
from voegel import Flug, Vogel

ARTEN = {
    "hund": ("klein", dict(stehen=3.7, gehen=0.81, rennen=0.46, sitzen=3.5, bellen=1.86, liegen=4.2, fressen=3.41)),
    "katze": ("klein", dict(sitzen=3.5, gehen=0.78, liegen=4.3, fressen=3.21)),
    "schaf": ("hof", dict(grasen=4.5, gehen=1.08, stehen=4.1, geschoren_werden=3.47)),
    "ochse": ("hof", dict(stehen=5.1, gehen=1.45, grasen=4.85)),
    "schwein": ("hof", dict(stehen=3.41, gehen=0.89, wuehlen=2.86, grasen=3.3, fressen=3.76)),
    "reh": ("wild", dict(aesen=4.18, aufmerken=2.89, fliehen=0.526, gehen=0.89, stehen=3.82)),
    "huhn": ("", dict(stehen=2.7, picken=1.71, gehen=0.73, flattern=1.42)),
    "kraehe": ("", dict(sitzen=3.14, picken=2.21, auffliegen=1.15, fliegen=0.57)),
}


class Vierbeiner(Tier):
    def __init__(self, d, art, vorlage):
        self.daten = {k[len(art) + 1 :]: vorlage[k] for k in vorlage if k.startswith(art + "_")}
        if art == "ochse":
            x, y, z = self.daten["p"].T
            bauch = (np.abs(x) < 0.135) & (z > -0.642) & (z < -0.277) & (y > 0.38) & (y < 0.601)
            y[bauch] = np.maximum(y[bauch], 0.552 + 0.017 * (z[bauch] + 0.305))
        super().__init__(d, art, ARTEN[art][0], *[self.daten[k] for k in ("ort", "namen", "vater")])
        self.h = self.ort[14, 1]
        self.bogen = 0
        self.tief = 0
        if "nase" in self.daten:

            def hoehe(x):
                p = self.ort[4] - 0.164 * self.h * Y
                for i, w in [(5, 0), (6, 0.65), (7, 0.90), (8, 1)]:
                    p += rx(0.3 + x * w) @ (self.lokal[i] if i < 8 else self.daten["nase"] - self.ort[7])
                return p[1]

            lo = 0
            hi = min(np.arange(0, 2.4, 0.04), key=hoehe)
            for i in range(15):
                mitte = (lo + hi) * 0.5
                if hoehe(mitte) > 0.072 * self.h:
                    lo = mitte
                else:
                    hi = mitte
            self.bogen = hi
            self.tief = max(0.0, hoehe(hi) - 0.064 * self.h)

    def netz(self, stufe):
        d = self.daten
        ids, index = np.unique(d[str(stufe)].ravel(), return_inverse=True)
        uv = d["uv"][ids] / 65535
        uv[:, 1] = 1 - uv[:, 1]
        n = d["n"][ids].astype(float)
        n /= np.maximum(1, np.linalg.norm(n, axis=1, keepdims=True))
        w = d["w"][ids].astype(float)
        w /= w.sum(axis=1, keepdims=True)
        return index, dict(POSITION=d["p"][ids], NORMAL=n, TEXCOORD_0=uv, JOINTS_0=d["j"][ids], WEIGHTS_0=w)

    def weg(self, name):
        return self.h * {"gehen": 1.17 if self.art == "ochse" else 1.36, "rennen": 3.35, "fliehen": 2.85}.get(
            name, 0
        )


class Gang(Haltung):
    def __init__(self, f, name, u):
        super().__init__(f)
        a = tau * u
        h = f.h
        weg = f.weg(name)
        schnell = name in ("rennen", "fliehen")
        sitzt = name == "sitzen"
        liegt = name == "liegen"
        katze = f.art == "katze"
        grast = name in ("grasen", "aesen", "wuehlen","fressen")
        senken = weich(u / 0.235) * weich((1 - u) / 0.211) if grast else 0.0
        weide = senken * (0.98 + 0.019 * sin(4 * a) - 0.108 * max(0, sin(2 * a + 0.41)) ** 6)
        if name == "wuehlen":
            weide = senken * (0.91 + 0.079 * sin(3 * a + 0.26))
        if name=="fressen":
            weide = senken*(.944+.023*sin(5*a)-.074*max(0,sin(2*a+.63))**6)
            if f.art=="schwein": weide*=.684
        ruhen = sin(pi * u) ** 2 if liegt else 0.0
        atem = sin(a + 0.28 * sin(a))
        ruf = (
            kurve(u, (0, 0), (0.11, 0.12), (0.177, 1), (0.26, 0), (0.32, 0.08), (0.413, 1), (0.49, 0), (1, 0))
            if name == "bellen"
            else 0
        )
        hebt = kurve(u, (0, 0), (0.13, 0), (0.245, 1), (0.68, 0.92), (1, 0)) if name == "aufmerken" else 0
        senk = (0.601 if katze else 0.662) * h * liegt
        neig = -0.78 * sitzt - 0.07 * liegt - 0.057 * ruf
        if weg:
            senk += h * (-0.065 * sin(a) if schnell else 0.019 * cos(2 * a - 0.52))
            neig += 0.118 * sin(a + 1.02) if schnell else 0.018 * sin(2 * a)
        if name == "fliehen":
            senk += h * 0.104
        if liegt or sitzt:
            neig -= (0.049 if sitzt else 0.029) * atem
        self.p[0] = -senk * Y
        if weg:
            self.p[0, 0] = 0.025 * h * sin(a - 0.37)

        self.fk(1, rx(neig) @ rz(0.027 * sin(a) if weg else 0))
        if sitzt:
            self.p[1] = f.ort[14] * [0, 0.316, 1] + 0.05 * h * Z - self.r[1] @ (f.ort[14] - f.ort[1])
            self.p[1, 0] = 0
        bogen = 0.316 if katze and (sitzt or liegt) else 0.118 * sitzt
        flex = (0.207 * sin(a - 0.12) if f.art == "hund" else 0.116 * sin(a)) * schnell
        self.fk(2, rx(-flex - 0.451 * sitzt - 0.32 * (liegt and katze)))
        if liegt and not katze:
            self.p[2] -= 0.057 * h * Y
        if liegt and katze:
            self.p[2] += 0.18 * h * Z
        self.p[2] -= f.tief * weide * 0.144 * Y
        self.fk(3, rx((flex + bogen) * 0.4))
        self.p[3] -= f.tief * weide * 0.32 * Y
        self.fk(4, rx((flex + bogen) * 0.6 + 0.3 * weide))
        if not weg:
            self.p[4, 1] += h * (0.014 if liegt else 0.009) * atem * (1 - senken)
        self.p[4] -= (0.133 * h + 0.18 * f.tief) * weide * Y
        blick = (0.036 if weg else 0.21) * sin(a + 0.29) + 0.133 * sin(2 * a) * hebt
        nick = 0.018 * sin(2 * a) - 0.41 * ruf - 0.31 * hebt + (0.78 - bogen) * 0.95 * sitzt - 0.12 * liegt
        if liegt:
            nick += (0.48 if katze else 0.784) * ruhen
            blick += 0.31 * ruhen * (-1 if katze else 1)
        if name == "geschoren_werden":
            blick = 0.368 + 0.112 * sin(a) + 0.045 * sin(3 * a)
            nick = 0.268 + 0.045 * sin(a + 0.341)
        if name == "wuehlen":
            nick += 0.09 * sin(4 * a) * senken
            blick += 0.31 * sin(3 * a) * senken
        if grast:
            nick -= 0.043 * senken * max(0.0, sin(5 * a))

        if weg:
            nick += 0.06 * sin(2 * a) + (0.106 if f.art in ("hund", "ochse") else -0.038)
        if schnell and f.art == "reh":
            nick -= 0.171
        for i, q, s in [(5, 0.65, 0.5), (6, 0.25, 0.3), (7, 0.10, 0.2)]:
            self.fk(i, ry(s * blick) @ rx(q * weide * f.bogen + s * nick))
            self.p[i] -= (0.01 * h + 0.164 * f.tief) * weide * Y
        self.fk(8, rx(0.453 * ruf + 0.082 * weide * max(0, sin(6 * a))))
        for i, s in [(9, 1), (10, -1)]:
            zuck = 0.29 * max(0, sin(a + s)) ** 16
            self.fk(i, ry(s * (zuck - 0.61 * schnell)) @ rz(s * (0.19 * hebt - 0.2 * schnell)))
        for i in [11, 12, 13]:
            if sitzt or liegt:
                self.fk(i)
                v = (f.ort[i + 1] if i < 13 else f.daten["spitze"]) - f.ort[i]
                if norm(v) < 1e-5:
                    continue
                dy = np.clip(0.063 * h - self.p[i, 1], -0.88 * norm(v), 0.7 * norm(v))
                richtung = ry(
                    (1.02 if katze else 0.34) * (i - 10)
                    + (0.413 * sin(2 * a - 0.22) if katze and i == 13 else 0)
                    + (0.31 if katze else 0.16) * sin(a - 0.54 * (i - 11))
                ) @ (-Z)
                self.r[i] = rahmen(richtung * sqrt(norm(v) ** 2 - dy * dy) + dy * Y, Y) @ rahmen(v, Y).T
            else:
                wackel = 0.39 * sin((3 if name == "bellen" else 1) * a - 0.54 * (i - 11))
                if f.art != "hund":
                    wackel *= 0.48
                self.fk(
                    i,
                    rx((0.83 if i == 11 else 0.12) * schnell + 0.07 * sin(a))
                    @ ry(wackel)
                    @ rz(wackel * 0.38),
                )
        for k, i in enumerate((23, 28, 14, 18)):
            vorn = k < 2
            s = (-1) ** k
            stand = 0.276 if schnell else 0.612
            t = (u + ([0.03, 0.168, 0.516, 0.657] if schnell else [0, 0.5, 0.269, 0.769])[k]) % 1
            q = max(0, (t - stand) / (1 - stand))
            hub = sin(pi * q) ** 1.39 * (1 + 0.149 * cos(pi * q)) if weg else 0
            dz = weg * (stand * 0.5 - t + weich(q))
            if vorn:
                self.fk(i - 1, rx(-0.305 * dz / h))
                if grast:
                    self.r[i - 1] = rx(-0.11 * weide)
                    self.p[i - 1, 1] += (f.ort[i - 1, 1] - 0.099 * h * weide - self.p[i - 1, 1]) * senken
            self.fk(i)
            ziel = f.ort[i + 3] + dz * Z + (0.32 if schnell else 0.135) * hub * h * Y
            knick = (1.02 if vorn else -0.56) * hub - 0.39 * dz / h
            if name == "fliehen" and vorn:
                knick -= 0.37 * dz / h
            zehe = (0.544 if vorn else 0.46) * hub * (1 + 0.76 * cos(pi * q))
            if grast and vorn:
                tritt = weich((u - (0.028 if s > 0 else 0.114)) / 0.103) * weich(
                    ((0.959 if s > 0 else 0.867) - u) / 0.108
                )
                ziel[2] += h * (0.167 if s > 0 else -0.094) * tritt
                ziel[1] += 0.083 * h * sin(pi * tritt)
                knick += 0.26 * sin(pi * tritt)
            if sitzt:
                ziel[2] = self.p[i, 2] + (0.038 * h if vorn else 0.953 * norm(f.lokal[i + 3]))
                if not vorn:
                    knick, zehe = (-1.115 if katze else -1.25), 0.116
            if liegt:
                ziel[2] += h * (
                    (0.324 + 0.062 * s) if vorn and katze else 0.435 if vorn else (0.523 if katze else 0.296)
                )
                if not vorn:
                    ziel[0] *= 1.53
                knick, zehe = (-1.14, 0.09) if vorn and katze else (-1.12 if katze else -1.218, 0.114)
            self.bein(i, ziel - rx(knick) @ f.lokal[i + 3], (-1 if vorn else 1) * (Z - 0.16 * Y))
            self.r[i + 2] = rx(knick)
            self.fk(i + 3, rx(zehe - knick))


def zeitpunkte(art, name, dauer):
    # Include the exact toe-off and touchdown keys.
    u = np.linspace(0, 1, round(dauer * 30) + 1)
    if name not in ("rennen", "fliehen", "gehen"):
        return u * dauer
    if art == "huhn":
        phasen, stand = [0, 0.5], 0.55
    elif name == "gehen":
        phasen, stand = [0, 0.5, 0.269, 0.769], 0.612
    else:
        phasen, stand = [0.03, 0.168, 0.516, 0.657], 0.276
        u = np.linspace(0, 1, round(dauer * 60) + 1)
    kontakt = [(q - p) % 1 for p in phasen for q in (0, stand)]
    return np.unique(np.round(np.r_[u, kontakt], 8)) * dauer


def tiere():
    d = Datei()
    clips = {}
    figuren = {}
    with np.load(VORLAGE / "tiere.npz") as quelle:
        for art, (gruppe, namen) in ARTEN.items():
            f = Vierbeiner(d, art, quelle) if gruppe else Vogel(d, art)
            figuren[art] = f
            if art == "kraehe":
                for vorher, nachher in [("sitzen", "auffliegen"), ("auffliegen", "fliegen")]:
                    a, b = Flug(f, vorher, 1), Flug(f, nachher, 0)
                    assert np.allclose(a.p, b.p) and np.allclose(a.r, b.r)
            for name, dauer in namen.items():
                zeiten = zeitpunkte(art, name, dauer)
                bilder = [(Gang if gruppe else Flug)(f, name, t / dauer) for t in zeiten]
                schleife = name != "auffliegen"
                animation(d, f, name, zeiten, bilder, range(len(f.ort)))
                clips[art + "_" + name] = dict(
                    dauer=dauer,
                    schleife=schleife,
                    tempo=round(f.weg(name) / dauer, 5),
                    treffer=[],
                    geraet="",
                    hand="",
                    knochen="",
                    ort=[0, 0, 0],
                    drehung=[0, 0, 0, 1],
                )
    clips["ochse_gehen"].update(geraet="joch", hand="schulter", knochen="ochse_neck1", ort=[0, 0.234, 0.019])
    d.schreiben("tiere.glb", lambda pfad: pruefen(pfad, clips, figuren))
    (ZIEL / "tiere.json").write_text(
        json.dumps(
            dict(achsen="Meter, +Y oben, +Z vorwärts, +X links.", clips=clips), indent=2, ensure_ascii=False
        )
        + "\n"
    )
