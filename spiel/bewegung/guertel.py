"""Abstand am Gürtel direkt an den bewegten Dreiecken aus leute.glb messen."""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation, Slerp


# In millimetres. Export these same anchors for the game.
MASSE = dict(X=-55, MANN=60, FRAU=75, ACHSE=21, RING=25, SCHLAUFE=262)


def laden(name):
    b = (Path(__file__).resolve().parents[1] / "godot/leute" / name).read_bytes()
    ende = 20 + struct.unpack_from("<I", b, 12)[0]
    d = json.loads(b[20:ende])

    def lesen(i):
        a = d["accessors"][i]
        v = d["bufferViews"][a["bufferView"]]
        typ = np.dtype({5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]])
        daten = np.frombuffer(b, typ, v["byteLength"] // typ.itemsize, ende + 8 + v["byteOffset"]).reshape(
            a["count"], -1
        )
        return daten / np.iinfo(typ).max if a.get("normalized") else daten

    return d, lesen


d, lesen = laden("leute.glb")


def posen(haut, tat):
    knoten = haut["joints"]
    start = knoten[0]
    bind = lesen(haut["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    clip = next(a for a in d["animations"] if a["name"] == haut["name"] + "_" + tat)
    t = np.linspace(0, max(lesen(s["input"])[-1, 0] for s in clip["samplers"]), 24, endpoint=False)
    m = np.tile(np.eye(4), (len(t), len(knoten), 1, 1))
    for j in knoten:
        m[:, j - start, :3, 3] = d["nodes"][j].get("translation", [0] * 3)
    for k in clip["channels"]:
        i = k["target"]["node"] - start
        s = clip["samplers"][k["sampler"]]
        x = lesen(s["input"])[:, 0]
        y = lesen(s["output"])
        if k["target"]["path"] == "rotation":
            m[:, i, :3, :3] = Slerp(x, Rotation.from_quat(y))(t).as_matrix()
        elif k["target"]["path"] == "translation":
            m[:, i, :3, 3] = np.array([np.interp(t, x, z) for z in y.T]).T
        else:
            assert np.allclose(y, 1)
    for j in knoten:
        for i in d["nodes"][j].get("children", []):
            m[:, i - start] = m[:, j - start] @ m[:, i - start]
    return np.linalg.inv(m[:, 1:2]) @ m @ bind


def schnitt(p, x, y):
    a, b, c = np.moveaxis(p - [x, y, 0], -2, 0)

    def det(a, b):
        return a[..., 0] * b[..., 1] - a[..., 1] * b[..., 0]

    u, v, w = det(b, c), det(c, a), det(a, b)
    ok = ((u >= 0) & (v >= 0) & (w >= 0)) | ((u <= 0) & (v <= 0) & (w <= 0))
    z = (u * a[..., 2] + v * b[..., 2] + w * c[..., 2]) / np.where(abs(u + v + w) > 1e-12, u + v + w, 1)
    return np.where(ok, -z, 0).max(axis=-1, initial=0)


def netze(art):
    for n in d["nodes"]:
        name = n["name"]
        if not name.startswith(art) or not name.endswith("_0") or "mesh" not in n:
            continue
        p = d["meshes"][n["mesh"]]["primitives"][0]
        a = p["attributes"]
        v = lesen(a["POSITION"])
        if v[:, 1].min() > 0.6 and "_umhang" not in name:
            continue
        yield (
            name[:-2],
            v,
            lesen(p["indices"]).reshape(-1, 3),
            lesen(a["JOINTS_0"]),
            lesen(a["WEIGHTS_0"]),
        )


def stiel():
    werk, feld = laden("geraete.glb")
    hammer = next(n for n in werk["nodes"] if n["name"] == "hammer")
    p = werk["meshes"][hammer["mesh"]]["primitives"][0]
    v = feld(p["attributes"]["POSITION"])
    i = feld(p["indices"]).reshape(-1, 3)
    # Towards the body (-X in the hammer's frame), at the centre of the band.
    return 1000 * schnitt(v[i][:, :, [2, 1, 0]], 0, MASSE["SCHLAUFE"] / 1000)


def messen(h, radius):
    art = h["name"]
    m = np.concatenate([posen(h, t) for t in ("stehen", "gehen", "rennen")])
    x, y = MASSE["X"] / 1000, MASSE[art.upper()] / 1000
    kleider = {}
    umhang = []
    for name, v, i, j, w in netze(art):
        q = v - d["nodes"][h["joints"][1]]["translation"]
        nah = (abs(q[:, 0] - x) < 0.08) & (abs(q[:, 1] - y) < 0.12) & (q[:, 2] < -0.04)
        k, idx = np.unique(i[nah[i].any(axis=1)], return_inverse=True)
        if not len(k):
            continue
        p = np.einsum(
            "fnjab,nj,nb->fna",
            m[:, j[k], :3],
            w[k],
            np.column_stack([v[k], np.ones(len(k))]),
        )
        r = schnitt(p[:, idx.reshape(-1, 3)], x, y) * 1000
        # Depth measured from the chest joint, not from the pelvis.
        brust = -lesen(h["inverseBindMatrices"])[4, 12:15]
        hinten = round(1000 * schnitt((v - brust)[i], 0, -0.02))
        if "_umhang" in name:
            umhang.append((r, hinten))
            continue
        seite = q[i][:, :, [2, 1, 0]] * [1, 1, -1]
        links = round(1000 * schnitt(seite, -0.06, y))
        vorn = round(1000 * schnitt(seite, 0.08, y))
        kleider[name] = (r, hinten, links, vorn)
    # The hem of the cape is above the loop, but it does cover the back.
    assert len(umhang) == 6
    leder, holz = [], []
    for name, (r, hinten, links, vorn) in kleider.items():
        proben = np.array([r] + [np.maximum(r, u) for u, _ in umhang])
        tiefe = round((proben.min() + proben.max()) / 2)
        assert min(tiefe, hinten, links, vorn) > 0, name
        # Ring and shaft have a common axis, 21 mm outside the measured coat.
        achse = tiefe + MASSE["ACHSE"] - proben
        leder.extend((achse - MASSE["RING"]).ravel())
        holz.extend((achse - radius).ravel())
        yield name, (tiefe, hinten, max(h for _, h in umhang), links, vorn)
    print(art, len(kleider), "Trachten, je 7 Varianten, 3 Haltungen à 24 Posen")
    for was, werte in (("Schlaufe", leder), ("Stiel", holz)):
        print(was, round(min(werte), 2), "bis", round(max(werte), 2), "mm")
        assert min(werte) >= -10 and max(werte) <= 10


def schulter(h):
    """Measure the crown of the shoulder, then follow the strap down the front of the coat."""
    art = h["name"]
    brust = -lesen(h["inverseBindMatrices"])[4, 12:15]
    # The winter hood has its own collar, outside the cape. Stay clear of the head itself.
    knoten = next(n for n in d["nodes"] if n["name"] == art + "_hut_winter0_0")
    hut = d["meshes"][knoten["mesh"]]["primitives"][0]
    kragen = (lesen(hut["attributes"]["POSITION"]) - brust)[lesen(hut["indices"]).reshape(-1, 3)]
    kragen = kragen[kragen[:, :, 1].max(axis=1) < {"mann": 0.39, "frau": 0.32, "kind": 0.26}[art]]
    for name, v, i, _, _ in netze(art):
        x = {"mann": 0.133, "frau": 0.116, "kind": 0.088}[art]
        if "_umhang" in name:
            if not name.endswith("_umhang0"):
                continue
            name = art + "_umhang"
            x = {"mann": 0.165, "frau": 0.147, "kind": 0.127}[art]
        q = v - brust
        # Both shoulder seams share a pattern. Ignore the loose ends of the sleeves.
        q[:, 0] = abs(q[:, 0])
        p = q[i[(abs(q[i, 0] - x) < 0.05).any(axis=1)]]
        if name.endswith("_umhang"):
            p = np.concatenate([p, kragen])
        if not len(p):
            continue
        oben = max(schnitt(p[:, :, [0, 2, 1]] * [1, 1, -1], x, z) for z in (-0.02, 0, 0.02, 0.04, 0.06))
        if oben < 0.16:
            continue
        vorne = [schnitt(p * [1, 1, -1], x, oben * y / 8) for y in range(7, -2, -1)]
        yield name, [round(1000 * r) for r in (x, oben, *vorne)]


if __name__ == "__main__":
    ziel = Path(__file__).resolve().parents[1] / "bild/src/leute/stoffmass.rs"
    zeilen = [
        "//! Generated by bewegung/guertel.py --schreiben. Millimetres from pelvis or chest.",
        *[f"pub(super) const {k}: f32 = {v / 1000};" for k, v in MASSE.items()],
        "/// Loop, back, cape, left hip and front of the hip.",
        "pub(super) fn masse(kleid: &str) -> [i32; 5] {",
        "    match kleid {",
    ]
    radius = stiel()
    for h in d["skins"][:2]:
        for name, masse in messen(h, radius):
            zeilen.append(f'        "{name}" => {list(masse)},')
    # Children only need the depth of the back for their bundle.
    brust = -lesen(d["skins"][2]["inverseBindMatrices"])[4, 12:15]
    kinder = {name: round(1000 * schnitt((v - brust)[i], 0, -0.02)) for name, v, i, _, _ in netze("kind")}
    mantel = max(r for name, r in kinder.items() if "_umhang" in name)
    for name, r in kinder.items():
        if name[4:].isdigit():
            zeilen.append(f'        "{name}" => [0, {r}, {mantel}, 0, 0],')
    zeilen += ["        _ => [110, 70, 145, 145, 155],", "    }", "}"]
    zeilen += [
        "",
        "/// Shoulder width from centre, height and nine depths down to the belt.",
        "pub(super) fn schulter(kleid: &str) -> [i32; 11] {",
        "    match kleid {",
    ]
    for h in d["skins"]:
        for name, masse in schulter(h):
            zeilen.append(f'        "{name}" => {masse},')
    zeilen += ["        _ => [0; 11],", "    }", "}"]
    text = "\n".join(zeilen) + "\n"
    if "--schreiben" in sys.argv:
        ziel.write_text(text)
    else:
        assert ziel.read_text() == text, "Neue Schnitte? Mit --schreiben die Maße erneuern."
