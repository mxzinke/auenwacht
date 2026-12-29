"""Animal skeletons, gaits and actions. Units are metres and seconds."""

import json
from math import atan2, cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import kurve, norm, rahmen, rx, ry, rz, weich
from geraete import X, Y, Z
from glb import VORLAGE, ZIEL, Datei, animation
from pruefen import pruefen
from tierbau import Haltung, Tier
from voegel import Flug, Vogel

ARTEN = {
    "hund": dict(stehen=3.7, gehen=0.81, traben=0.45, rennen=0.46, sitzen=3.5, bellen=1.86, liegen=4.2, fressen=3.41),
    "fuchs": dict(stehen=3.9, gehen=0.72, rennen=0.42, sitzen=3.6, lesen=5.2),
    "katze": dict(sitzen=3.5, gehen=0.78, traben=0.43, rennen=0.37, liegen=4.3, fressen=3.21),
    "schaf": dict(grasen=4.5, gehen=1.08, traben=0.57, stehen=4.1, geschoren_werden=3.47),
    "ochse": dict(stehen=9.2, gehen=1.45, ziehen=1.45, grasen=15.4, fressen=11.6, liegen=10.4),
    "schwein": dict(stehen=3.41, gehen=0.89, traben=0.47, wuehlen=2.86, grasen=3.3, fressen=3.76),
    "reh": dict(aesen=4.18, aufmerken=2.89, fliehen=0.526, gehen=0.89, stehen=3.82),
    "huhn": dict(stehen=2.7, picken=1.71, gehen=0.73, rennen=0.32, flattern=0.32),
    "kraehe": dict(sitzen=3.14, picken=2.21, gehen=0.52, huepfen=0.42, auffliegen=0.92, fliegen=0.57, gleiten=1.14, landen=0.96),
}

# How steeply the muzzle points down while they eat.
SCHNAUZE = dict(hund=0.98, fuchs=0.98, katze=0.80, schaf=1.15, ochse=1.10, schwein=0.72, reh=1.18)


# When each foot comes down (front left and right, hind left and right), and what part of the time it stands.
GANGARTEN = dict(
    gehen=([0, 0.5, 0.269, 0.769], 0.612),
    ziehen=([0, 0.5, 0.269, 0.769], 0.612),
    traben=([0.02, 0.52, 0.5, 0], 0.43),
    rennen=([0.03, 0.168, 0.516, 0.657], 0.276),
    fliehen=([0.03, 0.168, 0.516, 0.657], 0.276),
)


class Vierbeiner(Tier):
    def __init__(self, d, art, vorlage):
        super().__init__(d, art, vorlage)
        self.h = self.ort[14, 1]
        # Grazing: the trunk pitches down only as far as neck and muzzle do not reach the ground alone.
        self.hals = self.kopf = self.sink = 0.0
        self.probe = False
        self.duck = {}
        if "nase" in self.daten:
            v = self.daten["nase"] - self.ort[7]
            u = self.ort[7] - self.ort[5]
            self.kopf = SCHNAUZE[art] + atan2(v[1], v[2])
            weit = 1.36 + atan2(u[1], u[2])
            self.probe = True
            boden = (0.10 if art == "schwein" else 0.045) * self.h

            def hoehe(x):
                self.hals = x
                return Gang(self, "grasen", 0.5).nase()[1]

            for self.sink in np.arange(0.02, 0.6, 0.02) * self.h:
                if hoehe(weit) < boden:
                    break
            lo, hi = 0.0, weit
            for i in range(15):
                mitte = (lo + hi) * 0.5
                lo, hi = (mitte, hi) if hoehe(mitte) > boden else (lo, mitte)
            self.hals = hi
            self.probe = False
        # The trunk sinks into a gait just as far as the legs need to stay in their joints.
        for name in GANGARTEN:
            if name in ARTEN[art]:
                lo, hi = 0.0, 0.3
                for i in range(9):
                    self.duck[name] = (lo + hi) * 0.5
                    if max(Gang(self, name, u).fehlt for u in zeitpunkte(art, name, ARTEN[art][name]) / ARTEN[art][name]) > 0.0002:
                        lo = self.duck[name]
                    else:
                        hi = self.duck[name]
                self.duck[name] = hi

    def weg(self, name):
        return self.h * {"gehen": 1.17 if self.art == "ochse" else 1.36, "ziehen": 1.17, "traben": 1.86, "rennen": 3.35, "fliehen": 2.85}.get(
            name, 0
        )


