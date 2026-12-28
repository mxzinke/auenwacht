"""Iron for the watch: cap, kettle hat with mail behind it, the hem of a mail shirt and stripes on the sleeve.

Everything in half metres of the bind pose, like the base mesh. Part 24 is mail, 25 the stripe, 26 a bandage, 27 the tape of a coif."""

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import ConvexHull

KETTE, STREIFEN, BINDE, BAND, HELM = 24, 25, 26, 27, 21
STREIFEN_ORT = ((.36, .45, .0026), (.55, .64, .0026))
# Wound three times round, each turn over the last.
BINDE_ORT = ((.20, .42, .003), (.37, .59, .0048), (.54, .77, .0036))
# Middle of the skull in z, half width, half depth, brow, nape, crown, end of the mail at the neck.
KOPF = {"mann": (0.056, 0.121, 0.137, 1.676, 1.628, 1.792, 1.475), "frau": (0.046, 0.113, 0.126, 1.504, 1.452, 1.629, 1.265)}
# Where a neck stands bare between chin and collar: height under the chin, at the jaw, how far in front.
KEHLE = {"frau": (1.322, 1.40, .118)}


def gitter(p, zu):
    """Normals and triangles for rows of points; zu closes the ring."""
    r, m = p.shape[:2]
    q = np.concatenate([p, p[:, :1]], 1) if zu else p
    n = np.zeros_like(q)
    f = np.cross(q[1:, 1:] - q[:-1, :-1], q[:-1, 1:] - q[1:, :-1])
    for i, j in ((0, 0), (1, 0), (0, 1), (1, 1)):
        n[i:r - 1 + i, j:q.shape[1] - 1 + j] += f
    if zu:
        n[:, 0] += n[:, -1]
        n = n[:, :-1]
    n[np.linalg.norm(n, axis=2) < 1e-12] = [0, 1, 0]
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    spalten = m if zu else m - 1
    i, j = np.meshgrid(np.arange(r - 1), np.arange(spalten), indexing="ij")
    a, b = (i * m + j).ravel(), (i * m + (j + 1) % m).ravel()
    return n.reshape(-1, 3), np.concatenate([np.column_stack([a, a + m, b]), np.column_stack([b, a + m, b + m])])


