"""Small glTF 2.0 writer and reader for the packed Auenwacht bodies."""

import hashlib
import json
import shutil
import struct
import tempfile
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation

import gewand
import hand
import kinder
import ruestung
from gelenke import E, norm
from tracht import DUTT, HAUBEN, kleiden, stuecke
from stoff import malen

HIER = Path(__file__).resolve().parent
VORLAGE = HIER / "vorlage"
ZIEL = HIER.parent / "godot" / "leute"


class Datei:
    def __init__(self):
        self.d = dict(
            asset=dict(version="2.0", generator="Auenwacht"),
            scene=0,
            scenes=[dict(nodes=[])],
            nodes=[],
            meshes=[],
            materials=[],
            accessors=[],
            bufferViews=[],
        )
        self.b = bytearray()
        self.gleich = {}

    def feld(self, werte, anteil=False):
        a = np.asarray(werte)
        if a.dtype.kind == "f":
            a = a.astype("<f4")
        a = a.reshape(len(a), -1)
        art = {1: "SCALAR", 2: "VEC2", 3: "VEC3", 4: "VEC4", 16: "MAT4"}[a.shape[1]]
        # Clothes of the same cut share shape, weights and triangles.
        schluessel = (hashlib.sha256(a.tobytes()).digest(), a.dtype.char, a.shape, anteil)
        if schluessel in self.gleich:
            return self.gleich[schluessel]
        views = self.d["bufferViews"]
        views.append(dict(buffer=0, byteLength=a.nbytes, byteOffset=len(self.b)))
        self.b.extend(a.tobytes())
        self.b.extend(bytes(-len(self.b) % 4))
        typ = {"f": 5126, "B": 5121, "H": 5123, "I": 5125}[a.dtype.char]
        wert = dict(bufferView=len(views) - 1, componentType=typ, count=len(a), type=art)
        if anteil:
            wert["normalized"] = True
        if a.shape[1] in (1, 3):
            wert.update(min=a.min(axis=0).tolist(), max=a.max(axis=0).tolist())
        self.d["accessors"].append(wert)
        self.gleich[schluessel] = len(self.d["accessors"]) - 1
        return self.gleich[schluessel]

    def knoten(self, name, wurzel=False, **werte):
        i = len(self.d["nodes"])
        self.d["nodes"].append(dict(name=name, **werte))
        if wurzel:
            self.d["scenes"][0]["nodes"].append(i)
        return i

    def klein(self, name, werte):
        """Weights in bytes that still add up to one, colours in two bytes."""
        if name == "WEIGHTS_0":
            w = np.asarray(werte) * 255
            b = np.round(w).astype(int)
            b[np.arange(len(b)), b.argmax(axis=1)] += 255 - b.sum(axis=1)
            return self.feld(b.astype("B"), True)
        if name == "COLOR_0":
            c = np.asarray(werte)
            if c.shape[1] == 3:
                c = np.column_stack([np.clip(c, 0, 1), np.ones(len(c))])
            return self.feld(np.round(c * 65535).astype("H"), True)
        if name.startswith("TEXCOORD") and np.min(werte) >= 0 and np.max(werte) <= 1:
            return self.feld(np.round(np.asarray(werte) * 65535).astype("H"), True)
        return self.feld(werte)

    def netz(self, name, material, index, **daten):
        # A few decimated clothing seams have null normals.
        normalen = np.asarray(daten["NORMAL"])
        leer = np.linalg.norm(normalen, axis=1) < 1e-6
        if leer.any():
            pos = np.asarray(daten["POSITION"])
            nachbarn = np.linalg.norm(pos[leer, None] - pos[None, ~leer], axis=2).argmin(axis=1)
            normalen[leer] = normalen[~leer][nachbarn]
            daten["NORMAL"] = normalen
        assert np.allclose(np.linalg.norm(normalen, axis=1), 1)
        if "WEIGHTS_0" in daten:
            assert np.allclose(daten["WEIGHTS_0"].sum(axis=1), 1)
        p = dict(
            attributes={k: self.klein(k, v) for k, v in daten.items()},
            indices=self.feld(index.astype(np.uint16 if index.max() < 65535 else np.uint32).ravel()),
            material=material,
        )
        self.d["meshes"].append(dict(name=name, primitives=[p]))
        return len(self.d["meshes"]) - 1

    def schreiben(self, name, test=None):
        self.d["buffers"] = [dict(byteLength=len(self.b))]
        j = json.dumps(self.d, separators=(",", ":"), allow_nan=False).encode()
        j += b" " * (-len(j) % 4)
        pfad = ZIEL / name
        tmp = pfad.with_suffix(".tmp")
        tmp.write_bytes(
            struct.pack("<4sIIII", b"glTF", 2, 28 + len(j) + len(self.b), len(j), 0x4E4F534A)
            + j
            + struct.pack("<I4s", len(self.b), b"BIN\0")
            + self.b
        )
        try:
            if test:
                test(tmp)
            tmp.replace(pfad)
        except AssertionError:
            # Kept for a look at what went wrong.
            shutil.move(tmp, Path(tempfile.gettempdir()) / name)
            raise
        finally:
            tmp.unlink(missing_ok=True)