class Gang(Haltung):
    def __init__(self, f, name, u):
        super().__init__(f)
        a = tau * u
        h = f.h
        self.fehlt = 0.0
        weg = f.weg(name)
        schnell = name in ("rennen", "fliehen")
        trab = name == "traben"
        liest = name == "lesen"
        sitzt = name == "sitzen" or liest
        liegt = name == "liegen"
        katze, fuchs = f.art == "katze", f.art == "fuchs"
        rind = f.art == "ochse"
        grast = name in ("grasen", "aesen", "wuehlen","fressen")
        # Cattle keep the head down for a long while: down and up take as long as in a clip of 4.85 s, between them time goes on.
        w = u
        if rind and grast:
            k = ARTEN[f.art][name] / 4.85
            w = min(u * k, 0.45) if u < 0.5 else max(1 - (1 - u) * k, 0.55)
        senken = weich(w / 0.235) * weich((1 - w) / 0.211) if grast else 0.0
        weide = senken * (0.98 + 0.019 * sin(4 * a) - 0.108 * max(0, sin(2 * a + 0.41)) ** 6)
        if name == "wuehlen":
            weide = senken * (0.91 + 0.079 * sin(3 * a + 0.26))
        if name=="fressen":
            weide = senken*(.944+.023*sin(5*a)-.074*max(0,sin(2*a+.63))**6)
            if f.art=="schwein": weide*=.684
        if rind and grast:
            # A tuft round the tongue, a jerk, a step of the muzzle to the next one. From the heap it eats higher up, and lifts what it has.
            n = 11 if name == "grasen" else 6
            ruck = max(0, sin(n * a)) ** 5
            weide = senken * (0.985 - 0.05 * ruck) if name == "grasen" else senken * (0.70 - 0.17 * max(0, sin(3 * a - 0.6)) ** 2 - 0.03 * ruck)
        if f.probe:
            senken = weide = 1.0
        ruhen = sin(pi * u) ** 2 if liegt else 0.0
        atem = sin(a + 0.28 * sin(a))
        ruf = (
            kurve(u, (0, 0), (0.11, 0.12), (0.177, 1), (0.26, 0), (0.32, 0.08), (0.413, 1), (0.49, 0), (1, 0))
            if name == "bellen"
            else 0
        )
        hebt = kurve(u, (0, 0), (0.13, 0), (0.245, 1), (0.68, 0.92), (1, 0)) if name == "aufmerken" else 0
        senk = (0.601 if katze else 0.662) * h * liegt
        if rind and liegt:
            senk = 0.485 * h
        neig = -0.78 * sitzt - 0.07 * liegt * (not rind) - 0.057 * ruf + 0.022 * (name == "ziehen")
        if weg:
            senk += h * (-0.065 * sin(a) if schnell else 0.034 * cos(2 * a - 0.9) if trab else 0.019 * cos(2 * a - 0.52))
            neig += 0.118 * sin(a + 1.02) if schnell else 0.018 * sin(2 * a)
        senk += h * f.duck.get(name, 0)
        if liegt or sitzt:
            neig -= (0.049 if sitzt else 0.029) * atem
        # The withers sink as the trunk turns about the haunches.
        beuge = f.sink * weide / abs(f.ort[4, 2] - f.ort[14, 2])
        senk += beuge * abs(f.ort[14, 2])
        self.p[0] = -senk * Y
        if weg:
            self.p[0, 0] = 0.025 * h * sin(a - 0.37)

        self.fk(1, rx(neig + beuge) @ rz(0.027 * sin(a) if weg else 0))
        if sitzt:
            self.p[1] = f.ort[14] * [0, 0.316, 1] + 0.05 * h * Z - self.r[1] @ (f.ort[14] - f.ort[1])
            self.p[1, 0] = 0
        bogen = 0.316 if katze and (sitzt or liegt) else 0.118 * sitzt
        flex = (0.207 * sin(a - 0.12) if f.art == "hund" or fuchs else 0.116 * sin(a)) * schnell
        self.fk(2, rx(-flex - 0.451 * sitzt - 0.32 * (liegt and katze)))
        if liegt and not katze:
            self.p[2] -= 0.057 * h * Y
        if liegt and katze:
            self.p[2] += 0.18 * h * Z
        self.fk(3, rx((flex + bogen) * 0.4))
        self.fk(4, rx((flex + bogen) * 0.6 ))
        if not weg:
            self.p[4, 1] += h * (0.014 if liegt else 0.009) * atem * (1 - senken)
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
        if liest:
            # Line by line, and now and then a look over the page.
            auf = kurve(u, (0, 0), (0.70, 0), (0.76, 1), (0.88, 1), (0.95, 0), (1, 0))
            zeile = 0.30 * (kurve(u, (0, -1), (0.20, 1), (0.25, -1), (0.45, 1), (0.50, -1), (0.70, 1), (0.76, 0), (0.93, 0), (1, -1)))
            nick += 0.62 * (1 - auf) + 0.03 * sin(6 * a) * (1 - auf)
            blick = zeile + 0.38 * auf * sin(a * 4)
        if grast and not rind:
            nick -= 0.043 * senken * max(0.0, sin(5 * a))
        kaut = 0.0
        if rind:
            if grast:
                nick -= 0.05 * senken * ruck
                blick = 0.17 * sin(2 * a + 0.4) * senken + 0.05 * sin(n * a) * senken
                kaut = 0.35 * senken
            elif not weg:
                # Chewing the cud: some fifty times, then it swallows and the next lot comes up.
                kaut = weich((u - 0.10) / 0.04) * weich((0.86 - u) / 0.04)
                blick = 0.20 * sin(a + 0.29) + 0.07 * sin(3 * a)
                nick = 0.03 * sin(2 * a) - 0.13 * sin(pi * np.clip((u - 0.87) / 0.11, 0, 1)) ** 2

        if weg:
            nick += 0.06 * sin(2 * a) + (0.106 if f.art in ("hund", "ochse", "fuchs") else -0.038) + 0.17 * (name == "ziehen")
        if schnell and f.art == "reh":
            nick -= 0.171
        if f.probe:
            nick = blick = 0
        for i, q, s in [(5, 0.70 * f.hals, 0.5), (6, 0.30 * f.hals, 0.3), (7, f.kopf - f.hals, 0.2)]:
            # The body has turned already.
            self.fk(i, ry(s * blick) @ rx(q * weide + s * nick - (beuge if i == 5 else 0)))
        if rind:
            # The lower jaw goes round, not up and down.
            m = tau * u * round(ARTEN[f.art][name] * (0.95 if not grast else 1.4))
            self.fk(8, ry(0.085 * kaut * sin(m)) @ rx(kaut * (0.075 + 0.075 * cos(m))))
        else:
            self.fk(8, rx(0.453 * ruf + 0.082 * weide * max(0, sin(6 * a))))
        for i, s in [(9, 1), (10, -1)]:
            zuck = 0.29 * max(0, sin(a + s)) ** 16
            if rind and not weg:
                # An ear goes at a fly, once left, once right.
                zuck = 0.55 * (max(0, sin(3 * a + 2 * s)) ** 24 * abs(sin(10 * a)))
            self.fk(i, ry(s * (zuck - (0.25 if fuchs else 0.61) * schnell)) @ rz(s * (0.19 * hebt - 0.2 * schnell)) @ rx(-0.55 * schnell * fuchs))
        for i in [11, 12, 13]:
            if sitzt or liegt:
                self.fk(i)
                v = (f.ort[i + 1] if i < 13 else f.daten["spitze"]) - f.ort[i]
                if norm(v) < 1e-5:
                    continue
                dy = np.clip((0.17 if fuchs else 0.063) * h - self.p[i, 1], -0.88 * norm(v), 0.7 * norm(v))
                richtung = ry(
                    (1.02 if katze else 0.86 if fuchs else 0.34) * (i - 10)
                    + (0.413 * sin(2 * a - 0.22) if katze and i == 13 else 0)
                    + (0.31 if katze else 0.05 if fuchs else 0.16) * sin(a - 0.54 * (i - 11))
                ) @ (-Z)
                self.r[i] = rahmen(richtung * sqrt(norm(v) ** 2 - dy * dy) + dy * Y, Y) @ rahmen(v, Y).T
            else:
                wackel = 0.39 * sin((3 if name == "bellen" else 1) * a - 0.54 * (i - 11))
                if f.art != "hund":
                    wackel *= 0.30 if fuchs else 0.48
                if rind and not weg:
                    # It hangs, and then the brush goes round to one flank and to the other.
                    schlag = lambda m: np.exp(-(((u - m - 0.012 * (i - 11)) * ARTEN[f.art][name] / 0.36) ** 2))
                    wackel = 0.05 * sin(a - 0.5 * (i - 11)) + 0.62 * (schlag(0.27) - 0.8 * schlag(0.335) + 0.35 * schlag(0.40) - schlag(0.72) + 0.5 * schlag(0.79))
                self.fk(
                    i,
                    rx(((-0.62 if f.art == "hund" else 0.36 if fuchs else 0.83) if i == 11 else -0.1 if f.art == "hund" else 0.12) * schnell + (0.02 if rind and not weg else 0.07) * sin(a))
                    @ ry(wackel)
                    @ rz(wackel * 0.38),
                )
        for k, i in enumerate((23, 28, 14, 18)):
            vorn = k < 2
            s = (-1) ** k
            phasen, stand = GANGARTEN.get(name, GANGARTEN["gehen"])
            t = (u + phasen[k]) % 1
            q = max(0, (t - stand) / (1 - stand))
            hub = sin(pi * q) ** 1.39 * (1 + 0.149 * cos(pi * q)) if weg else 0
            dz = weg * (stand * 0.5 - t + weich(q))
            if vorn:
                self.fk(i - 1, rx((-0.40 if schnell else -0.66) * dz / h))
                if grast:
                    self.r[i - 1] = rx(-0.11 * weide)
                    # The trunk hangs between the shoulder blades.
                    self.p[i - 1, 1] += 0.25 * f.sink * weide
            self.fk(i)
            ziel = f.ort[i + 3] + dz * Z + (0.32 if schnell else 0.19 if trab else 0.105 if f.art in ("ochse", "schwein") else 0.135) * hub * h * Y
            knick = (1.02 if vorn else -0.56) * hub * (0.72 if f.art in ("ochse", "schwein", "schaf") else 1) - 0.39 * dz / h
            if name == "fliehen" and vorn:
                knick -= 0.37 * dz / h
            zehe = (0.544 if vorn else 0.46) * hub * (1 + 0.76 * cos(pi * q))
            if grast and vorn:
                tritt = weich((w - (0.028 if s > 0 else 0.114)) / 0.103) * weich(
                    ((0.959 if s > 0 else 0.867) - w) / 0.108
                )
                ziel[2] += h * (0.167 if s > 0 else -0.094) * tritt
                ziel[1] += 0.083 * h * sin(pi * tritt)
                knick += 0.26 * sin(pi * tritt)
            if sitzt:
                ziel[2] = self.p[i, 2] + (0.038 * h if vorn else 0.953 * norm(f.lokal[i + 3]))
                if not vorn:
                    knick, zehe = (-1.115 if katze else -1.25), 0.0
            if liegt:
                ziel[2] += h * (
                    (0.324 + 0.062 * s) if vorn and katze else 0.435 if vorn else (0.523 if katze else 0.296)
                )
                if not vorn:
                    ziel[0] *= 1.53
                knick, zehe = (-1.14 if vorn and katze else -1.12 if katze else -1.218), 0.0
            if liegt and rind:
                # On its breast: the forelegs folded under it, one hind leg out to the side.
                if vorn:
                    ziel = np.array([f.ort[i + 2, 0] * 1.05, 0.114, f.ort[i + 1, 2] + 0.315])
                    knick, zehe = 1.46, 0.25
                else:
                    ziel = np.array([s * (0.30 if s > 0 else 0.20), 0.065, f.ort[i + 1, 2] - 0.02])
                    knick, zehe = -1.50, -0.1
                self.bein(i, ziel, (-1 if vorn else 1) * Z + (0.35 * s * X if not vorn else 0 * X) + 0.6 * Y * (not vorn))
                self.r[i + 2] = ry(-0.22 * s) @ rx(knick) if vorn else ry(0.30 * s) @ rx(knick)
                self.fk(i + 3, rx(zehe))
                continue
            if weg:
                # A leg at its limit rolls over the toe first, as the heel lifts.
                weit = 0.9985 * (norm(f.lokal[i + 1]) + norm(f.lokal[i + 2]))
                offen = lambda e: norm(ziel - rx(knick + e) @ f.lokal[i + 3] - self.p[i]) - weit
                if offen(0) > 0:
                    s = 1 if offen(0.02) < offen(-0.02) else -1
                    lo, hi = 0.0, min(np.arange(0, 0.63, 0.04), key=lambda e: max(offen(s * e), 0)) * s
                    for _ in range(18 if offen(hi) <= 0 else 0):
                        e = (lo + hi) * 0.5
                        lo, hi = (e, hi) if offen(e) > 0 else (lo, e)
                    self.fehlt = max(self.fehlt, offen(hi))
                    knick += hi
            self.bein(i, ziel - rx(knick) @ f.lokal[i + 3], (-1 if vorn else 1) * (Z - 0.16 * Y))
            self.r[i + 2] = rx(knick)
            self.fk(i + 3, rx(zehe - knick))

    def nase(self):
        return self.p[7] + self.r[7] @ (self.f.daten["nase"] - self.f.ort[7])


