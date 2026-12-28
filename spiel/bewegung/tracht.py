"""Wardrobe and pattern coordinates in the bind pose, before body scaling."""

import numpy as np

import gewand
from gewand import ENDE, HALSKRAGEN, HANDSCHUH, UMHANG
from ruestung import BAND, BINDE, KETTE, STREIFEN


def farbe(hexadezimal):
    return (np.frombuffer(bytes.fromhex(hexadezimal), dtype="B") / 255.0) ** 2.2


def matt(h):
    """Unbleached linen and undyed wool: nothing pale is brighter than this, else it burns out in the morning sun."""
    c = [*bytes.fromhex(h)]
    hell, rest = max(c), min(c)
    return h if hell <= HELL or rest < 0.65 * hell else "".join(f"{round(x * HELL / hell):02x}" for x in c)


HELL = 0xcf


# A coif is bleached. The painted weave takes a third of the light away, so this is no brighter than flour in the sun.
GEBLEICHT = "f1e4c6"


# Trade: pattern, outer cloth, trim, sleeves, hat, hat colour, portliness, shoulders, extras.
BERUFE = {
    "schmied": (1, "e3c3a0", "56362c", "be876c", "", "", .03, .10, ()),
    "baecker": (2, "f2dfb8", "ba5f3e", "cdbb95", "coif", GEBLEICHT, .22, .03, ()),
    "mueller": (2, "dce6e3", "6e8994", "cdbb95", "cap", "a7ac9f", .10, .05, ()),
    "holzfaeller": (3, "eea968", "542e26", "d5bf98", "", "", .02, .08, ("pouch",)),
    "saeger": (3, "d9b06a", "5b3a22", "efe0bd", "", "", -.04, .05, ("pouch",)),
    "fischer": (7, "5f9db5", "efe0b8", "cdbb95", "cap", "35566b", .0, .04, ()),
    "bauer": (5, "a9b35a", "6b4a2a", "efe3c4", "straw", "ffd686", .0, .03, ()),
    "steinhauer": (1, "cfccc0", "6a5a4a", "d6cfbf", "cap", "8a6644", .0, .09, ()),
    "schuerfer": (5, "a89c88", "4d3a2b", "d6c7a8", "cap", "5d4a38", -.05, .06, ()),
    "brauer": (1, "d97f52", "5a2f22", "f0dcb8", "", "", .27, .06, ()),
    "wirt": (2, "c9503f", "6d2a20", "fff2d8", "", "", .20, .03, ()),
    "schaefer": (0, "d9c7a2", "7a5c3a", "ece0c6", "felt", "8a7350", -.05, .0, ("gown",)),
    "foerster": (3, "6d9f4e", "3c2a1c", "d8cfa6", "felt", "3f6b38", -.03, .03, ("pouch",)),
    "fuhrmann": (5, "b98a58", "4b2f1d", "e2d0a8", "felt", "5c4030", .08, .05, ()),
    "sieder": (2, "cfe0e4", "4d7f93", "cdbb95", "cap", "e4e9e2", .04, .0, ()),
    "zimmermann": (3, "cfa65f", "3f2c20", "e8d9b4", "felt", "3a2f2a", .0, .05, ("pouch",)),
}

# Trades in breeches: what they wear below, and the sash.
HOSEN = {
    "holzfaeller": ("5e4c3a", ""), "saeger": ("7d6a54", "a8372a"), "fischer": ("8b8270", ""), "bauer": ("6b563f", ""),
    "schuerfer": ("4f4a42", ""), "foerster": ("6f5c45", ""), "fuhrmann": ("5d5648", "2f6fa3"), "zimmermann": ("4c4a48", "2f6fa3"),
}


