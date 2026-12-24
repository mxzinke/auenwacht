"""Follow the baked palm or blade up to the frame of release."""

from math import sin, tau

import numpy as np
from scipy.spatial.transform import Rotation, Slerp

from gelenke import E, griff, rx, ry, rz, weich
from geraete import X, Y

TEILE = {
    "saeen": ("saat", "saat"),
    "sicheln": ("garbe",),
    "jaeten": ("kraut",),
    "graben": ("erde",),
    "hacken": ("scheit_links", "scheit_rechts"),
    "schmieden": ("glut",),
}


def werkstueck(f, name, clip, zeiten, bilder):
    dauer = clip["dauer"]

    def hand(b, i):
        return b.p[i] + b.r[i] @ griff(f, i)[0]

    def spaten(b):
        r = b.r[17] @ Rotation.from_quat(clip["drehung"]).as_matrix()
        return hand(b, 17) + r @ [0, 1.18, -0.045], r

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
                weg = weich((u - 0.478) / 0.188)
                los = weich((u - 0.735) / 0.17)
                p = hand(b, 10) + 0.17 * los * X - 0.72 * los * Y
                r = rz(0.14 - 0.93 * weg - 0.62 * los) @ rx(-0.17 * weg)
                mass = 0.002 + weich((u - 0.08) / 0.09) * (1 - weich((u - 0.863) / 0.082))
            elif teil == "kraut":
                v = (2 * u + 0.092) % 1
                los = weich((v - 0.52) / 0.31)
                p = hand(b, 17) - 0.23 * los * X - 0.117 * los * Y
                r = rz(0.49 * sin(tau * v) + los)
                mass = 0.002 + weich(v / 0.08) * (1 - weich((v - 0.78) / 0.12))
            elif teil == "erde":
                p, r = spaten(b)
                flug = min(0.48, max(0.0, t - 2.12))
                if flug:
                    p, r = spaten(bilder[round(2.12 * 30)])
                    p += flug * np.array([1.51, 0.64 - 4.905 * flug, 0.73])
                    r = rz(-flug * 6) @ r
                mass = 0.002 + weich((u - 0.21) / 0.094) * (1 - weich((u - 0.782) / 0.087))
            elif teil == "glut":
                p = hand(b, 10) + b.r[10] @ griff(f, 10)[1] @ [0, 0, 0.454]
            else:
                s = 1 - 2 * i
                dt = min(((t - h + 1.9) % 3.8 - 1.9 for h in clip["treffer"]), key=abs)
                weg = weich(dt / 0.32)
                los = weich((dt - 0.49) / 0.19)
                r = rz(-s * (1.46 + i * 0.18) * weg)
                p = (
                    np.array([s * 0.143, 0.601, 1.055])
                    + s * (0.267 * weg * X - r @ (0.143 * X))
                    + 0.033 * sin(weg * tau / 2) * Y
                    - 0.38 * los * Y
                )
                mass = 0.002 + weich((dt + 0.78) / 0.16) * (1 - weich((dt - 0.54) / 0.15))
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