def zeitpunkte(art, name, dauer):
    # Include the exact toe-off and touchdown keys.
    if name in GANGARTEN or name == "flattern":
        if art in ("huhn", "kraehe"):
            phasen, stand = [0, 0.5], 0.42 if name in ("rennen", "flattern") else 0.55
        else:
            phasen, stand = GANGARTEN[name]
        kontakt = [(q - p) % 1 for p in phasen for q in (0, stand)]
    elif name in ("huepfen", "auffliegen", "fliegen", "landen", "picken"):
        kontakt = {"huepfen": [0.2, 0.8], "auffliegen": [0.2], "landen": [0.625], "picken": [0.171, 0.345, 0.744]}.get(name, [])
    else:
        return np.linspace(0, dauer, round(dauer * 30) + 1)
    u = np.linspace(0, 1, round(dauer * 60) + 1)
    return np.unique(np.round(np.r_[u, kontakt], 8)) * dauer


def tiere():
    d = Datei()
    clips = {}
    figuren = {}
    nasen = {}
    with np.load(VORLAGE / "tiere.npz") as quelle:
        for art, namen in ARTEN.items():
            if art + "_ort" not in quelle:
                continue
            vogel = art in ("huhn", "kraehe")
            f = (Vogel if vogel else Vierbeiner)(d, art, quelle)
            figuren[art] = f
            # Where the breath comes out, seen from the bone of the head: nase, or nase_VARIANT.
            for k, ort in f.daten.items():
                if k.startswith("nase"):
                    nasen[art + k[4:]] = np.round(ort - f.ort[7], 4).tolist()
            if art == "kraehe":
                folge = ("sitzen", "huepfen", "auffliegen", "fliegen", "gleiten", "landen", "sitzen")
                for vorher, nachher in zip(folge, folge[1:]):
                    a, b = Flug(f, vorher, 1), Flug(f, nachher, 0)
                    assert np.allclose(a.p, b.p) and np.allclose(a.r, b.r) and a.falten == b.falten
            for name, dauer in namen.items():
                zeiten = zeitpunkte(art, name, dauer)
                bilder = [(Flug if vogel else Gang)(f, name, t / dauer) for t in zeiten]
                schleife = name not in ("auffliegen", "landen")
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
    for zug in ("ochse_gehen", "ochse_ziehen"):
        clips[zug].update(geraet="joch", hand="schulter", knochen="ochse_neck1", ort=[0, 0.341, 0.062])
    d.schreiben("tiere.glb", lambda pfad: pruefen(pfad, clips, figuren))
    (ZIEL / "tiere.json").write_text(
        json.dumps(
            dict(achsen="Meter, +Y oben, +Z vorwärts, +X links.", nasen=nasen, clips=clips), indent=2, ensure_ascii=False
        )
        + "\n"
    )


if __name__ == "__main__":
    tiere()