# Hair, headwear, outer cloth, portliness, shoulder width, cut, what is worn below, sash.
# The order follows the painted portraits.
LEUTE = {
    "mann": [
        ("895438", "hood", "3274a7", .12, .07, "weste", "7d6a54", ""),
        ("63331e", "coif", "468640", -.12, -.07, "hemd", "8b8270", "468640"),
        ("b6803f", "straw", "388ebd", .00, .05, "weste", "6b563f", ""),
        ("b09a78", "cap", "d99837", -.06, .00, "weste", "857b69", "2f6fa3"),
        ("948270", "hood", "305b91", -.16, -.05, "rock", "4c4a48", ""),
        ("9d7046", "coif", "539643", .28, .08, "rock", "6f5c45", ""),
        ("af7740", "straw", "397eae", -.13, -.04, "weste", "75654e", ""),
        ("bfb4a0", "felt", "db993c", .20, .04, "weste", "5e4c3a", "a8372a"),
    ],
    "frau": [
        ("65402c", "veil", "c14432", .20, .07, "mieder", "7a6d5a", ""),
        ("844429", "kerchief", "2f84ae", -.04, .00, "hemd", "a39478", "2f84ae"),
        ("604631", "coif", "418346", -.12, -.04, "mieder", "8a7a5e", ""),
        ("d7a354", "hair", "e8a638", .00, -.05, "mieder", "8d8472", "2f6fa3"),
        ("c5ad8a", "veil", "a4402e", .05, .00, "kleid", "", ""),
        ("66351f", "kerchief", "3886a2", .21, .06, "mieder", "9b8560", ""),
        ("7d4927", "coif", "609143", .09, .00, "mieder", "77705f", "a8372a"),
        ("d0ac70", "hair", "e2a233", .13, .00, "kleid", "", "8c3a2c"),
    ],
    "kind": [
        ("ba7d3b", "hair", "e8ad3d", .02, .00, "weste", "7d6a54", ""),
        ("754024", "hood", "337698", .08, .04, "rock", "", ""),
        ("86502e", "hair", "c27c35", -.06, .01, "rock", "7d7564", ""),
        ("613924", "hood", "378e92", -.04, .00, "weste", "6f6a5e", ""),
        ("d27e2d", "hair", "e59e44", .10, .04, "weste", "6b563f", "2f6fa3"),
        ("6a392a", "hood", "346887", .03, .00, "rock", "857b69", ""),
    ],
}
BART = (0, 3, 4, 7)
ZOPF = (1, 3, 5, 7)
KAHL = (5,)
DUTT = (2, 6)
LEINEN = "cdbb95"


class Saum(dict):
    """A hem in a deeper shade of the same cloth."""

    def __missing__(self, stoff):
        return "".join(f"{int(c * 0.72):02x}" for c in bytes.fromhex(stoff))


SAUM = Saum()
UMHAENGE = ["7f8f8c", "9c5a40", "7d8c58", "6b5b48", "5f7f9c"]
HANDSCHUHE = ["8a7f70", "8c4a34", "56616b"]


def grundfarben():
    """What the game must know to dye a cloth anew: the cloth on top and the one below."""
    aus = {}
    for art, leute in LEUTE.items():
        for i, (_, _, stoff, _, _, _, unten, _) in enumerate(leute):
            aus[f"{art}{i}"] = [farbe(matt(stoff)).tolist(), farbe(matt(unten or stoff)).tolist()]
        if art != "kind":
            for name, b in BERUFE.items():
                aus[f"{art}_{name}"] = [farbe(matt(b[1])).tolist(), farbe(matt(HOSEN.get(name, (b[1],))[0])).tolist()]
    return aus


# Strangers, traders and enemies: face, shape, hair, beard, hat, hat colour,
# then pattern, outer cloth, trim, sleeves, portliness, extras.
FREMDE = {
    "mann": {
        "raeuber": (0, 1, "3b2a1c", 1, "hood", "565a3c", 5, "7a6040", "4a4630", "a8987a", .0, ("pouch",)),
        "raufbold": (5, 2, "4a392d", 1, "", "", 5, "7a3f2e", "3a2a20", "94846a", .16, ()),
        "strolch": (2, 0, "8a5c34", 0, "cap", "46543a", 5, "656a4e", "33302a", "b09a78", -.12, ("pouch",)),
        "blech": (3, 3, "6a5a48", 1, "helm", "8a8478", 5, "57524a", "8a3a2c", "9a8a70", .12, ()),
        "fuchs": (4, 1, "a5522e", 0, "hood", "7a3a2c", 5, "5d5844", "2f2a22", "a08c68", -.05, ("pouch",)),
        "dieb": (22, 2, "a5682e", 0, "cap", "5a4632", 5, "b98a3c", "4a3826", "d8c8a0", -.12, ("pouch",)),
        "gauner": (6, 1, "3a2a22", 0, "hood", "4a4858", 0, "5a5468", "2e2a36", "9a92a0", -.08, ()),
        "soldat": (4, 3, "a89c8c", 1, "helm", "a7acb4", 5, "8a6a4c", "4c3626", "b8a68c", .06, ()),
        "pilger": (7, 3, "c8b698", 1, "felt", "6a4a34", 6, "9a6c46", "5c3c28", "d8c4a0", .06, ("gown",)),
        "spielmann": (5, 0, "44301f", 0, "cap", "b23a2c", 6, "e0a63a", "9c2f2a", "f4e6c8", -.06, ()),
        "bader": (23, 0, "3a2a22", 1, "", "", 2, "d8cdb8", "6a4a34", "eee4d0", .04, ()),
        "bote": (6, 2, "8a5c34", 0, "cap", "b08c60", 6, "3e6c96", "d8b46a", "e6dcc4", -.06, ("pouch",)),
        "salz": (3, 3, "8e8a84", 1, "cap", "6c6862", 6, "7c94ac", "4a5868", "d8d4c8", .02, ("gown", "pouch")),
        "korn": (5, 1, "c89a5c", 0, "cap", "c8882e", 6, "b8442f", "e0a840", "f4e6c8", .34, ("gown", "pouch")),
        "kraemer": (2, 2, "b0602c", 1, "felt", "4f6a3a", 6, "6f8a44", "8c2f28", "f0e2c2", -.08, ("gown", "pouch")),
    },
    "frau": {
        "tuch": (11, 1, "3a231c", 0, "kerchief", "96282c", 6, "a83a4c", "e2ac48", "3f8c94", .06, ()),
    },
    "kind": {},
}
HAUBEN = {"coif", "hood", "veil"}
# Everybody dyes the own linen: natural, walnut, woad, ochre, madder.
TUCH = {"mann": {1: GEBLEICHT, 5: GEBLEICHT}, "frau": {0: "6f86a0", 2: GEBLEICHT, 4: "b98d4a", 6: "9c5040"}}