class Figur:
    def __init__(self, datei, art):
        self.art = art
        self.mass = {"mann": 1.0, "frau": 0.89, "kind": 0.665}[art]
        quelle = "frau" if art == "frau" else "mann"
        b = (VORLAGE / (quelle + ".bin")).read_bytes()
        anfang = 8 + struct.unpack_from("<I", b, 4)[0]
        daten = json.loads(b[8:anfang])
        knochen = daten["bones"]
        self.namen = [k["name"] for k in knochen]
        self.vater = np.array([self.namen.index(k["parent"]) if i else -1 for i, k in enumerate(knochen)])
        alt = np.array([k["head"] for k in knochen])
        if art != "kind":
            zusatz = [
                "ball_rot",
                "ball_blau",
                "ball_gelb",
                "eimer_r",
                "eimer_l",
                "schindel",
                "beute",
                "ladung",
                "hut",
            ]
            self.namen.extend(zusatz)
            self.vater = np.r_[self.vater, np.zeros(len(zusatz), dtype=int)]
            alt = np.vstack([alt, np.zeros((len(zusatz), 3))])
            self.vater[39] = 6
            alt[39] = alt[6]
        mass = np.full_like(alt, 2.0)
        # Shorter legs, narrower shoulders and proportionally larger cranium.
        if art == "kind":
            mass[:] = [1.32, 1.39, 1.39]
            mass[[1, *range(21, 29)], 1] = 1.25
            mass[6] = 1.79
            mass[5] = [1.45, 1.49, 1.49]
            mass[7:21] = [1.22, 1.33, 1.33]
        mass[[4, 7, 14], 0] *= 0.95 if quelle == "frau" else 0.90
        mass[3, 0] *= 0.96
        # What lies in the hand hangs on this length, wherever the knuckles are.
        self.hand = norm((alt[11] - alt[10]) * mass[10])
        haende = hand.rahmen_von(alt)
        hand.gelenke_setzen(alt, art)
        self.lokal = np.zeros_like(alt)
        self.ort = np.zeros_like(alt)
        self.start = len(datei.d["nodes"])
        for i, name in enumerate(self.namen):
            if i:
                v = self.vater[i]
                self.lokal[i] = (alt[i] - alt[v]) * mass[v]
                self.ort[i] = self.ort[v] + self.lokal[i]
            folgt = (self.start + np.where(self.vater == i)[0]).tolist()
            datei.knoten(
                art + "_" + name,
                translation=self.lokal[i].tolist(),
                **({"children": folgt} if folgt else {}),
            )
        invers = np.tile(np.eye(4), (len(alt), 1, 1))
        invers[:, 3, :3] = -self.ort
        skins = datei.d.setdefault("skins", [])
        skins.append(
            dict(
                name=art,
                joints=list(range(self.start, self.start + len(alt))),
                inverseBindMatrices=datei.feld(invers),
                skeleton=self.start,
            )
        )
        netze = [self.start]
        kind = kinder.Kind() if art == "kind" else None
        saum = []
        nummer_von = daten["parts"].index
        trachten = list(stuecke(art, json.loads((VORLAGE / "tracht.json").read_text())[art]))
        if kind:
            # The first head is what caps and hoods of all the others are measured on.
            trachten.sort(key=lambda t: t["name"] != "kind_k0")
        for nummer, tracht in enumerate(trachten):
            for stufe, lod in enumerate(daten["lods"]):
                nur = tracht["nur"]
                if stufe < 2 and tracht.get("fern"):
                    continue
                if stufe == 2 and nur != "umhang":
                    if nur != "leib":
                        continue
                    nur, tracht = None, {**tracht, "teile": tracht["ganz"]}
                maske = sum(1 << nummer_von(t) for t in tracht["teile"])
                rolle = tracht.get("rolle")
                name = f"{tracht['name']}_{stufe}"
                n = lod["vertices"]
                offset = anfang + lod["offset"]

                def feld(typ, breite=1):
                    nonlocal offset
                    a = np.frombuffer(b, typ, n * breite, offset)
                    offset += (a.nbytes + 3) & ~3
                    return a.reshape(n, breite) if breite > 1 else a

                lo = np.array(lod["min"])
                p = lo + (feld("<i2", 3).astype(float) + 32768) * (lod["max"] - lo) / 65535
                normal = feld("i1", 4)[:, :3].astype(float)
                normal /= np.maximum(1, np.linalg.norm(normal, axis=1, keepdims=True))
                uv = feld("<u2", 2) / 65535
                uv[:, 1] = 1 - uv[:, 1]
                gelenk = feld("u1", 4)
                w = feld("u1", 4).astype(float)
                w /= np.maximum(1, w.sum(axis=1, keepdims=True))
                farbe, teil = feld("u1"), feld("u1")
                # In the base mesh the fingers wear stockings.
                finger = (np.isin(gelenk, [10, 11, 12, 13, 17, 18, 19, 20]) * w).sum(axis=1) > 0.3
                farbe = np.where(finger & (farbe == 8), 0, farbe).astype(np.uint8)
                for i, f in enumerate(lod["morph_scale"]):
                    delta = feld("i1", 4)[:, :3]
                    if i < 4:
                        p += delta * (f * tracht["gesicht"][i] / 127)
                schnitt = p * 2
                verdeckt = (feld("<u4") & maske) != 0
                tiefe = np.select(
                    [teil == 0, teil == 1, (teil == 18) | (teil == 9)],
                    [2.5, np.where(p[:, 1] < 0.47, 4.0, 1.6), 1.0],
                    0.6,
                )
                if kind:
                    tiefe[(teil == 0) & (p[:, 1] > 0.2) & (p[:, 1] < 0.48)] = 1.0
                if tracht.get("weit_hose"):
                    # Below the knee the breeches go on in the leg itself: no step where one part ends.
                    tiefe[np.isin(teil, [0, 18]) & (p[:, 1] > 0.2) & (p[:, 1] < 0.31)] = 0
                p -= normal * (0.006 * verdeckt * tiefe)[:, None]
                if stufe == 2 and "hood" in tracht["teile"] and not kind:
                    # From afar a hood has so few corners that the crown would look out of it.
                    haut = np.isin(teil, [0, 1, 9]) & (p[:, 1] > p[teil == 0, 1].max() - 0.05)
                    p[haut] = (p[haut] - p[haut].mean(0)) * [0.6, 1, 0.6] + p[haut].mean(0) - [0, 0.03, 0]
                if {"cap", "straw", "helm", "felt", "kerchief"}.intersection(tracht["teile"]):
                    haar = teil == 9
                    hut = np.isin(teil, [nummer_von(t) for t in ("cap", "straw", "helm", "felt")])
                    # A flat cap sits down on the hair, not above a bare gap.
                    p[teil == nummer_von("cap"), 1] -= 0.011
                    # Only what is under the hat gives way. Below the brim the hair stays as it grew, in front of the skin.
                    krempe = p[hut & (maske >> teil.astype(int) & 1 == 1), 1].min(initial=0.9)
                    if "kerchief" in tracht["teile"]:
                        rand = p[teil == nummer_von("kerchief"), 1]
                        krempe = rand.min(initial=0.9) + 0.62 * (rand.max(initial=0.9) - rand.min(initial=0.9))
                    if "helm" in tracht["teile"] and art == "frau":
                        krempe = 0.752
                    unter = np.clip((p[haar, 1] - krempe) / 0.012, 0, 1)
                    p[haar, 1] -= np.clip((p[haar, 1] - alt[6, 1] - 0.029) * 0.41, 0, 0.026) * unter
                    p[haar, 0] *= 1 - 0.045 * unter
                    # The flat cap sits aslant: skull and hair stay below its cloth, wherever that is.
                    muetze = np.flatnonzero((teil == nummer_von("cap")) & (normal[:, 1] > 0.3))
                    if "cap" in tracht["teile"] and len(muetze):
                        drunter = np.flatnonzero(((teil == 0) | haar) & (p[:, 1] > krempe - 0.004))
                        weit = np.linalg.norm(p[drunter][:, None, ::2] - p[muetze][None, :, ::2], axis=2)
                        nah = np.argsort(weit, axis=1)[:, :4]
                        g = 1 / (np.take_along_axis(weit, nah, 1) + 1e-4)
                        dach = (p[muetze][nah, 1] * g).sum(axis=1) / g.sum(axis=1)
                        p[drunter, 1] = np.minimum(p[drunter, 1], dach - 0.009)
                tuch = teil == nummer_von("kerchief")
                if "kerchief" in tracht["teile"] and tuch.any():
                    # Tied at the nape: from the temples down the cloth runs behind the ears, and hair shows in front of it.
                    y = p[tuch, 1]
                    u = (y - y.min()) / np.ptp(y)
                    s = np.clip((0.62 - u) / 0.27, 0, 1)
                    hinten = p[tuch, 2].min()
                    p[tuch, 2] = hinten + (p[tuch, 2] - hinten) * (1 - 0.74 * s)
                    p[tuch, 0] *= 1 - 0.2 * s * (u > 0.2)
                if art == "frau":
                    # Close the seam under the belt, also in bent poses.
                    taille = teil == 3
                    p[taille, 1] -= 0.009
                    p[taille, 1] += (p[taille, 1] - p[taille, 1].mean()) * 1.35
                    p[taille, 2] *= 1.054
                    arm = (np.isin(gelenk, range(7, 21)) * w).sum(axis=1) > 0
                    taille = (teil == 0) & ~arm & (abs(p[:, 1] - p[teil == 3, 1].mean()) < 0.043)
                    p[taille, 2] *= 0.84
                    p[taille, 0] *= 0.88
                if rolle in RAEUBER:
                    # Tuck the shirt under the belt when the hips fold.
                    taille = (teil == 1) & (p[:, 1] < 0.505) & (abs(p[:, 0]) < 0.092)
                    p[taille, 0] *= 0.82
                    p[taille, 2] *= 0.74
                    p[teil == 3, 2] *= 1.062
                    rand = teil == 23
                    x, y, z = p[rand].T
                    p[rand, 1] += np.clip((0.372 - y) * 1.12, 0, 0.044) * (
                        0.54 + 0.44 * np.sin(11 * np.arctan2(x, z))
                    )
                index = np.frombuffer(b, "<u4" if lod["index32"] else "<u2", lod["indices"], offset).reshape(
                    -1, 3
                )
                gelenk = gelenk.copy()
                neu, richtung = hand.formen(art, haende, p, gelenk, w, teil, index)
                normal[neu] = richtung
                auswahl = index[maske >> teil[index[:, 0]].astype(int) & 1 == 1]
                if art != "frau" and "thighs" not in tracht["teile"]:
                    # In the base mesh the fingers belong to the thighs. Whoever wears a skirt needs them too.
                    finger = (np.isin(gelenk, [10, 11, 12, 17, 18, 19]) * w).sum(axis=1) > 0.5
                    dazu = (teil[index[:, 0]] == daten["parts"].index("thighs")) & finger[index].all(axis=1)
                    auswahl = np.concatenate([auswahl, index[dazu]])
                if kind:
                    # What the hair covers of the skull is never seen, but it would come through.
                    schopf = (teil == 0) & verdeckt & (p[:, 1] > 0.77)
                    auswahl = auswahl[schopf[auswahl].sum(axis=1) < 2]
                    # And the shirt ends at the belt, or its tail comes through the skirt.
                    zipfel = (teil <= 1) & (schnitt[:, 1] < 0.985) & (schnitt[:, 1] > 0.8) & (abs(schnitt[:, 0]) < 0.2)
                    auswahl = auswahl[~zipfel[auswahl].any(axis=1)]
                if nur:
                    kopfteile = [nummer_von(t) for t in (*HAUBEN, "kerchief", "beard", "hair", "felt", "straw", "cap", "braid", "helm")]
                    t = teil[auswahl[:, 0]]
                    hoch = schnitt[auswahl, 1].mean(axis=1)
                    oben = np.isin(t, kopfteile) | (t == 0) & (hoch > (1.305 if art == "frau" else 1.465))
                    if nur == "leib":
                        k = ~oben
                    elif nur == "kopf":
                        k = oben & (t != nummer_von(tracht["ohne"]) if tracht.get("ohne") else True)
                    elif nur in ("rang", "verband"):
                        k = np.zeros(len(t), bool)
                    elif nur == "hut" and tracht["hut"] == "helm":
                        # A collar of mail over the shoulders, if any; the helmet itself comes below.
                        k = (t == nummer_von("gambeson" if art == "mann" else "tunic")) & (schnitt[auswahl, 1].max(axis=1) > KRAGEN[art]) & (tracht["eisen"] == "helm")
                        p = p + normal * 0.0065
                        if tracht["eisen"] == "helm":
                            p = ruestung.kante(p, auswahl[k], KRAGEN[art] / 2)
                    elif nur == "hut":
                        k = t == nummer_von(tracht["hut"])
                    elif nur == "handschuh":
                        # The hand once more, a little thicker.
                        k = ((np.isin(gelenk, [*range(10, 14), *range(17, 21)]) * w).sum(axis=1) > 0.4)[auswahl].all(axis=1)
                        p, teil = p + normal * 0.0017, np.full(n, gewand.HANDSCHUH, np.uint8)
                        farbe = np.full(n, 3, np.uint8)
                    else:
                        k = np.zeros(len(t), bool)
                    if "hood" in tracht["teile"]:
                        # Its collar is a piece of its own, see below.
                        k = k & ((t != nummer_von("hood")) | (hoch > 1.475))
                    auswahl = auswahl[k]
                if tracht.get("weit_hose"):
                    # Under the belt the flaps take over from the waistcoat.
                    auswahl = auswahl[(teil[auswahl[:, 0]] != nummer_von("wams")) | (schnitt[auswahl, 1].mean(axis=1) > 0.985)]
                if art == "frau" and nur == "leib":
                    # The base mesh ends at the ankles. A lifted hem shows the stockings.
                    ecken, n = 10 if stufe == 0 else 6, len(p)
                    n0 = n
                    ringe = np.array([(0.044, 0.018, 0.013), (0.07, 0.0155, 0.009), (0.095, 0.014, 0.008), (0.12, 0.011, 0.008)])
                    k, e = np.meshgrid(np.arange(len(ringe)), np.arange(ecken), indexing="ij")
                    wk, r = e.ravel() * 2 * np.pi / ecken, ringe[k.ravel()]
                    richtung = np.column_stack([np.cos(wk), 0 * wk, np.sin(wk)])
                    for seite, wade in ((1, 22), (-1, 26)):
                        neu = np.column_stack([seite * (0.0525 + 0 * wk), r[:, 0], r[:, 2]]) + richtung * r[:, 1:2] * [1, 0, 1.15]
                        i = n + (k[:-1] * ecken + e[:-1]).ravel()
                        nn = n + (k[:-1] * ecken + (e[:-1] + 1) % ecken).ravel()
                        auswahl = np.concatenate([auswahl, np.column_stack([i, i + ecken, nn]), np.column_stack([nn, i + ecken, nn + ecken])])
                        fuss = np.clip((0.075 - r[:, 0]) / 0.04, 0, 1) * 0.8
                        p, schnitt, normal = np.vstack([p, neu]), np.vstack([schnitt, neu * 2]), np.vstack([normal, richtung])
                        gj, gw = np.tile(np.array([wade, wade + 1, 0, 0], np.uint8), (len(neu), 1)), np.column_stack([1 - fuss, fuss, 0 * fuss, 0 * fuss])
                        # Above the hem the stocking swings with the skirt, so it never comes through.
                        stoff = np.unique(auswahl[auswahl < n0])
                        stoff = stoff[(p[stoff, 1] < 0.2) & (teil[stoff] == nummer_von("tunic"))]
                        for ring in range(1, len(ringe)):
                            nah = stoff[(abs(p[stoff, 1] - ringe[ring, 0]) < 0.02) & (p[stoff, 0] * seite > 0.015)]
                            anteil = np.zeros(len(alt))
                            np.add.at(anteil, gelenk[nah], w[nah] / len(nah))
                            anteil = anteil / anteil.sum() * min(1, 0.6 * ring)
                            anteil[wade] += 1 - anteil.sum()
                            vier = np.argsort(-anteil)[:4]
                            gj[k.ravel() == ring], gw[k.ravel() == ring] = vier, anteil[vier] / anteil[vier].sum()
                        gelenk, w = np.vstack([gelenk, gj]), np.vstack([w, gw])
                        farbe, teil = np.append(farbe, np.full(len(neu), 8, np.uint8)), np.append(teil, np.zeros(len(neu), np.uint8))
                        n += len(neu)
                if tracht.get("stiefel") and nur == "leib":
                    # A turned-down cuff ends the boot below the knee.
                    ecken = 12 if stufe == 0 else 7
                    profil = np.array([(0.196, 0.004), (0.199, 0.0115), (0.226, 0.0145), (0.231, 0.0105), (0.226, 0.003)])
                    k, e = np.meshgrid(np.arange(len(profil)), np.arange(ecken + 1), indexing="ij")
                    wk, hoehe, mehr = e.ravel() * 2 * np.pi / ecken, profil[k.ravel(), 0], profil[k.ravel(), 1]
                    richtung = np.column_stack([np.sin(wk), 0 * wk, np.cos(wk)])
                    for seite, wade in ((1, 22), (-1, 26)):
                        b_ = (teil == 0) & (abs(p[:, 1] - 0.21) < (0.03 if stufe == 0 else 0.07)) & (p[:, 0] * seite > 0.01) & (abs(p[:, 0]) < 0.12)
                        m = np.array([(p[b_, 0].min() + p[b_, 0].max()) / 2, 0, (p[b_, 2].min() + p[b_, 2].max()) / 2])
                        r = np.hypot(p[b_, 0] - m[0], p[b_, 2] - m[2]).max()
                        ring = m + richtung * (r + mehr)[:, None] + np.column_stack([0 * wk, hoehe, 0 * wk])
                        i = len(p) + (k[:-1, :-1] * (ecken + 1) + e[:-1, :-1]).ravel()
                        auswahl = np.concatenate([auswahl, np.column_stack([i, i + 1, i + ecken + 1]), np.column_stack([i + 1, i + ecken + 2, i + ecken + 1])])
                        p, schnitt, normal = np.vstack([p, ring]), np.vstack([schnitt, ring * 2]), np.vstack([normal, richtung])
                        gelenk = np.vstack([gelenk, np.tile(np.array([wade, 0, 0, 0], np.uint8), (len(wk), 1))])
                        w = np.vstack([w, np.tile([1.0, 0, 0, 0], (len(wk), 1))])
                        farbe, teil = np.append(farbe, np.full(len(wk), 6, np.uint8)), np.append(teil, np.full(len(wk), nummer_von("shoes"), np.uint8))
                if art == "frau" and nur != "leib" and "hair" in tracht["teile"] and "gesicht" in tracht and tracht["person"] in DUTT and not rolle and not {"cap", "straw", "helm", "felt", "kerchief"}.intersection(tracht["teile"]) and tracht.get("ohne") != "helm":
                    # The bun: a small knot of hair at the back of the crown. Whoever ties a cloth over it lets it down.
                    haar = p[teil == nummer_von("hair")]
                    m = np.array([0, haar[:, 1].max() - 0.014, haar[:, 2].min() + 0.012])
                    reihen, ecken = (6, 10) if stufe == 0 else (4, 7)
                    k, e = np.meshgrid(np.arange(reihen + 1), np.arange(ecken + 1), indexing="ij")
                    wk, hk = e.ravel() * 2 * np.pi / ecken, k.ravel() * np.pi / reihen
                    r = np.column_stack([np.sin(hk) * np.cos(wk), np.cos(hk), np.sin(hk) * np.sin(wk)])
                    knoten = m + r * [0.027, 0.023, 0.024] * (1 + 0.06 * np.sin(wk * 3 + hk * 4))[:, None]
                    i = len(p) + (k[:-1, :-1] * (ecken + 1) + e[:-1, :-1]).ravel()
                    auswahl = np.concatenate([auswahl, np.column_stack([i, i + 1, i + ecken + 1]), np.column_stack([i + 1, i + ecken + 2, i + ecken + 1])])
                    p, schnitt, normal = np.vstack([p, knoten]), np.vstack([schnitt, knoten * 2]), np.vstack([normal, r])
                    gelenk = np.vstack([gelenk, np.tile(np.array([6, 0, 0, 0], np.uint8), (len(r), 1))])
                    w = np.vstack([w, np.tile([1.0, 0, 0, 0], (len(r), 1))])
                    farbe, teil = np.append(farbe, np.full(len(r), 1, np.uint8)), np.append(teil, np.full(len(r), nummer_von("hair"), np.uint8))
                lose = []

                def dazu(neu, nn, dreiecke, was, gj, gw, ton=6, weht=None):
                    nonlocal p, schnitt, normal, gelenk, w, farbe, teil, auswahl
                    auswahl = np.concatenate([auswahl, dreiecke + len(p)])
                    p, schnitt, normal = np.vstack([p, neu]), np.vstack([schnitt, neu * 2]), np.vstack([normal, nn])
                    gelenk, w = np.vstack([gelenk, gj]), np.vstack([w, gw])
                    farbe, teil = np.append(farbe, (np.zeros(len(neu), np.uint8) + ton).astype(np.uint8)), np.append(teil, np.full(len(neu), was, np.uint8))
                    if weht is not None:
                        lose.append((len(p) - len(neu), weht))

                # A child gets its hood and its cape from kinder.py, they are measured on its head.
                gugel = "hood" in tracht["teile"] and nur in ("kopf", "hut")
                if (nur == "umhang" or gugel) and not kind:
                    # What lies under it, without the forearms.
                    unterarm = (np.isin(gelenk, [*range(9, 14), *range(16, 21)]) * w).sum(axis=1) > 0.35
                    hals = 1.325 if art == "frau" else 1.487
                    drunter = np.isin(teil, [nummer_von(t) for t in ("body", "shirt", "tunic", "wams", "gambeson", *(["veil"] if art == "frau" else []))]) & ~unterarm
                    drunter &= (schnitt[:, 1] < hals) & (schnitt[:, 1] > (0.8 if art == "frau" else 0.9))
                    mantel = (teil == nummer_von("hood")) & (abs(schnitt[:, 1] - 1.49) < 0.02)
                    nacken = np.isin(teil, [0, nummer_von("shirt"), nummer_von("tunic")]) & (abs(schnitt[:, 1] - hals) < 0.02) & (np.hypot(schnitt[:, 0], schnitt[:, 2] - 0.02) < 0.11)
                    if gugel:
                        drunter |= (teil == nummer_von("hood")) & (abs(schnitt[:, 1] - 1.465) < 0.022)
                    q, nn, dreiecke, weht, g, (kragen, unten, spalten) = gewand.mantel(art, "kragen" if gugel else "umhang", stufe, schnitt[drunter], schnitt[mantel if gugel else nacken])
                    zeile = np.arange(len(q)) // spalten
                    # Collar and hem in a deeper shade.
                    ton = np.where(gugel | (zeile >= kragen) & (zeile < unten - 1), 3, 4)
                    dazu(q / 2, nn, dreiecke, gewand.HALSKRAGEN if gugel else gewand.UMHANG, *gewand.vier(g), ton, weht * (0.3 if gugel else 0.9))
                if tracht.get("eisen"):
                    teil = np.where(teil == nummer_von("gambeson" if art == "mann" else "tunic"), ruestung.KETTE, teil)
                    for neu, nn, dreiecke, was in ruestung.helm(art, tracht["eisen"], stufe, p[(gelenk[:, 0] == 6) & (w[:, 0] > .6) & np.isin(teil, [nummer_von("body"), nummer_von("hair")])]):
                        dazu(neu, nn, dreiecke, was, np.tile(np.array([6, 0, 0, 0], np.uint8), (len(neu), 1)), np.tile([1.0, 0, 0, 0], (len(neu), 1)))
                if "coif" in tracht["teile"] and stufe < 2 and (tracht["hut"] == "coif" if nur == "hut" else nur == "kopf" and tracht.get("ohne") != "coif"):
                    kopf = p[(gelenk[:, 0] == 6) & (w[:, 0] > .6) & (teil == nummer_von("body"))]
                    stoff = teil[auswahl[:, 0]] == nummer_von("coif")
                    ganz = ruestung.schale(p, auswahl[stoff])
                    tuch = np.unique(auswahl[stoff][ganz])
                    auswahl = np.concatenate([auswahl[~stoff], auswahl[stoff][ganz]])
                    for neu, nn, dreiecke, was in ruestung.haube(art, stufe, kopf, p[tuch]):
                        dazu(neu, nn, dreiecke, was, np.tile(np.array([6, 0, 0, 0], np.uint8), (len(neu), 1)), np.tile([1.0, 0, 0, 0], (len(neu), 1)))
                if tracht.get("kette") and art == "mann" and stufe < 2:
                    unten = auswahl[(teil[auswahl[:, 0]] == nummer_von("gambeson")) & (schnitt[auswahl, 1].mean(axis=1) < 0.7)]
                    von, neu, dreiecke = ruestung.saum(p, normal, unten)
                    dazu(neu, normal[von], dreiecke, ruestung.KETTE, gelenk[von], w[von])
                # What hangs on an arm goes with it, up into the armpit.
                am_arm = {s: (np.isin(gelenk, range(a, a + 6)) * w).sum(axis=1) for s, a in ((1, 8), (-1, 15))}
                if nur == "rang":
                    stoff = index[teil[index[:, 0]] == nummer_von("gambeson" if art == "mann" else "tunic")]
                    for seite, (a, b_) in ((1, (8, 9)), (-1, (15, 16))):
                        arm = stoff[am_arm[seite][stoff].mean(axis=1) > 0.5]
                        for von, neu, dreiecke in ruestung.streifen(p, normal, arm, alt[a], alt[b_]):
                            dazu(neu, normal[von], dreiecke, ruestung.STREIFEN, gelenk[von], w[von])
                if nur == "verband":
                    # The left arm.
                    aermel = index[teil[index[:, 0]] == nummer_von("gambeson" if art == "mann" else "tunic")]
                    aermel = aermel[am_arm[1][aermel].mean(axis=1) > 0.5]
                    for von, neu, dreiecke in ruestung.streifen(p, normal, aermel, alt[8], alt[9], ruestung.BINDE_ORT):
                        dazu(neu, normal[von], dreiecke, ruestung.BINDE, gelenk[von], w[von])
                ids, index = np.unique(auswahl.ravel(), return_inverse=True)
                j = gelenk[ids]
                pos = (w[ids, :, None] * ((p[ids, None] - alt[j]) * mass[j] + self.ort[j])).sum(axis=1)
                if art != "kind":
                    teile = [
                        daten["parts"].index(t)
                        for t in tracht["teile"]
                        if t in ("cap", "felt", "straw", "hood", "veil", "kerchief", "coif")
                    ]
                    rand = np.isin(teil[ids], [*teile, ruestung.BAND])
                    j[rand[:, None] & (j == 6)] = 39
                if art == "mann":
                    # Let the padded hem follow the leading thigh in a lunge.
                    rock = np.isin(teil[ids], [22, 23, 20, ruestung.KETTE]) & (pos[:, 1] < 0.955)
                    # The mail swings with the cloth it hangs under.
                    unten = np.clip((0.955 - pos[rock, 1] - 2 * ruestung.SAUM * (teil[ids[rock]] == ruestung.KETTE)) / 0.205, 0, 1)
                    gewichte = w[ids[rock]]
                    gewichte *= 1 - 0.91 * unten[:, None] * (j[rock] == 1)
                    w[ids[rock]] = gewichte / gewichte.sum(axis=1, keepdims=True)
                    pos[rock, 0] *= 1 + 0.101 * unten
                    pos[rock, 2] *= 1 + 0.115 * unten
                    # A long gown goes with the shins as well, or they come through it.
                    lang = (teil[ids] == nummer_von("gown")) & (schnitt[ids, 1] < 0.97)
                    j[lang], w[ids[lang]] = gewand.beine(pos[lang], *schnitt[ids[lang], :2].T, j, w)
                if art == "kind":
                    # Shorten jaw and nose, keep the width of the temples.
                    kopf = (j == 6).astype(float)
                    kopf = (kopf * w[ids]).sum(axis=1)
                    x, y, z = (pos - self.ort[6]).T
                    kinn = np.clip((0.056 - y) / 0.102, 0, 1) * kopf
                    pos[:, 0] *= 1 + 0.067 * kopf - 0.12 * kinn
                    pos[:, 1] += 0.023 * kinn
                    pos[:, 2] -= 0.16 * np.maximum(z - 0.051, 0) * kopf
                    richtung = normal[ids]
                    index = kinder.gesicht(pos, richtung, index, schnitt[ids], teil[ids], kopf)
                    normal[ids] = richtung
                if tracht.get("weit_hose") or kind:
                    # The short skirt of a waistcoat rides up with the thigh, and so does the long one of a child.
                    teile_, ab, lang_, wie = ([5, 23], 0.965, 0.17, 0.8) if tracht.get("weit_hose") else ([4, 23], 0.99, 0.3, 0.7)
                    stoff = np.isin(teil[ids], teile_) & (schnitt[ids, 1] < ab)
                    x, y = schnitt[ids[stoff], 0], schnitt[ids[stoff], 1]
                    anteil = np.clip((ab - y) / lang_, 0, 1) ** wie * 0.92
                    links = np.clip(0.5 + x / 0.13, 0, 1)
                    links = links * links * (3 - 2 * links)
                    j[stoff] = np.column_stack((x * 0 + 1, x * 0 + 21, x * 0 + 25, x * 0)).astype(j.dtype)
                    w[ids[stoff]] = np.column_stack((1 - anteil, anteil * links, anteil * (1 - links), x * 0))
                if art == "frau":
                    # The long skirt spans the knees. Transfer most of the thigh
                    # weight to continuous front/back panels near the hem.
                    stoff = np.isin(teil[ids], [4, 19, 20]) & (pos[:, 1] < 0.77)
                    z = pos[stoff, 2]
                    anteil = np.clip((0.77 - pos[stoff, 1]) / 0.53, 0, 1)
                    anteil = anteil * anteil * (3 - 2 * anteil)
                    vorne = np.clip(0.5 + (z - 0.025) * 4, 0, 1)
                    bein = np.where(pos[stoff, 0] > 0, 21, 25)
                    j[stoff] = np.column_stack((bein * 0 + 1, bein, bein * 0 + 29, bein * 0 + 30))
                    w[ids[stoff]] = np.column_stack(
                        (1 - 0.87 * anteil, 0.1 * anteil, 0.77 * anteil * vorne, 0.77 * anteil * (1 - vorne))
                    )
                    rand = stoff & (pos[:, 1] < 0.225)
                    saum.append((pos[rand], j[rand], w[ids[rand]]))
                farben = np.minimum(1, np.array(tracht["farben"])[farbe[ids]])
                farben[teil[ids] == 21] = [0.27, 0.352, 0.422]
                # How far the wind may take it: free at the hem, held where it is sewn.
                hoch, t = schnitt[:, 1], teil
                weht = np.select(
                    [np.isin(t, [4, 19]) & (art == "frau"), t == nummer_von("gown"), np.isin(t, [22, 23, ruestung.KETTE]) & (art != "frau"), t == nummer_von("braid"), t == nummer_von("veil")],
                    [np.clip((0.77 - hoch) / 0.67, 0, 1) ** 1.3, np.clip((0.95 - hoch) / 0.8, 0, 1) ** 1.3, 0.55 * np.clip((0.96 - hoch) / 0.42, 0, 1) ** 1.2, 0.35 * np.clip((1.38 - hoch) / 0.27, 0, 1), 0.3 * np.clip((1.29 - hoch) / 0.1, 0, 1)],
                    0.0,
                )
                for ab, wert in lose:
                    weht[ab:ab + len(wert)] = wert
                index, stoff, wo = kleiden(art, {**tracht, "gugel": nummer_von("hood"), "stufe": stufe}, index, schnitt[ids], teil[ids], farbe[ids],
                    LOSE=weht[ids],
                    POSITION=pos,
                    NORMAL=normal[ids],
                    JOINTS_0=j,
                    WEIGHTS_0=w[ids],
                    COLOR_0=farben,
                )
                if kind:
                    index, stoff = kind.ausstatten(tracht, stufe, index, stoff, wo)
                mesh = datei.netz(name, 0, index, **stoff)
                netze.append(datei.knoten(name, mesh=mesh, skin=len(skins) - 1))
                if tracht["name"] == art + "0" and not stufe:
                    self.sohle = self.ort[23, 1] - pos[:, 1].min()
        if saum:
            p, j, w = [np.concatenate(a) for a in zip(*saum)]
            # Keep the lowest sample in each sector across all LODs.
            reihenfolge = np.argsort(p[:, 1])
            sektor = np.arctan2(p[:, 2] - 0.02, p[:, 0]) * 24
            _, k = np.unique(sektor[reihenfolge].astype(int), return_index=True)
            k = reihenfolge[k]
            self.saum = (p[k, None] - self.ort[j[k]], j[k], w[k])
        datei.knoten(art, True, children=netze)


