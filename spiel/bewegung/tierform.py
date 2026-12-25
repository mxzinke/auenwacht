"""Turns a beast made of soft solids into meshes for three distances and paints its hide.

A body is a distance field: lofted trunks, tapered limbs, blended into each other, plus a second field for wool.
Ears, horns, eyes and feathers are thin sheets of their own. Meshes, weights and pictures all come from that one field.
"""

import os
import time
from math import ceil

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import distance_transform_edt
from scipy.spatial import cKDTree

from tierkern import TAFEL, _alle, _feld, _locken, _rastern, _reihen, _streuen, _zotten, rauschen, striche

X, Y, Z = np.eye(3)


ANFANG = time.time()


def uhr(was):
    print(f"  {time.time() - ANFANG:6.1f} s  {was}", flush=True)


def eins(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def stufe(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def misch(a, b, t):
    t = np.asarray(t, float)
    a, b = np.asarray(a, float), np.asarray(b, float)
    if t.ndim == 1 and max(a.ndim, b.ndim) >= 1 and (a.shape[-1:] == (3,) or b.shape[-1:] == (3,)):
        t = t[:, None]
    return a + (b - a) * t


def flecken(p, d, saat=1):
    """Points of a skin at least d apart (d may vary from point to point)."""
    p = p[np.random.default_rng(saat).permutation(len(p))]
    r = np.broadcast_to(np.asarray(d(p) if callable(d) else d, float), (len(p),)).copy()
    z = ((p - p.min(0)) / r.max()).astype(np.int64)
    return p[_streuen(p, r, z, z.max(0) + 1, 0)]


class Teil:
    """A thin piece of its own: positions, normals, triangles, two coordinates, weights and a name to paint by."""

    def __init__(self, name, p, n, tri, st, knochen):
        self.name, self.p, self.n, self.tri, self.st = name, np.asarray(p, float), eins(n), np.asarray(tri), np.asarray(st, float)
        # The front of a triangle is the side its normals point to.
        t, p = self.tri, self.p
        if len(t):
            f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
            falsch = np.einsum("ij,ij->i", f, self.n[t].mean(1)) < 0
            self.tri = np.where(falsch[:, None], t[:, ::-1], t)
        self.w = knochen if isinstance(knochen, np.ndarray) else np.tile(np.eye(40)[knochen], (len(p), 1))


class Leib:
    def __init__(self, art, gelenke):
        """gelenke: name -> (parent, place); left limbs are mirrored to the right."""
        self.art = art
        self.namen, self.ort, self.vater = [], [], []
        for name, (vater, ort) in gelenke.items():
            self.namen.append(name)
            self.vater.append(self.namen.index(vater) if vater else -1)
            self.ort.append(ort)
        self.ort = np.array(self.ort, float)
        self.solide = []
        self.teile = []
        self.beule = None
        self.wolle_k = 0.012
        self.lupe = []
        self.schaerfe, self.mass = 0.002, 1.0

    def nr(self, name):
        return self.namen.index(name)

    def o(self, name):
        return self.ort[self.nr(name)].copy()

    # Solids
    def _dazu(self, typ, a, rahmen, masse, tafel, k, weg, wolle, knochen, strich, tag):
        self.solide.append(dict(typ=typ, a=a, r=rahmen, m=masse, t=tafel, k=k, v=-1 if weg else 1, g=int(wolle), kn=knochen, s=strich, tag=tag))
        self.gepackt = None

    def kegel(self, a, b, ra, rb, knochen, k=0.03, flach=(1, 1), oben=Y, weg=False, wolle=False, strich=None, tag="", beide=False):
        """A tapered limb from a to b. knochen: one bone or two, for either end."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        l = np.linalg.norm(b - a)
        w = (b - a) / l if l > 1e-6 else Z
        u = np.cross(oben, w)
        if np.linalg.norm(u) < 1e-3:
            u = np.cross(Z, w)
        u = eins(u)
        r = np.column_stack([u, np.cross(w, u), w])
        kn = [knochen] if isinstance(knochen, str) else list(knochen)
        kn = [(i / max(1, len(kn) - 1), self.nr(x)) for i, x in enumerate(kn)]
        self._dazu(0, a, r, [max(l, 1e-6), ra, rb, *flach], np.zeros((TAFEL, 4)), k, weg, wolle, kn, w if strich is None else eins(strich), tag)
        if beide:
            s = np.array([-1.0, 1, 1])
            andere = [self.namen[i].replace("_l", "_r") for _, i in kn]
            self.kegel(a * s, b * s, ra, rb, andere, k, flach, oben, weg, wolle, None if strich is None else np.asarray(strich) * s, tag)

    def kette(self, punkte, radien, knochen, k=0.03, **w):
        """A bent limb. One bone for each point."""
        for i in range(len(punkte) - 1):
            flach = w.get("flach", (1, 1))
            self.kegel(punkte[i], punkte[i + 1], radien[i], radien[i + 1], (knochen[i], knochen[i + 1]), k, **{**w, "flach": flach[i] if isinstance(flach, list) else flach})

    def rumpf(self, a, b, kurve, knochen, k=0.03, e=2.0, oben=Y, wolle=False, strich=None, tag="", weg=False):
        """A trunk from a to b. kurve: place 0..1 -> (above the line, below it, half width[, height of the widest]).

        knochen: list of (place 0..1, bone)."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        l = np.linalg.norm(b - a)
        w = (b - a) / l
        u = eins(np.cross(oben, w))
        r = np.column_stack([u, np.cross(w, u), w])
        t = np.array(sorted(kurve), float)
        v = np.array([(*kurve[x], None)[:4] if len(kurve[x]) == 3 else kurve[x] for x in sorted(kurve)], object)
        v = np.array([[o, un, br, (o + un) / 2 if m is None else m] for o, un, br, m in v], float)
        x = np.linspace(0, 1, TAFEL)
        tafel = np.column_stack([PchipInterpolator(t, v[:, i])(x) for i in range(4)])
        self._dazu(1, a, r, [l, e, 0, 0, 0], tafel, k, weg, wolle, [(q, self.nr(n)) for q, n in knochen], -w if strich is None else eins(strich), tag)

    def packen(self):
        if self.gepackt is None:
            s = self.solide
            self.gepackt = (
                np.array([x["typ"] for x in s]), np.array([x["a"] for x in s], float), np.array([x["r"] for x in s], float),
                np.array([x["m"] for x in s], float), np.array([x["t"] for x in s], float),
            )
            self.rest = np.array([x["k"] for x in s], float), np.array([x["v"] for x in s]), np.array([x["g"] for x in s]), np.array([self.huelle(x) for x in s])
        return self.gepackt, self.rest

    @staticmethod
    def huelle(x):
        l = x["m"][0]
        r = max(x["m"][1:3]) * max(1, *x["m"][3:5]) if x["typ"] == 0 else np.hypot(abs(x["t"][:, :2]).max(), abs(x["t"][:, 2]).max())
        return [*(x["a"] + np.asarray(x["r"])[:, 2] * l / 2), l / 2 + r]

    def gitter(self, zelle):
        """The skin as a fine mesh. Looks closely only where a rough look found something."""
        from skimage.measure import marching_cubes

        h = np.array([self.huelle(x) for x in self.solide if x["v"] > 0])
        lo, hi = (h[:, :3] - h[:, 3:]).min(0) - 5 * zelle, (h[:, :3] + h[:, 3:]).max(0) + 5 * zelle
        m = 4
        n = np.ceil((hi - lo) / (zelle * m)).astype(int) + 1
        grob = lo + np.stack(np.meshgrid(*[np.arange(i) for i in n], indexing="ij"), -1).reshape(-1, 3) * zelle * m
        g = self.abstand(grob).reshape(n)
        nah = abs(g) < zelle * m * 2.4
        fein = np.repeat(np.repeat(np.repeat(g, m, 0), m, 1), m, 2).astype(np.float32)
        ort = np.argwhere(np.repeat(np.repeat(np.repeat(nah, m, 0), m, 1), m, 2))
        # A rough point stands for the cells around it.
        fein[tuple(ort.T)] = self.abstand(lo + (ort - m // 2) * zelle)
        p, tri, _, _ = marching_cubes(fein, 0.0, spacing=(zelle,) * 3)
        return p + lo - m // 2 * zelle, tri[:, ::-1]

    def felder(self, p, beule=True):
        p = np.ascontiguousarray(p, float)
        g, r = self.packen()
        d0, d1 = np.empty(len(p)), np.empty(len(p))
        _feld(p, *g, *r, d0, d1)
        if beule and self.beule is not None and len(d1):
            nah = np.flatnonzero(abs(d1) < 0.12)
            if len(nah):
                d1[nah] -= self.beule(p[nah])
        return d0, d1

    def abstand(self, p, beule=True):
        d0, d1 = self.felder(p, beule)
        k = self.wolle_k
        h = np.maximum(k - abs(d0 - d1), 0) / k
        # Nobody reaches below the ground: soles are flat.
        return np.maximum(np.minimum(d0, d1) - h * h * k * 0.25, 0.0012 - p[:, 1])

    def neigung(self, p, e=0.002, beule=True):
        """Outward normal of the field, and its slope."""
        v = np.array([[1, -1, -1], [-1, -1, 1], [-1, 1, -1], [1, 1, 1.0]])
        d = self.abstand((p[None] + v[:, None] * e).reshape(-1, 3), beule).reshape(4, -1)
        g = np.einsum("ki,kn->ni", v, d) / (4 * e)
        l = np.linalg.norm(g, axis=1, keepdims=True)
        return g / np.maximum(l, 1e-9), l[:, 0]

    def anlegen(self, p, schritte=4, beule=True, weit=0.03):
        """Moves points onto the skin."""
        p = p.copy()
        for _ in range(schritte):
            n, l = self.neigung(p, beule=beule)
            p -= n * np.clip(self.abstand(p, beule) / np.maximum(l, 0.35), -weit, weit)[:, None]
        return p

    def treffer(self, von, richtung):
        """Where a ray from inside leaves the skin."""
        von, richtung = np.asarray(von, float), eins(richtung)
        t = np.linspace(0, 0.6, 1200)
        d = self.abstand(von + richtung * t[:, None])
        i = np.flatnonzero(d > 0)
        return von + richtung * t[i[0] if len(i) else 0]

    # Sheets
    def augen(self, ort, r, knochen="head", richtung=None, tief=0.35):
        """Eyes on both sides; ort lies near the skin on the left. st of the front: a disc of radius one."""
        ort = np.asarray(ort, float)
        n, _ = self.neigung(ort[None], 0.006)
        blick = eins(n[0] if richtung is None else richtung)
        self.auge = (ort - blick * r * tief, r, blick)
        for s in (1, -1):
            sp = np.array([s, 1, 1.0])
            m, b = self.auge[0] * sp, blick * sp
            u = eins(np.cross(Y, b))
            v = np.cross(b, u)
            reihen, ecken = 5, 12
            p, st = [b], [[0, 0]]
            for i in range(1, reihen + 1):
                w = i / reihen * 1.9
                for j in range(ecken):
                    f = 2 * np.pi * j / ecken
                    p.append(b * np.cos(w) + (u * np.cos(f) + v * np.sin(f)) * np.sin(w))
                    st.append([i / reihen * 1.9 * np.cos(f), i / reihen * 1.9 * np.sin(f)])
            tri = [[0, 1 + j, 1 + (j + 1) % ecken] for j in range(ecken)]
            for i in range(reihen - 1):
                for j in range(ecken):
                    a, c = 1 + i * ecken + j, 1 + i * ecken + (j + 1) % ecken
                    tri += [[a, a + ecken, c + ecken], [a, c + ecken, c]]
            p = np.array(p)
            self.teile.append(Teil("auge", m + p * r, p, tri, st, self.nr(knochen)))

    def blatt(self, name, wurzel, spitze, breit, normale, knochen, biegen=0.0, hohl=0.0, form=None, lang=5, quer=4, beide=False, dreh=0.0, dick=0.0):
        """A leaf: ear, feather, comb. form(t) gives the half width along it; hohl cups it, biegen bends it to the normal.

        knochen: one bone, or a list of (place, bone). dick gives it a back of its own."""
        a, b = np.asarray(wurzel, float), np.asarray(spitze, float)
        w = b - a
        l = np.linalg.norm(w)
        w = w / l
        n = np.asarray(normale, float)
        n = eins(n - w * (n @ w))
        q = np.cross(n, w)
        form = form or (lambda t: np.sqrt(np.clip(4 * t * (1 - t), 0, 1)))
        t, s = np.linspace(0, 1, lang + 1), np.linspace(-1, 1, quer + 1)
        tt, ss = [x.ravel() for x in np.meshgrid(t, s, indexing="ij")]
        f = np.array([form(x) for x in tt]) * breit

        def flaeche(tt, ss, f, tiefe):
            c = np.cos(dreh * tt)[:, None], np.sin(dreh * tt)[:, None]
            qq, nn = q * c[0] + n * c[1], n * c[0] - q * c[1]
            hoch = biegen * l * tt**2 + hohl * f * (ss**2 - 0.5) - tiefe * np.sqrt(np.clip(1 - ss**2, 0, 1)) * np.sqrt(np.clip(4 * tt * (1 - tt), 0, 1) * 0.8 + 0.2)
            return a + w * (tt * l)[:, None] + qq * (ss * f)[:, None] + nn * hoch[:, None]

        def netz(tiefe, dreht):
            p = flaeche(tt, ss, f, tiefe)
            g = p.reshape(lang + 1, quer + 1, 3)
            dt = np.gradient(g, axis=0)
            ds = np.gradient(g, axis=1)
            nn = np.cross(ds, dt)
            leer = np.linalg.norm(nn, axis=2) < 1e-10
            nn[leer] = n
            nn = eins(nn)
            nn *= np.sign((nn @ n).mean()) or 1
            tri = []
            for i in range(lang):
                for j in range(quer):
                    e = i * (quer + 1) + j
                    tri += [[e, e + quer + 1, e + quer + 2], [e, e + quer + 2, e + 1]]
            return p, nn.reshape(-1, 3) * (-1 if dreht else 1), np.array(tri)

        kn = [(0, knochen), (1, knochen)] if isinstance(knochen, str) else list(knochen)
        for sp in (1, -1) if beide else (1,):
            namen = [self.nr(x if sp > 0 else x.replace("_l", "_r")) for _, x in kn]
            gewicht = np.zeros((len(tt), 40))
            orte = np.array([o for o, _ in kn])
            for i in range(len(kn)):
                gewicht[:, namen[i]] += np.interp(tt, orte, np.eye(len(kn))[i])
            m = np.array([sp, 1, 1.0])
            for tiefe, dreht, hinten in ((0.0, False, ""), (dick, True, "_hinten")) if dick else ((0.0, False, ""),):
                p, nn, tri = netz(tiefe, dreht)
                tri = tri[np.linalg.norm(np.cross(p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]]), axis=1) > 1e-10]
                self.teile.append(Teil(name + hinten, p * m, nn * m, tri, np.column_stack([tt, ss]), gewicht))

    def rohr(self, name, punkte, radien, knochen, ecken=8, flach=1.0, beide=False, oben=Y, spitz=True):
        """A bent tube for horns, beaks and toes."""
        p = np.asarray(punkte, float)
        r = np.asarray(radien, float)
        t = eins(np.gradient(p, axis=0))
        u = eins(np.cross(oben, t[0]) if abs(t[0] @ oben) < 0.95 else np.cross(Z, t[0]))
        ringe, norm = [], []
        for i in range(len(p)):
            u = eins(u - t[i] * (u @ t[i]))
            v = np.cross(t[i], u)
            f = np.linspace(0, 2 * np.pi, ecken + 1)
            q = u * np.cos(f)[:, None] + v * flach * np.sin(f)[:, None]
            ringe.append(p[i] + q * r[i])
            norm.append(eins(u * np.cos(f)[:, None] * flach + v * np.sin(f)[:, None]))
        g = np.array(ringe).reshape(-1, 3)
        st = np.array([[i / (len(p) - 1), j / ecken] for i in range(len(p)) for j in range(ecken + 1)])
        tri = []
        for i in range(len(p) - 1):
            for j in range(ecken):
                e = i * (ecken + 1) + j
                tri += [[e, e + 1, e + ecken + 2], [e, e + ecken + 2, e + ecken + 1]]
        tri = np.array(tri)
        tri = tri[np.linalg.norm(np.cross(g[tri[:, 1]] - g[tri[:, 0]], g[tri[:, 2]] - g[tri[:, 0]]), axis=1) > 1e-11]
        kn = [(0, knochen), (1, knochen)] if isinstance(knochen, str) else list(knochen)
        for sp in (1, -1) if beide else (1,):
            w = np.zeros((len(g), 40))
            for i in range(len(kn)):
                w[:, self.nr(kn[i][1] if sp > 0 else kn[i][1].replace("_l", "_r"))] += np.interp(st[:, 0], [o for o, _ in kn], np.eye(len(kn))[i])
            m = np.array([sp, 1, 1.0])
            self.teile.append(Teil(name, g * m, np.array(norm).reshape(-1, 3) * m, tri, st, w))

    # Meshing
    def warp(self, p):
        """The head counts for more, in triangles and in paint."""
        aus = p.copy()
        for m, weit, mal in self.lupe:
            d = p - m
            r = np.linalg.norm(d, axis=1) / weit
            # Swells inside and only shoves what lies beyond: nothing is ever squeezed.
            x = np.linspace(0, 1.7, 200)
            mehr = np.interp(r, x, np.cumsum(1 - stufe(0.75, 1.7, x)) * x[1]) * (mal - 1)
            aus += d * (mehr / np.maximum(r, 1e-6))[:, None]
        return aus

    def netz(self, zelle, zahl):
        import fast_simplification
        p, tri = self.gitter(zelle)
        q = self.warp(p)
        aus_q, aus_tri = fast_simplification.simplify(q.astype(np.float32), tri.astype(np.int32), target_count=min(zahl, len(tri)), agg=4)
        while len(aus_tri) > zahl * 1.15:
            davor = len(aus_tri)
            aus_q, aus_tri = fast_simplification.simplify(aus_q, aus_tri.astype(np.int32), target_count=zahl, agg=9)
            if len(aus_tri) > davor * 0.95:
                break
        # Undo the magnifying glass over the nearest fine points.
        _, i = cKDTree(q).query(aus_q)
        p = self.anlegen(p[i], 3)
        t = aus_tri
        flach = np.linalg.norm(np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]), axis=1) > 1e-9
        t = t[flach]
        # Outside is outside.
        n, _ = self.neigung(p, 0.004)
        f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        falsch = np.einsum("ij,ij->i", f, n[t].mean(1)) < 0
        if falsch.mean() > 0.5:
            t = t[:, ::-1]
        ids, t = np.unique(t.ravel(), return_inverse=True)
        return p[ids], t.reshape(-1, 3)

    def bezug(self, p, weich_=0.012):
        """How much every solid has to say at a point, and how far along it lies."""
        g, r = self.packen()
        d, l = np.empty((len(p), len(self.solide))), np.empty((len(p), len(self.solide)))
        _alle(np.ascontiguousarray(p, float), *g, d, l)
        d[:, r[1] < 0] = 9
        w = np.exp(-np.clip(d - d.min(1, keepdims=True), 0, 1) / weich_)
        return w / w.sum(1, keepdims=True), np.clip(l, 0, 1)

    def gewichte(self, p, weich_=0.012):
        w, l = self.bezug(p, weich_)
        aus = np.zeros((len(p), 40))
        for i, x in enumerate(self.solide):
            if x["v"] < 0:
                continue
            orte = [o for o, _ in x["kn"]]
            for j, (_, b) in enumerate(x["kn"]):
                aus[:, b] += w[:, i] * (np.interp(l[:, i], orte, np.eye(len(orte))[j]) if len(orte) > 1 else 1)
        return aus

    def hautpunkte(self, p, e):
        """All a painter wants to know about points on the skin."""
        n, _ = self.neigung(p, e)
        d0, d1 = self.felder(p)
        w, l = self.bezug(p, 0.006)
        zu = np.zeros(len(p))
        for t, g in ((0.02, 0.3), (0.05, 0.3), (0.11, 0.25), (0.22, 0.15)):
            t *= self.mass
            zu += g * np.clip(1 - self.abstand(p + n * t, False) / t, 0, 1.4)
        k = Punkte(p=p, n=n, d0=d0, d1=d1, zu=np.clip(zu, 0, 1), w=w, l=l, leib=self, f=self.fluss(p, n))
        k.tag = lambda *namen: w[:, [i for i, x in enumerate(self.solide) if x["tag"] in namen]].sum(1)
        return k

    def malen(self, s, q, qn, nr, st):
        """Colour with mask, and the fine normal, for points q on the coarse mesh."""
        farbe, nf = np.zeros((len(q), 4)), qn.copy()
        k = np.flatnonzero(nr < 0)
        if len(k):
            p = self.anlegen(q[k], 3, weit=0.02)
            haut = self.hautpunkte(p, self.schaerfe)
            n = haut.n
            c, h = s["maler"].haut(haut)
            farbe[k] = c
            if h is not None:
                e = self.schaerfe * 0.6
                u = eins(np.cross(n, np.where(abs(n[:, :1]) < 0.8, [[1.0, 0, 0]], [[0, 1.0, 0]])))
                v = np.cross(n, u)
                hu = (h(p + u * e, n) - h(p - u * e, n)) / (2 * e)
                hv = (h(p + v * e, n) - h(p - v * e, n)) / (2 * e)
                nf[k] = eins(n - u * np.clip(hu, -1.2, 1.2)[:, None] - v * np.clip(hv, -1.2, 1.2)[:, None])
            else:
                nf[k] = n
        for i, t in enumerate(s["teile"]):
            k = np.flatnonzero(nr == i)
            if len(k):
                farbe[k] = s["maler"].teil(t.name, Punkte(p=q[k], n=qn[k], st=st[k], s=st[k, 0], t=st[k, 1], nr=i, leib=self, stufe=s["stufe"], name=s["name"], links=t.p[:, 0].mean() > 0))
        farbe[:, :3] = np.clip(farbe[:, :3], 0, 255) / 255
        return np.clip(farbe, 0, 1), nf

    def fluss(self, p, n):
        w, _ = self.bezug(p, 0.02)
        f = w @ np.array([x["s"] for x in self.solide])
        f = f - n * np.einsum("ij,ij->i", f, n)[:, None]
        return eins(f + 1e-6)


