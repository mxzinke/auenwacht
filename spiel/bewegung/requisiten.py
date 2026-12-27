"""What the stories speak of, in metres. +Y up, +Z ahead, origin in the middle on the ground if not said otherwise."""

from math import cos, pi, sin, tau

import numpy as np

from werk import EISEN, HELL, HOLZ, LEINEN, MESSING, RINDE, SEIL, STAHL, Werk, X, Y, Z, eins, quer, rauschen

LEDER = (117, 71, 41)
TON = (171, 96, 58)
SCHNEE = (236, 242, 250)
DUNKEL = (22, 17, 14)
STEIN = (146, 142, 132)
ERDE = (92, 66, 44)
REQUISITEN = {
    "schnecke_gelb": "Kopf +Z",
    "schnecke_rot": "Kopf +Z",
    "rennbrett": "Start -Z, Ziel +Z, Bahnen bei X ±0,08, Oberseite Y 0,024",
    "maus": "Kopf +Z",
    "igel": "Kopf +Z",
    "igelkugel": "eingerollt",
    "frosch": "Kopf +Z",
    "biene": "Mittelpunkt, Kopf +Z",
    "ei": "liegt",
    "schuh": "Spitze +Z",
    "leiter": "Mitte am Griff, längs Z, steht hochkant",
    "zipfelmuetze": "Rand unten, Bommel nach hinten",
    "hut": "Rand unten",
    "topf": "Boden unten",
    "muenztopf": "Boden unten, Münzen darin",
    "topfhut": "Topf mit Hut",
    "federtopf": "Topf mit Hut und Feder",
    "deckel": "flach, Knauf oben",
    "riesenkohl": "Strunk im Boden, Schnecke darauf",
    "klotz": "stehend",
    "holzvogt": "Gesicht +Z",
    "holzmann": "Gesicht +Z",
    "kaese": "Viertel eines Laibs",
    "schemel5": "fünf Beine",
    "schemel4": "vier Beine",
    "brief": "Mitte, Schrift +Z",
    "buchseite": "Mitte, Schrift +Z",
    "schneemann": "ohne Kopf, Knöpfe +Z",
    "schneekopf": "Mitte unten, Nase +Z",
    "schneeball": "Mittelpunkt",
    "steinkopf": "Gesicht +Z",
    "glas": "Boden unten, Tuch über der Öffnung",
    "loeffel": "liegt längs Z",
    "riesenloeffel": "Griff in der Mitte, längs Z",
    "socke": "Bund oben am Griff",
    "band": "um den Kopf, Schleife hinten",
    "knochen": "quer X, Mittelpunkt",
    "zuber": "Waschzuber mit Wasser und Wäsche",
    "hemd": "hängt am Griff",
    "kissen": "liegt",
    "zaunstueck": "längs X, 1,3 m",
    "loch": "Rand am Boden, Aushub hinten",
    "plan": "Zeichnung im Dreck, zwei Leute",
    "planbaum": "mit Baum",
    "planfisch": "mit Fisch",
    "planhaus": "mit Haus",
    "brettchen": "längs Z, Mitte",
    "seifenblase": "Mittelpunkt",
}


def drehe(achse, w):
    c, s = cos(w), sin(w)
    x, y, z = eins(achse)
    return np.array([[c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s], [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s], [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)]])


def auge(w, p, r, richtung, weiss=(236, 232, 220), dunkel=(20, 18, 18)):
    p, d = np.asarray(p, dtype=float), eins(richtung)
    w.rund(p, r, weiss, 8, "glatt")
    w.rund(p + d * r * 0.62, r * 0.55, dunkel, 7, "glatt")


def schnecke(w, haus, mitte=(0, 0, 0), mass=1.0, dreh=None):
    """A snail of a hand's breadth: the sole, the stalks, and a shell that winds up."""
    s = Werk(None, "schnecke")
    leib = (176, 146, 104)
    stufen = [(-0.066, 0.004, 0.003), (-0.05, 0.012, 0.007), (-0.015, 0.018, 0.012), (0.025, 0.017, 0.013), (0.048, 0.014, 0.016), (0.062, 0.011, 0.022), (0.07, 0.004, 0.024)]
    ringe = []
    for z, b, h in stufen:
        ringe.append([[b * cos(t), max(0.0008, h * (0.55 + 0.75 * sin(t)) + (0.012 if z > 0.055 else 0.0)), z + 0.004 * sin(t)] for t in np.linspace(0, tau, 12, False)])
    s.haut(ringe, leib, "leder", um=2)
    for v, lang in ((-1, 1.0), (1, 1.0)):
        a, b = np.array([0.006 * v, 0.036, 0.06]), np.array([0.017 * v, 0.066, 0.076])
        s.rohr([a, (a + b) / 2 + 0.002 * Y, b], [0.0028, 0.002, 0.0017], leib, "leder", 6)
        s.rund(b, 0.0042, (32, 25, 20), 7, "glatt")
        s.rohr([[0.006 * v, 0.026, 0.066], [0.011 * v, 0.022, 0.081]], [0.002, 0.0014], leib, "leder", 5)
    # Two and a half turns, each smaller and a little further out.
    weg, dick = [], []
    for q in np.linspace(0, 1, 34):
        a = -0.9 + q * tau * 2.4
        r = 0.031 * (1 - q) ** 0.85
        weg.append([0.004 + 0.018 * q, 0.047 + r * sin(-a), -0.012 + r * cos(a)])
        dick.append(0.0235 * (1 - q) ** 0.72 + 0.0022)
    farbe = [np.array(haus) * (0.78 + 0.32 * abs(sin(i * 0.9))) for i in range(34)]
    ringe = []
    t = eins(np.gradient(np.array(weg), axis=0))
    u = quer(t[0])[0]
    for p, d, r in zip(weg, t, dick):
        u = eins(u - d * (u @ d))
        v = np.cross(d, u)
        ringe.append([np.array(p) + r * (u * cos(k) + v * sin(k)) for k in np.linspace(0, tau, 10, False)])
    s.haut(ringe, np.array(farbe), "glatt")
    w.dazu(s, np.asarray(mitte, dtype=float), mass, dreh)


