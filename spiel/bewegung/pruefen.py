"""Reconstruct world transforms from glTF tracks, including fractional frames."""

import json
import struct
from math import degrees

import numpy as np
from folgen import Folge
from scipy.spatial.transform import Rotation, Slerp


def laenge(a):
    return np.linalg.norm(a, axis=-1)


def winkel(a, b):
    return np.degrees(np.arccos(np.clip(np.sum(a * b, axis=-1) / laenge(a) / laenge(b), -1, 1)))


def pruefen(pfad, infos, figuren, griff):
    b = pfad.read_bytes()
    ende = 20 + struct.unpack_from("<I", b, 12)[0]
    d = json.loads(b[20:ende])

    def lesen(i):
        a = d["accessors"][i]
        v = d["bufferViews"][a["bufferView"]]
        return (
            np.frombuffer(b, "<f4", v["byteLength"] // 4, ende + 8 + v["byteOffset"])
            .reshape(a["count"], -1)
            .astype(float)
        )

    ergebnis = {}
    assert set(infos) == {a["name"] for a in d["animations"]}
    for a in d["animations"]:
        name = a["name"]
        art, tat = name.split("_", 1)
        f = figuren[art]
        c = infos[name]
        zeit = max((lesen(s["input"])[:,0] for s in a["samplers"]),key=len)
        assert abs(zeit[-1] - c["dauer"]) < 1e-5 and (np.diff(zeit) > 0).all()
        assert all(0 <= t <= c["dauer"] for t in c["treffer"])
        t = np.linspace(0, c["dauer"], (len(zeit) - 1) * 4 + 1)
        p = np.tile(f.lokal, (len(t), 1, 1))
        r = np.empty((*p.shape, 3))
        for kanal in a["channels"]:
            i = kanal["target"]["node"] - f.start
            assert 0<=i<len(f.vater), name
            sampler = a["samplers"][kanal["sampler"]]
            zeit = lesen(sampler["input"])[:,0]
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
        fuss = hand = 0.0
        if c["tempo"]:
            weg = c["tempo"] * c["dauer"]
            stand = 0.36 if tat in ("rennen","fangen") else 0.59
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
        elif tat in ("tanzen","tanzen_2","schlag","schlag_2","getroffen","huepfen","sturz","sturz_2"):
            folgen = [Folge(tat,ti,ti/c["dauer"],f.mass) for ti in t]
            for s,i in [(1,23),(-1,27)]:
                ziel = np.array([v.fuss[s]+[s*v.stand[0],0,s*v.stand[1]] for v in folgen])*f.mass
                stand = ziel[:,1] < .00001
                ziel[:,1] += f.sohle
                if tat.startswith("sturz"):
                    stand &= np.array([abs(v.fall)<.01 for v in folgen])
                fuss = max(fuss,laenge(p[stand,i]-ziel[stand]).max())
        elif tat not in ("liegen", "spielen"):
            fuss = max(laenge(p[:, i] - p[0, i]).max() for i in [23, 27])
        if c["geraet"]:
            h = 10 if c["hand"] == "links" else 17
            ort = p[:, h] + r[:, h] @ c["ort"]
            rot = r[:, h] @ Rotation.from_quat(c["drehung"]).as_matrix()
            hand = laenge(p[:, h] + r[:, h] @ griff(f, h)[0] - ort).max()
            if tat=="kneten":
                hand = max(hand,laenge(p[:,10]+r[:,10]@griff(f,10)[0]-ort-.396*rot[:,:,0]).max())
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
    grenzen = [0.02, 0.02, 1e-5, 150, 150, 80, 25]
    print(
        "Maxima (Fuß/Griff/Lücke [m], Knie/Ellenbogen/Handgelenk/Schritt [°]):",
        np.max(list(ergebnis.values()), axis=0).round(5),
    )
    fehler = {
        name: np.round(daten, 5) for name, daten in ergebnis.items() if np.any(np.array(daten) > grenzen)
    }
    if fehler:
        raise ValueError(fehler)
