"""The hand of the base mesh, redone: joints where knuckles are, four fingers side by side, a size to the body.

Everything counts in metres of a grown man along the hand: x away from the palm, y to the thumb, z to the tips."""

import numpy as np

from gelenke import norm, rahmen

HAENDE = (10, 17)
LANG = 0.157  # wrist to the old finger bone
GRIFF = 0.11  # where a shaft lies; it stays put whatever the size
# Across and along the fingers.
GROESSE = {"mann": (0.965, 0.9), "frau": (1.06, 1.05), "kind": (1.07, 1.07)}
KNOECHEL, MITTE = 0.137, 0.177
# Index to little finger: course across, knuckle, middle joint, tip, own bend at the knuckle.
FINGER = np.array(
    [
        (0.037, 0.024, 0.138, 0.177, 0.215, 0.0),
        (0.007, -0.001, 0.140, 0.182, 0.234, 0.03),
        (-0.018, -0.023, 0.136, 0.176, 0.221, 0.09),
        (-0.049, -0.050, 0.129, 0.158, 0.179, 0.15),
    ]
)
ENDGLIED = 0.3
ENGER = 0.32


def stufe(z, von, bis):
    t = np.clip((z - von) / (bis - von), 0, 1)
    return t * t * (3 - 2 * t)


def achsen(alt, h):
    v = alt[h + 1] - alt[h]
    s = 1 if h == 10 else -1
    return rahmen(v, np.array([0.0, 0.74, 0.66])) * [s, 1, 1], norm(v) / LANG


def rahmen_von(alt):
    """Frames of both hands, and the bones moved to the joints they turn."""
    rahmen_ = {h: (alt[h].copy(), *achsen(alt, h)) for h in HAENDE}
    return rahmen_


def gelenke_setzen(alt, art):
    quer, lang = GROESSE[art]
    for h, (ort, basis, mass) in rahmen_von(alt).items():
        for k, z in ((1, KNOECHEL), (2, MITTE)):
            alt[h + k] = ort + basis @ [-0.004 * quer * (k == 2), 0, GRIFF + (z - GRIFF) * lang] * mass
        x, y, z = basis.T @ (alt[h + 3] - ort) / mass
        alt[h + 3] = ort + basis @ [x * quer, y * quer, z] * mass


def beugen(q, wo, winkel, x, z):
    """Bends towards the palm about an axis across the hand."""
    c, s = np.cos(winkel), np.sin(winkel)
    a, b = q[wo, 0] - x, q[wo, 2] - z
    q[wo, 0], q[wo, 2] = x + c * a - s * b, z + s * a + c * b


def formen(art, rahmen_, p, gelenk, w, teil, index):
    """Shape and weights in place; returns new normals and where they hold."""
    quer, lang = GROESSE[art]
    haut = np.isin(teil, [0, 18])
    _, ort_ = np.unique(np.round(p * 20000).astype(int), axis=0, return_inverse=True)
    ort_ = ort_.ravel()
    neu = np.zeros(len(p), bool)
    for h, (ort, basis, mass) in rahmen_.items():
        q = (p - ort) @ basis / mass
        anteil = (np.isin(gelenk, range(h, h + 4)) * w).sum(axis=1)
        nah = np.linalg.norm(q, axis=1) < 0.3
        hand = np.flatnonzero(haut & nah & (anteil > 0.02))
        r, t = q[hand], anteil[hand]
        daumen = ((gelenk[hand] == h + 3) * w[hand]).sum(axis=1)
        z = r[:, 2].copy()
        # Which finger, by the nearest course.
        weg = np.clip((z - 0.15) / 0.06, 0, 1)[:, None]
        bahn = FINGER[:, 0] + (FINGER[:, 1] - FINGER[:, 0]) * weg
        n = abs(r[:, 1:2] - bahn).argmin(axis=1)
        _, _, knoechel, mitte, ende, eigen = FINGER[n].T
        frei = 1 - np.clip(daumen * 4, 0, 1)
        eins = stufe(z, knoechel - 0.013, knoechel + 0.011) * frei
        zwei = stufe(z, mitte - 0.009, mitte + 0.009) * frei
        rest = np.maximum(t - daumen, 0)
        g = np.column_stack([rest * (1 - eins), rest * eins * (1 - zwei), rest * eins * zwei, daumen])
        # The sleeve side keeps what it had: forearm and hand only.
        arm = 1 - t
        voll = np.column_stack([arm, g])
        vier = np.argsort(-voll, axis=1)[:, :4]
        gelenk[hand] = np.array([h - 1, h, h + 1, h + 2, h + 3], gelenk.dtype)[vier]
        a = np.take_along_axis(voll, vier, 1)
        w[hand] = a / a.sum(axis=1, keepdims=True)
        # Side by side.
        mittel = 0.35 * bahn[:, 1] + 0.65 * bahn[:, 2]
        r[:, 1] -= (np.take_along_axis(bahn, n[:, None], 1)[:, 0] - mittel) * ENGER * stufe(z, knoechel - 0.02, knoechel + 0.03) * frei
        # Last joint first, so that each one turns what lies beyond it.
        letztes = mitte + 0.55 * (ende - mitte)
        for wo, winkel in ((letztes, ENDGLIED), (knoechel, eigen)):
            beugen(r, slice(None), winkel * stufe(z, wo - 0.008, wo + 0.008) * frei, -0.008, wo)
        breit = 1 + (quer - 1) * stufe(z, -0.03, 0.035)
        r[:, 0] *= breit
        r[:, 1] *= breit
        r[:, 2] = np.where(r[:, 2] > GRIFF, GRIFF + (r[:, 2] - GRIFF) * lang, r[:, 2])
        p[hand] = ort + r * mass @ basis.T
        neu[hand[(z > 0.004) & (t > 0.5)]] = True
        # The cuff closes round the wrist.
        stoff = np.flatnonzero(~haut & nah & (q[:, 2] > -0.09) & (q[:, 2] < 0.05) & (np.isin(gelenk, [h - 1, h]) * w).sum(axis=1).__gt__(0.5))
        if len(stoff):
            r = q[stoff]
            e = 1 - BUND[art] * stufe(r[:, 2], -0.085, -0.01)
            m = np.array([0.0, 0.004])
            r[:, :2] = m + (r[:, :2] - m) * e[:, None]
            p[stoff] = ort + r * mass @ basis.T
    tri = index[haut[index].all(axis=1) & neu[index].any(axis=1)]
    n = np.cross(p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]])
    summe = np.zeros((ort_.max() + 1, 3))
    for k in range(3):
        np.add.at(summe, ort_[tri[:, k]], n)
    l = np.linalg.norm(summe, axis=1)
    neu &= l[ort_] > 1e-14
    return neu, summe[ort_[neu]] / l[ort_[neu], None]


BUND = {"mann": 0.27, "frau": 0.0, "kind": 0.08}
