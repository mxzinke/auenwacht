"""Cloth that is reckoned and not cut from the base mesh: capes, the collar of a hood, belts and sashes, gloves.
And the knife that cuts a mesh along a clean line, where a sleeve is set in.

Everything in metres of the bind pose. Parts: 28 a cape, 29 the collar of a hood, 30 gloves, 31 a strap or an end that hangs."""

import numpy as np
from scipy.spatial import ConvexHull

from ruestung import gitter

UMHANG, HALSKRAGEN, HANDSCHUH, ENDE = 28, 29, 30, 31
# Where a sleeve is set in: height and how far out. Below the armpit it must miss both hip and hanging arm.
ARMLOCH = {"mann": ((0.99, 1.10, 1.25), (.30, .222, .192)), "frau": ((0.87, 1.00, 1.10), (.30, .20, .152))}
# Clothes that hang from the shoulders. Hem in front, over the arms and behind, how much wider at the hem, pleats and how deep.
MANTEL = {
    "umhang": dict(saum=(1.085, 1.165, 1.03), weit=.028, falten=9, tief=.032, ab=.020),
    "kragen": dict(saum=(1.265, 1.35, 1.235), weit=.010, falten=7, tief=.008, ab=.038),
}
# A woman is shorter: a height of the man in her body.
FRAU = lambda y: 1.317 + (y - 1.483) * .87
glatt = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))


def schneiden(index, wert, felder, ganz=()):
    """Cuts every triangle where wert changes its sign. Each side gets corners of its own, so it can have its own colour and pattern.
    felder: arrays per corner, those named in ganz are taken from the corner on the same side. Bones and weights are mixed."""
    wert = np.where(np.abs(wert) < 1e-5, 1e-5, wert)
    v = wert[index] > 0
    quer = v.any(1) & ~v.all(1)
    if not quer.any():
        return index, felder
    n = len(wert)
    neu, von, fertig = {}, [], []

    def punkt(a, b):
        # On the edge from a to b, on the side of a.
        if (a, b) not in neu:
            neu[a, b] = n + len(von)
            von.append((a, b))
        return neu[a, b]

    for t, s in zip(index[quer].tolist(), v[quer].tolist()):
        k = next(i for i in range(3) if s[i] != s[i - 1] and s[i] != s[i - 2])
        a, b, c = t[k], t[k - 2], t[k - 1]
        fertig += [(a, punkt(a, b), punkt(a, c)), (punkt(b, a), b, c), (punkt(b, a), c, punkt(c, a))]
    a, b = np.array(von).T
    f = (wert[a] / (wert[a] - wert[b]))
    aus = {}
    for name, x in felder.items():
        if name in ("JOINTS_0", "WEIGHTS_0"):
            continue
        g = f.reshape(-1, *[1] * (x.ndim - 1))
        aus[name] = np.concatenate([x, x[a] if name in ganz else x[a] * (1 - g) + x[b] * g])
    j, w = felder["JOINTS_0"], felder["WEIGHTS_0"]
    dicht = np.zeros((len(a), 40))
    for ecke, g in ((a, 1 - f), (b, f)):
        np.add.at(dicht, (np.arange(len(a))[:, None], j[ecke]), w[ecke] * g[:, None])
    jn, wn = vier(dicht)
    aus["JOINTS_0"], aus["WEIGHTS_0"] = np.concatenate([j, jn.astype(j.dtype)]), np.concatenate([w, wn])
    l = np.linalg.norm(aus["NORMAL"], axis=1, keepdims=True)
    aus["NORMAL"] = aus["NORMAL"] / np.maximum(l, 1e-9)
    return np.concatenate([index[~quer], np.array(fertig)]), aus


def vier(dicht):
    """The four heaviest bones of each corner."""
    j = np.argsort(-dicht, axis=1)[:, :4]
    w = np.take_along_axis(dicht, j, 1)
    return j.astype(np.uint8), w / w.sum(1, keepdims=True)


def armloch(art, x, y):
    """Above zero on the sleeve, below on the body."""
    return np.abs(x) - np.interp(y, *ARMLOCH["frau" if art == "frau" else "mann"])


