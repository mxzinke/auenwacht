"""Reconstruct world transforms from glTF tracks, including fractional frames."""

import json
import struct
from math import degrees
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation, Slerp

from anliegen import ABSTAND
from arbeit import KLOTZ, KURBEL, MEISSEL, NACHLEGEN, SAEGEGANG, SAEGEHOLM, SCHIEBER
from bau import DACH, HOLM, LEITER, NORMAL
from folgen import Folge
from gelenke import weich
from geraete import LOECHER, ausruestung
from werk import Werk
from helfen import EIMER, EIMER_STEHT
from kampf import VOR
from schlaege import SCHLAEGE, WERKZEUG, freiraum, koerper, schlag
from tragen import ARME, LANG, STUETZE, TRAGEN, WECHSEL, kante

HIER = Path(__file__).resolve().parent.parent


def laenge(a):
    return np.linalg.norm(a, axis=-1)


def winkel(a, b):
    return np.degrees(np.arccos(np.clip(np.sum(a * b, axis=-1) / laenge(a) / laenge(b), -1, 1)))


def gangprobe(name, f, u, p, r, stand):
    """Both sides of the exported cycle, including interpolated frames."""
    rennt = stand < 0.5
    luft = np.ones(len(u), dtype=bool)
    for i, arm, versatz in [(23, 9, 0), (27, 16, 0.5)]:
        phase = (u + versatz) % 1
        spitze = (p[:, i] + r[:, i] @ [0, -f.sohle, 0.142 * f.mass])[:, 1]
        ferse = (p[:, i] + r[:, i] @ [0, -f.sohle, -0.046 * f.mass])[:, 1]
        luft &= np.minimum(spitze, ferse) > 0.005
        knie = winkel(p[:, i - 1] - p[:, i - 2], p[:, i] - p[:, i - 1])
        ellen = 180 - winkel(p[:, arm] - p[:, arm - 1], p[:, arm + 1] - p[:, arm])
        auf = np.argmin(phase)
        mitte = np.argmin(abs(phase - stand / 2))
        durch = np.argmin(abs(phase - (1 + stand) / 2))
        hoch = knie[phase > stand].max()
        assert ferse[auf] < 0.005 < spitze[auf] and ferse[np.argmin(abs(phase - stand))] > 0.04, name
        if rennt:
            assert 12 < knie[auf] < 32 and 36 < knie[mitte] < 58 and 95 < hoch < 125, name
            assert 70 < ellen.min() < 85 and 90 < ellen.max() < 110, name
        else:
            assert 0.01 < spitze[durch] < 0.03 and knie[mitte] < 15 and 55 < hoch < 70, name
            assert 140 < ellen.min() < 160 and 158 < ellen.max() < 175, name
        if not versatz:
            print(name, "Spitze [cm], Knie Aufsatz/Standmitte/Schwungmaximum, Ellenbogen innen [°]",
                  round(100 * spitze[durch], 2), *np.round([knie[auf], knie[mitte], hoch, ellen.min(), ellen.max()], 1))
    assert (luft.mean() > 0.12 if rennt else not luft.any()), name


def tierfuss(f, tat, c, t, p):
    if tat == "huepfen":
        u = t / c["dauer"]
        k = (u <= 0.2) | (u >= 0.8)
        ziel = np.tile(f.ort[[11, 14]], (k.sum(), 1, 1))
        ziel[:, :, 2] += ((np.round(u[k]) - u[k]) * c["tempo"] * c["dauer"])[:, None]
        return laenge(p[k][:, [11, 14]] - ziel).max()
    if not c["tempo"] or tat in ("fliegen", "gleiten", "auffliegen", "landen"):
        return 0.0
    if f.art in ("huhn", "kraehe"):
        beine, versatz, stand = [11, 14], [0, 0.5], 0.42 if tat in ("rennen", "flattern") else 0.55
    elif tat in ("gehen", "ziehen"):
        beine, versatz, stand = [26, 31, 17, 21], [0, 0.5, 0.269, 0.769], 0.612
    elif tat == "traben":
        beine, versatz, stand = [26, 31, 17, 21], [0.02, 0.52, 0.5, 0], 0.43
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


