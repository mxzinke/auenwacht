"""Reconstruct world transforms from glTF tracks, including fractional frames."""

import json
import struct
from math import degrees

import numpy as np
from scipy.spatial.transform import Rotation, Slerp

from folgen import Folge
from geraete import Werk, ausruestung


def laenge(a):
    return np.linalg.norm(a, axis=-1)


def winkel(a, b):
    return np.degrees(np.arccos(np.clip(np.sum(a * b, axis=-1) / laenge(a) / laenge(b), -1, 1)))


def tierfuss(f, tat, c, t, p):
    if not c["tempo"] or f.art == "kraehe":
        return 0.0
    if f.art == "huhn":
        beine, versatz, stand = [11, 14], [0, 0.5], 0.55
    elif tat == "gehen":
        beine, versatz, stand = [26, 31, 17, 21], [0, 0.5, 0.269, 0.769], 0.612
    else:
        beine, versatz, stand = [26, 31, 17, 21], [0.03, 0.168, 0.516, 0.657], 0.276
    rutschen = 0.0
    for i, phase in zip(beine, versatz):
        u = (t / c["dauer"] + phase) % 1
        k = u <= stand
        ziel = np.tile(f.ort[i], (k.sum(), 1))
        ziel[:, 2] += (0.5 * stand - u[k]) * c["tempo"] * c["dauer"]
        rutschen = max(rutschen, laenge(p[k, i] - ziel).max())
    return rutschen