class Huelle:
    """Cloth drawn taut over these points."""

    def __init__(self, punkte):
        self.e = ConvexHull(punkte).equations

    def weit(self, von, strahl):
        n, d = self.e[:, :3], self.e[:, 3]
        lauf = strahl @ n.T
        with np.errstate(divide="ignore", invalid="ignore"):
            t = np.where(lauf > 1e-6, -(von @ n.T + d) / lauf, np.inf)
        return t.min(1)


def mantel(art, was, stufe, punkte, hals):
    """A cape or a collar: it lies on the shoulders and hangs from there. punkte: all that is worn under it. hals: the ring it begins at,
    as points. Gives points, normals, triangles, how loose it hangs (0-1), the weights of 40 bones and rows from collar to hem."""
    m, frau = MANTEL[was], art == "frau"
    hoch = FRAU if frau else lambda y: y
    k = .87 if frau else 1.
    # Broad shoulders and a belly have room as well.
    x, y, z = punkte.T
    schulter = np.exp(-((y - hoch(1.38)) / .136) ** 2)
    bauch = np.exp(-((y - hoch(1.065)) / .18) ** 2) * (np.abs(x) < .2)
    vorn = .034 * frau * np.exp(-((y - 1.20) / .08) ** 2) * (z > .05)
    breit = np.column_stack([x * (1 + .07 * schulter + .12 * bauch), y + .012 * schulter, z + .24 * (z - .016) * bauch + vorn])
    h = Huelle(np.vstack([punkte, breit]))
    ab = m["ab"] + .010 * (frau and was == "umhang") + .006 * (art == "kind") + .012 * (stufe == 2)
    spalten = {0: 48, 1: 16, 2: 9}[stufe]
    w = np.linspace(0, 2 * np.pi, spalten + 1)
    s, c = np.sin(w), np.cos(w)
    yc, zc = hoch(1.34), .025 * k
    # The ring at the neck: as wide as what comes out of it.
    wo, r = np.arctan2(hals[:, 0], hals[:, 2] - zc), np.hypot(hals[:, 0], hals[:, 2] - zc)
    ring = np.array([r[np.abs((wo - a + np.pi) % (2 * np.pi) - np.pi) < .35].max(initial=.075 * k) for a in w[:-1]])
    ring = np.convolve(np.pad(ring, 2, "wrap"), [.1, .2, .4, .2, .1], "valid") + (.006 if was == "umhang" else -.008)
    ring = np.append(ring, ring[0])
    oben = hals[:, 1].mean()
    vorn, seite, hinten = (hoch(q) for q in m["saum"])
    saum = np.where(c > 0, vorn, hinten) * c * c + seite * s * s
    n1, n2 = {0: (6, 6), 1: (4, 3), 2: (2, 1)}[stufe]
    reihen, lose = [], []
    steil = np.arctan2(ring, oben - yc)
    for i in range(1, n1 + 1):
        # From the neck round to where it hangs straight down, or as far as a short collar goes.
        a = steil + (np.pi / 2 - steil) * i / n1
        richtung = np.column_stack([np.sin(a) * s, np.cos(a), np.sin(a) * c])
        p = np.array([0, yc, zc]) + richtung * (h.weit(np.array([[0, yc, zc]]), richtung) + ab)[:, None]
        reihen.append(p)
        lose.append(np.zeros(len(w)))
    for i in range(1, n2 + 1):
        t = i / n2
        y = yc + (saum - yc) * t
        von = np.column_stack([0 * w, y, 0 * w + zc])
        richtung = np.column_stack([s, 0 * w, c])
        # Below the lowest point there is nothing to lie on: it hangs down from there.
        r = np.minimum(h.weit(von, richtung), .5)
        r = np.where(np.isfinite(r), r, 0)
        davor = np.hypot(reihen[-1][:, 0], reihen[-1][:, 2] - zc) - ab
        r = np.maximum(r, davor * .985) + ab + m["weit"] * t / n2
        reihen.append(von + richtung * r[:, None])
        lose.append(0 * w + t)
    reihen, lose = np.array(reihen), np.array(lose)
    # Pleats: none on the shoulders, deep at the hem, no two the same.
    f = m["falten"]
    welle = np.sin(f * w + 1.1 * np.sin(2 * w + .6) + .4) + .35 * np.sin((2 * f - 3) * w + 1.7)
    tief = m["tief"] * k * (.12 + .88 * lose ** 1.3) * (lose > 0) * np.clip(welle + .55, 0, 2) / 1.5
    reihen[:, :, 0] += tief * s
    reihen[:, :, 2] += tief * c
    reihen[-1, :, 1] -= .006 * welle
    # A rolled collar at the neck and a thick hem.
    ringe = []
    # The collar of a hood comes out of the hood, so it has none.
    for e, dy in ((-.012, -.014), (-.006, .004), (.004, .011), (.013, .004), (.012, -.008))[:: 1 if stufe == 0 else 2] if was == "umhang" else ((0, .012),):
        ringe.append(np.column_stack([(ring + e) * s, oben + dy + 0 * w, zc + (ring + e) * c]))
    unten = reihen[-1] - np.column_stack([s, 0 * w, c]) * .008
    unten[:, 1] += .002
    enden = [unten] if stufe < 2 else []
    p = np.concatenate([ringe, reihen, enden]) if enden else np.concatenate([ringe, reihen])
    los = np.concatenate([np.zeros((len(ringe), len(w))), lose, *([lose[-1:]] if enden else [])])
    p[:, -1], los[:, -1] = p[:, 0], los[:, 0]
    # The arms carry what lies over them, the rest hangs from the chest.
    r = p.shape[0]
    q, l = p.reshape(-1, 3), los.ravel()
    g = np.zeros((len(q), 40))
    weit, unten_ = np.abs(q[:, 0]) / k, glatt((hoch(1.40) - q[:, 1]) / (.30 * k))
    # In front of the chest and behind the shoulder blades it stays with the body, whatever the arm below does.
    # Beside a woman's breast it must not follow an arm that goes back, or the dress looks through.
    brust = .05 * (frau and was == "umhang") * (q[:, 2] > zc) * np.exp(-((q[:, 1] - 1.17) / .12) ** 2)
    arm = .9 * glatt((weit - .10 - brust - .12 * np.maximum(unten_, .7 * (was == "kragen")) * np.tile(glatt(np.abs(c) / .6), r)) / .17)
    links = q[:, 0] > 0
    schluessel = .35 * glatt((weit - .03) / .1) * (1 - unten_) * (1 - arm)
    rest = 1 - arm - schluessel
    g[np.arange(len(q)), np.where(links, 8, 15)] += arm
    g[np.arange(len(q)), np.where(links, 7, 14)] += schluessel
    nacken = .45 * glatt((q[:, 1] - hoch(1.43)) / (.06 * k)) * (weit < .14)
    g[:, 5] += rest * nacken
    g[:, 4] += rest * (1 - nacken) * (1 - .4 * unten_)
    g[:, 3] += rest * (1 - nacken) * .4 * unten_
    n, d = gitter(p, False)
    # The two edges behind meet.
    nn = n.reshape(r, -1, 3)
    nn[:, 0] = nn[:, -1] = (nn[:, 0] + nn[:, -1]) / np.maximum(np.linalg.norm(nn[:, 0] + nn[:, -1], axis=1, keepdims=True), 1e-9)
    if ((q - [0, yc - .1, zc]) * nn.reshape(-1, 3)).sum() < 0:
        nn, d = -nn, d[:, ::-1]
    return q, nn.reshape(-1, 3), d, l, g, (len(ringe), r - len(enden), len(w))


