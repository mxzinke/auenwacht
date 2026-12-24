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
        w = Werk(d,name)
        ausruestung(w)
        w.fertig()
    d.schreiben("geraete.glb")

MESSING=(197,139,58)
ZUSATZ={"schwert":"+Y Spitze, Schneiden ±X", "schild":"+Z Außenseite, +Y oben",
        "keule":"+Y Kopf","spiess":"+Y Spitze","schmiedehammer":"+Y Stiel, +Z Bahn",
        "zange":"+Z Backen","nudelholz":"+X zweiter Griff bei 0,396 m","eimer":"-Y Gefäß, Griff in X"}

def ausruestung(w):
    name=w.name
    if name=="schwert":
        w.stab(-.128*Y,.108*Y,.021,RINDE)
        for i in range(10):
            w.stab((i*.022-.117)*Y,(i*.022-.114)*Y,.0225,HOLZ)
        w.rund(-.145*Y,[.035,.035,.023],MESSING,8)
        w.brett(.111*Y,[.233,.026,.043],MESSING)
        for s in (-1,1):
            w.stab(.098*s*X+.111*Y,.137*s*X+.086*Y,.018,MESSING,n=7)
            w.flaeche([.11*Y+.009*s*Z,.11*Y+.034*s*X,.77*Y+.021*s*X,.84*Y+.005*s*Z],STAHL)
            w.flaeche([.11*Y-.034*s*X,.11*Y+.009*s*Z,.84*Y+.005*s*Z,.77*Y-.021*s*X],(135,154,168))
            for q in (-1,1):
                w.flaeche([.77*Y+q*.021*X,.84*Y+.005*s*Z,.92*Y],STAHL)
    elif name=="schild":
        w.stab(-.107*Y,.107*Y,.019,RINDE)
        for s in (-1,1):
            w.stab(s*.102*Y,s*.102*Y+.072*Z,.017,EISEN)
        w.stab(.061*Z,.094*Z,.281,HOLZ,n=28)
        w.stab(.065*Z,.101*Z,.294,EISEN,n=28,schnitt=RINDE)
        w.stab(.101*Z,.109*Z,.271,(46,92,102),n=28)
        w.brett(.111*Z,[.54,.063,.008],(224,175,89))
        w.brett(.111*Z,[.062,.54,.009],(224,175,89))
        w.stab(.115*Z,.144*Z,.085,MESSING,.062)
        w.stab(.144*Z,.179*Z,.063,EISEN,.025)
        for i in range(12):
            p=.248*(cos(i*tau/12)*X+sin(i*tau/12)*Y)
            w.stab(p+.109*Z,p+.119*Z,.011,MESSING,n=6)
    elif name=="keule":
        w.stab(-.114*Y,.57*Y,.024,HOLZ,.053)
        w.stab(.421*Y,.666*Y,.056,RINDE,.083)
        for h in (.442,.626):
            w.stab(h*Y,(h+.024)*Y,.061 if h<.5 else .084,EISEN)
    elif name=="spiess":
        w.stab(-.63*Y,1.18*Y,.018,HOLZ,.015)
        w.stab(1.13*Y,1.236*Y,.024,EISEN)
        w.stab(1.228*Y,1.478*Y,.044,STAHL,.001,4)
        w.stab(1.07*Y,1.139*Y,.02,(150,49,29))
    elif name=="schmiedehammer":
        w.stab(-.12*Y,.442*Y,.023,HOLZ,.018)
        w.brett(.42*Y,[.096,.096,.2],EISEN)
        w.stab(.42*Y+.09*Z,.42*Y+.135*Z,.065,STAHL,.056,8)
        w.stab(.42*Y-.09*Z,.42*Y-.151*Z,.048,EISEN,.028,8)
        w.stab(.436*Y,.48*Y,.022,HELL)
    elif name=="zange":
        for s in [-1,1]:
            w.stab(.032*s*X-.094*Z,-s*.014*X+.286*Z,.013,EISEN)
            w.stab(-s*.014*X+.272*Z,-s*.042*X+.359*Z,.014,EISEN)
            w.stab(-s*.042*X+.359*Z,-s*.019*X+.447*Z,.014,STAHL)
        w.stab(-.023*Y+.176*Z,.023*Y+.176*Z,.026,MESSING)
    elif name=="nudelholz":
        w.stab(-.044*X,.44*X,.016,HOLZ)
        w.stab(.054*X,.342*X,.052,HELL,n=18)
        for h in (.055,.33):
            w.stab(h*X,(h+.011)*X,.053,HOLZ,n=18)
    elif name=="eimer":
        w.stab(-.109*X,.109*X,.016,HOLZ)
        for s in (-1,1):
            w.stab(.108*s*X,.163*s*X-.174*Y,.009,EISEN)
        w.stab(-.451*Y,-.169*Y,.128,HOLZ,.166,16,False)
        w.stab(-.45*Y,-.427*Y,.129,RINDE,n=16)
        for h,r in [(-.42,.138),(-.21,.167)]:
            w.stab(h*Y,(h+.026)*Y,r,EISEN,n=16,schnitt=False)