def stuecke(art, basis):
    """Heads belong to the person, clothes to the trade. The far level stays in one piece."""
    vorn = {"mann": 0, "frau": 8, "kind": 16}[art]
    form = lambda i: basis[i % min(4, len(basis))]["gesicht"]
    leib = ["body", "shirt", "shoes", "belt", "tunic", "skirt"]
    if art == "frau":
        leib.remove("skirt")
    SCHUERZE = {0: "d3c39d", 5: "c9a44a"} if art == "frau" else {}
    oben = ["body", "shirt", "tunic"]

    def haar(hut, person):
        # A coif or a hood hides the hair, a braid hangs out behind.
        zopf = ["braid"] if art == "frau" and person in ZOPF else []
        kahl = art == "mann" and person in KAHL
        # On a child it looks out over the brow.
        return ([] if hut in HAUBEN and art != "kind" or kahl else ["hair"]) + zopf

    def bart(person):
        return ["beard"] if art == "mann" and person in BART else []

    def eigen(i):
        _, hut, stoff, *_ = LEUTE[art][i]
        if hut in ("hair", ""):
            return "", ""
        if hut == "hood":
            return hut, stoff if art == "mann" else "9a4232"
        if hut in ("coif", "veil"):
            return hut, TUCH[art][i]
        return hut, dict(felt="744126", cap="743823", kerchief="9a3f30", straw="ffd686")[hut]

    def stueck(name, nur, teile, person=0, n=0, g=None, ton="895438", schnitt=(0, "ffffff", "ffffff", "ffffff"), farbton="", bauch=0., schulter=0., **mehr):
        return dict(name=name, nur=nur, teile=teile, person=person, n=n, gesicht=form(person) if g is None else g, haar=ton,
                    farben=basis[0]["farben"], schnitt=(schnitt[0], *map(matt, schnitt[1:]), farbton if farbton == GEBLEICHT else matt(farbton or "895438")), bauch=bauch, schulter=schulter, **mehr)

    def winters(ding):
        """Nobody wears straw in the snow, not from afar either: there the hat is one with the clothes."""
        if "straw" in ding["ganz"]:
            ganz = [t for t in ding["ganz"] if t not in ("straw", "hair")] + ["hood"]
            yield {**ding, "name": ding["name"] + "_winter", "fern": True, "ganz": ganz, "schnitt": (*ding["schnitt"][:4], matt("8c4a34"))}

    for i, (ton, hut, stoff, bauch, schulter, form_, unten_, schaerpe) in enumerate(LEUTE[art]):
        teil, farbton = eigen(i)
        hose = art != "frau" and form_ in ("weste", "hemd")
        unten = ["body", "shirt", "shoes", "belt", "wams", "thighs", "skirt"] if hose else leib
        hemd = form_ == "hemd"
        if i in SCHUERZE:
            unten = unten + ["apron"]
        schnitt = (5 if art == "kind" and i == 2 else 0, LEINEN if hemd else stoff, "e0d0ac" if hemd else SAUM[stoff], LEINEN)
        kopf = haar(teil, i) + bart(i)
        ganz = unten + kopf + ([teil] if teil else [])
        ding = stueck(f"{art}{i}", "leib", unten, i, vorn + i, ton=ton, schnitt=schnitt, farbton=farbton, bauch=bauch, schulter=schulter, ganz=ganz,
                      unten=unten_, schuerze=SCHUERZE.get(i), weit_hose=hose, schaerpe=schaerpe, hemd=hemd, stiefel=art != "frau" and (hose or i % 2 == 0))
        yield ding
        yield from winters(ding)
        # "k" is the head from the portrait, "b" the same one with the hat left at home.
        for name, h, f in [("k", teil, farbton), ("b", "", ""), ("h", "helm" if art == "mann" else "kerchief", ""), ("c", "cap", ""), ("o", "coif", "")]:
            # "h" leaves room for a hat, "c" for a flat cap, "o" for a hood. They bring no cloth themselves.
            offen = name in "hco"
            if name == "b" and not teil:
                continue
            if name == "h" and art == "kind" or name == "c" and art != "mann":
                continue
            # Under a veil the braid is tucked in.
            t = oben + [x for x in haar(h, i) if name != "o" or x != "braid"] + bart(i) + ([h] if h else [])
            yield stueck(f"{art}_{name}{i}", "kopf", t, i, vorn + i, ton=ton, farbton=f, ohne=h if offen else "")
    huete = {n: (b[4], b[5]) for n, b in BERUFE.items() if b[4]} if art != "kind" else {}
    if art == "frau":
        huete = {n: ("coif" if h == "coif" else "kerchief", f if h == "coif" else dict(straw="c9ab63").get(h, f)) for n, (h, f) in huete.items()}
        huete["pilger"] = ("veil", "c9b48c")
    if art == "kind":
        huete = {}
    warm = "veil" if art == "frau" else "hood"
    for i, f in enumerate(["5b7fa0", "8c4a34", "6c7f4a"]):
        huete[f"winter{i}"] = (warm, f)
    for name, (h, f) in huete.items():
        yield stueck(f"{art}_hut_{name}", "hut", oben + [h], farbton=f, hut=h)
    if art != "kind":
        for name, eisen in (("wache", "kappe"), ("ruestung", "helm"), ("verband", "wickel")):
            yield stueck(f"{art}_hut_{name}", "hut", ["body", "gambeson" if art == "mann" else "tunic", "helm"], hut="helm", eisen=eisen, schulter=.05 * (art == "frau"))
        for name in ("rang", "verband"):
            yield stueck(f"{art}_{name}", name, ["body", "gambeson" if art == "mann" else "tunic"], schulter=.05 * (art == "frau"))
    # Loden and wool. A further colour is a further name here, the game counts them.
    for i, f in enumerate(UMHAENGE):
        yield stueck(f"{art}_umhang{i}", "umhang", oben, schnitt=(0, f, SAUM[f], f), farbton=f)
    if art != "kind":
        # Under a cape nobody sees the stripes on the sleeve, so the hem of it shows the rank.
        yield stueck(f"{art}_umhang_rang", "umhang", oben, schnitt=(0, "5f7f9c", "e3a934", "5f7f9c"), farbton="5f7f9c")
    for i, f in enumerate(HANDSCHUHE):
        yield stueck(f"{art}_handschuh{i}", "handschuh", ["body"], schnitt=(0, f, f, f), farbton=f)
    if art == "kind":
        return
    for name, (muster, stoff, saum, arm, h, f, bauch, schulter, extra) in BERUFE.items():
        teile = leib + ([x for x in extra] if art == "mann" else [])
        if "gown" in teile:
            teile = [t for t in teile if t != "skirt"] + ["thighs"]
        unten_, schaerpe = HOSEN.get(name, ("", ""))
        hose = bool(unten_) and art == "mann"
        if hose:
            teile = [t for t in teile if t != "tunic"] + ["wams", "thighs"]
        hut = huete.get(name, ("coif" if art == "frau" else "", "cdbb95"))[0]
        ding = stueck(f"{art}_{name}", "leib", teile, 2, vorn + 2, ton=LEUTE[art][2][0], schnitt=(muster, stoff, saum, arm), farbton=huete.get(name, ("", GEBLEICHT))[1],
                      bauch=bauch, schulter=schulter, rolle=name, unten=unten_, schaerpe=schaerpe, weit_hose=hose, stiefel=hose or art == "mann" and name in ("schmied", "steinhauer"),
                      ganz=teile + (["hair"] if hut not in HAUBEN else []) + ([hut] if hut else []))
        yield ding
        yield from winters(ding)
    if art == "frau":
        # A tabard over the dress; from afar steel-blue cloth passes for the iron on the head.
        for name in ("wache", "ruestung"):
            yield stueck(f"frau_{name}", "leib", leib, 2, vorn + 2, schnitt=(4, "4f86b4", "e0ac48", "e8dcc4"), farbton="7f96ac", schulter=.05, rolle="wache", ganz=leib + ["kerchief"], kette=name == "ruestung")
        # Brown wool like the brothers on the road. The face stays her own.
        yield stueck("frau_pilger", "leib", leib, 2, vorn + 2, schnitt=(6, "8a6040", "5c3c28", "d8c4a0"), farbton="c9b48c", rolle="pilger", ganz=leib + ["veil"])
    if art == "mann":
        t = basis[4]
        teile = [x for x in t["teile"] if x not in ("helm", "hair", "beard")]
        for name in ("wache", "ruestung"):
            yield dict(name=f"mann_{name}", nur="leib", rolle="wache", teile=teile, ganz=t["teile"], gesicht=form(2), farben=t["farben"], person=2, n=2, haar=LEUTE[art][2][0], bauch=0, schulter=0, kette=name == "ruestung")
    for name, (n, g, ton, b, h, f, muster, stoff, saum, arm, bauch, extra) in FREMDE[art].items():
        teile = leib + list(extra)
        if "gown" in teile:
            teile = [t for t in teile if t != "skirt"] + ["thighs"]
        kopf = (["hair"] if h not in HAUBEN else []) + (["braid"] if art == "frau" else []) + (["beard"] if b else []) + ([h] if h else [])
        yield stueck(f"{art}_{name}", "leib", teile, 0, n, form(g), ton, (muster, stoff, saum, arm), f, bauch, 0., rolle=name, ganz=teile + kopf)
        yield stueck(f"{art}_k_{name}", "kopf", oben + kopf, 1 if name == "bader" else 0, n, form(g), ton, farbton=f)


