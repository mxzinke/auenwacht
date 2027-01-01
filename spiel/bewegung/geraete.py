"""Equipment in metres, origin at the grip."""

from math import cos, pi, sin, tau

import numpy as np

from glb import Datei
from requisiten import REQUISITEN, requisit
from werk import EISEN, HELL, HOLZ, LEINEN, MESSING, RINDE, SEIL, STAHL, Werk, X, Y, Z, eins, quer, rauschen

LOECHER = (-0.038, -0.019, 0, 0.019, 0.123, 0.143, 0.167)
LEDER = (117, 71, 41)
DUNKEL = (48, 31, 22)
GOLD = (214, 160, 62)
BLAU = (49, 95, 124)
ROT = (153, 53, 40)


def viereck(mitte, a, b):
    return [mitte + x * np.asarray(a) + y * np.asarray(b) for x, y in ((1, 1), (-1, 1), (-1, -1), (1, -1))]


def stiel(w, a, b, r, s=None, farbe=HOLZ, n=10, bauch=0.09, stoff=None):
    """A shaved handle, a little fuller in the middle, with worn ends."""
    a, b = np.array(a, dtype=float), np.array(b, dtype=float)
    s = s or r
    q = np.array([0, 0.012, 0.3, 0.62, 0.988, 1])
    k = np.array([0.72, 1, 1 + bauch, 1 - bauch * 0.6, 1, 0.72])
    w.rohr(a + q[:, None] * (b - a), (r + (s - r) * q) * k, farbe, stoff, n)


def schnur(w, mitte, a, b, r=0.006, farbe=SEIL, n=16, m=5, eckig=5.0, knoten=None):
    """A rope pulled tight around a bundle. a and b reach from the middle to its sides."""
    weg = []
    for i in range(n):
        t = tau * (i + 0.5) / n
        c, s = cos(t), sin(t)
        q = (abs(c) ** eckig + abs(s) ** eckig) ** (-1 / eckig)
        weg.append(np.asarray(mitte) + q * c * np.asarray(a) + q * s * np.asarray(b))
    w.rohr(weg, r, farbe, "seil", m, zu=True)
    if knoten is not None:
        p = np.asarray(mitte) + np.asarray(knoten)
        w.rund(p, [r * 2.1, r * 1.6, r * 2.1], farbe, 6, "seil", m=4)
        u = quer(eins(knoten))[0]
        for v in (-1, 1):
            w.rohr([p, p + u * v * r * 4 + eins(knoten) * r, p + u * v * r * 8 - Y * r * 3], [r * 0.8, r * 0.7, r * 0.5], farbe, "seil", 4)


def gurt(w, x, r=0.006, farbe=SEIL, n=16, m=4, knoten=True, achse=X, weit=9.0):
    """A rope drawn taut across the axis around all that is there already: straight from edge to edge, sunk half into what is soft.

    weit: how far beside the rope something still holds it."""
    from scipy.spatial import ConvexHull

    u, v = (Y, Z) if achse is X else (X, Y)
    p = np.array(w.p, dtype=float)
    p = p[abs(p @ achse - x) < weit]
    q = np.stack([p @ u, p @ v], 1)
    q = q[ConvexHull(q).vertices]
    # Even steps along the way, so that the rope bends softly at the corners.
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q[[*range(len(q)), 0]], axis=0), axis=1))]
    q = np.stack([np.interp((np.arange(n) + 0.5) / n * s[-1], s, np.r_[q[:, i], q[0, i]]) for i in (0, 1)], 1)
    mitte = q.mean(0)
    q = mitte + (q - mitte) * (1 + 0.6 * r / np.linalg.norm(q - mitte, axis=1, keepdims=True))
    weg = x * achse + q[:, :1] * u + q[:, 1:] * v
    w.rohr(weg, r, farbe, "seil", m, zu=True)
    if knoten:
        oben = weg[np.argmax(weg[:, 1])]
        w.rund(oben, [r * 2.1, r * 1.6, r * 2.1], farbe, 6, "seil", m=4)
        for s in (-1, 1):
            w.rohr([oben, oben + s * r * 4 * achse + r * Y, oben + s * r * 8 * achse + r * 0.4 * Y], [r * 0.8, r * 0.7, r * 0.5], farbe, "seil", 4)


def fisch(w, p, richtung=None, mass=1.0, farbe=(98, 122, 122), n=8):
    """A plump trout, head at +X, with a dark back and a silver belly. Below n=8 the eyes are flat."""
    dreh = np.eye(3) if richtung is None else np.asarray(richtung)

    def welt(q):
        return np.asarray(p) + (np.asarray(q) * mass) @ dreh.T

    form = [(0.157, 0.007, 0.006), (0.146, 0.025, 0.02), (0.108, 0.046, 0.035), (0.045, 0.057, 0.042), (-0.045, 0.045, 0.032), (-0.115, 0.02, 0.014), (-0.146, 0.015, 0.006)]
    if n < 8:
        form = [form[i] for i in (0, 1, 2, 4, 6)]
    ringe, farben, licht = [], [], []
    for x, h, b in form:
        a = [tau * i / n for i in range(n)]
        ringe.append([welt([x, h * sin(t) - 0.004, b * cos(t)]) for t in a])
        q = [np.clip(0.5 + 0.9 * sin(t), 0, 1) for t in a]
        farben.append([(1 - k) * np.array([222, 217, 193]) + k * np.array(farbe) for k in q])
        licht.append(0.9 if x > 0.1 else 1.0)
    w.haut(ringe, farben, "schuppen", um=2, licht=np.array(licht)[:, None])
    flosse = (186, 132, 92)
    # Forked tail, back fin and belly fins.
    for s in (-1, 1):
        w.haut([[welt([-0.138, -0.004 + 0.012 * s, 0]), welt([-0.144, -0.004, 0])], [welt([-0.206, 0.06 * s, 0.006]), welt([-0.177, 0.006 * s, 0])]], flosse, "stroh", rund=False)
        w.flaeche([welt([0.05, -0.05, 0.016 * s]), welt([-0.002, -0.078, 0.036 * s]), welt([0.004, -0.048, 0.014 * s])], flosse, stoff="stroh")
        for r, f, y in ((0.0125, (222, 199, 122), 0.0), (0.007, (24, 26, 25), 0.005)):
            if n < 8:
                ring = [welt([0.112 + r * cos(a), 0.012 + r * sin(a), s * (0.0325 + y * 0.3)]) for a in np.linspace(0, tau, 6, False)]
                w.deckel(ring, f, "glatt", dreh @ (s * Z), 4)
                continue
            w.rund(welt([0.118 + y * 0.3, 0.011, s * (0.0265 + y)]), [r * mass, r * mass, r * mass * 0.7], f, 6, "glatt", dreh=dreh, m=4)
    w.flaeche([welt([0.04, 0.048, 0]), welt([0.0, 0.079, 0]), welt([-0.05, 0.04, 0])], flosse, stoff="stroh")


def flechtkorb(w, mitte, unten, oben, hoch, farbe=(196, 142, 80), n=18, griffe=True, um=None, boden=None):
    """Willow basket: woven wall, plaited rim, dark inside."""
    mitte = np.asarray(mitte, dtype=float)
    bauch = [(0, unten), (0.33 * hoch, unten + 0.45 * (oben - unten) + 0.007), (0.7 * hoch, unten + 0.82 * (oben - unten) + 0.006), (hoch, oben)]
    um = um or max(2, round(oben * tau * 2.6))
    w.profil(farbe, *bauch, n=n, stoff="geflecht", um=um, laengs=False, mitte=mitte)
    tief = 0.45 if boden is None else boden
    r = unten + tief * (oben - unten) - 0.008
    innen = w.profil(
        tuple(0.62 * np.array(farbe)), (tief * hoch, r), (hoch, oben - 0.012), n=n, stoff="geflecht", um=um, laengs=False, mitte=mitte, innen=True
    )
    w.deckel(innen[0][::-1], tuple(0.5 * np.array(farbe)), "geflecht", Y, 3)
    w.reif(mitte + hoch * Y, oben - 0.004, 0.0135, (214, 163, 98), "seil", n=n, m=4)
    if griffe:
        for s in (-1, 1):
            bogen = [mitte + (hoch - 0.012) * Y + s * X * (oben + 0.004 + 0.016 * sin(t)) + 0.052 * cos(t) * Z + 0.05 * sin(t) * Y for t in np.linspace(0, pi, 6)]
            w.rohr(bogen, 0.0085, (178, 122, 66), "seil", 5, enden=False)


def laib(w, mitte, mass, dreh=0.0, schnitte=1, farbe=(203, 128, 53), n=5):
    """A loaf with a flat base and a crust that burst along the cut."""
    c, s = cos(dreh), sin(dreh)
    r = np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
    h = np.array(mass, dtype=float) / 2

    def form(p):
        p = np.array(p)
        y = p[..., 1]
        p[..., 1] = np.where(y < 0, 0.45 * y, y)
        return p

    w.kissen(mitte, mass, farbe, "kruste", n, 2.3, form, r, 0.05)
    for i in range(schnitte):
        kreuz = schnitte == 0 or mass[0] < 1.2 * mass[2]
        a = i * pi / 2 + 0.4 if kreuz else 0.5
        ort = 0.0 if kreuz else (i - (schnitte - 1) / 2) * mass[0] * 0.62 / schnitte
        u = np.array([cos(a), sin(a)]) if kreuz else np.array([0.42, 0.9])
        v = np.array([-u[1], u[0]])
        lang = 0.7 * min(h[0], h[2])
        g = []
        for t, hoch in ((-1, 0.0), (-0.6, 0.006), (0.75, 0.008), (1, 0.0)):
            reihe = []
            for q in np.linspace(-1, 1, 4):
                breit = 0.17 * min(h[0], h[2]) * (1 - q * q) ** 0.6
                x, z = u * lang * q + v * breit * t + np.array([ort, 0])
                y = h[1] * max(0.05, 1 - (abs(x) / h[0]) ** 2.3 - (abs(z) / h[2]) ** 2.3) ** (1 / 2.3)
                reihe.append(np.asarray(mitte) + r @ np.array([x, y + hoch * (1 - q * q) + 0.0005, z]))
            g.append(reihe)
        hellt = (247, 208, 143)
        w.haut(g, [(170, 92, 34), hellt, hellt, (150, 76, 27)], "kruste", rund=False)


def brotlaib(w, mitte, roh, i):
    """Three of them lie one behind the other on the peel, across it."""
    laib(w, np.asarray(mitte) + 0.018 * Y, [0.24, 0.1 if roh else 0.13, 0.145], 0.05 * sin(i * 2.1), 3, (238, 218, 178) if roh else [(198, 116, 46), (208, 130, 55), (186, 104, 40)][i % 3], 4)


def kohlkopf(w, mitte, r, saat, blaetter=5, reihen=4, spalten=4, aussen=(84, 136, 62), kern=(176, 202, 110), n=9):
    """A tight head inside loose leaves whose rims fold over."""
    los = np.random.default_rng(saat)
    mitte = np.asarray(mitte, dtype=float)
    w.rund(mitte + 0.02 * r * Y, [r * 0.86, r * 0.84, r * 0.86], kern, n, "kohl", beule=0.05, m=5)
    for b in range(blaetter):
        a0 = tau * (b / blaetter + 0.09 * los.random())
        innen = b % 2
        hoch = 0.72 + 0.3 * los.random() + 0.35 * innen
        g, uv, licht = [], [], []
        for u in np.linspace(0, 1, reihen):
            reihe = []
            for v in np.linspace(-1, 1, spalten):
                # Rounded outline: the leaf ends early at its sides.
                e = -1.15 + (1.15 + hoch - 0.38 * v * v * u) * u
                breit = (0.5 + 0.62 * sin(pi * min(1, 0.12 + 0.72 * u))) * 1.02
                a = a0 + v * breit
                rad = 0.9 + 0.045 * (2 - innen) + 0.42 * max(0, u - 0.6) ** 1.2 * (1.25 - 0.5 * innen) + 0.05 * u * sin(5 * v + b * 2.1) + 0.05 * v * v * u
                e -= 0.42 * max(0, u - 0.75) * (1.3 - innen)
                reihe.append(mitte + r * rad * (cos(e) * (cos(a) * X + sin(a) * Z) + sin(e) * Y))
            g.append(reihe)
            uv.append([(0.04 + 0.9 * u, 0.5 + 0.46 * v) for v in np.linspace(-1, 1, spalten)])
            licht.append(0.8 + 0.5 * u)
        t = 0.35 * innen + 0.2 * los.random()
        w.haut(g, tuple((1 - t) * np.array(aussen) + t * np.array(kern)), "kohl", rund=False, uv=np.array(uv), licht=np.array(licht)[:, None])


def aehren(w, anfang, richtung, lang, dick=0.0105, farbe=(233, 184, 82), n=5, grannen=True):
    """One ear of grain with its awns."""
    d = eins(richtung)
    p = [anfang + d * lang * t for t in (0, 0.28, 0.72, 1)]
    w.rohr(p, [dick * 0.45, dick, dick * 0.86, dick * 0.15], farbe, "aehre", n, um=2, enden=False)
    if grannen:
        u, v = quer(d)
        for i in range(3):
            q = u * cos(i * 2.1) + v * sin(i * 2.1)
            a = anfang + d * lang * (0.45 + 0.18 * i)
            w.flaeche([a + q * dick * 0.7, a + d * 0.006 + q * dick * 0.7, a + d * lang * 0.75 + q * dick * 2.4], farbe, 1.15, "stroh")


def schwertklinge(w, unten, oben, breit, dick, farbe=STAHL, seite=X, quer_=Z, hohl=True):
    """Double-edged blade with a fuller and a long point."""
    unten, oben = np.asarray(unten, dtype=float), np.asarray(oben, dtype=float)

    def ort(q, a, d):
        return unten + (oben - unten) * q + seite * a + quer_ * d

    stufen = [(0, breit, dick), (0.78, breit * 0.72, dick * 0.78), (0.9, breit * 0.5, dick * 0.62), (1, 0.0004, 0.0004)]
    for s in (-1, 1):
        for t in (-1, 1):
            w.haut([[ort(q, t * b, 0), ort(q, t * b * 0.34, s * d)] for q, b, d in stufen], farbe, "stahl", rund=False)
            _aussen(w, len(stufen), s * quer_ + 0.4 * t * seite)
        if hohl:
            w.haut([[ort(q, -b * 0.34, s * d), ort(q, 0, s * d * 0.45), ort(q, b * 0.34, s * d)] for q, b, d in stufen], tuple(0.86 * np.array(farbe)), "stahl", rund=False)
            _aussen(w, len(stufen), s * quer_, 3)
        else:
            w.haut([[ort(q, -b * 0.34, s * d), ort(q, b * 0.34, s * d)] for q, b, d in stufen], farbe, "stahl", rund=False)
            _aussen(w, len(stufen), s * quer_)


def _aussen(w, reihen, richtung, spalten=2):
    """Turns the last sheet to face a direction."""
    k = len(w.p) - reihen * spalten
    if (np.array(w.n[k:]) @ richtung).sum() < 0:
        w.n[k:] = [-n for n in w.n[k:]]


def ballen(w, mitte, lang, r, farbe, saat, n=14):
    """A bolt of cloth with its loose end and the winding at the ends."""
    mitte = np.asarray(mitte, dtype=float)
    a0 = 1.1 + saat
    ring = lambda x, s: [mitte + x * X + s * (1 + 0.025 * sin(2 * t + saat)) * (cos(t) * Y + sin(t) * Z) for t in (tau * i / n for i in range(n))]
    w.haut([ring(x * lang / 2, r * s) for x, s in ((-1, 0.86), (-0.965, 0.985), (0, 1.015), (0.965, 0.985), (1, 0.86))], farbe, "woll")
    for s in (-1, 1):
        k = ring(s * lang / 2, r * 0.86)
        w.deckel(k if s > 0 else k[::-1], tuple(0.78 * np.array(farbe)), "schnitt", s * X)
    # The last turn stands off a little.
    w.haut([[mitte + x * X + r * (1.03 + 0.10 * q) * (cos(a0 + q) * Y + sin(a0 + q) * Z) for x in (-0.49 * lang, 0, 0.49 * lang)] for q in (0, 0.35, 0.75)], tuple(min(255, 1.08 * k) for k in farbe), "woll", rund=False)
    for x in (-0.27, 0.27):
        w.band(mitte + x * lang * X, r * 1.012, 0.019, LEINEN, stoff="leinen", n=n, dick=0.004, achse=X)


def eimerform(w, mitte, hoch, unten, oben, n=16, farbe=HOLZ):
    """Coopered pail with a wall one can look into."""
    mitte = np.asarray(mitte, dtype=float)
    aussen = w.profil(farbe, (0, unten), (hoch, oben), n=n, stoff="dauben", um=4, mitte=mitte)
    w.deckel(aussen[0], tuple(0.8 * np.array(farbe)), "dauben", -Y, 5)
    r = unten + 0.12 * (oben - unten) - 0.012
    innen = w.profil(tuple(0.7 * np.array(farbe)), (0.1 * hoch, r), (hoch, oben - 0.013), n=n, stoff="dauben", um=4, mitte=mitte, innen=True)
    rand = [[mitte + hoch * Y + q * (X * cos(-tau * i / n) + Z * sin(-tau * i / n)) for i in range(n)] for q in (oben, oben - 0.013)]
    w.haut(rand, HELL, "holz", normale=np.tile(Y, (2, n + 1, 1)))
    w.deckel(innen[0][::-1], tuple(0.6 * np.array(farbe)), "dauben", Y, 5)
    for t in (0.1, 0.78):
        r = unten + t * (oben - unten)
        w.band(mitte + t * hoch * Y, r + 0.001, 0.024, EISEN, r + 0.001 + 0.024 * (oben - unten) / hoch, n=n)


def geraete():
    d = Datei()
    d.d["materials"].append(
        dict(name="Ding", doubleSided=True, pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=0.85))
    )
    for name in "axt hammer spaten hacke angel saege stamm brett brennholz fisch korb korb_fisch schuessel".split():
        w = Werk(d, name)
        handgeraet(w)
        w.fertig()
    for name in AUSLAGE:
        w = Werk(d, name)
        auslage(w)
        w.fertig(boden=True)
    for name in REQUISITEN:
        w = Werk(d, name)
        requisit(w)
        w.fertig(boden=True)
    for name in ZUSATZ:
        w = Werk(d, name)
        ausruestung(w)
        w.fertig()
        if name.startswith("glut"):
            glut = next((i for i, m in enumerate(d.d["materials"]) if m["name"] == "Glut"), None)
            if glut is not None:
                d.d["meshes"][-1]["primitives"][0]["material"] = glut
                continue
            d.d["materials"].append(
                dict(
                    name="Glut",
                    emissiveFactor=[0.93, 0.178, 0.018],
                    pbrMetallicRoughness=dict(metallicFactor=0.15, roughnessFactor=0.63),
                )
            )
            d.d["meshes"][-1]["primitives"][0]["material"] = 1
    d.schreiben("geraete.glb")