class Zotten:
    """Locks of hair, curls or feathers scattered over a skin."""

    def __init__(self, leib, d, lang, breit, art="haar", saat=3, wo=None, weit=1.0, fluss=None):
        p = flecken(leib.fein if wo is None else leib.fein[wo(leib.fein)], d, saat)
        self.p = p
        self.n, _ = leib.neigung(p, 0.004)
        self.f = leib.fluss(p, self.n) if fluss is None else fluss(p, self.n)
        self.lang = np.broadcast_to(np.asarray(lang(p) if callable(lang) else lang, float), (len(p),)).copy()
        self.breit = np.broadcast_to(np.asarray(breit(p) if callable(breit) else breit, float), (len(p),)).copy()
        self.los = np.random.default_rng(saat).random(len(p))
        # A lock starts ahead of its seed.
        self.start = p - self.f * self.lang[:, None] * 0.5 if art != "locke" else p
        self.art, self.weit = art, weit
        self.baum = cKDTree(p)
        uhr(f"{len(p)} Zotten")

    def nachbarn(self, p):
        return self.baum.query(p, 14 if self.art != "locke" else 10, workers=2)[1]

    def __call__(self, p, n, nb=None):
        nb = self.nachbarn(p) if nb is None else nb
        aus = np.zeros((len(p), 4))
        if self.art == "locke":
            _locken(p, nb, self.p, self.n, self.f, self.weit, self.los, aus)
        else:
            _zotten(p, n, nb, self.start, self.n, self.f, self.lang, self.breit, 0 if self.art == "haar" else 1, self.los, aus)
        return aus


