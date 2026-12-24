"""Shapes in metres with soft normals, texture coordinates and shaded crevices."""

from math import cos, sin, tau

import numpy as np

from oberflaeche import LAGEN

HOLZ = (154, 93, 43)
HELL = (213, 158, 89)
RINDE = (100, 60, 37)
EISEN = (91, 101, 110)
STAHL = (186, 196, 201)
SEIL = (193, 149, 91)
MESSING = (197, 139, 58)
LEINEN = (210, 189, 145)
X, Y, Z = np.eye(3)
# What a colour is made of, unless the shape says otherwise.
STOFF = {
    HOLZ: "holz",
    HELL: "holz",
    RINDE: "holz",
    EISEN: "eisen",
    STAHL: "stahl",
    MESSING: "stahl",
    SEIL: "seil",
    LEINEN: "leinen",
}
# Tiles per metre along and across.
KACHEL = dict(
    holz=(2.2, 5), rinde=(2.2, 3.2), schnitt=(5, 5), dauben=(2.6, 5), leinen=(5, 5), woll=(5, 5), seil=(5, 5),
    geflecht=(3, 4), eisen=(5, 5), stahl=(4, 8), kohl=(5, 5), kruste=(5, 5), vlies=(2.8, 2.8), schuppen=(6, 6),
    stein=(3, 3), kohle=(5, 5), stroh=(2.5, 5), aehre=(8, 8), leder=(6, 6), erde=(5, 5), glatt=(4, 4),
    licht=(4, 4),
)