def topf(w, mitte=(0, 0, 0), farbe=(74, 74, 78), stoff="eisen"):
    m = np.asarray(mitte, dtype=float)
    w.profil(farbe, (0.0, 0.075), (0.02, 0.108), (0.07, 0.134), (0.12, 0.137), (0.165, 0.122), (0.185, 0.124), n=22, stoff=stoff, mitte=m)
    innen = w.profil(tuple(0.6 * np.array(farbe)), (0.02, 0.09), (0.09, 0.126), (0.185, 0.116), n=22, stoff=stoff, mitte=m, innen=True)
    w.deckel(innen[0][::-1], tuple(0.45 * np.array(farbe)), stoff, Y, 5)
    w.reif(m + 0.186 * Y, 0.122, 0.006, farbe, stoff, n=22, m=5)
    boden = [m + 0.075 * (X * cos(a) - Z * sin(a)) for a in np.linspace(0, tau, 22, False)]
    w.deckel(boden, farbe, stoff, -Y, 5)
    for v in (-1, 1):
        w.rohr([m + v * X * r + y * Y + z * Z for r, y, z in ((0.128, 0.135, -0.03), (0.158, 0.145, -0.026), (0.166, 0.147, 0), (0.158, 0.145, 0.026), (0.128, 0.135, 0.03))], 0.0065, farbe, stoff, 7)


def hut(w, mitte=(0, 0, 0), farbe=(106, 78, 46), band=(142, 44, 34), kopf=0.112, krempe=0.21):
    """Felt, worn out of shape."""
    m = np.asarray(mitte, dtype=float)

    def form(g):
        g = np.array(g)
        r = np.hypot(g[..., 0] - m[0], g[..., 2] - m[2])
        a = np.arctan2(g[..., 0] - m[0], g[..., 2] - m[2])
        aus = np.clip((r - kopf) / (krempe - kopf), 0, 1)
        g[..., 1] += 0.028 * aus**1.4 * np.cos(2 * a + 0.4) - 0.012 * aus + 0.004 * np.sin(5 * a) * aus
        g[..., 1] -= 0.022 * np.exp(-((r / 0.05) ** 2)) * (g[..., 1] > m[1] + 0.09)
        return g

    w.profil(farbe, (0.0, kopf * 0.96), (0.004, krempe * 0.75), (0.006, krempe), (0.013, krempe), (0.013, krempe * 0.75), (0.014, kopf + 0.006), (0.05, kopf * 0.99), (0.1, kopf * 0.9), (0.128, kopf * 0.66), (0.136, kopf * 0.3), (0.13, 0.002), n=26, stoff="woll", mitte=m, form=form)
    w.band(m + 0.03 * Y, kopf + 0.004, 0.024, band, kopf + 0.001, "leinen", 22)


def feder(w, fuss, spitze, breit=0.016, farbe=(196, 206, 214)):
    a, b = np.asarray(fuss, dtype=float), np.asarray(spitze, dtype=float)
    d = b - a
    s = eins(np.cross(d, X))
    q = np.linspace(0, 1, 9)
    mitte = a + q[:, None] * d + (0.05 * np.sin(q * pi))[:, None] * s * np.linalg.norm(d) * 2
    b = breit * np.sin(np.clip(q * 1.05, 0, 1) ** 0.6 * pi) ** 0.7
    w.haut([[p - t * X + 0.002 * s, p + 0.004 * s, p + t * X + 0.002 * s] for p, t in zip(mitte, b)], farbe, "vlies", rund=False)
    w.rohr(mitte, np.linspace(0.0022, 0.0008, 9), (226, 214, 190), "glatt", 5)


def gesicht(w, mitte, r, farbe, stoff, nase=0.03, bart=False, brauen=None, mund=(60, 34, 22)):
    """Carved into a round front: brow, eyes, a nose, a mouth."""
    m = np.asarray(mitte, dtype=float)

    def auf(a, y, vor=0.0):
        return m + Y * y + (r + vor) * (sin(a) * X + cos(a) * Z)

    for v in (-1, 1):
        w.rund(auf(0.34 * v, 0.045, -0.008), [0.022, 0.016, 0.014], tuple(0.45 * np.array(farbe)), 9, stoff)
        w.rund(auf(0.34 * v, 0.043, 0.0), [0.009, 0.009, 0.007], (28, 20, 16), 7, "glatt")
        w.rohr([auf(0.14 * v, 0.068, 0.006), auf(0.34 * v, 0.078, 0.01), auf(0.56 * v, 0.066, 0.004)], [0.008, 0.0095, 0.006], brauen or farbe, stoff, 6)
    w.rund(auf(0, 0.008, nase * 0.4), [nase * 0.62, nase * 1.0, nase], farbe, 10, stoff, form=lambda g: g * (1 + 0.35 * (g[..., 1:2] < 0)))
    w.rohr([auf(-0.34, -0.052, 0.001), auf(-0.15, -0.062, 0.004), auf(0.15, -0.06, 0.004), auf(0.34, -0.046, 0.001)], [0.005, 0.0075, 0.0075, 0.005], mund, stoff, 6)
    if bart:
        for i, a in enumerate(np.linspace(-0.62, 0.62, 9)):
            w.rohr([auf(a, -0.066, 0.002), auf(a * 0.92, -0.11, 0.022), auf(a * 0.8, -0.15 - 0.03 * cos(a * 2), 0.012)], [0.014, 0.015, 0.004], tuple(np.array(farbe) * (0.8 + 0.07 * (i % 3))), stoff, 6)


def schemel(w, beine):
    los = np.random.default_rng(beine)
    w.profil(HELL, (0.285, 0.142), (0.29, 0.15), (0.318, 0.15), (0.323, 0.144), n=20, stoff="holz")
    for y, n, s in ((0.323, Y, 1), (0.285, -Y, -1)):
        w.deckel([[0.144 * cos(-s * a), y, 0.144 * sin(-s * a)] for a in np.linspace(0, tau, 20, False)], HELL, "schnitt", n)
    for i in range(beine):
        a = tau * i / beine + 0.3
        # The fifth is the spare one, and it shows.
        krumm = beine == 5 and i == 4
        u = np.array([sin(a), 0, cos(a)])
        w.rohr([u * 0.1 + 0.292 * Y, u * (0.135 + 0.02 * krumm) + 0.15 * Y, u * (0.165 + 0.012 * los.random()) + 0.0 * Y], [0.0165, 0.018, 0.0135], (120, 84, 52) if krumm else HOLZ, "rinde" if krumm else "holz", 8)


def linie(w, punkte, breit=0.02, zu=False):
    """Scratched into the ground: dark in the middle, a ridge at both sides."""
    p = [np.array([x, 0.006, z]) for x, z in punkte]
    if zu:
        p.append(p[0])
    fein = [p[0]]
    for a, b in zip(p, p[1:]):
        n = max(1, int(np.linalg.norm(b - a) / 0.05))
        fein.extend(a + (b - a) * (i + 1) / n for i in range(n))
    fein = np.array(fein)
    fein += np.stack([0.004 * rauschen(fein * 9, 1.3), 0 * fein[:, 0], 0.004 * rauschen(fein * 9, 4.1)], 1)
    d = eins(np.gradient(fein, axis=0))
    s = np.cross(d, Y)
    g = [[a + s_ * q * breit + Y * h for q, h in ((-1.3, -0.001), (-0.8, 0.007), (0, -0.0015), (0.8, 0.007), (1.3, -0.001))] for a, s_ in zip(fein, s)]
    hell, dunkel = (124, 92, 62), (46, 32, 22)
    w.haut(g, np.array([[ERDE, hell, dunkel, hell, ERDE]] * len(g)), "erde", rund=False)


