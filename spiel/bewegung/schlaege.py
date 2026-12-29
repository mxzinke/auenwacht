"""What hands do with a tool, measured on the exported skeleton: every blow meets the work with the right side, square,
at speed and after a real swing, and nothing goes through head or body meanwhile. Called by pruefen.py for each clip."""

import numpy as np
from scipy.spatial.transform import Rotation

from arbeit import KLOTZ
from bau import DACH, NORMAL
from geraete import ZUSATZ, ausruestung, handgeraet
from gelenke import griff
from werk import Werk

HOCH = np.array([0.0, 1.0, 0.0])
# Where a tool hits, seen from the grip. All of them hit along their +Z.
STELLE = {
    "kluepfel": (0, 0.24, 0.0925),
    "hammer": (0, 0.31, 0.093),
    "schmiedehammer": (0, 0.42, 0.135),
    "schusterhammer": (0, 0.2, 0.05),
    "axt": (0, 0.672, 0.184),
    "spitzhacke": (0, 0.7, 0.27),
}
# How far the hitting side may be from square, from the way it comes, and what it swings at least: degrees, degrees, metres.
# A pick goes in at a slant.
SCHLAEGE = {
    "haemmern": (3, 30, 0.5),
    "schmieden": (3, 30, 0.8),
    "pflastern": (8, 30, 0.2),
    "decken": (3, 30, 0.4),
    "decken_2": (3, 30, 0.4),
    "schustern": (3, 30, 0.08),
    "hacken": (8, 30, 1.2),
    "entasten": (16, 30, 1.2),
    "faellen": (None, 30, 1.2),
    "brechen": (8, 30, 1.2),
    "brechen_halde": (18, 30, 1.2),
    "eishacken": (32, 30, 1.2),
}
# In the hands at work. What is drunk from, blown or worn touches the body, and so does the cloth of the sower.
WERKZEUG = {*STELLE, "spaten", "angel", "maischholz", "klobsaege", "schieber", "kelle", "flegel", "mistgabel", "schneeschippe", "nadel", "schmierpinsel", "sichel", "besen", "schere", "fiedelbogen"}


def werkstueck(tat, art, p, r, k, f, stelle):
    """Where the blow is meant to go at this moment, and what is square to it. None where only the axis counts."""
    if tat == "haemmern":
        return p[k, 10] + r[k, 10] @ griff(f, 10)[0] + 0.098 * HOCH, HOCH
    if tat == "schmieden":
        return np.array([stelle[0], 0.781, 1.0]), HOCH
    if tat == "pflastern":
        return np.array([stelle[0], p[k, 38, 1] + 0.01, stelle[2]]), HOCH
    if tat in DACH:
        return stelle - (stelle @ NORMAL - 0.019) * NORMAL, NORMAL
    if tat == "schustern":
        return np.array([-0.005, 0.78, 0.45]), HOCH
    if tat == "hacken":
        # In the middle of the log, and a hand deep in it already.
        return KLOTZ + [0, 0.088, 0], HOCH
    if tat == "entasten":
        return np.array([0, 0.32, 1.01]), HOCH
    if tat == "faellen":
        # The notch, see SCHNEIDE in bild/src/leute/ablauf.rs. A woman's arms are shorter.
        return np.array([-0.105, 0.566, 1.03] if art == "mann" else [-0.1, 0.473, 0.99]), None
    return np.array([0, *{"brechen": (0.55, 1.07), "brechen_halde": (0.33, 1.03), "eishacken": (0.014, 0.82)}[tat]]), HOCH


def grad(a, b):
    return np.degrees(np.arccos(np.clip(a @ b / np.linalg.norm(a) / np.linalg.norm(b), -1, 1)))


def lage(c, p, r, i):
    ort = p[:, i] + r[:, i] @ np.array(c["ort"])
    return ort, r[:, i] @ Rotation.from_quat(c["drehung"]).as_matrix()