def eins(v):
    v = np.asarray(v, dtype=float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def quer(w):
    """Two directions across w."""
    w = eins(w)
    u = eins(np.cross(w, Y if abs(w[1]) < 0.9 else Z))
    return u, np.cross(w, u)


def rauschen(p, saat=0.0):
    """Smooth noise in space, about -1 to 1."""
    p = np.asarray(p, dtype=float)
    a = 0
    for i, k in enumerate(([1.7, 2.3, -1.1], [-2.9, 1.3, 2.1], [2.2, -3.1, 1.9], [4.7, 1.1, 3.9])):
        a = a + np.sin(p @ k + saat * (1.3 + i) + i * 2.1) / (1.6 + 0.6 * i)
    return a * 0.62


class Werk:
    def __init__(self, datei, name, grob=False):
        self.datei, self.name, self.grob = datei, name, grob
        self.p, self.n, self.c, self.i, self.uv, self.l = [], [], [], [], [], []
        self.teil = 0

    def ecken(self, p, n, farbe, uv, stoff, licht=1.0):
        """Adds corners and returns the number of the first."""
        k = len(self.p)
        p = np.asarray(p, dtype=float).reshape(-1, 3)
        f = np.asarray(farbe, dtype=float)
        f = np.broadcast_to(f.reshape(-1, 3), (len(p), 3))
        licht = np.broadcast_to(np.asarray(licht, dtype=float).reshape(-1, 1), (len(p), 1))
        self.p.extend(p)
        self.n.extend(np.broadcast_to(n, p.shape))
        self.c.extend(np.clip((f / 255) ** 2.2 * licht, 0, 1))
        self.uv.extend(np.broadcast_to(uv, (len(p), 2)))
        # "licht" lies above the last layer and glows at night.
        self.l.extend([LAGEN.index(stoff) if stoff in LAGEN else len(LAGEN)] * len(p))
        return k

    def versatz(self):
        """No two boards share the same knot."""
        self.teil += 1
        return np.array([self.teil * 0.381 % 1, self.teil * 0.617 % 1])

    def flaeche(self, punkte, farbe, licht=1, stoff=None, uv=None):
        p = np.array(punkte, dtype=float)
        n = np.cross(p[1] - p[0], p[2] - p[0])
        n /= max(np.linalg.norm(n), 1e-10)
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        if uv is None:
            u = eins(p[1] - p[0])
            uv = np.stack([(p - p[0]) @ u, (p - p[0]) @ np.cross(n, u)], 1) * KACHEL[stoff] + self.versatz()
        k = self.ecken(p, n, farbe, uv, stoff, licht)
        for i in range(2, len(p)):
            self.i.extend([k, k + i - 1, k + i])

    def haut(self, gitter, farbe, stoff=None, rund=True, uv=None, um=None, laengs=True, licht=1.0, normale=None, innen=False):
        """A soft skin over a grid of rings. Rows run along, columns around.

        um: whole tiles around the ring. laengs: the picture runs along the rows, else around them.
        """
        g = np.asarray(gitter, dtype=float)
        if stoff is None:
            stoff = STOFF.get(tuple(farbe) if np.ndim(farbe) == 1 else None, "glatt")
        if rund:
            g = np.concatenate([g, g[:, :1]], 1)
        m, n = g.shape[:2]
        if normale is None:
            a, b, c, d = g[:-1, :-1], g[1:, :-1], g[1:, 1:], g[:-1, 1:]
            f = np.cross(c - a, d - b)
            normale = np.zeros_like(g)
            for x, y in ((0, 0), (1, 0), (1, 1), (0, 1)):
                normale[x : m - 1 + x, y : n - 1 + y] += f
            if rund:
                normale[:, 0] += normale[:, -1]
                normale[:, -1] = normale[:, 0]
            for j in range(m):
                if np.ptp(g[j], axis=0).max() < 1e-6:
                    normale[j] = normale[j].sum(0)
            # Folded ends borrow from their neighbours.
            normale[np.linalg.norm(normale, axis=2) < 1e-14] = Y
            normale = eins(normale)
            if rund:
                aussen = (normale * (g - g[:, :-1].mean(1, keepdims=True))).sum()
                normale = normale * (np.sign(aussen) or 1) * (-1 if innen else 1)
        if uv is None:
            k = KACHEL[stoff] if laengs else KACHEL[stoff][::-1]
            s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=2).mean(1))]
            w = np.linalg.norm(np.diff(g, axis=1), axis=2).max(0)
            t = np.r_[0, np.cumsum(w)]
            t = t / t[-1] * um if um else t * k[1]
            uv = np.stack(np.broadcast_arrays(s[:, None] * k[0], t[None]), 2)
            if not laengs:
                uv = uv[:, :, ::-1]
            uv = uv + self.versatz() * (0 if um else 1)
        # One colour, one per row or one per point.
        farbe = np.asarray(farbe, dtype=float)
        if farbe.ndim == 2:
            farbe = np.repeat(farbe[:, None], n, 1)
        elif farbe.ndim == 3 and rund:
            farbe = np.concatenate([farbe, farbe[:, :1]], 1)
        licht = np.asarray(licht, dtype=float)
        if licht.ndim == 2 and rund and licht.shape[1] == n - 1:
            licht = np.concatenate([licht, licht[:, :1]], 1)
        licht = np.broadcast_to(licht, (m, n))
        k = self.ecken(g, normale.reshape(-1, 3), farbe, np.reshape(uv, (-1, 2)), stoff, licht)
        for j in range(m - 1):
            for i in range(n - 1):
                q = k + j * n + i
                a, b, c, d = q, q + n, q + n + 1, q + 1
                for x in ((a, b, c), (a, c, d)):
                    x0, x1, x2 = (self.p[e] for e in x)
                    if np.linalg.norm(np.cross(x1 - x0, x2 - x0)) > 1e-9:
                        self.i.extend(x)
        return k

    def deckel(self, ring, farbe, stoff="schnitt", n=None, mass=None, laengs=None):
        """A flat lid. The picture is centred on it, or tiled with mass per metre along laengs."""
        p = np.asarray(ring, dtype=float)
        if n is None:
            n = eins(sum(np.cross(p[i] - p[0], p[i + 1] - p[0]) for i in range(1, len(p) - 1)))
        u, v = quer(n) if laengs is None else (laengs, np.cross(n, laengs))
        q = np.stack([(p - p.mean(0)) @ u, (p - p.mean(0)) @ v], 1)
        if mass is None:
            uv = 0.5 + 0.46 * q / abs(q).max()
        else:
            uv = q * mass + self.versatz()
        k = self.ecken(p, n, farbe, uv, stoff)
        for i in range(2, len(p)):
            self.i.extend([k, k + i - 1, k + i])

    def stab(self, a, b, r, farbe, ende=None, n=12, schnitt=None, stoff=None, um=None, kopf=None):
        """A straight rod with rounded rims. schnitt: colour of the ends, False leaves them open."""
        a, b = np.array(a, dtype=float), np.array(b, dtype=float)
        lang = np.linalg.norm(b - a)
        w = (b - a) / lang
        u, v = quer(w)
        s = r if ende is None else ende
        kreis = np.array([u * cos(tau * i / n) + v * sin(tau * i / n) for i in range(n)])
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        if stoff == "seil":
            um = um or 1
        side = eins(kreis * lang + w * (r - s))
        f = 0 if self.grob or schnitt is False or n < 6 else min(0.3 * max(r, s), 0.006, lang * 0.3)
        if f < 0.0012:
            f = 0
        q = np.stack([a + w * f + kreis * r, b - w * f + kreis * s])
        rand = np.stack([side, side])
        ring = np.concatenate([rand, rand[:, :1]], 1)
        if n < 6:
            # Few sides mean hard edges.
            for i in range(n):
                self.flaeche([q[0, i - 1], q[0, i], q[1, i], q[1, i - 1]], farbe, stoff=stoff)
            k = None
        else:
            k = self.haut(q, farbe, stoff, um=um, normale=ring)
        if schnitt is False:
            return
        kopf = kopf or ("schnitt" if stoff in ("holz", "rinde") else stoff)
        for t, (mitte, radius, richtung) in enumerate(((a, r, -w), (b, s, w))):
            if radius < 0.0025:
                continue
            innen = mitte + kreis * max(radius - f, radius * 0.5)
            start = len(self.p)
            self.deckel(innen[::-1] if t == 0 else innen, schnitt or farbe, kopf, richtung)
            if f and k is not None:
                for i in range(n):
                    j = (i + 1) % n
                    x, y = (start + (n - 1 - e if t == 0 else e) for e in (i, j))
                    c = k + t * (n + 1) + i
                    self.i.extend([c, x, y, c, y, c + 1])

    def rohr(self, punkte, radius, farbe, stoff=None, n=8, zu=False, um=None, enden=True, flach=None, laengs=True):
        """A tube along a path, with one radius or one for each point. flach: squash across the first normal."""
        p = np.asarray(punkte, dtype=float)
        r = np.broadcast_to(np.asarray(radius, dtype=float), (len(p),))
        t = np.roll(p, -1, 0) - np.roll(p, 1, 0) if zu else np.gradient(p, axis=0)
        t = eins(t)
        u = quer(t[0])[0]
        ringe = []
        for q, w, s in zip(p, t, r):
            u = eins(u - w * (u @ w))
            v = np.cross(w, u)
            ringe.append([q + s * (u * cos(tau * i / n) + v * sin(tau * i / n) * (flach or 1)) for i in range(n)])
        if zu:
            ringe.append(ringe[0])
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        if stoff == "seil":
            um = um or 1
        self.haut(ringe, farbe, stoff, um=um, laengs=laengs)
        if enden and not zu:
            kopf = "schnitt" if stoff in ("holz", "rinde") else stoff
            for ring, w, s in ((ringe[0][::-1], -t[0], r[0]), (ringe[-1], t[-1], r[-1])):
                if s > 0.002:
                    self.deckel(ring, farbe, kopf, w)

    def reif(self, mitte, r, dick, farbe, stoff=None, n=16, m=5, achse=Y, hoch=None):
        """A closed ring around an axis, round or as a flat band."""
        u, v = quer(achse)
        achse = eins(achse)
        hoch = hoch or dick
        gitter = [
            [
                np.asarray(mitte)
                + (u * cos(tau * i / n) + v * sin(tau * i / n)) * (r + dick * cos(-tau * j / m))
                + achse * hoch * sin(-tau * j / m)
                for j in range(m)
            ]
            for i in range(n + 1)
        ]
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        self.haut(gitter, farbe, stoff, um=1 if stoff == "seil" else None)

    def band(self, mitte, r, h, farbe, s=None, stoff=None, n=16, dick=0.003, achse=Y):
        """A flat hoop, its upper edge turned in to the wall."""
        achse = eins(achse)
        u, v = quer(achse)
        s = r if s is None else s
        kreis = np.array([u * cos(tau * i / n) + v * sin(tau * i / n) for i in range(n)])
        q = [
            np.asarray(mitte) + achse * y + kreis * x
            for y, x in ((-h / 2, r + dick * 0.6), (h * 0.42, s + dick * 0.6), (h / 2, s - dick))
        ]
        self.haut(q, farbe, stoff)

    def profil(self, farbe, *ringe, n=16, stoff=None, um=None, laengs=True, mitte=(0, 0, 0), form=None, innen=False):
        """Turned on the wheel around Y, open at both ends."""
        g = np.array(
            [[np.array(mitte) + h * Y + r * (X * cos(-i * tau / n) + Z * sin(-i * tau / n)) for i in range(n)] for h, r in ringe]
        )
        self.haut(form(g) if form else g, farbe, stoff, um=um, laengs=laengs, innen=innen)
        return g

    def brett(self, mitte, mass, farbe, stoff=None, fase=None, dreh=None, wackel=0.0, kopf=None, uv=None):
        """A board. The bevels are lit softly between their neighbours, so the edge looks worn."""
        mass = np.array(mass, dtype=float)
        h = mass / 2
        if fase is None:
            fase = min(0.004, 0.22 * mass.min())
        f = np.minimum(fase, h * 0.8)
        dreh = np.eye(3) if dreh is None else dreh
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        lang = int(np.argmax(mass))
        los = self.versatz()
        zahl = {}
        ecken = np.array([[a, b, c] for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)], dtype=float)
        ruck = np.array([rauschen(e * 1.7, self.teil * 1.7 + i * np.arange(1, 4)) for i, e in enumerate(ecken)])
        for achse in range(3):
            rest = [i for i in range(3) if i != achse]
            # The grain follows the longest side.
            if rest[1] == lang:
                rest = rest[::-1]
            stirn = achse == lang and stoff in ("holz", "rinde", "dauben") and mass[achse] > 1.6 * mass[rest].max()
            s = (kopf or "schnitt") if stirn else stoff
            for vz in (-1, 1):
                p, t = [], []
                for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    e = np.zeros(3)
                    e[achse], e[rest[0]], e[rest[1]] = vz, a, b
                    j = int(((e + 1) / 2) @ [4, 2, 1])
                    q = e * h
                    q[rest] -= e[rest] * f[rest]
                    q = q + ruck[j] * wackel
                    p.append(np.asarray(mitte) + dreh @ q)
                    if stirn:
                        weite = 2.6 * mass[rest].max()
                        t.append(0.5 + (np.array([q[rest[0]], q[rest[1]]]) + mass[rest].max() * (los - 0.5)) / weite)
                    else:
                        t.append(np.array([q[rest[0]], q[rest[1]]]) * KACHEL[s] + los + 0.37 * achse + 0.21 * vz)
                    zahl[j, achse] = len(self.p) + len(p) - 1
                if uv is not None and not stirn:
                    t = uv(np.array(p), achse, vz)
                n = np.zeros(3)
                n[achse] = vz
                k = self.ecken(p, dreh @ n, farbe, t, s)
                self.i.extend([k, k + 1, k + 2, k, k + 2, k + 3])

        def dazu(*q):
            for i in range(2, len(q)):
                self.i.extend([q[0], q[i - 1], q[i]])

        if self.grob:
            return
        for achse in range(3):
            a, b = [i for i in range(3) if i != achse]
            schritt = [4, 2, 1][achse]
            for j in range(8):
                if j & schritt == 0:
                    dazu(zahl[j, a], zahl[j, b], zahl[j | schritt, b], zahl[j | schritt, a])
        for j in range(8):
            dazu(zahl[j, 0], zahl[j, 1], zahl[j, 2])

    def keil(self, stationen, farbe, stoff=None, enden=(True, True)):
        """Forged iron: four-sided rings, crisp along the edges and soft along the length."""
        g = np.asarray(stationen, dtype=float)
        for i in range(4):
            self.haut(g[:, [i - 1, i]], farbe, stoff, rund=False)
            # Normals of an open sheet do not know the inside.
            k = len(self.p) - 2 * len(g)
            m = np.repeat(g.mean(1), 2, 0)
            n, p = np.array(self.n[k:]), np.array(self.p[k:])
            if (n * (p - m)).sum() < 0:
                self.n[k:] = list(-n)
        for ring, r, an in ((g[0], g[0].mean(0) - g[1].mean(0), enden[0]), (g[-1], g[-1].mean(0) - g[-2].mean(0), enden[1])):
            if an:
                self.deckel(ring, farbe, stoff or STOFF.get(tuple(farbe), "glatt"), eins(r), 5)

    def rund(self, mitte, mass, farbe, n=12, stoff=None, beule=0.0, form=None, dreh=None, achse=1, m=None, licht=None):
        """An egg. form bends its points, beule adds dents."""
        m = m or max(4, n // 2)
        mass = np.array(mass, dtype=float) * np.ones(3)
        g = []
        for j in range(m + 1):
            b = tau * (j / m / 2 - 0.25)
            reihe = []
            for i in range(n):
                a = tau * i / n
                q = np.array([cos(a) * cos(b), sin(b), -sin(a) * cos(b)])
                if achse == 0:
                    q = np.array([q[1], q[0], -q[2]])
                if achse == 2:
                    q = np.array([-q[0], q[2], q[1]])
                reihe.append(q)
            g.append(reihe)
        kugel = np.array(g)
        dehn = 1 + beule * rauschen(kugel * 1.6, self.teil * 2.3 + 1)[..., None] if beule else 1
        g = kugel * dehn * mass
        if form:
            g = form(g)
        if dreh is not None:
            g = g @ np.asarray(dreh).T
        l = 1.0 if licht is None else licht(kugel)
        self.haut(g + np.asarray(mitte), farbe, stoff, licht=l)

    def kissen(self, mitte, mass, farbe, stoff=None, n=5, eckig=4.0, form=None, dreh=None, beule=0.0, laengs=None):
        """A soft box: six patches over a superellipsoid, for bales, loaves and hewn blocks."""
        mass = np.array(mass, dtype=float) / 2
        saat = self.teil * 1.9
        lang = int(np.argmax(mass)) if laengs is None else laengs
        dreh = np.eye(3) if dreh is None else np.asarray(dreh)
        stoff = stoff or STOFF.get(tuple(farbe), "glatt")
        t = np.linspace(-1, 1, n)
        t = np.sign(t) * abs(t) ** 0.72 if eckig > 3 else t

        def ort(q):
            r = (abs(q) ** eckig).sum(-1, keepdims=True) ** (1 / eckig)
            q = q / r
            p = q * mass
            if beule:
                p = p * (1 + beule * rauschen(q * 1.9, saat)[..., None])
            return form(p) if form else p

        for achse in range(3):
            rest = [i for i in range(3) if i != achse]
            if rest[1] == lang:
                rest = rest[::-1]
            for vz in (-1, 1):
                e = np.zeros((n, n, 3))
                e[..., achse] = vz
                e[..., rest[0]], e[..., rest[1]] = t[:, None], t[None]
                if np.cross(np.eye(3)[rest[0]], np.eye(3)[rest[1]])[achse] * vz < 0:
                    e = e[:, ::-1]
                h = 1e-3
                p = ort(e)
                a, b = np.zeros(3), np.zeros(3)
                a[rest[0]], b[rest[1]] = h, h
                # True slope of the surface, also at the seams of the patches.
                normal = np.cross(ort(e + a) - ort(e - a), ort(e + b) - ort(e - b))
                normal *= np.sign((normal * e).sum(-1, keepdims=True) + 1e-12)
                uv = p[..., rest] * KACHEL[stoff] + self.versatz()
                self.haut(np.asarray(mitte) + p @ dreh.T, farbe, stoff, rund=False, uv=uv, normale=eins(normal) @ dreh.T)

    def brocken(self, mitte, mass, farbe, stoff, saat, n=12):
        """A broken lump with true facets."""
        from scipy.spatial import ConvexHull

        p = eins(np.random.default_rng(saat).normal(size=(n, 3)))
        p = np.sign(p) * abs(p) ** 0.8 * np.array(mass) / 2
        for a, b, c in p[ConvexHull(p).simplices]:
            if np.cross(b - a, c - a) @ (a + b + c) < 0:
                b, c = c, b
            self.flaeche(np.array([a, b, c]) + mitte, farbe, stoff=stoff)

    def dazu(self, w, ort=0.0, mass=1.0, dreh=None):
        """Sets another piece into this one."""
        dreh = np.eye(3) if dreh is None else np.asarray(dreh)
        self.i.extend(np.array(w.i) + len(self.p))
        self.p.extend(np.array(w.p) @ dreh.T * mass + ort)
        self.n.extend(np.array(w.n) @ dreh.T)
        for a in ("c", "uv", "l"):
            getattr(self, a).extend(getattr(w, a))

    def schatten(self, boden, weit=0.13):
        """How open each corner lies to the sky, from discs spread over all faces."""
        p, n = np.array(self.p), np.array(self.n)
        d = np.array(self.i).reshape(-1, 3)
        a, b, c = p[d[:, 0]], p[d[:, 1]], p[d[:, 2]]
        f = np.cross(b - a, c - a)
        flaeche = np.linalg.norm(f, axis=1) / 2
        los = np.random.default_rng(5)
        k = los.choice(len(d), 2600, p=flaeche / flaeche.sum())
        s, t = los.random((2, 2600))
        s, t = np.where(s + t > 1, 1 - s, s), np.where(s + t > 1, 1 - t, t)
        q = a[k] + s[:, None] * (b - a)[k] + t[:, None] * (c - a)[k]
        m = eins(f)[k]
        teil = flaeche.sum() / 2600
        aus = np.zeros(len(p))
        for x in range(0, len(p), 512):
            v = q[None] - (p[x : x + 512, None] + n[x : x + 512, None] * 0.004)
            r = np.linalg.norm(v, axis=2) + 1e-9
            v /= r[..., None]
            sicht = np.clip((v * n[x : x + 512, None]).sum(2) - 0.05, 0, 1) * abs((v * m[None]).sum(2))
            aus[x : x + 512] = (sicht * teil / (np.pi * r * r + teil) * np.clip(1 - r / weit, 0, 1)).sum(1)
        offen = np.exp(-1.9 * aus)
        if boden:
            y = p[:, 1] - p[:, 1].min()
            offen *= 1 - 0.55 * np.clip(0.55 - 0.6 * n[:, 1], 0, 1) * np.exp(-y / 0.09)
        return np.clip(offen, 0.12, 1)

    def index(self):
        """All triangles, turned so that they face along their normals."""
        p, n, d = np.array(self.p), np.array(self.n), np.array(self.i).reshape(-1, 3)
        f = np.cross(p[d[:, 1]] - p[d[:, 0]], p[d[:, 2]] - p[d[:, 0]])
        falsch = (f * n[d].sum(1)).sum(1) < 0
        d[falsch] = d[falsch, ::-1]
        return d[np.linalg.norm(f, axis=1) > 1e-10].ravel()

    def fertig(self, boden=False):
        p = np.array(self.p)
        assert np.isfinite(p).all()
        # Drop corners no triangle uses.
        da, i = np.unique(self.index(), return_inverse=True)
        offen = self.schatten(boden)[da]
        mesh = self.datei.netz(
            self.name,
            0,
            i,
            POSITION=p[da],
            NORMAL=eins(np.array(self.n)[da]),
            COLOR_0=np.column_stack([np.array(self.c)[da], offen]),
            TEXCOORD_0=np.array(self.uv)[da],
            TEXCOORD_1=np.column_stack([np.array(self.l)[da], np.zeros(len(da))]),
        )
        self.datei.knoten(self.name, True, mesh=mesh)