def beulen(leib, d, hoch, wo=None, saat=5, rund=1.0):
    """Round cushions over the wool, as real shape."""
    p = leib.fein if wo is None else leib.fein[wo(leib.fein)]
    s = flecken(p, d, saat)
    los = np.random.default_rng(saat).random(len(s))
    baum = cKDTree(s)
    reich = (d if not callable(d) else d(s)) * rund

    def f(p):
        a, i = baum.query(p, 4, workers=2)
        r = np.broadcast_to(reich, (len(s),))[i] * (0.8 + 0.4 * los[i])
        q = np.sqrt(np.clip(1 - (a / r) ** 2, 0, 1)) * (0.75 + 0.5 * los[i])
        return hoch * np.sort(q, 1)[:, -1]

    return f


# Pictures
def rastern(uv, tri, breit, hoch):
    """For each pixel the triangle and its two weights, a little over the edge."""
    nr = np.full((hoch, breit), -1, np.int32)
    ab = np.zeros((hoch, breit, 2), np.float32)
    _rastern(uv * [breit, hoch], tri.astype(np.int64), nr, ab)
    return nr, ab


def tangenten(p, n, uv, tri):
    e1, e2 = p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]]
    d1, d2 = uv[tri[:, 1]] - uv[tri[:, 0]], uv[tri[:, 2]] - uv[tri[:, 0]]
    det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]
    vz = np.sign(det)
    t = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * vz[:, None]
    b = (e2 * d1[:, :1] - e1 * d2[:, :1]) * vz[:, None]
    ts, bs = np.zeros_like(p), np.zeros_like(p)
    for i in range(3):
        np.add.at(ts, tri[:, i], t)
        np.add.at(bs, tri[:, i], b)
    ts = ts - n * np.einsum("ij,ij->i", ts, n)[:, None]
    leer = np.linalg.norm(ts, axis=1) < 1e-12
    ts[leer] = np.cross(n[leer], [0.3, 0.8, 0.5])
    ts = eins(ts)
    # Green points up in the picture, against v.
    w = np.where(np.einsum("ij,ij->i", np.cross(n, ts), -bs) < 0, -1.0, 1.0)
    return np.column_stack([ts, w])


