#!/usr/bin/env python3
"""Schnitzt das Namensschild für den Auftritt:  schild.py      (braucht numpy, scipy, Pillow)
Schreibt godot/bilder/schild.webp (Farbe), schild_form.webp (Neigung, Glanz) und kette.webp. Beleuchtet wird erst im Spiel."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt as weg, gaussian_filter as weich, map_coordinates

GODOT = Path(__file__).resolve().parents[1] / 'godot'
B, H, S = 1280, 512, 2          # fertige Größe, Überabtastung
b, h = B * S, H * S
los = np.random.default_rng(7)
Y, X = np.mgrid[0:h, 0:b].astype(np.float32)


def rausch(sx, sy, seed):
    r = np.random.default_rng(seed).standard_normal((h // 4, b // 4)).astype(np.float32)
    r = weich(r, (sy / 4, sx / 4), mode='wrap')
    r = np.asarray(Image.fromarray(r / r.std()).resize((b, h), Image.BICUBIC))
    return r


def stufe(a, e, x):
    t = np.clip((x - a) / (e - a), 0, 1)
    return t * t * (3 - 2 * t)


def farbe(*rgb):
    return np.array(rgb, np.float32)


# Der Umriss: ein Brett mit geschweifter Oberkante und Nasen an den Seiten.
def umriss():
    u = np.linspace(-1, 1, 1200)
    oben = 0.205 - 0.085 * np.exp(-(u / 0.34) ** 2) - 0.02 * np.cos(u * np.pi * 2) + 0.06 * np.clip((np.abs(u) - 0.86) / 0.14, 0, 1) ** 2
    unten = 0.86 + 0.055 * np.exp(-(u / 0.42) ** 2) - 0.02 * np.cos(u * np.pi * 2) - 0.06 * np.clip((np.abs(u) - 0.86) / 0.14, 0, 1) ** 2
    x = (0.5 + 0.468 * u) * b
    p = [(a, c * h) for a, c in zip(x, oben)] + [(a, c * h) for a, c in zip(x[::-1], unten[::-1])]
    m = Image.new('L', (b, h))
    ImageDraw.Draw(m).polygon(p, fill=255)
    return np.asarray(m) > 127


brett = umriss()
d = weg(brett) / S                            # Abstand vom Rand in fertigen Punkten
rand = 30.0
# Maserung: drei Bohlen, jede mit eigenem Zug und einem Ast.
hoch = np.zeros((h, b), np.float32)
bild = np.zeros((h, b, 3), np.float32)
bohle = np.clip(((Y / h - 0.13) / 0.265).astype(int), 0, 2)
fuge = np.min([np.abs(Y / h - (0.13 + 0.265 * k)) for k in (1, 2)], axis=0) * H
zug = rausch(260, 26, 1) * 9 + rausch(700, 60, 2) * 16
for i, (ax, ay) in enumerate([(0.79, 0.25), (0.2, 0.5), (0.63, 0.77)]):
    r = np.hypot((X / b - ax) * 3.2, (Y / h - ay) * 2.0)
    zug += np.where(bohle == i, 60 * np.exp(-(r / 0.16) ** 2) * np.sign(Y / h - ay + 1e-4) * 0.8, 0)
ring = np.sin((Y / S + zug + bohle * 37) * 0.42 + rausch(180, 9, 3) * 0.8)
faser = rausch(120, 1.2, 4)
holz = 0.5 + 0.22 * ring + 0.13 * faser + 0.10 * rausch(300, 90, 5)
eiche = farbe(.27, .135, .058) * (1 - holz[..., None]) + farbe(.66, .40, .19) * holz[..., None]
eiche *= (np.array([1.0, .9, 1.06])[bohle])[..., None]
hoch += 0.9 * ring + 0.7 * faser - 5 * np.exp(-(fuge / 1.8) ** 2)
eiche *= (1 - .75 * np.exp(-(fuge / 1.6) ** 2))[..., None]
# Mit dem Hohleisen gehauen: flache Mulden quer über die Leiste.
kerbe = weich(np.abs(((X / S + 0.35 * Y / S) % 13) - 6.5), 2)
# Randleiste, innen vertiefter blauer Grund.
leiste = stufe(rand + 5, rand - 3, d)
runde = 13 * np.sin(np.clip(d / rand, 0, 1) * np.pi) ** 0.6 * (d < rand)
hoch = hoch * (.55 + .45 * leiste) + runde + 1.1 * kerbe * leiste * .35
grund = stufe(rand + 1, rand + 8, d)
abrieb = stufe(1.25, 2.1, rausch(34, 7, 8) + .55 * faser + .4 * ring) * .75
blau = farbe(.022, .070, .185) * (1 + .20 * rausch(60, 30, 9) + .10 * faser)[..., None]
bild = eiche * (1 - grund[..., None]) + (blau * (1 - abrieb[..., None]) + eiche * .55 * abrieb[..., None]) * grund[..., None]
hoch -= 9 * grund
glanz = np.where(grund > .5, .30 * (1 - abrieb), .16).astype(np.float32)
metall = np.zeros((h, b), np.float32)
schatten = np.ones((h, b), np.float32)


def gold(maske, breite, hoehe, hell=1.0):
    """Erhaben geschnitzt, mit Grat in der Mitte, dann vergoldet."""
    global hoch, bild, glanz, metall, schatten
    w = weg(maske) / S
    if not maske.any():
        return
    k = np.clip(w / breite, 0, 1)
    form = hoehe * (1 - (1 - k) ** 1.5)
    weichmaske = weich(maske.astype(np.float32), .8 * S)
    # Was erhaben ist, wirft einen weichen Schatten auf den Grund.
    s = weich(np.roll(maske, (int(5 * S), int(3 * S)), (0, 1)).astype(np.float32), 4.5 * S)
    schatten *= 1 - .62 * s * (1 - weichmaske)
    dunkel = weich(maske.astype(np.float32), 2.2 * S) * (1 - weichmaske)
    schatten *= 1 - .7 * dunkel
    blatt = farbe(1.0, .64, .17) * hell * (1 + .05 * rausch(24, 24, 11) - .10 * stufe(1.1, 1.9, rausch(9, 9, 12)))[..., None]
    # In den Kanten ist das Gold abgegriffen, rotes Poliment schaut heraus.
    rot = stufe(3.0, .0, w)[..., None] * .55
    blatt = blatt * (1 - rot) + farbe(.42, .115, .035) * rot
    m = weichmaske[..., None]
    bild = bild * (1 - m) + blatt * m
    hoch = hoch * (1 - weichmaske) + (form - 7 + 0.5 * rausch(16, 16, 13)) * weichmaske
    glanz = glanz * (1 - weichmaske) + .82 * weichmaske
    metall = metall * (1 - weichmaske) + weichmaske


# Die Schrift.
f = ImageFont.truetype(str(GODOT / 'tafel/schrift/Alegreya.ttf'), 212 * S)
try:
    f.set_variation_by_axes([820])
except Exception as e:
    print(e)
text = 'Auenwacht'
m = Image.new('L', (b, h))
z = ImageDraw.Draw(m)
kasten = [z.textbbox((0, 0), t, font=f) for t in text]
eng = -1.5 * S
breit = [f.getlength(text[:i]) + eng * i for i in range(len(text) + 1)]
x0, y0 = b / 2 - breit[-1] / 2, h * .545
hx = f.getbbox('x')
mitte = (f.getbbox('A')[1] + f.getbbox('A')[3]) / 2
for i, t in enumerate(text):
    z.text((x0 + breit[i], y0 - mitte), t, font=f, fill=255)
print('Schrift', breit[-1] / S, 'von', B)
schrift = np.asarray(m) > 127
gold(schrift, 13, 26)

# Zierrat: oben ein Eichenzweig, unten zwei Ranken.
def blatt(cx, cy, dreh, gross):
    t = np.linspace(0, 1, 160)
    w = np.sin(t * np.pi) ** .75 * (.30 + .075 * np.cos(t * np.pi * 7))
    p = np.array([[t, w], [t[::-1], -w[::-1]]]).transpose(0, 2, 1).reshape(-1, 2) * gross
    c, s = np.cos(dreh), np.sin(dreh)
    return [((cx + c * a - s * o) * S, (cy + s * a + c * o) * S) for a, o in p]


m = Image.new('L', (b, h)); z = ImageDraw.Draw(m)
for seite in (-1, 1):
    r = lambda w: np.pi - w if seite < 0 else w
    z.polygon(blatt(640 + 13 * seite, 127, r(.10), 66), fill=255)
    z.polygon(blatt(640 + 40 * seite, 123, r(-.36), 42), fill=255)
    z.polygon(blatt(640 + 46 * seite, 132, r(.52), 42), fill=255)
z.ellipse([(640 - 11) * S, 112 * S, (640 + 11) * S, 140 * S], fill=255)
z.rounded_rectangle([(640 - 13) * S, 108 * S, (640 + 13) * S, 118 * S], 5 * S, fill=255)
gold(np.asarray(m) > 127, 7, 11, .93)
m = Image.new('L', (b, h)); z = ImageDraw.Draw(m)
for seite in (-1, 1):
    t = np.linspace(0, 1, 400)
    x = 640 + seite * (30 + 330 * t)
    y = 420 - 9 * np.sin(t * np.pi * 1.0) + 8 * np.sin(t * np.pi * 3)
    for a, o, k in zip(x, y, 5.2 * np.sin(np.clip(t * 1.02, 0, 1) * np.pi) ** .5 + .6):
        z.ellipse([(a - k) * S, (o - k * .8) * S, (a + k) * S, (o + k * .8) * S], fill=255)
    for q, w in [(.25, -.9), (.45, .8), (.68, -.75)]:
        i = int(q * 399)
        z.polygon(blatt(x[i], y[i], w if seite > 0 else np.pi - w, 30), fill=255)
z.polygon([(640 * S, 404 * S), (654 * S, 419 * S), (640 * S, 434 * S), (626 * S, 419 * S)], fill=255)
gold(np.asarray(m) > 127, 5, 8, .9)

# Eisen: zwei Bänder mit Nägeln, daran die Ringe.
eisen = np.zeros((h, b), bool)
RINGE = [(152, 22), (1128, 22)]
voll = brett.copy()
for cx, cy in RINGE:
    m = Image.new('L', (b, h)); z = ImageDraw.Draw(m)
    z.rounded_rectangle([(cx - 17) * S, 66 * S, (cx + 17) * S, 150 * S], 6 * S, fill=255)
    z.polygon([((cx - 28) * S, 150 * S), (cx * S, 186 * S), ((cx + 28) * S, 150 * S), (cx * S, 134 * S)], fill=255)
    band = np.asarray(m) > 127
    m = Image.new('L', (b, h)); z = ImageDraw.Draw(m)
    z.ellipse([(cx - 25) * S, (cy + 3) * S, (cx + 25) * S, (cy + 53) * S], fill=255)
    z.ellipse([(cx - 14) * S, (cy + 14) * S, (cx + 14) * S, (cy + 42) * S], fill=0)
    ring_ = np.asarray(m) > 127
    ring_ &= ~band
    beide = band | ring_
    w = weg(band) / S
    wr = weg(ring_) / S
    form = np.where(ring_, 9 * np.sqrt(np.clip(1 - (1 - np.clip(wr / 5.5, 0, 1)) ** 2, 0, 1)), 7 * np.clip(w / 3.5, 0, 1)) + .55 * rausch(7, 7, 21)
    naegel = np.zeros((h, b), np.float32)
    for ny in (92, 126, 156):
        r = np.hypot(X / S - cx, Y / S - ny) / 7.5
        naegel = np.maximum(naegel, 6 * np.sqrt(np.clip(1 - r * r, 0, 1)))
    form += naegel
    s = weich(np.roll(beide, (4 * S, 3 * S), (0, 1)).astype(np.float32), 3 * S)
    wm = weich(beide.astype(np.float32), .7 * S)
    schatten *= 1 - .6 * s * (1 - wm)
    e = farbe(.115, .110, .115) * (1 + .22 * rausch(9, 9, 22))[..., None] + farbe(.12, .05, .015) * stufe(.8, 1.8, rausch(18, 18, 23))[..., None]
    bild = bild * (1 - wm[..., None]) + e * wm[..., None]
    hoch = hoch * (1 - wm) + (form + 10) * wm
    glanz = glanz * (1 - wm) + .55 * wm
    metall = metall * (1 - wm) + .6 * wm
    voll |= beide

# Licht, das in Tiefen nicht hinkommt, ist schon in der Farbe.
hs = weich(hoch, 6 * S)
schatten *= np.clip(1 + (hoch - hs) * .035, .55, 1.12)
bild *= schatten[..., None]
bild *= (.80 + .20 * stufe(0, 10, d + 30 * (~brett)))[..., None]
gy, gx = np.gradient(weich(hoch, .6 * S), 1 / S)
staerke = .55
n = np.stack([-gx * staerke, -gy * staerke, np.ones_like(gx)], -1)
n /= np.linalg.norm(n, axis=-1, keepdims=True)
alpha = np.asarray(Image.fromarray((voll * 255).astype(np.uint8)).resize((B, H), Image.LANCZOS))


def klein(a):
    return np.stack([np.asarray(Image.fromarray(a[..., i].astype(np.float32)).resize((B, H), Image.BOX)) for i in range(a.shape[-1])], -1)


srgb = np.clip(klein(np.clip(bild, 0, 1)), 0, 1) ** (1 / 2.2)
Image.fromarray(np.dstack([srgb * 255, alpha]).round().astype(np.uint8), 'RGBA').save(GODOT / 'bilder/schild.webp', quality=90, method=6)
form = klein(np.dstack([n[..., 0] * .5 + .5, n[..., 1] * .5 + .5, np.clip(glanz * .5 + metall * .5, 0, 1)]))
Image.fromarray((np.clip(form, 0, 1) * 255).round().astype(np.uint8)).save(GODOT / 'bilder/schild_form.webp', quality=92, method=6)

# Zwei Kettenglieder übereinander, eins von vorn, eins von der Seite; die Shaderkachel ist 32 x 80.
kb, kh, q = 32, 80, 4
yy, xx = np.mgrid[0:kh * q, 0:kb * q] / q
def glied(cy, rx, ry, dick):
    o = np.zeros_like(xx)
    for v in (cy - kh, cy, cy + kh):
        a = np.hypot(xx - 16, np.maximum(np.abs(yy - v) - (ry - rx), 0)) - rx
        o = np.maximum(o, np.sqrt(np.clip(1 - (a / dick) ** 2, 0, 1)) * dick)
    return o
vorn, seite = glied(20, 9, 25, 3.6), glied(60, .1, 25, 3.9)
kf = np.maximum(vorn, seite)
gy, gx = np.gradient(kf, 1 / q)
kn = np.stack([-gx, -gy, np.ones_like(gx)], -1); kn /= np.linalg.norm(kn, axis=-1, keepdims=True)
licht = np.clip(kn @ np.array([-.45, -.6, .66]), 0, 1)
kc = np.array([.17, .155, .15]) * (.35 + 1.0 * licht[..., None]) + np.array([1., .8, .55]) * (licht[..., None] ** 14) * .55
ka = np.clip(kf / .6, 0, 1)
kc = np.dstack([np.clip(kc, 0, 1) ** (1 / 2.2), ka])
Image.fromarray((kc * 255).astype(np.uint8), 'RGBA').resize((kb, kh), Image.LANCZOS).transpose(Image.ROTATE_90).save(GODOT / 'bilder/kette.webp', lossless=True)
for n in ('schild', 'schild_form', 'kette'):
    print(n, (GODOT / f'bilder/{n}.webp').stat().st_size // 1024, 'kB')
