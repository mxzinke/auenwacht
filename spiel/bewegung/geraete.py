"""Equipment in metres, origin at the grip."""

from math import cos, sin, tau

import numpy as np

from glb import Datei

HOLZ = (154, 93, 43)
HELL = (213, 158, 89)
RINDE = (100, 60, 37)
EISEN = (91, 101, 110)
STAHL = (186, 196, 201)
SEIL = (193, 149, 91)
X, Y, Z = np.eye(3)
LOECHER = (-0.038, -0.019, 0, 0.019, 0.123, 0.143, 0.167)


class Werk:
    def __init__(self, datei, name):
        self.datei, self.name = datei, name
        self.p, self.n, self.c, self.i = [], [], [], []

    def flaeche(self, punkte, farbe, licht=1):
        p = np.array(punkte)
        n = np.cross(p[1] - p[0], p[2] - p[0])
        n /= max(np.linalg.norm(n), 1e-10)
        k = len(self.p)
        self.p.extend(p)
        self.n.extend([n] * len(p))
        self.c.extend([np.minimum(1, (np.array(farbe) / 255) ** 2.2 * licht)] * len(p))
        for i in range(2, len(p)):
            self.i.extend([k, k + i - 1, k + i])

    def stab(self, a, b, r, farbe, ende=None, n=12, schnitt=None):
        a, b = np.array(a), np.array(b)
        w = (b - a) / np.linalg.norm(b - a)
        u = np.cross(w, Y if abs(w[1]) < 0.9 else Z)
        u /= np.linalg.norm(u)
        v = np.cross(w, u)
        ring = np.array([u * cos(tau * i / n) + v * sin(tau * i / n) for i in range(n)])
        unten, oben = a + ring * r, b + ring * (r if ende is None else ende)
        for i in range(n):
            self.flaeche([unten[i - 1], unten[i], oben[i], oben[i - 1]], farbe, 1 + 0.12 * sin(i * 7.9))
        if schnitt is not False:
            self.flaeche(unten[::-1], schnitt or farbe)
            self.flaeche(oben, schnitt or farbe)

    def brett(self, mitte, mass, farbe):
        a, b = np.array(mitte) - np.array(mass) / 2, np.array(mitte) + np.array(mass) / 2
        for i in range(3):
            u, v = np.roll(np.diag(b - a), -i, axis=0)[1:]
            self.flaeche([a, a + v, a + u + v, a + u], farbe)
            self.flaeche([b, b - u, b - u - v, b - v], farbe)

    def rund(self, mitte, mass, farbe, n=12):
        def punkt(i, j):
            a, b = tau * i / n, tau * (j / 12 - 0.25)
            return np.array(mitte) + mass * np.array([cos(a) * cos(b), sin(b), sin(a) * cos(b)])

        for i in range(n):
            for j in range(6):
                p = [punkt(i, j), punkt(i, j + 1), punkt(i + 1, j + 1), punkt(i + 1, j)]
                self.flaeche(
                    p[:3] if j == 0 else [p[0], p[1], p[3]] if j == 5 else p, farbe, 1 + 0.1 * sin(i * 5 + j)
                )

    def fertig(self):
        mesh = self.datei.netz(self.name, 0, np.array(self.i), POSITION=self.p, NORMAL=self.n, COLOR_0=self.c)
        self.datei.knoten(self.name, True, mesh=mesh)


def fisch(w, p):
    w.rund(p, [0.155, 0.054, 0.04], (111, 152, 146))
    w.rund(p - 0.019 * Y, [0.13, 0.04, 0.036], (199, 195, 152))
    for s in [-1, 1]:
        w.rund(p + 0.102 * X + 0.01 * Y + s * 0.029 * Z, [0.009] * 3, (28, 33, 28), 6)
        w.flaeche([p - 0.12 * X, p - 0.204 * X + s * 0.06 * Y, p - 0.18 * X], (147, 88, 49))


