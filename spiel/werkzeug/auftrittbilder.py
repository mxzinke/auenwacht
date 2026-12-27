#!/usr/bin/env python3
"""Macht aus den Aufnahmen von werkzeug/titelbild, was der Auftritt braucht:  auftrittbilder.py ORDNER      (numpy, scipy, Pillow)

  titel_nacht, titel_blau, titel_gold, titel   derselbe Blick zu vier Stunden, ohne Leute, Tiere, Rauch und Lampen
  titel_licht                                  was Fenster und Laternen nachts dazutun, Wurzel aus dem Unterschied
  titel_karte                                  rot: Nähe, grün: Höhe über dem Tal, blau: wann das Fenster angeht, Deckung: wie sehr die Fläche nach
                                               oben zeigt (128 senkrecht, 255 waagrecht), darunter Bäume: je weniger, desto mehr wiegen sie sich. Halbe Größe
  auftritt.json                                Kamera und Schornsteine"""
import json, re, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage as nd

ordner, ziel = Path(sys.argv[1]), Path(__file__).resolve().parents[1] / 'godot/bilder'
lies = lambda n: np.asarray(Image.open(ordner / f'{n}.png').convert('RGB'))


def sichere(was):
    von, nach, q = was
    Image.fromarray(lies(von)).save(ziel / f'{nach}.webp', quality=q, method=5)


arbeiter = ThreadPoolExecutor(4)
bilder = arbeiter.map(sichere, [('nacht_aus', 'titel_nacht', 82), ('blau', 'titel_blau', 82), ('gold', 'titel_gold', 84), ('tag', 'titel', 88)])

zeilen = (ordner / 'aus').read_text(errors='replace').splitlines()
zahl = lambda z: [float(v) for v in re.findall(r'-?\d+\.?\d*(?:e-?\d+)?', re.sub(r'Vector\d', '', z))]
ax, ay, az, *b, fov, nah = zahl(next(z for z in zeilen if 'SPUR Auge' in z))
R = np.array(b).reshape(3, 3)              # Zeilen: rechts, oben, zurück
auge = np.array([ax, ay, az])
h, w = lies('tiefe').shape[:2]


def meter(n):
    t = lies(n).astype(np.float64)
    return nah / np.maximum(t[..., 0] / 256 + t[..., 1] / 65536 + t[..., 2] / 16777216, nah / 400)


weit = meter('tiefe')
f = 1 / np.tan(np.radians(fov / 2))
x, y = np.meshgrid((np.arange(w) + .5 - w / 2) / (h / 2) / f, (h / 2 - np.arange(h) - .5) / (h / 2) / f)
hoehe = auge[1] + weit * (x * R[0, 1] + y * R[1, 1] - R[2, 1])
print(f'Tiefe {weit.min():.1f} bis {np.percentile(weit, 99):.1f} m, Höhe {np.percentile(hoehe, 1):.1f} bis {np.percentile(hoehe, 99.9):.1f} m')

# Wohin jede Fläche zeigt: Die Laterne des Nachtwächters steht unter den Dächern und bescheint sie nicht von oben.
strahl = np.stack([x, y, -np.ones_like(x)], -1) @ R
punkt = nd.gaussian_filter(strahl * weit[..., None], (1.5, 1.5, 0))
quer = np.cross(np.gradient(punkt, axis=1), np.gradient(punkt, axis=0))
hinauf = np.abs(quer[..., 1]) / np.maximum(np.linalg.norm(quer, axis=-1), 1e-9)
hinauf = np.round(nd.median_filter(hinauf[::2, ::2], 7) * 12) / 12      # grob gestuft, sonst wird die Karte dreimal so groß

# Bäume wiegen sich. Was dahinter liegt, weicht am Rand ein wenig mit, sonst stünde der Umriss still. Was davor steht, rührt sich nicht.
w2 = weit[::2, ::2]
baum = nd.binary_opening((np.abs(meter('kahl') - weit) > .02 * weit)[::2, ::2])
fern, (iy, ix) = nd.distance_transform_edt(~baum, return_indices=True)
davor = ~baum & (w2 < w2[iy, ix] - .5) & (fern < 14)
wiegt = np.where(baum, 1, np.clip(1 - fern / 7, 0, 1)) * np.clip((nd.distance_transform_edt(~davor) - 1) / 5, 0, 1)
print(f'Bäume auf {baum.mean() * 100:.0f} % des Bildes')

# Fenster: jedes bekommt seine Zeit. Der Schein ringsum gehört dem, von dem er herabfließt: Die Grenze liegt so in der dunklen Rinne dazwischen.
an, aus = lies('nacht_an') / 255., lies('nacht_aus') / 255.
mehr = np.clip(an ** 2.2 - aus ** 2.2, 0, 1)
mehr = np.where(mehr.max(-1, keepdims=True) < .004, 0, mehr)
Image.fromarray((np.sqrt(mehr) * 255).round().astype(np.uint8)).save(ziel / 'titel_licht.webp', quality=86, method=6)
hell = nd.binary_closing(nd.gaussian_filter(mehr[::2, ::2].max(-1), 1.2) > .16, iterations=4)
marke, n = nd.label(hell)
gross = nd.sum(hell, marke, range(1, n + 1))
for i in np.flatnonzero(gross < 14):
    marke[marke == i + 1] = 0
