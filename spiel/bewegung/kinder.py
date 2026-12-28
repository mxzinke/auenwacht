"""What makes a child of the small grown-up the base mesh gives: a round face, tousled hair or braids, a hood that fits.

Everything here is in metres of the finished child, after `tracht.kleiden`. How a head looks is one line in HAAR."""

import numpy as np

from ruestung import gitter
from tracht import farbe, matt

HAUT, HAAR_TEIL, GUGEL = 0, 9, 11
KOPF, HALS, BRUST = 6, 5, 4

# Per portrait: how many tufts, how long, how far they stand off, and whether two braids hang down.
HAAR = [
    dict(straehnen=62, lang=0.052, ab=0.62, zoepfe=False),
    dict(straehnen=54, lang=0.044, ab=0.35, zoepfe=False),
    dict(straehnen=40, lang=0.034, ab=0.18, zoepfe=True),
    dict(straehnen=58, lang=0.056, ab=0.55, zoepfe=False),
    dict(straehnen=92, lang=0.046, ab=0.95, zoepfe=False),
    dict(straehnen=40, lang=0.040, ab=0.15, zoepfe=True),
]


def verschweisst(pos):
    """Vertices on a seam of the texture share their place: the number of the place for each."""
    return np.unique(np.round(pos * 5000).astype(np.int64), axis=0, return_inverse=True)[1].ravel()


def gesicht(pos, normal, index, ort, teil, kopf):
    """Smooths the hard fold below the lips, fills the cheeks and makes the nose a button. `ort` is the place in the pattern."""
    x, y, z = ort.T
    haut = (teil == HAUT) & (kopf > 0.5) & (z > 0.03)
    tri = index.reshape(-1, 3)
    if not haut.any():
        return index
    wo = verschweisst(pos)
    m = wo.max() + 1
    # The lips of the base mesh are folded in. In their place comes the even slope from the nose to the chin: how far
    # ahead the skin lies round about, and the paint stays where it was.
    mund = np.exp(-((x / 0.05) ** 4) - ((y - 1.546) / 0.032) ** 4) * haut
    um = haut & (abs(x) < 0.12) & (y > 1.47) & (y < 1.64)
    px, py, pz = pos[um].T
    vorn = np.array([pz[(px - a) ** 2 + (py - b) ** 2 < 0.008**2].max() for a, b in zip(px, py)])
    for k in np.flatnonzero(mund > 0.02):
        g = np.exp(-((px - pos[k, 0]) ** 2 + (py - pos[k, 1]) ** 2) / 0.012**2)
        pos[k, 2] += (np.dot(g, vorn) / g.sum() - 0.002 - pos[k, 2]) * mund[k]
    # Full cheeks, a short snub nose, a small round chin.
    for s in (-1, 1):
        b = np.exp(-((x - s * 0.047) / 0.026) ** 2 - ((y - 1.562) / 0.03) ** 2) * haut
        pos[:, 0] += s * 0.0075 * b
        pos[:, 2] += 0.0065 * b
    nase = np.exp(-((x / 0.017) ** 2) - ((y - 1.588) / 0.026) ** 2) * haut
    pos[:, 2] -= 0.0035 * nase
    pos[:, 1] += 0.0025 * nase
    pos[:, 2] += 0.004 * np.exp(-((x / 0.02) ** 2) - ((y - 1.512) / 0.014) ** 2) * haut
    drin = haut[tri].all(1)
    n = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
    vorwaerts = (n * normal[tri].sum(1)).sum(1) > 0
    falte = drin & (mund[tri].mean(1) > 0.6) & ((n[:, 2] < 0.35 * np.linalg.norm(n, axis=1)) | ~vorwaerts)
    tri, n, drin = tri[~falte], n[~falte], drin[~falte]
    s = np.zeros((m, 3))
    for k in range(3):
        np.add.at(s, wo[tri[drin, k]], n[drin])
    s = s[wo]
    l = np.linalg.norm(s, axis=1)
    ok = haut & (l > 1e-12)
    normal[ok] = s[ok] / l[ok, None]
    return tri.ravel()