def formen(art,person,ort,teil,daten,bauch,schulter):
    x,y,z = ort.T
    pos=daten["POSITION"]
    frau=art=="frau"
    mitte=.91 if frau else 1.005
    brust=1.23 if frau else 1.38
    # Change volume without touching joint centres or the soles.
    taille = np.exp(-((y-mitte-.06)/.18)**2)*np.clip((.285-abs(x))/.09,0,1)
    pos[:,0]*=1+.64*bauch*taille+schulter*np.exp(-((y-brust)/.136)**2)
    pos[:,2]+=bauch*(z-.016)*taille
    kopf=np.clip((y-(1.31 if frau else 1.48))/.073,0,1)
    pos[:,0]*=1+kopf*.10
    pos[:,1]+=kopf*.10*(y-(1.414 if frau else 1.59))
    pos[:,2]+=kopf*.10*(z-.065)
    if art=="mann":
        bart=teil==8
        # Follow the jaw up towards the ear, tapering the last locks into the cheek.
        bx, by, bz = pos[bart].T
        wange = np.clip((abs(bx) - .035) / .028, 0, 1) * np.clip((.166 - bz) / .033, 0, 1)
        hoch = np.clip((by - 1.49) / .105, 0, 1)
        spitze = np.clip((by - 1.57) / .022, 0, 1)
        pos[bart,2] -= wange * (.005 + .025 * hoch - .008 * spitze + .0015 * np.sin(by * 267))
        pos[bart,0] += np.sign(bx) * wange * (.011 - .005 * hoch - .007 * spitze)
        # At the turned edge the hair catches the same light as the cheek.
        if "NORMAL" in daten:
            n = daten["NORMAL"][bart]
            seite = np.column_stack((np.sign(bx), hoch * .5 - .45, .35 - .2 * hoch))
            n += (seite - n) * (.72 * wange[:,None])
            daten["NORMAL"][bart] = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-8)
        pos[bart,1]+= (1.59-y[bart])*[.27,0,0,.14,.42,0,0,-.17][person]
        if person in (3,7):
            pos[teil==9,0]*=1.04
    if art=="kind":
        rock=teil==23
        pos[rock,1]+=np.clip((.86-y[rock])*.25,0,.09)*[0,0,0,0,0,-.45][person]