def tierhaut(f, tat, c, t, p, r):
    """Check the soles, the bill and the outer feathers of the skinned near mesh, including between keys."""
    vogel = f.art in ("huhn", "kraehe")
    beine = [11, 14] if vogel else [26, 31, 17, 21]
    for variante in ("0", "hahn_0") if f.art == "huhn" else ("0",):
        ort, j, w = (f.daten[f"{variante}_{k}"] for k in ("p", "j", "w"))
        haupt = j[np.arange(len(j)), w.argmax(axis=1)]
        w = w / w.sum(axis=1, keepdims=True)

        def haut(k, achse):
            # The weighted coordinate of every selected vertex, throughout the clip.
            aus = np.zeros((len(t), k.sum()))
            for knochen, gewicht in zip(j[k].T, w[k].T):
                lokal = ort[k] - f.ort[knochen]
                aus += gewicht * (p[:, knochen, achse] + np.einsum("ijk,jk->ij", r[:, knochen, achse], lokal))
            return aus

        name = f.art, variante, tat
        sohlen = np.array([haut(haupt == i, 1).min(axis=1) for i in beine])
        assert sohlen.min() >= -0.003, (name, "im Boden", sohlen.min())
        if tat not in ("fliegen", "gleiten"):
            assert sohlen.min(axis=1).max() < 0.006, (name, "kein Bodenkontakt")
        if tat not in ("rennen", "flattern", "fliehen", "traben", "huepfen", "auffliegen", "fliegen", "gleiten", "landen"):
            assert sohlen.min(axis=0).max() < 0.006, (name, "schwebt")
        if not vogel:
            continue
        for hand, seite in [(6, 1), (8, -1)]:
            # Even when folded the flight feathers must stay on their side of the spine.
            assert (seite * haut(haupt == hand, 0)).min() > 0, (name, "Flügel kreuzt Rücken")
        if tat == "picken":
            schnabel = (haupt == 3) & (ort[:, 2] > ort[haupt == 3, 2].max() - 0.009)
            assert -0.002 < haut(schnabel, 1).min() < 0.016, (name, "Schnabel")
        if tat in ("auffliegen", "landen"):
            steht = t <= 0.20 * c["dauer"] if tat == "auffliegen" else t >= 0.625 * c["dauer"]
            assert sohlen[:, steht].max() < 0.006, (name, "Absprung oder Landung")
        if tat == "landen":
            assert p[:, 11, 2].max() > 0.09 and (p[:, 6, 1] - p[:, 1, 1]).max() > 0.12
        elif tat == "fliegen":
            assert np.ptp(p[:, 6, 1]) > 0.16
        elif tat == "gleiten":
            assert np.ptp(p[:, 6, 1]) < 0.03 and p[:, 6, 0].min() > 0.18


def verzeichnet(namen, tiere):
    """What nobody has looked at does not go into the game."""
    liste = (Path(__file__).parent / "PRUEFUNG.md").read_text().split("## Verzeichnis")[1]
    fehlt = sorted({n if tiere else n.split("_", 1)[1] for n in namen} - set(liste.split("`")[1::2]))
    if fehlt:
        raise ValueError(f"Nicht in PRUEFUNG.md, also ungesehen: {', '.join(fehlt)}")