class Kind:
    """Measures the first child and gives every child what it wears on its head."""

    def __init__(self):
        self.schaedel = self.leib = self.huelle = self.schopf = None

    def messen(self, name, index, stoff, teil):
        """The body and the head everything here has to fit round."""
        if name == "kind0_0":
            nur = np.isin(teil, [1, 4, 5, 22])
            self.leib = tuple(stoff[k][nur] for k in ("POSITION", "JOINTS_0", "WEIGHTS_0"))
            # The slope of a shoulder is one long triangle: its corners alone would let it stick out.
            tri = index.reshape(-1, 3)
            self.huelle = flaechig(stoff["POSITION"], tri[nur[tri[:, 0]] & (stoff["POSITION"][tri, 1].min(1) > 0.5)])
        if name == "kind_k0_0":
            self.schaedel = stoff["POSITION"][np.isin(teil, [HAUT, HAAR_TEIL])]
            self.schaedel = self.schaedel[self.schaedel[:, 1] > 0.93]
            self.schopf = flaechig(stoff["POSITION"], index.reshape(-1, 3)[teil[index.reshape(-1, 3)[:, 0]] == HAAR_TEIL])

    def ausstatten(self, tracht, stufe, index, stoff, teil):
        self.messen(f"{tracht['name']}_{stufe}", index, stoff, teil)
        teile, dazu = set(tracht["teile"]), []
        kopf = tracht["nur"] == "kopf" or stufe == 2
        haar = HAAR[tracht["person"]]
        bedeckt = "hood" in teile or tracht.get("ohne") == "coif"
        if "hood" in teile and tracht.get("ohne") != "hood":
            index = weg(index, teil == GUGEL)
            weit = tracht["nur"] == "hut"
            dazu += gugel(self, stufe, farbe(tracht["schnitt"][4]), weit)
        if kopf and stufe:
            index = weg(index, teil == HAAR_TEIL)
            dazu.append(kappe(self, stufe, stoff, teil, farbe(tracht["haar"])))
        if kopf and stufe < 2:
            nr = tracht["person"] + 1
            dazu += straehnen(stoff, teil, stufe, haar, nr, tracht["haar"], rim(self)[0][2] - 0.012 if bedeckt else -1)
            if bedeckt:
                # Ears and temples lie behind the rim. What the hair only half hides there would flicker through.
                x, y, z = abs(stoff["POSITION"]).T
                hinten = (teil == HAUT) & (z < 0.06) & ((x > 0.08) | (y > 1.1) | (z < 0.03) & (x > 0.055))
                tri = index.reshape(-1, 3)
                # Along the jaw only what lies behind as a whole, or the cheek ends in notches.
                kiefer = y[tri].max(1) < 1.03
                index = tri[~np.where(kiefer, hinten[tri].all(1), hinten[tri].any(1))].ravel()
                if not stufe:
                    einziehen(stoff["POSITION"], teil, *umriss(self, 32, 12), 0.88, 0.014)
            if haar["zoepfe"]:
                dazu += zoepfe(self, stufe, tracht["haar"], bedeckt)
        if tracht["nur"] == "umhang":
            # A cape cut out of the sleeves of the grown-ups hangs in rags on a child.
            index = index[:0]
            dazu.append(kragen(self, stufe, farbe(tracht["schnitt"][1]), 0.70, [0.027, 0.044][stufe]))
        return zusammen(index, stoff, dazu)


def flaechig(p, tri):
    """Points all over these triangles, not only at their corners."""
    g = np.array([(a, b, 4 - a - b) for a in range(5) for b in range(5 - a)]) / 4
    return np.einsum("ga,tax->tgx", g, p[tri]).reshape(-1, 3)


def kappe(kind, stufe, stoff, teil, ton):
    """The hair seen from afar: one closed cap in the outline of the near one. The coarse skull is pushed in below it."""
    e, r = [(14, 6), (12, 3)][stufe - 1]
    q, tief = umriss(kind, e, r, stufe == 2)
    n, tri = gitter(q, True)
    einziehen(stoff["POSITION"], teil, q, tief, 0.86)
    rund = np.repeat(np.linspace(0, 1, r), e)
    uv = kachel(9, 40 + np.tile(np.arange(e), r) * 430 / e, 60 + rund * 260)
    mitte = np.array([0, tief.min(), q[0, :, 2].mean()])
    return stueck(q.reshape(-1, 3), n, tri, uv, ton * (0.92 + 0.14 * rund[:, None]), [KOPF, 0, 0, 0], [1, 0, 0, 0], mitte)