class Punkte:
    """Everything a painter may ask about a set of points."""

    def __init__(self, **w):
        self.__dict__.update(w)


def bauen(wesen, breit, hoch):
    """wesen: list of (variant name, body, painter, triangles for three distances, cell). All share one picture of the given size."""
    import xatlas

    stuecke = []
    for name, leib, maler, zahlen, zelle in wesen:
        for stufe_, zahl in enumerate(zahlen[:1] if os.environ.get("ENTWURF") else zahlen):
            teile = [t for t in leib.teile if stufe_ < 2 or t.name in getattr(leib, "fern", ())]
            if stufe_:
                teile = [groeber(t, stufe_) for t in teile]
            if stufe_ == 2:
                teile = [groeber(t, 2) for t in teile]
            rest = max(60, zahl - sum(len(t.tri) for t in teile))
            p, tri = leib.netz(zelle * (1, 1.25, 1.8)[stufe_], rest)
            n, _ = leib.neigung(p, (0.004, 0.008, 0.02)[stufe_])
            w = leib.gewichte(p)
            nr = np.full(len(p), -1)
            st = np.zeros((len(p), 2))
            for i, t in enumerate(teile):
                tri = np.vstack([tri, t.tri + len(p)])
                p, n, w = np.vstack([p, t.p]), np.vstack([n, t.n]), np.vstack([w, t.w])
                nr, st = np.r_[nr, np.full(len(t.p), i)], np.vstack([st, t.st])
            uhr(f"Netz {name} {stufe_}")
            stuecke.append(dict(name=name, stufe=stufe_, leib=leib, maler=maler, teile=teile, p=p, n=n, w=w, tri=tri, nr=nr, st=st))
    # The far ones need less paint.
    mass = (1.0, 0.42, 0.2)

    atlas = xatlas.Atlas()
    for s in stuecke:
        atlas.add_mesh((s["leib"].warp(s["p"]) * mass[s["stufe"]] * getattr(s["leib"], "farbdichte", 1.0)).astype(np.float32), s["tri"].astype(np.uint32), s["n"].astype(np.float32))
    c = xatlas.ChartOptions()
    c.max_cost = 3.0
    c.normal_deviation_weight = 1.2
    o = xatlas.PackOptions()
    # Only the charts are wanted, they are laid out below.
    o.resolution, o.texels_per_unit, o.padding, o.create_image = 0, 60, 0, False
    atlas.generate(c, o)
    uhr("Zuschnitt")
    stuecke_uv = []
    for i in range(len(stuecke)):
        vm, tri, uv = atlas.get_mesh(i)
        stuecke_uv.append([vm, tri.astype(int), np.asarray(uv, float) * [atlas.width, atlas.height] / 60])
    legen(stuecke_uv, breit, hoch)
    farbe = np.zeros((hoch, breit, 4), np.float32)
    normal = np.zeros((hoch, breit, 3), np.float32)
    normal[:] = (0.5, 0.5, 1)
    belegt = np.zeros((hoch, breit), bool)
    netze = {}
    for i, s in enumerate(stuecke):
        vm, tri, uv = stuecke_uv[i]
        p, n, w = s["p"][vm], eins(s["n"][vm]), s["w"][vm]
        nr, st = s["nr"][vm], s["st"][vm]
        t = tangenten(p, n, uv, tri)
        welche, ab = rastern(uv, tri, breit, hoch)
        ja = welche >= 0
        ecke = tri[welche[ja]]
        b = np.column_stack([1 - ab[ja].sum(1), ab[ja]]).astype(float)

        def an(x):
            return np.einsum("ij,ijk->ik", b, x[ecke])

        q, qn, qt = an(p), eins(an(n)), an(t[:, :3])
        qt = eins(qt - qn * np.einsum("ij,ij->i", qt, qn)[:, None])
        qb = np.cross(qn, qt) * t[ecke[:, 0], 3:]
        f, nf = s["leib"].malen(s, q, qn, nr[ecke[:, 0]], an(st))
        farbe[ja] = f
        nf = np.column_stack([np.einsum("ij,ij->i", nf, x) for x in (qt, qb, qn)])
        nf[:, 2] = np.maximum(nf[:, 2], 0.25)
        normal[ja] = eins(nf) * 0.5 + 0.5
        belegt |= ja
        g = w[:, :]
        vier = np.argsort(-g, axis=1)[:, :4]
        gw = np.take_along_axis(g, vier, 1)
        gw[gw < 0.02] = 0
        gw /= gw.sum(1, keepdims=True)
        zeichen = np.zeros((len(p), 4))
        zeichen[:, 3] = 1
        for k, teil in enumerate(s["teile"]):
            if teil.name == "auge":
                m = nr == k
                zeichen[m] = np.column_stack([st[m, 1] * 0.25 + 0.5, st[m, 0] * 0.25 + 0.5, 0 * st[m, 0], 0 * st[m, 0]])
        kurz = (s["name"] + "_" if s["name"] else "") + str(s["stufe"])
        netze[kurz] = dict(p=p, n=n, t=t, uv=uv, j=np.where(gw > 0, vier, 0).astype("u1"), w=gw, c=zeichen, i=tri)
        uhr(f"{kurz}: {len(tri)} Dreiecke, {len(p)} Ecken, {ja.sum()} Punkte")
    # Paint runs over the edges, so no seam shows from afar.
    i = distance_transform_edt(~belegt, return_distances=False, return_indices=True)
    return netze, farbe[i[0], i[1]], normal[i[0], i[1]]