def handgeraet(w):
    name = w.name
    if name in ("axt", "hammer"):
        h = 0.68 if name == "axt" else 0.31
        stiel(w, -0.115 * Y, (h + 0.046) * Y, 0.021, 0.0165)
        w.rohr([-0.112 * Y, -0.098 * Y, -0.082 * Y], [0.019, 0.026, 0.022], HOLZ, n=10)
        # Wedge in the eye of the head.
        w.brett((h + 0.0455) * Y, [0.005, 0.004, 0.026], STAHL)
        if name == "axt":
            stufen = [(-0.066, 0.024, 0.036, 0), (-0.02, 0.028, 0.035, 0), (0.04, 0.026, 0.034, 0), (0.09, 0.016, 0.049, -0.004), (0.15, 0.0085, 0.085, -0.008)]
            schneide = [(0.15, 0.0085, 0.085, -0.008), (0.184, 0.0012, 0.1, -0.008)]
        else:
            stufen = [(-0.082, 0.004, 0.02, 0.006), (-0.05, 0.014, 0.024, 0.003), (-0.02, 0.025, 0.029, 0), (0.028, 0.025, 0.029, 0), (0.05, 0.02, 0.022, 0)]
            schneide = None

        def ring(z, t, r, y):
            return viereck((h + y) * Y + z * Z, t * X, r * Y)

        w.keil([ring(*s) for s in stufen], EISEN, enden=(True, name == "hammer"))
        if schneide:
            w.keil([ring(*s) for s in schneide], STAHL, enden=(False, True))
        else:
            w.stab(h * Y + 0.05 * Z, h * Y + 0.093 * Z, 0.026, STAHL, 0.031)
    elif name in ("spaten", "hacke"):
        # The spade ends at the breast of whoever bends over it, the hoe reaches further.
        k = 0.21 if name == "spaten" else 0
        stiel(w, -0.07 * Y, (1.08 - k) * Y, 0.018)
        if name == "spaten":
            # Wooden blade shod with iron, a little dished.
            def blatt(u, v, d):
                y = 1.04 - k + 0.262 * v
                breit = 0.085 + 0.013 * v - 0.075 * max(0, v - 0.72) ** 1.6 * abs(u) ** 2
                return np.array([u * breit, y - 0.035 * abs(u) ** 2.5 * v**4, d - 0.016 * (1 - u * u) + 0.006 * v])

            for s in (-1, 1):
                w.haut([[blatt(u, v, 0.006 * s) for u in np.linspace(-1, 1, 7)] for v in np.linspace(0, 0.72, 4)], HOLZ, "holz", rund=False)
                _aussen(w, 4, s * Z, 7)
                w.haut([[blatt(u, v, 0.0085 * s * (1 - q)) for u in np.linspace(-1, 1, 7)] for q, v in ((0, 0.66), (0.3, 0.85), (0.93, 1))], EISEN, rund=False)
                _aussen(w, 3, s * Z, 7)
            w.brett((1.043 - k) * Y - 0.004 * Z, [0.176, 0.016, 0.03], HOLZ)
            w.rohr([(1.0 - k) * Y, (1.09 - k) * Y - 0.006 * Z, (1.16 - k) * Y - 0.008 * Z], [0.0235, 0.021, 0.006], HOLZ, n=8)
        else:
            w.rohr([1.018 * Y, 1.082 * Y], 0.0265, EISEN, n=8)
            w.keil([viereck((1.05 - y) * Y + z * Z, b * X, t * Y) for z, b, t, y in ((0.015, 0.02, 0.014, 0), (0.06, 0.05, 0.009, -0.004), (0.12, 0.07, 0.006, 0), (0.174, 0.077, 0.0015, 0.012))], EISEN)
    elif name == "angel":
        def rut(t):
            return t * Y * 0.168 + t * t * Z * 0.002

        t = np.linspace(-1, 11, 13)
        w.rohr([rut(q) for q in t], [0.0165 - (q + 1) * 0.0011 for q in t], HOLZ, n=7)
        for i in range(0, 11, 2):
            r = 0.0165 - (i + 1) * 0.0011
            w.rohr([rut(i), rut(i) + 0.016 * Y], r + 0.0022, SEIL if i else LEDER, "seil" if i else "leder", 6, enden=False)
        # A short butt that stays clear of the belly, leather where the fists hold it.
        w.rohr([rut(-1.3), rut(-1)], [0.0185, 0.0165], HOLZ, n=7)
        w.rohr([rut(-0.9), rut(0.4), rut(2.1)], [0.0195, 0.0195, 0.0165], LEDER, "leder", 8)
    elif name == "saege":
        for z, r in ((0, 0.024), (0.73, 0.02)):
            w.rohr([z * Z - 0.105 * Y, z * Z - 0.06 * Y, z * Z + 0.02 * Y, z * Z + 0.09 * Y, z * Z + 0.125 * Y + 0.01 * Z * (1 if z else -1)], [r * 0.8, r * 1.05, r, r * 0.85, r * 0.6], HOLZ, n=9)
        w.rohr([0.03 * Y + 0.01 * Z, 0.37 * Z + 0.036 * Y, 0.72 * Z + 0.03 * Y], [0.014, 0.018, 0.014], HELL, n=7)
        # Twisted cord with its toggle keeps the blade tight.
        w.rohr([0.108 * Y, 0.36 * Z + 0.101 * Y, 0.73 * Z + 0.108 * Y], 0.009, SEIL, n=6)
        w.brett(0.365 * Z + 0.074 * Y, [0.012, 0.075, 0.02], HOLZ)
        w.brett(0.365 * Z - 0.066 * Y, [0.004, 0.045, 0.72], STAHL, fase=0.001)
        for i in range(36):
            a = 0.02 * i * Z - 0.088 * Y + 0.005 * Z
            w.flaeche([a, a + 0.02 * Z, a + 0.015 * Z - 0.014 * Y], EISEN, stoff="stahl")
    elif name == "stamm":
        p = -0.015 * X - 0.118 * Y - 0.29 * Z
        n = 18
        g = []
        for z in np.linspace(-1.2, 1.2, 8):
            r = 0.131 - 0.005 * (z + 1.2)
            a = np.array([tau * i / n for i in range(n)])
            v = np.stack([np.cos(a), np.sin(a), np.full(n, z * 0.9)], 1)
            r = r * (1 + 0.055 * rauschen(v * 2.1, 3.0) + 0.02 * np.sin(3 * a + 1))
            g.append(p + z * Z + r[:, None] * (np.cos(a)[:, None] * X + np.sin(a)[:, None] * Y))
        w.haut(g, (112, 76, 51), "rinde", um=3)
        for s, ring in ((-1, g[0][::-1]), (1, g[-1])):
            m = ring.mean(0)
            # A rim of bark stands around the pale cut.
            w.haut([ring, m + (ring - m) * 0.93 + s * 0.004 * Z], (88, 58, 39), "rinde")
            w.deckel(m + (ring - m) * 0.935 + s * 0.0045 * Z, (222, 176, 112), "schnitt", s * Z)
        for z, a in ((-0.55, 0.7), (0.21, 2.5), (0.74, -1.0)):
            v = cos(a) * X + sin(a) * Y
            q = p + z * Z + 0.105 * v
            w.stab(q, q + 0.062 * v + 0.02 * Z, 0.032, (112, 76, 51), 0.022, 7, (214, 165, 101), "rinde")
    elif name == "brett":
        for i in range(3):
            p = np.array([0.18 + 0.012 * rauschen([i, 2.0, 1]), (i - 1) * 0.056, 0.006 * (i - 1)])
            w.brett(p, [1.34 - 0.03 * (i == 1), 0.05, 0.168], [HELL, (196, 137, 76), (222, 171, 104)][i], fase=0.004, wackel=0.003)
        for x in (0.07, 0.29):
            schnur(w, x * X, 0.091 * Y, 0.095 * Z, 0.0098, n=12, eckig=7)
    elif name == "brennholz":
        # Measured from the centre to one end. The hands cup the ends 36 cm apart.
        # Split logs: bark outside, pale wedge faces inside.
        for i in range(3):
            for s in (-1, 1):
                a = np.array([0.18 + 0.008 * sin(i * 5 + s), (i - 1) * 0.062, 0.043 * s])
                lang = 0.17 + 0.008 * sin(i * 3.1 + s)
                scheit(w, a, X, lang, 0.049, i * 2.1 + s, ganz=(i + (s > 0)) % 3 == 0)
        for x in (0.07, 0.29):
            schnur(w, x * X, 0.101 * Y, 0.092 * Z, 0.0075, n=12, eckig=5)
    elif name == "fisch":
        fisch(w, 0.09 * X, n=10)
    elif name == "schuessel":
        p = 0.107 * X
        w.profil(HOLZ, (-0.068, 0.045), (-0.062, 0.058), (-0.03, 0.092), (0.012, 0.106), (0.032, 0.109), n=18, stoff="holz", mitte=p, laengs=False)
        w.profil(HELL, (0.032, 0.109), (0.036, 0.105), (0.03, 0.1), (0.01, 0.097), n=18, stoff="holz", mitte=p, laengs=False, innen=True)
        w.deckel([p + -0.068 * Y + 0.045 * (cos(a) * X + sin(a) * Z) for a in np.linspace(0, tau, 12, False)], RINDE, "schnitt", -Y)
        w.rund(p + 0.012 * Y, [0.097, 0.014, 0.097], (202, 152, 74), 14, "erde", beule=0.06, m=4)
        for i in range(5):
            w.rund(p + 0.022 * Y + 0.055 * (cos(i * 2.4) * X + sin(i * 2.4) * Z), [0.017, 0.009, 0.014], [(214, 120, 47), (121, 148, 62)][i % 2], 6, "glatt", m=4)
    else:
        p = 0.18 * X
        flechtkorb(w, p - 0.114 * Y, 0.135, 0.18, 0.18, n=20, griffe=False, boden=0.12 if name == "korb" else 0.6)
        # Two hoops for the hands at X 0 and 0.36.
        for s in (-1, 1):
            t = np.linspace(0, pi, 7)
            w.rohr([p + s * X * (0.176 + 0.005 * sin(q)) + 0.05 * cos(q) * Z + (0.052 + 0.034 * sin(q)) * Y for q in t], 0.0085, (178, 122, 66), "seil", 6, enden=False)
        if name == "korb_fisch":
            for i, (z, y, a) in enumerate(((-0.075, 0.043, 0.16), (0.0, 0.062, 3.32), (0.07, 0.046, -0.2), (0.0, 0.098, 0.5))):
                c, s = cos(a), sin(a)
                k = -1.0 if i % 2 else 1.05
                kipp = np.array([[1, 0, 0], [0, cos(k), -sin(k)], [0, sin(k), cos(k)]])
                fisch(w, p + y * Y + z * Z, np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]) @ kipp, 0.94, [(98, 122, 122), (118, 122, 102), (92, 112, 124), (106, 128, 114)][i], n=6)


def scheit(w, mitte, achse, lang, r, saat, ganz=False, farbe=(98, 66, 45)):
    """A log as it falls from the chopping block, half, quarter or whole."""
    u, v = quer(achse)
    a0 = saat * 1.9
    weit = tau if ganz else pi * (1.0 + 0.12 * sin(saat * 3))
    n = 10 if ganz else 7
    winkel = [a0 + weit * i / (n if ganz else n - 1) for i in range(n)]
    ring = [r * (1 + 0.06 * sin(3 * a + saat)) * (u * cos(a) + v * sin(a)) for a in winkel]
    if not ganz:
        # Centre the half log on its place.
        weg = 0.4 * r * (u * cos(a0 + weit / 2) + v * sin(a0 + weit / 2))
        ring = [q - weg for q in ring]
    ring = np.array(ring) + mitte
    l = np.asarray(achse) * lang
    schief = np.asarray(v) * 0.004 * sin(saat * 7)
    hell = (221, 171, 106)
    if ganz:
        w.haut([ring - l, ring + schief, ring + l], farbe, "rinde", um=2)
    else:
        w.haut([ring - l, ring + schief, ring + l], farbe, "rinde", rund=False)
        k = len(w.p) - 3 * n
        if (np.array(w.n[k:]) * (np.array(w.p[k:]) - np.tile(ring.mean(0), (3 * n, 1)))).sum() < 0:
            w.n[k:] = [-q for q in w.n[k:]]
        a, b = ring[0], ring[-1]
        w.haut([[b - l, a - l], [b + schief, a + schief], [b + l, a + l]], hell, "holz", rund=False)
        _aussen(w, 3, (a + b) / 2 - ring.mean(0))
    w.deckel((ring - l)[::-1], hell, "schnitt", -np.asarray(achse))
    w.deckel(ring + l, hell, "schnitt", np.asarray(achse))


ZUSATZ = {
    "werkbalken": "Mitte am Boden, Balken längs X, Oberkante Y 0,78, Zapfenloch bei X 0,07",
    "kluepfel": "+Y Stiel, ±Z Bahn bei Y 0,24",
    "stemmeisen": "+Y Heft, -Y Schneide",
    "flegel": "+Y Stiel, Riemen bei Y 1,22, zweiter Griff bei +0,24 m",
    "flegelholz": "+Y ab dem Riemen",
    "strohbausch": "Mitte, Stroh auf den Zinken",
    "schneeschippe": "+Y Blatt bei 0,90 bis 1,25 m, +Z oben, zweiter Griff bei +0,42 m",
    "schneeklumpen": "+Y längs auf dem Blatt der Schippe, +Z oben",
    "strohbund": "wie korb, ein Arm voll Stroh, längs X",
    "garben_lose": "Mitte am Boden, eine aufgeschnittene Garbe, Halme längs X",
    "strohlage": "Mitte am Boden, gedroschen, längs X",
    "kornhaufen": "Mitte am Boden, zusammengekehrt",
    "schiffchen": "+Y längs, Mitte, Garn darin",
    "nadel": "+Y Spitze, Öhr bei -Y",
    "faden": "+Y ein Meter von der Naht zum Öhr, wird gestaucht",
    "schusterhammer": "+Y Stiel, +Z Bahn bei Y 0,20",
    "flickzeug": "auf dem Schoß, Mitte, Stoff hängt nach +Z",
    "schmierpinsel": "+Y Borsten bei 0,17 m",
    "schmiertopf": "Mitte am Boden",
    "webstueck": "am Webstuhl, 1 m nach -Y, 0,94 m längs Z, Mitte oben",
    "webrolle": "am Webstuhl, aufgewickelt, längs Z",
    "teppich": "wie korb, zusammengerollt, längs X",
    "leistenschuh": "Mitte, Sohle nach +Y, Spitze +Z",
    "maischholz": "+Y Stiel, -Y Blatt mit Löchern, zweiter Griff bei +0,30 m",
    "schieber": "+Y Blatt bei 1,14 bis 1,5 m, -Z oben, zweiter Griff bei +0,30 m",
    "teig": "Teigklumpen auf dem Tisch, Mitte am Boden",
    "laib_roh": "ein geformter Laib, längs Z, Mitte am Boden",
    "teiglinge": "liegen auf dem Blatt des Schiebers, gleicher Ursprung",
    "schieberbrot": "wie teiglinge, gebacken",
    "salzprise": "Streuung in X und Z",
    "kohl_hand": "+Y Kopf, -Y Strunk, Ursprung am Strunk",
    "futtertrog": "Mitte am Boden, längs X. Schweine bei X ±0,46 m.",
    "napf": "Mitte am Boden, Hundefutter",
    "fischrest": "Mitte am Boden, Futter für die Katze",
    "bahre": "Ursprung auf dem Tuch. +Z zu den Füßen. Holme X ±0,35, Y 0, Hände Z ±1,15.",
    "laute": "Am Brustbein, Korpus hinter der rechten Hüfte",
    "badertasche": "Am Becken, auf der linken Hüfte",
    "pilgerstab": "+Y oben, Griff und Fuß wie spiess",
    "hirtenstab": "wie pilgerstab, oben ein Haken",
    "pilgertasche": "Am Becken, auf der linken Hüfte, mit Muschel und Flasche",
    "fiedel": "+Y Wirbelkasten, Griff am Hals, -Y Korpus, +Z Saiten, Steg bei Y -0,30",
    "fiedelbogen": "+Y Spitze, -X Stange, Haare bei X 0",
    "saegestamm": "+X quer auf den Böcken",
    "saegefuge": "Schnitt in saegestamm, +X ab dem Ende, 1 m, wird gestreckt",
    "klobsaege": "+Y Holm, zweiter Griff bei +0,34 m, +X unten, +Z Rahmen, Blatt bei Z 0,28, -Y Zähne",
    "scheit_links": "+Y stehend, Schnitt bei X=0",
    "scheit_rechts": "+Y stehend, Schnitt bei X=0",
    "garbe": "+Y Ähren, Ursprung in der Faust",
    "setzling": "+Y Wipfel, Ursprung am Boden",
    "kraut": "-Y Wurzeln, Ursprung am Stängel",
    "erde": "+Y längs auf Spatenblatt",
    "saat": "Streuung in X und Z",
    "glut": "-X ab Backen der Zange",
    "glut_2": "wie glut, gestreckt",
    "glut_3": "wie glut, zum Beil geschmiedet",
    "glut_4": "wie glut, zur Klinge geschmiedet",
    "roheisen": "wie glut, kalt",
    "beil_roh": "wie glut_3, kalt",
    "klinge_roh": "wie glut_4, kalt",
    "spitzhacke": "+Y Stiel, +Z Spitze bei Y 0,70",
    "kelle": "+Y Stiel, Becher bei Y -0,30, Öffnung nach +Y",
    "bierstrahl": "-Y fällt vom Rand der Kelle",
    "trichter": "steckt im Spundloch, Mitte der Unterseite",
    "maische": "Schaum auf dem Bottich, Radius 0,36, Mitte",
    "erzkorb": "Mitte am Boden, wie korb",
    "tablett": "wie korb, das Brett auf 0,2",
    "balgdeckel": "oberes Brett des Blasebalgs, +X ab der Düse",
    "balgleder": "Leder darunter, Höhe 1 am Ende, wird gestaucht",
    "balgstange": "+X, Drehpunkt in der Mitte, vorn bei -X das Seil",
    "balggriff": "Griff des Seils, Seil nach +Y, 0,62 m",
    "knoten": "Griff am Führstrick",
    "strick": "+Y ein Meter vom Anfang zum Ende",
    "schere": "+Y Schneide, Gelenk bei +94 mm",
    "scherenblatt": "+Y bewegliche Schneide",
    "vlies": "Wolle in der Hand",
    "pflasterstein": "Mitte der Oberseite, +Y oben",
    "kinderkrug": "+X kleines Gefäß, +Y Öffnung",
    "tragbrett": "+Z längs, Oberseite am Griff",
    "tragbretter": "+Z längs, zwei Bretter unter dem Griff",
    "schild_alt": "+Z Außenseite, gleicher Griff wie schild",
    "laterne": "Ring oben, Licht bei (0,-0.28,0)",
    "koecher": "+Y Öffnung",
    "horn": "+Y weiter Trichter, -Y Mundstück",
    "floete": "+Y Mundstück, zweiter Griff bei +0,151 m",
    "apfel": "+Y Stiel",
    "laib": "+Y Kruste, Unterseite auf der Hand",
    "ball_rot": "Mittelpunkt",
    "ball_blau": "Mittelpunkt",
    "ball_gelb": "Mittelpunkt",
    "sack": "Knoten am Griff, -Z zum Bauch",
    "wasserjoch": "+X quer, zweiter Griff bei +0,62 m",
    "haengeeimer": "Drehpunkt am Joch, -Y Seil",
    "schindel": "Griff am rechten Rand, +Z zum First, +Y Oberseite",
    "schindelbund": "Quer über der rechten Schulter, +Y Oberseite",
    "beutel": "Gürteltasche, +Y Öffnung",
    "bogen": "+Y Wurfarm, Sehnenkerben (0, ±0.67, -0.193)",
    "pfeil": "+Z Spitze, Ursprung an der Nocke",
    "krug": "+X Gefäß, +Y Öffnung",
    "saattuch": "-X Mitte, +Y Öffnung",
    "sichel": "+Y Stiel, +X Schneide",
    "besen": "+Y Stiel, -Y Reisig, zweiter Griff bei +0,233 m",
    "muenze": "+Z Übergabe",
    "joch": "+X quer, Auflage an der Halswurzel",
    "schwert": "+Y Spitze, Schneiden ±X",
    "schild": "+Z Außenseite, +Y oben",
    "keule": "+Y Kopf",
    "spiess": "+Y Spitze",
    "mistgabel": "+Y Zinken, Griff und Länge wie spiess",
    "fassdeckel": "+Z Außenseite, gleicher Griff wie schild",
    "schmiedehammer": "+Y Stiel, +Z Bahn",
    "zange": "+Z Backen",
    "nudelholz": "+X zweiter Griff bei 0,396 m",
    "eimer": "-Y Gefäß, Griff in X",
}