def schlag(name, art, tat, f, c, t, p, r):
    ort, rot = lage(c, p, r, 17)
    stelle = ort + rot @ np.array(STELLE[c["geraet"]])
    schief, quer, weit = SCHLAEGE[tat]
    werte = []
    for h in c["treffer"]:
        k = np.searchsorted(t, h)
        ziel, normal = werkstueck(tat, art, p, r, k, f, stelle[k])
        bahn = rot[k, :, 2]
        fern = np.linalg.norm(stelle[k] - ziel)
        winkel = grad(bahn, -normal) if normal is not None else 0.0
        v = (stelle[k] - stelle[k - 1]) / (t[k] - t[k - 1])
        hol = np.linalg.norm(stelle[(t > h - 0.45) & (t <= h)] - stelle[k], axis=1).max()
        werte.append((fern, winkel, grad(v, bahn), np.linalg.norm(v), hol))
        assert fern < 0.025, (name, h, "daneben", stelle[k], ziel)
        assert schief is None or winkel < schief, (name, h, "schief", winkel)
        assert grad(v, bahn) < quer, (name, h, "kommt von der Seite", v, bahn)
        assert np.linalg.norm(v) > 0.9, (name, h, "ohne Schwung", v)
        assert hol > weit, (name, h, "nicht ausgeholt", hol)
    a = np.array(werte)
    print(f"{name} Schlag: daneben {1000 * a[:, 0].max():.0f} mm, schief {a[:, 1].max():.0f}°, Weg zur Bahn {a[:, 2].max():.0f}°, {a[:, 3].min():.1f} m/s, holt {a[:, 4].min():.2f} m aus")


def punkte(name, merk={}):
    if name not in merk:
        w = Werk(None, name)
        (ausruestung if name in ZUSATZ else handgeraet)(w)
        v = np.array(w.p)
        merk[name] = v[:: max(1, len(v) // 200)]
    return merk[name]


def innen(q, dreieck):
    """Which points lie inside, by the angle the surface fills around them."""
    a, b, c = (dreieck[None, :, k] - q[:, None] for k in range(3))
    x, y, z = (np.linalg.norm(v, axis=2) for v in (a, b, c))
    zaehler = np.einsum("ijk,ijk->ij", a, np.cross(b, c))
    nenner = x * y * z + (a * b).sum(2) * z + (b * c).sum(2) * x + (c * a).sum(2) * y
    return np.abs(np.arctan2(zaehler, nenner).sum(1) / (2 * np.pi)) > 0.5


def koerper(art, d, lesen):
    """Bare head and body without the arms, coarse."""
    teile = []
    for netz, ohne in ((art + "_o0_1", ()), (art + "0_2", range(7, 21))):
        m = next(x for x in d["meshes"] if x["name"] == netz)["primitives"][0]
        ort, j, w = (lesen(m["attributes"][k]) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0"))
        index = lesen(m["indices"]).reshape(-1, 3).astype(int)
        haupt = j[np.arange(len(j)), w.argmax(1)]
        teile.append((ort, j, w, index[~np.isin(haupt[index], list(ohne)).any(1)]))
    return teile


def freiraum(name, f, c, p, r, teile):
    """No tool in head or body, at thirty moments of the clip."""
    dinge = [z for z in (c, c.get("zusatz"), c.get("dritter")) if z and z["geraet"] in WERKZEUG | {"stemmeisen", "zange"} and "_hand_" in z["knochen"]]
    eng = {}
    for z in dinge:
        ort, rot = lage(z, p, r, 10 if z["knochen"].endswith("_l") else 17)
        for a in np.linspace(0, len(p) - 1, 30).astype(int):
            q = ort[a] + punkte(z["geraet"]) @ rot[a].T
            for wo, (v, j, w, index) in zip(("Kopf", "Leib"), teile):
                haut = (w[:, :, None] * (p[a, j] + (r[a, j] @ (v[:, None] - f.ort[j])[..., None])[..., 0])).sum(1)
                weit = np.linalg.norm(q[:, None] - haut[None, np.unique(index)], axis=2).min(1)
                nah = weit < 0.15
                tief = innen(q[nah], haut[index]) if nah.any() else np.zeros(0, bool)
                wert = -weit[nah][tief].max() if tief.any() else weit.min()
                eng[z["geraet"], wo] = min(eng.get((z["geraet"], wo), 9.0), wert)
    for (ding, wo), wert in eng.items():
        assert wert > 0.0, (name, ding, "im " + wo, round(100 * wert, 1), "cm")
    return eng