def geraete():
    d = Datei()
    d.d["materials"].append(
        dict(
            name="Handwerk",
            doubleSided=True,
            pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=0.85),
        )
    )
    for name in [
        "axt",
        "hammer",
        "spaten",
        "hacke",
        "angel",
        "saege",
        "stamm",
        "brett",
        "brennholz",
        "fisch",
        "korb",
        "korb_fisch",
        "schuessel",
        "kohl",
    ]:
        w = Werk(d, name)
        if name in ("axt", "hammer"):
            h = 0.68 if name == "axt" else 0.31
            w.stab(-0.11 * Y, h * Y, 0.021, HOLZ, 0.016)
            w.stab(-0.11 * Y, -0.08 * Y, 0.024, RINDE)
            w.brett(h * Y, [0.056, 0.077, 0.131], EISEN)
            if name == "axt":
                for z, z2, t, t2, r, r2, c in [
                    (0.05, 0.166, 0.027, 0.008, 0.04, 0.094, EISEN),
                    (0.166, 0.184, 0.008, 0.002, 0.094, 0.1, STAHL),
                ]:
                    a = [
                        h * Y + z * Z + t * x * X + r * y * Y for x, y in [(1, 1), (-1, 1), (-1, -1), (1, -1)]
                    ]
                    b = [
                        h * Y + z2 * Z + t2 * x * X + r2 * y * Y
                        for x, y in [(1, 1), (-1, 1), (-1, -1), (1, -1)]
                    ]
                    for i in range(4):
                        w.flaeche([a[i - 1], a[i], b[i], b[i - 1]], c)
                    w.flaeche(b, c)
            else:
                w.stab(h * Y + 0.05 * Z, h * Y + 0.093 * Z, 0.03, STAHL)
        elif name in ("spaten", "hacke"):
            w.stab(-0.07 * Y, 1.08 * Y, 0.018, HOLZ)
            if name == "spaten":
                w.brett(1.16 * Y, [0.194, 0.26, 0.018], EISEN)
                w.brett(1.29 * Y, [0.19, 0.02, 0.014], STAHL)
                w.stab(Y, 1.14 * Y, 0.025, EISEN, 0.014)
            else:
                w.brett(1.05 * Y + 0.074 * Z, [0.15, 0.023, 0.20], EISEN)
        elif name == "angel":
            for i in range(12):

                def rut(t):
                    return t * Y * 0.168 + t * t * Z * 0.002

                w.stab(rut(i - 1), rut(i), 0.016 - i * 0.001, HOLZ, 0.015 - i * 0.001, 8)
                if i % 3 == 0:
                    w.stab(rut(i), rut(i) + 0.026 * Y, 0.018 - i * 0.001, SEIL)
            w.stab(0.07 * Y + 0.044 * Z - 0.02 * X, 0.07 * Y + 0.044 * Z + 0.02 * X, 0.045, EISEN)
        elif name == "saege":
            w.stab(-0.1 * Y, 0.12 * Y, 0.024, HOLZ)
            w.stab(0.73 * Z - 0.1 * Y, 0.73 * Z + 0.12 * Y, 0.02, HOLZ)
            w.stab(0.1 * Y, 0.73 * Z + 0.1 * Y, 0.02, HELL)
            w.brett(0.365 * Z - 0.07 * Y, [0.006, 0.046, 0.73], STAHL)
            for i in range(36):
                a = 0.02 * i * Z - 0.092 * Y
                w.flaeche([a, a + 0.02 * Z, a + 0.015 * Z - 0.012 * Y], EISEN)
        elif name == "stamm":
            p = -0.015 * X - 0.118 * Y - 0.29 * Z
            w.stab(p - 1.2 * Z, p + 1.2 * Z, 0.131, RINDE, 0.119, 24, HELL)
            for i in range(38):
                r = X * cos(i * 2.4) + Y * sin(i * 2.4)
                w.stab(
                    p + 0.126 * r - 1.196 * Z,
                    p + 0.114 * r + 1.196 * Z,
                    0.008 + 0.005 * (i % 3),
                    RINDE if i % 2 else (126, 78, 46),
                    n=6,
                )
            for s in [-1, 1]:
                for i in range(5):
                    a = p + s * Z * (1.2 + i * 0.0006)
                    w.stab(
                        a, a + s * Z * 0.0006, 0.116 - i * 0.022, HELL if i % 2 == 0 else (193, 134, 70), n=24
                    )
        elif name in ("brett", "brennholz"):
            for i in range(3):
                p = 0.18 * X + (i - 1) * 0.056 * Y
                if name == "brett":
                    w.brett(p, [1.34, 0.052, 0.17], HELL if i != 1 else HOLZ)
                else:
                    for s in (-1, 1):
                        a = p + 0.044 * s * Z
                        w.stab(
                            a - X * (0.28 + i * 0.016),
                            a + X * (0.312 - i * 0.025),
                            0.044,
                            RINDE if s == 1 else HOLZ,
                            n=8,
                            schnitt=HELL,
                        )
            for x in [0.07, 0.29]:
                for s in (-1, 1):
                    w.brett([x, 0, s * 0.09], [0.019, 0.201, 0.01], SEIL)
                    w.brett([x, s * 0.1, 0], [0.019, 0.01, 0.186], SEIL)
        elif name == "fisch":
            fisch(w, 0.09 * X)
        elif name == "kohl":
            for i in range(8):
                w.rund(
                    0.11 * X + 0.057 * (X * cos(i * 2.4) + Z * sin(i * 2.4)),
                    [0.083, 0.113, 0.082],
                    (90 + i * 6, 130 + i * 5, 54),
                )
            w.rund(0.11 * X + 0.056 * Y, [0.094, 0.083, 0.094], (162, 186, 86))
        else:
            korb = name.startswith("korb")
            r = 0.18 if korb else 0.107
            p = r * X
            for i in range(11):
                y = p + (i - 7) * r * 0.091 * Y
                w.stab(
                    y,
                    y + 0.092 * r * Y,
                    r * (0.75 + i * 0.025),
                    HELL if i % 2 else HOLZ,
                    r * (0.761 + i * 0.025),
                    24,
                    False,
                )
            w.stab(p - 0.63 * r * Y, p - 0.59 * r * Y, 0.75 * r, HOLZ)
            if korb:
                for i in range(22):
                    v = X * cos(tau * i / 22) + Z * sin(tau * i / 22)
                    w.stab(p - 0.11 * Y + 0.135 * v, p + 0.064 * Y + r * v, 0.007, SEIL, n=6)
            if name == "korb_fisch":
                for i in range(3):
                    fisch(w, p + Y * (0.052 + 0.02 * (i % 2)) + Z * (i - 1) * 0.062)
            if not korb:
                w.rund(p + 0.018 * Y, [0.096, 0.013, 0.096], (199, 147, 55))
        w.fertig()
    for name in ZUSATZ:
        w = Werk(d, name)
        ausruestung(w)
        w.fertig()
        if name == "glut":
            d.d["materials"].append(
                dict(
                    name="Glut",
                    emissiveFactor=[0.93, 0.178, 0.018],
                    pbrMetallicRoughness=dict(metallicFactor=0.15, roughnessFactor=0.63),
                )
            )
            d.d["meshes"][-1]["primitives"][0]["material"] = 1
    d.schreiben("geraete.glb")