def ausruestung(w):
    name = w.name
    if name == "futtertrog":
        for s in (-1, 1):
            w.brett(0.186 * Z * s + 0.079 * Y, [1.84, 0.16, 0.034], (148, 95, 50), wackel=0.004, dreh=kipp(X, 0.16 * s))
            w.brett(0.926 * X * s + 0.086 * Y, [0.05, 0.186, 0.43], HOLZ, wackel=0.004)
            w.brett(0.634 * X * s + 0.018 * Y, [0.082, 0.041, 0.488], RINDE, wackel=0.004)
        w.brett(0.02 * Y, [1.8, 0.03, 0.34], HOLZ)
        n, m = 15, 5
        g = [[np.array([x, 0.112 + 0.016 * rauschen([x * 7, z * 9, 1]) - 0.02 * (abs(z) / 0.17) ** 3, z]) for z in np.linspace(-0.172, 0.172, m)] for x in np.linspace(-0.9, 0.9, n)]
        w.haut(g, (171, 124, 66), "erde", rund=False)
        _aussen(w, n, Y, m)
        for i in range(-6, 7):
            farbe = [(222, 170, 92), (120, 150, 66), (206, 104, 44)][i % 3]
            w.rund(0.137 * i * X + 0.121 * Y + 0.09 * sin(i * 7.9) * Z, [0.036, 0.018, 0.026], farbe, 6, "glatt", beule=0.2, m=4)
    elif name == "napf":
        ton = (158, 92, 54)
        w.profil(ton, (-0.009, 0.1), (0.004, 0.112), (0.04, 0.134), (0.062, 0.14), n=16, stoff="glatt", laengs=False)
        w.profil((186, 116, 70), (0.062, 0.14), (0.066, 0.133), (0.058, 0.125), (0.03, 0.115), n=16, stoff="glatt", laengs=False, innen=True)
        w.deckel([0.044 * Y + 0.12 * (cos(a) * X - sin(a) * Z) for a in np.linspace(0, tau, 14, False)], (112, 66, 40), "erde", Y, 6)
        for i, (x, z) in enumerate(((-0.05, 0.02), (0.045, 0.035), (0.01, -0.05), (-0.01, 0.01))):
            w.kissen(x * X + z * Z + (0.055 + 0.008 * (i == 3)) * Y, [0.055, 0.03, 0.045], [(168, 88, 62), (214, 160, 96)][i % 2], "kruste", 3, 2.6, beule=0.12)
        # The bone sticks out.
        w.rohr([-0.09 * X + 0.052 * Y - 0.03 * Z, 0.09 * X + 0.082 * Y - 0.012 * Z], 0.0095, (232, 218, 184), "glatt", 6)
        for s in (-1, 1):
            w.rund(0.094 * X + 0.083 * Y - 0.012 * Z + 0.009 * s * Z, [0.013, 0.012, 0.011], (232, 218, 184), 6, "glatt", m=4)
    elif name == "fischrest":
        # Head, spine and tail are all the cat left.
        w.rund(0.024 * Y + 0.06 * X, [0.036, 0.027, 0.024], (112, 146, 146), 8, "schuppen", m=5)
        w.rohr([0.05 * X + 0.022 * Y, -0.02 * X + 0.021 * Y, -0.088 * X + 0.014 * Y], [0.006, 0.0045, 0.003], (232, 222, 192), "glatt", 5)
        for i in range(5):
            x = (0.022 - 0.022 * i) * X + 0.021 * Y
            for s in (-1, 1):
                l = 0.031 - 0.004 * i
                w.rohr([x, x + s * l * 0.6 * Z - 0.004 * X - 0.002 * Y, x + s * l * Z - 0.013 * X - 0.013 * Y], [0.0028, 0.0024, 0.0012], (232, 222, 192), "glatt", 4, enden=False)
        for s in (-1, 1):
            w.flaeche([-0.084 * X + 0.015 * Y, -0.13 * X + 0.012 * Y + 0.036 * s * Z, -0.114 * X + 0.01 * Y], (150, 104, 71), stoff="stroh")
            w.rund(0.07 * X + 0.033 * Y + 0.018 * s * Z, [0.0075, 0.0075, 0.005], (226, 214, 170), 6, "glatt", m=4)
            w.rund(0.072 * X + 0.034 * Y + 0.0215 * s * Z, [0.004, 0.004, 0.003], DUNKEL, 6, "glatt", m=4)
    elif name == "werkbalken":
        w.brett(0.695 * Y, [1.56, 0.17, 0.165], (176, 122, 74), fase=0.006, wackel=0.003)
        for s in (-1, 1):
            # The tenon at one end, end grain at both.
            w.brett(s * 0.782 * X + 0.695 * Y, [0.006, 0.158, 0.153], (222, 176, 112), "schnitt")
            w.brett(s * 0.53 * X + 0.578 * Y, [0.1, 0.075, 0.62], HOLZ, wackel=0.004)
            for q in (-1, 1):
                for x in (-1, 1):
                    stiel(w, s * 0.53 * X + 0.028 * x * X + 0.2 * q * Z + 0.575 * Y, s * 0.53 * X + 0.09 * x * X + 0.33 * q * Z - 0.03 * Y, 0.024, bauch=0.02)
            w.brett(s * 0.53 * X + 0.22 * Y, [0.036, 0.05, 0.47], RINDE, wackel=0.004)
        w.brett(-0.8 * X + 0.695 * Y, [0.12, 0.062, 0.15], (206, 154, 94), fase=0.004)
        w.brett(0.07 * X + 0.7795 * Y, [0.115, 0.003, 0.05], (70, 44, 26))
        w.brett(-0.34 * X + 0.7795 * Y, [0.115, 0.003, 0.05], (58, 37, 23))
        for i in range(17):
            # Chips lie around the hole and below it.
            oben = i < 6
            p = (0.07 + (0.13 if oben else 0.4) * sin(i * 2.4)) * X + ((0.781 if oben else 0.006) + 0.004 * (i % 3)) * Y + (0.055 if oben else 0.3) * cos(i * 1.7) * Z
            w.brett(p, [0.034 + 0.012 * sin(i), 0.004, 0.017], (228, 184, 118), fase=0.001, dreh=kipp(Y, i * 1.3))
    elif name == "kluepfel":
        stiel(w, -0.1 * Y, 0.31 * Y, 0.019, 0.0165)
        w.keil([viereck(0.24 * Y + z * Z, a * X, b * Y) for z, a, b in ((-0.092, 0.041, 0.055), (-0.082, 0.046, 0.061), (0.082, 0.046, 0.061), (0.092, 0.041, 0.055))], (133, 88, 50))
        for z in (-0.0925, 0.0925):
            w.brett(0.24 * Y + z * Z, [0.074, 0.1, 0.002], (201, 152, 95), "schnitt")
    elif name == "stemmeisen":
        w.rohr([-0.058 * Y, -0.03 * Y, 0.03 * Y, 0.084 * Y, 0.098 * Y], [0.013, 0.0185, 0.0195, 0.0225, 0.018], HOLZ, n=9)
        w.rohr([0.077 * Y, 0.093 * Y], 0.0235, EISEN, n=9)
        w.rohr([-0.05 * Y, -0.095 * Y], [0.0145, 0.008], EISEN, n=8)
        w.keil([viereck(y * Y + z * Z, b * X, t * Z) for y, z, b, t in ((-0.09, 0, 0.0075, 0.006), (-0.13, 0, 0.0145, 0.0045), (-0.2, 0, 0.0155, 0.004), (-0.228, 0.003, 0.0155, 0.0006))], STAHL)
    elif name == "flegel":
        stiel(w, -0.3 * Y, 1.17 * Y, 0.0175, 0.0155)
        w.rohr([1.1 * Y, 1.13 * Y, 1.18 * Y], [0.0165, 0.0225, 0.0205], LEDER, "leder", 9)
        w.rohr([1.165 * Y - 0.012 * X, 1.205 * Y - 0.017 * X, 1.235 * Y, 1.205 * Y + 0.017 * X, 1.165 * Y + 0.012 * X], 0.006, LEDER, "leder", 6)
    elif name == "flegelholz":
        w.rohr([-0.012 * Y, 0.03 * Y - 0.016 * X, 0.075 * Y - 0.02 * X], 0.006, LEDER, "leder", 6)
        w.rohr([-0.012 * Y, 0.03 * Y + 0.016 * X, 0.075 * Y + 0.02 * X], 0.006, LEDER, "leder", 6)
        w.rohr([0.055 * Y, 0.066 * Y, 0.2 * Y, 0.42 * Y, 0.6 * Y, 0.66 * Y, 0.672 * Y], [0.018, 0.0255, 0.028, 0.033, 0.0345, 0.031, 0.02], (150, 98, 54), "holz", 11)
        for y in (0.1, 0.58):
            w.band(y * Y, 0.0275 if y < 0.3 else 0.0352, 0.02, LEDER, n=11)
    elif name in ("strohbausch", "strohbund"):
        # A tuft for the fork, an armful for the arms: a soft core, and stalks that stick out of it.
        gross = name == "strohbund"
        mitte = 0.17 * Y if gross else 0 * Y
        a, b, c = (0.34, 0.15, 0.19) if gross else (0.21, 0.1, 0.17)
        w.rund(mitte, [a * 0.86, b * 0.84, c * 0.86], (176, 130, 58), 14, "stroh", beule=0.14, m=8)
        # Wisps lie over it in every direction and lift off at their ends.
        for i in range(230 if gross else 130):
            q, h = tau * i * 0.5698, 2 * ((i * 0.7549) % 1) - 1
            v = np.array([cos(q) * (1 - h * h) ** 0.5, h, sin(q) * (1 - h * h) ** 0.5])
            los = 1.7 * sin(i * 5.3)
            u1, u2 = quer(v)
            d = eins((cos(los) * u1 + sin(los) * u2) * [1.5, 0.7, 1])
            s = eins(np.cross(d, v))
            l, breit = (0.075 + 0.03 * sin(i * 1.9)) * (1.25 if gross else 1), 0.0085 + 0.003 * sin(i * 2.9)
            p = mitte + (0.9 + 0.05 * sin(i * 3.7)) * v * [a, b, c]
            steigt = 0.35 + 0.35 * sin(i * 2.3)
            g = [[p + t * l * d + (abs(t) ** 2 * l * (steigt if t > 0 else 0.1) - 0.25 * t * t * l) * v + k * f * breit * s for k in (-1, 1)] for t, f in ((-1, 0.4), (-0.3, 1), (0.4, 0.9), (1, 0.15))]
            w.haut(g, [(226, 184, 100), (204, 156, 72), (238, 202, 128), (190, 142, 64)][i % 4], "stroh", rund=False)
            _aussen(w, 4, v)
        for i in range(34 if gross else 20):
            q, h = tau * i * 0.5698, 2 * ((i * 0.7549) % 1) - 1
            v = np.array([cos(q) * (1 - h * h) ** 0.5, h, sin(q) * (1 - h * h) ** 0.5])
            p = mitte + 0.8 * v * [a, b, c]
            d = eins(np.array([0.9 * cos(q * 1.3), 0.35 * sin(q * 2.1) + 0.3 * h, 0.7 * sin(q * 0.7)]) + 0.7 * v)
            l = 0.11 + 0.05 * sin(q * 3)
            w.rohr([p - 0.4 * l * d, p + 0.5 * l * d + 0.01 * v, p + l * d - 0.018 * Y], [0.0042, 0.0038, 0.002], [(226, 184, 100), (204, 156, 72), (236, 200, 126)][i % 3], "stroh", 4, enden=False)
    elif name in ("garben_lose", "strohlage"):
        # The stalks of one sheaf side by side, the ears towards the middle; and everything pell-mell when the flails are through.
        wirr = name == "strohlage"
        a, c = (0.86, 0.62) if wirr else (0.62, 0.36)
        if wirr:
            w.rund(0.02 * Y, [a * 0.93, 0.055, c * 0.93], (206, 160, 80), 22, "stroh", beule=0.1, m=8)
        else:
            w.kissen(0.035 * Y, [2 * a * 0.92, 0.07, 2 * c * 0.92], (206, 160, 80), "stroh", 7, 3.0, beule=0.06)
        for i in range(120 if wirr else 84):
            x, z = 2 * ((i * 0.618034) % 1) - 1, 2 * ((i * 0.754878) % 1) - 1
            if wirr and x * x + z * z > 1.15:
                continue
            hoch = 0.022 + 0.05 * max(0, 1 - x * x - z * z) ** 0.5 if wirr else 0.062
            p = 0.9 * a * x * X + 0.92 * c * z * Z + (hoch + (0.008 if wirr else 0.02) * sin(i * 5.1)) * Y
            q = (1.5 * sin(i * 2.7)) if wirr else 0.1 * sin(i * 2.7)
            l = 0.17 + 0.07 * sin(i * 1.9)
            d = cos(q) * X + sin(q) * Z
            if not wirr:
                p = p - (0.9 * a * x) * X + 0.45 * a * x * X
                l = 0.34 + 0.05 * sin(i * 1.9)
            b = p + l * d + 0.012 * sin(i * 3.3) * Y
            w.rohr([p - l * d - 0.012 * Y, p + 0.012 * Y, b], [0.0045, 0.0048, 0.0035], [(222, 178, 92), (204, 158, 76), (236, 198, 118)][i % 3], "stroh", 4, enden=False)
            if not wirr:
                w.rohr([b, b + 0.045 * d, b + 0.1 * d - 0.008 * Y], [0.006, 0.0125, 0.003], (214, 158, 62), "stroh", 5)
    elif name == "kornhaufen":
        w.profil((206, 148, 62), (-0.004, 0.31), (0.03, 0.27), (0.085, 0.17), (0.13, 0.07), (0.142, 0.01), n=16, stoff="erde", laengs=False)
        for i in range(40):
            r, q = 0.26 + 0.2 * ((i * 0.618) % 1), i * 2.4
            w.rund(r * cos(q) * X + r * sin(q) * Z + 0.006 * Y, [0.011, 0.006, 0.007], [(222, 168, 78), (196, 138, 56)][i % 2], 5, "glatt", m=4)
    elif name == "schiffchen":
        w.keil([viereck(y * Y, b * X, 0.011 * Z) for y, b in ((-0.15, 0.004), (-0.11, 0.018), (0.11, 0.018), (0.15, 0.004))], HELL)
        w.rohr([-0.08 * Y + 0.008 * Z, 0 * Y + 0.012 * Z, 0.08 * Y + 0.008 * Z], [0.008, 0.017, 0.008], (168, 66, 44), "seil", 7)
    elif name == "nadel":
        w.rohr([-0.02 * Y, 0.03 * Y, 0.055 * Y], [0.0016, 0.0016, 0.0004], STAHL, "stahl", 5)
    elif name == "faden":
        w.rohr([0 * Y, Y], 0.0013, (226, 214, 184), "seil", 3)
    elif name == "schusterhammer":
        stiel(w, -0.07 * Y, 0.23 * Y, 0.013, 0.0115)
        w.rohr([0.2 * Y - 0.045 * Z, 0.2 * Y + 0.02 * Z, 0.2 * Y + 0.05 * Z], [0.007, 0.014, 0.022], EISEN, n=9)
    elif name == "flickzeug":
        # A shirt over the knees, the patch on it in another cloth.
        def ueber(x, z):
            # What hangs over the knees falls steeply, the corners are rounded and the hem waves.
            x, z = x * (1 - 0.12 * max(0, abs(z) - 0.5)), z * (1 - 0.12 * max(0, abs(x) - 0.5))
            seite, vorn = max(0, abs(x) - 0.6), max(0, z - 0.6)
            y = 0.018 - np.hypot(0.34 * seite**1.2, 0.3 * vorn**1.2) + 0.006 * sin(9 * x + 5 * z)
            return np.array([(0.27 - 0.1 * seite) * x, y, (0.2 - 0.06 * vorn) * z + 0.016 * seite * sin(14 * z)])

        n, k = 13, 10
        g = [[ueber(x, z) for x in np.linspace(1, -1, n)] for z in np.linspace(-1, 1.25, k)]
        for s in (1, -1):
            w.haut([[p + 0.003 * s * Y for p in r] for r in g], (92, 118, 150), "leinen", rund=False)
            _aussen(w, k, s * Y, n)
        def auf(a, b, hoch=0.0055):
            x, z = 0.17 * (a * cos(0.3) - b * sin(0.3)), 0.1 + 0.21 * (a * sin(0.3) + b * cos(0.3))
            return ueber(x, z) + hoch * Y

        w.haut([[auf(a, b) for a in np.linspace(1, -1, 5)] for b in np.linspace(-1, 1, 5)], (186, 92, 58), "leinen", rund=False)
        _aussen(w, 5, Y, 5)
        # Pale stitches all around.
        for i in range(20):
            s, t = i // 5, (i % 5 - 2) * 0.42
            a, b = [(t, 1), (1, t), (t, -1), (-1, t)][s]
            q = [auf(a * k, b * k, 0.0075) for k in (0.84, 1.1)]
            quer_ = 0.0035 * eins(np.cross(q[1] - q[0], Y))
            w.flaeche([q[0] - quer_, q[0] + quer_, q[1] + quer_, q[1] - quer_], LEINEN, 1.2, "leinen")
    elif name == "schmierpinsel":
        stiel(w, -0.1 * Y, 0.13 * Y, 0.012, 0.01)
        w.rohr([0.12 * Y, 0.14 * Y, 0.17 * Y, 0.195 * Y], [0.014, 0.022, 0.026, 0.012], (44, 34, 26), "stroh", 9)
    elif name == "schmiertopf":
        ton, n = (150, 84, 52), 16
        g = w.profil(ton, (0, 0.06), (0.012, 0.072), (0.07, 0.083), (0.112, 0.078), (0.124, 0.082), (0.132, 0.086), (0.134, 0.08), n=n, stoff="glatt")
        w.deckel(g[0], ton, "glatt", -Y)
        w.profil(tuple(0.6 * np.array(ton)), (0.094, 0.069), (0.134, 0.08), n=n, stoff="glatt", innen=True)
        # Dark grease, stirred with the brush.
        w.haut([[0.094 * Y + (q * 0.071 + 0.004 * q * sin(3 * a)) * (cos(a) * X + sin(a) * Z) + 0.008 * (1 - q) * sin(a + 7 * q) * Y for a in (tau * i / n for i in range(n))] for q in (1, 0.66, 0.33, 0)], (52, 37, 24), "glatt", normale=None)
        _aussen(w, 4, Y, n + 1)
    elif name in ("webstueck", "webrolle", "teppich"):
        # Rags of whatever was worn out: no two bands alike.
        lappen = [(172, 66, 48), (222, 208, 176), (62, 96, 132), (206, 150, 58), (226, 214, 184), (92, 116, 72), (150, 54, 44), (214, 198, 160), (70, 88, 110)]
        if name == "webstueck":
            for i in range(14):
                w.brett((-(i + 0.5) / 14) * Y, [0.012 + 0.003 * (i % 2), 1 / 14, 0.94 + 0.012 * (i % 3)], lappen[i * 4 % 9], "leinen", fase=0.002)
        elif name == "webrolle":
            w.rohr([-0.475 * Z, -0.47 * Z, 0.47 * Z, 0.475 * Z], [0.06, 0.082, 0.082, 0.06], lappen[3], "leinen", 12)
        else:
            for i in range(11):
                a, b = (i - 5.5) * 0.086, (i - 4.5) * 0.086
                w.rohr([a * X + 0.09 * Y, (a + 0.01) * X + 0.09 * Y, (b - 0.01) * X + 0.09 * Y, b * X + 0.09 * Y], [0.082, 0.089, 0.089, 0.082], lappen[i * 4 % 9], "leinen", 12)
            for x in (-0.28, 0.28):
                w.rohr([[x, 0.09 + 0.094 * cos(t), 0.094 * sin(t)] for t in np.linspace(0, tau, 13)[:-1]], 0.007, SEIL, "seil", 5, zu=True)
    elif name == "leistenschuh":
        w.stab(-0.24 * Y, -0.03 * Y, 0.022, HOLZ, 0.02, 9)
        w.kissen(-0.012 * Y - 0.015 * Z, [0.085, 0.07, 0.13], (122, 74, 44), "leder", 5, 3.0)
        w.kissen(-0.006 * Y + 0.075 * Z, [0.09, 0.055, 0.14], (130, 80, 48), "leder", 5, 3.0)
        w.kissen(0.028 * Y + 0.03 * Z, [0.082, 0.014, 0.25], (74, 46, 30), "leder", 5, 3.2)
    elif name == "maischholz":
        stiel(w, -0.62 * Y, 0.47 * Y, 0.017)
        for s in (-1, 1):
            w.brett(s * 0.068 * X - 0.76 * Y, [0.036, 0.29, 0.016], HOLZ, fase=0.004)
        for y in (-0.63, -0.72, -0.81, -0.89):
            w.brett(y * Y, [0.17, 0.034, 0.017], HELL, fase=0.004)
        w.rohr([-0.55 * Y, -0.9 * Y], [0.018, 0.013], HOLZ, n=8)
    elif name == "schieber":
        stiel(w, -0.36 * Y, 1.18 * Y, 0.016)
        g = [[(1.06 + 0.52 * q) * Y + x * (0.05 + 0.125 * min(1, q * 5) ** 0.6 - 0.05 * max(0, q - 0.75) * 4 * 0.5) * X for x in (-1, 0, 1)] for q in (0, 0.06, 0.2, 0.75, 0.9, 1)]
        for s in (-1, 1):
            w.haut([[p + s * 0.007 * Z for p in reihe] for reihe in g], HELL, "holz", rund=False)
            _aussen(w, 6, s * Z, 3)
        rand = [r[0] for r in g] + [r[2] for r in g[::-1]]
        w.haut([[p - 0.007 * Z, p + 0.007 * Z] for p in rand + rand[:1]], HOLZ, "holz", rund=False)
    elif name in ("teiglinge", "schieberbrot"):
        # Built standing, then laid down upon the blade.
        roh = name == "teiglinge"
        for i in range(3):
            brotlaib(w, np.array([0, 0.008, 1.16 + 0.15 * i]), roh, i)
        d = np.array([[1.0, 0, 0], [0, 0, 1], [0, -1, 0]])
        w.p = [d @ np.asarray(p) for p in w.p]
        w.n = [d @ np.asarray(n) for n in w.n]
    elif name == "laib_roh":
        brotlaib(w, np.zeros(3), True, 1)
        # Lengthwise away from the baker.
        w.p = [np.array([p[2], p[1], p[0]]) for p in w.p]
        w.n = [np.array([p[2], p[1], p[0]]) for p in w.n]
        w.i = [k for i in range(0, len(w.i), 3) for k in (w.i[i], w.i[i + 2], w.i[i + 1])]
    elif name == "teig":
        def flach(p):
            p = np.array(p)
            p[..., 1] = np.where(p[..., 1] < 0, 0.12 * p[..., 1], p[..., 1])
            return p
        w.kissen(0.008 * Y, [0.36, 0.23, 0.27], (240, 222, 184), "glatt", 7, 2.4, flach, None, 0.07)
        for i in range(5):
            # Folds from the last turn.
            x = -0.11 + 0.055 * i
            w.rohr([np.array([x + 0.02 * sin(i), 0.088 - 0.35 * x * x, -0.07]), np.array([x, 0.118 - 1.4 * x * x, 0.0]), np.array([x + 0.015, 0.09 - 0.9 * x * x, 0.075])], [0.006, 0.016, 0.005], (246, 230, 196), "glatt", 6)
    elif name == "salzprise":
        for i in range(26):
            ort = 0.05 * sin(i * 2.7) * X + 0.07 * cos(i * 3.4) * Y + 0.05 * sin(i * 1.3) * Z
            w.brett(ort, [0.0045, 0.0045, 0.0045], (244, 243, 238), "glatt", fase=0.0005, dreh=kipp(Y, i))
    elif name == "kohl_hand":
        w.rohr([-0.035 * Y, 0.02 * Y, 0.05 * Y], [0.014, 0.019, 0.026], (188, 206, 142), "stroh", 8)
        kohlkopf(w, 0.135 * Y, 0.105, 3)
    elif name == "bahre":
        g = [[np.array([x, -0.004 - 0.011 * (1 - (x / 0.34) ** 2), z]) for x in np.linspace(-0.336, 0.336, 7)] for z in np.linspace(-0.962, 0.962, 7)]
        w.haut(g, (181, 156, 114), "leinen", rund=False)
        _aussen(w, 7, Y, 7)
        w.haut([[np.array([x, -0.03, z]) for x in (-0.33, 0.33)] for z in (-0.962, 0.962)], (128, 102, 68), "leinen", rund=False)
        _aussen(w, 2, -Y)
        for s in (-1, 1):
            w.brett(0.962 * s * Z - 0.017 * Y, [0.672, 0.03, 0.014], (166, 138, 96), "leinen")
        # Rolled blanket under the head.
        w.rohr([-0.86 * Z + x * X + 0.028 * Y for x in (-0.23, -0.21, 0, 0.21, 0.23)], [0.03, 0.046, 0.05, 0.046, 0.03], (138, 66, 48), "woll", 10)
        w.haut([[x * X - z * Z + 0.004 * Y + 0.02 * Y * (z > 0.8) for z in (0.62, 0.7, 0.83)] for x in (-0.2, 0, 0.2)], (138, 66, 48), "woll", rund=False)
        _aussen(w, 3, Y, 3)
        for s in (-1, 1):
            x = 0.35 * s * X
            stiel(w, x - 1.322 * Z, x + 1.322 * Z, 0.026, bauch=0.03)
            w.rohr([x + z * Z + 0.0 * Y for z in (-0.95, -0.4, 0.4, 0.95)], 0.0315, (172, 146, 104), "leinen", 10, enden=False)
            for i in range(-1, 3):
                w.reif(x + (i - 0.5) * 0.56 * Z, 0.032, 0.0065, SEIL, n=8, m=3, achse=Z)
            for q in (-1, 1):
                p = x + q * 1.15 * Z
                w.rohr([p - 0.106 * Z, p - 0.05 * Z, p + 0.05 * Z, p + 0.106 * Z], [0.0275, 0.0285, 0.0285, 0.0275], LEDER, "leder", 10)
                for z in (-0.099, 0.097):
                    w.reif(p + z * Z, 0.028, 0.004, SEIL, n=7, m=3, achse=Z)
            stiel(w, -0.365 * X - 0.046 * Y + s * 0.85 * Z, 0.365 * X - 0.046 * Y + s * 0.85 * Z, 0.023)
        for i in range(-3, 4):
            w.brett(0.274 * i * Z - 0.043 * Y, [0.675, 0.022, 0.09], RINDE, wackel=0.003)
    elif name in ("schild", "schild_alt"):
        alt = name == "schild_alt"
        w.rohr([-0.112 * Y, -0.05 * Y, 0.05 * Y, 0.112 * Y], [0.0165, 0.0195, 0.0195, 0.0165], LEDER, "leder", 9)
        for s in (-1, 1):
            w.rohr([s * 0.102 * Y - 0.012 * Z, s * 0.102 * Y + 0.03 * Z, s * 0.108 * Y + 0.072 * Z], [0.013, 0.012, 0.016], EISEN, n=7)
        n = 28

        def kreis(r, z, wenden=False):
            p = [r * (cos(tau * i / n) * X + sin(tau * i / n) * Y) + z * Z for i in range(n)]
            return p[::-1] if wenden else p

        if alt:
            schwarz = (76, 69, 60)
            w.haut([kreis(0.281, 0.068), kreis(0.292, 0.074), kreis(0.292, 0.098), kreis(0.281, 0.104)], (73, 48, 31), "holz", laengs=False)
            w.deckel(kreis(0.283, 0.068, True), (96, 63, 39), "dauben", -Z, 2.2, Y)
            # Single planks, one of them set back and split.
            for i in range(7):
                x0, x1 = (-0.287 + 0.082 * i, -0.287 + 0.082 * i + 0.0795)
                z = 0.115 - 0.004 * (i in (1, 5)) - 0.002 * (i == 3)
                farbe = [(112, 73, 43), (149, 101, 59), (127, 84, 48), (104, 70, 45)][i * 3 % 4]
                rand = []
                for x in np.linspace(max(-0.286, x0), min(0.286, x1), 4):
                    y = np.sqrt(max(0, 0.287**2 - x * x))
                    rand.append((x, y))
                w.haut([[x * X - y * Y + z * Z, x * X + y * Y + z * Z] for x, y in rand], farbe, "holz", rund=False, laengs=False)
                _aussen(w, 4, Z)
            for s in (-1, 1):
                w.brett(0.111 * Z + s * 0.14 * Y, [0.48, 0.038, 0.012], RINDE, wackel=0.002)
                for x in (-0.205, -0.102, 0.067, 0.202):
                    niete(w, 0.117 * Z + s * 0.14 * Y + x * X, Z, 0.011, EISEN)
            for x, y, a in ((0.158, -0.039, 0.2), (-0.088, 0.207, -0.15)):
                p = x * X + y * Y + 0.114 * Z
                w.brett(p, [0.144, 0.059, 0.009], (116, 92, 68), "leder", dreh=kipp(Z, a))
                for s in (-1, 1):
                    niete(w, p + kipp(Z, a) @ (s * 0.052 * X) + 0.004 * Z, Z, 0.008, RINDE)
            w.profil(schwarz, (0.103, 0.077), (0.122, 0.074), (0.158, 0.055), (0.173, 0.022), (0.1735, 0), n=14, stoff="eisen", form=nach_z)
        else:
            w.haut([kreis(0.283, 0.063), kreis(0.295, 0.068), kreis(0.295, 0.1), kreis(0.284, 0.107), kreis(0.268, 0.108)], EISEN, laengs=False)
            w.deckel(kreis(0.284, 0.063, True), HOLZ, "dauben", -Z, 2.2, Y)
            # Quartered paint on boards, blue against ochre, worn at the rim.
            w.deckel(kreis(0.271, 0.109), (46, 92, 102), "dauben", Z, 2.4, Y)
            w.brett(0.111 * Z, [0.54, 0.063, 0.008], (224, 175, 89), "holz", fase=0.002)
            w.brett(0.111 * Z, [0.062, 0.54, 0.009], (224, 175, 89), "holz", fase=0.002)
            w.profil(MESSING, (0.114, 0.093), (0.118, 0.087), (0.121, 0.079), n=18, stoff="stahl", form=nach_z)
            w.profil(EISEN, (0.115, 0.08), (0.13, 0.077), (0.15, 0.062), (0.169, 0.04), (0.179, 0.018), (0.18, 0), n=18, stoff="stahl", form=nach_z)
            for i in range(12):
                a = tau * (i + 0.5) / 12
                niete(w, 0.279 * (cos(a) * X + sin(a) * Y) + 0.107 * Z, Z, 0.0095, MESSING)
    elif name == "laterne":
        w.reif(-0.072 * Y, 0.068, 0.0075, EISEN, n=14, m=5, achse=Z)
        n = 6
        # Peaked iron roof with a vent, six panes, a candle glow.
        w.profil((92, 78, 66), (-0.134, 0.0), (-0.137, 0.028), (-0.15, 0.03), (-0.153, 0.04), (-0.196, 0.121), (-0.203, 0.118), n=12, stoff="eisen")
        w.deckel([-0.2 * Y + 0.117 * (cos(tau * i / 12) * X + sin(tau * i / 12) * Z) for i in range(12)], DUNKEL, "eisen", -Y)
        w.profil((255, 199, 92), (-0.392, 0.088), (-0.3, 0.09), (-0.2, 0.088), n=n, stoff="licht")
        w.stab(-0.414 * Y, -0.388 * Y, 0.108, (92, 78, 66), 0.104, 12, stoff="eisen")
        for i in range(n):
            p = 0.095 * (cos(tau * i / n) * X - sin(tau * i / n) * Z)
            w.stab(p - 0.198 * Y, p - 0.392 * Y, 0.0085, (92, 78, 66), n=6, schnitt=False, stoff="eisen")
        for h in (0.262, 0.325):
            w.band(-h * Y, 0.0945, 0.008, MESSING, n=n, dick=0.002)
    elif name == "koecher":
        w.profil(LEDER, (-0.302, 0.03), (-0.294, 0.052), (-0.26, 0.061), (-0.05, 0.073), (0.12, 0.084), (0.207, 0.09), n=14, stoff="leder", um=2)
        w.deckel([-0.302 * Y + 0.03 * (cos(a) * X + sin(a) * Z) for a in np.linspace(0, tau, 14, False)], RINDE, "leder", -Y)
        w.profil(DUNKEL, (0.12, 0.05), (0.207, 0.086), n=14, stoff="leder", innen=True)
        w.reif(0.207 * Y, 0.0885, 0.0055, HELL, "leder", n=14)
        for h, r in ((-0.262, 0.0625), (0.13, 0.0865)):
            w.band(h * Y, r, 0.026, (158, 104, 58), r + 0.0015, "leder", 14)
        w.rohr([0.13 * Y + 0.09 * Z, 0.02 * Y + 0.1 * Z, -0.14 * Y + 0.092 * Z, -0.25 * Y + 0.064 * Z], 0.007, (158, 104, 58), "leder", 5)
        for i in range(7):
            p = 0.05 * (cos(i * 2.39) * X + sin(i * 2.39) * Z) * (0.4 if i == 6 else 1)
            q = p * 1.5 + (0.374 + 0.023 * cos(i * 4)) * Y
            w.stab(p + 0.15 * Y, q, 0.0048, HELL, n=5, schnitt=False, stoff="holz")
            befiedern(w, q, eins(p + 0.15 * Y - q), 0.088, [(176, 62, 38), (220, 206, 176), (86, 74, 62)][i % 3], 0.02)
    elif name == "horn":
        def ort(u):
            return 0.34 * (sin(u) * Y + (1 - cos(u)) * Z)

        t = np.linspace(-0.55, 0.885, 14)
        a = (t + 0.55) / 1.435
        dunkel = np.clip((a - 0.72) / 0.28, 0, 1)[:, None]
        w.haut(rohrringe([ort(q) for q in t], 0.013 + 0.064 * a**1.9, 12), (1 - dunkel) * np.array([222, 192, 138]) + dunkel * np.array([92, 62, 41]), "glatt")
        w.haut(rohrringe([ort(q) for q in (0.885, 0.86, 0.7)], [0.077, 0.069, 0.045], 12), DUNKEL, "glatt", innen=True)
        w.deckel(rohrringe([ort(0.7), ort(0.72)], 0.045, 12)[0], DUNKEL, "glatt", ort(0.72) - ort(0.7))
        w.reif(ort(0.88), 0.0765, 0.005, MESSING, n=14, achse=ort(0.89) - ort(0.87))
        w.rohr([ort(-0.56), ort(-0.53), ort(-0.5), ort(-0.44)], [0.013, 0.0185, 0.017, 0.0165], MESSING, n=9)
        for u, r in ((0.02, 0.0255), (0.5, 0.048)):
            w.reif(ort(u), r, 0.005, LEDER, "leder", n=12, achse=ort(u + 0.01) - ort(u))
        w.rohr([ort(0.02) + 0.028 * Z, 0.1 * Z + 0.05 * Y, 0.13 * Z + 0.12 * Y, ort(0.5) + 0.05 * Z], 0.0045, LEDER, "leder", 5)
    elif name == "floete":
        w.rohr([-0.112 * Y, -0.106 * Y, 0.1 * Y, 0.3 * Y, 0.321 * Y], [0.014, 0.0165, 0.0195, 0.0225, 0.0225], (170, 108, 56), "holz", 12)
        for h, r in ((-0.1, 0.0172), (0.085, 0.0202), (0.299, 0.0233)):
            w.reif((h + 0.006) * Y, r - 0.001, 0.0035, MESSING, n=12, hoch=0.0075)
        for h in LOECHER:
            r = 0.0165 + (h + 0.106) * 0.0147
            w.stab(h * Y + (r - 0.004) * Z, h * Y + (r + 0.0008) * Z, 0.0055, DUNKEL, n=8, stoff="glatt")
        w.rohr([0.315 * Y, 0.325 * Y, 0.344 * Y], [0.0235, 0.022, 0.009], HELL, "holz", 10)
        w.brett(0.283 * Y + 0.0215 * Z, [0.011, 0.012, 0.004], DUNKEL, "glatt")
    elif name == "laib":
        laib(w, 0.03 * Y, [0.226, 0.152, 0.154], schnitte=3, farbe=(196, 116, 46), n=6)
    elif name == "apfel":
        def form(p):
            p = np.array(p)
            r = np.hypot(p[..., 0], p[..., 2]) / 0.054
            p[..., 1] -= np.where(p[..., 1] > 0, 0.016, -0.008) * np.exp(-((r / 0.35) ** 2))
            return p

        def rot(k):
            return 1 + 0.35 * k[..., 1]

        w.rund(0.051 * Y, [0.054, 0.05, 0.052], (186, 50, 30), 14, "glatt", form=form, licht=rot, m=9)
        w.rohr([0.08 * Y, 0.1 * Y + 0.001 * X, 0.117 * Y + 0.007 * X], [0.0028, 0.0025, 0.0035], RINDE, "holz", 5)
        w.haut([[0.1 * Y - x * X + b * z * Z + (0.034 * sin(1.8 * x / 0.05) + 0.006 * abs(z)) * Y for z in (-1, 0, 1)] for x, b in ((0, 0.002), (0.017, 0.013), (0.034, 0.012), (0.05, 0.001))], (84, 122, 45), "kohl", rund=False, uv=np.array([[(u, v) for v in (0.1, 0.5, 0.9)] for u in (0, 0.33, 0.66, 1)]))
    elif name.startswith("ball_"):
        # Leather gores sewn with a pale seam.
        farbe = {"ball_rot": (196, 54, 36), "ball_blau": (44, 108, 156), "ball_gelb": (224, 160, 46)}[name]
        farben = np.empty((10, 16, 3))
        farben[:] = farbe
        farben[:, [i for i in range(16) if i % 4 < 2]] = (232, 214, 172)
        b = np.linspace(-pi / 2, pi / 2, 10)
        a = np.array([tau * (i // 2 + 0.46 * (2 * (i % 2) - 1) + 0.5) / 8 for i in range(16)])
        w.haut([[0.055 * np.array([cos(q) * cos(e), sin(e), -sin(q) * cos(e)]) for q in a] for e in b], farben, "leder")
        for e in (-1, 1):
            w.rund(0.0535 * e * Y, [0.011, 0.0035, 0.011], farbe, 8, "leder", m=4)
    elif name == "laute":
        bauch = -0.108 * X - 0.044 * Y - 0.222 * Z
        hals = np.array([0.389, 0.622, 0.045])
        laengs = eins(hals - 0.045 * Z)
        breit = eins(np.cross(laengs, Z))

        def umriss(t):
            """Half width of the pear along the neck, -1 tail to 1 neck."""
            return 0.166 * np.sqrt(max(0.0, 1 - t * t)) * (1 - 0.28 * t - 0.12 * t * t)

        decke, korpus, farben = [], [], []
        ts = np.sin(np.linspace(-pi / 2, pi / 2, 11))
        for j, t in enumerate(ts):
            m = bauch + 0.205 * t * laengs + 0.012 * laengs
            r = max(umriss(t), 0.003)
            korpus.append([m + breit * r * cos(a) + (0.012 + 0.092 * (r / 0.166) * sin(a)) * Z - 0.074 * Z for a in np.linspace(0, pi, 10)])
            decke.append([m + breit * r * q - 0.0745 * Z for q in (-1, -0.5, 0, 0.5, 1)])
            farben.append([[(118, 66, 36), (168, 104, 54)][(i // 2) % 2] for i in range(10)])
        w.haut(korpus, np.array(farben), "holz", rund=False)
        _aussen(w, 11, Z, 10)
        w.haut([[a, a + 0.013 * Z] for a in [d[0] for d in decke] + [d[-1] for d in decke[::-1]]], RINDE, "holz", rund=False)
        w.haut(decke, (226, 178, 110), "holz", rund=False)
        _aussen(w, 11, -Z, 5)
        w.reif(bauch + 0.05 * laengs - 0.0755 * Z, 0.04, 0.004, RINDE, "seil", n=16, achse=Z)
        w.deckel([bauch + 0.05 * laengs - 0.0765 * Z + 0.038 * (cos(a) * X + sin(a) * Y) for a in np.linspace(0, tau, 16, False)][::-1], DUNKEL, "geflecht", -Z, 14)
        w.brett(bauch - 0.12 * laengs - 0.08 * Z, [0.09, 0.014, 0.009], RINDE, dreh=np.stack([breit, laengs, np.cross(breit, laengs)], 1))
        w.rohr([bauch + 0.2 * hals - 0.05 * Z, bauch + 0.35 * hals - 0.05 * Z, bauch + 0.97 * hals - 0.045 * Z], [0.036, 0.027, 0.021], HOLZ, n=9)
        kopf = bauch + hals - 0.045 * Z
        # The peg box bends back from the nut.
        knick = eins(0.45 * laengs + 0.9 * Z)
        dreh = np.stack([breit, np.cross(knick, breit), knick], 1)
        w.brett(kopf - 0.012 * laengs + 0.055 * knick, [0.044, 0.026, 0.13], RINDE, dreh=dreh)
        w.brett(kopf - 0.006 * laengs - 0.021 * Z, [0.043, 0.008, 0.008], (236, 226, 200), "glatt", dreh=np.stack([breit, laengs, np.cross(breit, laengs)], 1))
        for i in range(-2, 3):
            p = bauch - 0.12 * laengs + i * 0.0085 * breit - 0.086 * Z
            w.rohr([p, kopf - 0.026 * Z + i * 0.005 * breit], 0.0012, (232, 214, 170), "glatt", 3, enden=False)
            q = kopf + (0.05 + i * 0.021) * knick
            w.stab(q - 0.045 * breit, q + 0.045 * breit, 0.0042, HELL, n=5)
    elif name == "badertasche":
        tasche = 0.185 * X - 0.108 * Y - 0.107 * Z
        w.kissen(tasche - 0.006 * Y, [0.158, 0.22, 0.318], LEDER, "leder", 6, 4.2, beule=0.03)
        # Flap folds over the front.
        g = []
        for t, (x, y) in enumerate(((-0.07, 0.093), (-0.02, 0.112), (0.05, 0.112), (0.084, 0.094), (0.092, 0.05), (0.09, -0.014))):
            breit = 0.158 - 0.012 * max(0, t - 3)
            g.append([tasche + x * X + (y - 0.012 * (z / 0.16) ** 4) * Y + z * Z for z in np.linspace(-breit, breit, 5)])
        w.haut(g, (139, 86, 48), "leder", rund=False)
        _aussen(w, 6, X + Y, 5)
        for z in (-0.089, 0.089):
            w.brett(tasche + 0.094 * X + 0.012 * Y + z * Z, [0.008, 0.15, 0.027], (92, 54, 32), "leder")
            p = tasche + 0.1 * X - 0.03 * Y + z * Z
            for a, b in ((0.016 * Y, 0.034 * Z), (-0.016 * Y, 0.034 * Z)):
                w.stab(p + a - b / 2, p + a + b / 2, 0.0036, MESSING, n=6)
                w.stab(p - 0.016 * Y + np.sign(a[1]) * b / 2, p + 0.016 * Y + np.sign(a[1]) * b / 2, 0.0036, MESSING, n=6)
        w.rohr([tasche + 0.09 * Y - 0.13 * Z, tasche + 0.16 * Y - 0.1 * Z - 0.03 * X, tasche + 0.16 * Y + 0.1 * Z - 0.03 * X, tasche + 0.09 * Y + 0.13 * Z], 0.0085, (92, 54, 32), "leder", 7)
        # Phial of dubious medicine.
        f = tasche + 0.03 * X
        w.profil((86, 146, 132), (0.09, 0.014), (0.098, 0.026), (0.135, 0.027), (0.15, 0.013), (0.17, 0.0115), (0.174, 0.015), n=10, stoff="glatt", mitte=f)
        w.stab(f + 0.169 * Y, f + 0.187 * Y, 0.0105, HELL, 0.012, 8)
    elif name in ("pilgerstab", "hirtenstab"):
        p = -0.63 * Y
        stab = 1.6 * Y
        t = np.linspace(0, 1, 9)
        w.rohr([p + q * stab + X * 0.007 * sin(q * 9) for q in t], 0.0165 + 0.004 * t, (138, 88, 46), "holz", 9)
        if name == "hirtenstab":
            # Bent over steam, wide enough for a sheep's hind leg.
            q = np.linspace(0, 1, 12)
            w.rohr([p + stab + 0.075 * (1 - cos(4.1 * v)) * Z + 0.085 * sin(4.1 * v) * Y for v in q], 0.0205 - 0.006 * q, (138, 88, 46), "holz", 9)
            w.rohr([p, p + 0.07 * Y], [0.012, 0.0185], EISEN, n=8)
            w.reif(p + 0.9 * stab, 0.0215, 0.005, LEDER, "leder", n=10, achse=Y)
            return
        w.rund(p + stab, [0.036, 0.042, 0.036], RINDE, 10, "holz", beule=0.08)
        e = eins(stab)
        w.rohr([p, p + 0.07 * e], [0.012, 0.0185], EISEN, n=8)
        for q in (0.87, 0.895):
            w.reif(p + q * stab, 0.0205, 0.005, LEDER, "leder", n=10, achse=e)
        a = p + 0.88 * stab
        b = a - 0.207 * Y + 0.075 * Z
        w.rohr([a, a - 0.09 * Y + 0.055 * Z, b + 0.06 * Y], 0.0045, SEIL, n=5)
        # Gourd bottle and the shell of the pilgrim.
        w.profil((206, 138, 58), (-0.07, 0.012), (-0.064, 0.036), (-0.032, 0.058), (0.006, 0.05), (0.034, 0.027), (0.05, 0.03), (0.066, 0.025), (0.078, 0.012), n=11, stoff="glatt", mitte=b)
        w.stab(b + 0.074 * Y, b + 0.092 * Y, 0.011, HELL, 0.009, 7)
    elif name == "pilgertasche":
        tasche = 0.2 * X - 0.12 * Y + 0.02 * Z
        w.kissen(tasche, [0.085, 0.19, 0.21], (150, 104, 62), "leder", 6, 4.2, beule=0.05)
        g = []
        for x, y in ((-0.03, 0.08), (0.0, 0.1), (0.035, 0.092), (0.05, 0.06), (0.052, 0.0), (0.05, -0.04)):
            g.append([tasche + x * X + (y - 0.05 * (z / 0.11) ** 2 * (y < 0.02)) * Y + z * Z for z in np.linspace(-0.107, 0.107, 5)])
        w.haut(g, LEDER, "leder", rund=False)
        _aussen(w, 6, X + Y, 5)
        w.rohr([tasche + 0.085 * Y - 0.09 * Z, tasche + 0.17 * Y - 0.06 * Z - 0.04 * X, tasche + 0.17 * Y + 0.06 * Z - 0.04 * X, tasche + 0.085 * Y + 0.09 * Z], 0.008, (92, 54, 32), "leder", 7)
        # The shell of the pilgrim on the flap.
        m = tasche + 0.057 * X - 0.026 * Y
        faecher = [[m, *[m + r * (cos(q) * Z * 0.95 + sin(q) * Y) + (0.014 * sin(pi * r / 0.05) + 0.003 * (i % 2)) * X for r in (0.024, 0.047)]] for i, q in enumerate(np.linspace(0.2, pi - 0.2, 9))]
        w.haut(faecher, (236, 222, 194), "glatt", rund=False)
        _aussen(w, 9, X, 3)
    elif name == "fiedel":
        holz, rand = (150, 78, 38), (96, 48, 26)
        # Half width along the body, with a waist for the bow.
        ts = np.linspace(-0.475, -0.125, 13)

        def breit(y):
            u = (y + 0.3) / 0.175
            return max(0.0, 1 - u**4) ** 0.5 * (0.088 - 0.014 * u - 0.03 * np.exp(-((u - 0.05) / 0.3) ** 2)) + 0.004

        links = [np.array([-breit(y), y, 0]) for y in ts]
        rundum = links + [np.array([breit(y), y, 0]) for y in ts[::-1]]
        w.haut([[q + z * Z for q in rundum] for z in (-0.021, 0.021)], holz, "holz")
        for z, farbe in ((0.0215, (206, 140, 74)), (-0.0215, holz)):
            w.haut([[np.array([breit(y) * q, y, z + np.sign(z) * 0.009 * (1 - q * q)]) for q in (-1, -0.5, 0, 0.5, 1)] for y in ts], farbe, "holz", rund=False)
            _aussen(w, 13, np.sign(z) * Z, 5)
        for z in (-0.0215, 0.0215):
            w.rohr([q + z * Z for q in rundum], 0.0032, rand, "holz", 5, zu=True)
        # Neck, board, peg box and the scroll.
        w.rohr([-0.13 * Y, 0.0 * Y, 0.1 * Y], [0.018, 0.0155, 0.0145], HOLZ, n=9)
        w.brett(-0.06 * Y + 0.0215 * Z, [0.03, 0.33, 0.008], DUNKEL, "holz")
        w.brett(0.145 * Y - 0.006 * Z, [0.032, 0.1, 0.03], rand, "holz")
        w.rund(0.2 * Y - 0.008 * Z, [0.017, 0.02, 0.024], rand, 10, "holz")
        w.brett(-0.3 * Y + 0.0385 * Z, [0.05, 0.006, 0.022], HELL, "holz")
        w.keil([viereck(y * Y + 0.036 * Z, b * X, 0.004 * Z) for y, b in ((-0.45, 0.012), (-0.36, 0.02))], DUNKEL)
        for i in range(4):
            x = (i - 1.5) * 0.009
            w.rohr([-0.37 * Y + x * X + 0.041 * Z, -0.3 * Y + x * X + 0.0505 * Z, 0.105 * Y + x * 0.6 * X + 0.027 * Z], 0.0011, (232, 214, 170), "glatt", 3, enden=False)
            w.stab((0.115 + 0.022 * i) * Y - 0.036 * X * (-1) ** i, (0.115 + 0.022 * i) * Y + 0.0 * X, 0.005, HELL, 0.0035, 6)
        for s in (-1, 1):
            w.rohr([s * 0.04 * X - 0.335 * Y + 0.0285 * Z, s * 0.034 * X - 0.3 * Y + 0.0295 * Z, s * 0.04 * X - 0.265 * Y + 0.0285 * Z], 0.0025, DUNKEL, "glatt", 4)
    elif name == "fiedelbogen":
        # Bent like the bow of a hunter, as they were then.
        w.rohr([-0.06 * Y - 0.02 * X, 0.02 * Y - 0.026 * X, 0.2 * Y - 0.05 * X, 0.4 * Y - 0.044 * X, 0.57 * Y - 0.004 * X], [0.0085, 0.0085, 0.0065, 0.0055, 0.0045], HOLZ, "holz", 7)
        w.brett(0.055 * Y - 0.012 * X, [0.026, 0.03, 0.012], DUNKEL, "holz")
        w.brett(0.31 * Y, [0.0022, 0.51, 0.009], (238, 232, 214), "glatt")
    elif name == "saegestamm":
        n = 18
        g = []
        for x in np.linspace(-1.22, 1.22, 7):
            a = np.array([tau * i / n for i in range(n)])
            v = np.stack([np.full(n, x * 0.8), np.cos(a), np.sin(a)], 1)
            # Smooth above and below, where the cut lies on it.
            r = 0.121 * (1 + 0.045 * rauschen(v * 2, 8.0) * np.clip(4 * np.abs(np.sin(a)) - 0.6, 0, 1))
            g.append(x * X + r[:, None] * (np.cos(a)[:, None] * Y + np.sin(a)[:, None] * Z))
        w.haut(g, (112, 76, 51), "rinde", um=3)
        for s, ring in ((-1, g[0][::-1]), (1, g[-1])):
            w.haut([ring, ring * [1, 0.93, 0.93] + s * 0.004 * X], (88, 58, 39), "rinde")
            w.deckel(ring * [1, 0.935, 0.935] + s * 0.0045 * X, (222, 176, 112), "schnitt", s * X)
    elif name == "saegefuge":
        # Dark in the middle, fresh wood where the teeth have torn the bark: above, below and down the end.
        for z0, z1, farbe in ((-0.011, -0.0035, HELL), (-0.0035, 0.0035, (34, 22, 15)), (0.0035, 0.011, HELL)):
            for y in (0.1235, -0.1235):
                ecken = [y * Y + z0 * Z, y * Y + z1 * Z, X + y * Y + z1 * Z, X + y * Y + z0 * Z]
                w.flaeche(ecken if y > 0 else ecken[::-1], farbe, stoff="holz")
        w.flaeche([y * Y + z * Z for y, z in ((-0.1235, 0.0035), (0.1235, 0.0035), (0.1235, -0.0035), (-0.1235, -0.0035))], (34, 22, 15), stoff="holz")
    elif name == "klobsaege":
        m = 0.17
        stiel(w, -0.07 * Y, 0.41 * Y, 0.0175)
        for x in (0.0, 0.985):
            w.brett(x * X + m * Y + (0.245 if x == 0 else 0.28) * Z, [0.046, 0.042, 0.55 if x == 0 else 0.48], HELL, "holz", fase=0.006)
        for z in (0.08, 0.48):
            w.brett(0.4925 * X + m * Y + z * Z, [1.03, 0.032, 0.036], HELL, "holz", fase=0.005)
        # The blade between two irons, the upper one drawn tight with a wedge.
        blatt = m * Y + 0.28 * Z
        w.brett(0.49 * X + blatt, [0.9, 0.11, 0.0035], STAHL, "stahl", fase=0.001)
        for i in range(30):
            a = (0.045 + 0.03 * i) * X + blatt - 0.054 * Y
            w.flaeche([a, a + 0.03 * X, a + 0.024 * X - 0.016 * Y], EISEN, stoff="stahl")
        for x in (0.012, 0.965):
            w.brett(x * X + blatt, [0.08, 0.05, 0.013], EISEN, "eisen", fase=0.002)
        w.brett(-0.036 * X + blatt, [0.024, 0.13, 0.02], HOLZ, "holz", fase=0.003)
    elif name.startswith("scheit_"):
        s = 1 if name == "scheit_links" else -1
        n = 11
        rand = np.array([0.105 * (s * sin(i * pi / (n - 1)) * X + cos(i * pi / (n - 1)) * Z) for i in range(n)])
        rand *= (1 + 0.04 * np.sin(np.arange(n) * 1.7))[:, None]
        w.haut([rand, rand + 0.11 * Y, rand + 0.22 * Y], (112, 76, 51), "rinde", rund=False)
        _aussen(w, 3, s * X, n)
        hell = (226, 178, 112)
        halb = np.stack([0.5 + rand[:, 0] * 4.36, 0.5 + rand[:, 2] * 4.36], 1)
        for y, r in ((0, -Y), (0.22, Y)):
            k = w.ecken(rand + y * Y, r, hell, halb, "schnitt")
            for i in range(2, n):
                w.i.extend([k, k + i - 1, k + i])
        # Torn fibres across the split.
        w.haut([[z * Z + y * Y - s * X * (0.004 * sin(z * 90 + y * 30) if abs(z) < 0.1 else 0) for y in (0, 0.07, 0.15, 0.22)] for z in np.linspace(-0.105, 0.105, 9)], hell, "holz", rund=False, laengs=False)
        _aussen(w, 9, -s * X, 4)
    elif name == "glut" or name == "roheisen":
        heiss = name == "glut"
        w.brett(-0.112 * X, [0.27, 0.031, 0.056], (252, 103, 23) if heiss else (96, 92, 90), "eisen", fase=0.007, wackel=0.002)
        w.brett(-0.207 * X, [0.045, 0.032, 0.046], (255, 217, 116) if heiss else (104, 98, 94), "eisen")
    elif name == "glut_2":
        w.keil([viereck(x * X, b * Z, h * Y) for x, b, h in ((0.02, 0.026, 0.015), (-0.12, 0.03, 0.014), (-0.24, 0.034, 0.011), (-0.36, 0.03, 0.007))], (252, 112, 26), "eisen")
        w.brett(-0.27 * X, [0.07, 0.022, 0.05], (255, 205, 104), "eisen", fase=0.006)
    elif name in ("glut_3", "beil_roh"):
        # The eye by the jaws, the bit drawn out.
        c = (252, 116, 28) if name == "glut_3" else (88, 86, 88)
        w.keil([viereck(x * X, b * Z, h * Y) for x, b, h in ((0.02, 0.03, 0.022), (-0.07, 0.032, 0.022), (-0.13, 0.036, 0.013), (-0.2, 0.06, 0.007), (-0.25, 0.084, 0.0025))], c, "eisen")
        w.stab(-0.03 * X - 0.024 * Y, -0.03 * X + 0.024 * Y, 0.014, (60, 24, 14) if name == "glut_3" else (34, 32, 32), n=8)
    elif name in ("glut_4", "klinge_roh"):
        c = (252, 116, 28) if name == "glut_4" else (112, 114, 118)
        w.keil([viereck(x * X, b * Z, h * Y) for x, b, h in ((0.03, 0.011, 0.008), (-0.06, 0.012, 0.008), (-0.08, 0.026, 0.006), (-0.44, 0.022, 0.0045), (-0.54, 0.002, 0.002))], c, "eisen")
    elif name == "spitzhacke":
        stiel(w, -0.115 * Y, 0.75 * Y, 0.02, 0.0185)
        weg = [(-0.2, 0.655), (-0.12, 0.69), (-0.04, 0.705), (0.04, 0.705), (0.13, 0.7), (0.22, 0.675), (0.285, 0.645)]
        dick = [(0.03, 0.005), (0.026, 0.013), (0.024, 0.022), (0.024, 0.022), (0.017, 0.017), (0.011, 0.012), (0.002, 0.003)]
        w.keil([viereck(y * Y + z * Z, a * X, b * Y) for (z, y), (a, b) in zip(weg, dick)], EISEN)
        w.rohr([0.665 * Y, 0.7 * Y, 0.74 * Y], [0.026, 0.03, 0.026], EISEN, n=10)
    elif name == "kelle":
        stiel(w, -0.24 * Y + 0.062 * Z, 0.2 * Y, 0.0125, 0.0145)
        w.profil(HOLZ, (-0.35, 0.05), (-0.345, 0.066), (-0.29, 0.076), (-0.23, 0.074), n=14, stoff="dauben", um=3)
        innen = w.profil((104, 70, 40), (-0.33, 0.06), (-0.23, 0.066), n=14, stoff="dauben", um=3, innen=True)
        w.deckel(innen[0][::-1], (206, 132, 44), "glatt", Y, 3)
        w.reif(-0.23 * Y, 0.07, 0.006, HELL, "holz", n=14, m=4)
        w.band(-0.32 * Y, 0.0735, 0.014, EISEN, 0.076, n=14)
        w.deckel([-0.255 * Y + 0.067 * (cos(q) * X + sin(q) * Z) for q in np.linspace(0, tau, 14, False)], (232, 196, 120), "glatt", Y, 3)
    elif name == "bierstrahl":
        w.rohr([0 * Y, -0.02 * Y - 0.012 * X, -0.07 * Y - 0.018 * X, -0.15 * Y - 0.02 * X], [0.016, 0.013, 0.01, 0.008], (222, 146, 48), "glatt", 7)
    elif name == "trichter":
        w.profil((166, 116, 62), (-0.05, 0.018), (0.03, 0.02), (0.05, 0.03), (0.15, 0.115), (0.158, 0.118), n=16, stoff="holz", um=4)
        w.profil((108, 74, 42), (0.04, 0.02), (0.158, 0.11), n=16, stoff="holz", um=4, innen=True)
        w.reif(0.157 * Y, 0.114, 0.007, HELL, "holz", n=16, m=4)
    elif name == "maische":
        def schaum(g):
            g = np.array(g)
            g[..., 1] += 0.018 * rauschen(g * 9, 3) + 0.006 * rauschen(g * 30, 5)
            return g
        w.profil((166, 116, 58), (-0.01, 0.362), (0.004, 0.355), (0.01, 0.3), (0.012, 0.24), (0.013, 0.18), (0.014, 0.12), (0.015, 0.06), (0.016, 0), n=26, stoff="erde", form=schaum)
        # Froth gathers in small islands and along the staves.
        for i in range(54):
            insel = i % 4
            if insel == 3:
                a, q = i * 2.4, 0.325 - 0.02 * abs(sin(i * 1.3))
            else:
                a, q = insel * 2.2 + 0.5 + 0.55 * sin(i * 1.7), 0.15 + 0.05 * insel + 0.05 * sin(i * 2.9)
            r = 0.013 + 0.009 * abs(sin(i * 3.1))
            w.rund(q * (cos(a) * X + sin(a) * Z) + 0.014 * Y, [r, 0.007, r * 0.9], (212, 178, 122) if i % 3 else (194, 156, 98), 7, "glatt", m=4)
    elif name == "tablett":
        # The landlady's board: a rim to hold it by and full mugs.
        w.brett(0.2 * Y, [0.4, 0.022, 0.27], HELL)
        for s in (-1, 1):
            w.brett(0.206 * s * X + 0.222 * Y, [0.022, 0.05, 0.27], HOLZ)
            w.brett(0.136 * s * Z + 0.216 * Y, [0.4, 0.034, 0.014], HOLZ)
        for i, (x, z) in enumerate(((-0.115, -0.055), (0.0, 0.05), (0.115, -0.05), (-0.1, 0.075), (0.1, 0.075))):
            p = x * X + z * Z + 0.211 * Y
            ton = [(164, 88, 48), (148, 78, 44), (176, 100, 56)][i % 3]
            w.profil(ton, (0.0, 0.037), (0.03, 0.045), (0.085, 0.04), (0.105, 0.044), n=10, stoff="glatt", mitte=p, laengs=False)
            w.rund(p + 0.104 * Y, [0.04, 0.02, 0.04], (240, 226, 190), 10, "vlies", beule=0.12, m=4)
            v = cos(i * 2.1) * X + sin(i * 2.1) * Z
            w.rohr([p + 0.04 * v + 0.085 * Y, p + 0.068 * v + 0.075 * Y, p + 0.068 * v + 0.035 * Y, p + 0.042 * v + 0.025 * Y], 0.007, ton, "glatt", 5)
    elif name == "erzkorb":
        flechtkorb(w, 0 * Y, 0.15, 0.213, 0.24, (134, 96, 60), boden=0.72, n=16)
        for i in range(13):
            q = 0.15 * np.sqrt((i + 0.5) / 13)
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            w.brocken(q * v + (0.275 - 1.8 * q * q) * Y, [0.105 - 0.02 * sin(i), 0.085, 0.09], [(96, 88, 84), (124, 84, 62), (78, 74, 76)][i % 3], "stein", 90 + i, 10)
    elif name in ("balgdeckel", "balgleder"):
        # Pear-shaped, the narrow end at the nozzle.
        umriss = [(0.0, 0.07), (0.12, 0.1), (0.35, 0.24), (0.62, 0.36), (0.88, 0.38), (1.06, 0.29), (1.15, 0.12)]
        rand = [np.array([x, 0, z]) for x, z in umriss] + [np.array([x, 0, -z]) for x, z in umriss[::-1]]
        if name == "balgdeckel":
            unten, oben = list(rand), [p + 0.036 * Y for p in rand]
            w.haut([unten + unten[:1], oben + oben[:1]], HOLZ, "holz", rund=False)
            w.deckel(oben[::-1], HELL, "holz", Y, 2, X)
            w.deckel(unten, HOLZ, "holz", -Y, 2, X)
            for x, z in ((0.3, 0), (0.85, 0)):
                w.brett(x * X + 0.05 * Y, [0.06, 0.03, 0.4 if x < 0.5 else 0.68], RINDE)
            w.reif(1.08 * X + 0.06 * Y, 0.035, 0.007, EISEN, achse=Z, n=10, m=4)
        else:
            g = []
            for k in range(7):
                h = k / 6
                falte = -0.045 if k % 2 else 0.0
                ring = []
                for p in rand + rand[:1]:
                    laenge = np.hypot(p[0] - 0.5, p[2]) + 1e-6
                    raus = np.array([p[0] - 0.5, 0, p[2]]) / laenge
                    ring.append(p + falte * raus * min(1, p[0] * 3) + h * (p[0] / 1.15) * Y)
                g.append(ring)
            w.haut(g, [LEDER if k % 2 == 0 else DUNKEL for k in range(7)], "leder" , rund=False)
    elif name == "balgstange":
        stiel(w, -0.94 * X, 0.94 * X, 0.034, 0.042, RINDE)
        for x in (-0.92, 0.92):
            w.reif(x * X, 0.044, 0.01, SEIL, "seil", achse=X, n=10, m=4)
        w.reif(0 * X, 0.045, 0.012, EISEN, achse=X, n=10, m=4)
    elif name == "balggriff":
        w.rohr([0.0 * Y, 0.2 * Y, 0.62 * Y], 0.009, SEIL, "seil", 6)
        w.rohr([-0.085 * X, -0.06 * X, 0.06 * X, 0.085 * X], [0.013, 0.017, 0.017, 0.013], HOLZ, n=9)
    elif name == "erde":
        for i in range(7):
            w.rund(X * 0.045 * sin(i * 2) + Y * 0.065 * cos(i * 2) + Z * 0.009 * sin(i * 3), [0.05, 0.056, 0.036], (92 + i * 4, 58 + i * 3, 32), 8, "erde", beule=0.16)
        for i in range(5):
            a = X * 0.05 * cos(i * 2.2) + Y * 0.08 * sin(i * 2.2) + 0.02 * Z
            w.rohr([a, a + 0.03 * Z + 0.012 * X, a + 0.045 * Z + 0.03 * X * sin(i)], [0.004, 0.003, 0.001], (112, 142, 58), "stroh", 3)
    elif name == "saat":
        for i in range(24):
            ort = 0.198 * sin(i * 2.7) * X + 0.095 * cos(i * 3.4) * Y + 0.224 * sin(i * 1.3) * Z
            d = X * cos(i) + Z * sin(i)
            w.rohr([ort, ort + 0.011 * d, ort + 0.024 * d], [0.002, 0.0062, 0.001], (246, 206, 100), "glatt", 5, enden=False)
    elif name == "setzling":
        # A thin stem in a small heap of dug earth, a few whorls of leaves.
        w.rohr([-0.06 * Y, 0.2 * Y + 0.008 * X, 0.52 * Y - 0.006 * X, 0.74 * Y], [0.013, 0.011, 0.008, 0.003], RINDE, "holz", 6)
        for i in range(17):
            h = 0.17 + 0.034 * i
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            u = np.cross(Y, v)
            lang = 0.2 * (1.12 - h) + 0.02 * sin(i * 1.7)
            g = [[(h + 0.42 * q * lang - 0.5 * q * q * lang) * Y + (0.006 + q * lang) * v + z * b * u for z in (-1, 0, 1)] for q, b in ((0, 0.004), (0.35, 0.026), (0.72, 0.022), (1.0, 0.002))]
            w.haut(g, (66 + i * 4, 118 + i * 4, 44), "kohl", rund=False, uv=np.array([[(a, b) for b in (0.1, 0.5, 0.9)] for a in (0, 0.33, 0.66, 1)]))
        for i in range(9):
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            w.brocken((0.05 + 0.018 * i) * v + 0.02 * Y, [0.05, 0.03, 0.045], [(92, 66, 44), (108, 78, 52)][i % 2], "erde", 210 + i, 8)
    elif name == "kraut":
        w.rohr([-0.079 * Y, 0.0 * Y, 0.108 * Y + 0.004 * X], [0.009, 0.0075, 0.004], (124, 142, 62), "stroh", 6)
        for i in range(8):
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            u = np.cross(Y, v)
            lang = 0.75 + 0.3 * sin(i * 1.8)
            weg = [(0.02, 0.0), (0.085, 0.03), (0.13, 0.066), (0.118, 0.112)]
            g = [[(y * lang + 0.012 * abs(z)) * Y + r * v + z * b * u for z in (-1, 0, 1)] for (y, r), b in zip(weg, (0.004, 0.024, 0.026, 0.002))]
            w.haut(g, (88 + i * 6, 134 + i * 6, 48), "kohl", rund=False, uv=np.array([[(a, b) for b in (0.1, 0.5, 0.9)] for a in (0, 0.33, 0.66, 1)]))
        for i in range(7):
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            w.rohr([-0.06 * Y, -0.086 * Y + 0.012 * v, -0.112 * Y + 0.03 * v + 0.006 * sin(i * 5) * X], [0.004, 0.0028, 0.0008], (206, 176, 124), "glatt", 4, enden=False)
        w.rund(-0.066 * Y, [0.026, 0.021, 0.027], (92, 60, 34), 8, "erde", beule=0.2)
    elif name == "garbe":
        # A loose handful, not tied until the whole swath is cut. The
        # stalks bend together under the weight of the ears (+X is down
        # once the reaper has laid them on the stubble).
        for i in range(26):
            v = (cos(i * 2.4) * X + sin(i * 2.4) * Z) * ((i + 0.5) / 26) ** 0.5
            unten = 0.039 * v - (0.335 + 0.011 * sin(i * 5)) * Y
            hals = 0.036 * v + (0.209 + 0.029 * sin(i * 1.918)) * Y + 0.008 * X
            c = (213 + int(13 * sin(i)), 172 + int(12 * sin(i)), 96 + int(10 * sin(i)))
            w.rohr([unten, 0.031 * v, hals], [0.0044, 0.0041, 0.0037], c, "stroh", 4, enden=False)
            aehren(w, hals, Y + 0.16 * X + 0.04 * v, 0.131, 0.0115, (229, 188, 107), grannen=i % 3 != 0)
        # Including awns, the handful fits between two neighbouring cuts.
        breit, lang, dick = np.ptp(w.p, axis=0)
        assert 0.70 < lang < 0.80 and max(breit, dick) < 0.136
    elif name == "knoten":
        w.rohr([-0.058 * Y, 0 * Y, 0.069 * Y], 0.012, SEIL, n=8)
        w.rohr([0.046 * Y - 0.012 * X, 0.054 * Y + 0.012 * Z, 0.062 * Y + 0.012 * X, 0.07 * Y - 0.012 * Z, 0.076 * Y - 0.012 * X], 0.0115, SEIL, n=7)
        w.rund(0.063 * Y, [0.022, 0.017, 0.022], SEIL, 8, "seil")
    elif name == "strick":
        # Scaled along Y in the game, the lay stretches with it.
        w.stab(0 * Y, Y, 0.009, SEIL, n=7)
    elif name == "schere":
        w.rohr([-0.066 * Y, -0.004 * X, 0.05 * Y, 0.093 * Y], [0.011, 0.0135, 0.0125, 0.01], HOLZ, n=8)
        w.rund(0.094 * Y - 0.0 * Z, [0.014, 0.014, 0.017], MESSING, 9)
        w.keil([viereck(y * Y + x * X, b * X, t * Z) for y, x, b, t in ((0.088, 0, 0.012, 0.004), (0.13, 0, 0.0135, 0.004), (0.2, 0.003, 0.0105, 0.003), (0.2555, 0.008, 0.0015, 0.0012))], STAHL)
        w.rohr([-0.06 * Y, -0.08 * Y - 0.012 * X, -0.086 * Y - 0.036 * X, -0.066 * Y - 0.055 * X, -0.05 * Y - 0.05 * X], 0.006, EISEN, n=6)
    elif name == "scherenblatt":
        w.keil([viereck(y * Y + x * X - 0.009 * Z, b * X, t * Z) for y, x, b, t in ((-0.012, 0, 0.01, 0.004), (0.04, 0, 0.0125, 0.004), (0.11, -0.002, 0.0095, 0.003), (0.157, -0.006, 0.0015, 0.0012))], STAHL)
        w.rohr([-0.006 * Y - 0.009 * Z, -0.08 * Y - 0.009 * Z + 0.004 * X, -0.14 * Y - 0.009 * Z], [0.0085, 0.0095, 0.011], EISEN, n=7)
        w.reif(-0.158 * Y - 0.009 * Z, 0.021, 0.0055, EISEN, n=10, achse=Z)
    elif name == "vlies":
        for i in range(11):
            w.rund([0.072 * sin(i * 1.52), 0.048 * cos(i * 2.7), 0.051 * cos(i * 1.13)], [0.068, 0.05, 0.05], (222, 214, 184) if i % 2 else (232, 225, 198), 9, "vlies", beule=0.17)
    elif name == "pflasterstein":
        w.kissen(-0.036 * Y, [0.35, 0.074, 0.29], (206, 178, 136), "stein", 6, 5.0, beule=0.1)
    elif name == "kinderkrug":
        kern = Werk(None, "krug")
        ausruestung(kern)
        w.dazu(kern, mass=0.673)
    elif name in ("tragbrett", "tragbretter"):
        n = 1 if name == "tragbrett" else 2
        for i in range(n):
            mitte = np.array([0.007 * i, -0.05 if n == 1 else -0.075 + 0.05 * i, -0.235 + 0.035 * i])
            w.brett(mitte, [0.172, 0.098 if n == 1 else 0.048, 1.94], HELL if i else (190, 131, 77), fase=0.004, wackel=0.002)
        if n == 2:
            for z in (-0.744, 0.329):
                schnur(w, z * Z - 0.05 * Y, 0.092 * X, 0.053 * Y, 0.0065, n=12, eckig=7)
    elif name == "sack":
        # Uneven linen folds, tied neck and stitched side.
        leinen = (166, 130, 84)
        ringe = [
            (0.073, 0.012, 0.059),
            (0.026, 0.002, 0.033),
            (-0.012, 0, 0.026),
            (-0.047, 0.005, 0.033),
            (-0.109, 0.011, 0.061),
            (-0.203, -0.006, 0.076),
            (-0.258, -0.022, 0.068),
            (-0.325, -0.05, 0.136),
            (-0.405, -0.086, 0.178),
            (-0.521, -0.097, 0.19),
            (-0.634, -0.099, 0.185),
            (-0.694, -0.104, 0.146),
            (-0.704, -0.104, 0.003),
        ]

        def falte(i, j):
            z, y, r = ringe[i]
            a = tau * j / 24
            stoff = 1 + (0.173 if i < 7 else 0.048) * sin(7 * a + 0.47 * i) + 0.043 * cos(3 * a - 0.297 * i)
            return np.array([1.051 * r * stoff * cos(a), y + 0.929 * r * stoff * sin(a), z + 0.009 * sin(3 * a + i)])

        g = [[falte(i, j) for j in range(24)] for i in range(len(ringe))]
        w.haut(g, leinen, "leinen", um=5)
        w.deckel(g[0], (74, 54, 34), "leinen", Z, 5)
        for j in (0, 12):
            w.rohr([g[i][j] * 1.0 for i in range(7, 12)], 0.0042, (112, 82, 50), "seil", 4, enden=False)
        for i in range(3):
            w.reif((-0.226 - 0.015 * i) * Z - (0.013 + 0.003 * i) * Y, 0.0725 - 0.002 * i, 0.0085, SEIL, n=14, achse=Z)
        for s, l in ((-1, 0.1), (1, 0.075)):
            a = -0.243 * Z - 0.09 * Y
            w.rohr([a, a - 0.03 * Y - 0.02 * Z + 0.02 * s * X, a - (l * 0.8) * Y - l * Z + 0.045 * s * X], [0.0085, 0.008, 0.007], SEIL, n=6)
        w.rund(-0.243 * Z - 0.09 * Y, [0.017, 0.015, 0.017], SEIL, 8, "seil")
        # A patch, honestly sewn.
        i = 8
        flick = [[g[q][k] + eins(g[q][k] - np.array([0, ringe[q][1], ringe[q][0]])) * 0.0025 for k in (16, 17, 18, 19)] for q in (8, 9)]
        w.haut(flick, (141, 93, 62), "woll", rund=False)
        _aussen(w, 2, flick[0][1] - np.array([0, ringe[i][1], ringe[i][0]]), 4)
    elif name == "wasserjoch":
        mitte = 0.31 * X - 0.127 * Z

        # The middle of the yoke follows the nape, behind the neck.
        def bogen(j):
            return mitte + j * 0.065 * X - 0.239 * max(0, 1 - (j / 4) ** 2) ** 1.5 * Z

        t = np.linspace(-10, 10, 21)
        w.rohr([bogen(q) for q in t], 0.033 - 0.007 * (abs(t) / 10) ** 2, HOLZ, n=9)
        for s in (-1, 1):
            p = mitte + s * 0.63 * X
            w.reif(p, 0.0265, 0.005, EISEN, n=10, achse=X)
            w.rohr([p - 0.02 * Y, p - 0.05 * Y, p - 0.07 * Y + 0.012 * X, p - 0.058 * Y + 0.022 * X], 0.006, EISEN, n=6)
            w.rohr([p, p - s * 0.32 * X + 0.127 * Z], [0.02, 0.022], HOLZ, n=8)
            w.rohr([p - s * 0.32 * X + 0.132 * Z, p - s * 0.32 * X], 0.017, RINDE, n=8)
            w.reif(p - s * 0.32 * X + 0.118 * Z, 0.021, 0.006, SEIL, n=9, achse=Z)
    elif name == "haengeeimer":
        eimer = Werk(None, "eimer")
        ausruestung(eimer)
        w.rohr([0 * Y, -0.39 * Y], 0.0115, SEIL, n=7)
        w.rund(-0.4 * Y, [0.026, 0.024, 0.026], SEIL, 8, "seil")
        w.dazu(eimer, -0.415 * Y)
    elif name == "schindel":
        w.keil([viereck(-0.08 * X - y * Y + z * Z, 0.098 * X, t * Y) for z, y, t in ((-0.143, 0.0285, 0.0095), (0.0, 0.0285, 0.008), (0.143, 0.0285, 0.005))], HELL)
        # Split, not sawn: raised fibres.
        for x in (-0.143, -0.101, -0.052, -0.021):
            w.rohr([x * X - 0.0195 * Y - 0.137 * Z, x * X - 0.0205 * Y, (x + 0.004) * X - 0.0232 * Y + 0.1 * Z], [0.0016, 0.0022, 0.0008], (188, 128, 68), "holz", 4, enden=False)
    elif name == "beutel":
        def zug(p):
            p = np.array(p)
            a = np.arctan2(p[..., 2], p[..., 0])
            q = np.clip(p[..., 1] / 0.124, 0, 1)
            k = 1 + 0.09 * q * np.sin(9 * a)
            p[..., 0] *= k
            p[..., 2] *= k
            return p

        w.profil(LEDER, *((-0.044 + 0.124 * sin(b), 0.128 * cos(b)) for b in np.linspace(-pi / 2, 0.7, 8)), n=18, stoff="leder", form=zug)
        w.profil(LEDER, (0.036, 0.1), (0.05, 0.112), (0.074, 0.128), n=18, stoff="leder", form=zug)
        w.profil(tuple(0.6 * np.array(LEDER)), (0.074, 0.128), (0.06, 0.11), n=18, stoff="leder", innen=True, form=zug)
        w.deckel([0.06 * Y + 0.11 * (cos(a) * X - sin(a) * Z) for a in np.linspace(0, tau, 14, False)], DUNKEL, "leder", Y)
        w.reif(0.034 * Y, 0.108, 0.007, SEIL, n=18)
        w.rohr([0.03 * Y + 0.11 * Z, -0.01 * Y + 0.135 * Z, -0.06 * Y + 0.132 * Z + 0.02 * X], [0.006, 0.006, 0.005], SEIL, n=5)
    elif name == "schindelbund":
        for i in range(7):
            w.brett((i - 3) * 0.024 * Y + 0.014 * sin(4 * i) * Z + 0.004 * sin(i * 3) * X, [0.207 - 0.008 * (i % 3), 0.021, 0.386 - 0.01 * (i % 2)], [HELL, (178, 118, 63), (199, 146, 88)][i % 3], fase=0.003, wackel=0.003)
        for z in (-0.11, 0.106):
            schnur(w, z * Z, 0.108 * X, 0.086 * Y, 0.0085, n=12, eckig=7)
        for x in (-0.065, 0.069):
            w.rohr([x * X + p[0] * Y + p[1] * Z for p in ((-0.071, 0.124), (-0.05, 0.27), (-0.045, 0.375), (-0.1, 0.392), (-0.25, 0.37), (-0.35, 0.335), (-0.32, 0.25), (-0.139, 0.014))], 0.0145, LEDER, "leder", 6, flach=0.55)
    elif name == "bogen":
        for s in (-1, 1):
            q = np.linspace(0, 1, 9)
            w.rohr([(0.083 + 0.587 * k) * s * Y - 0.193 * k * k * Z for k in q], 0.0205 - 0.0125 * q, (166, 104, 50), "holz", 8)
            w.rohr([(0.083 + 0.587 * k) * s * Y - (0.193 * k * k) * Z for k in (0.955, 1.0, 1.02)], [0.0115, 0.011, 0.005], (222, 200, 156), "glatt", 7)
            for k in (0.0, 0.05):
                w.reif((0.09 + k) * s * Y, 0.0205, 0.0035, SEIL, n=9)
        w.rohr([-0.096 * Y, -0.05 * Y, 0.05 * Y, 0.096 * Y], [0.0215, 0.0235, 0.0235, 0.0215], LEDER, "leder", 9)
    elif name == "pfeil":
        w.rohr([-0.017 * Z, 0.3 * Z, 0.689 * Z], 0.0055, HELL, "holz", 6)
        w.stab(0.655 * Z, 0.682 * Z, 0.0085, EISEN, 0.007, 6)
        w.keil([viereck(z * Z, b * X, t * Y) for z, b, t in ((0.676, 0.006, 0.004), (0.69, 0.017, 0.0032), (0.738, 0.0006, 0.0006))], STAHL)
        befiedern(w, 0.043 * Z, Z, 0.128, (176, 74, 43), 0.022)
        w.reif(0.18 * Z, 0.0055, 0.002, SEIL, n=6, m=4, achse=Z)
    elif name == "krug":
        p = 0.098 * X
        ton = (164, 88, 48)
        w.profil(ton, (-0.077, 0.05), (-0.072, 0.056), (-0.03, 0.072), (0.015, 0.068), (0.055, 0.056), (0.08, 0.058), (0.092, 0.064), n=16, stoff="glatt", mitte=p, laengs=False)
        w.profil((206, 158, 98), (0.092, 0.064), (0.094, 0.0605), (0.085, 0.054), (0.066, 0.052), n=16, stoff="glatt", mitte=p, laengs=False, innen=True)
        w.deckel([p + 0.072 * Y + 0.0525 * (cos(a) * X - sin(a) * Z) for a in np.linspace(0, tau, 14, False)], (238, 214, 158), "vlies", Y, 8)
        w.deckel([p - 0.077 * Y + 0.05 * (cos(a) * X + sin(a) * Z) for a in np.linspace(0, tau, 14, False)], ton, "glatt", -Y)
        w.band(p + 0.032 * Y, 0.0635, 0.016, (226, 200, 148), 0.0605, "glatt", 16, 0.0015)
        w.rohr([p * 0.5 - 0.05 * Y + 0.0 * X, 0.012 * X - 0.047 * Y, 0 * Y - 0.02 * Y, 0.02 * Y, 0.014 * X + 0.052 * Y, p * 0.48 + 0.064 * Y], [0.009, 0.0125, 0.0125, 0.0125, 0.0125, 0.01], ton, "glatt", 8)
    elif name == "saattuch":
        p = -0.135 * X

        def haengen(q):
            q = np.array(q)
            a = np.arctan2(q[..., 2], q[..., 0])
            t = np.clip(q[..., 1] / 0.154 + 0.4, 0, 1)
            k = 1 + 0.05 * t * np.sin(8 * a + 1)
            q[..., 0] *= k
            q[..., 2] *= k
            return q

        w.rund(p - 0.113 * Y, [0.162, 0.154, 0.123], (196, 166, 116), 18, "leinen", form=haengen)
        w.profil((206, 178, 128), (-0.07, 0.146), (-0.02, 0.142), (0.02, 0.122), (0.034, 0.116), n=18, stoff="leinen", mitte=p, form=lambda g: haengen((g - p) * [1, 1, 0.8]) + p)
        w.profil((150, 120, 78), (0.034, 0.116), (0.026, 0.104), (0.0, 0.1), n=18, stoff="leinen", mitte=p, innen=True, form=lambda g: haengen((g - p) * [1, 1, 0.8]) + p)
        w.rund(p + 0.008 * Y, [0.112, 0.036, 0.09], (206, 156, 74), 14, "aehre", beule=0.08, m=5)
        for i in range(12):
            q = p + 0.043 * Y + 0.075 * cos(i * 4.73) * X + 0.05 * sin(i * 7.33) * Z
            w.rund(q, [0.0085, 0.0055, 0.006], (234, 186, 88), 5, "glatt", m=4)
    elif name == "sichel":
        w.rohr([-0.094 * Y, -0.085 * Y, -0.05 * Y, 0.03 * Y, 0.1 * Y, 0.146 * Y], [0.013, 0.0195, 0.0175, 0.0195, 0.0165, 0.016], HOLZ, n=9)
        w.rohr([0.124 * Y, 0.15 * Y, 0.16 * Y], [0.0195, 0.0195, 0.012], EISEN, n=9)

        def k(j, r):
            q = j * 0.167
            return 0.155 * Y + 0.144 * X + r * (-cos(q) * X + sin(q) * Y)

        t = np.linspace(0, 21, 15)
        spitz = 1 - 0.85 * np.clip((t - 13) / 8, 0, 1) ** 1.5
        for s in (-1, 1):
            w.haut([[k(j, 0.119 + 0.006 * (1 - q)), k(j, 0.119 + 0.017 * q) + 0.0022 * s * Z] for j, q in zip(t, spitz)], STAHL, rund=False)
            _aussen(w, 15, s * Z)
            w.haut([[k(j, 0.119 + 0.017 * q) + 0.0022 * s * Z, k(j, 0.119 + 0.037 * q) + 0.004 * q * s * Z, k(j, 0.119 + 0.042 * q)] for j, q in zip(t, spitz)], EISEN, rund=False)
            _aussen(w, 15, s * Z, 3)
    elif name == "besen":
        stiel(w, -0.798 * Y, 0.372 * Y, 0.017)
        # A bundled core with single twigs around it.
        w.rohr([-0.64 * Y, -0.69 * Y, -0.8 * Y, -0.92 * Y], [0.03, 0.052, 0.07, 0.088], (150, 104, 56), "stroh", 12, flach=0.62)
        for i in range(30):
            v = cos(i * 2.39) * X + 0.56 * sin(i * 2.39) * Z
            q = 1 if i % 3 else 0.6
            a = -0.636 * Y + 0.031 * v
            b = -(0.951 + 0.022 * sin(i * 4)) * Y + 0.122 * v * q
            w.rohr([a, -0.69 * Y + 0.056 * v, (a + b) / 2 + 0.02 * v * q - 0.05 * Y, b + 0.01 * sin(i * 9) * X], [0.0045, 0.0052, 0.0045, 0.002], [(196, 142, 80), (158, 108, 58), (118, 76, 44)][i % 3], "stroh", 4, enden=False)
        for h in (0.706, 0.69, 0.674):
            w.haut(rohrringe([-h * Y + (0.056 * cos(q)) * X + 0.036 * sin(q) * Z for q in np.linspace(0, tau, 13)], 0.0078, 5), SEIL, um=1)
    elif name == "muenze":
        w.stab(0.031 * Z, 0.0405 * Z, 0.022, MESSING, n=14)
        w.reif(0.0408 * Z, 0.0178, 0.0013, MESSING, n=14, m=4, achse=Z)
        # A tiny tower.
        w.brett(0.041 * Z - 0.001 * Y, [0.011, 0.012, 0.0018], (224, 176, 88), "stahl", fase=0.0005)
        for x in (-0.0055, 0, 0.0055):
            w.brett(0.041 * Z + 0.0065 * Y + x * X, [0.0034, 0.005, 0.0018], (224, 176, 88), "stahl", fase=0.0004)
    elif name == "joch":
        g = []
        for x in np.linspace(-0.61, 0.61, 11):
            q = abs(x) / 0.61
            hoch = 0.036 + 0.014 * cos(q * tau * 0.95) * (q < 0.96) + 0.006 * (q < 0.2)
            y = 0.041 + 0.013 * cos(q * tau * 0.95)
            g.append([x * X + y * Y + 0.066 * eck(cos(a)) * (0.88 if q > 0.98 else 1) * Z + hoch * eck(sin(a)) * Y for a in np.linspace(0, tau, 12, False)])
        w.haut(g, HOLZ, "holz")
        for ring, s in ((g[0], -1), (g[-1], 1)):
            w.deckel(ring, HELL, "schnitt", s * X)
        for s in (-1, 1):
            w.rohr([0.309 * s * X + 0.12 * Y, 0.3 * s * X - 0.1 * Y, 0.285 * s * X - 0.35 * Y, 0.23 * s * X - 0.52 * Y, 0.12 * s * X - 0.59 * Y, 0 * Y - 0.605 * Y], [0.024, 0.026, 0.026, 0.026, 0.026, 0.026], (196, 142, 80), "holz", 8, enden=s < 0)
            w.stab(0.309 * s * X + 0.11 * Y - 0.04 * Z, 0.309 * s * X + 0.11 * Y + 0.04 * Z, 0.009, EISEN, n=6)
            w.brett(0.551 * s * X + 0.043 * Y, [0.04, 0.086, 0.142], EISEN, fase=0.008)
            for i in range(4):
                schnur(w, (0.357 + 0.021 * i) * s * X + 0.03 * Y, 0.047 * Y, 0.07 * Z, 0.0108, n=10, m=4, eckig=4)
        w.reif(-0.022 * Y, 0.033, 0.008, EISEN, n=12, achse=X)
    elif name == "schwert":
        w.rohr([-0.13 * Y, -0.09 * Y, -0.02 * Y, 0.06 * Y, 0.106 * Y], [0.0165, 0.0185, 0.021, 0.0195, 0.0175], LEDER, "leder", 10, flach=0.82)
        # Wire winding over the leather.
        t = np.linspace(0, 1, 46)
        w.rohr([(-0.12 + 0.215 * q) * Y + (0.0185 + 0.0028 * sin(pi * q)) * (cos(q * 44) * X * (1.0) + 0.84 * sin(q * 44) * Z) for q in t], 0.0017, MESSING, "stahl", 3, enden=False)
        w.rund(-0.147 * Y, [0.032, 0.032, 0.02], MESSING, 12, "stahl", achse=2, m=7)
        w.stab(-0.147 * Y - 0.022 * Z, -0.147 * Y + 0.022 * Z, 0.013, (150, 44, 34), n=10, stoff="glatt")
        w.keil([viereck(x * X + y * Y, b * Y, t * Z) for x, y, b, t in ((-0.142, 0.092, 0.013, 0.013), (-0.115, 0.104, 0.0105, 0.011), (-0.03, 0.112, 0.012, 0.0155), (0.03, 0.112, 0.012, 0.0155), (0.115, 0.104, 0.0105, 0.011), (0.142, 0.092, 0.013, 0.013))], MESSING)
        schwertklinge(w, 0.118 * Y, 0.59 * Y, 0.0335, 0.0062)
    elif name == "keule":
        w.rohr([-0.118 * Y, -0.108 * Y, 0.1 * Y, 0.3 * Y, 0.421 * Y, 0.55 * Y, 0.64 * Y, 0.666 * Y], [0.018, 0.026, 0.0235, 0.036, 0.054, 0.076, 0.081, 0.06], (142, 88, 45), "holz", 13)
        w.rohr([-0.1 * Y, 0.0 * Y, 0.06 * Y], [0.0275, 0.0265, 0.026], LEDER, "leder", 10, enden=False)
        for h, r, s in ((0.454, 0.0605, 0.064), (0.625, 0.0815, 0.0825)):
            w.band(h * Y, r, 0.024, EISEN, s, n=13)
        for i in range(10):
            v = cos(i * tau / 5 + (i > 4) * 0.6) * X + sin(i * tau / 5 + (i > 4) * 0.6) * Z
            y = 0.51 if i < 5 else 0.585
            r = 0.067 if i < 5 else 0.077
            niete(w, y * Y + r * v, v, 0.012, EISEN, 1.5)
    elif name == "spiess":
        stiel(w, -0.63 * Y, 1.18 * Y, 0.018, 0.0155, bauch=0.03)
        w.rohr([-0.655 * Y, -0.62 * Y, -0.56 * Y], [0.004, 0.0185, 0.0195], EISEN, n=8)
        w.rohr([1.12 * Y, 1.17 * Y, 1.25 * Y], [0.0225, 0.0225, 0.0135], EISEN, n=9)
        for h in (1.126, 1.165):
            w.reif(h * Y, 0.0222, 0.003, EISEN, n=9)
        for s in (-1, 1):
            w.keil([viereck(q[0] * s * X + q[1] * Y, 0.011 * Y * q[2], 0.005 * Z) for q in ((0.018, 1.2, 1), (0.05, 1.21, 0.9), (0.062, 1.226, 0.4))], EISEN)
        schwertklinge(w, 1.236 * Y, 1.478 * Y, 0.036, 0.009, hohl=False)
        w.haut([[1.236 * Y + 0.012 * (cos(a) * X + sin(a) * Z), 1.228 * Y + 0.0 * X + 0.0135 * (cos(a) * X + sin(a) * Z)] for a in np.linspace(0, tau, 9)], EISEN, rund=False)
        # A tassel keeps the rain off the shaft.
        w.reif(1.112 * Y, 0.0195, 0.006, (168, 60, 36), "seil", n=10)
        for i in range(11):
            v = cos(i * tau / 11) * X + sin(i * tau / 11) * Z
            w.flaeche([1.112 * Y + 0.02 * v + 0.006 * np.cross(Y, v), 1.112 * Y + 0.02 * v - 0.006 * np.cross(Y, v), (1.04 + 0.012 * sin(i * 5)) * Y + 0.034 * v], (168, 56, 34), 0.9 + 0.25 * (i % 2), "stroh")
    elif name == "mistgabel":
        stiel(w, -0.6 * Y, 1.1 * Y, 0.0185, 0.0165, bauch=0.05)
        w.rohr([1.02 * Y, 1.03 * Y, 1.12 * Y, 1.17 * Y], [0.018, 0.0215, 0.0205, 0.012], EISEN, n=9)
        niete(w, 1.065 * Y + 0.021 * Z, Z, 0.008, EISEN)
        # A bow of iron, and three tines that lean forward a little.
        w.rohr([x * X + (1.215 - 6.2 * x * x) * Y + 0.0 * Z for x in np.linspace(-0.092, 0.092, 9)], [0.0085, 0.0105, 0.0115, 0.0125, 0.0135, 0.0125, 0.0115, 0.0105, 0.0085], EISEN, n=7)
        for x in (-0.092, 0, 0.092):
            fuss = 1.215 - 6.2 * x * x
            w.rohr([(x * (1 + 0.1 * sin(t * 3))) * X + (fuss + (1.475 - 0.012 * (x != 0) - fuss) * t) * Y + (0.035 * t * t) * Z for t in (0, 0.25, 0.5, 0.75, 0.93, 1)], [0.0095, 0.0092, 0.0085, 0.0075, 0.0055, 0.0012], (128, 134, 138), "stahl", 7)
        # What it was last used for.
        for i in range(9):
            a = i * 2.4
            p = (0.05 * sin(a * 1.7)) * X + (1.2 + 0.018 * (i % 4)) * Y + 0.012 * cos(a) * Z
            w.rohr([p, p + 0.05 * (cos(a) * X + 0.45 * sin(a) * Y + 0.4 * cos(a * 2) * Z)], [0.0026, 0.0016], (219, 177, 88), "stroh", 4)
    elif name == "schneeschippe":
        # As it leans at the door in winter: a board with an iron edge.
        stiel(w, -0.32 * Y, 1.0 * Y, 0.019, 0.017, bauch=0.05)
        r = [[x * X + y * Y + (0.03 * (abs(x) / 0.2) ** 2 + z) * Z for x in np.linspace(-0.2, 0.2, 9)] for y, z in ((0.86, 0.012), (0.9, 0.0), (1.05, -0.006), (1.2, 0.0))]
        dick = 0.016 * Z
        w.haut([[p + dick for p in g] for g in r], (166, 122, 74), "holz", rund=False)
        _aussen(w, 36, Z)
        w.haut([[p for p in g] for g in r], (138, 98, 58), "holz", rund=False)
        _aussen(w, 36, -Z)
        for i in (0, -1):
            w.haut([[g[i], g[i] + dick] for g in r], (150, 108, 64), "holz", rund=False)
            _aussen(w, 8, -X if i == 0 else X)
        w.haut([r[0], [p + dick for p in r[0]]], (150, 108, 64), "holz", rund=False)
        _aussen(w, 18, -Y)
        w.haut([[p - 0.004 * Z for p in r[-1]], [p - 0.002 * Z + 0.05 * Y for p in r[-1]], [p + 0.02 * Z for p in r[-1]]], EISEN, "stahl", rund=False)
        for x in (-0.05, 0.05):
            niete(w, x * X + 0.95 * Y + 0.018 * Z, Z, 0.008, EISEN)
    elif name == "schneeklumpen":
        for i, (x, y, z, b) in enumerate(((0, 0, 0.03, 0.15), (-0.09, 0.03, 0.02, 0.1), (0.09, -0.02, 0.02, 0.11), (0.03, 0.08, 0.02, 0.1), (-0.04, -0.08, 0.02, 0.1), (0.02, 0.01, 0.08, 0.09))):
            w.rund([x, y, z], [b, b * 0.9, b * 0.62], (238, 243, 250) if i % 2 else (226, 234, 246), 10, "glatt", beule=0.2)
    elif name == "fassdeckel":
        # The lid of a cider barrel, held by the batten across its back.
        n, r = 26, 0.262
        w.rohr([-0.112 * Y, -0.05 * Y, 0.05 * Y, 0.112 * Y], [0.0165, 0.0195, 0.0195, 0.0165], SEIL, "seil", 9)
        for s in (-1, 1):
            w.rohr([s * 0.102 * Y - 0.006 * Z, s * 0.106 * Y + 0.03 * Z, s * 0.11 * Y + 0.074 * Z], [0.013, 0.012, 0.013], SEIL, "seil", 7)
        for i in range(6):
            x0, x1 = -r + i * r / 3 + 0.0015, -r + (i + 1) * r / 3 - 0.0015
            farbe = [(176, 124, 72), (156, 104, 58), (188, 136, 82)][i * 2 % 3]
            rand = [(x, np.sqrt(max(0.0009, r * r - x * x))) for x in np.linspace(max(-r + 0.004, x0), min(r - 0.004, x1), 6)]
            for z, wenden in ((0.098, 1), (0.074, -1)):
                w.haut([[x * X - wenden * y * Y + z * Z, x * X + wenden * y * Y + z * Z] for x, y in rand], farbe, "holz", rund=False, laengs=False)
        w.haut([[q * (cos(tau * i / n) * X + sin(tau * i / n) * Y) + z * Z for i in range(n)] for q, z in ((r, 0.073), (r + 0.004, 0.078), (r + 0.004, 0.094), (r, 0.099))], (146, 96, 52), "holz", laengs=False)
        for s in (-1, 1):
            w.brett(0.106 * Z + s * 0.12 * Y, [0.44, 0.044, 0.016], RINDE, wackel=0.002)
            for x in (-0.18, -0.06, 0.07, 0.18):
                niete(w, 0.114 * Z + s * 0.12 * Y + x * X, Z, 0.008, EISEN)
        # The bung, still in it.
        w.stab(0.09 * Z, 0.122 * Z, 0.03, HELL, 0.026, 12)
    elif name == "schmiedehammer":
        stiel(w, -0.124 * Y, 0.478 * Y, 0.023, 0.018)
        w.keil([viereck(0.42 * Y + z * Z, a * X, b * Y) for z, a, b in ((-0.151, 0.03, 0.02), (-0.09, 0.036, 0.04), (-0.05, 0.043, 0.045), (0.05, 0.043, 0.045), (0.09, 0.047, 0.047))], EISEN)
        w.stab(0.42 * Y + 0.088 * Z, 0.42 * Y + 0.135 * Z, 0.058, STAHL, 0.055, 12)
        w.brett(0.4785 * Y, [0.006, 0.006, 0.026], STAHL)
    elif name == "zange":
        for s in (-1, 1):
            weg = [(0.034, -0.1), (0.031, -0.03), (0.024, 0.06), (0.008, 0.15), (-0.008, 0.2), (-0.026, 0.27), (-0.044, 0.34), (-0.041, 0.375), (-0.022, 0.425), (-0.019, 0.459)]
            w.rohr([s * x * X + 0.004 * s * Y * (0.1 < z < 0.25) + z * Z for x, z in weg], [0.0095, 0.0115, 0.0115, 0.012, 0.0135, 0.0125, 0.0125, 0.013, 0.013, 0.0115], EISEN, n=7)
            w.brett(s * -0.017 * X + 0.438 * Z, [0.011, 0.02, 0.046], (128, 134, 138), "stahl")
        w.stab(-0.02 * Y + 0.176 * Z, 0.02 * Y + 0.176 * Z, 0.021, EISEN, 0.021, 10)
        niete(w, 0.019 * Y + 0.176 * Z, Y, 0.012, MESSING)
    elif name == "nudelholz":
        w.rohr([x * X for x in (-0.05, -0.044, -0.01, 0.035, 0.055)], [0.01, 0.0175, 0.0185, 0.0145, 0.014], HOLZ, n=10)
        w.rohr([x * X for x in (0.341, 0.361, 0.406, 0.44, 0.446)], [0.014, 0.0145, 0.0185, 0.0175, 0.01], HOLZ, n=10)
        w.rohr([x * X for x in (0.052, 0.058, 0.12, 0.28, 0.338, 0.344)], [0.044, 0.05, 0.0522, 0.0522, 0.05, 0.044], HELL, "holz", 16)
        # Flour sticks to the roller.
        w.rohr([x * X for x in (0.13, 0.2, 0.27)], [0.0524, 0.0528, 0.0524], (242, 224, 190), "kruste", 16, enden=False)
    elif name == "eimer":
        w.rohr([-0.109 * X, -0.05 * X, 0.05 * X, 0.109 * X], [0.0145, 0.0175, 0.0175, 0.0145], HOLZ, n=9)
        for s in (-1, 1):
            w.rohr([0.1 * s * X, 0.122 * s * X, 0.147 * s * X - 0.04 * Y, 0.163 * s * X - 0.11 * Y, 0.166 * s * X - 0.18 * Y], 0.0065, EISEN, n=6)
            niete(w, 0.166 * s * X - 0.193 * Y, s * X, 0.017, EISEN)
        eimerform(w, -0.451 * Y, 0.282, 0.128, 0.166)
    else:
        raise KeyError(name)


AUSLAGE = {
    "kohlkopf": "Mitte am Boden",
    "ruebenbund": "Mitte am Boden, +Z Spitzen",
    "apfelkorb": "Mitte am Boden",
    "fischkiste": "Mitte am Boden, X breit",
    "hufeisen": "Mitte am Boden, flach",
    "tuchrolle_rot": "Mitte am Boden, längs X",
    "tuchrolle_blau": "Mitte am Boden, längs X",
    "tuchrolle_gold": "Mitte am Boden, längs X",
}


def auslage(w):
    """What the market stalls lay out piece by piece."""
    name = w.name
    if name == "kohlkopf":
        kohlkopf(w, 0.1 * Y, 0.108, 4, blaetter=7, reihen=5, spalten=5, n=10)
        w.stab(0.0 * Y, 0.03 * Y, 0.022, (205, 214, 160), 0.028, 8, stoff="glatt")
    elif name == "ruebenbund":
        for i, (x, y) in enumerate(((-0.062, 0.024), (-0.02, 0.026), (0.024, 0.025), (0.064, 0.022), (-0.04, 0.062), (0.004, 0.066), (0.046, 0.061))):
            a = np.array([x, y, -0.05])
            b = np.array([x * 1.5 + 0.01 * sin(i * 3), y * 0.75, 0.13 + 0.03 * sin(i * 5)])
            c = [(218, 112, 40), (204, 96, 36), (226, 130, 50)][i % 3]
            w.rohr([a - 0.004 * Z, a + 0.012 * Z, a + 0.45 * (b - a), a + 0.85 * (b - a), b], [0.01, 0.0215, 0.018, 0.0075, 0.0015], c, "glatt", 7, laengs=False)
            for j in range(3):
                v = (j - 1) * 0.035 * X + (0.03 + 0.03 * sin(i + j * 2)) * Y
                p = a - 0.004 * Z
                w.haut([[p + q * (v - (0.15 + 0.02 * j) * Z) - 0.05 * q * q * Y + s * b * X for s in (-1, 0, 1)] for q, b in ((0, 0.003), (0.45, 0.013), (0.8, 0.021), (1, 0.003))], (86 + 8 * j, 130 + 6 * j, 48), "kohl", rund=False, uv=np.array([[(q, r) for r in (0.1, 0.5, 0.9)] for q in (0, 0.4, 0.7, 1)]))
        gurt(w, -0.056, 0.005, n=14, achse=Z, weit=0.012)
    elif name == "apfelkorb":
        flechtkorb(w, 0 * Y, 0.17, 0.2, 0.1, n=18, griffe=False, boden=0.75)
        for i in range(14):
            q = 0.158 * np.sqrt((i + 0.4) / 14)
            p = np.array([q * cos(i * 2.4), 0.122 + 0.034 * (1 - (q / 0.16) ** 2), q * sin(i * 2.4)])
            c = [(186, 50, 30), (196, 74, 36), (164, 158, 58), (178, 42, 30)][i % 4]
            w.rund(p, [0.045, 0.041, 0.045], c, 8, "glatt", m=5, licht=lambda k: 1 + 0.35 * k[..., 1])
            w.rohr([p + 0.036 * Y, p + 0.056 * Y + 0.006 * cos(i) * X], [0.003, 0.0025], RINDE, "holz", 3, enden=False)
    elif name == "fischkiste":
        for s in (-1, 1):
            w.brett(0.04 * Y + 0.176 * s * Z, [0.56, 0.08, 0.018], HOLZ, wackel=0.002)
            w.brett(0.04 * Y + 0.271 * s * X, [0.018, 0.08, 0.334], RINDE, wackel=0.002)
        w.haut([[np.array([x, 0.044 + 0.007 * rauschen([x * 20, z * 20, 2]), z]) for z in np.linspace(-0.168, 0.168, 5)] for x in np.linspace(-0.262, 0.262, 9)], (218, 176, 96), "stroh", rund=False)
        _aussen(w, 9, Y, 5)
        for i in range(6):
            s = 1 if i % 2 else -1
            a = pi / 2 * s + 0.09 * sin(i * 4)
            liegt = kipp(Y, a) @ kipp(X, 1.25)
            fisch(w, (0.207 - 0.083 * i) * X + (0.075 + 0.005 * (i % 2)) * Y - 0.012 * s * Z, liegt, 0.88, [(98, 122, 122), (118, 122, 102), (92, 112, 124)][i % 3], n=6)
        # A sprig of dill, for the look of it.
        for i in range(5):
            p = 0.23 * X + 0.085 * Y + 0.1 * Z
            w.rohr([p, p + (0.05 + 0.01 * i) * (cos(1.9 + 0.4 * i) * X - sin(1.9 + 0.4 * i) * Z) + 0.012 * Y], [0.0035, 0.007], (92, 138, 56), "stroh", 4, enden=False)
    elif name == "hufeisen":
        t = np.linspace(-2.35, 2.35, 13)
        w.haut([[(0.046 * np.array([sin(a) * 0.94, 0, -cos(a)]) + r * np.array([sin(a), 0, -cos(a)])) + h * Y for r, h in ((-0.0125, 0.001), (-0.011, 0.011), (0.011, 0.011), (0.0135, 0.001))] for a in t], EISEN, rund=False)
        _aussen(w, 13, Y, 4)
        for a in (-1.7, -1.2, -0.7, 0.7, 1.2, 1.7):
            q = 0.047 * np.array([sin(a) * 0.94, 0, -cos(a)]) + 0.0105 * Y
            w.stab(q, q + 0.0012 * Y, 0.0032, DUNKEL, n=6)
    else:
        ballen(w, 0.081 * Y, 0.44, 0.079, dict(rot=ROT, blau=BLAU, gold=GOLD)[name[10:]], {"rot": 0.4, "blau": 1.9, "gold": 0.0}[name[10:]])


def eck(x):
    """Pulls a circle towards a square."""
    return np.sign(x) * abs(x) ** 0.6


def kipp(achse, winkel):
    k = np.array([[0, -achse[2], achse[1]], [achse[2], 0, -achse[0]], [-achse[1], achse[0], 0]])
    return np.eye(3) + sin(winkel) * k + (1 - cos(winkel)) * k @ k


def nach_z(g):
    """Turned pieces that lie on a shield."""
    return np.stack([g[..., 0], -g[..., 2], g[..., 1]], -1)


def niete(w, ort, richtung, r, farbe, hoch=0.7):
    """A domed nail head."""
    n = eins(richtung)
    u, v = quer(n)
    m = 6
    g = [[np.asarray(ort) + n * r * h + q * r * (u * cos(tau * i / m) + v * sin(tau * i / m)) for i in range(m)] for h, q in ((0, 1), (0.6 * hoch, 0.72), (hoch, 0.0))]
    w.haut(g, farbe)


def befiedern(w, ort, richtung, lang, farbe, hoch=0.022):
    """Three vanes, slanted at both ends."""
    d = eins(richtung)
    u, v = quer(d)
    for i in range(3):
        q = cos(i * tau / 3) * u + sin(i * tau / 3) * v
        p = np.asarray(ort) + 0.005 * q
        g = [[p, p + 0.12 * lang * d + hoch * q], [p + 0.5 * lang * d, p + 0.45 * lang * d + 0.95 * hoch * q], [p + 0.9 * lang * d, p + 0.8 * lang * d + 0.5 * hoch * q], [p + lang * d, p + lang * d + 0.02 * hoch * q]]
        w.haut(g, farbe if i else tuple(min(255, int(k * 1.25)) for k in farbe), "stroh", rund=False, laengs=False)


def rohrringe(punkte, radius, n):
    p = np.asarray(punkte, dtype=float)
    t = eins(np.gradient(p, axis=0))
    u = quer(t[0])[0]
    aus = []
    for q, w, r in zip(p, t, np.broadcast_to(radius, len(p))):
        u = eins(u - w * (u @ w))
        v = np.cross(w, u)
        aus.append([q + r * (u * cos(tau * i / n) + v * sin(tau * i / n)) for i in range(n)])
    return aus
