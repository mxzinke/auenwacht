"""Iron for the watch: cap, kettle hat with mail behind it, the hem of a mail shirt and stripes on the sleeve.

Everything in half metres of the bind pose, like the base mesh. Part 24 is mail, 25 the stripe, 26 a bandage."""

import numpy as np
from scipy.spatial import ConvexHull

KETTE, STREIFEN, BINDE, HELM = 24, 25, 26, 21
STREIFEN_ORT = ((.36, .45, .0035), (.55, .64, .0035))
# Wound three times round, each turn over the last.
BINDE_ORT = ((.20, .42, .003), (.37, .59, .0048), (.54, .77, .0036))
# Middle of the skull in z, half width, half depth, brow, nape, crown, end of the mail at the neck.
KOPF = {"mann": (0.056, 0.121, 0.137, 1.676, 1.628, 1.792, 1.475), "frau": (0.046, 0.113, 0.126, 1.504, 1.452, 1.629, 1.325)}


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


def kinnband(art, stufe, kopf):
    """One turn goes under the chin, as for a toothache, with a knot on the crown whose ends stand up like ears."""
    z, bx, bz, _, _, oben, _ = KOPF[art]
    oben, z = oben / 2 + .005, z / 2
    kinn = kopf[(kopf[:, 2] > z + .3 * bz) & (np.abs(kopf[:, 0]) < .02), 1].min()
    # From the crown down in front of the ears to the chin.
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


def saum(p, dreiecke):
    """The hem once more, a hand lower and closer to the leg: mail under the tabard."""
    ids, d = np.unique(dreiecke.ravel(), return_inverse=True)
    q = p[ids].copy()
    m = (q[:, 2].min() + q[:, 2].max()) / 2
    q[:, 0] *= .955
    q[:, 2] = m + (q[:, 2] - m) * .955
    q[:, 1] -= .027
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