def umriss(kind, e, r, fern=False):
    """Rings round the hair from the crown down to where it ends, and how far down that is in each direction."""
    s = kind.schopf
    # A flap of it lies inside the face.
    s = s[(np.hypot(s[:, 0], s[:, 2] - 0.034) > np.where(s[:, 2] > 0.05, 0.088, 0.055)) | (s[:, 1] > s[:, 1].max() - 0.05)]
    mz, oben = (s[:, 2].min() + s[:, 2].max()) / 2, s[:, 1].max()
    winkel = np.arctan2(s[:, 0], s[:, 2] - mz)
    radius = np.hypot(s[:, 0], s[:, 2] - mz)

    def da(a, breit):
        return abs((winkel - a + np.pi) % (2 * np.pi) - np.pi) < breit

    w = np.arange(e) * 2 * np.pi / e
    tief = np.array([np.percentile(s[da(a, 0.5 * np.pi / e), 1], 6) for a in w])
    if fern:
        # Few corners cut across: the brow stays free.
        tief = np.maximum(tief, 1.165 - 0.05 * np.clip(abs((w + np.pi) % (2 * np.pi) - np.pi) - 0.5, 0, 2))
    t = np.linspace(0, 1, r) ** 1.7
    q = np.zeros((r, e, 3))
    for i in range(r):
        for k, a in enumerate(w):
            y = oben - 0.004 - (oben - 0.004 - tief[k]) * t[i]
            weit = radius[da(a, 0.7 * np.pi / e) & (abs(s[:, 1] - y) < 0.016)].max(initial=0.03) if i else 0.02
            q[i, k] = np.sin(a) * weit, y, mz + np.cos(a) * weit
    return q, tief


def einziehen(p, teil, q, tief, wie, frei=0.0):
    """Pushes the skull in below the hair: `wie` of its width, from `frei` above the line where the hair ends."""
    e = q.shape[1]
    mz, oben = q[0, :, 2].mean(), q[0, 0, 1]
    skalp = np.flatnonzero((teil == HAUT) & (p[:, 1] > tief.min() + frei))
    a = np.arctan2(p[skalp, 0], p[skalp, 2] - mz) % (2 * np.pi)
    hoch = p[skalp, 1] > np.interp(a, np.arange(e + 1) * 2 * np.pi / e, np.append(tief, tief[0])) + frei
    skalp, a = skalp[hoch], a[hoch]
    if not len(skalp):
        return
    y = np.minimum(p[skalp, 1], oben - 0.026)
    k = np.rint(a / (2 * np.pi / e)).astype(int) % e
    hell = np.array([np.interp(-b, -q[:, c, 1], np.hypot(q[:, c, 0], q[:, c, 2] - mz)) for b, c in zip(y, k)]) * wie
    f = np.minimum(1, hell / np.maximum(np.hypot(p[skalp, 0], p[skalp, 2] - mz), 1e-6))
    p[skalp] = np.column_stack([p[skalp, 0] * f, y, mz + (p[skalp, 2] - mz) * f])


def schneiden(index, s, wert, felder):
    """Cuts every triangle where s passes wert, so that a seam runs straight and not from corner to corner.

    `felder`: everything the vertices carry; joints and weights are blended, whole numbers come from the nearer corner."""
    tri = index.reshape(-1, 3)
    neu, aus, a_, b_, t_ = {}, [], [], [], []
    n = len(s)

    def ecke(a, b):
        k = (min(a, b), max(a, b))
        if k not in neu:
            neu[k] = n + len(a_)
            a_.append(k[0]), b_.append(k[1]), t_.append((wert - s[k[0]]) / (s[k[1]] - s[k[0]]))
        return neu[k]

    drauf = s[tri] > wert
    quer = drauf.any(1) & ~drauf.all(1)
    for t, d in zip(tri[quer], drauf[quer]):
        k = int(np.flatnonzero(d)[0] if d.sum() == 1 else np.flatnonzero(~d)[0])
        a, b, c = t[k], t[(k + 1) % 3], t[(k + 2) % 3]
        ab, ac = ecke(a, b), ecke(a, c)
        aus += [(a, ab, ac), (ab, b, c), (ab, c, ac)]
    if not aus:
        return index, felder
    a_, b_, t_ = np.array(a_), np.array(b_), np.array(t_)[:, None]
    fertig = {}
    for k, v in felder.items():
        v = np.asarray(v)
        if k == "JOINTS_0":
            w = np.concatenate([felder["WEIGHTS_0"][a_] * (1 - t_), felder["WEIGHTS_0"][b_] * t_], 1)
            ganz = np.zeros((len(a_), 40))
            np.add.at(ganz, (np.arange(len(a_))[:, None], np.concatenate([v[a_], v[b_]], 1)), w)
            j = np.argsort(-ganz, axis=1)[:, :4].astype(v.dtype)
            g = np.take_along_axis(ganz, j.astype(int), 1)
            fertig[k], fertig["WEIGHTS_0"] = np.concatenate([v, j]), np.concatenate([felder["WEIGHTS_0"], g / g.sum(1, keepdims=True)])
        elif k == "WEIGHTS_0":
            continue
        elif v.dtype.kind in "iu":
            fertig[k] = np.concatenate([v, v[np.where(t_[:, 0] < 0.5, a_, b_)]])
        else:
            t = t_ if v.ndim > 1 else t_[:, 0]
            m = v[a_] * (1 - t) + v[b_] * t
            if k == "NORMAL":
                m /= np.maximum(np.linalg.norm(m, axis=1, keepdims=True), 1e-9)
            fertig[k] = np.concatenate([v, m])
    return np.concatenate([tri[~quer], np.array(aus)]).ravel(), fertig