def umriss(p, dreiecke, hoehe):
    """Where these triangles cross a height: points close together, x and z, and which corners they lie between."""
    y = p[:, 1] - hoehe
    y = np.where(np.abs(y) < 1e-6, 1e-6, y)
    k = dreiecke[(y[dreiecke] > 0).any(1) & (y[dreiecke] < 0).any(1)]
    enden = []
    for a, b in ((0, 1), (1, 2), (2, 0)):
        i, j = k[:, a], k[:, b]
        f = y[i] / np.where(y[i] == y[j], 1, y[i] - y[j])
        enden.append(np.where((y[i] * y[j] < 0)[:, None], p[i] * (1 - f)[:, None] + p[j] * f[:, None], np.nan))
    enden = np.array(enden)
    ja = ~np.isnan(enden[:, :, 0])
    ein, aus = ja.argmax(0), 2 - ja[::-1].argmax(0)
    n = np.arange(len(k))
    u = np.linspace(0, 1, 6)[:, None, None]
    return (enden[ein, n] * (1 - u) + enden[aus, n] * u).reshape(-1, 3)[:, ::2]


def ringsum(punkte, m, w, breit=.12):
    """How far out these points lie at each angle."""
    wo, r = np.arctan2(punkte[:, 0], punkte[:, 1] - m), np.hypot(punkte[:, 0], punkte[:, 1] - m)
    aus = np.array([r[np.abs((wo - a + np.pi) % (2 * np.pi) - np.pi) < breit].max(initial=0) for a in w])
    return np.where(aus > 0, aus, np.median(aus[aus > 0]) if (aus > 0).any() else .15)


