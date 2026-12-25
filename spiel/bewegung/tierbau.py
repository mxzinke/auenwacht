"""Skinning and two-link reach for birds and quadrupeds."""

from math import sqrt

import numpy as np

from gelenke import E, einheit, norm, rahmen
from geraete import X
from glb import VORLAGE, ZIEL


def material(d, gruppe):
    for i, m in enumerate(d.d["materials"]):
        if m["name"] == gruppe:
            return i
    pbr = dict(metallicFactor=0, roughnessFactor=1)
    # The game puts its own shader over it and takes only the two pictures.
    m = dict(name=gruppe, doubleSided=True, pbrMetallicRoughness=pbr)
    for zusatz in ["", "_n"]:
        name = gruppe + zusatz + ".png"
        quelle = (VORLAGE / name).read_bytes()
        if not (ZIEL / name).exists() or (ZIEL / name).read_bytes() != quelle:
            (ZIEL / name).write_bytes(quelle)
        bilder = d.d.setdefault("images", [])
        d.d.setdefault("textures", []).append(dict(source=len(bilder)))
        if zusatz:
            m["normalTexture"] = dict(index=len(bilder))
        else:
            pbr["baseColorTexture"] = dict(index=len(bilder))
        bilder.append(dict(uri=name))
    d.d["materials"].append(m)
    return len(d.d["materials"]) - 1


class Tier:
    def __init__(self, d, art, vorlage):
        self.daten = {k[len(art) + 1 :]: vorlage[k] for k in vorlage if k.startswith(art + "_")}
        ort, namen, vater, stuecke = (self.daten[k] for k in ("ort", "namen", "vater", "stuecke"))
        gruppe = str(self.daten["blatt"])
        self.art = art
        self.ort = ort
        self.vater = vater
        self.lokal = ort - ort[vater]
        self.lokal[0] = ort[0]
        self.start = len(d.d["nodes"])
        for i, k in enumerate(namen):
            kinder = (self.start + np.where(vater == i)[0]).tolist()
            d.knoten(
                art + "_" + k, translation=self.lokal[i].tolist(), **({"children": kinder} if kinder else {})
            )
        invers = np.tile(np.eye(4), (len(ort), 1, 1))
        invers[:, 3, :3] = -ort
        skins = d.d.setdefault("skins", [])
        skins.append(
            dict(
                name=art,
                joints=list(range(self.start, self.start + len(ort))),
                inverseBindMatrices=d.feld(invers),
                skeleton=self.start,
            )
        )
        kinder = [self.start]
        # Three distances each, for the beast itself and for its young or its mate.
        for i in stuecke:
            name = art + "_" + str(i)
            index, daten = self.netz(str(i))
            mesh = d.netz(name, material(d, gruppe), index, **daten)
            kinder.append(d.knoten(name, mesh=mesh, skin=len(skins) - 1))
        d.knoten(art, True, children=kinder)

    def netz(self, stueck):
        p, n, t, uv, j, w, c, i = (self.daten[f"{stueck}_{k}"] for k in ("p", "n", "t", "uv", "j", "w", "c", "i"))
        n = n.astype(float) / np.linalg.norm(n, axis=1, keepdims=True)
        w = w.astype(float) / w.sum(axis=1, keepdims=True)
        # The colour is no colour: it marks the eyes.
        return i, dict(POSITION=p, NORMAL=n, TANGENT=t, TEXCOORD_0=uv / 65535, COLOR_0=c, JOINTS_0=j, WEIGHTS_0=w)


class Haltung:
    def __init__(self, f):
        self.f = f
        self.p = f.ort.copy()
        self.r = np.tile(E, (len(self.p), 1, 1))

    def fk(self, i, r=E):
        v = self.f.vater[i]
        self.p[i] = self.p[v] + self.r[v] @ self.f.lokal[i]
        self.r[i] = self.r[v] @ r

    def bein(self, i, ziel, pol):
        a, b = self.f.lokal[i + 1 : i + 3]
        delta = ziel - self.p[i]
        l, r = norm(a), norm(b)
        d = np.clip(norm(delta), abs(l - r) + 0.003, (l + r) * 0.999)
        v = einheit(delta)
        u = einheit(pol - v * (v @ pol))
        x = (l * l - r * r + d * d) / (2 * d)
        # Allow the shoulder or pelvis to travel with the stride.
        self.p[i] = ziel - d * v
        self.p[i + 1] = self.p[i] + x * v + sqrt(max(0, l * l - x * x)) * u
        self.p[i + 2] = ziel
        for k in [i, i + 1]:
            self.r[k] = rahmen(self.p[k + 1] - self.p[k], X) @ rahmen(self.f.lokal[k + 1], X).T