def weg(index, welche):
    tri = index.reshape(-1, 3)
    return tri[~welche[tri[:, 0]]].ravel()


def zusammen(index, stoff, dazu):
    """Appends the pieces and drops what no triangle uses any more."""
    n = len(stoff["POSITION"])
    teile, tri = [stoff], [index.reshape(-1, 3)]
    for s, t in dazu:
        tri.append(t + n)
        n += len(s["POSITION"])
        teile.append(s)
    alles = {k: np.concatenate([np.asarray(s[k], dtype=np.asarray(stoff[k]).dtype) for s in teile]) for k in stoff}
    ids, neu = np.unique(np.concatenate(tri).ravel(), return_inverse=True)
    return neu, {k: v[ids] for k, v in alles.items()}


def stueck(p, n, tri, uv, ton, j, w, aussen=None):
    """One closed or open sheet as vertices of the figure. `aussen`: a point it has to turn its back on."""
    if aussen is not None and ((p - aussen) * n).sum() < 0:
        n, tri = -n, tri[:, ::-1]
    k = len(p)
    j = np.zeros((k, 4), np.uint8) + np.asarray(j, np.uint8)
    w = np.zeros((k, 4)) + np.asarray(w, float)
    return dict(
        POSITION=p, NORMAL=n, JOINTS_0=j, WEIGHTS_0=w / w.sum(1, keepdims=True), TEXCOORD_0=uv, TEXCOORD_1=np.zeros((k, 2)),
        COLOR_0=np.column_stack([np.zeros((k, 3)) + ton, np.ones(k)]),
    ), tri


