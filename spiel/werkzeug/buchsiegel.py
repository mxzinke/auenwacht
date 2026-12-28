#!/usr/bin/env python3
"""Bindet das Buch, das beim Laden aufgeht, und gießt das Siegel darauf:  buchsiegel.py      (numpy, scipy, Pillow)
Schreibt godot/bilder/buch.webp, buchband.webp, siegel_links.webp und siegel_rechts.webp, dazu für die Urkunde beim Umtaufen
das ganze Siegel (siegel.webp), das Wachs, bevor die Petschaft kommt (siegel_wachs.webp), die Petschaft und die Feder."""
import numpy as np
from scipy.interpolate import PchipInterpolator
from schnitzwerk import *

GOLD = farbe(.95, .62, .20)
# Der Deckel: dunkles Leder, 760 im Geviert, geprägter Rahmen, eiserne Ecken.
b = Blatt(760, 760)
deckel = b.maske(lambda z: z.rounded_rectangle([3 * S, 3 * S, 757 * S, 757 * S], 14 * S, fill=255))
narben = np.abs(b.rausch(2.2, 2.2, 1)) + .6 * np.abs(b.rausch(5, 5, 2))
abrieb = stufe(26, 0, weg(deckel) / S) * .55 + .25 * stufe(.8, 2.4, b.rausch(26, 40, 3))
leder = farbe(.150, .040, .022) * (1 + .16 * b.rausch(50, 50, 4) + .05 * narben)[..., None]
leder = leder * (1 - abrieb[..., None]) + farbe(.36, .16, .075) * abrieb[..., None]
b.lege(deckel, leder, b.kante(deckel, 16, 14) - 1.0 * narben, .22, 4)


def praege(maske, tief=3.0, gold=.75):
    m = weich(maske.astype(np.float32), .8 * S)
    b.hoch -= tief * m
    g = (m * gold * np.clip(1 - .5 * stufe(.6, 1.8, b.rausch(5, 5, 9)), 0, 1))[..., None]
    b.farbe = b.farbe * (1 - g) + GOLD * .62 * g
    b.glanz = np.maximum(b.glanz, m * .55 * gold)


u, v = np.abs(b.X - 380), np.abs(b.Y - 380)
r = np.maximum(u, v)
praege((np.abs(r - 318) < 2.4) | (np.abs(r - 306) < 1.2))
praege((np.abs(r - 262) < 1.6), 2.5)
# Eine Ranke zwischen den Linien: Wellen mit Blättern.
lang = np.where(u > v, b.Y, b.X)
quer = r - 284
welle = 9 * np.sin(lang * 2 * np.pi / 76)
praege((np.abs(quer - welle) < 1.7) & (r > 266) & (r < 302) & (np.minimum(u, v) < 262), 2.5)
for k in np.arange(-6.5, 7, 1):
    for s in (0, 1):
        for w in (0, 1):
            for q in (0, 1):
                a, c = 380 + k * 38, 380 + (284 - 9 * (-1) ** int(k + 6.5 + q) * .45) * (1 if s else -1)
                x, y = (a, c) if w else (c, a)
                if abs(k) < 6.4:
                    praege(np.hypot((b.X - x) / 7.5, (b.Y - y) / 7.5) < .62, 2.0, .55)
# Die Mitte liegt unter dem Siegel, vier Lilien weisen darauf.
d = np.abs(b.X - 380) + np.abs(b.Y - 380)
praege(np.abs(d - 214) < 1.8, 2.5)
praege(np.abs(d - 203) < 1.0, 2.0)
for sx in (-1, 1):
    for sy in (-1, 1):
        x0, y0 = 380 + sx * 318, 380 + sy * 318
        px, py = (b.X - (380 + sx * 377)) * -sx, (b.Y - (380 + sy * 377)) * -sy
        ecke = (px > 2) & (py > 2) & (px + py < 128 + 9 * np.cos((px - py) * .11)) & (np.hypot(px - 78, py - 78) > 34)
        b.lege(ecke, farbe(.44, .27, .095) * (1 + .12 * b.rausch(6, 6, 20))[..., None], b.kante(ecke, 6, 7) + .5 * b.rausch(3, 3, 21), .62, 4)
        for ax, ay in ((26, 26), (84, 18), (18, 84)):
            q = np.hypot(px - ax, py - ay) / 6
            b.lege(q < 1, farbe(.60, .38, .14), 6 * np.sqrt(np.clip(1 - q * q, 0, 1)), .7, 2)