MESSING = (197, 139, 58)
ZUSATZ = {
    "futtertrog":"Mitte am Boden, längs X. Schweine bei X ±0,46 m.",
    "napf":"Mitte am Boden, Hundefutter",
    "fischrest":"Mitte am Boden, Futter für die Katze",
    "bahre": "Ursprung auf dem Tuch. +Z zu den Füßen. Holme X ±0,35, Y 0, Hände Z ±1,15.",
    "laute": "Am Brustbein, Korpus hinter der rechten Hüfte",
    "badertasche": "Am Becken, auf der linken Hüfte",
    "pilgerstab": "Am Brustbein, diagonal auf dem Rücken",
    "saegestamm": "+X quer auf den Böcken",
    "scheit_links": "+Y stehend, Schnitt bei X=0",
    "scheit_rechts": "+Y stehend, Schnitt bei X=0",
    "garbe": "+Y Ähren, Ursprung in der Faust",
    "kraut": "-Y Wurzeln, Ursprung am Stängel",
    "erde": "+Y längs auf Spatenblatt",
    "saat": "Streuung in X und Z",
    "glut": "-X ab Backen der Zange",
    "knoten": "Griff am Führstrick",
    "strick": "+Y ein Meter vom Anfang zum Ende",
    "schere": "+Y Schneide, Gelenk bei +94 mm",
    "scherenblatt": "+Y bewegliche Schneide",
    "vlies": "Wolle in der Hand",
    "kinderkrug": "+X kleines Gefäß, +Y Öffnung",
    "tragbrett": "+Z längs, Oberseite am Griff",
    "tragbretter": "+Z längs, zwei Bretter unter dem Griff",
    "schild_alt": "+Z Außenseite, gleicher Griff wie schild",
    "laterne": "Ring oben, Licht bei (0,-0.28,0)",
    "koecher": "+Y Öffnung",
    "horn": "+Y weiter Trichter, -Y Mundstück",
    "floete": "+Y Mundstück, zweiter Griff bei +0,151 m",
    "apfel": "+Y Stiel",
    "laib": "+Y Kruste, Unterseite auf der Hand",
    "ball_rot": "Mittelpunkt",
    "ball_blau": "Mittelpunkt",
    "ball_gelb": "Mittelpunkt",
    "sack": "Knoten am Griff, -Z zum Bauch",
    "wasserjoch": "+X quer, zweiter Griff bei +0,62 m",
    "haengeeimer": "Drehpunkt am Joch, -Y Seil",
    "schindel": "Griff am rechten Rand, +Z zum First, +Y Oberseite",
    "schindelbund": "Quer über der rechten Schulter, +Y Oberseite",
    "beutel": "Gürteltasche, +Y Öffnung",
    "bogen": "+Y Wurfarm, Sehnenkerben (0, ±0.67, -0.193)",
    "pfeil": "+Z Spitze, Ursprung an der Nocke",
    "krug": "+X Gefäß, +Y Öffnung",
    "saattuch": "-X Mitte, +Y Öffnung",
    "sichel": "+Y Stiel, +X Schneide",
    "besen": "+Y Stiel, -Y Reisig, zweiter Griff bei +0,233 m",
    "muenze": "+Z Übergabe",
    "joch": "+X quer, Auflage an der Halswurzel",
    "schwert": "+Y Spitze, Schneiden ±X",
    "schild": "+Z Außenseite, +Y oben",
    "keule": "+Y Kopf",
    "spiess": "+Y Spitze",
    "schmiedehammer": "+Y Stiel, +Z Bahn",
    "zange": "+Z Backen",
    "nudelholz": "+X zweiter Griff bei 0,396 m",
    "eimer": "-Y Gefäß, Griff in X",
}