def pruefen(pfad, infos, figuren, griff=None):
    verzeichnet(infos, griff is None)
    b = pfad.read_bytes()
    ende = 20 + struct.unpack_from("<I", b, 12)[0]
    d = json.loads(b[20:ende])

    def lesen(i):
        a = d["accessors"][i]
        v = d["bufferViews"][a["bufferView"]]
        typ = np.dtype({5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]])
        daten = np.frombuffer(b, typ, v["byteLength"] // typ.itemsize, ende + 8 + v["byteOffset"]).reshape(
            a["count"], -1
        )
        if a.get("normalized"):
            return daten / np.iinfo(typ).max
        return daten.astype(float) if typ.kind == "f" else daten

    ergebnis = {}
    leiber = {art: koerper(art, d, lesen) for art in ("mann", "frau")} if griff else {}
    treffer = {}
    paar = {}
    umarmung = {}
    tanz = {}
    dieb = {}
    verwundet = {}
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
        falten = {}
        for kanal in a["channels"]:
            i = kanal["target"]["node"] - f.start
            assert 0 <= i < len(f.vater), name
            sampler = a["samplers"][kanal["sampler"]]
            zeit = lesen(sampler["input"])[:, 0]
            daten = lesen(sampler["output"])
            if kanal["target"]["path"] == "scale":
                assert np.isfinite(daten).all() and (daten > 0).all()
                if griff is None:
                    falten[i] = np.column_stack([np.interp(t, zeit, spalte) for spalte in daten.T])
                if c["schleife"]:
                    assert np.allclose(daten[-1], daten[0])
            elif kanal["target"]["path"] == "translation":
                p[:, i] = np.column_stack([np.interp(t, zeit, spalte) for spalte in daten.T])
            else:
                drehen = Slerp(zeit, Rotation.from_quat(daten))
                r[:, i] = drehen(np.minimum(t, zeit[-1])).as_matrix()
        assert np.isfinite(p).all() and np.isfinite(r).all()
        for i, faktor in falten.items():
            r[:, i] *= faktor[:, None, :]
        for i, v in enumerate(f.vater):
            if v >= 0:
                p[:, i] = p[:, v] + np.einsum("ijk,ik->ij", r[:, v], p[:, i])
                r[:, i] = r[:, v] @ r[:, i]
        luecke = 0.0
        if c["schleife"]:
            luecke = max(laenge(p[-1] - p[0]).max(), laenge(r[-1] - r[0]).max())
        if griff is None:
            if tat == "fliehen":
                for i in (14, 18, 23, 28):
                    v = f.vater[i]
                    assert laenge(p[:, i] - p[:, v] - r[:, v] @ f.lokal[i]).max() < 0.001
            tierhaut(f, tat, c, t, p, r)
            ergebnis[name] = [tierfuss(f, tat, c, t, p), luecke]
            continue
        fuss = hand = 0.0
        if tat in LEITER:
            vorzeichen = -1 if tat == "absteigen" else 1
            wurzel = vorzeichen * t * c["tempo"]
            assert abs(wurzel[-1] * vorzeichen - 0.60) < 1e-6

            def abstand(i, versatz, phase):
                q = (wurzel / 0.60 + phase) % 1
                welt = p[:, i] + r[:, i] @ versatz + wurzel[:, None] * HOLM
                welt[:, 0] = 0
                ziel = np.round((welt @ HOLM) / 0.30)[:, None] * 0.30 * HOLM
                return laenge(welt - ziel)[q <= 0.58].max()

            for phase, i, j in [(0, 23, 10), (0.5, 27, 17)]:
                fuss = max(fuss, abstand(i, [0, -f.sohle - 0.018, 0.117 * f.mass], phase))
                hand = max(hand, abstand(j, griff(f, j)[0], phase + 0.5))
            print(name, "Sprossen Fuß/Hand [mm]", round(1000 * fuss, 2), round(1000 * hand, 2))
        elif tat.startswith(("tanzen", "paartanz")) or tat == "reigen":
            # Measure both ends of each planted shoe after the turn in the game.
            kreis = tat == "reigen"
            mitte = np.array([2.3, 0, 0] if kreis else [0, 0, 0.425])
            omega = c["tempo"] / 2.3 if kreis else (np.pi / 3.6 if tat.startswith("paar") else 0)
            welt = Rotation.from_euler("y", omega * t[:, None]).as_matrix()
            for i, versatz in [(23, 0), (27, 0.5)]:
                q = t / c["dauer"] * (1 if kreis else 3) + versatz
                for z in (-0.046, 0.142):
                    punkt = p[:, i] + r[:, i] @ [0, -f.sohle, z * f.mass]
                    ort = np.einsum("ijk,ik->ij", welt, punkt - mitte)
                    for k in range(int(q[-1]) + 1):
                        stand = ort[(q >= k) & (q <= k + 0.54)]
                        if len(stand):
                            fuss = max(fuss, laenge(stand[:, None] - stand).max())
            print(name, "Standfuß im Kreis [mm]", round(1000 * fuss, 2))
        elif c["tempo"]:
            weg = c["tempo"] * c["dauer"]
            stand = 0.36 if tat in ("rennen", "rennen_last", "fangen") else 0.59
            if tat in ("gehen", "rennen"):
                gangprobe(name, f, t / c["dauer"], p, r, stand)
            if art == "frau":
                # Skin the hem with the same four influences as the game.
                delta, j, w = f.saum
                rand = np.einsum("ijk,tijk->tij", delta, r[:, j, 1, :]) + p[:, j, 1]
                assert (rand * w).sum(axis=2).min() > 0, name
            for s, i in [(1, 23), (-1, 27)]:
                phase = (t / c["dauer"] + (0.5 if s == -1 else 0)) % 1
                # Check the heel, flat sole and toe against their planted positions.
                for a0, a1, z in (
                    [(0, stand, 0.142)]
                    if tat.startswith("schleichen")
                    else [
                        (0, 0.094, -0.046),
                        (0.094, stand - 0.126, 0.0),
                        (stand - 0.126, stand, 0.142),
                    ]
                ):
                    k = (phase >= a0) & (phase <= a1)
                    punkt = np.array([0.0, -f.sohle, z * f.mass])
                    x = p[k, i] + r[k, i] @ punkt
                    x[:, 2] += phase[k] * weg
                    x -= [
                        s * 0.104 * f.mass + np.sin(s * 0.074) * punkt[2],
                        0,
                        weg * (0.131 if stand == 0.36 else stand * 0.5) + np.cos(0.074) * punkt[2],
                    ]
                    fuss = max(fuss, laenge(x).max())
        elif tat in (
            "umarmen",
            "aufschrecken",
            "aufstehen",
            "hinsetzen",
            "warten",
            "reigen_steht",
            "sicheln",
            "schlag",
            "schlag_2",
            "getroffen",
            "getroffen_2",
            "stoss",
            "abwehr",
            "abwehr_stoss",
            "ausweichen",
            "huepfen",
            "mauersprung",
            "sturz",
            "sturz_2",
            "umarmen_paar",
            "giessen",
            "lachen_eimer",
            "saegen",
            "saegen_zurueck",
            "umbetten_l",
            "umbetten_r",
        ):
            folgen = [Folge(tat, ti, ti / c["dauer"], f.mass) for ti in t]
            for s, i in [(1, 23), (-1, 27)]:
                ziel = np.array([v.fuss[s] + [s * v.stand[0], 0, s * v.stand[1]] for v in folgen]) * f.mass
                stand = ziel[:, 1] < 0.00001
                ziel[:, 1] += f.sohle
                if tat.startswith("sturz"):
                    stand &= np.array([abs(v.fall) < 0.01 for v in folgen])
                fuss = max(fuss, laenge(p[stand, i] - ziel[stand]).max())
        elif tat in ("erwischt", "erschrecken_last"):
            stand = ((t > 0.205) & (t < 0.27)) | ((t > 0.736) & (t < 0.865))
            for s, i in [(1, 23), (-1, 27)]:
                fuss = max(fuss, laenge(p[stand, i] - [s * 0.104, f.sohle, s * 0.211]).max())
        elif tat not in ("hinlegen", "hochkommen", "hochstemmen", "liegen", "bahre_liegen", "aufrappeln", "spielen"):
            fuss = max(laenge(p[:, i] - p[0, i]).max() for i in [23, 27])
        if tat == "bahre_liegen":
            netze = [x["primitives"][0]["attributes"] for x in d["meshes"] if x["name"] in (art + "0_0", art + "_k0_0")]
            ort, j, w = [np.concatenate([lesen(m[k]) for m in netze]) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0")]
            lokal = ort[:, None] - f.ort[j]
            for idx in np.linspace(0, len(t) - 1, 9).astype(int):
                haut = (w[:, :, None] * (p[idx, j] + (r[idx, j] @ lokal[..., None])[..., 0])).sum(axis=1)
                # The stretcher gives way by three centimetres, and the tip of a hood slips under the neck.
                kopf, leib = haut[-len(lesen(netze[1]["POSITION"])):], haut[: len(lesen(netze[0]["POSITION"]))]
                ruecken = leib[np.isin(j[: len(leib), 0], [1, 2, 3, 4]), 1].min()
                wert = (ruecken, leib[:, 1].min(), kopf[:, 1].min(), abs(haut[:, 2]).max())
                assert -0.03 < ruecken < 0.01 and wert[1] > -0.03 and wert[2] > -0.14 and wert[3] < 0.962, (art, wert)
                assert haut[np.isin(j[:, 0], [5, 6]), 2].mean() < 0
        if tat == "aufrappeln":
            fest = (t >= 0.44) & (t <= 0.56)
            hand = laenge(p[fest, 10] - p[fest, 10][0]).max()
        if tat in ("sturz_2", "aufrappeln", "krank"):
            verwundet[art, tat] = p[[0, -1], :31], r[[0, -1], :31]
        if tat == "bahre":
            for h, s in [(10, 1), (17, -1)]:
                hand = max(hand, laenge(p[:, h] + r[:, h] @ griff(f, h)[0] - [s * 0.35, 0.8, 0]).max())
        if tat == "umarmen":
            fest = (t >= 1.12) & (t <= 2.19)
            if art == "kind":
                # Local points on the child's back, transformed into the adult's frame.
                umarmung[art] = np.array(
                    [p[fest, 4] + r[fest, 4] @ x for x in ([0.047, 0.033, -0.076], [-0.041, 0.138, -0.062])]
                ) * [-1, 1, -1] + [0, 0, ABSTAND]
            else:
                umarmung[art] = np.array([p[fest, j] + r[fest, j] @ griff(f, j)[0] for j in (17, 10)])
        if tat in EIMER - EIMER_STEHT:
            for i, h in [(31, 17), (32, 10)][: 1 if tat in ("gehen_eimer", "giessen", "lachen_eimer") else 2]:
                q = {"eimer_ab": t, "eimer_auf": c["dauer"] - t}.get(tat, 0 * t)
                k = q < 0.6 * c["dauer"]
                hand = max(hand, laenge(p[k, h] + r[k, h] @ griff(f, h)[0] - p[k, i]).max())
                assert (p[:, i, 1] - 0.451 * r[:, i, 1, 1])[r[:, i, 1, 1] > 0.9].min() > -0.004, name
        if tat == "bahre_heben":
            hoch = 0.06 + 0.74 * (3 - 2 * t / c["dauer"]) * (t / c["dauer"]) ** 2
            for h, s in [(10, 1), (17, -1)]:
                ziel = np.column_stack([0 * t + s * 0.35, hoch, 0 * t])
                hand = max(hand, laenge(p[:, h] + r[:, h] @ griff(f, h)[0] - ziel).max())
        if tat == "umarmen_paar":
            fest = (t >= 1.1) & (t <= 2.15)
            # The palms lie on the back of the other, not in it and not in the air.
            for h in (10, 17):
                z = (p[fest, h] + r[fest, h] @ griff(f, h)[0])[:, 2]
                assert 0.42 < z.min() and z.max() < 0.66, (name, z.min(), z.max())
        if tat.startswith("paartanz"):
            tanz[art, tat] = np.array([p[:, h] + r[:, h] @ griff(f, h)[0] for h in [10, 17]])
        if tat == "kind_an_hand":
            j = 17 if art == "kind" else 10
            paar[art] = p[:, j] + r[:, j] @ griff(f, j)[0]
        if name in ("mann_rennen", "mann_schleichen_last", "mann_erwischt"):
            dieb[tat] = (p[[0, -1]], r[[0, -1]])
        if tat in TRAGEN:
            q = t / c["dauer"] if tat.startswith("heben") else 1 - t / c["dauer"]
            k = q >= 0.26 if tat in WECHSEL else slice(None)
            for i in [17, 10] if tat in ARME else [17]:
                punkt = p[:, i] + r[:, i] @ griff(f, i)[0]
                ziel = p[:, 38] + r[:, 38] @ (
                    kante(tat) if tat in LANG else [0.36 if i == 10 else 0.0, 0.0, 0.0]
                )
                abstand = laenge(punkt - ziel)
                hand = max(hand, abstand[k].max())
                if tat in WECHSEL:
                    frei = q < 0.12
                    assert abstand[frei].min() > 0.085
                    assert laenge(p[frei, 38] - p[frei, 38][0]).max() < 0.001
            if tat in WECHSEL and tat.endswith("_schulter"):
                beide = (q >= 0.26) & (q <= 0.67)
                ort = p[:, 38] + r[:, 38] @ STUETZE
                fehler = laenge(ort - p[:, 10] - r[:, 10] @ griff(f, 10)[0])
                hand = max(hand, fehler[beide].max())
                stammende = p[:, 38] + r[:, 38] @ [0, -0.257, -1.49]
                assert np.ptp(stammende[q < 0.555], axis=0).max() < 0.004
                assert stammende[:, 1].min() > -0.004
            if tat in LANG and tat not in WECHSEL:
                brett = tat.endswith("bretter")
                kopf = (r[:, 38].transpose(0, 2, 1) @ (p[:, 6] - p[:, 38])[..., None])[..., 0]
                assert np.min(kopf[:, 0]) > (0.206 if brett else 0.249), (name, kopf[:, 0].min())
                handwurzel = (r[:, 38].transpose(0, 2, 1) @ (p[:, 17] - p[:, 38])[..., None])[..., 0]
                if brett:
                    assert r[:, 38, 1, 2].max() < -0.065
                    assert handwurzel[:, 0].max() < -0.119
                else:
                    assert laenge(handwurzel[:, :2] + [0.015, 0.118]).min() > 0.149
        elif tat == "kurbeln":
            # Crank, rope and bucket go by the numbers of the model and of the rules.
            quelle = "".join((HIER / x).read_text() for x in ("zimmerei/src/brunnen.rs", "regeln/src/brunnen.rs"))
            zahl = lambda name: float(quelle.split(f"const {name}: f32 = ")[1].split(";")[0])
            assert KURBEL == (zahl("ACHSE"), zahl("ARM"), zahl("VOR")) and c["dauer"] == zahl("UMLAUF"), KURBEL
            w = -2 * np.pi * zahl("GAENGE") * np.array([weich((x - 0.25) / 2.2) - weich((x - 2.75) / 2.8) for x in t])
            for h, s in [(10, 1), (17, -1)]:
                stange = np.column_stack([0 * t + 0.1 * s, KURBEL[0] - KURBEL[1] * np.cos(w), KURBEL[2] - KURBEL[1] * np.sin(w)])
                hand = max(hand, laenge(p[:, h] + r[:, h] @ griff(f, h)[0] - stange).max())
        elif tat == "schoepfen":
            for i, j in [(17, 34), (10, 35)]:
                hand = max(hand, laenge(p[:, i] + r[:, i] @ griff(f, i)[0] - p[:, j]).max())
            assert p[:, 38, 1].min() < 0.67 and p[:, 38, 2].min() > 0.99
        elif c["geraet"] == "sack":
            k = {"erwischt": t <= 0.35, "einsacken": t >= 4.95}.get(tat, slice(None))
            hand = laenge(p[k, 17] + r[k, 17] @ griff(f, 17)[0] - p[k, 37]).max()
            if tat == "erwischt":
                from dieb import MITTE

                mitte = p[:, 37] + r[:, 37] @ MITTE
                sack = Werk(None, "sack")
                ausruestung(sack)
                boden = (r[:, 37, 1] @ np.array(sack.p).T).min(axis=1) + p[:, 37, 1]
                assert boden.min() > -0.004 and abs(boden[-1]) < 0.003 and mitte[-1, 2] < -0.75
        elif c["geraet"] and tat not in LEITER:
            h = 10 if c["hand"] == "links" else 17
            ort = p[:, h] + r[:, h] @ c["ort"]
            rot = r[:, h] @ Rotation.from_quat(c["drehung"]).as_matrix()
            punkt = p[:, h] + r[:, h] @ griff(f, h)[0]
            ziel = ort + 0.49 * rot[:, :, 1] if tat.removesuffix("_tag") in ("wachgang", "wache_stehen", "gehen_stab") else ort
            if tat == "stoss":
                ziel = ort + ((0.7435 if art == "mann" else 0.6757) + VOR) * rot[:, :, 1]
            hand = laenge(punkt - ziel).max()
            if tat == "fang":
                k = t > 1.5
                hand = max(hand, laenge(p[k, 10] + r[k, 10] @ griff(f, 10)[0] - p[k, 38]).max())
                k = t < 1.91
                assert laenge(p[k, 38] + 0.244 * r[k, 38, :, 0] - p[k, 34]).max() < 0.004
            if tat == "scheren":
                assert laenge(ort + 0.094 * rot[:, :, 1] - p[:, 34]).max() < 0.002
                for i in [22, 26]:
                    assert np.ptp(p[:, i, 1]) < 0.001 and p[0, i, 1] < 0.084
            if tat == "sicheln":
                k = np.searchsorted(t, c["treffer"][0])
                # The inner edge travels through the stems below the closed fist.
                klinge = ort + rot @ [0.144, 0.274, 0]
                halm = p[:, 38] - [0, 0.335, 0]
                assert laenge(klinge[k] - halm[k]) < 0.01, (name, klinge[k], halm[k])
                assert klinge[k - 6, 2] > halm[k, 2] > klinge[k + 6, 2]
                # In every 0.3 s, even across the loop, a hand, the blade or
                # the head must move at least three centimetres.
                bahn = np.stack((p[:, 6], p[:, 10], ort, klinge), axis=1)
                spaeter = np.searchsorted(t, (t + 0.3) % c["dauer"])
                assert laenge(bahn[spaeter] - bahn).max(axis=1).min() > 0.03
                fest = (t > 0.55) & (t < 1.62)
                hand = max(hand, laenge((p[:, 10] + r[:, 10] @ griff(f, 10)[0] - p[:, 38])[fest]).max())
                unten = (t > 1.93) & (t < 2.01)
                liegt = p[unten, 38]
                assert liegt[:, 0].min() > 0.6 and np.all((0.12 < liegt[:, 1]) & (liegt[:, 1] < 0.17))
                achse = r[unten, 38, :, 1]
                assert abs(achse[:, 1]).max() < 0.01 and (0.18 * achse[:, 0]).min() > 0.13
                # The renderer can skip the exact landing frame (ablauf.rs).
                k = np.argmin(abs(t - 1.99))
                assert laenge(p[k, 38] - [0.675, 0.152, 0.184]) < 0.003
                assert laenge(r[k, 38, :, 1] - [np.cos(0.68), 0, -np.sin(0.68)]) < 0.001
            if tat == "dreschen":
                k = np.searchsorted(t, c["treffer"][0])
                hand = max(hand, laenge(p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort - rot @ [0, 0.24, 0]).max())
                assert laenge(ort + rot @ [0, 1.22, 0] - p[:, 38]).max() < 0.02
                spitze = p[k, 38] + r[k, 38] @ [0, 0.67, 0]
                assert abs(spitze[1] - p[k, 38, 1]) < 0.005 and 0.09 < spitze[1] < 0.14
                assert p[k, 38, 2] < 1.72 < spitze[2]
            if tat == "pflastern":
                kopf = ort + (rot @ [0, 0.31, 0.093])
                for zeitpunkt in c["treffer"]:
                    k = np.searchsorted(t, zeitpunkt)
                    assert abs(kopf[k, 1] - p[k, 38, 1]) < 0.07 and laenge(kopf[k, [0, 2]] - p[k, 38, [0, 2]]) < 0.06
                assert kopf[:, 1].min() > 0.0
            if tat.startswith("wache_stehen"):
                assert np.max(np.abs(ort[:, 1] - 0.63 * rot[:, 1, 1])) < 0.001
            if tat == "gehen_stab":
                # Its foot stays where it was set down, and never goes below the ground.
                spitze = ort - 0.63 * rot[:, :, 1]
                k = t < 0.53 * c["dauer"]
                assert np.abs(spitze[k, 1]).max() < 0.002 and spitze[:, 1].min() > -0.002
                assert np.ptp(spitze[k, 2] + c["tempo"] * t[k]) < 0.01
            if tat == "fiedeln":
                fiedel = p[:, 10] + r[:, 10] @ c["zusatz"]["ort"]
                form = r[:, 10] @ Rotation.from_quat(c["zusatz"]["drehung"]).as_matrix()
                # The hair runs over the strings, just before the bridge.
                bogen = (form.transpose(0, 2, 1) @ (ort - fiedel)[..., None])[..., 0]
                achse = (form.transpose(0, 2, 1) @ rot[:, :, 1][..., None])[..., 0]
                treff = bogen - achse * (bogen[:, :1] / achse[:, :1])
                assert np.abs(treff[:, 2] - 0.052).max() < 0.012 and np.abs(treff[:, 1] + 0.29).max() < 0.03, (name, treff[::12])
            if tat == "musizieren":
                mesh = next(x for x in d["meshes"] if x["name"] == art + "0_0")["primitives"][0]
                v, j, w = [lesen(mesh["attributes"][k]) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0")]
                for h, gruppe in [(10, LOECHER[4:]), (17, LOECHER[:4])]:
                    k = ((j == h + 1) * w + (j == h + 2) * w).sum(axis=1) > 0.38
                    lokal = v[k, None] - f.ort[j[k]]
                    for a in range(0, len(t), 20):
                        haut = (w[k, :, None] * (p[a, j[k]] + (r[a, j[k]] @ lokal[..., None])[..., 0])).sum(
                            axis=1
                        )
                        for loch in gruppe:
                            weit = laenge(haut - ort[a] - rot[a] @ [0, loch, 0.022]).min()
                            assert weit < 0.014
            if tat == "tragen_eimer":
                for i, x in [(34, -0.32), (35, 0.94)]:
                    assert laenge(p[:, i] - ort - rot @ [x, 0, -0.127]).max() < 0.002
                    assert np.ptp(r[:, i, 2, 1]) > 0.13
            if tat in DACH:
                for i in [22, 26]:
                    assert np.abs(p[:, i] @ NORMAL - 0.08 * f.mass).max() < 0.001
                    assert laenge(p[:, i] - p[0, i]).max() < 0.001
                if tat == "decken_2":
                    k = t < 0.88 * c["dauer"]
                    hand = max(hand, laenge(p[k, 10] + r[k, 10] @ griff(f, 10)[0] - p[k, 36]).max())
                for zeitpunkt in c["treffer"]:
                    k = np.searchsorted(t, zeitpunkt)
                    bahn = ort[k] + rot[k] @ [0, 0.31, 0.093]
                    assert abs(bahn @ NORMAL - 0.019) < 0.001
                    if tat == "decken_2":
                        lokal = r[k, 36].T @ (bahn - p[k, 36])
                        assert (
                            -0.178 < lokal[0] < 0.018
                            and abs(lokal[1] + 0.019) < 0.001
                            and abs(lokal[2]) < 0.143
                        )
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
            if tat in ("schlag", "schlag_2", "abwehr", "abwehr_stoss", "getroffen", "getroffen_2", "stoss"):
                assert c["treffer"] == [0.55]
                k = np.searchsorted(t, 0.55)
                if tat.startswith("getroffen"):
                    treffer[name] = (p[k], r[k])
                elif tat.startswith("abwehr"):
                    anbau = c["zusatz"]
                    treffer[name] = (
                        p[k, 10] + r[k, 10] @ anbau["ort"],
                        r[k, 10] @ Rotation.from_quat(anbau["drehung"]).as_matrix(),
                    )
                else:
                    treffer[name] = (ort[k], rot[k, :, 1])
            if tat == "brechen":
                k = np.searchsorted(t, c["treffer"][0])
                spitze = ort[k] + rot[k] @ [0, 0.7, 0.27]
                assert abs(spitze[2] - 1.06) < 0.04 and 0.45 < spitze[1] < 0.75, spitze
            if tat == "brechen_halde":
                spitze = ort[np.searchsorted(t, c["treffer"][0])] + rot[np.searchsorted(t, c["treffer"][0])] @ [0, 0.7, 0.27]
                assert abs(spitze[2] - 1.0) < 0.06 and 0.25 < spitze[1] < 0.4, spitze
            if tat == "eishacken":
                k = np.searchsorted(t, c["treffer"][0])
                spitze = ort[k] + rot[k] @ [0, 0.7, 0.27]
                assert abs(spitze[2] - 0.8) < 0.05 and -0.04 < spitze[1] < 0.05, spitze
            if tat in ("fegen", "ruehren"):
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ziel
                hand = max(hand, laenge(delta - 0.233 * rot[:, :, 1]).max())
            if tat == "schmieden":
                bahn = ort + 0.42 * rot[:, :, 1] + 0.135 * rot[:, :, 2]
                for zeitpunkt in c["treffer"]:
                    k = np.searchsorted(t, zeitpunkt)
                    assert laenge(bahn[k, 1:] - [0.781, 1.0]) < 0.003
                    assert (
                        abs(bahn[k, 1] - p[k, 38, 1] - 0.0155) < 0.004
                        and abs(bahn[k, 2] - p[k, 38, 2]) < 0.027
                    )
                    assert -0.245 < bahn[k, 0] - p[k, 38, 0] < 0.012
            if tat in SCHIEBER:
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ziel
                hand = max(hand, laenge(delta - 0.3 * rot[:, :, 1]).max())
            if tat in SAEGEGANG:
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ziel
                hand = max(hand, laenge(delta - SAEGEHOLM * rot[:, :, 1]).max())
                # The blade stays in its cut, the bars of the frame above and below the trunk.
                blatt = ort + rot @ [0.49, 0.17, 0.28]
                assert np.abs(blatt[:, [0, 2]] - [0, 0.68]).max() < 0.03 and ort[:, 1].min() > 1.05 and ort[:, 1].max() < 1.45, name
            if tat == "haemmern":
                # The mallet meets the head of the chisel, the chisel stays in its hole.
                eisen = p[:, 10] + r[:, 10] @ griff(f, 10)[0]
                bahn = ort + rot @ [0, 0.24, 0.0925]
                assert laenge((eisen - MEISSEL)[:, [0, 2]]).max() < 0.003 and np.ptp(eisen[:, 1]) < 0.025
                for zeitpunkt in c["treffer"]:
                    k = np.searchsorted(t, zeitpunkt)
                    assert laenge(bahn[k] - eisen[k] - [0, 0.098, 0]) < 0.004, name
            if tat == "hacken":
                # The left hand has the log from the pile to the block.
                k = (t > NACHLEGEN[2]) & (t < NACHLEGEN[3])
                scheit = p[k, 38] + [0.035, 0.232, -0.02]
                assert laenge(p[k, 10] + r[k, 10] @ griff(f, 10)[0] - scheit).max() < 0.015, name
                assert laenge(p[t < 1.3, 38] - KLOTZ).max() < 0.002
            if c["geraet"] in ("axt", "spaten", "korb", "brennholz"):
                delta = p[:, 10] + r[:, 10] @ griff(f, 10)[0] - ort
                if c["geraet"] in ("axt", "spaten"):
                    achse = rot[:, :, 1]
                    if tat == "hacken":
                        k = (t <= NACHLEGEN[0]) | (t >= NACHLEGEN[5])
                        delta, achse = delta[k], achse[k]
                    abstand = np.sum(achse * delta, axis=1)
                    assert abstand.min() > 0.075 and abstand.max() < 0.65, name
                    delta -= achse * abstand[:, None]
                else:
                    delta -= 0.36 * rot[:, :, 0]
                hand = max(hand, laenge(delta).max())

        if tat in SCHLAEGE:
            schlag(name, art, tat, f, c, t, p, r)
        if c["geraet"] in WERKZEUG and art in leiber:
            freiraum(name, f, c, p, r, leiber[art])

        def beugung(i):
            return winkel(p[:, i] - p[:, i - 1], p[:, i + 1] - p[:, i]).max()

        knie = max(beugung(22), beugung(26))
        ellen = max(beugung(9), beugung(16))
        gelenk = max(beugung(10), beugung(17))
        spruenge = Rotation.from_matrix((r[1:] @ r[:-1].transpose(0, 1, 3, 2)).reshape(-1, 3, 3)).magnitude()
        sprung = degrees(spruenge.max())
        if tat.startswith("schleich") or tat in ("erwischt", "bahre", "aufrappeln"):
            print(name, "Fuß/Griff [mm]", round(1000 * fuss, 2), round(1000 * hand, 2))
        ergebnis[name] = [fuss, hand, luecke, knie, ellen, gelenk, sprung]
    for art in ("mann", "frau"):
        for vorher, nachher in [("sturz_2", "aufrappeln"), ("aufrappeln", "krank")]:
            if (art, vorher) in verwundet and (art, nachher) in verwundet:
                for start, ziel in zip(verwundet[art, vorher], verwundet[art, nachher]):
                    assert np.allclose(start[-1], ziel[0], atol=1e-5), (art, vorher, nachher)
    if "erwischt" in dieb:
        for index, ziel in [(0, "schleichen_last"), (1, "rennen")]:
            if ziel in dieb:
                for a, vergleich in zip(dieb["erwischt"], dieb[ziel]):
                    assert np.allclose(a[index, :31], vergleich[0, :31], atol=1e-5)
    for (a, erste), haende in tanz.items():
        for (partner, zweite), andere in tanz.items():
            if erste == "paartanz" and zweite == "paartanz_2":
                diff = haende - andere[::-1] * [-1, 1, -1] - [0, 0, 0.85]
                fehler = np.linalg.norm(diff, axis=2).max()
                print(a, partner, "Paartanz [mm]", round(fehler * 1000, 2))
                assert fehler < 0.02
    if umarmung:
        for art in ("mann", "frau"):
            abstand = laenge(umarmung[art] - umarmung["kind"]).max()
            print(art, "Umarmung, Hände am Rücken [mm]", round(1000 * abstand, 2))
            assert abstand < 0.02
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
        grenzen = [0.005, 1e-5]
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
    # Ray/triangle intersection on the skinned defending character. Bareheaded: the collar of a hood hangs loose in front of the chest.
    modell = ("mann_raeuber_0", "mann_k_raufbold_0") if art == "mann" else ("frau0_0", "frau_k0_0")
    netze = [x["primitives"][0] for x in d["meshes"] if x["name"] in modell]
    teile = [[lesen(m["attributes"][k]) for m in netze] for k in ("POSITION", "JOINTS_0", "WEIGHTS_0")]
    start = np.cumsum([0] + [len(a) for a in teile[0]])
    index = np.concatenate([lesen(m["indices"]).reshape(-1, 3).astype(int) + n for m, n in zip(netze, start)])
    ort, gelenke, gewicht = map(np.concatenate, teile)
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
        # Villagers come stout and thin. Only the shields are measured to the millimetre.
        assert np.max(np.abs(abstand[1:])) < 0.005 and abs(rumpf) < 0.03
    if art + "_stoss" in treffer:
        griff, richtung = treffer[art + "_stoss"]
        abstand = schnitt(koerper, griff, richtung) + 0.59 - 1.478
        print(art, "Abstand Spieß zum Rumpf [mm]", round(1000 * abstand, 2))
        assert abs(abstand) < 0.03

        punkt, basis = treffer[art + "_abwehr_stoss"]
        for name in ("schild", "schild_alt"):
            geraet = Werk(None, name)
            ausruestung(geraet)
            schild = (punkt + np.array(geraet.p) @ basis.T)[np.array(geraet.i).reshape(-1, 3)]
            abstand = schnitt(schild, griff, richtung) + 0.59 - 1.478
            print(art, "Abstand Spieß zum", name, "[mm]", round(1000 * abstand, 2))
            assert abs(abstand) < 0.005