def helm(art, form, stufe, kopf=None):
    """form 'kappe': a plain skull cap. 'helm': a brim all round and mail down to the shoulders. 'wickel': linen, wound."""
    z, bx, bz, vorn, hinten, oben, hals = KOPF[art]
    if form == "wickel":
        return wickel(art, stufe) + kinnband(art, stufe, kopf)
    if form == "helm":
        # The brim slopes down and would cover the eyes.
        vorn += .03 if art == "frau" else .014
    grat = np.arange(4) * np.pi / 2
    if stufe == 0:
        # The ribs need a corner on each side.
        w = np.sort(np.concatenate([grat - .11, grat - .06, grat + .06, grat + .11, *(grat + k for k in (.42, .785, 1.15))]))
    else:
        w = np.arange(10) * 2 * np.pi / 10
    rippe = (np.abs((w[:, None] - grat + np.pi) % (2 * np.pi) - np.pi).min(1) < .08) * (.0045 if form == "kappe" else .003)
    hoehen = np.linspace(0, 1, 8 if stufe == 0 else 5)
    # Rolled edge and a band above it; the kettle hat has its brim there.
    if form == "helm":
        rand = [(.058, -.036), (.064, -.031), (.060, -.026), (.030, -.006), (.006, .008)]
    else:
        rand = [(-.004, -.004), (.005, -.005), (.0065, .003), (.0065, .019), (.001, .021)]
    fuss = .022 if form == "kappe" else .02
    spitz = .004 if form == "kappe" else .012
    neig = (vorn + hinten) / 2 + (vorn - hinten) / 2 * np.cos(w)
    ringe = [np.column_stack([np.sin(w) * (bx + e), neig + h, z + np.cos(w) * (bz + e)]) for e, h in rand]
    for u in hoehen[1:]:
        r = (1 - u ** 2.5) ** .5
        y = neig + fuss + (oben + spitz * u ** 6 - neig - fuss) * u
        ringe.append(np.column_stack([np.sin(w) * (bx * r + rippe * (u < 1)), y + rippe * u * (u < 1), z + np.cos(w) * (bz * r + rippe * (u < 1))]))
    p = np.array(ringe) / 2
    n, dreiecke = gitter(p, True)
    aus = [(p.reshape(-1, 3), n, dreiecke, HELM)]
    if form == "helm":
        # Mail hangs from the hat at the temples and round the back.
        v = np.linspace(1.15, 2 * np.pi - 1.15, 20 if stufe == 0 else 9)
        h = np.linspace(0, 1, 6 if stufe == 0 else 3)[:, None]
        nv = (vorn + hinten) / 2 + (vorn - hinten) / 2 * np.cos(v)
        weit = -.004 + .017 * h + .004 * np.sin(v * 9) * h
        # Longer at the back than beside the chin.
        ende = hals + .028 * np.clip(np.cos(v) + .35, 0, 1)
        q = np.stack([np.sin(v) * (bx + weit), nv + .006 + (ende - nv - .006) * h, z + np.cos(v) * (bz + weit) - .012 * h], -1) / 2
        n, dreiecke = gitter(q, False)
        aus.append((q.reshape(-1, 3), n, dreiecke, KETTE))
        if art in KEHLE:
            kinn, kiefer, weit = KEHLE[art]
            v = np.linspace(-1.2, 1.2, 13 if stufe == 0 else 7)
            aussen, seite = np.array([np.sin(1.2) * bx, z + np.cos(1.2) * bz]), v / 1.2
            h = np.linspace(0, 1, 4 if stufe == 0 else 2)[:, None]
            auf = kinn + (kiefer - kinn) * seite ** 2
            vor = weit - .016 + .02 * h + (aussen[1] - weit) * seite ** 4
            q = np.stack([aussen[0] * seite * (1 + .04 * h), auf + (hals + .01 - auf) * h, vor], -1) / 2
            n, dreiecke = gitter(q, False)
            aus.append((q.reshape(-1, 3), n, dreiecke, KETTE))
    # Out is where the head is not.
    fertig = []
    for p, n, d, t in aus:
        mitte = np.array([0, (vorn + hinten) / 4, z / 2])
        if ((p - mitte) * n).sum() < 0:
            n, d = -n, d[:, ::-1]
        fertig.append((p, n, d, t))
    return fertig


def wickel(art, stufe):
    """A head wrapped by somebody who had plenty of linen: every turn lies askew over the last."""
    z, bx, bz, vorn, hinten, oben, _ = KOPF[art]
    w = np.arange(18 if stufe == 0 else 10) * 2 * np.pi / (18 if stufe == 0 else 10)
    ringe = [np.column_stack([np.sin(w) * (bx - .004), (vorn + hinten) / 2 + (vorn - hinten) / 2 * np.cos(w) - .006, z + np.cos(w) * (bz - .004)])]
    n = 4 if stufe == 0 else 2
    for k in range(n):
        for u0, dick in ((.02, .007), (.8, .0125), (.99, .004))[: 3 if stufe == 0 else 2]:
            u = (k + u0) / n
            r = (1 - (u * .985) ** 2.6) ** .5
            neig = (vorn + hinten) / 2 + (vorn - hinten) / 2 * np.cos(w)
            schief = .011 * np.sin(w + 1.3 + 2.1 * k) * (1 - u) * (u0 > .1)
            y = neig + (oben + .004 - neig) * u + schief
            ringe.append(np.column_stack([np.sin(w) * (bx * r + dick), y, z + np.cos(w) * (bz * r + dick)]))
    ringe.append(np.column_stack([0 * w, 0 * w + oben + .007, 0 * w + z]))
    p = np.array(ringe) / 2
    nn, d = gitter(p, True)
    p = p.reshape(-1, 3)
    if ((p - [0, (vorn + hinten) / 4, z / 2]) * nn).sum() < 0:
        nn, d = -nn, d[:, ::-1]
    return [(p, nn, d, BINDE)]


