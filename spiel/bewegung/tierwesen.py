"""The nine kinds of beast: bones, bodies and paint. Metres, +Y up, +Z ahead, +X to the left.

Runs by hand, it needs more than the daily build and takes a minute or two a kind:
  ./tierwesen.sh [schaf hund ...]   models these anew and puts all together into vorlage/tiere.npz and the five sheets
"""

import os
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image

from tierform import Leib, Teil, Zotten, _alle, bauen, beulen, eins, flecken, misch, rauschen, striche, stufe, uhr, X, Y, Z

HIER = Path(__file__).resolve().parent
LAGER = Path.home() / ".cache/auenwacht-werk/tierwesen"
# Where each kind is painted: sheet, left, top, width, height.
PLATZ = dict(
    ochse=("rind", 0, 0, 2048, 1024), schaf=("hof", 0, 0, 1024, 1024),
    hund=("rudel", 0, 0, 2048, 2048), katze=("klein", 0, 0, 1024, 512), huhn=("klein", 0, 512, 1024, 512),
    schwein=("wild", 0, 0, 1024, 1024), reh=("wild", 1024, 0, 640, 1024), kraehe=("wild", 1664, 0, 384, 1024),
    fuchs=("scheu", 0, 0, 1024, 1024),
)
BOGEN = dict(rind=(2048, 1024), hof=(1024, 1024), klein=(1024, 1024), rudel=(2048, 2048), wild=(2048, 1024), scheu=(1024, 1024))


def c(*rgb):
    return np.array(rgb, float)


def gestell(mitte, hinten, vorn, ohr):
    """The 32 bones of a quadruped in the order the gaits expect. Limbs are given for the left."""
    g = {"root": (None, (0, 0, 0))}
    for name, vater in (("body", "root"), ("hips", "body"), ("spine", "body"), ("chest", "spine"), ("neck1", "chest"), ("neck2", "neck1"), ("head", "neck2"), ("jaw", "head")):
        g[name] = (vater, (0, *mitte[name]))
    for s, z in (("_l", 1), ("_r", -1)):
        g["ear" + s] = ("head", (ohr[0] * z, ohr[1], ohr[2]))
    for i, vater in ((1, "hips"), (2, "tail1"), (3, "tail2")):
        g[f"tail{i}"] = (vater, (0, *mitte[f"tail{i}"]))
    for s, z in (("_l", 1), ("_r", -1)):
        v = "hips"
        for name, o in zip(("thigh", "shin", "hock", "hoof"), hinten):
            g[name + s] = (v, (o[0] * z, o[1], o[2]))
            v = name + s
    for s, z in (("_l", 1), ("_r", -1)):
        v = "chest"
        for name, o in zip(("scap", "upper", "fore", "cannon", "toe"), vorn):
            g[name + s] = (v, (o[0] * z, o[1], o[2]))
            v = name + s
    return g


def keule(l, a, r, k):
    """Haunch and lower thigh, flowing into the flank."""
    x = np.array([0.82, 1, 1])
    hinter = a[0] * 0.35 + a[1] * 0.65 - Z * r[0] * 0.32
    l.kegel(a[0] * x + [0, r[0] * 0.05, 0], hinter * x, r[0] * 0.88, r[0] * 0.60, ("thigh_l", "thigh_l"), k * 3.2, (0.62, 1), oben=Z, beide=True, tag="bein")
    l.kegel(a[0] * x, a[1], r[0] * 0.86, r[1], ("thigh_l", "shin_l"), k * 2.4, (0.62, 1), oben=Z, beide=True, tag="bein")
    m = a[1] * 0.55 + a[2] * 0.45
    l.kegel(a[1], m, r[1], (r[1] + r[2]) * 0.52, ("shin_l", "shin_l"), k * 1.2, (0.78, 1), oben=Z, beide=True, tag="bein")
    l.kegel(m, a[2], (r[1] + r[2]) * 0.52, r[2], ("shin_l", "hock_l"), k * 0.8, (0.78, 1), oben=Z, beide=True, tag="bein")


def schulter(l, b, r, k):
    x = np.array([0.72, 1, 1])
    l.kegel((b[0] * 0.62 + b[1] * 0.38) * x, b[1] * x, r[0] * 0.70, r[0] * 0.78, ("scap_l", "upper_l"), k * 2.6, (0.52, 1), oben=Z, beide=True, tag="bein")
    l.kegel(b[1] * [0.84, 1, 1], b[2], r[0] * 0.86, r[1], ("upper_l", "fore_l"), k * 2.6, (0.66, 1), oben=Z, beide=True, tag="bein")


def hufbeine(l, hinten, vorn, huf, k=0.03):
    """Legs with cloven hooves. Radii: thigh knee hock fetlock, and shoulder elbow wrist fetlock."""
    o = l.o
    a = [o(n + "_l") for n in ("thigh", "shin", "hock", "hoof")]
    keule(l, a, hinten, k)
    # The heel stands out behind the hock.
    l.kegel(a[2] + [0, hinten[2] * 0.5, -hinten[2] * 0.25], a[3], hinten[2] * 0.92, hinten[3], ("hock_l", "hoof_l"), k * 0.5, (0.86, 1), oben=Z, beide=True, tag="bein")
    b = [o(n + "_l") for n in ("scap", "upper", "fore", "cannon", "toe")]
    schulter(l, b, vorn, k)
    l.kegel(b[2], b[3], vorn[1], vorn[2], ("fore_l", "cannon_l"), k * 0.7, (0.86, 1), oben=Z, beide=True, tag="bein")
    l.kegel(b[3], b[4], vorn[2] * 0.95, vorn[3], ("cannon_l", "toe_l"), k * 0.5, (0.9, 1), oben=Z, beide=True, tag="bein")
    for gelenk, r in ((a[3], hinten[3]), (b[4], vorn[3])):
        n = "hoof_l" if gelenk is a[3] else "toe_l"
        l.kegel(gelenk, gelenk + [0, -gelenk[1] * 0.38, huf * 0.30], r * 1.06, r * 0.86, n, k * 0.4, beide=True, tag="fessel")
        for s in (-1, 1):
            # Two claws, flat on the ground.
            m = gelenk + [s * huf * 0.42, 0, 0]
            l.kegel([m[0], huf * 0.78, m[2] + huf * 0.16], [m[0] * 1.0, huf * 0.40, m[2] + huf * 1.12], huf * 0.60, huf * 0.40, n, huf * 0.10, (0.85, 1), beide=True, tag="huf")


class Kopf:
    """Places on a lofted head: along it, above its line, to the side."""

    def __init__(self, a, b):
        self.a, self.b = np.asarray(a, float), np.asarray(b, float)
        self.w = eins(self.b - self.a)
        self.v = np.cross(self.w, X)
        if self.v[1] < 0:
            self.v = -self.v
        self.l = np.linalg.norm(self.b - self.a)

    def __call__(self, t, hoch=0.0, seite=0.0):
        return self.a + self.w * t * self.l + self.v * hoch + X * seite

    def lage(self, p):
        d = p - self.a
        return d @ self.w / self.l, d @ self.v, d[:, 0]


class Maler:
    iris, lid = c(150, 92, 34), c(42, 28, 22)
    pupille = (0.55, 0.62)

    def auge(self, k):
        x, y = k.s, k.t
        r = np.hypot(x, y)
        f = np.tile(self.iris, (len(x), 1))
        f = misch(f * 0.55, f * 1.35, stufe(0.5, -0.7, y) * 0.8 + 0.2)
        f = misch(f, c(16, 11, 10), stufe(1.05, 0.92, np.hypot(x / self.pupille[0], y / self.pupille[1])))
        f = misch(f, c(22, 14, 11), stufe(0.86, 1.04, r))
        f = misch(f, c(120, 96, 80), stufe(1.12, 1.24, r) * 0.45)
        f = misch(f, self.lid, stufe(1.3, 1.45, r))
        # The light it always holds.
        f = misch(f, c(255, 252, 240), stufe(0.27, 0.19, np.hypot(x + 0.28 * (1 if k.links else -1), y - 0.38)))
        f = misch(f, c(190, 200, 214), stufe(0.16, 0.08, np.hypot(x - 0.3 * (1 if k.links else -1), y + 0.36)) * 0.7)
        return np.column_stack([f, np.zeros(len(f))])

    def teil(self, name, k):
        return self.auge(k) if name == "auge" else getattr(self, name)(k)

    def lidrand(self, f, k, weit=1.45, farbe=None):
        """Dark skin round the eye."""
        m, r, _ = k.leib.auge
        d = np.linalg.norm(np.column_stack([abs(k.p[:, 0]), k.p[:, 1:]]) - m, axis=1) / r
        return misch(f, self.lid if farbe is None else farbe, stufe(weit, 1.08, d) * 0.88)


def licht(k, tief=0.5, oben=0.10):
    """Crevices darken warmly, the back catches the sky."""
    return (1 - tief * k.zu ** 1.3)[:, None] * (1 - oben * 0.7 + oben * k.n[:, 1])[:, None] * misch(c(1, 1, 1), c(1.03, 0.97, 0.9), k.zu)


# ------------------------------------------------------------------ sheep


def schaf_leib(jung=False):
    ohr = (0.052, 0.905, 0.497)
    g = gestell(
        dict(body=(0.55, 0), hips=(0.665, -0.27), spine=(0.70, -0.03), chest=(0.68, 0.2), neck1=(0.665, 0.30), neck2=(0.77, 0.40), head=(0.875, 0.475), jaw=(0.815, 0.53), tail1=(0.68, -0.43), tail2=(0.58, -0.47), tail3=(0.48, -0.48)),
        [(0.10, 0.605, -0.33), (0.118, 0.40, -0.235), (0.10, 0.232, -0.385), (0.096, 0.058, -0.345)],
        [(0.085, 0.70, 0.2), (0.105, 0.52, 0.285), (0.105, 0.375, 0.2), (0.097, 0.19, 0.225), (0.094, 0.058, 0.24)],
        ohr,
    )
    l = Leib("schaf", g)
    w = 0.72 if jung else 1.0
    hufbeine(l, [0.09, 0.062, 0.034, 0.0255], [0.075, 0.05, 0.031, 0.0255], 0.030)
    # Fleece: a barrel, a full neck, breeches.
    mitte = 0.635 if not jung else 0.655
    kurve = {
        0: (0.02, -0.02, 0.02), 0.03: (0.115, -0.08, 0.10), 0.12: (0.205, -0.17, 0.19), 0.3: (0.245, -0.262, 0.25), 0.55: (0.25, -0.285, 0.262),
        0.78: (0.262, -0.25, 0.232), 0.92: (0.235, -0.165, 0.17), 0.985: (0.13, -0.08, 0.09), 1: (0.02, -0.02, 0.02),
    }
    kurve = {t: tuple(np.array(v) * [w, w, w]) for t, v in kurve.items()}
    l.rumpf((0, mitte, -0.52 if not jung else -0.46), (0, mitte + 0.01, 0.46 if not jung else 0.42), kurve, [(0.1, "hips"), (0.3, "hips"), (0.5, "spine"), (0.68, "chest"), (0.98, "neck1")], 0.03, 2.1, wolle=True, tag="vlies")
    l.kette([(0, 0.70, 0.27), (0, 0.785, 0.375), (0, 0.86, 0.425)], [0.20 * w, 0.150 * w, 0.090 * w], ["neck1", "neck2", "head"], 0.09, wolle=True, tag="vlies", flach=(0.9, 1))
    l.kegel((0.09, 0.60, -0.36), (0.112, 0.43, -0.27), 0.135 * w, 0.082 * w, ("thigh_l", "shin_l"), 0.08, (0.75, 1), oben=Z, wolle=True, beide=True, tag="vlies")
    l.kegel((0.08, 0.60, 0.25), (0.10, 0.43, 0.225), 0.125 * w, 0.076 * w, ("upper_l", "fore_l"), 0.08, (0.8, 1), oben=Z, wolle=True, beide=True, tag="vlies")
    l.kette([(0, 0.70, -0.45), (0, 0.61, -0.515), (0, 0.50, -0.525)], [0.055 * w, 0.055 * w, 0.042 * w], ["tail1", "tail2", "tail3"], 0.04, wolle=True, tag="vlies", flach=(1.1, 0.9))
    # Head: broad brow, curved nose, small mouth.
    gross = 1.16 if jung else 1.0
    a, b = np.array([0, 0.888, 0.425]), np.array([0, 0.752, 0.722])
    b = a + (b - a) * (0.86 if jung else 1.0)
    l.kopf = kopf = Kopf(a, b)
    l.rumpf(a, b, {t: tuple(np.array(v) * gross) for t, v in {
        0: (0.01, -0.01, 0.01), 0.06: (0.045, -0.045, 0.044), 0.22: (0.066, -0.076, 0.066), 0.40: (0.063, -0.092, 0.063), 0.60: (0.057, -0.068, 0.048),
        0.80: (0.049, -0.05, 0.0425), 0.93: (0.036, -0.043, 0.039), 1: (0.006, -0.018, 0.012)}.items()},
        [(0, "head"), (1, "head")], 0.02, 2.25, tag="kopf")
    l.kegel(kopf(0.33, -0.055, 0.03), kopf(0.86, -0.038, 0.0), 0.04 * gross, 0.026 * gross, "jaw", 0.02, tag="kopf")
    # Brow over the eye, cheekbone below.
    l.kegel(kopf(0.29, 0.043, 0.052), kopf(0.42, 0.036, 0.052), 0.017 * gross, 0.012 * gross, "head", 0.02, tag="kopf", beide=True)
    # Mouth and nostrils.
    l.kette([kopf(0.965, -0.027, 0.0), kopf(0.91, -0.026, 0.030 * gross), kopf(0.77, -0.018, 0.046 * gross)], [0.0045, 0.0045, 0.003], ["head"] * 3, 0.004, weg=True, beide=True)
    l.kegel(kopf(0.955, 0.014, 0.014), kopf(0.90, 0.021, 0.034), 0.006, 0.004, "head", 0.006, weg=True, beide=True)
    # Woolly cap down to the brow.
    l.kegel(kopf(0.0, 0.020), kopf(0.17, 0.050), 0.052 * gross, 0.026 * gross, "head", 0.04, (1.1, 0.9), wolle=True, tag="vlies")
    l.packen()
    l.lupe = [(kopf(0.55), 0.22, 1.75)]
    l.fein = None
    l.mass = 0.9
    vorab(l, 0.012)
    am_kopf = lambda p: 0.30 + 0.70 * stufe(0.10, 0.30, np.linalg.norm(p - kopf(0.15), axis=1))
    huegel = beulen(l, 0.062, 0.030, wo=lambda p: l.felder(p)[1] < 0.004, rund=1.0)
    l.beule = lambda p: huegel(p) * am_kopf(p)
    l.fein_wolle = True
    l.wolle_k = 0.006
    l.augen(kopf(0.385, 0.026, 0.066 * gross), 0.0195 * (1.12 if jung else 1), richtung=(0.86, 0.14, 0.46))
    ohr = np.array(ohr)
    form = lambda t: (np.sin(np.pi * min(1, t * 0.93 + 0.07) ** 0.8) ** 0.75)
    l.blatt("ohr", ohr + [-0.006, 0.0, 0], ohr + [0.125 * gross, -0.026, 0.004], 0.034 * gross, (0.05, 0.25, 1), "ear_l", biegen=-0.10, hohl=0.55, form=form, lang=6, quer=4, beide=True, dick=0.012)
    l.fern = ("ohr",)
    return l


def vorab(l, zelle):
    """A quick skin to scatter things on."""
    p, _ = l.gitter(zelle)
    r = np.random.default_rng(1)
    l.fein = l.anlegen(np.concatenate([p, p + r.normal(size=p.shape) * zelle * 0.4]), 2)
    uhr(f"{len(l.fein)} Punkte Haut")


