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


# Hair, headwear, outer cloth, portliness, shoulder width, forward lean.
LEUTE = {
    "mann": [
        ("895438","hood","3274a7", .12,.07,.00),
        ("63331e","coif","468640",-.12,-.07,.01),
        ("b6803f","straw","388ebd",.00,.05,.00),
        ("d0c0a3","cap","d99837",-.06,.00,.035),
        ("948270","hood","305b91",-.16,-.05,.05),
        ("9d7046","coif","539643",.28,.08,.00),
        ("af7740","felt","397eae",-.13,-.04,.00),
        ("e8ddc6","felt","db993c",.20,.04,.025),
    ],
    "frau": [
        ("65402c","veil","c14432",.20,.07,.00),
        ("844429","kerchief","2f84ae",-.04,.00,.00),
        ("604631","coif","418346",-.12,-.04,.03),
        ("d7a354","hair","e8a638",.00,-.05,.00),
        ("c5ad8a","veil","a4402e",.05,.00,.05),
        ("66351f","kerchief","3886a2",.21,.06,.00),
        ("7d4927","coif","609143",.09,.00,.00),
        ("e6d3af","hair","e2a233",.13,.00,.035),
    ],
    "kind": [
        ("ba7d3b","hair","e8ad3d",.02,.00,.00),
        ("754024","hood","337698",.08,.04,.00),
        ("86502e","hair","c27c35",-.06,.01,.00),
        ("613924","hood","378e92",-.04,.00,.00),
        ("d27e2d","hair","e59e44",.10,.04,.00),
        ("6a392a","hood","346887",.03,.00,.00),
    ],
}


def trachten(art, basis):
    for i, (haar,hut,stoff,*_) in enumerate(LEUTE[art]):
        teile=["body","shirt","shoes","belt","tunic","skirt",hut]
        if art=="mann":
            if i in (0,3,4,7):
                teile+=["beard"]
            if hut in ("felt","straw","cap"):
                teile+=["hair"]
        if art=="frau" and i in (1,3,5,7):
            teile+=["braid"]
        if art=="kind" and i in (0,4):
            teile=["body","shirt","shoes","belt","wams","thighs",hut]
        farbton={"coif":"fff4de","veil":"f4e4c4","felt":"744126","cap":"743823","hood":stoff if art=="mann" else "b43223"}.get(hut,"ae342b")
        yield dict(teile=teile,gesicht=basis[i%min(4,len(basis))]["gesicht"],farben=basis[0]["farben"],person=i,
                   schnitt=(5 if art=="kind" and i==2 else 0,stoff,("ffc968" if i%2==0 else "fff1d2"),"ffebc4",farbton))
    if art=="kind":
        return
    for t in basis[4:]:
        yield t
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
        yield dict(rolle=rolle,teile=teile,gesicht=basis[kopf]["gesicht"],farben=basis[kopf]["farben"],
                   person=kopf,schnitt=(muster,stoff,saum,arm,farbton))


def formen(art,person,ort,teil,daten,schlank=False):
    x,y,z = ort.T
    pos=daten["POSITION"]
    frau=art=="frau"
    _,_,_,bauch,schulter,neige=LEUTE[art][person]
    if schlank:
        # Blades and spears stop at this body.
        bauch=schulter=neige=0
    mitte=.91 if frau else 1.005
    brust=1.23 if frau else 1.38
    # Change volume without touching joint centres or the soles.
    taille = np.exp(-((y-mitte-.06)/.18)**2)*np.clip((.285-abs(x))/.09,0,1)
    pos[:,0]*=1+.64*bauch*taille+schulter*np.exp(-((y-brust)/.136)**2)
    pos[:,2]+=bauch*(z-.016)*taille
    pos[:,2]+=neige*np.clip((y-mitte)/.45,0,1)
    kopf=np.clip((y-(1.31 if frau else 1.48))/.073,0,1)
    pos[:,0]*=1+kopf*.10
    pos[:,1]+=kopf*.10*(y-(1.414 if frau else 1.59))
    pos[:,2]+=kopf*.10*(z-.065)
    # Keep fingers near the original grip, widen the palm outwards.
    hand=np.isin(teil,[0,18])&(abs(x)>(.266 if frau else .33))&(y<brust-.15)
    pos[hand,0]+= .09*(x[hand]-np.sign(x[hand])*(.33 if frau else .39))
    pos[hand,1]+= .09*(y[hand]-(.90 if frau else .942))
    pos[hand,2]+= .08*(z[hand]-(.219 if frau else .285))
    if art=="mann":
        bart=teil==8
        pos[bart,1]+= (1.59-y[bart])*[.27,0,0,.14,.42,0,0,-.17][person]
        if person in (3,7):
            pos[teil==9,0]*=1.04
    if art=="kind":
        rock=teil==23
        pos[rock,1]+=np.clip((.86-y[rock])*.25,0,.09)*[0,1,0,.65,0,-.45][person]


def kleiden(art, tracht, index, ort, teil, ton, **daten):
    rolle = tracht.get("rolle")
    frau = art == "frau"
    x, y, z = ort.T
    person=tracht.get("person",0)
    formen(art,person,ort,teil,daten,rolle in ("wache","raeuber"))
    if {"coif","hood","veil","kerchief"}.intersection(tracht["teile"]):
        # Tuck the ears under the cloth.
        breite=.076 if frau else .079
        ohr=(teil==0)&(abs(x)>breite)&(z<.075)&(y>(1.36 if frau else 1.53))
        daten["POSITION"][ohr,0]*=breite/abs(x[ohr])
    kopf=person+{"mann":0,"frau":8,"kind":16}[art]
    f = daten["COLOR_0"].copy()
    muster = {"wache": 4, "raeuber": 5, "haendler": 6}.get(rolle, 0)
    if "schnitt" in tracht:
        muster, stoff, saum, arm, hut = tracht["schnitt"]
        f[ton == 3] = farbe(stoff)
        f[ton == 4] = farbe(saum)
        f[ton == 7] = farbe(arm)
        f[np.isin(teil, [10, 11, 12, 13, 14, 15, 16])] = farbe(hut)
    f[teil == 3] = farbe("b78157")
    f[ton == 1] = farbe(LEUTE[art][person][0])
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
        farben[(g == 8) & (teil[ids] == 4) & (ton[ids] == 3)] *= [0.72, 0.7, 0.66]
    if muster == 3:
        farben[(g == 8) & (teil[ids] == 4) & (ton[ids] == 3)] *= [0.66, 0.38, 0.26]
    # Six expressions per tile, plus unpainted skin samples for the limbs.
    for ok,n in ((g==12+frau,kopf),(g==16,0)):
        u[ok]=u[ok].clip(12,500)*170/512+n%3*170
        v[ok]=v[ok].clip(12,500)/2+n%6//3*256
        g[ok]=12+n//6
    g = np.choose(np.clip(g - 15, 0, 3), [g, 12, 8, 10])
    uv = (np.column_stack([u, v]).clip(6, 506) + 512 * np.column_stack([g % 4, g // 4])) / 2048.0
    daten.pop("COLOR_0")
    return neu, dict(TEXCOORD_0=uv, COLOR_0=farben, **{k: a[ids] for k, a in daten.items()})