def lappen(anfang, richtung, laenge, breit, fall, dick=.0018, n=5):
    """A flat end of cloth, narrow at the knot, seen from both sides. It leaves along richtung and falls."""
    s_ = np.linspace(0, 1, n)[:, None]
    richtung = np.array(richtung, float) / np.linalg.norm(richtung)
    mitte = anfang + richtung * laenge * s_ ** .85 + np.array([0, -1, 0]) * laenge * fall * s_ ** 2
    lauf = np.gradient(mitte, axis=0)
    quer = np.cross(lauf, [0, 0, 1.] if abs(richtung[2]) < .8 else [1., 0, 0])
    quer /= np.linalg.norm(quer, axis=1, keepdims=True)
    flach = np.cross(lauf, quer)
    flach /= np.linalg.norm(flach, axis=1, keepdims=True)
    b = breit * (.35 + .65 * s_)
    q = np.stack([mitte + quer * b, mitte + flach * dick, mitte - quer * b, mitte - flach * dick], 1)
    q = np.concatenate([q[:1].mean(1, keepdims=True).repeat(4, 1), q, q[-1:].mean(1, keepdims=True).repeat(4, 1)])
    nn, t = gitter(q, True)
    return q.reshape(-1, 3), nn, t


def gewendet(q, nn, t):
    """Triangles that turn the right way enclose a positive volume."""
    u = q[t] - q.mean(0)
    if np.einsum("ij,ij->i", u[:, 0], np.cross(u[:, 1], u[:, 2])).sum() < 0:
        return q, -nn, t[:, ::-1]
    return q, nn, t


def schale(p, dreiecke):
    """Which triangles belong to the largest piece. The coif of the base mesh trails loose strings beside the neck."""
    _, q = np.unique(p[dreiecke.ravel()].round(4), axis=0, return_inverse=True)
    q = q.reshape(-1, 3)
    n = q.max() + 1
    _, k = connected_components(coo_matrix((np.ones(2 * len(q)), (q[:, :2].T.ravel(), q[:, 1:].T.ravel())), (n, n)), False)
    return k[q[:, 0]] == np.bincount(k).argmax()