def zipfel(pos, normal, index, g, lose):
    """The hood runs out into a tip that hangs down the back, and lies in soft folds."""
    if not len(g):
        return
    # Measured on the head itself, so that it fits children as well.
    oben = pos[g, 1].max()
    kopf = pos[g[pos[g, 1] > oben - .09]]
    mass = np.ptp(kopf[:, 0]) / .23
    r = (pos[g] - [0, oben - .125 * mass, (kopf[:, 2].max() + kopf[:, 2].min()) * .5]) / mass
    l = np.linalg.norm(r, axis=1)
    d = r / np.maximum(l, 1e-6)[:, None]
    f = np.clip((d @ [0, .5, -.866] - .66) / .34, 0, 1)
    f = f * f * (3 - 2 * f)
    zug = np.stack([0 * f + .012 * f * f, .085 * f - .13 * f ** 4, -.135 * f - .03 * f ** 3], axis=1)
    # Drawn out it also grows narrower.
    zug[:, 0] -= r[:, 0] * .55 * f
    # Folds round the neck and up the back of the head.
    hals = np.exp(-((r[:, 1] + .17) / .06) ** 2)
    zug += d * (.008 * hals * np.sin(r[:, 1] * 150 + 2.2 * np.sin(np.arctan2(r[:, 0], r[:, 2]) * 2)))[:, None]
    zug += d * (.005 * np.clip(-d[:, 2], 0, 1) * np.sin(r[:, 0] * 90 + r[:, 1] * 25))[:, None]
    pos[g] += zug * mass
    lose[g] = .8 * f
    if normal is None:
        return
    tri = index.reshape(-1, 3)
    tri = tri[np.isin(tri, g).all(axis=1)]
    n = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
    # Vertices on a seam of the texture share their place.
    _, ort = np.unique(np.round(pos * 5000).astype(np.int64), axis=0, return_inverse=True)
    ort = ort.ravel()
    s = np.zeros((ort.max() + 1, 3))
    for k in range(3):
        np.add.at(s, ort[tri[:, k]], n)
    s = s[ort[g]]
    l = np.linalg.norm(s, axis=1)
    ok = l > 1e-12
    normal[g[ok]] = s[ok] / l[ok, None]


