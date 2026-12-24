"""Paint in flat pattern space, then derive the tangent-space relief."""

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

Y, X = np.mgrid[:512, :512].astype("f")
sin, cos, exp = np.sin, np.cos, np.exp


def fleck(x, y, a, b):
    return exp(-(((X - x) / a) ** 2 + ((Y - y) / b) ** 2))


def mischen(bild, maske, farbe):
    bild += np.clip(maske, 0, 1)[:, :, None] * (farbe - bild)


def linien(bild, punkte, farbe, dicke):
    stift = ImageDraw.Draw(bild)
    stift.line(punkte, fill=farbe, width=dicke, joint="curve")


def naht(bild, punkte, gold=False):
    linien(bild, punkte, "#513622", 6)
    linien(bild, punkte, "#dfb25b" if gold else "#c9ab7f", 3)
    for a, b in zip(punkte, punkte[1:]):
        n = max(1, int(np.linalg.norm(np.subtract(a, b)) / 6))
        for p, q in zip(np.linspace(a, b, n + 1), np.linspace(a, b, n + 1)[1:]):
            linien(bild, [tuple(p), tuple((p + q) / 2)], "#ffedbb", 1)


def gesicht(n, korn):
    frau, alt, kind = n == 13, n == 14, n == 15
    bild = np.full((512, 512, 3), [221, 160, 119], dtype="f")
    bild += korn[:, :, None] * 2.8
    mischen(bild, fleck(256, 200, 125, 165) * 0.55, [255, 207, 151])
    mischen(bild, np.clip((Y - 355) / 96, 0, 0.66), [93, 43, 36])
    for s in (-1, 1):
        mischen(bild, fleck(256 + s * 83, 263, 49, 37) * 0.43, [204, 76, 52])
        mischen(bild, fleck(256 + s * 61, 190, 48, 23) * 0.60, [107, 57, 39])
        mischen(bild, fleck(256 + s * 24, 246, 12, 42) * 0.32, [121, 55, 37])
    mischen(bild, fleck(256, 267, 26, 19) * 0.6, [201, 88, 59])
    mischen(bild, fleck(254, 250, 12, 28) * 0.8, [255, 220, 164])
    bild = Image.fromarray(bild.clip(0, 255).astype("B"))
    stift = ImageDraw.Draw(bild)
    for s in (-1, 1):
        x = 256 + s * 60

        def bogen(p, f, d):
            linien(bild, [(x + s * a, b) for a, b in p], f, d)

        bogen(
            [(-39, 177), (-23, 167), (5, 159), (25, 161), (45, 170)],
            "#8b6653" if alt else "#543224",
            6 if frau or kind else 8,
        )
        bogen([(-35, 173), (0, 162), (25, 163)], "#aa7352", 2)
        r = 15 if kind else 12
        stift.ellipse((x - 24, 201 - r, x + 24, 201 + r), "#fff0cb")
        stift.ellipse((x - r, 199 - r, x + r, 199 + r), "#483223")
        stift.ellipse((x - 9, 190, x + 9, 209), "#21171c")
        bogen([(-32, 204), (-23, 192), (1, 187), (23, 190), (35, 198)], "#48271d", 5)
        stift.ellipse((x - 7, 192, x - 1, 198), "#ffefd2")
        bogen([(-10, 222), (10, 223), (30, 216)], "#b56d50", 2)
        if alt:
            bogen([(28, 206), (56, 198)], "#955a41", 3)
            bogen([(32, 211), (51, 218)], "#965e46", 2)
            bogen([(-30, 277), (-5, 302), (2, 336)], "#a1654e", 4)
        bogen([(-51, 275), (-42, 271), (-35, 274)], "#8d402c", 4)
    linien(bild, [(213, 318), (247, 315), (265, 315), (300, 312)], "#b95344", 11 if frau else 7)
    linien(bild, [(214, 314), (237, 320), (260, 321), (283, 317), (301, 309)], "#622c27", 5)
    linien(bild, [(238, 327), (260, 330), (277, 325)], "#ec9e7b", 4)
    return np.asarray(bild), korn * 0.04