class Schaf(Maler):
    iris, lid = c(196, 148, 62), c(44, 31, 26)
    pupille = (0.78, 0.36)

    def __init__(self, l):
        self.l = l
        wo = lambda p: (lambda d: d[1] < d[0] + 0.004)(l.felder(p))
        vorab(l, 0.008)
        self.locken = Zotten(l, 0.0135, 0.02, 0.02, "locke", wo=wo, weit=0.0165)

    def haut(self, k):
        p, n = k.p, k.n
        nb = self.locken.nachbarn(p)
        z = self.locken(p, n, nb)
        hier = np.clip((k.d0 - k.d1) / 0.006 + 0.5, 0, 1)
        gross = np.clip(self.l.beule(p) / 0.036, 0, 1.1)
        fein = rauschen(p, 26, 4)
        hoch = z[:, 2]
        # Wool: honey in the clefts, cream on the curls, a little dirt at the belly.
        t = np.clip(0.42 * hoch + 0.52 * gross + 0.16 * (fein - 0.5), 0, 1)
        f = misch(c(168, 132, 90), c(238, 220, 184), stufe(0.12, 0.62, t))
        f = misch(f, c(255, 246, 224), stufe(0.55, 0.95, t))
        f = f * (0.93 + 0.14 * self.locken.los[z[:, 0].astype(int)])[:, None]
        f = misch(f, c(176, 146, 104), stufe(0.52, 0.36, p[:, 1]) * 0.4 * rauschen(p, 9, 8))
        f *= licht(k, 0.38, 0.16)
        # Face and legs: short smooth hair.
        s = striche(p, k.f, 260, 0.03, 2)
        t, h, x = self.l.kopf.lage(p)
        g = misch(c(214, 188, 150), c(244, 226, 194), s)
        am_kopf = k.tag("kopf")
        nase = stufe(0.80, 0.98, t) * am_kopf
        g = misch(g, c(196, 142, 122), nase * 0.75)
        g = misch(g, g * c(0.86, 0.8, 0.74), stufe(0.42, 0.75, t) * am_kopf * stufe(0.0, 0.05, h) * 0.6)
        g = misch(g, c(70, 40, 36), stufe(0.0035, -0.004, k.d0 * 0 + mundtiefe(k)) * 0.85)
        g = self.lidrand(g, k)
        g = misch(g, c(74, 58, 48), stufe(0.45, 0.6, k.tag("huf")))
        g = g * misch(c(1, 1, 1), c(0.8, 0.74, 0.68), stufe(0.2, 0.03, p[:, 1]))
        g *= licht(k, 0.55, 0.10)
        f = misch(g, f, hier)
        lo = self.locken

        def relief(q, m):
            w = lo(q, m, nb)[:, 2] * 0.0062
            return misch((striche(q, k.f, 260, 0.03, 2) - 0.5) * 0.0016, w, hier)

        return np.column_stack([f, hier]), relief

    def ohr(self, k):
        s = striche(k.p, np.tile(X, (len(k.p), 1)), 240, 0.02, 5)
        f = misch(c(222, 160, 138), c(236, 204, 172), np.clip(abs(k.t) ** 1.5 + 0.25 * s, 0, 1))
        return np.column_stack([f * misch(0.72, 1.0, k.s)[:, None], np.zeros(len(f))])

    def ohr_hinten(self, k):
        s = striche(k.p, np.tile(X, (len(k.p), 1)), 240, 0.02, 5)
        return np.column_stack([misch(c(214, 188, 150), c(246, 230, 200), s), np.zeros(len(s))])


def mundtiefe(k):
    """Negative inside mouth and nostrils."""
    l = k.leib
    g, r = l.packen()
    d, lang = np.empty((len(k.p), len(l.solide))), np.empty((len(k.p), len(l.solide)))
    _alle(np.ascontiguousarray(k.p), *g, d, lang)
    weg = [i for i, s in enumerate(l.solide) if s["v"] < 0 and s["m"][1] < 0.012]
    return d[:, weg].min(1) if weg else np.ones(len(k.p))


def schaf():
    a = schaf_leib()
    j = schaf_leib(jung=True)
    j.farbdichte = 0.62
    return a, [("", a, Schaf(a), (6000, 1500, 300), 0.0075), ("lamm", j, Schaf(j), (3600, 1000, 260), 0.0085)]


# ------------------------------------------------------------------ hair in general


class Fell(Maler):
    """Coat in near white, the game dyes it. Alpha 0 keeps a colour of its own: markings, skin, hooves."""

    strich = (240, 0.035, 0.0014)
    zotte = dict(d=0.018, lang=0.05, breit=0.011)
    zotte_hoch = 0.004
    kontrast = 1.0
    hufe = c(62, 50, 44)

    def __init__(self, l, zelle=0.008):
        self.l = l
        vorab(l, zelle)
        self.haare = Zotten(l, **self.zotte)

    def haut(self, k):
        p, n = k.p, k.n
        nb = self.haare.nachbarn(p)
        z = self.haare(p, n, nb)
        f_, lang, amp = self.strich
        s = striche(p, k.f, f_, lang, 2)
        k.los = np.where(z[:, 0] >= 0, self.haare.los[z[:, 0].astype(int)], 0.5)
        k.s, k.z = s, np.where(z[:, 0] >= 0, z[:, 3], 0.4)
        k.tz, k.hz, k.xz = self.l.kopf.lage(p)
        k.kopf = k.tag("kopf")
        k.y, k.zz, k.x = p[:, 1], p[:, 2], p[:, 0]
        glatt = self.glatt(k)
        # Painted light: roots dark, tips pale, each wisp a shade of its own.
        hell = 0.80 + 0.13 * s + self.kontrast * (0.24 * (k.z - 0.5) + 0.09 * (k.los - 0.5)) * (1 - glatt)
        f, a = self.farben(k)
        f = f * hell[:, None]
        f, a = self.kleines(k, f, a)
        f = f * licht(k, 0.5, 0.14)
        haare, hoch = self.haare, self.zotte_hoch * (1 - glatt)
        fluss = k.f

        def relief(q, m):
            w = haare(q, m, nb)
            return (striche(q, fluss, f_, lang, 2) - 0.5) * amp * (1 - 0.6 * glatt) + np.where(w[:, 0] >= 0, w[:, 3], 0.4) * hoch

        return np.column_stack([f, np.clip(a, 0, 1)]), relief

    def glatt(self, k):
        """Where the hair lies short: face and lower legs."""
        return np.clip(k.kopf * stufe(0.1, 0.5, k.tz) + k.tag("bein", "fessel", "huf") * 0.75, 0, 1)

    def kleines(self, k, f, a):
        """Mouth, eyes and feet."""
        zu = stufe(0.0035, -0.004, mundtiefe(k)) * 0.85
        f, a = misch(f, c(58, 32, 28), zu), a * (1 - zu)
        g = self.lidrand(f, k)
        weg = np.clip(abs(g - f).sum(1) / 60, 0, 1)
        h = stufe(0.42, 0.6, k.tag("huf"))
        s = striche(k.p, np.tile(Y, (len(k.p), 1)), 160, 0.03, 7)
        g = misch(g, misch(self.hufe * 0.72, self.hufe * 1.3, s), h)
        return g, a * (1 - np.maximum(weg, h))

    def nase(self, k, f, a, m, farbe):
        """Bare wet skin with a fine grain."""
        korn = rauschen(k.p, 420, 6, 1)
        return misch(f, farbe * (0.82 + 0.36 * korn)[:, None], m), a * (1 - np.clip(m, 0, 1))

    def ohr(self, k):
        s = striche(k.p, np.tile(eins([0.8, 0.5, 0.2]), (len(k.p), 1)), 300, 0.02, 5)
        f = misch(self.ohrfarbe * 0.72, self.ohrfarbe * 1.12, 0.3 * s + 0.7 * k.s)
        rand = stufe(0.62, 0.95, abs(k.t))
        return np.column_stack([misch(f, c(214, 208, 200) * (0.8 + 0.3 * s)[:, None], rand), rand])

    ohrfarbe = c(206, 148, 128)

    def ohr_hinten(self, k):
        s = striche(k.p, np.tile(eins([0.8, 0.5, 0.2]), (len(k.p), 1)), 260, 0.02, 5)
        return np.column_stack([c(212, 206, 198) * (0.72 + 0.34 * s)[:, None], np.ones(len(s))])

    def straehne(self, k):
        if not hasattr(self, "wurzeln"):
            self.wurzeln = {}
        if k.nr not in self.wurzeln:
            p = self.l.anlegen(self.l.teile[k.nr].p[:1], 3)
            self.wurzeln[k.nr] = self.haut(self.l.hautpunkte(p, 0.006))[0][0]
        s = striche(k.p, np.tile(eins([0.1, 0.9, -0.3]), (len(k.p), 1)), 420 / (self.l.mass * 1.4), 0.03 * self.l.mass, 5)
        w = self.wurzeln[k.nr]
        return np.column_stack([w[:3] * (0.80 + 0.30 * k.s + 0.18 * (s - 0.5))[:, None], np.full(len(s), w[3])])


def straehnen(l, orte, richtung, lang, breit, knochen, biegen=0.0, wild=0.25, saat=1, name="straehne", stufen=2):
    """Wisps that stand off the skin. orte: points on it; richtung, lang, breit: one, or a function of the point."""
    z = np.random.default_rng(saat)
    for p in orte:
        n, _ = l.neigung(p[None], 0.004)
        r = np.asarray(richtung(p) if callable(richtung) else richtung, float) + z.normal(size=3) * wild
        la = (lang(p) if callable(lang) else lang) * z.uniform(0.8, 1.25)
        quer = np.cross(r, n[0]) + z.normal(size=3) * 0.2
        g = l.gewichte(p[None])[0] if knochen is None else None
        l.blatt(name, p - eins(r) * la * 0.12, p + eins(r) * la, breit, np.cross(quer, r), knochen or l.namen[int(g[: len(l.namen)].argmax())], biegen=biegen * z.uniform(0.6, 1.4), form=lambda t: np.sqrt(max(0, 1 - t)) * min(1, 0.55 + 2 * t), lang=stufen, quer=2, hohl=0.35)


# ------------------------------------------------------------------ ox


# What sets the kinds of cattle apart, as factors on the ox: depth of belly, width, neck, head, length of the face, horns.
RINDER = {
    "": dict(bauch=1.0, breit=1.0, hals=1.0, kopf=1.0, lang=1.0, horn=1.0),
    "stier": dict(bauch=1.04, breit=1.13, hals=1.32, kopf=1.08, lang=0.92, horn=0.72),
    "kalb": dict(bauch=0.70, breit=0.80, hals=0.94, kopf=1.20, lang=0.70, horn=0.0),
}