def ankleiden(art, tracht, daten, x, y, z, teil, ton, mitte):
    """Roomy breeches, and boots up to the calf."""
    mass, pos = {"mann": 1.0, "frau": 0.89, "kind": 0.665}[art], daten["POSITION"]
    if tracht.get("weit_hose"):
        # The waistcoat hangs over the hips like a short skirt.
        s = teil == 23
        pos[s, 1] += np.maximum(mitte - y[s], 0) * 0.46 * mass
        # Roomy breeches, tucked into the boots.
        s = np.isin(teil, [0, 18]) & (y > 0.40) & (y < 0.8) & (abs(x) < 0.25)
        weit = 0.034 * np.sin(np.clip((y[s] - 0.40) / 0.38, 0, 1) * np.pi) ** 0.7 * mass
        if art == "kind":
            # Below the skirt there is no room for it.
            saum = mitte - (mitte - y[teil == 23].min(initial=mitte)) * 0.54
            weit = weit * np.clip((saum - 0.01 - y[s]) / 0.07, 0, 1) - 0.012 * np.clip((y[s] - saum + 0.05) / 0.07, 0, 1)
        for seite in (-1, 1):
            b = x[s] * seite > 0
            m = np.array([0.098 * seite, z[s][b].mean()])
            r = np.column_stack([x[s][b], z[s][b]]) - m
            r /= np.maximum(np.linalg.norm(r, axis=1, keepdims=True), 1e-6)
            k = np.flatnonzero(s)[b]
            pos[k, 0] += r[:, 0] * weit[b] * np.where(r[:, 0] * seite < 0, 0.45, 1)
            pos[k, 2] += r[:, 1] * weit[b]
    if tracht.get("stiefel"):
        s = (teil == 0) & (ton == 8) & (y < 0.43)
        weit = 0.013 * np.clip((0.43 - y[s]) / 0.03, 0, 1) * mass
        for seite in (-1, 1):
            b = x[s] * seite > 0
            m = np.array([x[s][b].mean(), z[s][b].mean()])
            r = np.column_stack([x[s][b], z[s][b]]) - m
            r /= np.maximum(np.linalg.norm(r, axis=1, keepdims=True), 1e-6)
            k = np.flatnonzero(s)[b]
            pos[k, 0] += r[:, 0] * weit[b]
            pos[k, 2] += r[:, 1] * weit[b]