def kachel(nr, u, v):
    """Place in the sheet of cloths: tile 8 is plain weave, 9 hair, 10 leather."""
    return (np.column_stack([np.clip(u, 6, 506), np.clip(v, 6, 506)]) + 512 * np.array([nr % 4, nr // 4])) / 2048.0


def rohr(mitte, breit, dick, quer, ecken):
    """A limb of hair or cloth along a line: flat where dick is less than breit."""
    lauf = np.gradient(mitte, axis=0)
    lauf /= np.maximum(np.linalg.norm(lauf, axis=1, keepdims=True), 1e-9)
    a = np.cross(lauf, quer)
    a /= np.maximum(np.linalg.norm(a, axis=1, keepdims=True), 1e-9)
    b = np.cross(a, lauf)
    w = np.arange(ecken) * 2 * np.pi / ecken
    q = mitte[:, None] + a[:, None] * (np.cos(w) * dick[:, None])[..., None] + b[:, None] * (np.sin(w) * breit[:, None])[..., None]
    n, tri = gitter(q, True)
    p = q.reshape(-1, 3)
    # A tube turned the right way has its normals away from its line.
    if ((p - np.repeat(mitte, ecken, 0)) * n).sum() < 0:
        n, tri = -n, tri[:, ::-1]
    return p, n, tri


def haarton(haar, zufall):
    return np.clip(farbe(haar) * zufall.uniform(0.92, 1.14), 0, 1)


def straehne(m, breit, hinaus, stufe, ton, zufall):
    """One tuft along the line m: broad in the middle, a point at the end."""
    n = len(m)
    s = np.linspace(0, 1, n)[:, None]
    dick = breit * np.interp(s[:, 0], [0, 0.25, 0.6, 1], [0.6, 1.0, 0.7, 0.02])
    p, nn, tri = rohr(m, dick, dick * 0.4, np.cross(hinaus, m[-1] - m[0]), 4 if stufe == 0 else 3)
    e = len(p) // n
    # Lit like the head it lies on, not like a wire.
    nn = nn * 0.35 + hinaus
    nn /= np.linalg.norm(nn, axis=1, keepdims=True)
    u, v = zufall.uniform(40, 420) + np.tile(np.arange(e), n) * 5, zufall.uniform(60, 200) + np.repeat(s[:, 0], e) * 190
    return stueck(p, nn, tri, kachel(9, u, v), ton * (0.9 + 0.2 * np.repeat(s, e, 0)), [KOPF, 0, 0, 0], [1, 0, 0, 0])


def verteilt(p, n):
    """n places as far from each other as they get."""
    aus = [int(np.argmax(p[:, 1]))]
    d = np.linalg.norm(p - p[aus[0]], axis=1)
    while len(aus) < min(n, len(p)):
        aus.append(int(np.argmax(d)))
        d = np.minimum(d, np.linalg.norm(p - p[aus[-1]], axis=1))
    return np.array(aus)


def straehnen(stoff, teil, stufe, wie, nr, haar, vor):
    """Tufts all over the cap of hair, longer round its rim, turned out from the whorl. Only what lies ahead of `vor`: the rest is under a hood."""
    zufall = np.random.default_rng(nr)
    da = teil == HAAR_TEIL
    p, n = stoff["POSITION"][da], stoff["NORMAL"][da]
    if not len(p):
        return []
    mitte = np.array([0, (p[:, 1].min() + p[:, 1].max()) / 2, (p[:, 2].min() + p[:, 2].max()) / 2])
    wirbel = np.array([0.012, p[:, 1].max(), mitte[2] - 0.02])
    aus = []
    for k in verteilt(p, wie["straehnen"] if stufe == 0 else wie["straehnen"] // 4):
        if p[k, 2] < vor:
            continue
        hinaus = p[k] - mitte
        hinaus /= np.linalg.norm(hinaus)
        weg_ = p[k] - wirbel
        weg_ -= hinaus * (weg_ @ hinaus)
        weg_ = weg_ / max(np.linalg.norm(weg_), 1e-6) + zufall.normal(0, 0.35, 3)
        # Over the brow it is kept short and to the side, or nobody sees the eyes.
        stirn = p[k, 2] > mitte[2] + 0.055 and p[k, 1] < mitte[1] + 0.055
        # A hood presses it flat.
        richtung = hinaus * (wie["ab"] if vor < 0 else 0.12) + weg_ * 0.8
        if stirn:
            richtung = hinaus * 0.3 + np.array([np.sign(p[k, 0] + 0.01) * 0.75, 0.1, 0.1])
        richtung /= np.linalg.norm(richtung)
        lang = min(wie["lang"], 0.036 if vor > 0 else 1) * zufall.uniform(0.7, 1.25) * (0.75 if stirn else 1)
        fall = np.array([0, -0.55, 0]) + weg_ * 0.15
        # It grows out of the head, bends over and hangs.
        t = np.linspace(0, 1, 5 if stufe == 0 else 3)[:, None]
        m = p[k] - hinaus * 0.004 + richtung * lang * (t - 0.38 * t**2) + fall * lang * t**1.7
        aus.append(straehne(m, zufall.uniform(0.006, 0.01) * (0.65 if stirn else 1) * (1 if stufe == 0 else 1.8), hinaus, stufe, haarton(haar, zufall), zufall))
    return aus


def davor(p, x, y):
    """How far ahead the skin or the cloth lies at this place."""
    return p[np.argsort((p[:, 0] - x) ** 2 + (p[:, 1] - y) ** 2 + (p[:, 2] < 0.02) * 1.0)[:12], 2].max()


def zoepfe(kind, stufe, haar, tief):
    """Two braids from behind the ears over the shoulders to the chest, each with a ribbon and a tuft at its end."""
    s, (p_, _, _) = kind.schaedel, kind.leib
    ohr = np.array([0.094, 1.05])
    aus = []
    n = 13 if stufe == 0 else 5
    for seite in (-1, 1):
        # Round the neck and down the chest, half a finger before the cloth. With a hood they come out of it beside the chin.
        t = np.linspace(0, 1, n)
        if tief:
            x, y, z = seite * np.interp(t, [0, 0.3, 1], [0.046, 0.052, 0.058]), ohr[1] - 0.02 - t * 0.225, np.interp(t, [0, 0.25, 1], [0.03, 0.06, 0.09])
        else:
            x, y, z = seite * np.interp(t, [0, 0.3, 0.5, 1], [0.082, 0.088, 0.08, 0.060]), ohr[1] + 0.045 - t * 0.285, np.interp(t, [0, 0.25, 0.45, 1], [-0.025, 0.0, 0.055, 0.09])
        m = np.column_stack([x + 0 * t, y, z])
        luft = np.array([davor(p_, a, b) if b < 0.965 else -1 for a, b in m[:, :2]]) + (0.036 if tief else 0.013)
        if tief:
            # Over the rim of the hood, not through it.
            luft = np.maximum(luft, np.where(y < 0.985, rim(kind)[0][2] + 0.02, -1))
        for _ in range(3):
            m[:, 2] = np.maximum(m[:, 2], luft)
            m[1:-1, 2] = m[:-2, 2] * 0.25 + m[1:-1, 2] * 0.5 + m[2:, 2] * 0.25
        m[:, 2] = np.maximum(m[:, 2], luft)
        # Three strands, each lies over the next.
        dick = (0.0145 - 0.005 * t) * (1 + (0.24 * np.cos(np.arange(n) * np.pi) if stufe == 0 else 0))
        dick[0] *= 0.6
        p, nn, tri = rohr(m, dick, dick * 0.78, np.array([0, 0, 1.0]), 7 if stufe == 0 else 4)
        e, wechsel = len(p) // n, np.arange(n) % 2
        u, v = 60 + np.tile(np.arange(e), n) * 26 + np.repeat(wechsel, e) * 60, 60 + np.repeat(t, e) * 380
        hell = 0.8 + 0.3 * np.repeat(wechsel, e)[:, None]
        unten = np.repeat(np.clip((0.995 - m[:, 1]) / 0.06, 0, 1), e)
        aus.append(stueck(p, nn, tri, kachel(9, u, v), np.clip(farbe(haar) * hell, 0, 1), [KOPF, BRUST, 0, 0], np.column_stack([1 - unten, unten, 0 * unten, 0 * unten])))
        ende = m[-1]
        for hoch, lang, dicke, ton in ((0.004, 0.012, 0.0145, farbe("a8372a")), (-0.006, 0.03, 0.0125, None)):
            k = np.linspace(0, 1, 4 if stufe == 0 else 3)
            mm = ende + np.column_stack([0 * k, hoch - lang * k, 0 * k])
            breit = dicke * (np.array([0.85, 1, 1, 0.85])[: len(k)] if ton is not None else (1 - 0.85 * k**2))
            p, nn, tri = rohr(mm, breit, breit * 0.8, np.array([0, 0, 1.0]), 7 if stufe == 0 else 4)
            e = len(p) // len(k)
            uv = kachel(8 if ton is not None else 9, 80 + np.tile(np.arange(e), len(k)) * 20, 90 + np.repeat(k, e) * 60)
            aus.append(stueck(p, nn, tri, uv, farbe(haar) * 0.9 if ton is None else ton, [BRUST, 0, 0, 0], [1, 0, 0, 0]))
    return aus


def gewichte(kind, p):
    """The cape goes where the shoulders below it go."""
    p_, j_, w_ = kind.leib
    j, w = np.zeros((len(p), 4), np.uint8), np.zeros((len(p), 4))
    for i, q in enumerate(p):
        nah = np.argsort(((p_ - q) ** 2).sum(1))[:24]
        anteil = np.bincount(j_[nah].ravel().astype(int), w_[nah].ravel().astype(float), 40)
        j[i] = np.argsort(-anteil)[:4]
        w[i] = anteil[j[i]] / anteil[j[i]].sum()
    return j, w


def rahmen(kind):
    """Middle and half size of the head with room for a hood."""
    s = kind.schaedel
    oben, kinn, vorn, hinten = s[:, 1].max(), s[:, 1].min(), s[:, 2].max(), s[:, 2].min()
    return (oben + kinn) / 2 + 0.006, (vorn + hinten) / 2 - 0.004, abs(s[:, 0]).max() + 0.011, (oben - kinn) / 2 + 0.017, (vorn - hinten) / 2 + 0.014


def ring(kind, q):
    """The cowl at q, from 1 before the face to -1 behind the head: middle, half width, half height."""
    ym, zm, hx, hy, hz = rahmen(kind)
    rund = np.sqrt(max(1 - q * q, 0.02))
    v = max(q, 0)
    # The rim lies closer to the face, over the brow and round the cheeks.
    return np.array([0, ym - 0.045 * v, zm + q * hz]), hx * rund * (1 - 0.10 * v), hy * rund * (1 - 0.30 * v)


def rim(kind):
    return ring(kind, RIM)


RIM = 0.44


def gugel(kind, stufe, ton, weit):
    """A hood as they were cut: a cowl round the head that runs out into a tip, and a short cape over the shoulders.

    `weit`: worn over the winter cape, so the cape of the hood lies wider."""
    s, (p_, _, _) = kind.schaedel, kind.leib
    e = [22, 11, 7][stufe]
    r = [15, 8, 5][stufe]
    kinn = s[:, 1].min()
    ym, zm, _, hy, _ = rahmen(kind)
    w = np.arange(e) * 2 * np.pi / e
    # From the rim beside the cheeks over the crown to the back of the head, then out into the tip.
    ringe, fern = [], np.zeros(e)
    for q in np.linspace(RIM, -0.94, r):
        c, breit, hoch = ring(kind, q)
        zug = np.clip((-0.15 - q) / 0.8, 0, 1) ** 1.6
        # The back of it is drawn up and out.
        c[1] += 0.052 * zug
        c[2] -= 0.030 * zug
        # Soft folds run from the neck up the back.
        falte = 0.0035 * np.sin(5 * w + 1.1) * np.clip(-q + 0.1, 0, 1) if stufe < 2 else 0
        for a in range(e):
            d = s - c
            strahl = np.array([np.cos(w[a]), np.sin(w[a])])
            da = (abs(d[:, 2]) < 0.022) & (d[:, :2] @ strahl > 0.94 * np.linalg.norm(d[:, :2], axis=1))
            fern[a] = np.linalg.norm(d[da, :2], axis=1).max(initial=0) + 0.007
        ist = np.hypot(np.cos(w) * breit, np.sin(w) * hoch)
        mehr = np.maximum(fern / ist, 1) * (np.sin(w) > -0.3) + (np.sin(w) <= -0.3)
        mehr = np.maximum(mehr, (np.roll(mehr, 1) + np.roll(mehr, -1)) / 2)
        breit, hoch = breit * mehr, hoch * mehr
        x = np.cos(w) * (breit + falte)
        y = np.sin(w) * (hoch + falte)
        # The bottom narrows to the neck.
        x *= 1 - 0.26 * np.clip(-np.sin(w), 0, 1) ** 2
        ringe.append(np.column_stack([c[0] + x, c[1] + y, c[2] + 0 * w - 0.016 * np.clip(-np.sin(w), 0, 1) * (q > -0.3) * (1 if q > 0.2 else 0.5)]))
    # The tip: smaller and smaller, and at last it hangs.
    letzte = ringe[-1]
    c0, r0 = letzte.mean(0), letzte - letzte.mean(0)
    spitze = [(0.022, 0.018, 0.66), (0.045, 0.020, 0.42), (0.068, 0.004, 0.27), (0.082, -0.022, 0.16), (0.086, -0.048, 0.03)]
    for zurueck, hoch, k in spitze if stufe == 0 else spitze[::2]:
        ringe.append(c0 + np.array([0.006 * (1 - k), hoch, -zurueck]) + r0 * k)
    rand = ringe[0]
    c = rand.mean(0)
    if stufe < 2:
        # The rim is rolled: one sees that the cloth has a thickness.
        ringe = [c + (rand - c) * 0.93 + [0, 0, -0.012], c + (rand - c) * 0.945 + [0, 0, 0.002], c + (rand - c) * 1.0 + [0, 0, 0.007], c + (rand - c) * 1.03 + [0, 0, 0.001]] + ringe[1:]
    q = np.array(ringe)
    n, tri = gitter(q, True)
    p = q.reshape(-1, 3)
    tief = np.clip((ym - hy * 0.55 - p[:, 1]) / 0.05, 0, 1) * 0.5
    uv = kachel(8, 256 + p[:, 0] * 900 + p[:, 2] * 260, 430 - (p[:, 1] - 0.85) * 900)
    aussen = np.array([0, ym, zm])
    aus = [stueck(p, n, tri, uv, ton, [KOPF, HALS, 0, 0], np.column_stack([1 - tief, tief, 0 * tief, 0 * tief]), aussen)]

    schulter = np.percentile(p_[abs(p_[:, 0]) > 0.1, 1], 99.5)
    aus.append(kragen(kind, stufe, ton, schulter - (0.105 if weit else 0.092), 0.034 if weit else 0.013))
    return aus


def kragen(kind, stufe, ton, saum, luft):
    """Cloth from the neck over the shoulders down to `saum`: the hull of everything above each height, all round."""
    huelle, unten = kind.huelle, saum < 0.8
    kinn = kind.schaedel[:, 1].min()
    e2 = [30, 20 if unten else 14, 9][stufe]
    w = np.arange(e2) * 2 * np.pi / e2
    mz = 0.012
    winkel, radius = np.arctan2(huelle[:, 0], huelle[:, 2] - mz), np.hypot(huelle[:, 0], huelle[:, 2] - mz)
    hals = kinn + 0.036
    t = np.linspace(0, 1, [20, 8, 5][stufe] if unten else [12, 6, 4][stufe])
    hoehen = hals + (saum - hals) * t
    feld = np.zeros((len(t), e2))
    for i, y in enumerate(hoehen):
        for k, a in enumerate(w):
            da = (np.abs((winkel - a + np.pi) % (2 * np.pi) - np.pi) < 0.17) & (huelle[:, 1] > y - 0.006)
            feld[i, k] = radius[da].max(initial=0)
    nah = huelle[huelle[:, 1] > hals - 0.012]
    eng = max(0.066, np.hypot(nah[:, 0], nah[:, 2] - mz).max(initial=0) + 0.004) + 0.004 * np.cos(w)
    if unten:
        # Below the cape of the hood that is always worn with it the long one lies close.
        luft = luft * np.interp(t, [0, 0.35, 0.6], [0.2, 0.62, 1])[:, None]
    feld = np.maximum(feld + luft, eng + (0.02 * t[:, None] if not unten else -0.004))
    for _ in range(2):
        glatt = (np.roll(feld, 1, 1) + feld * 2 + np.roll(feld, -1, 1)) / 4
        feld = np.maximum(feld, glatt)
        feld[1:-1] = np.maximum(feld[1:-1], (feld[:-2] + feld[2:]) / 2)
    feld += (0.0035 * np.sin(7 * w + 0.6) + 0.002 * np.sin(12 * w)) * t[:, None] ** 1.5
    ringe = [np.column_stack([np.sin(w) * f, 0 * w + y, mz + np.cos(w) * f]) for f, y in zip(feld, hoehen)]
    # At the neck it lies in a fat fold, at the hem it is turned in.
    if stufe < 2:
        falte = [np.column_stack([np.sin(w) * (eng + a), 0 * w + hals + b + 0.004 * np.sin(3 * w + 1), mz + np.cos(w) * (eng + a)]) for a, b in ((-0.012, 0.010), (0.002, 0.016), (0.011, 0.010))]
        f = feld[-1]
        ringe = ([] if unten else falte) + ringe[1:] + [np.column_stack([np.sin(w) * (f + a), 0 * w + saum + b, mz + np.cos(w) * (f + a)]) for a, b in ((0.0015, -0.007), (-0.003, -0.008), (-0.006, 0.004))]
    q = np.array(ringe)
    n, tri = gitter(q, True)
    p = q.reshape(-1, 3)
    j, g = gewichte(kind, p)
    # Round the neck it stays with the neck.
    oben_ = np.clip((p[:, 1] - hals + 0.02) / 0.03, 0, 1)[:, None]
    ganz = np.zeros((len(p), 40))
    np.add.at(ganz, (np.arange(len(p))[:, None], j), g)
    # Cloth does not tear between sleeve and back: along each ring the pull runs out softly.
    rings = ganz.reshape(len(ringe), e2, 40)
    for _ in range(3):
        rings = (np.roll(rings, 1, 1) + rings * 2 + np.roll(rings, -1, 1)) / 4
    ganz = rings.reshape(-1, 40)
    # Before the breast and behind the back it hangs from the shoulders, or a swinging arm would pull it into the body.
    arm = ganz[:, 7:21].copy() * (1 - np.clip((abs(p[:, 0]) - 0.095) / 0.055, 0, 1))[:, None]
    ganz[:, 7:21] -= arm
    ganz[:, BRUST] += arm.sum(1)
    ganz *= 1 - oben_
    ganz[:, HALS] += oben_[:, 0]
    j = np.argsort(-ganz, axis=1)[:, :4]
    g = np.take_along_axis(ganz, j, 1)
    g /= g.sum(1, keepdims=True)
    rund = np.repeat(np.arange(len(ringe)), e2)
    uv = kachel(8, 60 + (np.tile(np.arange(e2), len(ringe)) * 390 / e2), 120 + rund * 330 / len(ringe))
    return stueck(p, n, tri, uv, ton, j, g, np.array([0, saum - 0.05, mz]))