b.fertig('buch', .7, q=88)

# Das Band aus Pergament, unter dem Siegel gerissen. Die obere Hälfte, die untere ist sie noch einmal, umgedreht.
p = Blatt(130, 400)
rand = 3 * p.rausch(9, 9, 1) + 2 * p.rausch(2, 2, 2)
m = (np.abs(p.X - 65) < 46 + rand * .25) & (p.Y < 366 + rand * 2.4 + 7 * np.sin(p.X * .16))
f = farbe(.78, .63, .39) * (1 + .07 * p.rausch(30, 8, 3) + .03 * p.rausch(2, 2, 4))[..., None]
f = f * (1 - .4 * np.exp(-weg(m) / S / 6)[..., None])
strich = (np.abs(np.abs(p.X - 65) - 35) < 1.2)[..., None]
p.lege(m, np.where(strich, farbe(.36, .09, .04), f), 3 * np.sin(p.Y * .03) + p.kante(m, 3, 2) + .4 * p.rausch(2, 2, 6), .06, 4)
p.fertig('buchband', .8, .2)

# Das Siegel: ein Turm über zwei Wellen, in rotem Wachs. Der Riss läuft durch die Mitte. 0 ist das ganze Siegel, None das Wachs ohne Bild.
for seite in (-1, 1, 0, None):
    w = Blatt(300, 300)
    x, y = w.X - 150, w.Y - 150
    phi = np.arctan2(y, x)
    rand = 126 + 6 * np.sin(phi * 3 + 1) + 4 * np.sin(phi * 7 + 2) + 3 * np.sin(phi * 11)
    q = np.hypot(x, y)
    riss = 9 * np.sin(y * .052 + .6) + 6 * np.sign(np.sin(y * .11)) * np.abs(np.sin(y * .11)) ** .5 + 2.5 * np.sin(y * .43)
    ganz = q < rand
    stueck = ganz & ((x < riss) if seite == -1 else (x >= riss) if seite == 1 else True)
    form = 15 * np.sqrt(np.clip(1 - np.clip((q - rand + 26) / 26, 0, 1) ** 2, 0, 1))
    mulde = stufe(100, 92, q)
    if seite is None:
        # A puddle that has just stopped running: high in the middle, with a lazy swell.
        form = 15 * np.sqrt(np.clip(1 - np.clip(q / rand, 0, 1) ** 3.2, 0, 1)) + 1.6 * np.sin(x * .035 + 1) * np.sin(y * .04)
        c = farbe(.50, .020, .018) * (1 + .10 * w.rausch(14, 14, 6))[..., None]
        w.lege(stueck, c, form, .72, 6)
        w.fertig('siegel_wachs', 1.6, .35)
        continue
    form -= 9 * mulde
    turm = w.maske(lambda z: (
        z.rectangle([122 * S, 104 * S, 178 * S, 190 * S], fill=255), z.rectangle([113 * S, 88 * S, 187 * S, 110 * S], fill=255),
        [z.rectangle([t * S, 74 * S, (t + 15) * S, 92 * S], fill=255) for t in (113, 142.5, 172)],
        z.polygon([(128 * S, 74 * S), (150 * S, 50 * S), (172 * S, 74 * S)], fill=0)))
    tor = w.maske(lambda z: (z.rectangle([139 * S, 158 * S, 161 * S, 191 * S], fill=255), z.pieslice([139 * S, 146 * S, 161 * S, 168 * S], 180, 360, fill=255), z.rectangle([145 * S, 120 * S, 155 * S, 136 * S], fill=255)))
    form += 8 * np.clip(weg(turm & ~tor) / S / 5, 0, 1)
    for k in (0, 1):
        zug = np.abs(w.Y - (204 + 17 * k + 5 * np.sin((w.X + 14 * k) * .16)))
        form += 6 * np.sqrt(np.clip(1 - (zug / 5.5) ** 2, 0, 1)) * (np.abs(x) < 62 - 17 * k)
    perlen = np.hypot(q - 84, ((phi / (2 * np.pi) * 40) % 1 - .5) * 2 * np.pi * 84 / 40) / 4.2
    form += 4.5 * np.sqrt(np.clip(1 - perlen ** 2, 0, 1))
    form += .5 * w.rausch(7, 7, 5)
    innen = np.clip(weg(stueck) / S / 5, 0, 1)
    c = farbe(.50, .020, .018) * (1 + .10 * w.rausch(14, 14, 6))[..., None]
    c = c * (.72 + .28 * innen[..., None])
    w.lege(stueck, c, np.minimum(form, form * innen + 2), .62, 6)
    w.fertig({-1: 'siegel_links', 1: 'siegel_rechts', 0: 'siegel'}[seite], 1.1, .35)