def bahn(n, zufall):
    korn = zufall.standard_normal(X.shape, dtype="f")
    wolken = gaussian_filter(korn, 8) * 28
    strich = gaussian_filter(korn, (5, 1)) * 7
    faden = sin(X * 2.7 + 0.28 * strich) * cos(Y * 2.3) + 0.4 * sin((X + Y) * 1.6)
    if n >= 12:
        return gesicht(n, korn)
    u, v = X - 256, Y - 190
    a = X + 4 * sin(Y * 0.036 + X * 0.067) + 1.6 * wolken
    falte = sin(a * 0.21) + 0.55 * sin(a * 0.41 + 1.6)
    welle = Y + 8 * cos(X * 0.034) + 13 * sin(X * 0.015 + Y * 0.018)
    relief = 1.4 * falte + 2.5 * sin(a * 0.105)
    relief += (sin(welle * 0.24) + 0.44 * sin(welle * 0.48)) * exp(-((v / 72) ** 2)) * 3
    hell = 195 + 8 * relief + 6 * wolken + 4 * strich + 5 * korn + 7 * faden
    if n < 8:
        hell -= 60 * exp(-((v / 15) ** 2)) + 52 * fleck(256, 24, 64, 34)
        for x in (132, 380):
            hell -= 60 * fleck(x, 87, 30, 56)
        if n == 4:
            relief = 1.8 * abs(sin((a + welle) * 0.11) * sin((a - welle) * 0.11))
            hell = 134 + 43 * relief + 7 * korn
    if n == 8:
        relief = 2 * sin(welle * 0.14) + sin(welle * 0.31) + 0.55 * falte
        hell = 195 + 6 * relief + 6 * wolken + 6 * faden + 5 * korn
    if n == 9:
        a = X + 7 * sin(Y * 0.043 + X * 0.02) + 1.2 * wolken + 4 * sin(Y * 0.023)
        relief = 2 * sin(a * 0.23) + sin(a * 0.71) + 0.5 * sin(a * 1.72)
        hell = 171 + 14 * relief + 7 * korn + 6 * strich
    if n == 10:
        relief = 1.6 * sin(Y * 0.07 + sin(X * 0.04)) + 0.3 * wolken
        hell = 179 + 12 * relief + 8 * korn + 13 * wolken
    if n == 11:
        relief = sin(Y * 0.72 + sin(X * 0.14)) + sin((Y + X * 0.5) * 1.13)
        hell = 194 + 21 * relief + 11 * korn
    bild = hell[:, :, None] * np.array([1.04, 1, 0.93])
    bild = Image.fromarray(bild.clip(0, 255).astype("B"))
    stift = ImageDraw.Draw(bild)
    if n < 8:
        for x in (126, 386):
            naht(bild, [(x, 0), (x - 4, 165), (x + 2, 335), (x, 512)])
        for y in (22, 474, 484):
            naht(bild, [(0, y), (511, y)], n in (4, 6))
        naht(bild, [(211, 0), (235, 39), (256, 47), (284, 36), (303, 0)], True)
        if n in (0, 3, 5, 6, 7):
            stift.polygon([(240, 42), (273, 42), (256, 117)], "#462a20")
            for i in range(5):
                y = 52 + i * 12
                for s in (-1, 1):
                    linien(
                        bild, [(256 + s * (15 - i * 2), y), (256 - s * (13 - i * 2), y + 11)], "#e2b474", 3
                    )
        if n in (1, 2):
            for x in (215, 297):
                linien(bild, [(x, 0), (x, 97)], "#93694d", 15)
                naht(bild, [(x - 5, 0), (x - 5, 94)])
            for s in (-1, 1):
                naht(bild, [(256 + s * 53, 78), (256 + s * 68, 182), (256 + s * 85, 407)])
                stift.ellipse((251 + 41 * s, 82, 261 + 41 * s, 92), "#efc464", "#542e17", 2)
            for y in (77, 407):
                naht(bild, [(202 if y == 77 else 171, y), (310 if y == 77 else 341, y)])
        if n in (3, 6):
            for s in (-1, 1):
                naht(bild, [(256 + s * 52, 4), (256 + s * 13, 135), (256 + s * 12, 185)], True)
                naht(bild, [(256 + s * 12, 200), (256 + s * 34, 488)], True)
        if n == 4:
            for x in (0, 256, 512):
                stift.polygon([(x - 39, 69), (x + 39, 69), (x + 34, 131), (x, 155), (x - 34, 131)], "#f0d7a1")
                stift.polygon(
                    [
                        (x, 79),
                        (x + 10, 102),
                        (x + 31, 106),
                        (x + 9, 115),
                        (x, 140),
                        (x - 9, 115),
                        (x - 31, 106),
                        (x - 10, 102),
                    ],
                    "#8e3927",
                )
        if n == 5:
            for x, y in ((166, 105), (306, 277), (64, 161), (373, 416)):
                p = [(x, y), (x + 39, y - 4), (x + 49, y + 43), (x + 7, y + 44)]
                stift.polygon(p, "#8c7361")
                naht(bild, p + p[:1])
    if n == 10:
        for y in (29, 70):
            naht(bild, [(0, y), (512, y)])
        for x in range(14, 512, 22):
            stift.ellipse((x - 2, 46, x + 2, 52), "#502e22")
        for w, c in ((10, "#462814"), (7, "#da9a38"), (3, "#ffe2a2")):
            stift.rounded_rectangle((236, 24, 276, 75), 8, outline=c, width=w)
        linien(bild, [(232, 50), (261, 50)], "#ffd779", 4)
        for y in (146, 162, 421):
            naht(bild, [(0, y), (511, y)])
    farbe = np.asarray(bild).astype("f")
    if n in (1, 2, 3, 7):
        leder = n in (1, 3)
        muster = (abs(u) < 53 + np.clip((Y - 78) * 0.10, 0, 32)) & (Y >= 78) & (Y <= 407)
        if n == 3:
            muster = (abs(u) > np.maximum(12, 52 - Y * 0.3)) & (Y < 186)
        if n == 7:
            muster = Y > 194
        if leder:
            farbe[muster] *= [0.76, 0.48, 0.32]
            farbe[muster] += (wolken[muster] * 9)[:, None]
        else:
            farbe[~muster] *= [0.58, 0.56, 0.52]
        if n in (1, 2):
            staub = fleck(240, 166, 64, 71) + fleck(294, 260, 41, 81) + fleck(207, 334, 47, 38)
            mischen(
                farbe,
                staub * (0.46 + 0.14 * wolken + 0.08 * korn),
                [48, 29, 25] if leder else [255, 250, 231],
            )
    return farbe, relief + 0.12 * korn + 0.17 * faden + gaussian_filter(farbe.mean(2), 1.2) * 0.018


def malen(ziel):
    zufall = np.random.default_rng(1326)
    farbe = np.empty((2048, 2048, 3), dtype="B")
    normal = np.empty_like(farbe)
    for i in range(16):
        rgb, hoch = bahn(i, zufall)
        y, x = np.gradient(gaussian_filter(hoch, 0.75))
        v = np.stack([-x, y, np.full_like(y, 3.2)], axis=2)
        ort = np.s_[i // 4 * 512 : i // 4 * 512 + 512, i % 4 * 512 : i % 4 * 512 + 512]
        farbe[ort] = rgb.clip(0, 255)
        normal[ort] = 127.5 + 127.5 * v / np.linalg.norm(v, axis=2, keepdims=True)
    for name, bild in (("tracht", farbe), ("tracht_n", normal)):
        Image.fromarray(bild).save(ziel / (name + ".png"))