def pruefen(pfad, infos, figuren, griff=None):
    b = pfad.read_bytes()
    ende = 20 + struct.unpack_from("<I", b, 12)[0]
    d = json.loads(b[20:ende])

    def lesen(i):
        a = d["accessors"][i]
        v = d["bufferViews"][a["bufferView"]]
        typ = np.dtype({5121: "u1", 5125: "<u4", 5126: "<f4"}[a["componentType"]])
        daten = np.frombuffer(b, typ, v["byteLength"] // typ.itemsize, ende + 8 + v["byteOffset"]).reshape(
            a["count"], -1
        )
        return daten.astype(float) if typ.kind == "f" else daten

    ergebnis = {}
    treffer = {}
    paar = {}
    assert set(infos) == {a["name"] for a in d["animations"]}
    for a in d["animations"]:
        name = a["name"]
        art, tat = name.split("_", 1)
        f = figuren[art]
        c = infos[name]
        zeit = max((lesen(s["input"])[:, 0] for s in a["samplers"]), key=len)
        assert abs(zeit[-1] - c["dauer"]) < 1e-5 and (np.diff(zeit) > 0).all()
        assert all(0 <= t <= c["dauer"] for t in c["treffer"])
        t = np.linspace(0, c["dauer"], (len(zeit) - 1) * 4 + 1)
        t = np.unique(np.r_[t, c["treffer"]])
        p = np.tile(f.lokal, (len(t), 1, 1))
        r = np.empty((*p.shape, 3))
        for kanal in a["channels"]:
            i = kanal["target"]["node"] - f.start
            assert 0 <= i < len(f.vater), name
            sampler = a["samplers"][kanal["sampler"]]
            zeit = lesen(sampler["input"])[:, 0]
            daten = lesen(sampler["output"])
            if kanal["target"]["path"] == "translation":
                p[:, i] = np.column_stack([np.interp(t, zeit, spalte) for spalte in daten.T])
            else:
                drehen = Slerp(zeit, Rotation.from_quat(daten))
                r[:, i] = drehen(np.minimum(t, zeit[-1])).as_matrix()
        assert np.isfinite(p).all() and np.isfinite(r).all()
        for i, v in enumerate(f.vater):
            if v >= 0:
                p[:, i] = p[:, v] + np.einsum("ijk,ik->ij", r[:, v], p[:, i])
                r[:, i] = r[:, v] @ r[:, i]
        luecke = 0.0
        if c["schleife"]:
            luecke = max(laenge(p[-1] - p[0]).max(), laenge(r[-1] - r[0]).max())
        if griff is None:
            ergebnis[name] = [tierfuss(f, tat, c, t, p), luecke]
            continue
        fuss = hand = 0.0
        if c["tempo"]:
            weg = c["tempo"] * c["dauer"]
            stand = 0.36 if tat in ("rennen", "fangen") else 0.59
            for s, i in [(1, 23), (-1, 27)]:
                phase = (t / c["dauer"] + (0.5 if s == -1 else 0)) % 1
                # Check the heel, flat sole and toe against their planted positions.
                for a0, a1, z in [
                    (0, 0.094, -0.046),
                    (0.094, stand - 0.126, 0.0),
                    (stand - 0.126, stand, 0.142),
                ]:
                    k = (phase >= a0) & (phase <= a1)
                    punkt = np.array([0.0, -f.sohle, z * f.mass])
                    x = p[k, i] + r[k, i] @ punkt
                    x[:, 2] += phase[k] * weg
                    x -= [
                        s * 0.104 * f.mass + np.sin(s * 0.074) * punkt[2],
                        0,
                        weg * stand * 0.5 + np.cos(0.074) * punkt[2],
                    ]
                    fuss = max(fuss, laenge(x).max())
        elif tat in (
            "aufstehen",
            "hinsetzen",
            "tanzen",
            "tanzen_2",
            "schlag",
            "schlag_2",
            "getroffen",
            "getroffen_2",
            "stoss",
            "abwehr",
            "huepfen",
            "sturz",
            "sturz_2",
        ):
            folgen = [Folge(tat, ti, ti / c["dauer"], f.mass) for ti in t]
            for s, i in [(1, 23), (-1, 27)]:
                ziel = np.array([v.fuss[s] + [s * v.stand[0], 0, s * v.stand[1]] for v in folgen]) * f.mass
                stand = ziel[:, 1] < 0.00001
                ziel[:, 1] += f.sohle
                if tat.startswith("sturz"):
                    stand &= np.array([abs(v.fall) < 0.01 for v in folgen])
                fuss = max(fuss, laenge(p[stand, i] - ziel[stand]).max())
        elif tat not in ("liegen", "spielen"):
            fuss = max(laenge(p[:, i] - p[0, i]).max() for i in [23, 27])
        if tat == "kind_an_hand":
            j = 17 if art == "kind" else 10
            paar[art] = p[:, j] + r[:, j] @ griff(f, j)[0]
        if c["geraet"]:
            h = 10 if c["hand"] == "links" else 17
            ort = p[:, h] + r[:, h] @ c["ort"]
            rot = r[:, h] @ Rotation.from_quat(c["drehung"]).as_matrix()
            punkt = p[:, h] + r[:, h] @ griff(f, h)[0]
            ziel = ort + 0.49 * rot[:, :, 1] if tat in ("wachgang", "wache_stehen") else ort
            hand = laenge(punkt - ziel).max()
            if tat == "wache_stehen":
                assert np.max(np.abs(ort[:, 1] - 0.63 * rot[:, 1, 1])) < 0.001
            if tat == "decken":
                for zeitpunkt in c["treffer"]:
                    k = np.searchsorted(t, zeitpunkt)
                    ecke = ort[k] + rot[k] @ [0, 0.3485, 0.0655]
                    assert abs(ecke[1] - 0.05 * f.mass) < 0.001
            if tat in ("schuss", "bogen_stehen"):
                bogen = p[:, 10] + r[:, 10] @ c["zusatz"]["ort"]
                # Nock and shaft stay next to the grip until release.
                k = t <= 1.51 if tat == "schuss" else slice(None)
                assert laenge((bogen - ort)[k, :2] - [0.019, -0.05]).max() < 0.002
            if tat == "anstossen":
                k = np.searchsorted(t, c["treffer"][0])
                rand = ort[k] + rot[k] @ [0.098, 0.079, 0.068]
                assert laenge(rand - [0, 1.362, 0.55]) < 0.001
            if tat == "jonglieren":
                hand = 0.0
                for i, zeit in enumerate(c["treffer"]):
                    k = np.searchsorted(t, zeit)
                    j = 17 if i % 2 else 10
                    hand = max(hand, laenge(p[k, j] + r[k, j] @ griff(f, j)[0] - p[k, 31 + (1 + i) % 3]))
            if tat in ("musizieren", "tragen_eimer"):
                v = [0.62, 0, 0] if tat == "tragen_eimer" else [0, 0.151, 0]
                hand = max(hand, laenge(p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort - rot @ v).max())
            if tat in ("schlag", "schlag_2", "abwehr", "getroffen", "getroffen_2"):
                assert c["treffer"] == [0.55]
                k = np.searchsorted(t, 0.55)
                if tat.startswith("getroffen"):
                    treffer[name] = (p[k], r[k])
                elif tat == "abwehr":
                    anbau = c["zusatz"]
                    treffer[name] = (
                        p[k, 10] + r[k, 10] @ anbau["ort"],
                        r[k, 10] @ Rotation.from_quat(anbau["drehung"]).as_matrix(),
                    )
                else:
                    treffer[name] = (ort[k], rot[k, :, 1])
            if tat in ("fegen", "stoss"):
                laenge_griff = 0.233 if tat == "fegen" else 0.284
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort
                hand = max(hand, laenge(delta - laenge_griff * rot[:, :, 1]).max())
            if tat == "schmieden":
                bahn = ort + 0.42 * rot[:, :, 1] + 0.135 * rot[:, :, 2]
                for zeitpunkt in c["treffer"]:
                    assert laenge(bahn[np.searchsorted(t, zeitpunkt), 1:] - [0.75, 1.0]) < 0.003
            if tat == "kneten":
                hand = max(
                    hand, laenge(p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort - 0.396 * rot[:, :, 0]).max()
                )
            if tat == "saegen":
                druck = p[:, 10] + r[:, 10] @ griff(f, 10)[0]
                hand = max(hand, laenge(druck - druck[0]).max())
            if c["geraet"] in ("axt", "spaten", "korb", "brennholz"):
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort
                if c["geraet"] in ("axt", "spaten"):
                    achse = rot[:, :, 1]
                    abstand = np.sum(achse * delta, axis=1)
                    assert abstand.min() > 0.075 and abstand.max() < 0.65, name
                    delta -= achse * abstand[:, None]
                else:
                    delta -= 0.36 * rot[:, :, 0]
                hand = max(hand, laenge(delta).max())

        def beugung(i):
            return winkel(p[:, i] - p[:, i - 1], p[:, i + 1] - p[:, i]).max()

        knie = max(beugung(22), beugung(26))
        ellen = max(beugung(9), beugung(16))
        gelenk = max(beugung(10), beugung(17))
        spruenge = Rotation.from_matrix((r[1:] @ r[:-1].transpose(0, 1, 3, 2)).reshape(-1, 3, 3)).magnitude()
        sprung = degrees(spruenge.max())
        ergebnis[name] = [fuss, hand, luecke, knie, ellen, gelenk, sprung]
    if paar:
        for art in ("mann", "frau"):
            abstand = laenge(paar[art] - paar["kind"] - [0.585, 0, 0]).max()
            print(art, "an Kinderhand [mm]", round(1000 * abstand, 2))
            assert abstand < 0.02
    if griff is not None:
        for art in ("mann", "frau"):
            trefferprobe(figuren[art], art, d, lesen, treffer)
    grenzen = [0.02, 0.02, 1e-5, 150, 150, 80, 25]
    if griff is None:
        grenzen = [0.02, 1e-5]
    print(
        "Tierfüße [m] und Schleifenlücke:"
        if griff is None
        else "Maxima (Fuß/Griff/Lücke [m], Knie/Ellenbogen/Handgelenk/Schritt [°]):",
        np.max(list(ergebnis.values()), axis=0).round(5),
    )
    fehler = {
        name: np.round(daten, 5) for name, daten in ergebnis.items() if np.any(np.array(daten) > grenzen)
    }
    if fehler:
        raise ValueError(fehler)