# Down to here the collar of mail reaches.
KRAGEN = {"mann": 1.345, "frau": 1.185}
# They all wear the torn tunic of the woods.
RAEUBER = ("raeuber", "raufbold", "strolch", "blech", "fuchs", "dieb")

def leute():
    datei = Datei()
    malen(ZIEL)
    datei.d["images"] = [dict(uri="tracht.png"), dict(uri="tracht_n.png")]
    datei.d["textures"] = [dict(source=i) for i in range(2)]
    datei.d["materials"].append(dict(
        name="Tracht", doubleSided=True, normalTexture=dict(index=1),
        pbrMetallicRoughness=dict(baseColorTexture=dict(index=0), metallicFactor=0, roughnessFactor=.93),
    ))
    return datei


def animation(datei, f, name, zeiten, bilder, verschieben):
    a = dict(name=f.art + "_" + name, channels=[], samplers=[])
    datei.d.setdefault("animations", []).append(a)
    eingang = datei.feld(zeiten)

    grenzen = datei.feld(zeiten[[0, -1]])

    def spur(i, pfad, daten):
        quelle = eingang
        if np.max(np.abs(daten - daten[0])) < 1e-7:
            daten = daten[[0, -1]]
            quelle = grenzen
        a["channels"].append(dict(sampler=len(a["samplers"]), target=dict(node=f.start + i, path=pfad)))
        a["samplers"].append(dict(input=quelle, output=datei.feld(daten)))

    p = np.array([b.p for b in bilder])
    r = np.array([b.r for b in bilder])
    for i, v in enumerate(f.vater):
        lokal = r[:, v].transpose(0, 2, 1) if i else E
        q = Rotation.from_matrix(lokal @ r[:, i]).as_quat()
        for k in range(1, len(q)):
            if q[k] @ q[k - 1] < 0:
                q[k] *= -1
        spur(i, "rotation", q)
        if i in verschieben and (i in (34, 38) or i == 37 and 37 in bilder[0].groesse):
            spur(i, "scale", np.array([np.ones(3) * b.groesse.get(i, 1.0) for b in bilder]))
        # A wing folds its feathers together as well.
        if getattr(bilder[0], "falten", None) and i in bilder[0].falten:
            spur(i, "scale", np.array([b.falten[i] for b in bilder]))
        if i in verschieben:
            spur(i, "translation", p[:, 0] if not i else (lokal @ (p[:, i] - p[:, v])[..., None])[..., 0])
