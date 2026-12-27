"""Village work, guard duty and shared gestures."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import E, kurve, rx, ry, rz, weich

ALLTAG = {
    "wachgang": (1.24, 0.92, "spiess", "rechts"),
    "wache_stehen": (5.28, 0, "spiess", "rechts"),
    "bogen_stehen": (3.66, 0, "pfeil", "rechts"),
    "verkaufen": (3.37, 0, "apfel", "rechts", [1.08, 1.56, 2.38]),
    "anstossen": (2.68, 0, "krug", "rechts", [1.08]),
    "musizieren": (3.84, 0, "floete", "arme"),
    "fiedeln": (3.2, 0, "fiedelbogen", "rechts"),
    "jonglieren": (1.8, 0, "ball_rot", "", [0.09, 0.39, 0.69, 0.99, 1.29, 1.59]),
    "aufstehen": (1.64, 0),
    "hinsetzen": (1.87, 0),
    "strecken": (3.72, 0),
    "kind_an_hand": (1.03, 1.02),
    "tragen_eimer": (1.32, 0.81, "wasserjoch", "schulter"),
    "sitzen_trinken": (3.51, 0, "krug", "rechts", [1.54, 2.01]),
    "sitzen_reden": (4.17, 0),
    "lachen": (1.84, 0),
    "zeigen": (3.26, 0),
}


def wurf(s, q):
    # The hand dips under the catch and accelerates back to the inside.
    x = kurve(q, (0, 0.143), (0.86, 0.241), (1.3, 0.332), (1.58, 0.292), (1.96, 0.156), (2, 0.143))
    y = kurve(q, (0, 1.20), (0.33, 1.265), (0.83, 1.189), (1.3, 1.20), (1.69, 1.032), (2, 1.20))
    return np.array([s * x, y, 0.416 + 0.016 * cos(pi * q)])


def ball(t, i):
    b = (t / 0.3 + 2 * i) % 6
    s = -1 if b < 3 else 1
    q = b % 3
    if q >= 2.3:
        return wurf(-s, q - 1)
    u = q / 2.3
    p = wurf(s, 0) * (1 - u) + wurf(-s, 1.3) * u
    p[1] += 4.905 * 0.69**2 * u * (1 - u)
    return p


def leben(f, name, t, u, m, hand):
    a = tau * u
    x, y, z = 0.026 * sin(a), 0.894 + 0.008 * cos(2 * a), 0.0
    huefte, roll, beuge, dreh, neige = 0.044 * sin(a), 0.027 * sin(a), 0.078, -0.087 * sin(a), 0.0
    blick, nick = 0.11 * cos(a), 0.094 + 0.026 * sin(2 * a)
    if name in ("wachgang", "wache_stehen"):
        geht = name == "wachgang"
        schritt = sin(a) if geht else 0
        blick = 0.67 * sin(a - 0.12) + 0.144 * sin(3 * a)
        dreh = 0.19 * sin(a - 0.38)
        x = 0.045 * sin(a - 0.58)
        h = 1.12 / m if not geht else 1.422 + 0.033 * cos(2 * a)
        hand(
            -1,
            -0.314 + 0.034 * schritt,
            h,
            0.263 - 0.052 * schritt,
            rx(0.207 + 0.052 * schritt if geht else 0),
        )
        hand(
            1,
            0.324 + 0.053 * sin(a),
            1.356 + 0.052 * cos(a) if geht else 1.139 + 0.054 * sin(a),
            0.412 + 0.062 * schritt,
            rx(0.113 * sin(a - 0.32)),
        )
    elif name == "verkaufen":
        reich = kurve(u, (0, 0), (0.16, 0.3), (0.28, 0.64), (0.5, 0.71), (0.706, 1), (0.812, 0.942), (1, 0))
        wiege = sin(2 * a - 2.46) * sin(pi * u) ** 2
        y -= 0.053 * (1 - reich)
        z = (0.132 + max(0.0, 1.0 - m) * 0.65) * reich
        beuge = 0.41 - 0.183 * reich
        dreh = 0.24 * reich - 0.11
        blick, nick = -0.18 + 0.31 * reich, 0.56 - 0.434 * reich + 0.117 * wiege
        hand(
            -1,
            -0.234 + 0.173 * reich,
            1.001 + (1.185 / m - 1.001) * reich + 0.057 * wiege,
            0.354 + (0.75 / m - 0.354) * reich,
            rx(0.09 * wiege),
        )
        hand(1, 0.215 + 0.118 * reich, 1.028 + 0.133 * reich, 0.394 + 0.013 * cos(a))
    elif name == "anstossen":
        hub = kurve(
            t, (0, 0), (0.524, 0.5), (0.834, 0.746), (1.08, 1), (1.21, 0.933), (1.57, 0.96), (2.68, 0)
        )
        z, beuge, dreh = 0.051 * hub, 0.086 + 0.125 * hub, 0.262 * hub
        nick = 0.144 - 0.24 * hub
        hand(
            -1,
            -0.246 + (0.246 - 0.098 / m) * hub,
            1.007 + (1.283 / m - 1.007) * hub,
            0.203 + (0.482 / m - 0.203) * hub,
            rx(0.13 * sin(a) * sin(pi * hub)),
        )
    elif name == "musizieren":
        nick = 0.194 + 0.033 * sin(3 * a)
        blick = 0.134 * sin(a)
        dreh = blick - 0.047 * cos(a)
        r = ry(blick) @ rx(-0.903 + 0.035 * sin(3 * a))
        mund = np.array([x + 0.131 * sin(blick), 1.53 + 0.01 * cos(2 * a), 0.161])
        hand(-1, *(mund - r[:, 1] * 0.344 / m), r)
        hand(1, *(mund - r[:, 1] * 0.193 / m), r)
    elif name == "fiedeln":
        # Down and up, down and up, then two short ones: the elbow drives, the whole man goes with it.
        takt = kurve(u, (0, 0), (0.23, 1), (0.47, 0.06), (0.66, 0.9), (0.76, 0.45), (0.86, 0.85), (1, 0))
        saite = 0.09 * sin(a) + 0.04 * sin(3 * a)
        x = 0.036 * sin(a - 0.4)
        y = 0.9 - 0.012 * abs(sin(2 * a))
        roll, neige = 0.036 * sin(a - 0.4), -0.05 * sin(a - 0.5)
        dreh, beuge = 0.16 - 0.1 * takt, 0.11 + 0.03 * sin(2 * a)
        blick, nick = 0.42 + 0.05 * sin(a), 0.24 + 0.05 * sin(4 * a)
        # From the breast out to the left; the palm looks at him, the fingers come up round the neck.
        w = 1.15
        hals, hoch = np.array([sin(w), 0, cos(w)]), np.array([0, 1.0, 0])
        kinn = np.array([x - 0.01, 1.41 + 0.006 * sin(2 * a), 0.17])
        hand(1, *(kinn + hals * 0.475 / m), np.stack([np.cross(hals, hoch), hals, hoch], 1))
        # Across the strings, over one and then over another, with the palm down.
        quer = np.array([cos(w) * cos(saite), -sin(saite), -sin(w) * cos(saite)])
        steg = kinn + (hals * 0.185 + hoch * 0.052) / m
        hand(-1, *(steg - quer * (0.12 + 0.28 * takt) / m), np.stack([np.cross(quer, hals), quer, hals], 1))
    elif name == "jonglieren":
        x = 0.034 * sin(3 * a - 0.16)
        y = 0.879 + 0.016 * cos(6 * a - 0.08)
        blick, nick = 0.164 * sin(3 * a + 0.26), -0.162 + 0.061 * cos(6 * a)
        dreh = 0.091 * cos(3 * a)
        for s in (-1, 1):
            q = (t / 0.3 + (1 if s > 0 else 0)) % 2
            hand(s, *wurf(s, q), rx(0.19))
    elif name in ("aufstehen", "hinsetzen"):
        q = u if name == "aufstehen" else 1 - u
        hoch = weich((q - 0.246) / 0.605)
        druck = kurve(q, (0, 0), (0.29, 0.902), (0.43, 1), (0.73, 0.38), (0.957, 0))
        f.stand = 0.139, 0.048
        x, y, z = (
            0.039 * sin(tau * q) * druck,
            0.556 + 0.366 * hoch - 0.022 * druck,
            -0.063 * (1 - hoch) + 0.152 * druck,
        )
        huefte, roll, dreh = 0.052 * sin(tau * q), 0.026 * sin(tau * q), -0.084 * sin(tau * q)
        beuge = 0.16 - 0.115 * hoch + 0.784 * druck
        nick = 0.23 - 0.13 * hoch + 0.397 * druck
        blick = 0.055
        for s in (-1, 1):
            rueck = weich((q - (0.017 if s > 0 else 0.233)) / 0.218)
            f.fuss[s] = np.array([0, 0.086 * sin(pi * rueck), 0.405 * (1 - rueck)])
            hand(
                s,
                s * (0.177 + 0.07 * hoch + 0.048 * druck),
                0.704 + 0.157 * hoch + 0.041 * druck,
                0.287 - 0.249 * hoch + 0.15 * druck,
            )
    elif name == "strecken":
        hoch = kurve(u, (0, 0), (0.135, 0.119), (0.399, 1), (0.717, 0.953), (0.926, 0.089), (1, 0))
        y += 0.016 * hoch
        beuge = 0.096 - 0.273 * hoch
        neige = 0.124 * hoch * sin(2 * a)
        nick = 0.16 - 0.563 * hoch
        for s in (-1, 1):
            hand(
                s,
                s * (0.26 + 0.345 * sin(pi * hoch)) - 0.144 * neige,
                0.842 + 1.123 * hoch + 0.124 * hoch * s * sin(2 * a) + 0.104 * s * sin(pi * hoch),
                0.081 + 0.221 * sin(pi * hoch),
            )
    elif name == "kind_an_hand":
        s = -1 if m < 0.8 else 1
        hand(
            s,
            s * (0.266 if s < 0 else 0.319) / m,
            (0.861 + 0.016 * cos(2 * a)) / m,
            (0.125 - 0.044 * cos(a)) / m,
            E,
        )
    elif name == "tragen_eimer":
        r = rz(0.039 * sin(a - 0.28)) @ ry(0.049 * cos(a))
        p = np.array([0.032 * sin(a - 0.19), 1.432 - 0.022 * cos(2 * a - 0.55), 0.146])
        for s in (-1, 1):
            hand(s, *(p + r @ np.array([s * 0.31, 0, 0.127]) / m), r)
    elif name in ("sitzen_reden", "sitzen_trinken"):
        f.stand = 0.139, 0.048
        y, z = 0.556 + 0.005 * sin(a), -0.063
        if name == "sitzen_trinken":
            hebe = kurve(u, (0, 0), (0.17, 0.067), (0.411, 1), (0.612, 1), (0.85, 0.093), (1, 0))
            zug = sin(5 * a) * hebe**4
            blick, nick, beuge = -0.135, 0.19 - 0.39 * hebe + 0.025 * zug, 0.152 - 0.116 * hebe
            hand(
                -1,
                -0.211 + 0.109 * hebe,
                0.817 + 0.345 * hebe + 0.012 * zug,
                0.324 - 0.156 * hebe,
                rx(-0.82 * hebe + 0.038 * zug),
            )
        else:
            hin = 0.5 - 0.5 * cos(a)
            dreh, blick, nick = (
                0.235 + 0.29 * hin,
                0.66 + 0.472 * hin,
                0.064 + 0.13 * sin(3 * a) + 0.049 * sin(5 * a),
            )
            beuge = 0.144 - 0.077 * sin(2 * a)
            hand(1, 0.256 + 0.182 * hin, 0.717 + 0.287 * hin + 0.089 * sin(3 * a), 0.26 - 0.133 * hin)
            hand(-1, -0.17 + 0.102 * hin, 0.69 + 0.145 * hin, 0.273 + 0.042 * sin(2 * a))
    elif name == "lachen":
        lachen = sin(pi * u) ** 2
        stoss = lachen * (0.51 + 0.49 * sin(4 * a + 0.48 * sin(a)))
        beuge = 0.067 - 0.214 * lachen + 0.262 * stoss
        nick = 0.094 - 0.427 * lachen + 0.35 * stoss
        y -= 0.053 * stoss
        neige = 0.134 * lachen
        for s in (-1, 1):
            hand(
                s,
                s * (0.243 - 0.175 * lachen),
                0.839 + 0.245 * lachen + 0.064 * stoss + s * 0.054 * lachen,
                0.085 + 0.15 * lachen,
            )
    elif name == "zeigen":
        hin = kurve(u, (0, 0), (0.156, 0.18), (0.351, 1), (0.708, 0.961), (0.797, 0.84), (1, 0))
        blick = -0.67 * kurve(u, (0, 0), (0.25, 1), (0.52, 0.96), (0.672, 0.14), (0.797, 0.61), (1, 0))
        nick = 0.084 - 0.267 * hin
        dreh = -0.233 * hin
        hand(-1, -0.24 - 0.196 * hin, 0.822 + 0.693 * hin, 0.091 + 0.287 * hin + 0.137 * sin(pi * hin))
    f.becken = x, y, z
    f.rumpf = huefte, roll, beuge, dreh, neige
    f.kopf = blick, nick
