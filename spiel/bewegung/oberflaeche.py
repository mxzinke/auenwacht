"""Painted surfaces for goods and tools: one 256 px layer per material, stacked in one picture.

ding.png holds the colour divided by its mean, ding_n.png the normal in RG and the roughness in B.
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates

LAGEN = (
    "holz rinde schnitt dauben leinen woll seil geflecht eisen stahl kohl kruste "
    "vlies schuppen stein kohle stroh aehre leder erde glatt"
).split()
N = 512
V, U = np.mgrid[:N, :N] / N
TAU = 2 * np.pi
sin, cos, exp = np.sin, np.cos, np.exp


class Los:
    def __init__(self, saat):
        self.z = np.random.default_rng(saat)

    def feld(self, x, y, rauh=0):
        """Periodic noise with x by y grains, optionally with finer octaves."""
        a = map_coordinates(self.z.normal(size=(y, x)), [V * y, U * x], mode="grid-wrap", order=3)
        a = (a - a.mean()) / a.std()
        for i in range(1, rauh + 1):
            a = a + 0.55**i * self.feld(x * 2**i, y * 2**i)
        return a

    def flecken(self, n, a, b, dreh=False):
        """n soft dents, each with its own size and depth."""
        aus = np.zeros((N, N))
        for x, y, s, t, w in self.z.random((n, 5)):
            u, v = (U - x + 0.5) % 1 - 0.5, (V - y + 0.5) % 1 - 0.5
            if dreh:
                u, v = u * cos(w * TAU) - v * sin(w * TAU), u * sin(w * TAU) + v * cos(w * TAU)
            q = (u / (a * (0.6 + 0.8 * s))) ** 2 + (v / (b * (0.6 + 0.8 * s))) ** 2
            aus += (0.4 + 0.6 * t) * exp(-q * q)
        return aus


def weich(a, s):
    return gaussian_filter(a, s, mode="wrap")


def stufe(x, breite=1.0):
    return np.clip(0.5 + x / breite, 0, 1)


def zacke(x):
    """Distance to the nearest whole number, 0 to 0.5."""
    return abs((x + 0.5) % 1 - 0.5)


def ziehen(feld, u, v):
    return map_coordinates(feld, [v * N, u * N], mode="grid-wrap", order=1)


def ton(*paare):
    """Colour picture out of masks: each pair tints by the mask."""
    c = np.ones((N, N, 3))
    for maske, farbe in paare:
        c *= 1 + np.clip(maske, 0, 1)[..., None] * (np.array(farbe) - 1)
    return c


def holz(l, ringe=9, aeste=2):
    y = V + 0.012 * l.feld(2, 5) + 0.004 * l.feld(5, 23)
    ast = np.zeros((N, N))
    for x0, y0 in l.z.random((aeste, 2)):
        a, b = ((U - x0 + 0.5) % 1 - 0.5) * 11, ((V - y0 + 0.5) % 1 - 0.5) * 24
        r = np.hypot(a, b)
        y += 0.035 * b * exp(-r * r * 0.6)
        ast += exp(-(r**4)) * (0.75 + 0.25 * cos(r * 15))
    ring = sin(TAU * (ringe * y + 0.3 * l.feld(2, 7)))
    faser = ziehen(l.feld(5, 120), U, y)
    riss = stufe(ziehen(l.feld(3, 70), U, y) - 2.3, 0.5)
    spur = l.feld(9, 3)
    h = 0.5 * ring + 0.8 * faser - 5 * riss - 1.3 * ast + 1.1 * spur
    c = 1 + 0.16 * ring + 0.12 * faser + 0.09 * l.feld(2, 4) - 0.6 * riss
    return c[..., None] * ton((ast, (0.42, 0.33, 0.27)), (stufe(-ring - 0.4, 1.2) * 0.5, (0.86, 0.74, 0.6))), h, 0.72 - 0.04 * ring


def rinde(l, n=9):
    """Long ridges side by side, each torn into plates of its own length."""
    y = V * n + 0.3 * l.feld(2, 5) + 0.12 * l.feld(7, 9)
    nr = np.floor(y).astype(int) % n
    zahl = l.z.integers(2, 5, n)[nr]
    # The tears run aslant from one furrow to the next.
    x = U * zahl + l.z.random(n)[nr] + 0.45 * (y % 1) * np.where(nr % 2, 1, -1) + 0.05 * l.feld(5, 9)
    furche = stufe(0.13 + 0.06 * l.feld(5, 9) - zacke(y), 0.22)
    riss = stufe(0.02 + 0.02 * l.feld(5, 5) - zacke(x), 0.06)
    tief = weich(np.maximum(furche, 0.7 * riss), 1.5)
    fein = l.feld(9, 70, 1)
    grund = l.z.uniform(-0.12, 0.12, (n, 5))[nr, np.floor(x).astype(int) % zahl]
    h = 12 * weich(1 - tief, 2) + 0.8 * fein
    c = 1.05 + grund * (1 - tief) - 0.6 * tief + 0.08 * fein + 0.07 * l.feld(3, 3)
    moos = stufe(l.feld(3, 4) + 0.5 * l.feld(17, 17) - 1.5, 0.9) * (1 - tief)
    return c[..., None] * ton((moos * 0.6, (0.75, 1.15, 0.6)), (tief, (0.9, 0.75, 0.62))), h, 0.9


def schnitt(l):
    a, b = U - 0.5, V - 0.5
    w = np.arctan2(b, a)
    r = np.hypot(a, b) * (1 + 0.04 * sin(3 * w + 1) + 0.025 * sin(7 * w))
    ring = sin(TAU * (r * 19 + 0.25 * l.feld(4, 4)))
    riss = np.zeros((N, N))
    for q, lang in zip(l.z.random(9) * TAU, l.z.uniform(0.16, 0.5, 9)):
        d = abs((w - q + np.pi) % TAU - np.pi + 0.1 * sin(r * 23 + q)) * r
        riss = np.maximum(riss, stufe(0.0045 - d, 0.004) * (r < lang) * stufe(r - 0.04, 0.05))
    saege = sin(TAU * (V * 41 + 0.3 * l.feld(3, 9))) + l.feld(20, 60)
    kern = exp(-((r / 0.2) ** 2))
    rand = stufe(np.hypot(a, b) - 0.455, 0.03)
    h = 0.55 * ring + 0.35 * saege - 6 * riss
    c = 1 + 0.15 * ring + 0.05 * saege - 0.66 * riss
    return c[..., None] * ton((kern * 0.7, (0.8, 0.66, 0.52)), (rand, (0.55, 0.42, 0.34))), h, 0.8


def dauben(l, n=4):
    c, h, r = holz(l, 14, 3)
    ort = V * n % 1
    rand = 0.5 - abs(ort - 0.5)
    spalt, kante = stufe(0.028 - rand, 0.03), stufe(0.09 - rand, 0.12)
    grund = np.array([0.88, 1.1, 0.97, 1.05])[np.floor(V * n).astype(int) % 4]
    c = c * (grund * (1 - 0.8 * spalt) * (1 + 0.12 * kante))[..., None]
    return c, h - 9 * ((ort - 0.5) * 2) ** 4 - 7 * spalt, r + 0.05 * spalt


def gewebe(l, n, m):
    x = U * n + 0.12 * l.feld(5, 40)
    y = V * m + 0.12 * l.feld(40, 5)
    ober = (np.floor(x) + np.floor(y)) % 2
    a, b = abs(sin(np.pi * x)), abs(sin(np.pi * y))
    kette = a**0.6 * (0.55 + 0.45 * ober * b)
    schuss = b**0.6 * (0.55 + 0.45 * (1 - ober) * a)
    return np.where(ober > 0, kette, schuss), ober


def leinen(l):
    h, ober = gewebe(l, 44, 44)
    dick = 0.5 * l.feld(3, 60) * ober + 0.5 * l.feld(60, 3) * (1 - ober)
    c = 0.72 + 0.34 * h + 0.07 * dick + 0.05 * l.feld(4, 4, 1)
    schmutz = stufe(l.feld(3, 3, 2) - 1.1, 2)
    return c[..., None] * ton((schmutz * 0.45, (0.84, 0.72, 0.55))), 1.9 * h + 0.5 * dick + 1.1 * l.feld(6, 5), 0.92


def woll(l):
    grat = sin(TAU * (U * 34 + V * 34)) * 0.5 + 0.5
    faden = abs(sin(np.pi * V * 68))
    filz = weich(l.z.normal(size=(N, N)), 1.1) * 3.2
    falte = l.feld(4, 3, 1)
    c = 0.86 + 0.1 * grat + 0.07 * faden + 0.055 * filz + 0.055 * falte
    return np.repeat(c[..., None], 3, 2), 0.65 * grat + 0.35 * faden + 0.6 * filz + 2.2 * falte, 0.95


def seil(l):
    # Three strands per turn around V, the lay runs with U.
    q = V * 3 + U * 6
    d = abs(q % 1 - 0.5) * 2
    rund = np.sqrt(np.clip(1 - d * d, 0, 1))
    faser = sin(TAU * (V * 21 - U * 20 + 0.35 * l.feld(12, 12)))
    haar = l.feld(60, 60)
    c = 0.45 + 0.6 * rund + 0.09 * faser + 0.05 * haar
    return c[..., None] * ton((1 - rund, (0.85, 0.7, 0.52))), 10 * rund + 0.9 * faser + 0.4 * haar, 0.93


def geflecht(l):
    # Withies along U over upright stakes, eight courses and eight stakes.
    y = V * 10 + 0.10 * l.feld(8, 10)
    reihe = np.floor(y).astype(int) % 10
    d = (y % 1 - 0.5) * 2
    rute = np.sqrt(np.clip(1 - (d * 1.06) ** 2, 0, 1))
    welle = cos(TAU * U * 4 + np.pi * (reihe % 2))
    vorn = 0.5 + 0.5 * welle
    pfahl = np.exp(-(((zacke(U * 8)) / 0.13) ** 4))
    faser = l.feld(9, 110)
    hoch = rute * (0.4 + 0.6 * vorn)
    hoehe = np.maximum(hoch, 0.42 * pfahl * (vorn < 0.45))
    grund = np.array([0.94, 1.08, 0.86, 1.02, 1.12, 0.9, 1.05, 0.83, 1, 1.1])[reihe]
    c = (0.12 + 0.95 * hoehe) * grund + 0.05 * faser
    return c[..., None] * ton((1 - hoehe, (0.8, 0.62, 0.45))), 15 * hoehe + 0.6 * faser, 0.78


def eisen(l):
    delle = l.flecken(130, 0.045, 0.045)
    delle = delle / delle.max()
    zunder = l.feld(9, 9, 3)
    rost = stufe(l.feld(4, 4, 3) - 1.2, 1.2)
    h = -9 * delle + 0.5 * zunder
    c = 0.86 + 0.5 * delle + 0.06 * zunder
    return c[..., None] * ton((rost * 0.8, (1.35, 0.78, 0.5))), h, 0.42 + 0.06 * zunder + 0.34 * rost


def stahl(l):
    schliff = l.feld(3, 190) * 0.6 + l.feld(2, 90) * 0.4
    delle = l.feld(9, 7)
    kratzer = stufe(l.feld(2, 150) - 2.4, 0.4)
    c = 0.96 + 0.05 * schliff + 0.03 * delle - 0.16 * kratzer
    return np.repeat(c[..., None], 3, 2), 0.35 * schliff + 0.8 * delle - kratzer, 0.27 + 0.03 * schliff + 0.12 * stufe(l.feld(4, 4, 2) - 1, 1)


def kohl(l):
    # Midrib along U at V=0.5, side ribs sweep to the edge.
    v = (V - 0.5) * 2
    s = abs(v)
    rippe = exp(-((v / (0.10 * (1.15 - U))) ** 2))
    ader = np.zeros((N, N))
    for i, k in enumerate((0, 0.5)):
        q = (U * 6 + k - 2.6 * s**1.35) * 1.0 + 0.09 * l.feld(5, 5) + (v > 0) * 0.37
        breite = 0.10 * (1.1 - 0.75 * s) * (1 - 0.45 * i)
        ader = np.maximum(ader, (1 - 0.4 * i) * exp(-((zacke(q) / breite) ** 2)))
    netz = exp(-((abs(l.feld(13, 13)) / 0.13) ** 2)) * 0.32
    adern = np.maximum(np.maximum(rippe, ader), netz * (1 - rippe))
    blase = l.feld(10, 10)
    h = 5.5 * np.maximum(rippe, ader * 0.8) + 2.0 * netz + 2.6 * blase
    c = 0.84 + 0.07 * blase + 0.06 * l.feld(30, 30)
    wachs = stufe(l.feld(3, 3, 2) - 0.6, 2)
    return (
        c[..., None] * ton((adern * 0.85, (1.75, 1.42, 1.9)), (stufe(s - 0.8, 0.5) * 0.4, (1.15, 1.1, 0.7)), (wachs * 0.35, (1.12, 1.08, 1.7))),
        h,
        0.55 + 0.1 * wachs,
    )


def kruste(l):
    braun = l.feld(3, 3, 3)
    blase = l.flecken(260, 0.016, 0.016)
    riss = exp(-((abs(l.feld(6, 6, 1)) / 0.05) ** 2)) * stufe(l.feld(3, 3) - 0.2, 0.8)
    mehl = stufe(l.feld(5, 5, 3) - 1.0, 1.0)
    c = 1 - 0.13 * braun + 0.07 * blase + 0.05 * l.feld(60, 60)
    h = 3.2 * blase - 4 * riss + 0.9 * l.feld(24, 24, 1)
    return c[..., None] * ton((stufe(braun - 0.7, 1.6) * 0.75, (0.66, 0.48, 0.36)), (riss * 0.6, (1.2, 1.25, 1.35)), (mehl * 0.5, (1.35, 1.65, 2.5))), h, 0.68 + 0.18 * mehl


def vlies(l):
    # Curls of wool laid over one another, each drawn as a shaded hook.
    bild = Image.new("F", (N, N), 70.0)
    stift = ImageDraw.Draw(bild)
    zahl = 1500
    for i, (x, y, r, q, w) in enumerate(l.z.random((zahl, 5))):
        r, q = 9 + 13 * r, q * TAU
        t = np.linspace(0, 1, 9)
        k = r * (1 - 0.72 * t)
        winkel = q + (5.2 if w < 0.5 else -5.2) * t
        weg = np.stack([x * N + k * cos(winkel), y * N + k * sin(winkel)], 1)
        grund = 95 + 60 * i / zahl + 26 * w
        for dick, hell in ((11, -42), (7, 0), (3, 22)):
            for a in (-N, 0, N):
                for b in (-N, 0, N):
                    q0 = weg + (a, b)
                    if q0.max(0).min() > -30 and q0.min(0).max() < N + 30:
                        stift.line([tuple(p) for p in q0], fill=grund + hell, width=dick, joint="curve")
    h = weich(np.asarray(bild, dtype=float), 1.5) / 128
    haar = l.feld(70, 70)
    klumpen = l.feld(5, 5)
    c = 0.62 + 0.36 * h + 0.02 * haar + 0.03 * klumpen
    return c[..., None] * ton((stufe(0.95 - h, 0.7) * 0.6, (0.88, 0.78, 0.62))), 11 * h + 2.5 * klumpen + 0.3 * haar, 0.97


def schuppen(l):
    # Overlapping scales point towards the tail at U=1.
    n, m = 16, 12
    tiefe = np.full((N, N), -1.0)
    wert = np.zeros((N, N))
    for lage in range(3, -1, -1):
        r = np.floor(U * n) + lage - 1
        for s in (0, 1):
            y = V * m + 0.5 * (r % 2)
            z = np.floor(y) + s * 0
            dx, dy = U * n - r + 0.1, (y - z - 0.5) * 2
            d = np.hypot(dx * 0.62, dy * 0.94)
            innen = d < 1
            frei = innen & (tiefe < 0)
            tiefe[frei] = d[frei]
            wert[frei] = ((r * 7 + z * 13) % 11)[frei] / 11
    rand = stufe(tiefe - 0.86, 0.2)
    c = 0.9 + 0.14 * (wert - 0.5) + 0.3 * stufe(tiefe - 0.45, 0.5) - 0.55 * rand
    return c[..., None] * ton((stufe(l.feld(3, 3, 1) - 0.6, 1.5) * 0.4, (0.8, 1.0, 1.25))), 5 * (1 - tiefe) - 2 * rand, 0.36 + 0.2 * rand


def stein(l):
    grob = l.feld(5, 5, 3)
    schlag = np.zeros((N, N))
    for x, y, t, q in l.z.random((210, 4)):
        w = 0.9 + 0.35 * (q - 0.5)
        u, v = (U - x + 0.5) % 1 - 0.5, (V - y + 0.5) % 1 - 0.5
        a, b = u * cos(w) + v * sin(w), -u * sin(w) + v * cos(w)
        schlag = np.maximum(schlag, (0.5 + 0.5 * t) * exp(-((a / 0.05) ** 4) - (b / 0.008) ** 2))
    pore = l.flecken(150, 0.008, 0.008)
    h = -4.5 * schlag + 1.7 * grob - 3 * pore
    c = 0.95 + 0.07 * grob + 0.24 * schlag - 0.3 * pore + 0.05 * l.feld(90, 90)
    flechte = stufe(l.feld(4, 4, 3) - 1.7, 0.7)
    return c[..., None] * ton((stufe(l.feld(2, 3) - 0.3, 2) * 0.4, (1.05, 0.95, 0.8)), (flechte * 0.6, (1.15, 1.12, 0.75))), h, 0.86


def kohle(l):
    schicht = sin(TAU * (V * 13 + 0.35 * l.feld(3, 3, 1)))
    bruch = l.feld(9, 14, 2)
    glanz = stufe(l.feld(5, 9, 1) - 0.5, 0.5)
    h = 1.8 * schicht + 2.8 * np.round(bruch * 1.4)
    c = 0.8 + 0.12 * schicht + 0.12 * bruch + 0.75 * glanz
    return c[..., None] * ton((glanz * 0.5, (0.95, 1.0, 1.15))), weich(h, 1), 0.72 - 0.42 * glanz


def stroh(l):
    y = V + 0.010 * l.feld(3, 7) + 0.003 * l.feld(8, 23)
    q = y * 30 + 0.2 * l.feld(3, 30)
    d = (q % 1 - 0.5) * 2
    halm = np.sqrt(np.clip(1 - d * d, 0, 1))
    nr = np.floor(q).astype(int) % 30
    grund = l.z.uniform(0.78, 1.2, 30)[nr]
    knoten = exp(-((zacke(U * 2 + l.z.random(30)[nr]) / 0.012) ** 2))
    c = (0.3 + 0.75 * halm) * grund - 0.2 * knoten + 0.05 * l.feld(5, 120)
    return c[..., None] * ton((1 - halm, (0.85, 0.68, 0.45))), 9 * halm + 2 * knoten, 0.7


def aehre(l):
    # Two plaited rows of kernels, tips along U.
    q, r = U * 8, V * 4
    zeile = np.floor(r) % 2
    x = (q + 0.5 * zeile) % 1
    y = (r % 1 - 0.5) * 2
    schraeg = x - 0.28 * y * (1 - 2 * zeile)
    d = np.hypot((schraeg % 1 - 0.5) * 2.0, y * 0.95)
    korn = np.sqrt(np.clip(1 - d * d, 0, 1))
    rille = exp(-((y / 0.12) ** 2)) * korn
    c = 0.4 + 0.72 * korn - 0.12 * rille + 0.06 * l.feld(20, 60)
    return c[..., None] * ton((1 - korn, (0.8, 0.6, 0.36))), 11 * korn - 1.5 * rille, 0.62


def leder(l):
    d1, d2 = np.full((N, N), 9.0), np.full((N, N), 9.0)
    for x, y in l.z.random((620, 2)):
        d = np.hypot((U - x + 0.5) % 1 - 0.5, (V - y + 0.5) % 1 - 0.5)
        d2 = np.minimum(d2, np.maximum(d, d1))
        d1 = np.minimum(d1, d)
    korn = stufe((d2 - d1) * 28 - 0.25, 0.8)
    knick = exp(-((abs(l.feld(5, 5, 2)) / 0.05) ** 2))
    abrieb = stufe(l.feld(3, 3, 2) - 0.6, 2)
    c = 0.8 + 0.2 * korn - 0.16 * knick + 0.07 * l.feld(4, 4, 1)
    return c[..., None] * ton((abrieb * 0.5, (1.4, 1.32, 1.2))), 1.7 * korn - 2.2 * knick, 0.58 + 0.1 * abrieb


def erde(l):
    krume = l.feld(11, 11, 3)
    klumpen = l.flecken(140, 0.03, 0.03, True)
    faser = stufe(l.feld(12, 90) - 2.3, 0.5)
    c = 0.88 + 0.13 * krume + 0.16 * klumpen
    return c[..., None] * ton((faser * 0.7, (1.7, 1.55, 1.2))), 4 * krume + 5 * klumpen, 0.96


def glatt(l):
    wolke = l.feld(3, 3, 2)
    drehrille = sin(TAU * (V * 21 + 0.12 * l.feld(3, 4)))
    punkt = l.flecken(110, 0.006, 0.006)
    c = 1 + 0.05 * wolke + 0.025 * drehrille - 0.22 * punkt
    return np.repeat(c[..., None], 3, 2), 0.7 * drehrille + 0.8 * wolke - punkt, 0.44 + 0.05 * wolke


def halb(a):
    return (a[::2, ::2] + a[1::2, ::2] + a[::2, 1::2] + a[1::2, 1::2]) / 4


def malen(ziel):
    farben, normalen = [], []
    for i, name in enumerate(LAGEN):
        c, h, r = globals()[name](Los(4711 + 13 * i))
        c = halb(np.clip(c, 0.02, 9))
        c = np.clip(c / c.mean((0, 1)) * 0.5, 0, 1)
        farben.append(np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055))
        h = halb(weich(h, 0.9))
        # A slope of one height unit per pixel leans 45 degrees at a depth of six.
        dx, dy = [(np.roll(h, -1, a) - np.roll(h, 1, a)) / 2 / 6 for a in (1, 0)]
        n = np.stack([-dx, dy, np.ones_like(dx)], 2)
        n /= np.linalg.norm(n, axis=2, keepdims=True)
        n[..., 2] = halb(np.broadcast_to(np.clip(r, 0.05, 1), (N, N))) * 2 - 1
        normalen.append(n * 0.5 + 0.5)
    for name, bilder in (("ding", farben), ("ding_n", normalen)):
        Image.fromarray(np.uint8(np.concatenate(bilder) * 255 + 0.5)).save(ziel / (name + ".png"), optimize=True)


if __name__ == "__main__":
    malen(Path(__file__).resolve().parent.parent / "godot" / "stoffe")
