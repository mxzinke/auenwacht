"""Wardrobe and pattern coordinates in the bind pose, before body scaling."""

import numpy as np


def farbe(hexadezimal):
    return (np.frombuffer(bytes.fromhex(hexadezimal), dtype="B") / 255.0) ** 2.2


# Pattern, outer cloth, trim, sleeves, headwear, hat colour, model.
BERUFE = {
    "schmied": (1, "e3c3a0", "56362c", "be876c", "", "603629", 0),
    "baecker": (2, "fff4da", "ba5f3e", "fff8e6", "coif", "fff9e6", 1),
    "mueller": (2, "dce6e3", "6e8994", "e6dbc5", "cap", "a7ac9f", 3),
    "holzfaeller": (3, "eea968", "542e26", "d5bf98", "felt", "954328", 2),
}


def trachten(art, basis):
    for tracht in basis:
        tracht["teile"] = [t for t in tracht["teile"] if t not in ("smock", "apron")]
        yield tracht
    if art == "kind":
        return
    for rolle, (muster, stoff, saum, arm, hut, farbton, kopf) in BERUFE.items():
        teile = ["body", "shirt", "shoes", "belt", "tunic", "skirt"]
        if art == "mann":
            if hut != "coif":
                teile += ["hair"]
            if kopf in (0, 3):
                teile += ["beard"]
            if rolle == "holzfaeller":
                teile += ["pouch"]
        elif hut in ("felt", "cap"):
            hut = "kerchief"
        if hut:
            teile += [hut]
        elif art == "frau":
            teile += ["hair", "braid"]
        yield dict(
            rolle=rolle,
            teile=teile,
            gesicht=basis[kopf]["gesicht"],
            farben=basis[kopf]["farben"],
            schnitt=(muster, stoff, saum, arm, farbton),
        )


def kleiden(art, tracht, index, ort, teil, ton, **daten):
    rolle = tracht.get("rolle")
    frau = art == "frau"
    x, y, z = ort.T
    f = daten["COLOR_0"].copy()
    muster = {"wache": 4, "raeuber": 5, "haendler": 6}.get(rolle, 0)
    if "schnitt" in tracht:
        muster, stoff, saum, arm, hut = tracht["schnitt"]
        f[ton == 3] = farbe(stoff)
        f[ton == 4] = farbe(saum)
        f[ton == 7] = farbe(arm)
        f[np.isin(teil, [10, 11, 12, 13, 14, 15, 16])] = farbe(hut)
    f[teil == 3] = farbe("b78157")
    f[ton == 1] = farbe("73503d" if rolle != "mueller" else "dfd1c0")
    f[teil == 2] = farbe("935631")
    f[teil == 13] = farbe("ffd686")
    f[teil == 21] = farbe("939dac")
    f[ton == 8] = farbe("796050")
    f[np.isin(teil, [0, 18]) & (ton != 8)] = 1.0
    if muster in [1, 2, 3]:
        # Soften the dye boundary at the armhole.
        a = (teil == 4) & (ton == 3)
        r = np.clip((abs(x[a]) - (0.125 if frau else 0.157)) / 0.065, 0, 1)[:, None]
        f[a] += (farbe(arm) - f[a]) * r
    if rolle == "mueller":
        f[(teil == 4) & (ton == 3)] *= [0.72, 0.83, 1.0]
    if rolle == "schmied":
        f[(teil == 4) & (ton == 3)] *= [0.71, 0.63, 0.54]
    # Shadow along the waist and under sleeves, even when shadow maps are off.
    mitte = 0.907 if frau else 1.005
    laenge = 1.32 if frau else 1.50
    f[teil != 3] *= (1 - 0.32 * np.exp(-(((y[teil != 3] - mitte) / 0.045) ** 2)))[:, None]
    f[(teil == 1) & (abs(x) < 0.22)] *= 0.6
    if rolle == "schmied":
        s = np.isin(teil, [0, 1, 18]) & (abs(x) > 0.23) & (y < 1.17)
        f[s] *= (0.44 + 0.22 * np.sin(y[s] * 47 + x[s] * 17))[:, None]

    # Assign whole triangles to panels. Split only the seam vertices.
    tri = index.reshape(-1, 3)
    t = teil[tri[:, 0]]
    ax = abs(x[tri]).mean(1)
    h = y[tri].mean(1)
    vor = z[tri].mean(1)
    gesicht = (t == 0) & (h > (1.31 if frau else 1.47)) & (vor > (0.07 if frau else 0.09))
    bein = np.isin(t, [0, 18]) & (ton[tri[:, 0]] == 8)
    arm = (ax > (0.203 if frau else 0.245)) & (h > mitte - 0.038)
    rumpf = np.isin(t, [4, 5, 20, 22, 23]) & ~arm
    leder = np.isin(t, [2, 7])
    haut = np.isin(t, [0, 18]) & ~bein & ~gesicht
    gruppe = np.select(
        [gesicht, haut, bein, rumpf, t == 3, leder, np.isin(t, [8, 9, 17]), t == 13],
        [12 + frau, 16, 17, muster, 10, 18, 9, 11],
        8,
    )
    winkel = np.arctan2(x, z - 0.035) / (2 * np.pi)
    hinten = np.ptp(winkel[tri], axis=1) > 0.5
    k = gruppe[:, None] * 2 + (hinten[:, None] & (winkel[tri] < 0))
    code, neu = np.unique((k * len(x) + tri).ravel(), return_inverse=True)
    ids = code % len(x)
    g = code // len(x) // 2
    rund = winkel[ids] + (code // len(x)) % 2
    u, v = 256 + rund * 476, np.interp(y[ids], [0.08 if frau else 0.50, mitte, laenge], [482, 190, 8])
    a, b, c = x[ids], y[ids], z[ids]

    def feld(n, r, s):
        ok = g == n
        u[ok] = np.broadcast_to(r, u.shape)[ok]
        v[ok] = np.broadcast_to(s, v.shape)[ok]

    feld(12 + frau, 256 + a * 1690, 200 + ((1.462 if frau else 1.626) - b) * (1790 if frau else 1560))
    feld(16, 52 + 76 * a + 80 * c, 117 + 28 * b)
    feld(17, 256 + a * 990, 490 - b * 418)
    feld(10, 256 + rund * 478, 50 + ((0.925 if frau else mitte) - b) * 840)
    feld(18, 256 + a * 1000, 325 + c * 610)
    feld(8, 256 + a * 550, 502 - (b - 0.78) * 460)
    feld(9, 256 + rund * 476, 460 - (b - (1.26 if frau else 1.46)) * 1200)
    feld(11, 256 + a * 1180, 256 + (c - 0.05) * 920)
    # Match the value of the sleeve to the tabard near the shoulder.
    farben = f[ids].copy()
    if muster == 2:
        farben[(g == 8) & (teil[ids] == 4) & (ton[ids] == 3)] *= [0.37, 0.35, 0.32]
    if muster == 3:
        farben[(g == 8) & (teil[ids] == 4) & (ton[ids] == 3)] *= [0.66, 0.38, 0.26]
    g = np.choose(np.clip(g - 15, 0, 3), [g, 12, 8, 10])
    uv = (np.column_stack([u, v]).clip(6, 506) + 512 * np.column_stack([g % 4, g // 4])) / 2048.0
    daten.pop("COLOR_0")
    return neu, dict(TEXCOORD_0=uv, COLOR_0=farben, **{k: a[ids] for k, a in daten.items()})