def legen(teile, breit, hoch, rand=3):
    """Lays all cut pieces into the picture, as large as they go. Changes the uv to 0..1."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    kaesten, wo = [], []
    for i, (vm, tri, uv) in enumerate(teile):
        a, b = tri[:, [0, 1, 2]].ravel(), tri[:, [1, 2, 0]].ravel()
        n, nr = connected_components(coo_matrix((np.ones(len(a)), (a, b)), shape=(len(uv),) * 2), directed=False)
        ordnung = np.argsort(nr, kind="stable")
        for ids in np.split(ordnung, np.flatnonzero(np.diff(nr[ordnung])) + 1):
            q = uv[ids] - uv[ids].mean(0)
            # Turned so that its box is small and lies flat.
            w = np.linspace(0, np.pi, 24, endpoint=False)
            x = q[:, :1] * np.cos(w) + q[:, 1:] * np.sin(w)
            y = -q[:, :1] * np.sin(w) + q[:, 1:] * np.cos(w)
            f = np.ptp(x, axis=0) * np.ptp(y, axis=0) + (np.ptp(y, axis=0) > np.ptp(x, axis=0)) * 1e3
            k = f.argmin()
            q = np.column_stack([x[:, k], y[:, k]])
            uv[ids] = q - q.min(0)
            kaesten.append(np.ptp(q, axis=0))
            wo.append((i, ids))
    kaesten = np.array(kaesten)
    lo = (breit * hoch * 0.3 / kaesten.prod(1).sum()) ** 0.5
    hi = lo * 1.9
    for _ in range(13):
        m = (lo + hi) / 2
        platz = _reihen(np.ceil(kaesten * m + 2 * rand).astype(np.int64), breit, hoch)
        lo, hi = (m, hi) if platz[0, 0] >= 0 else (lo, m)
    platz = _reihen(np.ceil(kaesten * lo + 2 * rand).astype(np.int64), breit, hoch)
    for (i, ids), p in zip(wo, platz):
        teile[i][2][ids] = (teile[i][2][ids] * lo + p + rand) / [breit, hoch]
    uhr(f"{len(wo)} Stücke, {lo:.0f} Punkte je Meter, {(kaesten.prod(1).sum() * lo * lo) / breit / hoch:.0%} belegt")


def groeber(t, stufe_):
    """Every other row of a sheet for the middle distance."""
    if t.name == "auge" and stufe_ == 1:
        # The front cap with half the corners.
        i = np.r_[0, [1 + r * 12 + j for r in (2, 4) for j in range(0, 12, 2)]]
        tri = [[0, 1 + j, 1 + (j + 1) % 6] for j in range(6)]
        for j in range(6):
            a, c = 1 + j, 1 + (j + 1) % 6
            tri += [[a, a + 6, c + 6], [a, c + 6, c]]
        neu = Teil(t.name, t.p[i], t.n[i], tri, t.st[i], t.w[i])
        return neu
    s = np.unique(np.round(t.st[:, 0], 6))
    q = np.unique(np.round(t.st[:, 1], 6))
    if len(s) * len(q) != len(t.p) or t.name == "auge":
        return t
    si, qi = np.arange(0, len(s), 2), np.arange(0, len(q), 2)
    if si[-1] != len(s) - 1:
        si = np.r_[si, len(s) - 1]
    if qi[-1] != len(q) - 1:
        qi = np.r_[qi, len(q) - 1]
    if len(si) < 2 or len(qi) < 2:
        return t
    i = (si[:, None] * len(q) + qi).ravel()
    m = len(qi)
    tri = []
    for a in range(len(si) - 1):
        for b in range(m - 1):
            e = a * m + b
            tri += [[e, e + m, e + m + 1], [e, e + m + 1, e + 1]]
    p = t.p[i]
    tri = np.array(tri)
    tri = tri[np.linalg.norm(np.cross(p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]]), axis=1) > 1e-10]
    return Teil(t.name, p, t.n[i], tri, t.st[i], t.w[i])