def zuschneiden(art, tracht, index, ort, teil, ton, daten, mitte):
    """Sets the sleeves in along a clean line and puts on a belt or a sash that fits what is under it."""
    stufe, mass = tracht["stufe"], {"mann": 1.0, "frau": 0.89, "kind": 0.665}[art]
    felder = dict(ort=ort, teil=teil, ton=ton, arm=np.zeros(len(ort), bool), paspel=np.zeros(len(ort), bool), **daten)
    if tracht["nur"] in ("leib", "hut", "rang"):
        for name, weit in (("arm", 0), ("paspel", .007))[: 1 if stufe else 2]:
            wert = np.where(np.isin(felder["teil"], [4, 5, 22]), gewand.armloch(art, *felder["ort"].T[:2]) - weit, -1.)
            felder[name] = wert > 0
            index, felder = gewand.schneiden(index, wert, felder, ("teil", "ton", "arm", "paspel"))
        felder["paspel"] = felder["arm"] & ~felder["paspel"] & (stufe == 0)
    alt = felder["teil"] == 3
    if alt.any():
        hoehe = felder["POSITION"][alt, 1].mean()
        index = index[~alt[index[:, 0]]]
        stoff = index[np.isin(felder["teil"][index[:, 0]], [4, 5, 20, 22, 23]) & ~felder["arm"][index[:, 0]]]
        binde = bool(tracht.get("schaerpe"))
        stuecke, a, _ = gewand.guertel(felder["POSITION"], stoff, felder["JOINTS_0"], felder["WEIGHTS_0"].astype(float), hoehe, mass, stufe, binde)
        for i, (q, nn, d, g, lose, dy) in enumerate(stuecke):
            if i and art == "kind" and not binde:
                continue
            n, m = len(felder["ort"]), len(q)
            j, w = gewand.vier(g)
            if dy is None:
                o = np.column_stack([q[:, 0] / mass, mitte + (q[:, 1] - hoehe) / mass, q[:, 2] / mass])
            else:
                w_ = np.tile(a, m // len(a))
                o = np.column_stack([np.sin(w_) * .15, (0.925 if art == "frau" else mitte) + dy, .035 + np.cos(w_) * .15])
            dazu = dict(ort=o, teil=3 if dy is not None else ENDE, ton=6, arm=False, paspel=False, POSITION=q, NORMAL=nn, JOINTS_0=j, WEIGHTS_0=w, COLOR_0=1., LOSE=lose * .5)
            for k, v in felder.items():
                neu = np.empty((m, *v.shape[1:]), v.dtype)
                neu[:] = dazu[k]
                felder[k] = np.concatenate([v, neu])
            index = np.concatenate([index, d + n])
    return index, *(felder.pop(k) for k in ("ort", "teil", "ton")), {k: v for k, v in felder.items() if k not in ("arm", "paspel")}, felder["arm"], felder["paspel"]


def kleiden(art, tracht, index, ort, teil, ton, **daten):
    rolle = tracht.get("rolle")
    frau = art == "frau"
    x, y, z = ort.T
    person=tracht["person"]
    formen(art,person,ort,teil,daten,tracht["bauch"],tracht["schulter"])
    if HAUBEN.intersection(tracht["teile"]):
        # Tuck the ears under the cloth.
        breite=.076 if frau else .079
        ohr=(teil==0)&(abs(x)>breite)&(z<.075)&(y>(1.36 if frau else 1.53))
        daten["POSITION"][ohr,0]*=breite/abs(x[ohr])
    if art != "frau":
        zipfel(daten["POSITION"], daten.get("NORMAL"), index, np.flatnonzero(teil == tracht["gugel"]), daten["LOSE"])
    kopf=tracht["n"]
    mitte = 0.907 if frau else 1.005
    ankleiden(art, tracht, daten, x, y, z, teil, ton, mitte)
    index, ort, teil, ton, daten, aermel, paspel = zuschneiden(art, tracht, index.reshape(-1, 3), ort, teil, ton, daten, mitte)
    x, y, z = ort.T
    f = daten["COLOR_0"].copy()
    muster = 4
    if "schnitt" in tracht:
        muster, stoff, saum, arm, hut = tracht["schnitt"]
        f[ton == 3] = farbe(stoff)
        f[ton == 4] = farbe(saum)
        f[ton == 7] = farbe(arm)
        f[np.isin(teil, [10, 11, 12, 13, 14, 15, 16, HALSKRAGEN])] = farbe(hut)
    f[np.isin(teil, [3, ENDE])] = farbe("b78157")
    f[ton == 1] = farbe(tracht["haar"])
    f[teil == 2] = farbe("935631")
    if "schnitt" not in tracht:
        f[teil == 13] = farbe("ffd686")
    f[teil == 21] = farbe({"kappe": "6f7884"}.get(tracht.get("eisen"), "939dac"))
    f[teil == STREIFEN] = farbe("e3a934")
    if "schnitt" in tracht:
        f[teil == BAND] = farbe(hut) * 0.8
    # Clean linen, but it has soaked through at one spot.
    binde = teil == BINDE
    f[binde] = farbe("f1e8d3")
    if binde.any():
        oben = binde & (y > mitte)
        # On the outside of the sleeve, or over the left brow.
        ort_ = np.array([x[oben].mean() + .045, y[oben].mean(), z[oben].mean() + .03])
        if tracht.get("eisen"):
            ort_ = np.array([.075, y[oben].min() + .055, z[oben].mean() + .115])
        rot = np.clip(1.25 - np.linalg.norm(ort - ort_, axis=1) / .04, 0, 1)[:, None] * binde[:, None]
        f += (farbe("8e2a1c") - f) * rot
    f[ton == 8] = farbe("796050")
    f[np.isin(teil, [0, 18]) & (ton != 8)] = 1.0
    # Which cloth can be dyed anew: on top, and below the waist.
    neu1, neu2 = (ton == 3).astype(float), np.zeros(len(x))
    unten = tracht.get("unten")
    if tracht.get("weit_hose"):
        ton = np.where(np.isin(teil, [0, 18]) & (y < 0.98) & (abs(x) < 0.21), 8, ton)
    if unten:
        tief = np.isin(teil, [18] if tracht.get("weit_hose") else [18, 23]) & np.isin(ton, [3, 8]) | (teil == 0) & (ton == 8) & (y > 0.3) if not frau else (teil == 4) & (ton == 3) & (y < mitte)
        f[tief] = farbe(unten)
        neu1[tief], neu2[tief] = 0, 1
    if muster in [1, 2, 3] or frau and unten:
        a = (teil == 4) & (ton == 3) & aermel
        f[a] = farbe(arm)
        neu1[a] = 0
    if rolle == "mueller":
        f[(teil == 4) & (ton == 3)] *= [0.72, 0.83, 1.0]
    if rolle == "schmied":
        f[(teil == 4) & (ton == 3)] *= [0.71, 0.63, 0.54]
    if tracht.get("stiefel"):
        s = (teil == 0) & (ton == 8) & (y < 0.43)
        f[s] = farbe("8a5a34")
        neu2[s] = 0
    if tracht.get("schuerze"):
        f[teil == 19] = farbe(tracht["schuerze"])
    if tracht.get("schaerpe"):
        f[np.isin(teil, [3, ENDE])] = farbe(tracht["schaerpe"])
        f[teil == ENDE] *= 0.86
    if tracht.get("hemd"):
        neu1[:] = np.isin(teil, [3, ENDE])
    # A hood is dyed as a whole, see gugel in kleidung.rs.
    neu1[teil == HALSKRAGEN] = 0
    # Shadow along the waist and under sleeves, even when shadow maps are off.
    laenge = 1.32 if frau else 1.50
    frei = ~np.isin(teil, [3, ENDE, UMHANG, HANDSCHUH])
    f[frei] *= (1 - 0.32 * np.exp(-(((y[frei] - mitte) / 0.045) ** 2)))[:, None]
    # The seam where the sleeve is set in.
    f[paspel] *= 0.6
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
    rumpf = np.isin(t, [4, 5, 20, 22, 23]) & ~aermel[tri[:, 0]]
    leder = np.isin(t, [2, 7]) | (t == ENDE) & (not tracht.get("schaerpe"))
    haut = np.isin(t, [0, 18]) & ~bein & ~gesicht
    gruppe = np.select(
        [gesicht, haut, bein, rumpf, t == 3, leder, np.isin(t, [8, 9, 17]), t == 13],
        [12 + frau, 16, 17, 0, 10, 18, 9, 11],
        8,
    )
    if tracht.get("schaerpe"):
        gruppe[t == 3] = 8
    # Mail: 19 lies flat on the sleeves, 20 runs round body and head.
    gruppe[t == KETTE] = 20
    if tracht.get("kette"):
        kettenarm = (np.isin(daten["JOINTS_0"], [*range(8, 14), *range(15, 21)]) * daten["WEIGHTS_0"]).sum(axis=1)
        gruppe[(kettenarm[tri].mean(axis=1) > .45) & np.isin(t, [4, 22])] = 19
    winkel = np.arctan2(x, z - 0.035) / (2 * np.pi)
    hinten = np.ptp(winkel[tri], axis=1) > 0.5
    k = gruppe[:, None] * 2 + (hinten[:, None] & (winkel[tri] < 0))
    # The same cut gives the same order of vertices, whatever the pattern.
    code, neu = np.unique((k * len(x) + tri).ravel(), return_inverse=True)
    ids = code % len(x)
    g = code // len(x) // 2
    g = np.where(g == 0, muster, g)
    rund = winkel[ids] + (code // len(x)) % 2
    # The quilt with the crest closes at the back, so it keeps some cloth beyond the seam.
    u, v = 256 + rund * (440 if muster == 4 else 476), np.interp(y[ids], [0.08 if frau else 0.11 if "gown" in tracht["teile"] else 0.50, mitte, laenge], [482, 190, 8])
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
    # What goes round the body takes the cloth that way as well.
    rings = (g == 8) & np.isin(teil[ids], [3, UMHANG, HALSKRAGEN])
    u[rings], v[rings] = 256 + rund[rings] * 476, 60 + np.clip((1.5 - b[rings]) * 420, 0, 200)
    feld(9, 256 + rund * 476, 460 - (b - (1.26 if frau else 1.46)) * 1200)
    kette = g >= 19
    feld(19, 256 + (a + c * np.sign(a)) * 400, 256 + (b - 1.2) * 400)
    feld(20, 256 + rund * 377, 256 + (b - 1.2) * 400)
    g[kette] = 8
    feld(11, 256 + a * 1180, 256 + (c - 0.05) * 920)
    # Match the value of the sleeve to the tabard near the shoulder.
    farben = f[ids].copy()
    if muster == 2:
        farben[(g == 8) & (teil[ids] == 4) & (ton[ids] == 3)] *= [0.72, 0.7, 0.66]
    if muster == 3:
        farben[(g == 8) & np.isin(teil[ids], [4, 5]) & (ton[ids] == 3)] *= [0.66, 0.38, 0.26]
    # Six expressions per tile, plus unpainted skin samples for the limbs.
    for ok,n in ((g==12+frau,kopf),(g==16,0)):
        u[ok]=u[ok].clip(12,500)*170/512+n%3*170
        v[ok]=v[ok].clip(12,500)/2+n%6//3*256
        g[ok]=12+n//6
    g = np.choose(np.clip(g - 15, 0, 3), [g, 12, 8, 10])
    uv = (np.column_stack([u, v]).clip(6, 506) + 512 * np.column_stack([g % 4, g // 4])) / 2048.0
    daten.pop("COLOR_0")
    # The alpha channel tells the shader which parts are polished steel (0) or mail (0.7), and above 0.85 how loose the cloth hangs.
    lose = np.clip(daten.pop("LOSE")[ids], 0, 1)
    farben[kette] = farbe("8d97a3")
    farben = np.column_stack([np.clip(farben, 0, 1), np.where(kette, 0.7, np.where(teil[ids] == 21, 0, 1 - 0.14 * lose))])
    return neu, dict(TEXCOORD_0=uv, TEXCOORD_1=np.column_stack([neu1, neu2])[ids] * ~kette[:, None], COLOR_0=farben, **{k: a[ids] for k, a in daten.items()}), teil[ids]