def erdfleck(w, a, b, saat=3, hoch=0.0):
    """A patch swept smooth, its rim lost in the grass."""
    kreis = [(cos(t), sin(t), 1 + 0.09 * rauschen(np.array([cos(t), saat, sin(t)]) * 2.1, saat)) for t in np.linspace(0, tau, 26, False)]
    g = [[[a * q * x * r, 0.005 - 0.006 * q**6 + hoch, b * q * z * r] for x, z, r in kreis] for q in (1, 0.8, 0.5, 0.001)]
    w.haut(g, [(78, 62, 40), ERDE, (104, 76, 50), (104, 76, 50)], "erde", normale=np.tile(Y, (4, 27, 1)))


def requisit(w):
    n = w.name
    if n in ("schnecke_gelb", "schnecke_rot"):
        schnecke(w, (214, 158, 46) if n == "schnecke_gelb" else (168, 52, 36), mass=1.15)
    elif n == "rennbrett":
        w.brett([0, 0.011, 0], [0.36, 0.022, 1.0], (168, 122, 74), "holz", wackel=0.002)
        for x in (-0.176, 0, 0.176):
            w.brett([x, 0.029, 0], [0.012, 0.016, 0.98], HELL, "holz")
        for z, f in ((-0.42, (232, 226, 208)), (0.42, (168, 50, 38))):
            w.brett([0, 0.0232, z], [0.34, 0.0024, 0.018], f, "leinen")
        for v in (-1, 1):
            w.stab([0.186 * v, 0, 0.42], [0.186 * v, 0.2, 0.42], 0.005, HOLZ, 0.004, 7)
        w.haut([[[x, 0.196 - 0.012 * sin((x + 0.186) / 0.372 * pi) - q, 0.42 + 0.004 * sin(x * 40)] for x in np.linspace(-0.186, 0.186, 13)] for q in (0, 0.045)], np.array([[(232, 226, 208) if i % 2 else (168, 50, 38) for i in range(13)]] * 2), "leinen", rund=False)
    elif n == "maus":
        f = (122, 104, 90)
        w.haut([[[b * cos(t), 0.004 + h * (0.5 + 0.5 * sin(t)) * 2 * 0.5 + u, z] for t in np.linspace(0, tau, 12, False)] for z, b, h, u in ((-0.048, 0.004, 0.012, 0.006), (-0.04, 0.019, 0.036, 0), (-0.015, 0.024, 0.046, 0), (0.012, 0.019, 0.038, 0.001), (0.032, 0.0145, 0.028, 0.006), (0.048, 0.008, 0.016, 0.009), (0.057, 0.0025, 0.005, 0.013))], f, "vlies", um=2)
        w.rund([0, 0.0185, 0.058], 0.0032, (196, 120, 116), 7, "glatt")
        for v in (-1, 1):
            w.rund([0.014 * v, 0.041, 0.022], [0.0125, 0.0135, 0.0035], (188, 142, 130), 10, "leder", dreh=drehe(Y, 0.5 * v))
            w.rund([0.0095 * v, 0.0275, 0.041], 0.0031, (16, 14, 14), 7, "glatt")
            for z, l in ((0.028, 0.012), (-0.03, 0.017)):
                w.rohr([[0.012 * v, 0.008, z - 0.004], [0.0155 * v, 0.0025, z + l]], [0.0042, 0.0022], (206, 150, 138), "leder", 6)
            for j in range(3):
                w.rohr([[0.005 * v, 0.0175, 0.052], [0.026 * v, 0.021 + 0.006 * (j - 1), 0.052 + 0.003 * j]], [0.0006, 0.0003], (228, 220, 210), "glatt", 3)
        q = np.linspace(0, 1, 9)
        w.rohr(np.stack([0.02 * np.sin(q * 4), 0.01 - 0.0065 * np.sin(q * pi / 2), -0.045 - 0.085 * q], 1), 0.0032 - 0.0024 * q, (190, 138, 126), "leder", 6)
    elif n in ("igel", "igelkugel"):
        kugel = n == "igelkugel"
        los = np.random.default_rng(12)
        leib = (138, 108, 78)
        if kugel:
            w.rund([0, 0.072, 0], [0.078, 0.072, 0.08], (92, 70, 52), 14, "vlies")
        else:
            w.haut([[[b * cos(t), 0.012 + u + h * (1 + sin(t)) / 2, z] for t in np.linspace(0, tau, 14, False)] for z, b, h, u in ((-0.105, 0.012, 0.03, 0.02), (-0.09, 0.05, 0.09, 0), (-0.03, 0.066, 0.112, 0), (0.03, 0.058, 0.1, 0), (0.068, 0.04, 0.066, 0.004), (0.092, 0.022, 0.036, 0.008), (0.112, 0.009, 0.015, 0.016), (0.12, 0.003, 0.005, 0.021))], leib, "vlies", um=3)
            w.rund([0, 0.036, 0.121], 0.0075, (24, 20, 20), 8, "glatt")
            for v in (-1, 1):
                w.rund([0.021 * v, 0.049, 0.087], 0.0052, (18, 16, 16), 7, "glatt")
                w.rund([0.036 * v, 0.066, 0.066], [0.011, 0.012, 0.005], (112, 84, 62), 8, "leder")
                for z in (0.05, -0.06):
                    w.rohr([[0.036 * v, 0.026, z], [0.043 * v, 0.004, z + 0.014]], [0.011, 0.0075], (96, 74, 56), "leder", 6)
        # Spines lie back, on the ball they point everywhere.
        for i in range(250 if kugel else 210):
            y = 1 - 2 * (i + 0.5) / 250
            a = i * 2.39996
            d = np.array([np.sqrt(1 - y * y) * cos(a), y, np.sqrt(1 - y * y) * sin(a)])
            if not kugel:
                d = np.array([d[0], abs(d[1]) * 0.96 + 0.05, d[2]])
                if d[2] > 0.62:
                    continue
                p = np.array([d[0] * 0.061, 0.052 + d[1] * 0.063, -0.03 + d[2] * 0.078])
                aus = eins(d + [0, 0.15, -0.55])
            else:
                p = np.array([0, 0.072, 0]) + d * [0.075, 0.069, 0.077]
                aus = eins(d + 0.35 * los.normal(size=3))
                if p[1] < 0.02:
                    continue
            l = 0.027 + 0.009 * los.random()
            mitte = p + aus * l * 0.55
            w.rohr([p, mitte, p + aus * l], [0.0021, 0.0018, 0.0003], np.array([(66, 48, 36), (86, 62, 44), (222, 204, 172)]), "stroh", 4, enden=False)
    elif n == "frosch":
        f, bauch = (96, 134, 52), (206, 202, 146)
        g, farben = [], []
        for z, b, h, u in ((-0.052, 0.008, 0.014, 0.006), (-0.04, 0.029, 0.034, 0.002), (-0.012, 0.036, 0.056, 0.004), (0.014, 0.034, 0.058, 0.012), (0.036, 0.03, 0.044, 0.02), (0.054, 0.018, 0.022, 0.028), (0.061, 0.004, 0.006, 0.034)):
            t = np.linspace(0, tau, 16, False)
            g.append([[b * cos(a), u + h * (1 + sin(a)) / 2, z] for a in t])
            farben.append([np.array(f) * (0.75 + 0.25 * abs(sin(3 * a + z * 90))) if sin(a) > -0.25 else bauch for a in t])
        w.haut(g, np.array(farben), "glatt")
        w.rohr([[0.027 * cos(a) , 0.0375 + 0.004 * abs(cos(a)), 0.036 + 0.025 * sin(a)] for a in np.linspace(0.05, pi - 0.05, 9)], 0.0013, (58, 74, 34), "glatt", 5)
        for v in (-1, 1):
            w.rund([0.0195 * v, 0.066, 0.03], [0.0115, 0.0115, 0.0115], f, 10, "glatt")
            w.rund([0.0245 * v, 0.068, 0.034], [0.0082, 0.0088, 0.0082], (214, 164, 52), 9, "glatt")
            w.rund([0.0305 * v, 0.0685, 0.0375], [0.0032, 0.0036, 0.0045], (14, 14, 12), 7, "glatt")
            # Hind legs folded like a pocket knife, long feet.
            w.rohr([[0.024 * v, 0.02, -0.034], [0.05 * v, 0.03, 0.002], [0.054 * v, 0.02, 0.008], [0.043 * v, 0.008, -0.036], [0.05 * v, 0.004, -0.028]], [0.013, 0.0125, 0.0085, 0.006, 0.0045], f, "glatt", 8)
            w.rohr([[0.024 * v, 0.03, 0.03], [0.035 * v, 0.018, 0.026], [0.032 * v, 0.004, 0.042]], [0.008, 0.0062, 0.004], f, "glatt", 7)
            for j in range(3):
                w.rohr([[0.05 * v, 0.004, -0.026], [(0.05 + 0.012 * (j - 0.6)) * v, 0.002, 0.008 - 0.003 * j]], [0.0036, 0.0022], (110, 146, 62), "glatt", 5)
                w.rohr([[0.032 * v, 0.004, 0.042], [(0.032 + 0.009 * (j - 1)) * v, 0.002, 0.056]], [0.0028, 0.002], (110, 146, 62), "glatt", 5)
    elif n == "biene":
        gelb, braun = (222, 158, 40), (44, 30, 20)
        g = [[[b * cos(t), b * sin(t), z] for t in np.linspace(0, tau, 8, False)] for z, b in ((-0.014, 0.001), (-0.011, 0.0045), (-0.006, 0.0062), (-0.001, 0.0056), (0.002, 0.004))]
        w.haut(g, [braun, gelb, braun, gelb, braun], "vlies")
        w.rund([0, 0.001, 0.006], [0.0052, 0.0052, 0.005], (150, 104, 44), 7, "vlies")
        w.rund([0, 0, 0.0122], 0.0036, braun, 6, "glatt")
        for v in (-1, 1):
            w.flaeche([[0.002 * v, 0.005, 0.005], [0.017 * v, 0.011, 0.001], [0.019 * v, 0.011, -0.006], [0.006 * v, 0.006, -0.006]], (214, 222, 226), stoff="glatt")
    elif n == "ei":
        w.rund([0, 0.0215, 0], [0.0215, 0.0215, 0.028], (232, 212, 184), 14, "glatt", form=lambda g: g * (1 - 5.0 * g[..., 2:3]))
    elif n == "schuh":
        g = []
        for z, b, h in ((-0.115, 0.018, 0.05), (-0.105, 0.033, 0.095), (-0.06, 0.038, 0.1), (-0.02, 0.037, 0.088), (0.02, 0.041, 0.064), (0.07, 0.045, 0.05), (0.115, 0.037, 0.042), (0.142, 0.018, 0.03), (0.15, 0.004, 0.02)):
            g.append([[b * np.sign(cos(t)) * abs(cos(t)) ** 0.75, 0.012 + h * (1 + np.sign(sin(t)) * abs(sin(t)) ** (0.45 if sin(t) < 0 else 1)) / 2, z] for t in np.linspace(0, tau, 20, False)])
        w.haut(g, LEDER, "leder", um=3)
        sohle = [(0.041 * s, z) for s, z in ((0.9, -0.09), (0.92, -0.03), (1.08, 0.07), (0.78, 0.122))]
        ring = [[-0.02, 0, -0.118], *[[-x, 0, z] for x, z in sohle], [0, 0, 0.152], *[[x, 0, z] for x, z in sohle[::-1]], [0.02, 0, -0.118]]
        w.haut([ring, [np.array(p) + 0.014 * Y for p in ring]], (62, 40, 26), "leder")
        w.deckel(ring, (62, 40, 26), "leder", -Y, 5)
        # The opening, dark, with a rolled collar and a lace.
        w.rund([0, 0.108, -0.062], [0.029, 0.008, 0.043], DUNKEL, 12, "leder")
        w.reif([0, 0.111, -0.062], 0.033, 0.006, (134, 84, 50), "leder", 16, 5)
        for z in (-0.006, 0.014, 0.034):
            h = 0.105 - 0.55 * (z + 0.02)
            w.rohr([[-0.021, h - 0.008, z], [0, h, z + 0.005], [0.021, h - 0.008, z + 0.011]], 0.0026, SEIL, "seil", 5)
    elif n == "leiter":
        for v in (-1, 1):
            w.rohr([[0, 0.19 * v - 0.012 * v * q, z] for z, q in ((-1.25, 0), (-0.4, 0.6), (0.4, 1.2), (1.25, 2))], [0.026, 0.024, 0.023, 0.02], (150, 104, 62), "rinde", 9)
        for i in range(8):
            z = -1.05 + 0.3 * i
            w.rohr([[0, -0.215, z], [0, 0, z + 0.004], [0, 0.215, z]], [0.0125, 0.0145, 0.0125], HELL, "holz", 8)
    elif n == "zipfelmuetze":
        # Striped like a mattress: one sleeps in it.
        blau, hell = (62, 88, 132), (222, 214, 192)
        weg = np.array([(0, 0, 0, 0.108), (0, 0.035, 0, 0.106), (0, 0.085, -0.012, 0.086), (0, 0.135, -0.04, 0.056), (0, 0.155, -0.085, 0.036), (0, 0.135, -0.13, 0.024), (0, 0.085, -0.155, 0.014)])
        fein = np.stack([np.interp(np.linspace(0, 6, 40), np.arange(7), weg[:, i]) for i in range(4)], 1)
        w.rohr(fein[:, :3], fein[:, 3], np.array([blau if i // 3 % 2 else hell for i in range(40)]), "leinen", 16, enden=False)
        w.reif([0, 0.012, 0], 0.107, 0.008, blau, "leinen", 20, 6, hoch=0.018)
        w.rund([0, 0.066, -0.16], 0.022, blau, 10, "woll", 0.15)
    elif n == "hut":
        hut(w)
    elif n == "topf":
        topf(w)
    elif n in ("topfhut", "federtopf"):
        topf(w, farbe=TON, stoff="glatt")
        hut(w, [0.004, 0.182, -0.004], farbe=(72, 84, 58), kopf=0.126, krempe=0.178)
        if n == "federtopf":
            feder(w, [0.124, 0.21, 0.0], [0.155, 0.44, -0.12], 0.026)
    elif n == "muenztopf":
        topf(w, farbe=TON, stoff="glatt")
        w.rund([0, 0.142, 0], [0.108, 0.034, 0.108], (186, 134, 44), 14, "stahl")
        los = np.random.default_rng(4)
        for i in range(34):
            r, a = 0.1 * np.sqrt((i + 0.5) / 34), i * 2.4
            d = eins([0.35 * los.normal(), 1, 0.35 * los.normal()])
            p = np.array([r * cos(a), 0.178 - 2.4 * r * r + 0.004 * (i % 3), r * sin(a)])
            w.stab(p, p + d * 0.0032, 0.0165, (222, 168, 58), n=9, stoff="stahl")
    elif n == "deckel":
        w.profil((74, 74, 78), (0, 0.128), (0.006, 0.13), (0.016, 0.11), (0.03, 0.05), (0.034, 0.012), (0.036, 0.001), n=22, stoff="eisen")
        w.deckel([[0.128 * cos(-a), 0, 0.128 * sin(-a)] for a in np.linspace(0, tau, 22, False)][::-1], (60, 60, 64), "eisen", -Y, 5)
        w.rohr([[-0.026, 0.028, 0], [-0.02, 0.058, 0], [0.02, 0.058, 0], [0.026, 0.028, 0]], 0.0062, (74, 74, 78), "eisen", 7)
    elif n == "riesenkohl":
        from geraete import kohlkopf

        kohlkopf(w, 0.34 * Y, 0.37, 21, blaetter=11, reihen=6, spalten=6, n=14)
        for i in range(8):
            a = tau * i / 8 + 0.2
            u, s = np.array([sin(a), 0, cos(a)]), np.array([cos(a), 0, -sin(a)])
            w.haut([[u * q * 0.62 + s * b * t + Y * (0.02 + 0.2 * sin(q * 2.6) + 0.05 * abs(t) + 0.02 * sin(7 * t + i)) for t in np.linspace(-1, 1, 6)] for q, b in ((0.2, 0.08), (0.5, 0.2), (0.8, 0.24), (1, 0.17), (1.1, 0.05))], (74 + 4 * (i % 3), 124 + 6 * (i % 2), 58), "kohl", rund=False)
        schnecke(w, (190, 128, 62), [0.1, 0.655, 0.12], 0.75, drehe(Y, 0.8))
    elif n in ("klotz", "holzvogt", "holzmann"):
        eiche = (162, 116, 70)
        if n == "klotz":
            w.rohr([[0, 0, 0], [0, 0.2, 0], [0, 0.44, 0]], [0.125, 0.118, 0.116], RINDE, "rinde", 16)
        else:
            # The trunk below keeps its bark; above it a chest, a neck, a head.
            w.rohr([[0, 0, 0], [0, 0.075, 0]], [0.125, 0.12], RINDE, "rinde", 16)
            w.profil(eiche, (0.075, 0.118), (0.1, 0.106), (0.17, 0.11), (0.2, 0.085), (0.215, 0.056), (0.235, 0.05), (0.25, 0.066), (0.29, 0.084), (0.34, 0.088), (0.385, 0.078), (0.42, 0.05), (0.435, 0.004), n=18, stoff="holz")
            gesicht(w, [0, 0.318, -0.004], 0.084, eiche, "holz", 0.05 if n == "holzvogt" else 0.026, bart=n == "holzvogt", brauen=(118, 78, 44))
            if n == "holzvogt":
                # The nose stayed a branch, the hat came out well.
                w.rohr([[0, 0.325, 0.09], [0.006, 0.33, 0.135], [0.0, 0.348, 0.17]], [0.017, 0.014, 0.011], RINDE, "rinde", 8)
                hut(w, [0, 0.386, 0], farbe=(140, 96, 56), band=(118, 78, 44), kopf=0.082, krempe=0.145)
                for i in range(4):
                    w.rund([0, 0.115 + 0.024 * i, 0.109], 0.007, (118, 78, 44), 7, "holz")
            else:
                for v in (-1, 1):
                    w.rund([0.09 * v, 0.322, 0], [0.012, 0.024, 0.018], eiche, 8, "holz")
                for a in np.linspace(-2.2, 2.2, 13):
                    w.rohr([[0.05 * sin(a), 0.43, -0.05 * cos(a) + 0.02], [0.088 * sin(a), 0.4, -0.088 * cos(a)], [0.093 * sin(a), 0.355, -0.093 * cos(a)]], [0.012, 0.015, 0.006], (128, 86, 50), "holz", 6)
        for i in range(0 if n == "klotz" else 14):
            a = i * 2.4
            w.flaeche([[(0.16 + 0.012 * i) * cos(a) + 0.018 * cos(a + b), 0.004, (0.16 + 0.012 * i) * sin(a) + 0.018 * sin(a + b)] for b in (0, 1.6, 3.3)], HELL, stoff="holz")
    elif n == "kaese":
        f, rinde = (236, 188, 84), (206, 142, 54)
        bogen = [np.array([0.15 * cos(a), 0, 0.15 * sin(a)]) for a in np.linspace(0.15, 1.42, 10)]
        m = np.array([0.008, 0, 0.008])
        w.haut([[p + y * Y for p in bogen] for y in (0, 0.075)], rinde, "leder", rund=False)
        for y, d in ((0.075, Y), (0, -Y)):
            w.deckel([m + y * Y, *[p + y * Y for p in bogen]], rinde, "leder", d, 5)
        for p in (bogen[0], bogen[-1]):
            w.flaeche([m, p, p + 0.075 * Y, m + 0.075 * Y], f, stoff="glatt")
            seite = eins(np.cross(p - m, Y))
            for i, (q, y, r) in enumerate(((0.25, 0.05, 0.007), (0.48, 0.026, 0.011), (0.7, 0.052, 0.008), (0.86, 0.02, 0.006))):
                w.rund(m + q * (p - m) + y * Y, [r, r, 0.0035], (170, 112, 38), 9, "glatt", dreh=np.stack([eins(p - m), Y, seite], 1))
    elif n in ("schemel5", "schemel4"):
        schemel(w, int(n[-1]))
    elif n in ("brief", "buchseite"):
        gross = (0.085, 0.115) if n == "brief" else (0.115, 0.15)
        papier = (232, 218, 182)
        x = np.linspace(-1, 1, 7)
        g = [[[gross[0] * a * (1 + 0.012 * sin(9 * b)), gross[1] * b, 0.012 * a * a + 0.004 * sin(3 * b)] for a in x] for b in np.linspace(-1, 1, 7)]
        w.haut(g, papier, "leinen", rund=False)
        tinte = (52, 40, 34)

        def z(a, b):
            return [gross[0] * a, gross[1] * b, 0.012 * a * a + 0.004 * sin(3 * b) + 0.0014]

        if n == "brief":
            # A hen with a look on her face.
            huhn = [(-0.62, 0.28), (-0.3, 0.02), (0.0, 0.05), (0.2, 0.32), (0.3, 0.6), (0.5, 0.62), (0.56, 0.42), (0.74, 0.34), (0.52, 0.26), (0.5, 0.0), (0.25, -0.34), (-0.2, -0.36), (-0.48, -0.1), (-0.62, 0.28)]
            w.rohr([z(a, b) for a, b in huhn], 0.0021, tinte, "glatt", 5)
            w.rund(z(0.42, 0.46), 0.0042, tinte, 7, "glatt")
            w.rohr([z(0.28, 0.6), z(0.32, 0.78), z(0.4, 0.62), z(0.46, 0.76), z(0.52, 0.6)], 0.0021, (168, 44, 34), "glatt", 5)
            for a in (-0.06, 0.16):
                w.rohr([z(a, -0.35), z(a, -0.62), z(a + 0.12, -0.66)], 0.0019, tinte, "glatt", 5)
            w.rohr([z(-0.7, -0.82), z(-0.4, -0.8), z(0, -0.84), z(0.6, -0.8)], 0.0014, tinte, "glatt", 4)
        else:
            for i in range(9):
                b = 0.8 - 0.19 * i
                ab = 0.0 if i < 3 else -0.82
                w.rohr([z(a, b + 0.008 * sin(a * 31 + i * 5)) for a in np.linspace(ab, 0.82 - 0.3 * (i == 8), 9)], 0.0017, tinte, "glatt", 4)
            w.rund(z(-0.48, 0.62), [0.032, 0.036, 0.0014], (168, 60, 40), 10, "glatt")
            w.flaeche([z(0.72, 1.0), z(1.0, 1.0), [gross[0] * 0.95, gross[1] * 0.74, 0.03]], (206, 188, 146), stoff="leinen")
    elif n == "schneemann":
        w.rund([0, 0.33, 0], [0.4, 0.37, 0.4], SCHNEE, 20, "vlies", 0.05)
        w.rund([0, 0.87, 0], [0.285, 0.28, 0.28], SCHNEE, 18, "vlies", 0.05)
        for y, z in ((0.99, 0.262), (0.88, 0.283), (0.77, 0.268)):
            w.rund([0, y, z], 0.019, (38, 34, 34), 8, "kohle", 0.2)
        for v in (-1, 1):
            a = np.array([0.24 * v, 0.93, 0.02])
            b = np.array([0.58 * v, 1.12 + 0.06 * v, 0.1])
            w.rohr([a, (a + b) / 2 - 0.02 * Y, b], [0.014, 0.012, 0.007], RINDE, "rinde", 7)
            for r in ((0.1, 0.09), (0.12, -0.02), (0.05, 0.13)):
                w.rohr([b - 0.03 * v * X, b + [r[0] * v, r[1], 0.02]], [0.007, 0.003], RINDE, "rinde", 5)
        # The steward's own belly rope.
        rot = (142, 44, 34)
        for y, r in ((0.652, 0.212), (0.682, 0.206)):
            w.reif([0, y, 0], r, 0.026, rot, "woll", 24, 6, hoch=0.022)
        w.rund([0.08, 0.662, 0.222], [0.036, 0.034, 0.028], rot, 9, "woll", beule=0.1)
        for q in (0.0, 0.06):
            w.rohr([[0.085, 0.65, 0.225], [0.1 + q, 0.6, 0.285], [0.105 + 1.3 * q, 0.52, 0.352], [0.105 + 1.4 * q, 0.43, 0.385]], [0.02, 0.026, 0.028, 0.03], rot, "woll", 8, flach=0.5)
    elif n == "schneekopf":
        w.rund([0, 0.19, 0], [0.205, 0.2, 0.2], SCHNEE, 18, "vlies", 0.04)
        for v in (-1, 1):
            w.rund([0.07 * v, 0.245, 0.176], 0.021, (34, 30, 30), 8, "kohle", 0.2)
            w.rohr([[0.03 * v, 0.29, 0.176], [0.075 * v, 0.305, 0.165], [0.12 * v, 0.283, 0.148]], [0.008, 0.009, 0.006], RINDE, "rinde", 5)
        w.rohr([[0, 0.2, 0.185], [0.004, 0.2, 0.26], [0.01, 0.19, 0.345]], [0.025, 0.018, 0.003], (222, 116, 42), "glatt", 9)
        for i in range(5):
            a = (i - 2) * 0.24
            w.rund([0.2 * sin(a), 0.115 + 0.018 * a * a * 6, 0.193 * cos(a) - 0.012], 0.0125, (34, 30, 30), 7, "kohle", 0.2)
        hut(w, [0, 0.335, -0.01], farbe=(60, 52, 46), kopf=0.15, krempe=0.25)
    elif n == "schneeball":
        w.rund([0, 0, 0], 0.048, SCHNEE, 12, "vlies", 0.08)
    elif n == "steinkopf":
        def kantig(g):
            return np.sign(g) * abs(g / 0.2) ** 0.9 * 0.2

        w.rund([0, 0.19, 0], [0.2, 0.2, 0.18], STEIN, 18, "stein", 0.09, form=kantig)
        fein = tuple(0.74 * np.array(STEIN))
        gesicht(w, [0, 0.215, 0.0], 0.187, fein, "stein", 0.052, brauen=fein, mund=(66, 62, 58))
        w.rund([0, 0.085, 0.155], [0.055, 0.036, 0.04], fein, 10, "stein")
        # A bun, she wears it tight.
        w.rund([0, 0.392, -0.035], [0.062, 0.05, 0.06], fein, 10, "stein", 0.12)
        for v in (-1, 1):
            w.rund([0.1 * v, 0.15, 0.148], [0.04, 0.032, 0.03], fein, 9, "stein")
        w.rund([0.055, 0.078, 0.188], 0.009, (96, 92, 84), 7, "stein")
    elif n == "glas":
        gruen = (176, 206, 188)
        w.profil(gruen, (0.0, 0.034), (0.004, 0.041), (0.07, 0.042), (0.09, 0.034), (0.108, 0.034), n=18, stoff="glatt")
        w.reif([0, 0.001, 0], 0.036, 0.004, gruen, "glatt", 18, 4)
        w.haut([[[(r + 0.002 * (i % 2)) * cos(-a), y - 0.004 * (i % 2) * (r > 0.036), (r + 0.002 * (i % 2)) * sin(-a)] for i, a in enumerate(np.linspace(0, tau, 18, False))] for y, r in ((0.09, 0.05), (0.102, 0.038), (0.113, 0.034), (0.115, 0.002))], LEINEN, "leinen")
        w.reif([0, 0.1, 0], 0.0365, 0.003, (142, 44, 34), "seil", 14, 4)
    elif n in ("loeffel", "riesenloeffel"):
        g = Werk(None, "l")
        stiel = [[0, 0.012, -0.12], [0, 0.009, -0.04], [0, 0.0085, 0.03], [0, 0.011, 0.06]]
        g.rohr(stiel, [0.0078, 0.006, 0.006, 0.0075], HELL, "holz", 8)
        def schale(r, y, k):
            return [[r * 0.026 * cos(-a), 0.012 + y, 0.088 + r * 0.036 * sin(-a) * k] for a in np.linspace(0, tau, 14, False)]
        g.haut([schale(1, 0.004, 1), schale(0.82, -0.004, 1), schale(0.5, -0.0095, 1), schale(0.03, -0.0112, 1)], HELL, "holz")
        g.haut([schale(0.92, 0.0045, 1), schale(0.72, -0.0015, 1), schale(0.4, -0.006, 1), schale(0.03, -0.0074, 1)], tuple(0.82 * np.array(HELL)), "holz", innen=True)
        g.haut([schale(1, 0.004, 1), schale(0.92, 0.0045, 1)], HELL, "holz", normale=np.tile(Y, (2, 15, 1)))
        mass = 1.0 if n == "loeffel" else 6.2
        w.dazu(g, [0, 0 if mass == 1 else -0.05, 0], mass)
    elif n == "socke":
        f, ringel = (96, 112, 140), (206, 196, 176)
        weg = [(0, 0, 0, 0.041), (0, -0.05, 0.002, 0.039), (0, -0.11, 0.004, 0.035), (0, -0.165, 0.008, 0.035), (0, -0.198, 0.03, 0.036), (0, -0.212, 0.07, 0.033), (0, -0.224, 0.108, 0.029), (0, -0.232, 0.13, 0.014)]
        ringe, farben = [], []
        weg = np.stack([np.interp(np.linspace(0, 7, 29), np.arange(8), np.array(weg)[:, i]) for i in range(4)], 1)
        for i, (x, y, z, r) in enumerate(weg):
            k = min(1, max(0, (i / 4 - 2) / 3))
            d = eins([0, -1 + k, k + 0.0001])
            u = np.cross(d, X)
            ringe.append([np.array([x, y, z]) + r * (0.62 * cos(a) * X + sin(a) * u) for a in np.linspace(0, tau, 12, False)])
            farben.append(ringel if i in (3, 4, 9, 10, 23, 24) else f)
        w.haut(ringe, farben, "woll", um=3)
        w.rund([0.02, -0.21, 0.075], [0.006, 0.013, 0.013], DUNKEL, 8, "woll")
    elif n == "band":
        f = (186, 40, 34)
        w.reif([0, 0, 0], 0.107, 0.0045, f, "leinen", 26, 5, hoch=0.017)
        for v in (-1, 1):
            w.haut([[[v * (0.012 + 0.052 * sin(q * pi)) * 1.0, t * 0.02 * (0.5 + sin(q * pi)) + 0.026 * sin(q * pi), -0.113 - 0.014 * sin(q * tau)] for t in (-1, 0, 1)] for q in np.linspace(0, 1, 9)], f, "leinen", rund=False)
            w.haut([[[v * (0.008 + 0.05 * q) + t * 0.017, -0.005 - 0.17 * q, -0.115 - 0.018 * sin(q * 5)] for t in (-1, 0, 1)] for q in np.linspace(0, 1, 7)], f, "leinen", rund=False)
        w.rund([0, 0, -0.116], [0.013, 0.015, 0.01], f, 8, "leinen")
    elif n == "knochen":
        f = (232, 222, 196)
        w.rohr([[x, 0.002 * sin(x * 30), 0] for x in np.linspace(-0.075, 0.075, 7)], [0.013, 0.0105, 0.009, 0.0085, 0.009, 0.0105, 0.013], f, "glatt", 9)
        for v in (-1, 1):
            for s in (-1, 1):
                w.rund([0.083 * v, 0.011 * s, 0.002], [0.0145, 0.0145, 0.0125], f, 9, "glatt")
    elif n == "zuber":
        w.profil(HOLZ, (0, 0.27), (0.3, 0.32), n=26, stoff="dauben", um=8)
        innen = w.profil(tuple(0.7 * np.array(HOLZ)), (0.2, 0.285), (0.3, 0.302), n=26, stoff="dauben", um=8, innen=True)
        w.deckel(innen[0][::-1], (112, 138, 146), "glatt", Y, 2)
        w.haut([[[q * cos(-a), 0.3, q * sin(-a)] for a in np.linspace(0, tau, 26, False)] for q in (0.32, 0.302)], HELL, "holz", normale=np.tile(Y, (2, 27, 1)))
        for y, r in ((0.06, 0.281), (0.225, 0.309)):
            w.band([0, y, 0], r, 0.03, EISEN, r + 0.005, n=26)
        for v in (-1, 1):
            w.brett([0.315 * v, 0.33, 0], [0.024, 0.11, 0.12], HOLZ, "holz")
        los = np.random.default_rng(3)
        for i in range(26):
            r, a = 0.25 * np.sqrt(los.random()), los.random() * tau
            w.rund([r * cos(a), 0.203, r * sin(a)], 0.012 + 0.022 * los.random(), (238, 244, 246), 7, "glatt")
        w.haut([[[x, 0.2 + 0.05 * sin(q * pi) * (1 + 0.5 * sin(x * 40)) + (0.108 if q > 0.8 else 0) - (0.14 if q > 0.95 else 0), 0.03 + 0.31 * q + (0.015 if q > 0.9 else 0)] for x in np.linspace(-0.12, 0.08, 9)] for q in np.linspace(0, 1, 9)], LEINEN, "leinen", rund=False)
    elif n == "hemd":
        f = (222, 214, 196)

        def tuch(a, b, ab):
            q = np.linspace(-1, 1, 9)
            return [[[b(t) * x, ab - t, 0.016 * sin(x * 7 + t * 9) * (0.3 + t)] for x in q] for t in a]

        w.haut(tuch(np.linspace(0, 0.62, 9), lambda t: 0.19 + 0.05 * t, 0.0), f, "leinen", rund=False)
        w.haut(np.array(tuch(np.linspace(0, 0.62, 9), lambda t: 0.19 + 0.05 * t, 0.0)) - 0.03 * Z, f, "leinen", rund=False)
        for v in (-1, 1):
            w.rohr([[0.12 * v, -0.052, -0.013], [0.2 * v, -0.082, -0.013], [0.268 * v, -0.19, -0.01], [0.29 * v, -0.4, 0.0]], [0.048, 0.057, 0.055, 0.05], f, "leinen", 9, enden=False, flach=0.55)
        w.reif([0, -0.008, -0.013], 0.062, 0.007, (200, 190, 168), "leinen", 14, 4)
        for x, y, r in ((0.06, -0.3, 0.035), (-0.09, -0.42, 0.024)):
            w.rund([x, y, 0.02], [r, r * 0.8, 0.012], (168, 146, 112), 9, "leinen")
    elif n == "kissen":
        w.kissen([0, 0.055, 0], [0.42, 0.13, 0.3], (206, 200, 184), "leinen", 6, 2.6, beule=0.05)
        for v in (-1, 1):
            # A woven stripe that follows the pillow all around.
            def rand(x, a):
                k = 1.05 * ((1 - (x / 0.21) ** 2.6) / (abs(cos(a)) ** 2.6 + abs(sin(a)) ** 2.6)) ** (1 / 2.6)
                return [x * v, 0.055 + 0.065 * k * cos(a), 0.15 * k * sin(a)]

            w.haut([[rand(x, tau * i / 18) for i in range(18)] for x in (0.135, 0.15, 0.165)], (150, 60, 48), "leinen")
    elif n == "zaunstueck":
        los = np.random.default_rng(8)
        for i, x in enumerate(np.linspace(-0.62, 0.62, 6)):
            h = 0.86 + 0.1 * los.random()
            w.rohr([[x, -0.05, 0], [x + 0.012 * los.normal(), h * 0.5, 0.006], [x + 0.018 * los.normal(), h, 0]], [0.024, 0.022, 0.017], (134, 100, 66), "rinde", 8)
        for r in range(11):
            y = 0.09 + 0.062 * r
            q = np.linspace(-0.68, 0.68, 23)
            w.rohr(np.stack([q, y + 0.006 * np.sin(q * 9 + r), 0.03 * np.sin((q + 0.62) / 0.248 * pi + pi * (r % 2) + pi / 2)], 1), 0.0125 - 0.003 * (r % 3) / 2, [(150, 108, 66), (166, 122, 76), (128, 92, 58)][r % 3], "rinde", 6)
    elif n == "loch":
        kreis = [(cos(t), sin(t), 1 + 0.12 * rauschen(np.array([cos(t), 2.0, sin(t)]) * 2.3, 2.0)) for t in np.linspace(0, tau, 24, False)]
        g = [[[a * x * r, y, a * z * r] for x, z, r in kreis] for a, y in ((0.5, -0.004), (0.42, 0.032), (0.33, 0.056), (0.27, 0.038), (0.235, 0.012), (0.001, 0.01))]
        w.haut(g, [(94, 74, 48), (112, 80, 52), (120, 86, 56), (70, 48, 33), (24, 16, 12), (15, 10, 8)], "erde")
        los = np.random.default_rng(6)
        for i in range(34):
            a, r = pi + 1.5 * los.normal() * 0.5, 0.5 + 0.09 * los.normal()
            h = max(0, 0.16 - 0.35 * abs(r - 0.5) - 0.05 * abs(a - pi)) * los.random()
            w.brocken([r * sin(a), h, r * cos(a)], np.array([0.09, 0.065, 0.085]) * (0.5 + 0.8 * los.random()), (108 + 14 * (i % 2), 78 + 9 * (i % 2), 50), "erde", i + 5)
    elif n.startswith("plan"):
        erdfleck(w, 0.66, 0.52)
        # Seen from the one who draws, his feet are at -Z. Somebody with a stick and a hat, and tomorrow.
        def male(p, x, z, s=1.0, zu=False):
            linie(w, [(x + a * s, z + b * s) for a, b in p], 0.011, zu)

        kreis = [(cos(a), sin(a)) for a in np.linspace(0, tau, 13, False)]
        male([(a * 0.052, b * 0.052 + 0.2) for a, b in kreis], 0.36, -0.02, zu=True)
        male([(0, 0.148), (0, -0.05)], 0.36, -0.02)
        male([(-0.1, 0.03), (0, 0.1), (0.1, 0.05)], 0.36, -0.02)
        male([(-0.07, -0.19), (0, -0.05), (0.07, -0.19)], 0.36, -0.02)
        male([(0.12, 0.17), (0.11, -0.19)], 0.36, -0.02)
        linie(w, [(0.14, 0.3), (0.13, -0.3)], 0.009)
        x = -0.2
        if n == "planbaum":
            male([(a * 0.13 * (1 + 0.16 * (i % 2)), b * 0.11 * (1 + 0.16 * (i % 2)) + 0.1) for i, (a, b) in enumerate(kreis)], x, 0.02, zu=True)
            male([(-0.03, -0.02), (-0.035, -0.24)], x, 0.02)
            male([(0.03, -0.02), (0.035, -0.24)], x, 0.02)
        elif n == "planfisch":
            male([(0.2, 0.0), (0.1, 0.085), (-0.04, 0.085), (-0.14, 0.0), (-0.23, 0.09), (-0.22, -0.09), (-0.14, 0.0), (-0.04, -0.085), (0.1, -0.085)], x, 0.02, zu=True)
            male([(a * 0.014, b * 0.014) for a, b in kreis[::3]], x + 0.12, 0.04, zu=True)
        elif n == "planhaus":
            male([(-0.15, -0.19), (0.15, -0.17), (0.17, 0.05), (0.03, 0.22), (-0.19, 0.03)], x, 0.02, zu=True)
            male([(-0.19, 0.03), (0.17, 0.05)], x, 0.02)
            male([(-0.03, -0.18), (-0.03, -0.05), (0.05, -0.05), (0.05, -0.18)], x, 0.02)
    elif n == "brettchen":
        w.brett([0, 0, 0], [0.16, 0.022, 0.3], HELL, "holz", wackel=0.004)
    elif n == "seifenblase":
        w.rund([0, 0, 0], 0.05, (214, 232, 238), 12, "glatt")