def trefferprobe(figur, art, d, lesen, treffer):
    # Ray/triangle intersection on the skinned defending character.
    modell = "mann_raeuber_0" if art == "mann" else "frau0_0"
    mesh = next(x for x in d["meshes"] if x["name"] == modell)["primitives"][0]
    index = lesen(mesh["indices"]).reshape(-1, 3)
    ort, gelenke, gewicht = [lesen(mesh["attributes"][k]) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0")]
    p, r = treffer[art + "_getroffen"]
    # The two reactions branch after impact.
    p2, r2 = treffer[art + "_getroffen_2"]
    assert np.allclose(p, p2, atol=1e-5) and np.allclose(r, r2, atol=1e-5)
    lokal = ort[:, None] - figur.ort[gelenke]
    welt = (gewicht[:, :, None] * (p[gelenke] + (r[gelenke] @ lokal[..., None])[..., 0])).sum(axis=1)
    koerper = welt[index]
    punkt, basis = treffer[art + "_abwehr"]
    schilde = []
    for name in ("schild", "schild_alt"):
        geraet = Werk(None, name)
        ausruestung(geraet)
        schilde.append((punkt + np.array(geraet.p) @ basis.T)[np.array(geraet.i).reshape(-1, 3)])

    def skalar(x, y):
        return np.sum(x * y, axis=1)

    def schnitt(dreiecke, griff, richtung):
        a, z, w = (dreiecke * [-1, 1, -1] + [0, 0, 1.35]).transpose(1, 0, 2)
        e, v = z - a, w - a
        normal = np.cross(richtung, v)
        det = skalar(e, normal)
        ok = abs(det) > 1e-8
        det[~ok] = 1
        t = griff - a
        u = skalar(t, normal) / det
        kreuz = np.cross(t, e)
        s = skalar(richtung, kreuz) / det
        dist = skalar(v, kreuz) / det
        ok &= (u >= 0) & (s >= 0) & (u + s <= 1) & (dist > 0)
        return dist[ok].min() - 0.59

    for n in ("schlag", "schlag_2"):
        griff, richtung = treffer[art + "_" + n]
        rumpf = schnitt(koerper, griff, richtung)
        abstand = np.array([rumpf, *(schnitt(schild, griff, richtung) for schild in schilde)])
        print(art, n, "Differenz Klinge zu Rumpf/Schild/Holzschild [mm]", np.round(abstand * 1000, 2))
        assert np.max(np.abs(abstand)) < 0.005
