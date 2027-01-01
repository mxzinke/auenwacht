"""Follow the baked palm or blade up to the frame of release."""

from math import pi, sin, tau

import numpy as np
from scipy.spatial.transform import Rotation, Slerp

from arbeit import KLOTZ, NACHLEGEN, TISCH
from gelenke import E, griff, rx, ry, rz, weich
from geraete import X, Y

TEILE = {
    "saeen": ("saat", "saat"),
    "gehen_saat": ("saat", "saat"),
    "sicheln": ("garbe",),
    "jaeten": ("kraut",),
    "setzen": ("setzling",),
    "graben": ("erde",),
    "hacken": ("scheit_links", "scheit_rechts"),
    "schmieden": ("glut",),
    "gluehen": ("glut",),
    "halten_zange": ("glut",),
    "abschrecken": ("glut",),
    "salzen": ("fisch", "salzprise"),
    "kneten": ("teig",),
    "formen": ("laib_roh",),
}


def werkstueck(f, name, clip, zeiten, bilder):
    dauer = clip["dauer"]

    def hand(b, i):
        return b.p[i] + b.r[i] @ griff(f, i)[0]

    def spaten(b):
        r = b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
        return hand(b, 17) + r @ [0, 0.97, -0.045], r

    if name in ("kneten", "formen"):
        # The dough gives way under the palms and comes back a little.
        for b in bilder:
            if name == "formen":
                b.p[38], b.groesse[38], w = b.laib
                b.r[38] = ry(w)
                continue
            druck, hebt, links = b.teig
            b.p[38] = np.array([0.012 * links, TISCH, 0.485 + 0.045 * druck])
            b.r[38] = ry(0.16 * links) @ rx(-0.1 * hebt)
            b.groesse[38] = np.array([1 + 0.07 * druck - 0.05 * hebt, 1 - 0.36 * druck + 0.16 * hebt, 1 + 0.24 * druck - 0.14 * hebt])
        return
    for i, teil in enumerate(TEILE[name]):
        k = (38, 34)[i]
        for t, b in zip(zeiten, bilder):
            u = t / dauer
            r = E
            mass = 1.0
            if teil == "saat":
                ab = 0.428 + i * 0.058
                wurf = dauer * (u - ab)
                start = hand(bilder[round(ab * (len(bilder) - 1))], 17)
                flug = min(0.66, max(0.0, wurf))
                p = start + flug * np.array(
                    [-0.65 - i * 0.98, 0.95 - i * 0.32 - 4.905 * flug, 2.38 - i * 0.63]
                )
                mass = 0.002 + min(1.0, flug * 5.0) * weich((0.65 - flug) / 0.054)
                r = ry(i * 0.81 + flug * 1.63) @ rx(flug * 0.57)
            elif teil == "garbe":
                # The stems stand at the edge before the reach. On release
                # continue from the last grip, independently of the returning arm.
                weg = weich((t - 1.0) / 0.64)
                fall = min(0.265, max(0., t - 1.64))
                # Lay the stems across the swath, ears trailing a little.
                # Each step leaves 14 cm between adjacent handfuls.
                r = ry(0.68 * weg) @ rz(-1.26 * weg - (pi / 2 - 1.26) * fall / 0.265)
                if t < 0.53:
                    p = np.array([0.08, 0.68, 0.69])
                elif t < 1.64:
                    p = hand(b, 10)
                else:
                    p = hand(bilder[round(1.64 * 30)], 10) + np.array(
                        [0.51 * fall, -0.14 * fall - 4.905 * fall**2, -0.18 * weich((t - 1.55) / 0.64)]
                    )
                mass = 0.002 + weich((t - 0.03) / 0.33) * (1 - weich((t - 2.01) / 0.14))
            elif teil == "kraut":
                v = (2 * u + 0.092) % 1
                los = weich((v - 0.52) / 0.31)
                p = hand(b, 17) - 0.23 * los * X - 0.117 * los * Y
                r = rz(0.49 * sin(tau * v) + los)
                mass = 0.002 + weich(v / 0.08) * (1 - weich((v - 0.78) / 0.12))
            elif teil == "setzling":
                # It stands in its hole and sways a little while the earth is pressed round it.
                p = np.array([0, -0.05, 0.62])
                r = rz(0.05 * sin(2 * tau * u)) @ rx(0.03 * sin(2 * tau * u + 1.5))
            elif teil == "erde":
                p, r = spaten(b)
                flug = min(0.48, max(0.0, t - 2.12))
                if flug:
                    p, r = spaten(bilder[round(2.12 * 30)])
                    p += flug * np.array([1.51, 0.64 - 4.905 * flug, 0.73])
                    r = rz(-flug * 6) @ r
                mass = 0.002 + weich((u - 0.21) / 0.094) * (1 - weich((u - 0.782) / 0.087))
            elif teil == "glut":
                r = b.r[10] @ griff(f, 10)[1]
                p = hand(b, 10) + r @ [0, 0, 0.454]
                if name == "schmieden":
                    r = E
            elif teil == "fisch":
                p = np.array([-0.05 + 0.02 * b.dreht, 0.826 + 0.03 * sin(tau / 2 * b.dreht), 0.535])
                r = ry(0.12 - 0.1 * b.dreht) @ rx(0.5 * b.dreht)
            elif teil == "salzprise":
                fall = min(0.21, max(0.0, dauer * (u - 0.37)))
                p = hand(bilder[round(0.37 * (len(bilder) - 1))], 17) - (0.05 + 4.6 * fall * fall) * Y
                mass = 0.002 + weich((u - 0.37) / 0.02) * (1 - weich((u - 0.44) / 0.03))
            else:
                # Split, tip over the rim, lie beside the block until the next log is due.
                s = 1 - 2 * i
                dt = t - clip["treffer"][0]
                if dt < 0 or t > NACHLEGEN[1]:
                    p = KLOTZ if dt < 0 else b.scheit
                    mass = 1.002 if dt < 0 else 0.002 + weich((t - NACHLEGEN[1] - 0.12) / 0.16)
                else:
                    weg = weich(dt / 0.3)
                    faellt = min(1.0, max(0.0, (dt - 0.2 - 0.03 * i) / 0.3)) ** 2
                    r = rz(-s * (1.5 * weg + 1.2 * faellt))
                    p = KLOTZ + s * ((0.105 + 0.16 * weg + 0.3 * faellt) * X - r @ (0.105 * X)) + 0.03 * sin(weg * tau / 2) * Y
                    p = p - (0.52 - 0.02 * i) * faellt * Y
                    mass = 1.002 - weich((t - NACHLEGEN[1] + 0.16) / 0.12)
            b.p[k] = p
            b.r[k] = r
            b.groesse[k] = mass
        # Interpolate the return trip only while the load is out of sight.
        n = len(bilder) - 1
        sichtbar = [j for j, b in enumerate(bilder[:-1]) if b.groesse[k] > 0.0021]
        for j, l in zip(sichtbar, sichtbar[1:] + [sichtbar[0] + n]):
            if l - j < 2:
                continue
            an, aus = bilder[j], bilder[l % n]
            drehen = Slerp([0.0, 1.0], Rotation.from_matrix([an.r[k], aus.r[k]]))
            for z in range(j + 1, l):
                v = weich((z - j - 1) / max(1, l - j - 2))
                b = bilder[z % n]
                b.p[k] = (1 - v) * an.p[k] + v * aus.p[k]
                b.r[k] = drehen(v).as_matrix()
        bilder[-1].p[k], bilder[-1].r[k] = bilder[0].p[k], bilder[0].r[k]