def guertel(p, dreiecke, j, w, hoehe, mass, stufe, binde):
    """A belt or a sash round whatever is worn at this height, bending with it. Rows of points, normals, triangles, bones, weights;
    then the ends that hang from it, the same way."""
    zahl = {0: 30, 1: 14, 2: 8}[stufe]
    a = np.linspace(0, 2 * np.pi, zahl + 1)
    if binde:
        # Folds along it, and it lies a little aslant.
        profil = [(-.046, -.006), (-.043, .006), (-.030, .0105), (-.017, .0065), (-.002, .012), (.013, .0075), (.026, .0115), (.039, .006), (.042, -.006)][:: 1 if stufe == 0 else 2 if stufe == 1 else 4]
    else:
        profil = [(-.026, -.005), (-.025, .005), (0, .0065), (.025, .005), (.026, -.005)][:: 1 if stufe == 0 else 2]
    ecken = np.unique(dreiecke)
    m = p[ecken][np.abs(p[ecken, 1] - hoehe) < .05 * mass, 2]
    m = (m.min() + m.max()) / 2 if len(m) else 0.
    weit = np.array([ringsum(umriss(p, dreiecke, hoehe + dy * mass), m, a[:-1], .16 if stufe == 0 else .3) for dy, _ in profil])
    if not binde:
        # Leather does not give way, it lies on the widest.
        weit[:] = weit.max(0)
    weit = np.apply_along_axis(lambda r: np.maximum(np.convolve(np.pad(r, 1, "wrap"), [.25, .5, .25], "valid"), r - .004), 1, weit)
    weit = np.column_stack([weit, weit[:, :1]])
    schief = .007 * mass * np.sin(a + .8) * binde
    reihen = np.array([np.column_stack([np.sin(a) * (r + d * mass), hoehe + dy * mass + schief, m + np.cos(a) * (r + d * mass)]) for (dy, d), r in zip(profil, weit)])

    def mit(q, weich=0):
        """Bends like the cloth below."""
        nah = ecken[np.argsort(np.linalg.norm(p[ecken][None] - q[:, None], axis=2), axis=1)[:, :6]]
        g = np.zeros((len(q), 40))
        np.add.at(g, (np.arange(len(q))[:, None, None], j[nah]), w[nah] / 6)
        return g

    def fertig(q, zu=False):
        n, d = gitter(q, False)
        n = n.reshape(q.shape)
        if zu:
            n[:, 0] = n[:, -1] = n[:, 0] + n[:, -1]
            n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
        if ((q - [0, hoehe, m]) * n).sum() < 0:
            n, d = -n, d[:, ::-1]
        return q.reshape(-1, 3), n.reshape(-1, 3), d

    q, n, d = fertig(reihen, True)
    g = mit(q).reshape(len(profil), zahl + 1, 40)
    # Across its width it holds together, and no corner pulls alone.
    g = .5 * g + .5 * g.mean(0)
    for _ in range(3):
        g[:, :-1] = (np.roll(g[:, :-1], 1, 1) + 2 * g[:, :-1] + np.roll(g[:, :-1], -1, 1)) / 4
    g[:, -1] = g[:, 0]
    aus = [(q, n, d, g.reshape(-1, 40), 0 * q[:, 0], np.array([dy for dy, _ in profil]).repeat(zahl + 1))]
    if stufe == 2:
        return aus, a, m
    # What is left over hangs down over the hip: the two ends of a sash, or the tongue of the belt.
    baender = ((.62, .19, .021, .006), (.80, .15, .019, -.012)) if binde else ((.30, .17, .0125, .0),)
    for wo, lang, breit, dreh in baender:
        s = np.linspace(0, 1, 6 if stufe == 0 else 3)
        reihe = []
        davor = 0
        for u in s:
            y = hoehe + (.02 - .02 * binde - lang * u) * mass
            r = ringsum(umriss(p, dreiecke, max(y, p[ecken, 1].min() + .003)), m, [wo], .2)[0]
            r = max(r, davor) + (.011 + .004 * binde + .004 * u) * mass
            davor = r - (.011 + .004 * binde + .004 * u) * mass
            b = breit * mass * ((.55 + .45 * min(1, 3 * u)) if binde else 1) * (1 if u < 1 or binde else .5)
            wink = wo + dreh * u / .15
            mitte = np.array([np.sin(wink) * r, y, m + np.cos(wink) * r])
            quer, aussen = np.array([np.cos(wink), 0, -np.sin(wink)]), np.array([np.sin(wink), 0, np.cos(wink)])
            reihe.append([mitte - quer * b, mitte + aussen * (.005 if binde else .001) * mass, mitte + quer * b])
        q, n, d = fertig(np.array(reihe))
        # A strap is stiff across.
        g = mit(q).reshape(len(s), 3, 40)
        g = np.repeat(g.mean(1, keepdims=True), 3, 1).reshape(-1, 40)
        aus.append((q, n, d, g, np.repeat(s, 3), None))
    if binde:
        # The knot they come from.
        r = ringsum(umriss(p, dreiecke, hoehe), m, [.69], .2)[0] + .016 * mass
        mitte = np.array([np.sin(.69) * r, hoehe - .004 * mass, m + np.cos(.69) * r])
        hk, wk = np.meshgrid(np.linspace(0, np.pi, 5 if stufe == 0 else 4), np.linspace(0, 2 * np.pi, 9 if stufe == 0 else 6), indexing="ij")
        kugel = np.stack([np.sin(hk) * np.cos(wk), np.cos(hk), np.sin(hk) * np.sin(wk)], -1)
        q = mitte + kugel * np.array([.024, .027, .019]) * mass * (1 + .1 * np.sin(3 * wk + 2 * hk))[..., None]
        n, d = gitter(q, False)
        if ((q.reshape(-1, 3) - mitte) * n).sum() < 0:
            d = d[:, ::-1]
        g = np.repeat(mit(mitte[None]), q.shape[0] * q.shape[1], 0)
        aus.append((q.reshape(-1, 3), kugel.reshape(-1, 3), d, g, np.zeros(q.shape[0] * q.shape[1]), None))
    return aus, a, m


def beine(pos, x, y, j, w):
    """A long gown goes with the legs, and between them it goes with both: weights for its corners, bind pose x and y."""
    links = glatt(.5 + x / .24)
    # From the hip over the thigh down to the shin.
    huefte = 1 - glatt((.97 - y) / .16)
    wade = .96 * glatt((.60 - y) / .22)
    g = np.zeros((len(x), 40))
    for seite, anteil in ((21, links), (25, 1 - links)):
        g[:, seite] += (1 - huefte) * anteil * (1 - wade)
        g[:, seite + 1] += (1 - huefte) * anteil * wade
    g[:, 1] += huefte
    return vier(g)