def ausruestung(w):
    name = w.name
    if name=="futtertrog":
        for s in (-1,1):
            w.brett(.183*Z*s+.075*Y,[1.84,.166,.035],HOLZ)
            w.brett(.936*X*s+.086*Y,[.055,.186,.43],RINDE)
            w.brett(.634*X*s+.018*Y,[.082,.041,.488],RINDE)
        w.brett(.067*Y,[1.831,.108,.352],(172,121,54))
        for i in range(-9,10):
            w.rund(.093*i*X+.118*Y+.08*sin(i*7.9)*Z,[.047,.018,.032],HELL,5)
    elif name=="napf":
        w.stab(-.009*Y,.062*Y,.098,RINDE,.14,n=16)
        w.stab(.062*Y,.065*Y,.121,(174,96,59),.125,n=16)
        for i in (-1,1):
            w.rund(.045*X*i+.063*Y,[.046,.012,.03],(218,161,96),6)
    elif name=="fischrest":
        w.rund(.021*Y,[.086,.027,.035],(152,176,160),8)
        for s in (-1,1):
            w.stab(-.054*X+.024*Y,-.12*X+.015*Y+.04*s*Z,.014,(179,111,71),.003,6)
            w.rund(.052*X+.037*Y+.013*s*Z,[.008]*3,(50,39,23),6)
    elif name == "bahre":
        w.brett(-0.018 * Y, [0.675, 0.036, 1.924], (171, 141, 96))
        for i in range(-2, 3):
            p = -Z * (0.72 + 0.072 * i) + 0.021 * Y
            w.stab(p - 0.224 * X, p + 0.224 * X, 0.041, (206, 184, 147), n=10)
        for s in [-1, 1]:
            x = 0.35 * s * X
            w.stab(x - 1.322 * Z, x + 1.322 * Z, 0.026, HOLZ, n=10, schnitt=HELL)
            for i in range(-4, 5):
                p = x + i * 0.218 * Z
                w.stab(p - 0.054 * Z, p + 0.054 * Z, 0.031, (185, 157, 112), n=10)
            for q in (-1, 1):
                p = x + q * 1.15 * Z
                w.stab(p - 0.106 * Z, p + 0.106 * Z, 0.028, RINDE, n=10)
                w.stab(p - 0.102 * Z, p - 0.09 * Z, 0.03, MESSING)
                w.stab(p + 0.09 * Z, p + 0.102 * Z, 0.03, MESSING)
            w.stab(-0.361 * X - 0.044 * Y + s * 0.85 * Z, 0.361 * X - 0.044 * Y + s * 0.85 * Z, 0.025, HOLZ)
            w.brett(0.314 * s * X + 0.001 * Y, [0.009, 0.003, 1.91], (119, 62, 34))
        for i in range(-3, 4):
            w.brett(0.274 * i * Z - 0.042 * Y, [0.675, 0.024, 0.094], RINDE)
    elif name == "schild_alt":
        w.stab(-0.107 * Y, 0.107 * Y, 0.019, RINDE)
        for s in (-1, 1):
            w.stab(s * 0.102 * Y, s * 0.102 * Y + 0.072 * Z, 0.017, EISEN)
        w.stab(0.064 * Z, 0.096 * Z, 0.292, (73, 48, 31), n=32)
        for i in range(-4, 5):
            for j in range(4):
                x = (i - 0.5 + 0.25 * j) * 0.063
                a, b = (np.array([v, 0, 0.115]) for v in [x, x + 0.01575])
                h, k = (np.sqrt(0.287**2 - v[0] ** 2) for v in [a, b])
                c = [(112, 73, 43), (149, 101, 59), (127, 84, 48)][i % 3]
                w.flaeche([a - h * Y, b - k * Y, b + k * Y, a + h * Y], c)
        for s in (-1, 1):
            w.brett(0.111 * Z + s * 0.14 * Y, [0.48, 0.038, 0.012], RINDE)
            for x in [-0.205, -0.102, 0.067, 0.202]:
                p = 0.115 * Z + s * 0.14 * Y + x * X
                w.stab(p, p + 0.008 * Z, 0.011, EISEN, n=6)
        for x, y in [(0.158, -0.039), (-0.088, 0.207)]:
            p = x * X + y * Y + 0.112 * Z
            w.brett(p, [0.144, 0.059, 0.011], (88, 74, 57))
            for s in (-1, 1):
                q = p + s * 0.052 * X
                w.stab(q, q + 0.012 * Z, 0.009, RINDE, n=7)
        w.stab(0.103 * Z, 0.158 * Z, 0.077, (76, 69, 60), 0.055)
        w.stab(0.158 * Z, 0.173 * Z, 0.055, (102, 88, 70), 0.022)
    elif name == "laterne":
        for i in range(20):

            def ring(q):
                return 0.072 * (sin(q) * X + (cos(q) - 1) * Y)

            w.stab(ring(tau * i / 20), ring(tau * (i + 1) / 20), 0.009, EISEN, n=6)
        for h in [0.18, 0.391]:
            w.stab(-h * Y, -(h + 0.02) * Y, 0.108, RINDE, n=6)
        w.stab(-0.18 * Y, -0.135 * Y, 0.112, (93, 64, 41), 0.03, 6)
        w.stab(-0.186 * Y, -0.392 * Y, 0.088, (255, 199, 92), n=6)
        for i in range(6):
            p = 0.095 * (cos(tau * i / 6) * X + sin(tau * i / 6) * Z)
            w.stab(p - 0.185 * Y, p - 0.395 * Y, 0.011, RINDE, n=6)
            w.stab(p - 0.298 * Y, p - 0.281 * Y, 0.014, MESSING, n=6)
    elif name == "koecher":
        w.stab(-0.29 * Y, 0.207 * Y, 0.058, RINDE, 0.09)
        for h, r in [(-0.27, 0.064), (0.156, 0.093), (0.199, 0.096)]:
            w.stab(h * Y, (h + 0.016) * Y, r, HELL)
        for i in range(7):
            p = 0.056 * (cos(i * 2.39) * X + sin(i * 2.39) * Z)
            q = p * 1.54 + (0.374 + 0.023 * cos(i * 4)) * Y
            w.stab(p + 0.19 * Y, q, 0.007, HELL, n=6)
            for v in [X, -X, Z]:
                w.flaeche(
                    [q - 0.096 * Y, q - 0.076 * Y + 0.016 * v, q - 0.009 * Y + 0.016 * v, q], (163, 58, 34)
                )
    elif name == "horn":
        for i in range(16):

            def ort(u):
                return 0.34 * (sin(u) * Y + (1 - cos(u)) * Z)

            a = i / 16
            b = (i + 1) / 16
            w.stab(
                ort(1.43 * a - 0.55),
                ort(1.43 * b - 0.55),
                0.016 + 0.063 * a * a,
                MESSING if i in (0, 10, 15) else (194, 155, 99),
                0.016 + 0.063 * b * b,
                n=14,
            )
        w.stab(ort(0.88), ort(0.885), 0.069, (63, 38, 21))
    elif name == "floete":
        w.stab(-0.112 * Y, 0.321 * Y, 0.016, HOLZ, 0.023)
        for h in [-0.108, 0.085, 0.299]:
            w.stab(h * Y, (h + 0.016) * Y, 0.023, MESSING)
        for h in LOECHER:
            p = h * Y
            w.stab(p, p + 0.022 * Z, 0.005, (56, 36, 23), n=7)
        w.stab(0.319 * Y, 0.344 * Y, 0.026, HELL, 0.009)
    elif name == "laib":
        w.rund(0.051 * Y, [0.112, 0.055, 0.076], (189, 102, 37))
        for i in [-1, 0, 1]:
            p = 0.047 * i * X + (0.102 - 0.005 * abs(i)) * Y
            w.stab(p - 0.015 * X - 0.026 * Z, p + 0.015 * X + 0.026 * Z, 0.005, (246, 185, 88), n=6)
    elif name == "apfel":
        w.rund(0.051 * Y, [0.054, 0.05, 0.052], (180, 51, 26))
        w.stab(0.09 * Y, 0.117 * Y + 0.007 * X, 0.004, RINDE)
        w.flaeche(
            [0.1 * Y, 0.126 * Y - 0.017 * X, 0.137 * Y - 0.048 * X, 0.103 * Y - 0.024 * X], (73, 107, 39)
        )
    elif name.startswith("ball_"):
        w.rund(
            np.zeros(3),
            [0.055] * 3,
            {"ball_rot": (189, 49, 32), "ball_blau": (40, 102, 148), "ball_gelb": (217, 150, 39)}[name],
            10,
        )
        w.stab(-0.006 * Y, 0.006 * Y, 0.055, HELL, n=14)
    elif name == "laute":
        bauch = -0.108 * X - 0.044 * Y - 0.222 * Z
        w.rund(bauch, [0.164, 0.202, 0.084], RINDE)
        w.rund(bauch - 0.064 * Z, [0.148, 0.188, 0.024], HELL)
        w.stab(bauch - 0.085 * Z, bauch - 0.09 * Z, 0.044, (48, 30, 22), n=18)
        hals = np.array([0.389, 0.622, 0.045])
        w.stab(bauch + 0.19 * hals, bauch + hals, 0.043, HOLZ, 0.023, 8)
        w.stab(bauch + hals, bauch + hals + 0.076 * Y - 0.089 * Z, 0.031, RINDE)
        for i in range(-2, 3):
            p = bauch + i * 0.007 * X
            w.stab(p - 0.094 * Z - 0.114 * Y, p + hals - 0.026 * Z, 0.0018, SEIL, n=4)
            w.stab(
                p + hals + (i + 2) * 0.014 * (Y - Z) - 0.052 * X,
                p + hals + (i + 2) * 0.014 * (Y - Z) + 0.052 * X,
                0.005,
                HELL,
                n=5,
            )
    elif name == "badertasche":
        tasche = 0.185 * X - 0.108 * Y - 0.107 * Z
        w.rund(tasche, [0.086, 0.118, 0.165], RINDE)
        w.brett(tasche + 0.053 * Y, [0.162, 0.109, 0.311], HOLZ)
        for z in (-0.089, 0.089):
            p = tasche + 0.085 * X + z * Z
            w.brett(p, [0.021, 0.18, 0.029], RINDE)
            w.brett(p + 0.008 * X, [0.024, 0.033, 0.036], MESSING)
            w.stab(tasche + 0.032 * Y + z * Z, 0.137 * X + 0.04 * Y + z * Z, 0.021, RINDE)
        w.stab(tasche + 0.09 * Y, tasche + 0.169 * Y, 0.026, (95, 146, 139), 0.017)
        w.stab(tasche + 0.161 * Y, tasche + 0.186 * Y, 0.016, HELL)
    elif name == "pilgerstab":
        p = -0.226 * X - 0.581 * Y - 0.235 * Z
        stab = 0.537 * X + 1.414 * Y + 0.065 * Z
        w.stab(p, p + stab, 0.022, HOLZ, 0.029)
        w.rund(p + stab, [0.046, 0.058, 0.046], RINDE, 8)
        w.stab(p + 0.87 * stab, p + 0.901 * stab, 0.033, MESSING)
        w.stab(p + 0.88 * stab, p + 0.88 * stab - 0.193 * Y - 0.067 * X, 0.006, SEIL)
        w.rund(p + 0.88 * stab - 0.207 * Y - 0.067 * X, [0.062, 0.076, 0.064], (203, 129, 46), 8)
    elif name == "saegestamm":
        w.stab(-1.22 * X, 1.22 * X, 0.121, RINDE, 0.119, 24, HELL)
        for i in range(24):
            p = 0.117 * (sin(i * tau / 24) * Y + cos(i * tau / 24) * Z)
            w.stab(p - 1.218 * X, p + 1.218 * X, 0.008, HOLZ if i % 3 == 0 else RINDE, n=5)
    elif name.startswith("scheit_"):
        s = 1 if name == "scheit_links" else -1
        rand = np.array([0.143 * (s * sin(i * tau / 20) * X + cos(i * tau / 20) * Z) for i in range(11)])[::s]
        w.flaeche(rand[::-1], HELL)
        w.flaeche(rand + 0.127 * Y, HELL)
        for i, v in enumerate(rand):
            u = rand[i - 1]
            w.flaeche([u, v, v + 0.127 * Y, u + 0.127 * Y], RINDE if i else HELL, 1 + 0.17 * sin(5 * i))
        for i in range(4):
            w.brett(
                s * 0.001 * X + 0.061 * Y + Z * (0.045 * i - 0.072), [0.003, 0.121, 0.005], (182, 116, 48)
            )
    elif name == "glut":
        w.brett(-0.112 * X, [0.27, 0.031, 0.056], (252, 103, 23))
        w.brett(-0.207 * X, [0.045, 0.032, 0.046], (255, 217, 116))
    elif name == "erde":
        for i in range(9):
            w.rund(
                X * 0.045 * sin(i * 2) + Y * 0.065 * cos(i * 2) + Z * 0.009 * sin(i * 3),
                [0.044, 0.051, 0.035],
                (88 + i * 4, 52 + i * 3, 26),
                6,
            )
    elif name == "saat":
        for i in range(17):
            ort = 0.198 * sin(i * 2.7) * X + 0.095 * cos(i * 3.4) * Y + 0.224 * sin(i * 1.3) * Z
            w.stab(ort, ort + 0.026 * (X * cos(i) + Z * sin(i)), 0.011, (253, 213, 101), 0.006, 5)
    elif name == "kraut":
        w.stab(-0.079 * Y, 0.108 * Y, 0.009, (103, 131, 39), 0.006, 6)
        for i in range(8):
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            spitze = (0.122 + 0.043 * sin(i * 1.8)) * Y + 0.095 * v
            mitte = 0.102 * Y + 0.04 * v
            quer = np.cross(Y, v) * 0.031
            for s in [-1, 1]:
                w.flaeche(
                    [0.038 * Y, mitte + quer * s - 0.013 * Y, spitze, mitte], (89 + i * 7, 145 + i * 7, 33)
                )
            w.stab(-0.051 * Y, -0.106 * Y + 0.028 * v, 0.004, HELL, 0.001, 4)
        w.rund(-0.066 * Y, [0.025, 0.021, 0.027], (80, 48, 22), 6)
    elif name == "garbe":
        for i in range(24):
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            a = 0.036 * v
            b = 0.109 * v + (0.342 + 0.062 * sin(i * 1.918)) * Y
            c = (219 + int(21 * sin(i)), 156 + int(19 * sin(i)), 54)
            w.stab(0.072 * v - 0.39 * Y, a, 0.005, c, n=4)
            w.stab(a, b, 0.005, c, n=4)
            w.stab(b, b + 0.084 * Y + 0.017 * v, 0.014, (246, 192, 87), 0.006, 6)
    elif name == "knoten":
        w.stab(-0.058 * Y, 0.069 * Y, 0.012, SEIL)
        w.stab(0.051 * Y, 0.078 * Y, 0.023, SEIL, n=8)
    elif name == "strick":
        w.stab(0 * Y, Y, 0.009, SEIL, n=6)
    elif name == "schere":
        w.stab(-0.066 * Y, 0.093 * Y, 0.013, HOLZ)
        w.stab(0.094 * Y - 0.017 * Z, 0.094 * Y + 0.017 * Z, 0.014, MESSING)
        w.brett(0.171 * Y, [0.026, 0.167, 0.008], STAHL)
        w.stab(-0.064 * Y, -0.078 * Y - 0.029 * X, 0.009, EISEN)
        w.stab(-0.078 * Y - 0.029 * X, -0.057 * Y - 0.055 * X, 0.009, EISEN)
    elif name == "scherenblatt":
        w.brett(0.076 * Y - 0.009 * Z, [0.024, 0.16, 0.008], STAHL)
        w.stab(-0.009 * Z, -0.155 * Y - 0.009 * Z, 0.012, EISEN)
    elif name == "vlies":
        for i in range(13):
            w.rund(
                [0.072 * sin(i * 1.52), 0.048 * cos(i * 2.7), 0.051 * cos(i * 1.13)],
                [0.066, 0.049, 0.048],
                (219, 213, 181) if i % 2 else (228, 221, 192),
                7,
            )
    elif name == "kinderkrug":
        kern = Werk(None, "krug")
        ausruestung(kern)
        kern.p = np.array(kern.p) * 0.673
        w.i.extend(np.array(kern.i) + len(w.p))
        w.p.extend(kern.p)
        w.c.extend(kern.c)
        w.n.extend(kern.n)
    elif name in ("tragbrett", "tragbretter"):
        n = 1 if name == "tragbrett" else 2
        for i in range(n):
            mitte = np.array([0.007 * i, -0.05 if n == 1 else -0.075 + 0.05 * i, -0.235 + 0.035 * i])
            w.brett(mitte, [0.172, 0.098 if n == 1 else 0.048, 1.94], HELL if i else (176, 114, 64))
            for j in range(5):
                x = 0.029 * (j - 2)
                p = mitte + x * X + (0.049 if n == 1 else 0.024) * Y
                w.stab(p - 0.93 * Z, p + (0.79 + 0.12 * cos(j)) * Z, 0.0014, HOLZ, n=4)
        if n == 2:
            for z in (-0.744, 0.329):
                for s in (-1, 1):
                    w.brett([s * 0.091, -0.05, z], [0.009, 0.111, 0.023], SEIL)
                    w.brett([0, -0.05 + s * 0.052, z], [0.191, 0.009, 0.023], SEIL)
    elif name == "sack":
        # Uneven linen folds, tied neck and stitched side.
        leinen = (150, 113, 68)
        ringe = [
            (0.073, 0.012, 0.059),
            (0.026, 0.002, 0.033),
            (-0.012, 0, 0.026),
            (-0.047, 0.005, 0.033),
            (-0.109, 0.011, 0.061),
            (-0.203, -0.006, 0.076),
            (-0.258, -0.022, 0.068),
            (-0.325, -0.05, 0.136),
            (-0.405, -0.086, 0.178),
            (-0.521, -0.097, 0.19),
            (-0.634, -0.099, 0.185),
            (-0.694, -0.104, 0.146),
            (-0.704, -0.104, 0.003),
        ]

        def falte(i, j):
            z, y, r = ringe[i]
            a = tau * j / 24
            stoff = 1 + (0.173 if i < 7 else 0.048) * sin(7 * a + 0.47 * i) + 0.043 * cos(3 * a - 0.297 * i)
            return np.array(
                [1.051 * r * stoff * cos(a), y + 0.929 * r * stoff * sin(a), z + 0.009 * sin(3 * a + i)]
            )

        w.flaeche([falte(0, j) for j in range(24)], RINDE)
        for i in range(len(ringe) - 1):
            for j in range(24):
                w.flaeche(
                    [falte(i, j), falte(i + 1, j), falte(i + 1, j + 1), falte(i, j + 1)],
                    leinen,
                    0.95 + 0.095 * sin(j * 1.94 + i * 0.459),
                )
            if i >= 6:
                for j in [0, 12]:
                    w.stab(falte(i, j), falte(i + 1, j), 0.005, RINDE, n=5)
        for i in range(4):
            z = -0.227 - 0.013 * i
            w.stab(z * Z - 0.016 * Y, (z - 0.012) * Z - 0.017 * Y, 0.079 - 0.002 * i, SEIL, n=16)
        w.stab(-0.246 * Z - 0.089 * Y, -0.348 * Z - 0.201 * Y, 0.011, SEIL)
        w.stab(-0.246 * Z - 0.089 * Y, -0.267 * Z - 0.174 * Y, 0.01, SEIL)
    elif name == "wasserjoch":
        mitte = 0.31 * X - 0.127 * Z
        # The middle of the yoke follows the nape, behind the neck.
        for i in range(-10, 10):

            def bogen(j):
                return mitte + j * 0.065 * X - 0.239 * max(0, 1 - (j / 4) ** 2) ** 1.5 * Z

            w.stab(bogen(i), bogen(i + 1), 0.033, HOLZ)
        for s in [-1, 1]:
            p = mitte + s * 0.63 * X
            w.stab(p, p - 0.064 * Y, 0.023, RINDE)
            w.stab(p, p - s * 0.32 * X + 0.127 * Z, 0.023, HOLZ)
            w.stab(p - s * 0.32 * X + 0.127 * Z, p - s * 0.32 * X, 0.018, RINDE)
    elif name == "haengeeimer":
        eimer = Werk(None, "eimer")
        ausruestung(eimer)
        w.stab(0 * Y, -0.415 * Y, 0.013, SEIL)
        w.i.extend(np.array(eimer.i) + len(w.p))
        w.p.extend(np.array(eimer.p) - 0.415 * Y)
        w.c.extend(eimer.c)
        w.n.extend(eimer.n)
    elif name == "schindel":
        w.brett(-0.08 * X - 0.0285 * Y, [0.196, 0.019, 0.286], HELL)
        for x in [-0.123, -0.071, -0.042]:
            w.stab(x * X - 0.019 * Y - 0.137 * Z, x * X - 0.019 * Y + 0.102 * Z, 0.0015, HOLZ)
    elif name == "beutel":
        w.rund(-0.044 * Y, [0.132, 0.124, 0.119], RINDE)
        w.stab(0.043 * Y, 0.072 * Y, 0.116, HOLZ, 0.127)
        w.stab(0.072 * Y, 0.074 * Y, 0.114, (58, 36, 21))
        w.stab(0.021 * Y, 0.033 * Y, 0.118, SEIL)
    elif name == "schindelbund":
        for i in range(7):
            w.brett(
                (i - 3) * 0.024 * Y + 0.014 * sin(4 * i) * Z, [0.207, 0.023, 0.386], HELL if i % 2 else HOLZ
            )
        for z in (-0.11, 0.106):
            for s in (-1, 1):
                w.stab(z * Z + s * 0.084 * Y - 0.108 * X, z * Z + s * 0.084 * Y + 0.108 * X, 0.009, SEIL)
                w.stab(z * Z + s * 0.106 * X - 0.084 * Y, z * Z + s * 0.106 * X + 0.084 * Y, 0.009, SEIL)
        for x in (-0.065, 0.069):
            w.stab(x * X - 0.071 * Y + 0.124 * Z, x * X - 0.045 * Y + 0.386 * Z, 0.017, RINDE)
            w.stab(x * X - 0.045 * Y + 0.386 * Z, x * X - 0.354 * Y + 0.339 * Z, 0.017, RINDE)
            w.stab(x * X - 0.354 * Y + 0.339 * Z, x * X - 0.139 * Y + 0.014 * Z, 0.017, RINDE)
    elif name == "bogen":
        w.stab(-0.096 * Y, 0.096 * Y, 0.022, RINDE)
        for s in (-1, 1):
            alt = 0.083 * s * Y
            for i in range(1, 13):
                q = i / 12
                p = (0.083 + 0.587 * q) * s * Y - 0.193 * q * q * Z
                w.stab(alt, p, 0.021 - 0.012 * (i - 1) / 12, HOLZ, 0.021 - 0.012 * q, n=8)
                alt = p
            w.stab(0.602 * s * Y - 0.149 * Z, alt, 0.012, SEIL)
    elif name == "pfeil":
        w.stab(-0.017 * Z, 0.689 * Z, 0.006, HELL, n=7)
        w.stab(0.663 * Z, 0.736 * Z, 0.018, EISEN, 0.001, n=4)
        for v in (Y, -Y, X):
            w.flaeche([0.047 * Z, 0.056 * Z + 0.024 * v, 0.163 * Z + 0.012 * v, 0.18 * Z], (171, 74, 43))
    elif name == "krug":
        p = 0.098 * X
        w.stab(p - 0.077 * Y, p + 0.087 * Y, 0.068, (153, 74, 37), 0.061, 16, False)
        w.stab(p - 0.077 * Y, p - 0.067 * Y, 0.071, RINDE)
        w.stab(p + 0.079 * Y, p + 0.094 * Y, 0.066, HELL, n=16, schnitt=False)
        w.stab(p + 0.069 * Y, p + 0.073 * Y, 0.061, (86, 52, 24))
        w.stab(-0.041 * Y, 0.041 * Y, 0.013, HOLZ)
        for s in (-1, 1):
            w.stab(s * 0.041 * Y, p * 0.56 + 0.056 * s * Y, 0.012, HOLZ)
    elif name == "saattuch":
        p = -0.135 * X
        w.rund(p - 0.113 * Y, [0.162, 0.154, 0.123], (173, 125, 69))
        w.rund(p - 0.037 * Y, [0.142, 0.092, 0.116], (217, 180, 120))
        w.rund(p + 0.022 * Y, [0.114, 0.035, 0.092], (164, 112, 39))
        for i in range(37):
            w.rund(
                p + 0.052 * Y + 0.1 * cos(i * 4.73) * X + 0.052 * sin(i * 7.33) * Z,
                [0.009, 0.006, 0.008],
                (226, 168, 53),
                4,
            )
    elif name == "sichel":
        w.stab(-0.091 * Y, 0.152 * Y, 0.018, HOLZ)
        w.stab(0.125 * Y, 0.156 * Y, 0.021, EISEN)
        for i in range(21):

            def k(j, r):
                q = j * 0.167
                return 0.155 * Y + 0.144 * X + r * (-cos(q) * X + sin(q) * Y)

            for r, b, c in [(0.119, 0.136, STAHL), (0.136, 0.161, EISEN)]:
                w.flaeche([k(i, r), k(i, b), k(i + 1, b), k(i + 1, r)], c)
    elif name == "besen":
        w.stab(-0.798 * Y, 0.548 * Y, 0.017, HOLZ)
        for i in range(33):
            v = cos(i * 2.39) * X + 0.51 * sin(i * 2.39) * Z
            w.stab(
                -0.646 * Y + 0.03 * v,
                -(0.951 + 0.017 * sin(i * 4)) * Y + 0.125 * v,
                0.009,
                HELL if i % 3 else RINDE,
                0.014,
                n=5,
            )
        for h in (0.706, 0.674):
            w.stab(-h * Y, -(h + 0.015) * Y, 0.06, SEIL)
    elif name == "muenze":
        w.stab(0.031 * Z, 0.04 * Z, 0.022, MESSING)
        w.stab(0.04 * Z, 0.042 * Z, 0.014, HELL)
    elif name == "joch":
        w.brett(0.041 * Y, [1.22, 0.094, 0.133], HOLZ)
        for s in (-1, 1):
            w.stab(0.309 * s * X + 0.12 * Y, 0.258 * s * X - 0.538 * Y, 0.031, HELL, n=8)
            w.stab(0.258 * s * X - 0.538 * Y, -0.58 * Y, 0.031, RINDE, n=8)
            w.brett(0.551 * s * X + 0.041 * Y, [0.052, 0.101, 0.142], EISEN)
            for i in range(4):
                w.brett((0.357 + 0.023 * i) * s * X + 0.041 * Y, [0.02, 0.101, 0.143], SEIL)
    elif name == "schwert":
        w.stab(-0.128 * Y, 0.108 * Y, 0.021, RINDE)
        for i in range(10):
            w.stab((i * 0.022 - 0.117) * Y, (i * 0.022 - 0.114) * Y, 0.0225, HOLZ)
        w.rund(-0.145 * Y, [0.035, 0.035, 0.023], MESSING, 8)
        w.brett(0.111 * Y, [0.233, 0.026, 0.043], MESSING)
        for s in (-1, 1):
            w.stab(0.098 * s * X + 0.111 * Y, 0.137 * s * X + 0.086 * Y, 0.018, MESSING, n=7)
            w.flaeche(
                [
                    0.11 * Y + 0.009 * s * Z,
                    0.11 * Y + 0.034 * s * X,
                    0.486 * Y + 0.021 * s * X,
                    0.536 * Y + 0.005 * s * Z,
                ],
                STAHL,
            )
            w.flaeche(
                [
                    0.11 * Y - 0.034 * s * X,
                    0.11 * Y + 0.009 * s * Z,
                    0.536 * Y + 0.005 * s * Z,
                    0.486 * Y - 0.021 * s * X,
                ],
                (135, 154, 168),
            )
            for q in (-1, 1):
                w.flaeche([0.486 * Y + q * 0.021 * X, 0.536 * Y + 0.005 * s * Z, 0.59 * Y], STAHL)
    elif name == "schild":
        w.stab(-0.107 * Y, 0.107 * Y, 0.019, RINDE)
        for s in (-1, 1):
            w.stab(s * 0.102 * Y, s * 0.102 * Y + 0.072 * Z, 0.017, EISEN)
        w.stab(0.061 * Z, 0.094 * Z, 0.281, HOLZ, n=28)
        w.stab(0.065 * Z, 0.101 * Z, 0.294, EISEN, n=28, schnitt=RINDE)
        w.stab(0.101 * Z, 0.109 * Z, 0.271, (46, 92, 102), n=28)
        w.brett(0.111 * Z, [0.54, 0.063, 0.008], (224, 175, 89))
        w.brett(0.111 * Z, [0.062, 0.54, 0.009], (224, 175, 89))
        w.stab(0.115 * Z, 0.144 * Z, 0.085, MESSING, 0.062)
        w.stab(0.144 * Z, 0.179 * Z, 0.063, EISEN, 0.025)
        for i in range(12):
            p = 0.248 * (cos(i * tau / 12) * X + sin(i * tau / 12) * Y)
            w.stab(p + 0.109 * Z, p + 0.119 * Z, 0.011, MESSING, n=6)
    elif name == "keule":
        w.stab(-0.114 * Y, 0.57 * Y, 0.024, HOLZ, 0.053)
        w.stab(0.421 * Y, 0.666 * Y, 0.056, RINDE, 0.083)
        for h in (0.442, 0.626):
            w.stab(h * Y, (h + 0.024) * Y, 0.061 if h < 0.5 else 0.084, EISEN)
    elif name == "spiess":
        w.stab(-0.63 * Y, 1.18 * Y, 0.018, HOLZ, 0.015)
        w.stab(1.13 * Y, 1.236 * Y, 0.024, EISEN)
        w.stab(1.228 * Y, 1.478 * Y, 0.044, STAHL, 0.001, 4)
        w.stab(1.07 * Y, 1.139 * Y, 0.02, (150, 49, 29))
    elif name == "schmiedehammer":
        w.stab(-0.12 * Y, 0.442 * Y, 0.023, HOLZ, 0.018)
        w.brett(0.42 * Y, [0.096, 0.096, 0.2], EISEN)
        w.stab(0.42 * Y + 0.09 * Z, 0.42 * Y + 0.135 * Z, 0.065, STAHL, 0.056, 8)
        w.stab(0.42 * Y - 0.09 * Z, 0.42 * Y - 0.151 * Z, 0.048, EISEN, 0.028, 8)
        w.stab(0.436 * Y, 0.48 * Y, 0.022, HELL)
    elif name == "zange":
        for s in [-1, 1]:
            w.stab(0.032 * s * X - 0.094 * Z, -s * 0.014 * X + 0.286 * Z, 0.013, EISEN)
            w.stab(-s * 0.014 * X + 0.272 * Z, -s * 0.042 * X + 0.359 * Z, 0.014, EISEN)
            w.stab(-s * 0.042 * X + 0.359 * Z, -s * 0.019 * X + 0.459 * Z, 0.014, STAHL)
        w.stab(-0.023 * Y + 0.176 * Z, 0.023 * Y + 0.176 * Z, 0.026, MESSING)
    elif name == "nudelholz":
        w.stab(-0.044 * X, 0.44 * X, 0.016, HOLZ)
        w.stab(0.054 * X, 0.342 * X, 0.052, HELL, n=18)
        for h in (0.055, 0.33):
            w.stab(h * X, (h + 0.011) * X, 0.053, HOLZ, n=18)
    elif name == "eimer":
        w.stab(-0.109 * X, 0.109 * X, 0.016, HOLZ)
        for s in (-1, 1):
            w.stab(0.108 * s * X, 0.163 * s * X - 0.174 * Y, 0.009, EISEN)
        w.stab(-0.451 * Y, -0.169 * Y, 0.128, HOLZ, 0.166, 16, False)
        w.stab(-0.45 * Y, -0.427 * Y, 0.129, RINDE, n=16)
        for h, r in [(-0.42, 0.138), (-0.21, 0.167)]:
            w.stab(h * Y, (h + 0.026) * Y, r, EISEN, n=16, schnitt=False)