# Die Petschaft, von schräg oben: Messingscheibe unten, gedrechselter Griff aus Eiche darüber.
p = Blatt(220, 300)
x = p.X - 110
MESSING = farbe(.62, .40, .12)
eiche, maser = p.eiche(True, 31, 1.15)
halb = PchipInterpolator([0, 12, 14, 18, 26, 40, 60, 80, 96, 108, 128, 168, 200, 214, 300], [0, 0, 9, 20, 30, 38, 40, 34, 22, 16, 15, 22, 34, 36, 36])(p.Y).astype(np.float32)
griff = (np.abs(x) < halb) & (p.Y > 14) & (p.Y < 214)
rund = np.sqrt(np.clip(1 - (x / np.maximum(halb, 1)) ** 2, 0, 1))
p.lege(griff, eiche, 26 * rund + .5 * maser, .35, 5)
for oben, unten, breit in ((100, 112, 21), (206, 226, 40)):
    band = p.maske(lambda z: z.rounded_rectangle([(110 - breit) * S, oben * S, (110 + breit) * S, unten * S], 5 * S, fill=255))
    p.lege(band, MESSING * (1 + .08 * p.rausch(5, 5, 32))[..., None], 22 * np.sqrt(np.clip(1 - (x / breit) ** 2, 0, 1)) + 4 * np.sqrt(np.clip(1 - ((p.Y - (oben + unten) / 2) / ((unten - oben) / 2)) ** 2, 0, 1)), .75, 3)
scheibe = ((x / 88) ** 2 + ((p.Y - 246) / 26) ** 2 < 1) | (np.abs(x) < 88) & (p.Y > 246) & (p.Y < 262) | ((x / 88) ** 2 + ((p.Y - 262) / 26) ** 2 < 1)
p.lege(scheibe & ~(griff & (p.Y < 214)), MESSING * (1 + .10 * p.rausch(6, 6, 33))[..., None], 30 * np.sqrt(np.clip(1 - (x / 90) ** 2, 0, 1)) + 7 * stufe(272, 240, p.Y), .7, 5)
p.fertig('petschaft', 1.0, .2)

# Die Feder: ein Gänsekiel, schräg, mit Tinte an der Spitze.
f = Blatt(240, 240)
u = ((f.X - 30) + (210 - f.Y)) / 2 ** .5 / 247          # 0 an der Spitze, 1 am Ende der Fahne
v = ((f.X - 30) - (210 - f.Y)) / 2 ** .5 - 13 * np.sin(np.clip(u, 0, 1) * np.pi)
breit = PchipInterpolator([-9, .30, .36, .55, .80, .94, 1.0, 9], [0, 0, 9, 21, 20, 11, 0, 0])(u) * np.where(v > 0, 1.0, .62)
kerbe = .96 + .035 * np.sin(u * 95 + np.sign(v) * 1.3) * (np.abs(v) > 5) - .35 * ((np.abs(u - .62) < .008) & (v > 3)) - .3 * ((np.abs(u - .47) < .007) & (v < -3))
fahne = (np.abs(v) < breit * kerbe) & (u > .3) & (u < 1)
strahl = np.sin((u * 247 - np.abs(v) * .9) * 1.5)
ton = farbe(.80, .76, .68) * (1 - .18 * stufe(.75, 1, u))[..., None] * (1 + .05 * strahl)[..., None]
f.lege(fahne, ton, 6 * np.clip(1 - np.abs(v) / np.maximum(breit, 1), 0, 1) + .6 * strahl, .08, 4)
kiel = (np.abs(v) < np.interp(u, [0, .05, .3, .95], [.6, 3.4, 3.2, .8])) & (u > 0) & (u < .96)
f.lege(kiel, np.where((u < .09)[..., None], farbe(.03, .025, .05), farbe(.74, .60, .36)), 4 * np.sqrt(np.clip(1 - (v / 3.6) ** 2, 0, 1)), .4, 3)
f.fertig('feder', .8, .2)