def haube(art, stufe, kopf, tuch):
    """What makes a coif of a bald pate: a turned-up band over the brow, tapes under the chin with a small bow, a tail at the nape."""
    z, bx, bz, vorn, _, _, _ = KOPF[art]
    z, vorn = z / 2, vorn / 2
    aus = []
    # The band follows the rim over the brow and runs out above the ears.
    wo, weit = np.arctan2(tuch[:, 0], tuch[:, 2] - z), np.hypot(tuch[:, 0], tuch[:, 2] - z)
    w = np.linspace(-1.12, 1.12, 19 if stufe == 0 else 9)
    rand, r = [], []
    for a in w:
        k = (np.abs(wo - a) < (.17 if stufe == 0 else .4)) & (tuch[:, 1] > vorn - .024 - .02 * np.abs(np.sin(a)))
        rand.append(tuch[k, 1].min() if k.any() else rand[-1] if rand else vorn - .02)
        nah = k & (tuch[:, 1] < rand[-1] + .022)
        r.append(weit[nah].max() if nah.any() else bx / 2)
    glatt = lambda v: np.convolve(np.pad(v, 2, "edge"), [.1, .2, .4, .2, .1], "valid")
    # Both sides the same, and never up again towards the ears.
    rand = np.minimum(rand, rand[::-1])
    for i in range(len(w) // 2 - 1, -1, -1):
        rand[i] = rand[-1 - i] = min(rand[i], rand[i + 1])
    rand, r = glatt(rand), glatt((np.array(r) + r[::-1]) / 2)
    welle = .0006 * np.sin(w * 13)
    # Towards the ends it sinks into the cloth.
    aus_ = .0055 * np.clip((np.abs(w) - .78) / .34, 0, 1) ** 1.5
    aus.append([np.stack([np.sin(w) * (r + e - aus_ + welle * (e > .002)), rand + h, z + np.cos(w) * (r + e - aus_ + welle * (e > .002))], -1) for h, e in ((.001, -.003), (-.002, .0008), (-.0005, .0034), (.006, .0042), (.0125, .0034), (.0145, .0006), (.014, -.003))])
    m, hoch, vor, r_, wk, strahl = schlinge(art, stufe, kopf)
    # From behind the jaw down and round, not over the crown.
    k = np.flatnonzero(np.cos(wk) < .05)
    # It lies on the cheek, where a taut line would bridge the hollow.
    d = kopf - m
    nah = np.abs(d @ vor) < .013
    d = np.column_stack([d[nah, 0], d[nah] @ hoch])
    dw, dr = np.arctan2(d[:, 0], d[:, 1]), np.hypot(d[:, 0], d[:, 1])
    an = np.array([dr[np.abs((dw - a + np.pi) % (2 * np.pi) - np.pi) < .2].max(initial=0) for a in wk])
    an = np.where(an > .5 * r_, np.minimum(an, r_), r_)
    r_ = np.convolve(np.pad(an, 1, "wrap"), [.25, .5, .25], "valid")
    welle = .0008 * np.sin(5 * wk[k])
    aus.append([m + (strahl[k, :1] * [1, 0, 0] + strahl[k, 1:] * hoch) * (r_[k] + e)[:, None] + vor * (v + welle)[:, None] for v, e in ((-.0068, -.002), (-.0056, .0022), (0, .0032), (.0056, .0022), (.0068, -.002))])
    fertig = []
    for ringe in aus:
        q = np.array(ringe)
        nn, t = gitter(q, False)
        q = q.reshape(-1, 3)
        if ((q - [0, m[1], z]) * nn).sum() < 0:
            nn, t = -nn, t[:, ::-1]
        fertig.append((q, nn, t, BAND))
    # The bow sits aslant under the jaw, so one sees it.
    j = np.argmin(np.abs(wk - 2.45))
    knoten = m + (strahl[j, 0] * np.array([1, 0, 0]) + strahl[j, 1] * hoch) * (r_[j] + .004) + vor * .006
    enden = [((.9, .1, .35), .016, .55), ((-.5, -.5, .5), .014, .5), ((.35, -1, .4), .022, .3), ((-.1, -1, .45), .019, .3)]
    for richtung, lang, fall in enden[: 4 if stufe == 0 else 2]:
        fertig.append((*gewendet(*lappen(knoten, richtung, lang, .0052, fall)), BAND))
    # At the nape the cloth is drawn together and the rest of it hangs out.
    hinten = tuch[np.abs(wo) > 2.7]
    unten = hinten[:, 1].min() + .016
    y = hinten[hinten[:, 1] < unten + .012]
    nacken = np.array([0, unten, (y[:, 2].min() if len(y) else z - bz / 2) + .002])
    fertig.append((*gewendet(*lappen(nacken, (.12, -.35, -1), .024, .0125, .9, .0026, 6)), BAND))
    return fertig


def schlinge(art, stufe, kopf):
    """The line of a band from the crown down in front of the ears to the chin: middle, axes, and how far out it lies at each angle."""
    z, bx, bz, _, _, oben, _ = KOPF[art]
    oben, z = oben / 2 + .005, z / 2
    kinn = kopf[(kopf[:, 2] > z + .3 * bz) & (np.abs(kopf[:, 0]) < .02), 1].min()
    quer = np.array([0, z - .004 - (z + .30 * bz), oben - kinn])
    lang = np.linalg.norm(quer)
    hoch, vor = np.array([0, quer[2], quer[1]]) / lang, np.array([0, -quer[1], quer[2]]) / lang
    m = np.array([0, (oben + kinn) / 2, (2 * z - .004 + .30 * bz) / 2])
    d = kopf - m
    nah = d[np.abs(d @ vor) < .014]
    huelle = np.column_stack([nah[:, 0], nah @ hoch])
    # The wound linen is part of what it goes round.
    bogen = np.linspace(0, np.pi, 13)
    huelle = np.vstack([huelle, np.column_stack([np.cos(bogen) * (bx / 2 + .004), .035 + np.sin(bogen) * (lang / 2 - .035)])])
    ecken = huelle[ConvexHull(huelle).vertices]
    n = 24 if stufe == 0 else 12
    w = np.arange(n) * 2 * np.pi / n
    strahl = np.column_stack([np.sin(w), np.cos(w)])
    a, b = ecken, np.roll(ecken, -1, 0)
    kante = b - a
    aussen = np.column_stack([kante[:, 1], -kante[:, 0]])
    weit = (aussen * a).sum(1) / np.maximum(strahl @ aussen.T, 1e-9)
    r_ = np.where(strahl @ aussen.T > 1e-9, weit, 9).min(1)
    return m, hoch, vor, r_, w, strahl


def kinnband(art, stufe, kopf):
    """One turn goes under the chin, as for a toothache, with a knot on the crown whose ends stand up like ears."""
    m, hoch, vor, r_, w, strahl = schlinge(art, stufe, kopf)
    ringe = [m + (strahl[:, :1] * [1, 0, 0] + strahl[:, 1:] * hoch) * (r_ + e)[:, None] + vor * (v + .0015 * np.sin(3 * w))[:, None] for v, e in ((-.0125, -.002), (-.011, .0035), (0, .0045), (.011, .0035), (.0125, -.002))]
    q = np.array(ringe)
    nn, t = gitter(q, True)
    aus = [(q.reshape(-1, 3), nn, t)]
    if stufe < 2:
        scheitel = m + hoch * (r_[0] + .003)
        for seite, laenge in ((-1, .034), (1, .026)):
            # A flat end of cloth, narrow at the knot, seen from both sides.
            s_ = np.linspace(0, 1, 5)
            mitte = scheitel + np.column_stack([seite * (.004 + laenge * s_ ** .8), laenge * .8 * np.sin(s_ * 2.1), .004 * s_])
            breit = .0045 + .008 * s_
            dick = .0022
            rund = np.array([[0, 1], [1, 0], [0, -1], [-1, 0]])
            ohr = np.array([[c + [-seite * k[1] * dick * .7, k[1] * dick, k[0] * b_] for k in rund] for c, b_ in zip(mitte, breit)])
            ohr = np.concatenate([ohr[:1].mean(1, keepdims=True).repeat(4, 1), ohr, ohr[-1:].mean(1, keepdims=True).repeat(4, 1)])
            nn, t = gitter(ohr, True)
            aus.append((ohr.reshape(-1, 3), nn, t))
    fertig = []
    for q, nn, t in aus:
        # Triangles that turn the right way enclose a positive volume.
        c = q.mean(0)
        if len(fertig) == 0:
            falsch = ((q - m) * nn).sum() < 0
        else:
            u = q[t] - c
            falsch = np.einsum("ij,ij->i", u[:, 0], np.cross(u[:, 1], u[:, 2])).sum() < 0
        if falsch:
            nn, t = -nn, t[:, ::-1]
        fertig.append((q, nn, t, BINDE))
    return fertig


def kante(p, dreiecke, hoehe):
    """Cuts cloth level: whatever hangs below slides up along the edge to its highest neighbour."""
    q = p.copy()
    e = np.concatenate([dreiecke[:, [i, j]] for i in range(3) for j in range(3) if i != j])
    e = e[(p[e[:, 0], 1] < hoehe) & (p[e[:, 1], 1] >= hoehe)]
    e = e[np.argsort(p[e[:, 1], 1], kind="stable")]
    a, b = p[e[:, 0]], p[e[:, 1]]
    q[e[:, 0]] = a + (b - a) * ((hoehe - a[:, 1]) / (b[:, 1] - a[:, 1]))[:, None]
    return q


# How far the mail shows below the tabard.
SAUM = .027


def saum(p, normal, dreiecke):
    """The hem once more, a hand lower and closer to the leg: mail under the tabard."""
    ids, d = np.unique(dreiecke.ravel(), return_inverse=True)
    q = p[ids] - normal[ids] * .005
    m = (q[:, 2].min() + q[:, 2].max()) / 2
    q[:, 0] *= .97
    q[:, 2] = m + (q[:, 2] - m) * .97
    q[:, 1] -= SAUM
    return ids, q, d.reshape(-1, 3)


def streifen(p, normal, dreiecke, schulter, ellbogen, baender=STREIFEN_ORT):
    """Bands round a limb, cut straight across it."""
    aus = []
    d = ellbogen - schulter
    s = (p - schulter) @ d / (d @ d)
    for von, bis, dick in baender:
        t = dreiecke[(s[dreiecke].max(1) > von) & (s[dreiecke].min(1) < bis)]
        ids, neu = np.unique(t.ravel(), return_inverse=True)
        q = p[ids] + (np.clip(s[ids], von, bis) - s[ids])[:, None] * d + normal[ids] * dick
        aus.append((ids, q, neu.reshape(-1, 3)))
    return aus