def ochse_leib(wer=""):
    m = RINDER[wer]
    stier, kalb = wer == "stier", wer == "kalb"
    ohr = (0.122, 1.435, 1.20)
    g = gestell(
        dict(body=(1.048, 0), hips=(1.298, -0.569), spine=(1.275, -0.057), chest=(1.23, 0.478), neck1=(1.13, 0.80), neck2=(1.265, 1.06), head=(1.40, 1.235), jaw=(1.27, 1.30), tail1=(1.385, -0.93), tail2=(1.24, -1.005), tail3=(0.91, -1.02)),
        [(0.20, 1.161, -0.67), (0.235, 0.80, -0.515), (0.185, 0.505, -0.80), (0.178, 0.137, -0.775)],
        [(0.165, 1.33, 0.50), (0.205, 1.0, 0.70), (0.21, 0.735, 0.545), (0.185, 0.405, 0.575), (0.178, 0.137, 0.585)],
        ohr,
    )
    l = Leib("ochse", g)
    l.mass = 1.7
    # Above the line, below it, half the width. The back is straight from the withers to the hooks.
    rumpf = {
        0: (0.10, 0.0, 0.03), 0.03: (0.215, -0.12, 0.13), 0.10: (0.245, -0.27, 0.225), 0.21: (0.260, -0.37, 0.29), 0.36: (0.305, -0.455, 0.325), 0.52: (0.312, -0.505, 0.35),
        0.68: (0.318, -0.50, 0.33), 0.81: (0.318, -0.46, 0.265), 0.92: (0.27, -0.36, 0.205), 0.985: (0.16, -0.2, 0.12), 1: (0.02, -0.02, 0.02)}
    vorn = lambda t: 1 + (0.10 * float(stufe(0.5, 0.8, t)) if stier else 0)
    l.rumpf((0, 1.10, -0.985), (0, 1.10 + 0.03 * kalb, 0.83 - 0.10 * kalb), {t: (o * (1 + (0.12 * float(stufe(0.55, 0.8, t)) if stier else 0)), u * m["bauch"], b * m["breit"] * vorn(t)) for t, (o, u, b) in rumpf.items()},
        [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.05, 2.15, tag="rumpf")
    d = 0.86 if kalb else 1.0
    hufbeine(l, [0.25 * d, 0.135 * d, 0.070 * d, 0.053 * d], [0.20 * d * m["breit"] ** 0.5, 0.108 * d, 0.066 * d, 0.052 * d], 0.060 * d, 0.075)
    # Hook bones, tail root and brisket.
    l.kegel((0.10, 1.325, -0.50), (0.225, 1.30, -0.545), 0.06, 0.048, "hips", 0.10, beide=True, tag="rumpf")
    l.kegel((0, 1.335, -0.78), (0, 1.365, -0.95), 0.06, 0.045, "hips", 0.08, tag="rumpf")
    if not kalb:
        l.kegel((0, 0.80, 0.62), (0, 0.85, 0.80), 0.14, 0.09 * m["hals"], "chest", 0.12, (0.75, 1), tag="rumpf")
    # The neck is slim where the head sits on, so that the jaw stands out before the throat.
    h = m["hals"]
    l.kette([(0, 1.10, 0.48), (0, 1.20, 0.86), (0, 1.30, 1.07), (0, 1.375, 1.20)], [0.265 * (0.5 + 0.5 * h), 0.198 * h, 0.142 * h, 0.112 * h**0.5], ["chest", "neck1", "neck2", "head"], 0.08, flach=(0.62, 1), tag="hals")
    if stier:
        l.kette([(0, 1.30, 0.50), (0, 1.37, 0.72), (0, 1.41, 0.94), (0, 1.44, 1.10)], [0.15, 0.155, 0.13, 0.08], ["chest", "neck1", "neck1", "neck2"], 0.10, flach=(0.8, 1), tag="hals")
    if not kalb:
        # The fold below the throat hangs loose.
        l.kette([(0, 0.86, 0.80), (0, 0.955, 0.965), (0, 1.075, 1.075), (0, 1.20, 1.16)], [0.115 * h, 0.085 * h, 0.055, 0.035], ["chest", "neck1", "neck2", "neck2"], 0.09, flach=(0.28, 1), tag="hals")
    # The head: broad between the horns, a straight nose, a deep jaw, a wide square muzzle.
    q = m["kopf"]
    a, b = np.array([0, 1.485, 1.205]), np.array([0, 1.005, 1.60])
    l.kopf = kopf = Kopf(a, a + (b - a) * q * m["lang"])
    l.rumpf(kopf.a, kopf.b, {t: tuple(np.array(v) * q) for t, v in {
        0: (0.02, -0.03, 0.055), 0.05: (0.068, -0.08, 0.112), 0.16: (0.090, -0.135, 0.134), 0.31: (0.088, -0.178, 0.128), 0.44: (0.078, -0.168, 0.106), 0.58: (0.068, -0.128, 0.086),
        0.72: (0.067, -0.108, 0.090), 0.84: (0.079, -0.114, 0.112), 0.94: (0.075, -0.108, 0.112), 0.985: (0.054, -0.082, 0.092), 1: (0.02, -0.04, 0.05)}.items()}, [(0, "head"), (1, "head")], 0.04, 2.5, tag="kopf")
    # Round cheek, lower jaw with the chin, brow.
    l.kegel(kopf(0.26, -0.095 * q, 0.062 * q), kopf(0.45, -0.105 * q, 0.045 * q), 0.082 * q, 0.062 * q, "head", 0.035, (0.62, 1), oben=l.kopf.v, beide=True, tag="kopf")
    l.kegel(kopf(0.38, -0.108 * q), kopf(0.90, -0.076 * q), 0.068 * q, 0.050 * q, "jaw", 0.03, (1.15, 1), oben=l.kopf.v, tag="kopf")
    l.kegel(kopf(0.25, 0.062 * q, 0.092 * q), kopf(0.40, 0.046 * q, 0.10 * q), 0.034 * q, 0.022 * q, "head", 0.035, beide=True, tag="kopf")
    # Poll with the horn sockets, on a calf two buds under the hair.
    if kalb:
        l.kegel(kopf(0.05, 0.045 * q, 0.03), kopf(0.06, 0.058 * q, 0.090 * q), 0.040, 0.026, "head", 0.035, beide=True, tag="kopf")
    else:
        l.kegel(kopf(0.045, 0.045 * q, 0), kopf(0.045, 0.045 * q, 0.108 * q), 0.052, 0.046, "head", 0.04, beide=True, tag="kopf")
    # Curls that fall over the brow.
    for x, y, t in ((0.0, 0.070, 0.25), (0.05, 0.066, 0.19), (-0.045, 0.066, 0.21)):
        l.kegel(kopf(0.03, y * q, x * 0.7 * q), kopf(t * (1.25 if stier else 1), (y + 0.022) * q, x * q), 0.036 * q, 0.014, "head", 0.022, (1.3, 0.8), oben=l.kopf.v, tag="kopf")
    # Mouth and nostrils.
    l.kette([kopf(0.99, -0.052 * q, 0.0), kopf(0.95, -0.054 * q, 0.062 * q), kopf(0.76, -0.048 * q, 0.092 * q)], [0.007, 0.007, 0.004], ["head"] * 3, 0.006, weg=True, beide=True)
    l.kegel(kopf(0.99, 0.004, 0.046 * q), kopf(0.92, 0.034 * q, 0.092 * q), 0.017 * q, 0.009, "head", 0.012, weg=True, beide=True)
    l.kette([(0, 1.375, -0.94), (0, 1.29, -1.005), (0, 1.10, -1.022), (0, 0.80, -1.025), (0, 0.62, -1.03)], [0.048, 0.038, 0.028, 0.023, 0.026], ["tail1", "tail2", "tail2", "tail3", "tail3"], 0.03, tag="schwanz")
    l.kette([(0, 0.66, -1.03), (0, 0.53, -1.035), (0, 0.36, -1.04)], [0.028, 0.052 * d, 0.012], ["tail3"] * 3, 0.02, tag="quaste")
    l.spitze = (0, 0.40, -1.04)
    l.lupe = [(kopf(0.55), 0.42, 1.55)]
    l.packen()
    l.augen(kopf(0.345, 0.024 * q, 0.126 * q), 0.031 * (1.18 if kalb else 1), richtung=(0.84, 0.16, 0.5))
    if not kalb:
        # Out of the poll to the side, forward and up.
        from scipy.interpolate import CubicSpline

        n = m["horn"]
        w = np.array([(0.075, 1.487, 1.195), (0.175, 1.492, 1.20), (0.265, 1.505, 1.235), (0.325, 1.56, 1.285), (0.340, 1.65, 1.315), (0.318, 1.735, 1.31)])
        w = w[0] + (w - w[0]) * [n, n, n] + (kopf(0.045, 0.045 * q) - kopf.a - [0, 0.045, 0])
        t = np.linspace(0, 5, 15)
        r = np.interp(t, range(6), np.array([0.044, 0.040, 0.034, 0.026, 0.015, 0.003]) * (1.2 if stier else 1))
        l.rohr("horn", CubicSpline(range(6), w)(t), r, "head", 10, beide=True)
    ohr = np.array(ohr)
    l.blatt("ohr", ohr, ohr + np.array([0.235, -0.045, -0.035]) * (1.12 if kalb else 1), 0.076, (0.1, -0.12, 1), "ear_l", biegen=0.10, hohl=0.6, form=lambda t: np.sin(np.pi * min(1, t * 0.92 + 0.08) ** 0.85) ** 0.7, lang=8, quer=4, beide=True, dick=0.02)
    l.fern = ("horn", "ohr")
    return l


class Ochse(Fell):
    strich = (120, 0.06, 0.0022)
    zotte = dict(d=0.034, lang=lambda p: 0.115 - 0.03 * (p[:, 1] < 0.7), breit=0.017)
    zotte_hoch = 0.0032
    kontrast = 0.55
    iris, lid = c(92, 52, 26), c(48, 30, 26)
    pupille = (0.8, 0.5)
    hufe = c(74, 58, 48)

    def farben(self, k):
        """All in near white. The mask says in which order the hide turns white: the game draws the line (scheck in fell.gdshader)."""
        p = k.p
        h = rauschen(p, 2.1, 12) + 0.10 * (k.s - 0.5) + 0.05 * (k.los - 0.5)
        f = misch(c(214, 203, 190), c(248, 240, 224), 0.6 * rauschen(p, 3, 3) + 0.4 * k.s)
        # A star and a blaze come first, then socks, belly and brush, then the patches with their frayed rims.
        rand = 0.10 * (h - 0.5) + 0.05 * (k.s - 0.5)
        blesse = stufe(0.075, 0.035, abs(k.x) + 0.3 * rand + 0.045 * abs(k.tz - 0.45)) * k.kopf * stufe(0.05, 0.16, k.tz) * stufe(-0.02, 0.01, k.hz)
        socken = stufe(0.12, -0.12, k.y - 0.36 - 3 * rand) * k.tag("bein", "fessel")
        bauch = stufe(0.12, -0.12, k.y - 0.66 - 1.4 * rand) * k.tag("rumpf", "hals")
        weiss = np.maximum.reduce([0.97 * blesse, 0.78 * socken, 0.72 * bauch, 0.86 * k.tag("quaste"), 0.84 * np.clip((h - 0.36) / 0.31, 0, 1) * (1 - k.kopf)])
        # Darker about the feet, the throat and round the eye.
        f = f * misch(c(1, 1, 1), c(0.68, 0.62, 0.58), np.maximum(stufe(0.40, 0.12, k.y) * 0.7, stufe(0.16, 0.05, np.linalg.norm(abs(p) - self.l.auge[0], axis=1)) * 0.6))
        return f, 1 - weiss

    def kleines(self, k, f, a):
        # A pale ring round the muzzle, and only the pad between nostrils and lip is bare and wet.
        vorn = k.tz + 0.16 * k.hz + 0.02 * (rauschen(k.p, 40, 9) - 0.5)
        ring = k.kopf * stufe(0.83, 0.92, vorn)
        f, a = misch(f, c(236, 218, 196), 0.75 * ring), a * (1 - 0.98 * ring)
        f, a = self.nase(k, f, a, k.kopf * stufe(0.925, 0.965, vorn), c(132, 94, 86))
        return super().kleines(k, f, a)

    def horn(self, k):
        r = 0.5 + 0.5 * np.sin(k.s * 60 + 2 * np.sin(k.t * 6.28))
        f = misch(c(214, 190, 146), c(64, 48, 40), stufe(0.45, 0.95, k.s))
        f = f * (0.86 + 0.14 * r * stufe(0.6, 0.1, k.s) + 0.08 * striche(k.p, np.tile(X, (len(k.p), 1)), 160, 0.04))[:, None]
        return np.column_stack([f * misch(0.62, 1.0, stufe(0.0, 0.18, k.s))[:, None], np.zeros(len(f))])


def ochse():
    """The ox, the bull and the calf: one skeleton, one paint, three bodies."""
    aus = []
    for wer, zahlen, zelle, dichte in (("", (6000, 1500, 300), 0.017, 1.0), ("stier", (6000, 1500, 300), 0.017, 0.72), ("kalb", (3800, 1000, 240), 0.017, 0.5)):
        l = ochse_leib(wer)
        l.farbdichte = dichte
        m = Ochse(l, 0.02)
        # A few loose ends in the curls between the horns, and the brush of the tail.
        z = np.random.default_rng(4)
        stirn = [l.treffer(l.kopf(t, 0, x * 0.9), l.kopf.v + 0.1 * X * x) for t, x in zip(z.uniform(0.08, 0.24, 18), z.uniform(-0.07, 0.07, 18))]
        straehnen(l, stirn, lambda p: l.kopf.w * 0.95 + l.kopf.v * 0.12 + X * p[0] * 4, 0.085, 0.0125, "head", biegen=-0.2, wild=0.16, saat=2)
        quaste = [np.array([0.04 * cos(a), y, -1.035 + 0.04 * sin(a)]) for a, y in zip(z.uniform(0, 2 * pi, 22), z.uniform(0.42, 0.58, 22))]
        straehnen(l, l.anlegen(np.array(quaste)), lambda p: np.array([p[0] * 3, -1, (p[2] + 1.035) * 3]), 0.15, 0.019, "tail3", biegen=0.1, wild=0.12)
        aus.append((wer, l, m, zahlen, zelle))
    return aus[0][1], aus


# ------------------------------------------------------------------ pig


def schwein_leib(jung=False):
    g = gestell(
        dict(body=(0.393, 0), hips=(0.488, -0.315), spine=(0.541, -0.06), chest=(0.555, 0.17), neck1=(0.52, 0.30), neck2=(0.495, 0.37), head=(0.475, 0.42), jaw=(0.375, 0.50), tail1=(0.50, -0.475), tail2=(0.47, -0.53), tail3=(0.42, -0.56)),
        [(0.087, 0.419, -0.35), (0.096, 0.285, -0.275), (0.080, 0.155, -0.385), (0.078, 0.036, -0.36)],
        [(0.078, 0.545, 0.18), (0.092, 0.36, 0.25), (0.094, 0.24, 0.19), (0.082, 0.118, 0.205), (0.079, 0.036, 0.22)],
        (0.066, 0.555, 0.405),
    )
    l = Leib("schwein", g)
    l.mass = 0.8
    q = 0.86 if jung else 1.0
    r = {0: (0.03, -0.0, 0.02), 0.04: (0.10, -0.075, 0.075), 0.15: (0.152, -0.145, 0.13), 0.33: (0.175, -0.198, 0.157), 0.55: (0.19, -0.212, 0.166), 0.75: (0.205, -0.19, 0.152), 0.90: (0.185, -0.15, 0.12), 0.985: (0.10, -0.09, 0.07), 1: (0.02, -0.02, 0.02)}
    l.rumpf((0, 0.462, -0.50), (0, 0.47, 0.37), {t: tuple(np.array(v) * q) for t, v in r.items()}, [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.03, 2.1, tag="rumpf")
    hufbeine(l, [0.130 * q, 0.074, 0.039, 0.030], [0.092 * q, 0.060, 0.037, 0.030], 0.030, 0.045)
    l.kette([(0, 0.495, 0.22), (0, 0.485, 0.36), (0, 0.475, 0.43)], [0.172 * q, 0.148 * q, 0.115], ["chest", "neck1", "head"], 0.05, flach=(0.86, 1), tag="hals")
    gross = 1.12 if jung else 1.0
    a, b = np.array([0, 0.560, 0.365]), np.array([0, 0.345, 0.690])
    b = a + (b - a) * (0.80 if jung else 1.0)
    l.kopf = kopf = Kopf(a, b)
    l.rumpf(a, b, {t: tuple(np.array(v) * gross) for t, v in {
        0: (0.01, -0.03, 0.03), 0.07: (0.056, -0.10, 0.088), 0.22: (0.083, -0.140, 0.112), 0.38: (0.072, -0.142, 0.106), 0.54: (0.046, -0.112, 0.080), 0.72: (0.038, -0.076, 0.059),
        0.87: (0.042, -0.057, 0.052), 0.95: (0.054, -0.057, 0.059), 1: (0.051, -0.054, 0.056)}.items()}, [(0, "head"), (1, "head")], 0.03, 2.1, tag="kopf")
    l.kegel(kopf(0.25, -0.085, 0.03), kopf(0.80, -0.052, 0.0), 0.06 * gross, 0.026 * gross, "jaw", 0.025, tag="kopf")
    l.kegel(kopf(0.30, 0.058, 0.070), kopf(0.45, 0.038, 0.066), 0.02, 0.014, "head", 0.02, beide=True, tag="kopf")
    l.kette([kopf(0.90, -0.044, 0.0), kopf(0.84, -0.040, 0.036 * gross), kopf(0.60, -0.050, 0.062 * gross), kopf(0.52, -0.038, 0.075 * gross)], [0.005, 0.005, 0.004, 0.003], ["head"] * 4, 0.004, weg=True, beide=True)
    l.kegel(kopf(1.04, 0.002, 0.021), kopf(0.955, 0.002, 0.021), 0.0108, 0.008, "head", 0.006, (0.8, 1.25), weg=True, beide=True)
    # Creases over the snout.
    for t in (0.66, 0.74, 0.82):
        l.kette([kopf(t, 0.055 * gross, 0.0), kopf(t + 0.01, 0.034 * gross, 0.045 * gross)], [0.0125, 0.0085], ["head"] * 2, 0.012, weg=True, beide=True)
    l.lupe = [(kopf(0.6), 0.27, 1.6)]
    l.packen()
    l.augen(kopf(0.40, 0.036, 0.094 * gross), 0.0165 * (1.12 if jung else 1), richtung=(0.80, 0.22, 0.56))
    ohr = lambda t: np.sin(np.pi * min(1, t * 0.86 + 0.14) ** 0.9) ** 0.75
    l.blatt("ohr", (0.070 * gross, 0.590, 0.385), (0.135 * gross, 0.545, 0.560), 0.074 * gross, (0.40, -0.80, 0.1), "ear_l", biegen=0.30, hohl=0.45, form=ohr, lang=6, quer=4, beide=True, dick=0.011)
    w = np.linspace(0, 1, 13)
    l.rohr("schwanz", np.column_stack([0.026 * np.sin(w * 9.5) * w ** 0.5, 0.505 - 0.10 * w + 0.030 * np.cos(w * 9.5) * w ** 0.5, -0.485 - 0.085 * w ** 0.7]), 0.0145 - 0.0085 * w, [(0, "tail1"), (0.5, "tail2"), (1, "tail3")], 6)
    l.spitze = (0, 0.40, -0.575)
    l.fern = ("ohr_hinten",)
    return l


class Schwein(Fell):
    strich = (230, 0.04, 0.0014)
    zotte = dict(d=0.0145, lang=0.052, breit=0.0055)
    zotte_hoch = 0.0032
    iris, lid = c(120, 78, 40), c(58, 34, 32)
    hufe = c(70, 54, 48)
    ohrfarbe = c(214, 150, 134)

    def __init__(self, l, zelle, jung=False):
        self.jung = jung
        super().__init__(l, zelle)

    def farben(self, k):
        p = k.p
        h = rauschen(p, 4.2, 21) + 0.12 * (k.s - 0.5)
        f = c(224, 212, 202) * (0.86 + 0.22 * rauschen(p, 7, 3))[:, None]
        rosa = misch(c(204, 150, 130), c(238, 196, 172), 0.6 * k.s + 0.4 * rauschen(p, 12, 5))
        if self.jung:
            # Piglets of the old breeds wear stripes.
            streif = stufe(0.40, 0.80, 0.5 + 0.5 * np.sin(np.arctan2(p[:, 1] - 0.45, abs(k.x) + 0.02) * 9.5 + 1.2 * (h - 0.5))) * (1 - k.kopf) * k.tag("rumpf", "hals")
            hell = np.maximum(streif * 0.55, np.maximum(stufe(0.38, 0.30, k.y), 0))
            f = misch(f, c(240, 206, 160) * (0.8 + 0.3 * k.s)[:, None], hell)
            return f, 1 - hell
        # A pale saddle over the shoulder, pale belly and snout.
        sattel = stufe(0.075, 0.045, abs(k.zz - 0.12 - 0.06 * (h - 0.5) * 4) - 0.015)
        weiss = np.maximum.reduce([sattel * (1 - k.kopf), stufe(0.33, 0.27, k.y + 0.12 * (h - 0.5)) * k.tag("rumpf", "hals") * 0.8, stufe(0.60, 0.80, k.tz + 0.4 * (h - 0.5)) * k.kopf, stufe(0.11, 0.07, k.y + 0.1 * (h - 0.5)) * k.tag("bein", "fessel")])
        return misch(f, rosa, weiss), 1 - weiss

    def kleines(self, k, f, a):
        f, a = self.nase(k, f, a, k.kopf * stufe(0.93, 0.97, k.tz), c(206, 132, 120))
        f = f * misch(c(1, 1, 1), c(0.62, 0.52, 0.44), stufe(0.13, 0.02, k.y) * rauschen(k.p, 16, 4) * 1.4)
        return super().kleines(k, f, a)

    def schwanz(self, k):
        s = striche(k.p, np.tile(Z, (len(k.p), 1)), 300, 0.02)
        return np.column_stack([c(220, 208, 198) * (0.72 + 0.35 * s)[:, None], np.full(len(s), 0.85)])


def schwein():
    l = schwein_leib()
    m = Schwein(l, 0.009)
    z = np.random.default_rng(8)
    # The ridge of bristles from brow to loin.
    orte = []
    for t in np.linspace(0, 1, 100):
        zz = 0.40 - 0.66 * t
        orte.append(l.treffer((z.normal() * 0.012 * (1 + t), 0.48, zz), (z.normal() * 0.05, 1, 0)))
    hoch = lambda p: 0.082 * stufe(-0.30, 0.02, p[2]) * (1 - 0.35 * stufe(0.30, 0.42, p[2])) + 0.022
    straehnen(l, orte, (0, 0.62, -0.80), hoch, 0.0075, None, biegen=-0.10, wild=0.10, saat=5)
    j = schwein_leib(jung=True)
    j.farbdichte = 0.55
    return l, [("", l, m, (6000, 1500, 300), 0.008), ("ferkel", j, Schwein(j, 0.01, True), (3000, 900, 260), 0.009)]


# ------------------------------------------------------------------ deer


def reh_leib(bock=False):
    g = gestell(
        dict(body=(0.73, 0), hips=(0.915, -0.361), spine=(0.93, -0.043), chest=(0.92, 0.27), neck1=(0.85, 0.395), neck2=(1.065, 0.53), head=(1.255, 0.64), jaw=(1.19, 0.69), tail1=(0.945, -0.52), tail2=(0.895, -0.56), tail3=(0.85, -0.572)),
        [(0.095, 0.841, -0.429), (0.108, 0.600, -0.315), (0.088, 0.385, -0.495), (0.08, 0.062, -0.455)],
        [(0.08, 0.95, 0.27), (0.098, 0.73, 0.375), (0.095, 0.545, 0.285), (0.082, 0.295, 0.315), (0.078, 0.062, 0.33)],
        (0.036, 1.315, 0.625),
    )
    l = Leib("reh", g)
    l.mass = 1.0
    l.rumpf((0, 0.875, -0.56), (0, 0.875, 0.46), {
        0: (0.02, -0.02, 0.02), 0.035: (0.082, -0.07, 0.066), 0.13: (0.112, -0.135, 0.115), 0.30: (0.108, -0.175, 0.134), 0.50: (0.105, -0.212, 0.148), 0.70: (0.112, -0.235, 0.142),
        0.86: (0.110, -0.200, 0.115), 0.97: (0.07, -0.09, 0.06), 1: (0.02, -0.02, 0.02)}, [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.03, 2.05, tag="rumpf")
    hufbeine(l, [0.125, 0.050, 0.030, 0.0205], [0.080, 0.043, 0.026, 0.0195], 0.0225, 0.05)
    l.kette([(0, 0.90, 0.32), (0, 1.03, 0.485), (0, 1.17, 0.59), (0, 1.265, 0.65)], [0.135, 0.088, 0.066, 0.056], ["chest", "neck1", "neck2", "head"], 0.06, flach=(0.78, 1), tag="hals")
    l.kopf = kopf = Kopf((0, 1.325, 0.605), (0, 1.145, 0.895))
    l.rumpf(kopf.a, kopf.b, {
        0: (0.01, -0.02, 0.02), 0.07: (0.042, -0.045, 0.045), 0.24: (0.056, -0.064, 0.057), 0.42: (0.046, -0.068, 0.051), 0.60: (0.035, -0.049, 0.034), 0.78: (0.030, -0.036, 0.028),
        0.92: (0.027, -0.030, 0.026), 1: (0.008, -0.013, 0.010)}, [(0, "head"), (1, "head")], 0.02, 2.1, tag="kopf")
    l.kegel(kopf(0.30, -0.045, 0.02), kopf(0.87, -0.026, 0.0), 0.03, 0.0165, "jaw", 0.015, tag="kopf")
    l.kegel(kopf(0.29, 0.034, 0.040), kopf(0.40, 0.028, 0.040), 0.014, 0.010, "head", 0.015, beide=True, tag="kopf")
    l.kette([kopf(0.95, -0.018, 0.0), kopf(0.90, -0.018, 0.02), kopf(0.72, -0.017, 0.032)], [0.0036, 0.0036, 0.0025], ["head"] * 3, 0.003, weg=True, beide=True)
    l.kegel(kopf(0.965, 0.008, 0.011), kopf(0.925, 0.012, 0.022), 0.0052, 0.003, "head", 0.004, weg=True, beide=True)
    l.kegel((0, 0.955, -0.51), (0, 0.895, -0.575), 0.034, 0.022, "tail1", 0.03, tag="spiegel")
    l.spitze = (0, 0.83, -0.575)
    l.lupe = [(kopf(0.5), 0.22, 1.9)]
    l.packen()
    l.augen(kopf(0.355, 0.014, 0.053), 0.0195, richtung=(0.86, 0.10, 0.48))
    ohr = lambda t: np.sin(np.pi * min(1, t * 0.90 + 0.10) ** 0.95) ** 0.8
    l.blatt("ohr", (0.034, 1.315, 0.622), (0.138, 1.445, 0.590), 0.044, (0.35, 0.05, 1), "ear_l", biegen=-0.05, hohl=0.7, form=ohr, lang=6, quer=4, beide=True, dick=0.009)
    if bock:
        s = kopf(0.13, 0.045, 0.026)
        l.rohr("geweih", [s, s + [0.012, 0.055, -0.006], s + [0.030, 0.12, -0.002], s + [0.040, 0.18, 0.012], s + [0.036, 0.225, 0.004]], [0.0125, 0.0115, 0.0095, 0.007, 0.0015], "head", 6, beide=True)
        l.rohr("geweih", [s + [0.026, 0.105, 0.0], s + [0.030, 0.135, 0.035], s + [0.030, 0.17, 0.05]], [0.008, 0.006, 0.0015], "head", 5, beide=True)
        l.rohr("geweih", [s + [0.038, 0.16, 0.008], s + [0.042, 0.185, -0.022], s + [0.040, 0.21, -0.036]], [0.007, 0.0055, 0.0015], "head", 5, beide=True)
        l.kegel(s, s + [0.004, 0.02, -0.002], 0.016, 0.0135, "head", 0.006, beide=True, tag="kopf")
        l.packen()
    l.fern = ("ohr", "geweih")
    return l


class Reh(Fell):
    strich = (260, 0.03, 0.0012)
    zotte = dict(d=0.0145, lang=0.038, breit=0.0075)
    zotte_hoch = 0.0036
    iris, lid = c(52, 30, 18), c(38, 25, 20)
    pupille = (0.8, 0.6)
    hufe = c(44, 36, 33)
    ohrfarbe = c(226, 204, 182)

    def farben(self, k):
        p = k.p
        h = 0.10 * (k.s - 0.5) + 0.16 * (rauschen(p, 9, 3) - 0.5)
        f = c(224, 214, 204) * (0.88 + 0.2 * rauschen(p, 5, 3))[:, None]
        # A darker line along the back, dark brow and shins.
        f = f * misch(c(1, 1, 1), c(0.72, 0.66, 0.60), np.maximum(stufe(0.045, 0.0, abs(k.x)) * k.tag("rumpf", "hals") * stufe(0.93, 0.97, k.y + h * 0.2), k.kopf * stufe(0.012, 0.035, k.hz) * stufe(0.2, 0.75, k.tz) * 0.9))
        spiegel = np.maximum(stufe(0.115, 0.09, np.linalg.norm((p - [0, 0.885, -0.56]) * [1, 0.85, 1], axis=1) + 0.12 * h), k.tag("spiegel"))
        bauch = stufe(0.745, 0.70, k.y + 0.2 * h) * k.tag("rumpf")
        kehle = np.maximum(stufe(0.03, -0.01, k.hz + 0.045) * k.kopf * stufe(0.0, 0.4, k.tz) * 0.85, 0)
        innen = stufe(0.0, -0.04, abs(k.x) - 0.075 + 0.2 * h) * k.tag("bein") * stufe(0.5, 0.65, k.y) * 0.7
        weiss = np.maximum.reduce([spiegel, bauch, kehle, innen])
        return misch(f, misch(c(222, 206, 180), c(255, 248, 232), k.s), weiss), 1 - weiss

    def kleines(self, k, f, a):
        lippe = k.kopf * stufe(0.84, 0.93, k.tz) * stufe(-0.012, 0.0, k.hz)
        f, a = self.nase(k, f, a, lippe, c(52, 40, 38))
        # The white spot beside the black nose.
        w = k.kopf * stufe(0.80, 0.86, k.tz) * stufe(0.0, -0.012, k.hz) * 0.9
        f, a = misch(f, c(236, 226, 208), w), a * (1 - w)
        return super().kleines(k, f, a)

    def geweih(self, k):
        s = striche(k.p, np.tile(Y, (len(k.p), 1)), 260, 0.03)
        return np.column_stack([misch(c(98, 70, 46), c(206, 180, 138), stufe(0.35, 1.0, k.s) * 0.9) * (0.7 + 0.4 * s)[:, None], np.zeros(len(s))])


def reh():
    a, b = reh_leib(), reh_leib(bock=True)
    b.farbdichte = 0.8
    return a, [("", a, Reh(a, 0.01), (5600, 1500, 300), 0.0085), ("bock", b, Reh(b, 0.01), (5800, 1500, 320), 0.0085)]


# ------------------------------------------------------------------ dog and cat


def pfoten(l, hinten, vorn, gross, k=0.03):
    o = l.o
    a = [o(n + "_l") for n in ("thigh", "shin", "hock", "hoof")]
    keule(l, a, hinten, k)
    l.kegel(a[2] + [0, hinten[2] * 0.4, -hinten[2] * 0.2], a[3], hinten[2] * 0.92, hinten[3], ("hock_l", "hoof_l"), k * 0.5, oben=Z, beide=True, tag="bein")
    b = [o(n + "_l") for n in ("scap", "upper", "fore", "cannon", "toe")]
    schulter(l, b, vorn, k)
    l.kegel(b[2], b[3], vorn[1], vorn[2], ("fore_l", "cannon_l"), k * 0.8, (0.9, 1), oben=Z, beide=True, tag="bein")
    l.kegel(b[3], b[4], vorn[2], vorn[3], ("cannon_l", "toe_l"), k * 0.5, oben=Z, beide=True, tag="bein")
    for g, n in ((a[3], "hoof_l"), (b[4], "toe_l")):
        # A round paw with four toes.
        l.kegel([g[0], gross * 0.80, g[2] - gross * 0.1], [g[0], gross * 0.72, g[2] + gross * 0.9], gross * 0.82, gross * 0.84, n, gross * 0.5, (1.1, 0.95), beide=True, tag="pfote")
        for s, z in ((-1.02, 1.05), (-0.36, 1.45), (0.36, 1.45), (1.02, 1.05)):
            l.kegel([g[0] + s * gross * 0.62, gross * 0.60, g[2] + gross * (z - 0.6)], [g[0] + s * gross * 0.70, gross * 0.42, g[2] + gross * z], gross * 0.40, gross * 0.38, n, gross * 0.16, beide=True, tag="pfote")


def hund_gestell():
    return gestell(
        dict(body=(0.39, -0.019), hips=(0.487, -0.253), spine=(0.507, -0.058), chest=(0.487, 0.146), neck1=(0.465, 0.250), neck2=(0.560, 0.325), head=(0.645, 0.385), jaw=(0.612, 0.44), tail1=(0.525, -0.325), tail2=(0.585, -0.405), tail3=(0.675, -0.425)),
        [(0.063, 0.448, -0.263), (0.078, 0.30, -0.19), (0.066, 0.143, -0.32), (0.064, 0.033, -0.29)],
        [(0.054, 0.497, 0.166), (0.070, 0.40, 0.225), (0.072, 0.285, 0.155), (0.066, 0.080, 0.182), (0.064, 0.030, 0.196)],
        (0.046, 0.722, 0.385),
    )


def hund_leib(spitz=False):
    l = Leib("hund", hund_gestell())
    q = 1.22 if spitz else 1.0
    l.mass = 0.7
    l.rumpf((0, 0.465, -0.365), (0, 0.475, 0.285), {
        0: (0.02, -0.02, 0.02), 0.04: (0.062, -0.06, 0.052), 0.15: (0.086, -0.105, 0.090), 0.33: (0.092, -0.102, 0.086), 0.55: (0.098, -0.138, 0.104), 0.76: (0.104, -0.170, 0.115),
        0.91: (0.088, -0.145, 0.096), 0.985: (0.05, -0.08, 0.05), 1: (0.02, -0.02, 0.02)}, [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.025, 2.1, tag="rumpf")
    pfoten(l, [0.090, 0.054, 0.029, 0.0235], [0.066, 0.043, 0.029, 0.0245], 0.030, 0.035)
    # Ruff, bib and breeches of long hair.
    l.kette([(0, 0.495, 0.19), (0, 0.555, 0.285), (0, 0.628, 0.365)], [0.124 * q, 0.100 * q * 1.04, 0.060 * q], ["chest", "neck1", "head"], 0.05, tag="kragen", wolle=True)
    l.kegel((0, 0.50, 0.12), (0, 0.50, -0.02), 0.098 * q, 0.05 * q * q, ("chest", "spine"), 0.08, tag="kragen", wolle=True)
    l.kegel((0, 0.44, 0.27), (0, 0.36, 0.235), 0.062 * q, 0.030 * q, "chest", 0.05, tag="kragen", wolle=True)
    l.kegel((0.062, 0.41, -0.32), (0.066, 0.31, -0.295), 0.050 * q, 0.020 * q * q, ("thigh_l", "shin_l"), 0.04, (0.8, 1), beide=True, tag="hose", wolle=True)
    l.kopf = kopf = Kopf((0, 0.700, 0.345), (0, 0.640, 0.535) if spitz else (0, 0.622, 0.575))
    l.rumpf(kopf.a, kopf.b, {
        0: (0.02, -0.03, 0.03), 0.08: (0.050, -0.062, 0.062), 0.25: (0.060, -0.078, 0.074), 0.42: (0.050, -0.074, 0.064), 0.54: (0.024, -0.062, 0.044), 0.70: (0.012, -0.050, 0.033),
        0.88: (0.010, -0.042, 0.028), 0.97: (0.006, -0.032, 0.020), 1: (0.0, -0.018, 0.008)}, [(0, "head"), (1, "head")], 0.02, 2.2, tag="kopf")
    l.kegel(kopf(0.35, -0.062, 0.018), kopf(0.90, -0.040, 0.0), 0.026, 0.0135, "jaw", 0.012, tag="kopf")
    l.kegel(kopf(0.40, 0.040, 0.022), kopf(0.50, 0.022, 0.034), 0.016, 0.011, "head", 0.014, beide=True, tag="kopf")
    l.kegel(kopf(0.30, -0.03, 0.055), kopf(0.42, -0.05, 0.045), 0.032, 0.024, "head", 0.03, beide=True, tag="kopf")
    l.kette([kopf(0.965, -0.030, 0.0), kopf(0.90, -0.034, 0.018), kopf(0.66, -0.042, 0.034), kopf(0.52, -0.036, 0.048)], [0.0034, 0.0034, 0.0032, 0.0022], ["head"] * 4, 0.003, weg=True, beide=True)
    l.kegel(kopf(0.955, 0.004, 0), kopf(1.0, 0.002, 0), 0.0150, 0.0135, "head", 0.004, (1.15, 0.9), tag="nase")
    l.kegel(kopf(1.05, 0.002, 0.0075), kopf(0.99, 0.004, 0.0085), 0.004, 0.003, "head", 0.003, weg=True, beide=True)
    if spitz:
        l.kegel((0, 0.475, 0.06), (0, 0.470, -0.26), 0.128, 0.122, ("spine", "hips"), 0.05, tag="kragen", wolle=True)
        l.kette([(0, 0.560, -0.315), (0, 0.655, -0.365), (0, 0.735, -0.300), (0, 0.720, -0.200)], [0.040, 0.066, 0.072, 0.030], ["tail1", "tail2", "tail3", "tail3"], 0.03, tag="rute", wolle=True)
    else:
        l.kette([(0, 0.515, -0.305), (0, 0.565, -0.385), (0, 0.65, -0.425), (0, 0.735, -0.405), (0, 0.785, -0.355)], [0.030, 0.040, 0.048, 0.042, 0.012], ["tail1", "tail2", "tail3", "tail3", "tail3"], 0.025, tag="rute", wolle=True)
    l.spitze = (0, 0.765, -0.40)
    l.lupe = [(kopf(0.55), 0.19, 1.75)]
    l.packen()
    l.wolle_k = 0.02
    zottig(l, 0.007, dict(d=0.024, lang=0.062, breit=0.022), 0.0105)
    l.augen(kopf(0.475, 0.020, 0.044), 0.0132, richtung=(0.48, 0.12, 0.87), tief=0.42)
    # Ears that stand up and tip over only at the end: they are what tells the head from the back, seen from above.
    ohr = lambda t: 0.95 * (1 - t) ** 0.55 * (0.82 + 0.5 * t)
    l.blatt("ohr", (0.047, 0.730, 0.374), (0.088, 0.800, 0.410), 0.045, (0.35, -0.25, 1), "ear_l", biegen=0.42, hohl=0.30, form=ohr, lang=7, quer=4, beide=True, dick=0.008)
    l.fern = ("ohr_hinten",)
    return l


def zottig(l, zelle, zotten, hoch):
    """Long hair that shows in the outline: wisps laid over the second field."""
    vorab(l, zelle)
    z = Zotten(l, **zotten, wo=lambda p: (lambda d: d[1] < d[0] + 0.004)(l.felder(p, False)), saat=9)

    def f(p):
        n = z.n[z.baum.query(p, workers=2)[1]]
        w = z(p, n)
        return np.where(w[:, 0] >= 0, w[:, 3], 0.25) * hoch

    l.beule = f
    l.gross = z


class Hund(Fell):
    def lidrand(self, f, k, weit=1.45, farbe=None):
        return f

    def umauge(self, p):
        d = np.linalg.norm(np.column_stack([abs(p[:, 0]), p[:, 1:]]) - self.l.auge[0], axis=1) / self.l.auge[1]
        return (1 - 0.74 * stufe(1.60, 1.12, d))[:, None]

    strich = (300, 0.035, 0.0013)
    zotte = dict(d=0.0135, lang=lambda p: 0.040 + 0.022 * ((p[:, 2] > 0.12) | (p[:, 2] < -0.33)), breit=0.0095)
    zotte_hoch = 0.0062
    iris, lid = c(104, 62, 28), c(30, 22, 20)
    ohrfarbe = c(150, 112, 86)

    def ohr(self, k):
        # Furred well into the shell, only the middle shows skin.
        f = Fell.ohr(self, k)
        rand = np.maximum(stufe(0.25, 0.70, abs(k.t)), stufe(0.55, 0.85, k.s))
        fell = c(206, 194, 180) * (0.78 + 0.3 * striche(k.p, np.tile(eins([0.8, 0.5, 0.2]), (len(k.p), 1)), 300, 0.02, 5))[:, None]
        return np.column_stack([misch(f[:, :3], fell, rand), rand])


    def farben(self, k):
        p = k.p
        h = 0.10 * (k.s - 0.5) + 0.30 * (rauschen(p, 8, 11) - 0.5) + 0.08 * (k.los - 0.5)
        f = c(226, 216, 206) * (0.88 + 0.2 * rauschen(p, 7, 3))[:, None]
        # A dark saddle that runs out into the flanks, dark mask.
        dunkel = np.maximum(stufe(0.475, 0.54, k.y + 0.25 * h) * (1 - k.kopf) * stufe(0.40, 0.2, k.zz), k.kopf * stufe(0.45, 0.8, k.tz) * 0.55 * stufe(-0.05, -0.02, k.hz))
        f = f * misch(c(1, 1, 1), c(0.50, 0.44, 0.40), dunkel)
        brust = stufe(0.078, 0.045, abs(k.x) + 0.25 * h) * k.tag("kragen", "rumpf") * stufe(0.17, 0.24, k.zz) * stufe(0.61, 0.55, k.y)
        bauch = stufe(0.345, 0.315, k.y + 0.2 * h) * k.tag("rumpf", "kragen")
        socke = stufe(0.13, 0.08, k.y + 0.25 * h) * k.tag("bein", "pfote")
        blesse = k.kopf * np.maximum(stufe(0.018, 0.008, abs(k.x) + 0.05 * h) * stufe(-0.01, 0.01, k.hz) * stufe(0.16, 0.3, k.tz), stufe(-0.028, -0.045, k.hz) * stufe(0.3, 0.6, k.tz))
        spitze = k.tag("rute") * stufe(0.72, 0.76, k.y + 0.3 * h)
        # A pale collar between the saddle and the mask.
        ring = k.tag("kragen") * stufe(0.215, 0.245, k.zz + 0.12 * h) * stufe(0.335, 0.305, k.zz + 0.12 * h) * (1 - k.kopf)
        weiss = np.maximum.reduce([brust, bauch, socke, blesse, spitze, ring])
        return misch(f, misch(c(224, 208, 184), c(255, 248, 232), k.s), weiss) * self.umauge(p), 1 - weiss

    def kleines(self, k, f, a):
        # The dye holds until the skin is dark, or a pale ring shows round the nose.
        m = stufe(0.4, 0.6, k.tag("nase"))
        f, a = self.nase(k, f, np.ones(len(f)) * a, m, c(40, 32, 32))[0], a * (1 - stufe(0.6, 1.0, m))
        zeh = k.tag("pfote") * stufe(0.35, 0.8, k.zu) * stufe(0.05, 0.02, k.y) * 0.5
        return super().kleines(k, misch(f, c(120, 96, 80), zeh), a)

    def ohr_hinten(self, k):
        f = super().ohr_hinten(k)
        f[:, :3] *= c(0.56, 0.50, 0.46)
        return f


# The other dogs: one skeleton, one line each. Another dog is another line here, a name in Wuchs::name and a dye in faerbung.
# laenge and tief: muzzle, how far it reaches and how deep it hangs. stirn: width of the skull. tiefe: depth of the chest. taille: what is left of
# it before the haunch. bein: thickness of the legs. senk: how much lower the trunk hangs between them. ohr: length, half width, how far it stands off.
HUNDE = {
    "laufhund": dict(laenge=0.98, tief=1.16, breit=1.12, stirn=1.0, hoch=1.10, nase=1.12, kopf=1.06, hals=0.96, brust=0.98, tiefe=1.06, taille=0.84, bein=0.92, senk=0.0, ohr=(0.205, 0.058, 0.0), rute=0.72, wamme=1.0, zahlen=(7000, 1700, 320)),
    "hofhund": dict(laenge=0.80, tief=1.20, breit=1.34, stirn=1.22, hoch=1.0, nase=1.25, kopf=1.06, hals=1.32, brust=1.22, tiefe=1.10, taille=1.04, bein=1.28, senk=0.0, ohr=(0.108, 0.042, 0.010), rute=1.05, wamme=0.8, zahlen=(6200, 1500, 300)),
    "dachshund": dict(laenge=1.10, tief=0.86, breit=0.92, stirn=0.98, hoch=0.94, nase=1.05, kopf=1.10, hals=1.12, brust=1.24, tiefe=1.12, taille=1.30, bein=1.42, senk=0.135, ohr=(0.140, 0.050, 0.012), rute=0.85, wamme=0.3, zahlen=(5600, 1400, 280)),
}


def glatt_leib(wer):
    """A dog with a short smooth coat and hanging ears."""
    m = HUNDE[wer]
    l = Leib("hund", hund_gestell())
    l.mass = 0.7
    br, ti, ta, se = m["brust"], m["tiefe"], m["taille"], m["senk"]
    l.rumpf((0, 0.468 - se, -0.365), (0, 0.478 - se, 0.285), {
        0: (0.02, -0.02, 0.02), 0.04: (0.058, -0.055, 0.050), 0.15: (0.094 + se * 0.6, -0.098, 0.088 * (0.4 + 0.6 * br)), 0.33: (0.100 + se * 0.75, -0.100 * ta, 0.080 * ta), 0.55: (0.100 + se * 0.80, -0.138 * ti * (0.5 + 0.5 * ta), 0.098 * br),
        0.76: (0.102 + se * 0.8, -0.178 * ti, 0.110 * br), 0.91: (0.088 + se * 0.8, -0.150 * ti, 0.094 * br), 0.985: (0.05, -0.08, 0.05), 1: (0.02, -0.02, 0.02)},
        [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.03, 2.1, tag="rumpf")
    b = m["bein"]
    pfoten(l, [0.092 * (0.5 + 0.5 * b), 0.050 * b, 0.0265 * b, 0.0225 * b], [0.068 * (0.5 + 0.5 * b), 0.040 * b, 0.0265 * b, 0.0235 * b], 0.029 * (0.4 + 0.6 * b), 0.035)
    # The neck, with loose skin under the throat.
    h = m["hals"]
    l.kette([(0, 0.490 - se * 0.5, 0.175), (0, 0.565, 0.285), (0, 0.650, 0.360)], [0.112 * h, 0.078 * h, 0.064 * h], ["chest", "neck1", "head"], 0.05, tag="hals", flach=(0.88, 1))
    w_ = m["wamme"]
    l.kette([(0, 0.618, 0.412), (0, 0.545, 0.368), (0, 0.452 - se * 0.5, 0.290)], [0.024 * h, 0.030 * h, 0.036 * h], ["head", "neck1", "chest"], 0.035, tag="hals", flach=(0.7, 1))
    # Two folds of loose skin run down the throat.
    l.kette([(0.017, 0.612, 0.425), (0.016, 0.552, 0.392), (0.012, 0.480, 0.325)], [0.010 * w_, 0.016 * w_, 0.008 * w_], ["head", "neck1", "chest"], 0.012, tag="hals", flach=(0.55, 1), beide=True)
    # Head: a high domed skull, a clear step before the eyes, then a broad square muzzle with lips that hang.
    g, t_, n_, q, k_ = m["stirn"], m["tief"], m["nase"], m["breit"], m["kopf"]
    a = np.array([0, 0.708, 0.330])
    l.kopf = kopf = Kopf(a, a + np.array([0, -0.086, 0.236]) * m["laenge"] * k_)
    o_ = m["hoch"] * k_
    kurve = {
        0: (0.02, -0.03, 0.03), 0.08: (0.052 * o_, -0.058, 0.049 * g), 0.20: (0.066 * o_, -0.074, 0.060 * g), 0.34: (0.066 * o_, -0.078, 0.059 * g), 0.44: (0.053 * o_, -0.076 * t_, 0.050 * g), 0.53: (0.031, -0.072 * t_, 0.037 * q),
        0.66: (0.0245, -0.068 * t_, 0.0335 * q), 0.82: (0.0225, -0.064 * t_, 0.0325 * q), 0.94: (0.0190, -0.054 * t_, 0.0275 * q), 1: (0.006, -0.028, 0.014 * q)}
    l.rumpf(kopf.a, kopf.b, {t: tuple(k_ * x for x in v) for t, v in kurve.items()}, [(0, "head"), (1, "head")], 0.014, 2.5, tag="kopf")
    K = lambda t, y=0.0, x=0.0: kopf(t, y * k_, x * k_)
    l.kegel(K(0.34, -0.062, 0.018), K(0.84, -0.054 * t_, 0.0), 0.028 * g, 0.0165, "jaw", 0.012, tag="kopf")
    # Lips that hang past the jaw, brows over the eyes, cheeks.
    l.kegel(K(0.60, -0.055 * t_, 0.023 * q), K(0.88, -0.053 * t_, 0.0165 * q), 0.0195 * t_, 0.0175 * t_, "head", 0.010, (0.62, 1), oben=Y, beide=True, tag="kopf")
    l.kegel(K(0.440, 0.046 * m["hoch"], 0.015), K(0.415, 0.028, 0.045 * g), 0.0115, 0.0095, "head", 0.012, beide=True, tag="kopf")
    l.kegel(K(0.24, -0.03, 0.043 * g), K(0.42, -0.046, 0.037 * g), 0.029, 0.021, "head", 0.03, beide=True, tag="kopf")
    # The corner of the mouth, the split under the nose.
    l.kette([K(0.985, -0.044 * t_, 0.0), K(0.92, -0.064 * t_, 0.013 * q), K(0.74, -0.074 * t_, 0.032 * q), K(0.55, -0.058 * t_, 0.043 * q)], [0.0030, 0.0032, 0.0030, 0.0020], ["head"] * 4, 0.003, weg=True, beide=True)
    l.kegel(K(1.02, -0.016, 0), K(1.0, -0.044 * t_, 0), 0.0022, 0.0020, "head", 0.003, weg=True)
    l.kegel(K(0.935, 0.006, 0), K(0.978, 0.002, 0), 0.0160 * n_, 0.0142 * n_, "head", 0.006, (1.22, 0.86), tag="nase")
    l.kegel(K(1.06, 0.002, 0.0085 * n_), K(1.0, 0.004, 0.0098 * n_), 0.0044, 0.0032, "head", 0.003, weg=True, beide=True)
    # Ears of real thickness: they start behind the eye at its height, widen downwards and end round. Each hangs with its face half forward.
    lang, breit, ab = m["ohr"]
    for s_, n in ((1, "ear_l"), (-1, "ear_r")):
        w0 = K(0.225, 0.006, 0.047 * g) * [s_, 1, 1]
        p_ = [w0, w0 + [s_ * (0.020 + ab), -0.18 * lang, 0.006], w0 + [s_ * (0.029 + ab), -0.50 * lang, 0.014], w0 + [s_ * (0.030 + ab), -0.80 * lang, 0.022], w0 + [s_ * (0.026 + ab), -0.97 * lang, 0.026]]
        l.kette(p_, [breit * 0.44, breit * 0.76, breit * 1.0, breit * 1.0, breit * 0.80], [n] * 5, 0.010, flach=[(0.42, 1), (0.27, 1), (0.23, 1), (0.23, 1)], oben=np.array([s_ * 0.36, 0, 0.93]), tag="ohr")
    r = m["rute"]
    l.kette([(0, 0.515 - se * 0.6, -0.315), (0, 0.535, -0.392), (0, 0.590, -0.455), (0, 0.668, -0.488), (0, 0.750, -0.490)], [0.028 * r, 0.022 * r, 0.0175 * r, 0.0125 * r, 0.0055 * r], ["tail1", "tail2", "tail3", "tail3", "tail3"], 0.022, tag="rute")
    l.spitze = (0, 0.750, -0.490)
    l.lupe = [(kopf(0.45), 0.21, 1.85)]
    l.packen()
    # They look ahead, not to the sides.
    l.augen(K(0.492, 0.0150, 0.0325 * g), 0.0132 * k_, richtung=(0.46, 0.10, 0.88), tief=0.22)
    l.kegel(K(0.492, 0.0365, 0.024 * g), K(0.468, 0.0245, 0.0455 * g), 0.0050, 0.0054, "head", 0.005, beide=True, tag="kopf")
    l.packen()
    return l


class Glatthund(Fell):
    """Short hair: the muscles show, not the wisps."""

    strich = (420, 0.022, 0.0006)
    zotte = dict(d=0.011, lang=0.030, breit=0.0060)
    zotte_hoch = 0.0007
    kontrast = 0.45
    iris, lid = c(70, 40, 22), c(38, 24, 20)
    schnauze = c(66, 50, 46)
    ohr_ton = c(0.72, 0.62, 0.58)

    def lidrand(self, f, k, weit=1.45, farbe=None):
        # Done in the coat (zeichnung), else a pale ring is left between dye and paint.
        return f

    def auge(self, k):
        # No white to be seen, only iris and a dark rim.
        f = super().auge(k)
        f[:, :3] = np.minimum(f[:, :3], c(214, 200, 184)) * 0.86
        f[:, :3] = misch(f[:, :3], self.lid, np.maximum(stufe(0.98, 1.10, np.hypot(k.s, k.t)), stufe(0.42, 0.66, k.t) * 0.9))
        return f

    def farben(self, k):
        p = k.p
        h = 0.10 * (k.s - 0.5) + 0.30 * (rauschen(p, 8, 11) - 0.5)
        f = c(230, 220, 210) * (0.90 + 0.16 * rauschen(p, 6, 3))[:, None]
        d = np.linalg.norm(np.column_stack([abs(p[:, 0]), p[:, 1:]]) - self.l.auge[0], axis=1) / self.l.auge[1]
        f = f * (1 - 0.62 * stufe(1.65, 1.10, d))[:, None]
        f, a = self.zeichnung(k, f, h)
        # The ears: finer hair, deeper in colour, paler inside where hardly any grows.
        o = stufe(0.25, 0.75, k.tag("ohr"))
        innen = o * stufe(-0.2, -0.6, k.n[:, 0] * np.sign(k.x)) * 0.5
        return misch(f * misch(c(1, 1, 1), self.ohr_ton, o), f * c(0.95, 0.80, 0.74), innen), np.maximum(a, o)

    def zeichnung(self, k, f, h):
        """Rust all over. Paler and rosy down the throat and the chest, white hairs strewn over the feet."""
        f = f * misch(c(1, 1, 1), c(0.80, 0.72, 0.68), k.kopf * stufe(0.45, 0.80, k.tz) * 0.5)
        blass = stufe(0.060, 0.025, abs(k.x) + 0.20 * h) * k.tag("hals", "rumpf") * stufe(0.13, 0.22, k.zz) * stufe(0.62, 0.52, k.y - 0.25 * (k.zz - 0.3)) * 0.34
        stichel = stufe(0.095, 0.02, k.y + 0.4 * h) * k.tag("bein", "pfote") * (0.25 + 0.35 * rauschen(k.p, 60, 21))
        w = np.maximum(blass, stichel)
        return misch(f, misch(c(214, 168, 142), c(244, 232, 218), np.clip(stichel * 1.2, 0, 1)), w), 1 - w

    def kleines(self, k, f, a):
        # The dye holds until the skin is dark, or a pale ring shows round the nose.
        m = stufe(0.4, 0.6, k.tag("nase"))
        f, a = self.nase(k, f, np.ones(len(f)) * a, m, self.schnauze)[0], a * (1 - stufe(0.6, 1.0, m))
        zeh = k.tag("pfote") * stufe(0.35, 0.8, k.zu) * stufe(0.05, 0.02, k.y) * 0.5
        f = misch(f, c(120, 96, 80), zeh)
        return super().kleines(k, f, a)


class Hofhund(Glatthund):
    """Fawn with dark bars, a black mask and a white bib."""

    schnauze = c(42, 34, 33)
    ohr_ton = c(0.40, 0.34, 0.31)

    def zeichnung(self, k, f, h):
        streif = np.sin(k.zz * 190 + 26 * rauschen(k.p, 9, 5) + 30 * abs(k.x)) * 0.5 + 0.5
        streif = stufe(0.45, 1.0, streif) * stufe(0.30, 0.62, rauschen(k.p, 14, 9)) * k.tag("rumpf", "bein", "hals") * stufe(0.22, 0.34, k.y) * 0.34
        maske = k.kopf * np.maximum(stufe(0.44, 0.60, k.tz + 0.25 * h), stufe(0.055, 0.030, np.linalg.norm(abs(k.p) - self.l.auge[0], axis=1)) * 0.7)
        f = f * misch(c(1, 1, 1), c(0.24, 0.20, 0.19), np.maximum(streif, maske))
        w = stufe(0.055, 0.030, abs(k.x) + 0.25 * h) * k.tag("hals", "rumpf") * stufe(0.18, 0.25, k.zz) * stufe(0.54, 0.47, k.y)
        w = np.maximum(w, stufe(0.075, 0.045, k.y + 0.3 * h) * k.tag("bein", "pfote"))
        return misch(f, misch(c(224, 208, 184), c(255, 248, 232), k.s), w), 1 - w


class Dachshund(Glatthund):
    """Black, with tan over the eyes, on the muzzle, the chest and the feet."""

    schnauze = c(36, 30, 30)
    ohr_ton = c(0.86, 0.82, 0.80)

    def zeichnung(self, k, f, h):
        am_kopf = np.maximum(stufe(-0.010, -0.026, k.hz + 0.2 * h) * stufe(0.40, 0.58, k.tz), stufe(0.0115, 0.0075, np.linalg.norm(np.column_stack([abs(k.p[:, 0]), k.p[:, 1:]]) - self.l.kopf(0.415, 0.047, 0.022), axis=1))) * k.kopf
        brust = stufe(0.046, 0.028, np.hypot(abs(k.x) - 0.040, 0.8 * (k.y - 0.385)) + 0.3 * h) * k.tag("hals", "rumpf") * stufe(0.17, 0.23, k.zz)
        fuss = stufe(0.17, 0.11, k.y + 0.3 * h) * k.tag("bein", "pfote")
        w = np.maximum.reduce([am_kopf, brust, fuss])
        return misch(f, misch(c(196, 122, 62), c(228, 158, 92), k.s), w), 1 - w


def spitz_leib():
    """Small, all hair, with pricked ears and the tail curled over the back."""
    return hund_leib(spitz=True)


class Spitz(Hund):
    zotte = dict(d=0.0135, lang=0.058, breit=0.0100)
    zotte_hoch = 0.0074

    def farben(self, k):
        f = c(238, 232, 224) * (0.88 + 0.2 * rauschen(k.p, 7, 3))[:, None]
        f = f * misch(c(1, 1, 1), c(0.80, 0.72, 0.62), stufe(0.40, 0.72, rauschen(k.p, 5, 17)) * 0.5 * stufe(0.40, 0.52, k.y))
        return f * self.umauge(k.p), np.ones(len(f))

    def ohr_hinten(self, k):
        f = Fell.ohr_hinten(self, k)
        f[:, :3] *= c(0.92, 0.86, 0.80)
        return f


def hund():
    l = hund_leib()
    m = Hund(l, 0.006)
    # A few tufts that break the outline: cheeks, bib, tip of the tail.
    w = l.fein[np.random.default_rng(3).permutation(len(l.fein))]
    k = flecken(w[(w[:, 2] > 0.30) & (w[:, 2] < 0.40) & (w[:, 1] > 0.56) & (w[:, 1] < 0.67) & (abs(w[:, 0]) > 0.055)], 0.028, 2)[:14]
    straehnen(l, k, lambda p: np.array([p[0] * 5, -0.8, -0.75]), 0.060, 0.012, None, biegen=0.10, wild=0.08)
    k = flecken(w[(w[:, 2] > 0.26) & (w[:, 1] > 0.34) & (w[:, 1] < 0.50) & (abs(w[:, 0]) < 0.06)], 0.028, 2)[:16]
    straehnen(l, k, (0, -1, -0.12), 0.034, 0.015, None, biegen=0.10, wild=0.12)
    k = flecken(w[(w[:, 2] < -0.33) & (w[:, 1] > 0.72)], 0.020, 2)[:18]
    straehnen(l, k, lambda p: np.array([0, 0.45, 0.9]) + eins(p - [0, 0.76, -0.39]) * [0.8, 0.5, 0.3] * 0.35, 0.044, 0.016, "tail3", biegen=0.05, wild=0.08)
    aus = [("", l, m, (6000, 1500, 300), 0.0062)]
    for wer, maler in (("laufhund", Glatthund), ("hofhund", Hofhund), ("dachshund", Dachshund)):
        b = glatt_leib(wer)
        aus.append((wer, b, maler(b, 0.006), HUNDE[wer]["zahlen"], 0.0062))
    b = spitz_leib()
    b.farbdichte = 0.8
    aus.append(("spitz", b, Spitz(b, 0.006), (5000, 1300, 260), 0.0066))
    return l, aus


def fuchs_leib():
    g = gestell(
        dict(body=(0.275, -0.015), hips=(0.345, -0.195), spine=(0.358, -0.045), chest=(0.345, 0.112), neck1=(0.335, 0.185), neck2=(0.395, 0.240), head=(0.450, 0.285), jaw=(0.427, 0.325), tail1=(0.362, -0.250), tail2=(0.325, -0.335), tail3=(0.275, -0.440)),
        [(0.046, 0.318, -0.203), (0.056, 0.212, -0.146), (0.047, 0.104, -0.248), (0.045, 0.024, -0.225)],
        [(0.038, 0.352, 0.128), (0.049, 0.285, 0.172), (0.050, 0.205, 0.120), (0.046, 0.058, 0.140), (0.045, 0.022, 0.150)],
        (0.032, 0.502, 0.282),
    )
    l = Leib("fuchs", g)
    l.mass = 0.5
    l.schaerfe = 0.0016
    l.rumpf((0, 0.332, -0.280), (0, 0.338, 0.215), {
        0: (0.014, -0.014, 0.014), 0.04: (0.042, -0.040, 0.034), 0.15: (0.060, -0.070, 0.060), 0.33: (0.056, -0.072, 0.060), 0.55: (0.058, -0.088, 0.067), 0.76: (0.064, -0.104, 0.071),
        0.91: (0.059, -0.090, 0.061), 0.985: (0.034, -0.054, 0.034), 1: (0.014, -0.014, 0.014)}, [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.018, 2.1, tag="rumpf")
    pfoten(l, [0.058, 0.034, 0.0170, 0.0145], [0.042, 0.026, 0.0165, 0.0145], 0.0185, 0.022)
    # A full bib under a slim neck, short breeches.
    l.kette([(0, 0.352, 0.140), (0, 0.392, 0.215), (0, 0.440, 0.272)], [0.080, 0.070, 0.053], ["chest", "neck1", "head"], 0.034, tag="kragen", wolle=True)
    l.kegel((0, 0.325, 0.195), (0, 0.262, 0.172), 0.046, 0.022, "chest", 0.034, tag="kragen", wolle=True)
    l.kegel((0.044, 0.292, -0.240), (0.046, 0.225, -0.224), 0.032, 0.013, ("thigh_l", "shin_l"), 0.026, (0.8, 1), beide=True, tag="hose", wolle=True)
    # Head: wide at the cheeks, then a thin pointed muzzle.
    l.kopf = kopf = Kopf((0, 0.492, 0.258), (0, 0.424, 0.462))
    l.rumpf(kopf.a, kopf.b, {
        0: (0.014, -0.020, 0.020), 0.08: (0.034, -0.042, 0.045), 0.25: (0.041, -0.053, 0.057), 0.40: (0.036, -0.049, 0.049), 0.52: (0.020, -0.039, 0.029), 0.68: (0.0105, -0.031, 0.0190),
        0.86: (0.0055, -0.0255, 0.0132), 0.96: (0.002, -0.020, 0.0098), 1: (-0.002, -0.012, 0.004)}, [(0, "head"), (1, "head")], 0.012, 2.15, tag="kopf")
    l.kegel(kopf(0.36, -0.040, 0.012), kopf(0.90, -0.0245, 0.0), 0.0165, 0.0070, "jaw", 0.008, tag="kopf")
    l.kegel(kopf(0.36, 0.028, 0.019), kopf(0.47, 0.016, 0.027), 0.0105, 0.0075, "head", 0.010, beide=True, tag="kopf")
    l.kegel(kopf(0.20, -0.026, 0.044), kopf(0.36, -0.034, 0.036), 0.025, 0.017, "head", 0.020, beide=True, tag="kopf")
    l.kette([kopf(0.965, -0.0195, 0.0), kopf(0.90, -0.0210, 0.0095), kopf(0.68, -0.0260, 0.0195), kopf(0.54, -0.0225, 0.030)], [0.0021, 0.0021, 0.0020, 0.0014], ["head"] * 4, 0.002, weg=True, beide=True)
    l.kegel(kopf(0.965, -0.001, 0), kopf(1.0, -0.003, 0), 0.0092, 0.0084, "head", 0.0025, (1.15, 0.9), tag="nase")
    l.kegel(kopf(1.035, -0.003, 0.0046), kopf(0.99, -0.001, 0.0052), 0.0024, 0.0018, "head", 0.002, weg=True, beide=True)
    # The brush: thin at the root, thickest behind the middle.
    l.kette([(0, 0.355, -0.235), (0, 0.338, -0.305), (0, 0.304, -0.385), (0, 0.268, -0.475), (0, 0.240, -0.565), (0, 0.226, -0.650)], [0.020, 0.032, 0.048, 0.056, 0.047, 0.013], ["tail1", "tail1", "tail2", "tail3", "tail3", "tail3"], 0.022, tag="rute", wolle=True)
    l.spitze = (0, 0.230, -0.640)
    l.lupe = [(kopf(0.55), 0.145, 1.85)]
    l.packen()
    l.wolle_k = 0.014
    zottig(l, 0.005, dict(d=0.018, lang=0.050, breit=0.016), 0.0080)
    l.augen(kopf(0.485, 0.0115, 0.0300), 0.0086, richtung=(0.58, 0.10, 0.80), tief=0.48)
    # Tall ears that always stand.
    ohr = lambda t: max(0.0, 1 - t) ** 0.62 * (0.86 + 0.42 * t)
    l.blatt("ohr", (0.0310, 0.497, 0.283), (0.0540, 0.592, 0.284), 0.0325, (0.40, -0.05, 1), "ear_l", biegen=-0.05, hohl=0.50, form=ohr, lang=6, quer=4, beide=True, dick=0.007)
    l.fern = ("ohr",)
    return l


class Fuchs(Fell):
    strich = (420, 0.026, 0.0010)
    zotte = dict(d=0.0100, lang=lambda p: 0.030 + 0.020 * ((p[:, 2] > 0.10) | (p[:, 2] < -0.27)), breit=0.0070)
    zotte_hoch = 0.0044
    iris, lid = c(196, 120, 28), c(22, 15, 13)
    pupille = (0.42, 0.88)
    ohrfarbe = c(214, 178, 156)

    def farben(self, k):
        p = k.p
        h = 0.08 * (k.s - 0.5) + 0.22 * (rauschen(p, 11, 11) - 0.5) + 0.07 * (k.los - 0.5)
        f = c(232, 222, 212) * (0.88 + 0.2 * rauschen(p, 10, 3))[:, None]
        # Deeper red along the spine, paler flanks.
        ruecken = stufe(0.345, 0.40, k.y + 0.2 * h) * (1 - k.kopf)
        f = f * misch(c(1.06, 1.12, 1.2), c(0.86, 0.76, 0.70), ruecken)
        strumpf = stufe(0.185, 0.115, k.y + 0.30 * h) * k.tag("bein", "pfote")
        brust = stufe(0.052, 0.030, abs(k.x) + 0.16 * h) * k.tag("kragen", "rumpf") * stufe(0.12, 0.17, k.zz) * stufe(0.440, 0.405, k.y)
        bauch = stufe(0.262, 0.240, k.y + 0.15 * h) * k.tag("rumpf", "kragen")
        # White from the lips over the cheeks down to the bib, a dark tear before the eye.
        wange = k.kopf * stufe(-0.013, -0.022, k.hz + 0.05 * h - 0.012 * stufe(0.45, 0.25, k.tz)) * stufe(0.10, 0.2, k.tz)
        spitze = k.tag("rute") * stufe(-0.545, -0.575, k.zz + 0.35 * h)
        weiss = np.maximum.reduce([brust, bauch, wange, spitze])
        traene = k.kopf * stufe(0.007, 0.002, abs(k.hz + 0.006)) * stufe(0.52, 0.58, k.tz) * stufe(0.80, 0.66, k.tz) * 0.7
        dunkel = np.maximum(strumpf, traene) * (1 - weiss * 0.8)
        f = misch(f, misch(c(222, 208, 188), c(255, 250, 238), k.s), weiss)
        f = misch(f, misch(c(26, 19, 17), c(62, 46, 40), k.s), dunkel)
        return f, (1 - weiss) * (1 - dunkel)

    def kleines(self, k, f, a):
        f, a = self.nase(k, f, a, stufe(0.4, 0.6, k.tag("nase")), c(32, 25, 25))
        return super().kleines(k, f, a)

    def ohr(self, k):
        f = super().ohr(k)
        spitz = stufe(0.62, 0.92, k.s)[:, None]
        f[:, :3] = misch(f[:, :3], c(40, 28, 24), spitz[:, 0] * 0.8)
        f[:, 3] *= 1 - spitz[:, 0]
        return f

    def ohr_hinten(self, k):
        f = super().ohr_hinten(k)
        m = stufe(0.16, 0.34, k.s)
        return np.column_stack([misch(f[:, :3], c(46, 34, 30) * (0.8 + 0.5 * rauschen(k.p, 90, 4))[:, None], m), 1 - m])


def fuchs():
    l = fuchs_leib()
    m = Fuchs(l, 0.0045)
    w = l.fein[np.random.default_rng(3).permutation(len(l.fein))]
    t, h, _ = l.kopf.lage(w)
    # Cheeks flare out behind the jaw, the brush frays.
    k = flecken(w[(t > 0.02) & (t < 0.30) & (h > -0.050) & (h < -0.008) & (abs(w[:, 0]) > 0.046)], 0.015, 2)[:22]
    straehnen(l, k, lambda p: np.array([p[0] * 11, -0.62, -0.70]), 0.040, 0.0085, None, biegen=0.10, wild=0.07)
    k = flecken(w[(w[:, 2] > 0.18) & (w[:, 1] > 0.24) & (w[:, 1] < 0.37) & (abs(w[:, 0]) < 0.042)], 0.020, 2)[:16]
    straehnen(l, k, (0, -1, -0.12), 0.025, 0.010, None, biegen=0.10, wild=0.12)
    k = flecken(w[(w[:, 2] < -0.40)], 0.026, 2)[:40]
    straehnen(l, k, lambda p: np.array([0, -0.16, -1.0]) + eins(p - [0, 0.262, -0.50]) * [0.8, 0.6, 0.1] * 0.42, 0.046, 0.012, "tail3", biegen=0.05, wild=0.08)
    return l, [("", l, m, (6000, 1500, 300), 0.0045)]


def katze_leib():
    g = gestell(
        dict(body=(0.185, -0.022), hips=(0.234, -0.152), spine=(0.237, -0.044), chest=(0.223, 0.076), neck1=(0.214, 0.122), neck2=(0.250, 0.152), head=(0.286, 0.182), jaw=(0.264, 0.215), tail1=(0.237, -0.215), tail2=(0.262, -0.292), tail3=(0.318, -0.352)),
        [(0.034, 0.216, -0.174), (0.042, 0.142, -0.122), (0.034, 0.066, -0.205), (0.032, 0.0145, -0.186)],
        [(0.026, 0.242, 0.088), (0.034, 0.190, 0.118), (0.035, 0.128, 0.082), (0.031, 0.037, 0.098), (0.030, 0.0135, 0.106)],
        (0.032, 0.332, 0.198),
    )
    l = Leib("katze", g)
    l.mass = 0.34
    l.schaerfe = 0.0011
    l.rumpf((0, 0.216, -0.236), (0, 0.220, 0.152), {
        0: (0.008, -0.008, 0.008), 0.04: (0.031, -0.030, 0.026), 0.16: (0.050, -0.058, 0.048), 0.38: (0.045, -0.060, 0.049), 0.60: (0.044, -0.068, 0.052), 0.80: (0.046, -0.066, 0.050),
        0.93: (0.038, -0.050, 0.036), 1: (0.008, -0.008, 0.008)}, [(0.1, "hips"), (0.27, "hips"), (0.5, "spine"), (0.75, "chest"), (1, "chest")], 0.012, 2.1, tag="rumpf")
    pfoten(l, [0.049, 0.029, 0.0145, 0.0125], [0.034, 0.021, 0.0150, 0.0130], 0.0152, 0.018)
    l.kette([(0, 0.232, 0.095), (0, 0.262, 0.140), (0, 0.288, 0.180)], [0.056, 0.047, 0.040], ["chest", "neck1", "head"], 0.022, tag="hals")
    l.kopf = kopf = Kopf((0, 0.318, 0.152), (0, 0.283, 0.270))
    l.rumpf(kopf.a, kopf.b, {
        0: (0.008, -0.010, 0.012), 0.10: (0.030, -0.032, 0.034), 0.32: (0.040, -0.044, 0.050), 0.54: (0.034, -0.044, 0.049), 0.72: (0.018, -0.037, 0.036), 0.88: (0.006, -0.028, 0.022),
        1: (-0.002, -0.014, 0.008)}, [(0, "head"), (1, "head")], 0.010, 2.1, tag="kopf")
    # Cheeks, whisker pads, chin, nose.
    l.kegel(kopf(0.50, -0.020, 0.034), kopf(0.62, -0.024, 0.028), 0.020, 0.016, "head", 0.014, beide=True, tag="kopf")
    l.kegel(kopf(0.84, -0.0145, 0.0085), kopf(0.93, -0.0145, 0.0085), 0.0125, 0.0105, "head", 0.006, beide=True, tag="kopf")
    l.kegel(kopf(0.76, -0.030, 0), kopf(0.90, -0.0285, 0), 0.0105, 0.0085, "jaw", 0.006, tag="kopf")
    l.kegel(kopf(0.62, 0.015, 0.0), kopf(0.98, -0.002, 0.0), 0.0125, 0.0066, "head", 0.010, tag="kopf")
    l.kegel(kopf(1.0, -0.0035, 0.0), kopf(1.02, -0.005, 0.0), 0.0050, 0.0040, "head", 0.002, (1.35, 0.9), tag="nase")
    l.kette([kopf(1.04, -0.012, 0.0), kopf(1.04, -0.020, 0.0), kopf(0.98, -0.026, 0.011), kopf(0.86, -0.025, 0.021)], [0.0017, 0.0019, 0.0019, 0.0013], ["head"] * 4, 0.0015, weg=True, beide=True)
    l.kette([(0, 0.232, -0.205), (0, 0.244, -0.255), (0, 0.268, -0.302), (0, 0.312, -0.350), (0, 0.366, -0.372), (0, 0.408, -0.352)], [0.0205, 0.0175, 0.0165, 0.0165, 0.0160, 0.0105], ["tail1", "tail1", "tail2", "tail3", "tail3", "tail3"], 0.010, tag="rute")
    l.spitze = (0, 0.40, -0.37)
    l.lupe = [(kopf(0.6), 0.10, 1.9)]
    l.packen()
    l.augen(kopf(0.70, 0.0055, 0.0265), 0.0128, richtung=(0.42, 0.08, 0.90), tief=0.42)
    ohr = lambda t: max(0.0, 1 - t) ** 0.72
    l.blatt("ohr", (0.0290, 0.336, 0.192), (0.0480, 0.386, 0.198), 0.0290, (0.32, -0.05, 1), "ear_l", biegen=-0.04, hohl=0.55, form=ohr, lang=5, quer=4, beide=True, dick=0.006)
    l.fern = ("ohr",)
    return l


class Katze(Fell):
    strich = (620, 0.016, 0.0006)
    zotte = dict(d=0.0062, lang=0.019, breit=0.0042)
    zotte_hoch = 0.0019
    iris, lid = c(168, 186, 62), c(28, 21, 20)
    pupille = (0.36, 0.92)
    ohrfarbe = c(224, 160, 146)

    def farben(self, k):
        p = k.p
        h = 0.10 * (k.s - 0.5) + 0.26 * (rauschen(p, 18, 11) - 0.5)
        f = c(228, 218, 206) * (0.88 + 0.2 * rauschen(p, 16, 3))[:, None]
        # Tabby: rings on trunk, legs and tail, an M on the brow, lines on the cheeks.
        band = np.where(k.tag("rute") > 0.5, (p[:, 1] * 1.0 - p[:, 2] * 0.75) * 27, np.where(k.tag("bein") > 0.5, p[:, 1] * 40, p[:, 2] * 24 + abs(k.x) * 7 + 1.4 * (k.y - 0.2) * 7))
        streif = stufe(0.44, 0.92, 0.5 + 0.5 * np.sin(2 * np.pi * (band + 2.6 * h))) * (1 - k.kopf) * stufe(0.165, 0.21, k.y + 0.05 * h + 0.06 * (k.tag("bein", "rute") > 0.5))
        rueck = stufe(0.014, 0.005, abs(k.x) + 0.02 * h) * k.tag("rumpf", "hals") * stufe(0.24, 0.255, k.y)
        stirn = k.kopf * stufe(0.40, 0.75, 0.5 + 0.5 * np.cos(2 * np.pi * abs(k.x) / 0.0155 + 0.6)) * stufe(0.008, 0.02, k.hz) * stufe(0.70, 0.60, k.tz)
        wange = k.kopf * stufe(0.45, 0.8, 0.5 + 0.5 * np.sin(k.hz * 420 + k.tz * 5)) * stufe(0.62, 0.5, k.tz) * stufe(0.033, 0.040, abs(k.x)) * 0.8
        dunkel = np.maximum.reduce([streif, rueck, stirn, wange])
        f = f * misch(c(1, 1, 1), c(0.60, 0.54, 0.49), dunkel * 0.85)
        brust = stufe(0.036, 0.020, abs(k.x) + 0.07 * h) * k.tag("rumpf", "hals") * stufe(0.095, 0.135, k.zz) * stufe(0.285, 0.26, k.y)
        bauch = stufe(0.165, 0.152, k.y + 0.05 * h) * k.tag("rumpf", "hals")
        socke = stufe(0.036, 0.026, k.y + 0.04 * h) * k.tag("bein", "pfote")
        schnauze = k.kopf * stufe(0.70, 0.80, k.tz - 0.9 * np.maximum(k.hz, -0.05) * 5 * 0.4) * stufe(0.012, -0.004, k.hz)
        weiss = np.maximum.reduce([brust, bauch, socke, schnauze])
        return misch(f, misch(c(228, 214, 194), c(255, 250, 238), k.s), weiss), 1 - weiss

    def kleines(self, k, f, a):
        f, a = self.nase(k, f, a, stufe(0.4, 0.6, k.tag("nase")), c(206, 120, 112))
        return super().kleines(k, f, a)

    def bart(self, k):
        return np.column_stack([np.tile(c(250, 246, 236), (len(k.p), 1)), np.zeros(len(k.p))])


def katze():
    l = katze_leib()
    m = Katze(l, 0.0032)
    for i, (h, r) in enumerate(((-0.010, 0.10), (-0.0145, -0.04), (-0.019, -0.20))):
        a = l.kopf(0.90, h, 0.016)
        l.blatt("bart", a, a + np.array([0.044, r * 0.045 + 0.004, 0.006 - 0.004 * i]), 0.00045, (0, 0.3, 1), "head", biegen=-0.08, form=lambda t: 1 - 0.8 * t, lang=2, quer=1, beide=True)
    return l, [("", l, m, (5800, 1500, 300), 0.0032)]


# ------------------------------------------------------------------ birds


VOGELNAMEN = "wurzel rumpf hals kopf schwanz fluegel_l hand_l fluegel_r hand_r bein_l lauf_l zehen_l bein_r lauf_r zehen_r".split()
VOGELVATER = [None, "wurzel", "rumpf", "hals", "rumpf", "rumpf", "fluegel_l", "rumpf", "fluegel_r", "rumpf", "bein_l", "lauf_l", "rumpf", "bein_r", "lauf_r"]


def vogelgestell(huhn):
    lang = 0.211 if huhn else 0.318
    p = [[0, 0, 0], [0, 0.205, 0], [0, 0.245, 0.07], [0, 0.345, 0.118] if huhn else [0, 0.300, 0.112], [0, 0.232, -0.118] if huhn else [0, 0.208, -0.135]]
    x, y = (0.066, 0.222) if huhn else (0.052, 0.226)
    for s in (1, -1):
        p += [[s * x, y, 0.062], [s * (x + lang * 0.44), y, 0.062]]
    for s in (1, -1):
        p += [[0.040 * s, 0.150, 0.004], [0.040 * s, 0.088, -0.022], [0.040 * s, 0.013, 0.008]]
    return {n: (v, o) for n, v, o in zip(VOGELNAMEN, VOGELVATER, p)}


def schwinge(l, lang, tief, hand, namen=("fluegel_l", "hand_l")):
    """The arm with its coverts as one arched sheet, the flight feathers as blades below it."""
    s = l.o(namen[0])
    m, n = 9, 5
    for sp in (1, -1):
        p, st = [], []
        for i in range(m):
            t = i / (m - 1)
            x = t * lang
            vorn = 0.020 - 0.030 * t * t
            hinten = -tief * (0.86 + 0.25 * t - 0.62 * t**3)
            for j in range(n):
                u = j / (n - 1)
                z = vorn + (hinten - vorn) * u
                p.append([s[0] - 0.006 + x, s[1] + 0.017 * np.sin(np.pi * min(1, u * 0.8 + 0.22)) * (1 - 0.6 * t), s[2] + z])
                st.append([t, u])
        p = np.array(p)
        g = p.reshape(m, n, 3)
        nn = eins(np.cross(np.gradient(g, axis=1), np.gradient(g, axis=0))).reshape(-1, 3)
        nn *= np.sign(nn[:, 1:2].mean())
        tri = [x for i in range(m - 1) for j in range(n - 1) for e in [i * n + j] for x in ([e, e + n, e + n + 1], [e, e + n + 1, e + 1])]
        q = np.array([sp, 1, 1.0])
        w = np.zeros((len(p), 40))
        b = stufe(0.30, 0.62, np.array(st)[:, 0])
        a_, h_ = (l.nr(x if sp > 0 else x.replace("_l", "_r")) for x in namen)
        w[:, a_], w[:, h_] = 1 - b, b
        l.teile.append(Teil("decke", p * q, nn * q, tri, st, w))
    ansatz = l.o(namen[1])
    for j in range(hand):
        q = j / (hand - 1)
        # Fingers fan out from pointing outward to pointing back.
        w = 0.10 + 1.25 * q**0.85
        a = ansatz + [0.012 - 0.030 * q, -0.004 - 0.0012 * j, 0.004 - tief * 0.55 * q]
        b = a + np.array([np.cos(w), 0, -np.sin(w)]) * lang * (0.80 - 0.26 * q)
        l.blatt("schwungfeder", a, b, tief * 0.155, Y, "hand_l", biegen=-0.05, hohl=0.18, form=lambda t: (0.55 + 0.6 * t) if t < 0.7 else 0.97 * np.sqrt(max(0, 1 - ((t - 0.7) / 0.305) ** 2)), lang=4, quer=2, beide=True)
    for j in range(max(3, hand - 2)):
        q = j / max(2, hand - 3)
        a = s + [lang * (0.40 - 0.36 * q), -0.006, -tief * 0.45]
        b = a + np.array([0.16 - 0.10 * q, 0, -1]) * tief * (0.92 - 0.10 * q)
        l.blatt("schwungfeder", a, b, tief * 0.17, Y, "fluegel_l", biegen=-0.04, hohl=0.18, form=lambda t: 1.0 if t < 0.72 else np.sqrt(max(0, 1 - ((t - 0.72) / 0.285) ** 2)), lang=3, quer=2, beide=True)


def vogelbeine(l, dick, zeh):
    for s in (1, -1):
        e = "_l" if s > 0 else "_r"
        a, b = l.o("lauf" + e), l.o("zehen" + e)
        if s > 0:
            l.rohr("lauf", [a + [0, 0.02, 0.006], a, b + (a - b) * 0.5, b + [0, 0.004, 0]], [dick * 1.25, dick * 1.1, dick * 0.85, dick * 1.15], "lauf_l", 7, beide=True)
            for w, z in ((-0.52, 0.92), (0.0, 1.12), (0.52, 0.92), (3.0, 0.55)):
                r = np.array([np.sin(w), 0, np.cos(w)])
                l.rohr("zeh", [b + [0, 0.002, 0], b + r * zeh * 0.45 * z + [0, 0.001 - b[1] * 0.35, 0], b + r * zeh * 0.85 * z + [0, 0.0055 - b[1], 0], b + r * zeh * 1.1 * z + [0, 0.002 - b[1], 0]], [dick * 0.85, dick * 0.72, dick * 0.62, dick * 0.12], "zehen_l", 5, beide=True)


def huhn_leib(art=""):
    l = Leib("huhn", vogelgestell(True))
    hahn, kueken = art == "hahn", art == "kueken"
    l.mass = 0.32
    l.schaerfe = 0.0012
    q = 0.92 if kueken else 1.0
    r = {0: (0.012, -0.004, 0.012), 0.05: (0.040, -0.016, 0.030), 0.20: (0.066, -0.050, 0.062), 0.42: (0.072, -0.086, 0.084), 0.66: (0.066, -0.104, 0.089), 0.86: (0.052, -0.088, 0.070), 0.97: (0.030, -0.050, 0.038), 1: (0.01, -0.012, 0.012)}
    if kueken:
        r = {0: (0.01, -0.01, 0.01), 0.1: (0.050, -0.040, 0.050), 0.35: (0.078, -0.076, 0.084), 0.65: (0.078, -0.088, 0.088), 0.9: (0.050, -0.060, 0.056), 1: (0.01, -0.012, 0.012)}
    l.rumpf((0, 0.212 + 0.012 * hahn, -0.158 + 0.05 * kueken), (0, 0.222 + 0.016 * hahn, 0.128 - 0.02 * kueken), {t: tuple(np.array(v) * q) for t, v in r.items()}, [(0, "schwanz"), (0.2, "rumpf"), (1, "rumpf")], 0.014, 2.0, tag="rumpf")
    if kueken:
        l.kette([(0, 0.24, 0.045), (0, 0.305, 0.090)], [0.072, 0.064], ["hals", "kopf"], 0.03, tag="hals")
        k = np.array([0, 0.328, 0.098])
        l.kegel(k, k + [0, 0.002, 0.006], 0.066, 0.062, "kopf", 0.02, tag="kopf")
    else:
        # The cape falls over the shoulders.
        d = 1.18 if hahn else 1.0
        l.kette([(0, 0.246, 0.062), (0, 0.302, 0.098), (0, 0.352 + 0.018 * hahn, 0.120)], [0.066 * d, 0.045 * d, 0.032 * d], ["rumpf", "hals", "kopf"], 0.024, tag="hals")
        k = np.array([0, 0.366 + 0.020 * hahn, 0.128])
        l.kegel(k, k + [0, -0.003, 0.014], 0.031, 0.026, "kopf", 0.012, tag="kopf")
    l.kopf = Kopf(k + [0, 0, -0.03], k + [0, -0.004, 0.05])
    l.kegel((0.040, 0.168, 0.006), (0.040, 0.092, -0.018), 0.046 * q, 0.017, ("bein_l", "lauf_l"), 0.02, beide=True, tag="hose")
    if not kueken:
        l.kegel((0, 0.235, -0.115), (0, 0.268, -0.165), 0.045, 0.020, "schwanz", 0.03, (0.8, 1), tag="rumpf")
    l.lupe = [(k + [0, 0, 0.01], 0.075, 1.7)]
    l.packen()
    s = 1.6 if kueken else 1.0
    b = k + [0, -0.003 * s, 0.030 * s + 0.007 * kueken]
    l.rohr("schnabel", [b + [0, 0.002, -0.010], b + [0, 0.002, 0.004], b + [0, -0.001, 0.018 * s], b + [0, -0.008, 0.029 * s]], [0.0135 * s, 0.0125 * s, 0.0078 * s, 0.0012], "kopf", 8, flach=0.95)
    l.augen(k + np.array([0.030 * (1.92 if kueken else 1), 0.006, 0.014 * s]), 0.0082 * (1.45 if kueken else 1.05), "kopf", richtung=(0.90, 0.10, 0.42), tief=0.3)
    if not kueken:
        m = 1.65 if hahn else 1.0
        kamm = lambda t: (0.55 + 0.45 * abs(np.sin(np.pi * (0.5 + 4 * t)))) * np.sin(np.pi * min(1, 0.12 + 0.86 * t)) ** 0.6
        l.blatt("kamm", k + [0, 0.022, 0.034], k + [0, 0.022 + 0.018 * m, -0.022 * m], 0.0165 * m, X, "kopf", form=kamm, lang=16, quer=2, dick=0.0065)
        l.blatt("kamm", k + [0.007, -0.016, 0.030], k + [0.010, -0.016 - 0.030 * m, 0.024], 0.0085 * m, (1, 0, 0.3), "kopf", form=lambda t: np.sin(np.pi * min(1, 0.2 + 0.8 * t)) ** 0.7, lang=4, quer=2, beide=True, dick=0.005)
        schwinge(l, 0.135, 0.098, 6)
        st = l.o("schwanz")
        if hahn:
            for i in range(-1, 2):
                for h in range(4):
                    a = st + [0.010 * i, 0.012, -0.022]
                    l.blatt("sichel", a, a + np.array([0.030 * i * (1 + 0.3 * h), 0.150 - 0.020 * h, -0.098 - 0.034 * h]), 0.0150, (0.35 * i, 0.55, 0.8), "schwanz", biegen=-0.42 - 0.05 * h, hohl=0.3, form=lambda t: (0.65 + 0.4 * t) * np.sqrt(max(0, 1 - t**5)), lang=7, quer=2)
        else:
            for i in range(-3, 4):
                a = st + [0.007 * i, 0.010, -0.026]
                l.blatt("steuerfeder", a, a + np.array([0.013 * i, 0.105 - 0.0055 * i * i, -0.068 - 0.002 * i * i]), 0.021, (0.75 * np.sign(i) + 0.001, 0.42, 0.55), "schwanz", biegen=0.05, hohl=0.2, form=lambda t: (0.6 + 0.45 * t) if t < 0.7 else 0.92 * np.sqrt(max(0, 1 - ((t - 0.7) / 0.305) ** 2)), lang=4, quer=2)
    else:
        a = l.o("fluegel_l")
        l.blatt("flaum", a + [0.012, 0.010, 0.0], a + [0.060, 0.0, -0.030], 0.030, Y, "fluegel_l", hohl=0.4, lang=3, quer=2, beide=True)
    vogelbeine(l, 0.0062, 0.040)
    l.fern = ("kamm", "steuerfeder", "sichel", "schnabel", "decke", "lauf")
    return l


class Vogelkleid(Maler):
    iris, lid = c(226, 126, 38), c(60, 34, 28)
    pupille = (0.55, 0.55)
    haut_hoch = 0.0021
    bein = c(222, 156, 64)
    schnabelfarbe = c(224, 168, 84)
    kammfarbe = c(206, 40, 32)
    daune = False

    def __init__(self, l, zelle=0.004):
        self.l = l
        vorab(l, zelle)
        k = l.kopf.a
        g = lambda p: 0.42 + 0.58 * stufe(0.02, 0.13, np.linalg.norm(p - k, axis=1))
        self.federn = Zotten(l, lambda p: 0.0125 * g(p), lambda p: 0.036 * g(p), lambda p: 0.0105 * g(p), "haar" if self.daune else "feder", wo=lambda p: p[:, 1] > 0.10)

    def haut(self, k):
        p, n = k.p, k.n
        nb = self.federn.nachbarn(p)
        z = self.federn(p, n, nb)
        da = z[:, 0] >= 0
        k.los = np.where(da, self.federn.los[z[:, 0].astype(int)], 0.5)
        k.lz, k.qz, k.z = np.where(da, z[:, 1], 0.5), np.where(da, abs(z[:, 2]), 0.3), np.where(da, z[:, 3], 0.4)
        k.s = striche(p, k.f, 700, 0.010, 2)
        k.kopf, k.hals = k.tag("kopf"), k.tag("hals")
        k.y, k.zz, k.x = p[:, 1], p[:, 2], p[:, 0]
        f, a = self.farben(k)
        f = f * (0.74 + 0.16 * k.s + 0.30 * (k.z - 0.4) + 0.10 * (k.los - 0.5))[:, None]
        g = self.lidrand(f, k, 1.6, self.augenring)
        a = a * (1 - np.clip(abs(g - f).sum(1) / 60, 0, 1))
        f = g * licht(k, 0.45, 0.14)
        federn, fluss = self.federn, k.f

        def relief(q, m):
            w = federn(q, m, nb)
            return (striche(q, fluss, 700, 0.010, 2) - 0.5) * 0.0003 + np.where(w[:, 0] >= 0, w[:, 3], 0.4) * self.haut_hoch

        return np.column_stack([f, np.clip(a, 0, 1)]), relief

    augenring = c(196, 62, 48)

    def fahne(self, k, dunkel=0.62):
        """One big feather: shaft, slanting barbs, darker rim."""
        s, t = k.s, k.t
        bart = 0.5 + 0.5 * np.sin((s * 26 + abs(t) * 7) * 6.28)
        f = c(214, 206, 198) * (dunkel + 0.14 * s + 0.09 * bart)[:, None]
        f = misch(f, f * 0.55, stufe(0.72, 1.0, abs(t)) * 0.6)
        return misch(f, f * 1.35, stufe(0.13, 0.04, abs(t)) * (1 - s * 0.6))

    def schwungfeder(self, k):
        return np.column_stack([self.fahne(k), np.ones(len(k.p))])

    def decke(self, k):
        """Three rows of coverts over one another."""
        f = np.zeros((len(k.p), 3))
        hoch = k.t
        q = np.full(len(hoch), 0.8)
        for reihe, zahl, y0, y1 in ((0, 9, 0.52, 1.05), (1, 13, 0.24, 0.62), (2, 18, -0.05, 0.34)):
            x = k.s * zahl + 0.5 * (reihe % 2) - (hoch - y0) * 1.3
            m = (x % 1 - 0.5) * 2
            v = (hoch - y0) / (y1 - y0)
            innen = v < np.sqrt(np.clip(1 - m * m, 0, 1)) * 0.28 + 0.72
            los = np.sin(np.floor(x) * 12.9 + reihe * 4.1) * 43758.5 % 1
            w = 0.58 + 0.34 * np.clip(v, 0, 1) + 0.12 * (los - 0.5) - 0.22 * stufe(0.6, 1.0, abs(m)) * v + 0.10 * stufe(0.16, 0.05, abs(m))
            q = np.where(innen, w, q * (1 - 0.25 * stufe(0.12, 0.0, v - np.sqrt(np.clip(1 - m * m, 0, 1)) * 0.28 - 0.72)))
        s = striche(k.p, np.tile(eins([0.3, 0, -1]), (len(k.p), 1)), 600, 0.012, 3)
        f = c(218, 210, 202) * (q * (0.86 + 0.22 * s))[:, None]
        return np.column_stack([f, np.ones(len(f))])

    def lauf(self, k):
        r = stufe(0.25, 0.5, abs((k.s * 9) % 1 - 0.5))
        f = self.bein * (0.78 + 0.26 * r)[:, None]
        return np.column_stack([f, np.zeros(len(f))])

    def zeh(self, k):
        return self.lauf(k)

    def schnabel(self, k):
        f = self.schnabelfarbe * (0.86 + 0.22 * np.sin(k.t * 6.28) ** 2)[:, None]
        # Nostril and the line of the mouth.
        spalt = stufe(0.035, 0.012, np.minimum(abs(k.t - 0.52), abs(k.t - 0.98))) * stufe(0.95, 0.6, k.s)
        loch = stufe(0.05, 0.03, np.hypot((k.s - 0.42) * 0.7, np.minimum(abs(k.t - 0.10), abs(k.t - 0.40))))
        return np.column_stack([misch(f, c(70, 40, 24), np.maximum(spalt * 0.7, loch)), np.zeros(len(f))])

    def kamm(self, k):
        n = rauschen(k.p, 420, 3, 2)
        f = self.kammfarbe * (0.74 + 0.4 * n)[:, None]
        return np.column_stack([misch(f, f * 1.25 + 14, stufe(0.5, 1, abs(k.t)) * 0.5), np.zeros(len(f))])

    kamm_hinten = kamm


class Huhn(Vogelkleid):
    def farben(self, k):
        f = c(222, 212, 202) * (0.9 + 0.16 * rauschen(k.p, 14, 3))[:, None]
        # A dark rim on each feather, the cape brighter.
        saum = stufe(0.62, 0.95, np.maximum(k.lz, k.qz * k.lz * 1.25)) * (1 - k.hals) * (1 - k.kopf)
        f = f * misch(c(1, 1, 1), c(0.52, 0.46, 0.44), saum * 0.75)
        f = f * misch(c(1, 1, 1), c(1.20, 1.14, 1.0), np.clip(k.hals + k.kopf, 0, 1))
        gesicht = k.kopf * stufe(0.128, 0.142, k.zz) * stufe(0.012, 0.004, abs(k.y - self.l.kopf.a[1] + 0.004) - 0.010)
        return misch(f, c(206, 74, 58), gesicht), 1 - gesicht

    def steuerfeder(self, k):
        return np.column_stack([self.fahne(k, 0.40), np.full(len(k.p), 0.9)])


class Hahn(Huhn):
    """Gold cape, dark breast, green sickles: markings of his own, only the back takes the dye."""

    def farben(self, k):
        f, a = super().farben(k)
        gold = np.clip(k.hals * stufe(0.225, 0.25, k.y) + k.kopf, 0, 1) * (a > 0.5)
        f = misch(f, misch(c(206, 112, 30), c(255, 196, 84), 0.5 * k.s + 0.5 * k.z), gold)
        dunkel = np.maximum(stufe(0.215, 0.185, k.y + 0.02 * k.los) * (1 - gold), stufe(-0.10, -0.13, k.zz)) * (1 - gold)
        f = misch(f, c(52, 60, 58), dunkel * 0.92)
        return f, a * (1 - np.maximum(gold, dunkel))

    def sichel(self, k):
        f = self.fahne(k, 0.7) / c(214, 206, 198) * misch(c(28, 66, 62), c(52, 104, 72), k.s)
        return np.column_stack([f, np.zeros(len(f))])


class Kueken(Vogelkleid):
    daune = True
    haut_hoch = 0.0026
    iris, augenring = c(40, 24, 18), c(120, 84, 40)
    bein, schnabelfarbe = c(230, 164, 92), c(236, 160, 84)

    def farben(self, k):
        f = misch(c(236, 182, 74), c(255, 226, 132), 0.5 * k.s + 0.5 * k.z)
        streif = stufe(0.016, 0.006, abs(abs(k.x) - 0.026) + 0.006 * k.los) * stufe(0.24, 0.27, k.y) * 0.45
        return misch(f, c(158, 104, 50), streif), np.zeros(len(f))

    def flaum(self, k):
        return np.column_stack([misch(c(228, 170, 66), c(255, 222, 124), k.s), np.zeros(len(k.p))])


def huhn():
    h, a, j = huhn_leib(), huhn_leib("hahn"), huhn_leib("kueken")
    j.farbdichte = 0.5
    return h, [("", h, Huhn(h), (4800, 1300, 300), 0.0042), ("hahn", a, Hahn(a), (5200, 1400, 320), 0.0042), ("kueken", j, Kueken(j), (2400, 700, 220), 0.0048)]


def kraehe_leib():
    l = Leib("kraehe", vogelgestell(False))
    l.mass = 0.32
    l.schaerfe = 0.0012
    l.rumpf((0, 0.205, -0.165), (0, 0.232, 0.122), {
        0: (0.010, -0.008, 0.012), 0.06: (0.026, -0.022, 0.026), 0.22: (0.042, -0.044, 0.046), 0.45: (0.052, -0.068, 0.064), 0.68: (0.052, -0.078, 0.068), 0.87: (0.044, -0.066, 0.055), 0.97: (0.026, -0.038, 0.030), 1: (0.01, -0.01, 0.012)},
        [(0, "schwanz"), (0.2, "rumpf"), (1, "rumpf")], 0.014, 2.0, tag="rumpf")
    l.kette([(0, 0.250, 0.068), (0, 0.290, 0.098), (0, 0.314, 0.112)], [0.053, 0.044, 0.036], ["rumpf", "hals", "kopf"], 0.020, tag="hals")
    k = np.array([0, 0.322, 0.116])
    l.kegel(k, k + [0, -0.003, 0.020], 0.0355, 0.0285, "kopf", 0.012, tag="kopf")
    l.kopf = Kopf(k + [0, 0, -0.03], k + [0, -0.004, 0.06])
    l.kegel((0.040, 0.165, 0.004), (0.040, 0.096, -0.018), 0.036, 0.0135, ("bein_l", "lauf_l"), 0.02, beide=True, tag="hose")
    l.lupe = [(k + [0, 0, 0.015], 0.075, 1.7)]
    l.packen()
    b = k + [0, -0.002, 0.036]
    l.rohr("schnabel", [b + [0, 0, -0.012], b + [0, 0.001, 0.004], b + [0, 0.000, 0.026], b + [0, -0.005, 0.044], b + [0, -0.013, 0.056]], [0.0165, 0.0150, 0.0115, 0.0070, 0.0010], "kopf", 8, flach=1.05)
    l.augen(k + np.array([0.032, 0.007, 0.018]), 0.0076, "kopf", richtung=(0.88, 0.12, 0.45), tief=0.3)
    schwinge(l, 0.190, 0.105, 7)
    st = l.o("schwanz")
    for i in range(-3, 4):
        a = st + [0.007 * i, 0.004 - 0.0015 * abs(i), -0.010]
        l.blatt("steuerfeder", a, a + np.array([0.013 * i, -0.030, -0.170 + 0.005 * i * i]), 0.0205, (0.10 * i, 1, 0), "schwanz", biegen=0.02, hohl=0.15, form=lambda t: (0.6 + 0.45 * t) if t < 0.75 else 0.94 * np.sqrt(max(0, 1 - ((t - 0.75) / 0.255) ** 2)), lang=4, quer=2)
    vogelbeine(l, 0.0052, 0.038)
    l.fern = ("steuerfeder", "schnabel", "decke", "lauf")
    return l


class Kraehe(Vogelkleid):
    """The hooded crow: a coat that takes the dye, black head, wings and tail."""

    iris, lid, augenring = c(58, 40, 30), c(24, 22, 24), c(30, 29, 34)
    bein, schnabelfarbe = c(52, 48, 50), c(58, 56, 62)
    schwarz = c(50, 52, 62)

    def farben(self, k):
        f = c(214, 212, 210) * (0.9 + 0.16 * rauschen(k.p, 14, 3))[:, None]
        latz = stufe(0.03, 0.02, abs(k.x) + 0.01 * k.los) * stufe(0.115, 0.13, k.zz) * stufe(0.20, 0.225, k.y)
        dunkel = np.maximum.reduce([k.kopf, k.hals * stufe(0.262, 0.285, k.y + 0.02 * (k.los - 0.5)), latz, k.tag("hose") * stufe(0.14, 0.12, k.y), stufe(-0.10, -0.125, k.zz)])
        return misch(f, self.schwarz * (0.8 + 0.7 * k.z)[:, None], dunkel), 1 - dunkel

    def schwungfeder(self, k):
        return np.column_stack([self.fahne(k, 0.8) / c(214, 206, 198) * self.schwarz, np.zeros(len(k.p))])

    steuerfeder = schwungfeder

    def decke(self, k):
        f = super().decke(k)
        f[:, :3] *= self.schwarz / c(200, 196, 190)
        f[:, 3] = 0
        return f


def kraehe():
    l = kraehe_leib()
    return l, [("", l, Kraehe(l), (4600, 1300, 300), 0.0042)]


ALLE = dict(schaf=schaf, ochse=ochse, schwein=schwein, reh=reh, hund=hund, fuchs=fuchs, katze=katze, huhn=huhn, kraehe=kraehe)


def zusammen():
    """All kinds into one table and five sheets."""
    aus = {}
    boegen = {}
    for art, (bogen, x, y, b, h) in PLATZ.items():
        if not (LAGER / (art + ".npz")).exists():
            print("fehlt noch:", art)
            continue
        with np.load(LAGER / (art + ".npz")) as d:
            f, n = boegen.setdefault(bogen, (np.zeros((*BOGEN[bogen][::-1], 4), "u1"), np.full((*BOGEN[bogen][::-1], 3), (128, 128, 255), "u1")))
            f[y : y + h, x : x + b], n[y : y + h, x : x + b] = d["farbe"], d["normal"]
            aus[art + "_blatt"] = bogen
            for k in d.files:
                if k in ("farbe", "normal"):
                    continue
                w = d[k]
                if k.endswith("_uv"):
                    w = np.round((w * [b, h] + [x, y]) / BOGEN[bogen] * 65535).astype("u2")
                aus[art + "_" + k] = w
    for bogen, (f, n) in boegen.items():
        fest = dict(compress_level=1) if os.environ.get("ENTWURF") else dict(optimize=True)
        Image.fromarray(f).save(HIER / "vorlage" / (bogen + ".png"), **fest)
        Image.fromarray(n).save(HIER / "vorlage" / (bogen + "_n.png"), **fest)
    (np.savez if os.environ.get("ENTWURF") else np.savez_compressed)(HIER / "vorlage" / "tiere.npz", **aus)


def main():
    LAGER.mkdir(parents=True, exist_ok=True)
    for art in sys.argv[1:]:
        print(art, flush=True)
        leib, wesen = ALLE[art]()
        _, _, _, b, h = PLATZ[art]
        # ENTWURF=1: a quarter of the paint, for a quick look.
        e = 2 if os.environ.get("ENTWURF") else 1
        netze, farbe, normal = bauen(wesen, b // e, h // e)
        farbe, normal = (x.repeat(e, 0).repeat(e, 1) for x in (farbe, normal))
        aus = dict(ort=leib.ort, namen=np.array(leib.namen), vater=np.array(leib.vater), stuecke=np.array(list(netze)), farbe=np.round(farbe * 255).astype("u1"), normal=np.round(normal * 255).astype("u1"))
        if "tail3" in leib.namen:
            for name, l, *_ in wesen:
                aus["nase" + ("_" + name if name else "")] = l.kopf(1.0)
            aus["spitze"] = np.array(getattr(leib, "spitze", leib.o("tail3") + [0, -0.08, 0]))
        for name, m in netze.items():
            for k, typ in (("p", "f4"), ("n", "f4"), ("t", "f4"), ("uv", "f8"), ("j", "u1"), ("w", "f4"), ("c", "f4"), ("i", "u4")):
                aus[f"{name}_{k}"] = m[k].astype(typ)
        np.savez(LAGER / (art + ".npz"), **aus)
        uhr("fertig")
    if not os.environ.get("ALLEIN"):
        zusammen()


if __name__ == "__main__":
    main()