orte = {i: nd.center_of_mass(marke == i) for i in np.unique(marke) if i}
rng = np.random.default_rng(12)
# Der Bäcker zuerst: der Giebel vorn in der Mitte. Danach geht es hierhin und dorthin, die Burg schläft am längsten.
baecker = min(orte, key=lambda i: np.hypot(orte[i][0] / (h / 2) - .80, (orte[i][1] - w / 4) / (h / 2) + .325))
zeit = {}
for i, (oy, ox) in orte.items():
    burg = .30 if oy / (h / 2) < .27 and .54 < ox / (w / 2) < .80 else 0
    zeit[i] = .10 + .62 * rng.random() ** .8 + burg
zeit[baecker] = .0
print(len(orte), 'Lichter, der Bäcker bei', [round(v * 2) for v in orte[baecker][::-1]])
schein = nd.gaussian_filter(mehr[::2, ::2].max(-1), 2)
gebiet = marke.copy()
for grenze in [*np.geomspace(.16, 5e-4, 70), -1]:
    # Das Wasser sinkt: Was auftaucht und an etwas Benanntem hängt, gehört dazu.
    insel, _ = nd.label((schein > grenze) | (gebiet > 0))
    haengt = np.zeros(insel.max() + 1, bool)
    haengt[insel[gebiet > 0]] = True
    haengt[0] = False
    neu = haengt[insel] & (gebiet == 0)
    if neu.any():
        iy, ix = nd.distance_transform_edt(gebiet == 0, return_distances=False, return_indices=True)
        gebiet[neu] = gebiet[iy, ix][neu]
wann = np.vectorize(zeit.get)(gebiet)
# In den Fenstern scharf, auf dem Boden geht der eine Schein in den anderen über.
wann = np.where(marke > 0, wann, nd.gaussian_filter(wann, 7))
# Der Vordergrund zählt an Kanten, sonst franst er beim Verschieben aus.
naehe = np.clip(14. / weit, 0, 1)
naehe = np.maximum.reduce([naehe[i::2, j::2] for i in (0, 1) for j in (0, 1)])
naehe = nd.grey_dilation(naehe, size=(5, 5))
naehe = nd.gaussian_filter(naehe, .8)
hh = nd.gaussian_filter(np.clip(hoehe[::2, ::2] / 30, 0, 1), .7)
flaeche = np.where(wiegt > .05, .49 - .49 * np.round(wiegt * 6) / 6, .5 + .5 * hinauf)
karte = np.dstack([naehe, hh, wann, flaeche])
Image.fromarray((np.clip(karte, 0, 1) * 255).round().astype(np.uint8)).save(ziel / 'titel_karte.webp', lossless=True, exact=True, method=6)

list(bilder)
kamine = []
for l in zeilen:
    if 'SPUR Kamin' in l and l.rstrip().endswith('true'):
        p = zahl(l)[:3]
        if p[1] < 9 or p in kamine:
            continue
        v = R @ (np.array(p) - auge)
        if -v[2] > 2 and abs(v[0] / -v[2] * f) < w / h + .1 and abs(v[1] / -v[2] * f) < 1.25:
            kamine.append(p)
kamine.sort(key=lambda p: -np.hypot(*(np.array(p) - auge)[[0, 2]]))
json.dump(dict(auge=[ax, ay, az], achsen=[[round(v, 6) for v in r] for r in R.tolist()], fov=fov, seiten=round(w / h, 5), kamine=[[round(v, 2) for v in p] for p in kamine]), open(ziel / 'auftritt.json', 'w'))
print(len(kamine), 'Schornsteine')
# Nahtloses Rauschen in zwei Körnungen, für Nebel, Rauch und Strahlen.
q = np.fft.fftfreq(256)
kreis = np.hypot(*np.meshgrid(q, q))
kreis[0, 0] = 1
lagen = []
for saat, steil in [(1, 1.75), (2, 1.45)]:
    r = np.random.default_rng(saat).standard_normal((256, 256))
    r = np.fft.ifft2(np.fft.fft2(r) * np.where(kreis < 1 / 200, 0, kreis ** -steil)).real
    lagen.append(np.clip(.5 + r / r.std() * .19, 0, 1))
Image.fromarray((np.dstack(lagen + [lagen[0]]) * 255).round().astype(np.uint8)).save(ziel / 'rauschen.webp', quality=92, method=6)
for p in sorted([*ziel.glob('titel*.webp'), ziel / 'rauschen.webp']):
    print(p.name, p.stat().st_size // 1024, 'kB')
