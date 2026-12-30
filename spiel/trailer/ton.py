"""Nur vorhandene Spielklänge. Die Schnitte der Einzelgeräusche stammen aus sounds.json."""
import json
import subprocess as sp

import numpy as np

from film import ENDE, FF, SPIEL, ZIEL, K, W

HZ = 48000
GODOT = SPIEL / "godot"


def mischen():
    buch = json.loads((GODOT / "klang/sounds.json").read_text())
    band = np.zeros((ENDE * HZ, 2), np.float32)

    def spur(datei, an, dauer, db, start=0, auf=.02, ab=.08, seite=0):
        ton = sp.check_output([*FF, "-ss", str(start), "-t", str(dauer), "-i", datei,
                               "-ar", str(HZ), "-ac", "2", "-f", "f32le", "-"])
        i = round(an * HZ)
        x = np.frombuffer(ton, np.float32).reshape(-1, 2)[:len(band)-i]
        t = np.arange(len(x)) / HZ
        f = np.minimum(np.minimum(t / auf, t[::-1] / ab), 1)
        pegel = 10 ** (db / 20) / np.sqrt(np.mean(x ** 2))
        band[i:i+len(x)] += x * (pegel * f[:, None]) * np.sqrt([1 - seite, 1 + seite])

    def ort(name, an, dauer, db):
        spur(GODOT / f"klang/{name}.mp3", an, dauer, db, 1, .6, .9)

    def laut(name, an, db, nr=0, seite=0):
        eintrag = buch["shots"][name]
        start, dauer = eintrag["cuts"][nr]
        spur(GODOT / "klang" / (eintrag["file"] + ".mp3"), an, dauer, db, start, .004, .035, seite)

    # Laute, Flöte und Fiedel. Nach der Kadenz bleibt der Wind übrig.
    spur(GODOT / "musik/werktag.mp3", 3.95, 24 * W, -20, ab=.75)
    spur(GODOT / "musik/kampf.mp3", 52, 12 * K + 3, -18.5, 20 * K, .06, 1.8)
    for an, bis, von, zu in [(31, 31.7, 1, .708), (40.5, 41.5, .708, 1)]:
        band[round(an*HZ):round(bis*HZ)] *= np.linspace(
            von, zu, round(bis*HZ)-round(an*HZ))[:, None]
    band[round(31.7*HZ):round(40.5*HZ)] *= .708

    ort("dawn", .25, 6.75, -36)
    laut("rooster", .82, -30, 0, -.26)
    ort("leaves", 2.8, 8, -34)
    for i, t in enumerate([3.94, 4.61]):
        laut("chop", t, -19, i, -.12)
    laut("creak", 5.34, -26, 2, -.22)
    laut("logs", 6.32, -22, 1)
    laut("frameSaw", 7.24, -26)
    laut("hammer", 12.52, -22)
    laut("hammer", 13.37, -22, 1)
    laut("bauplatz", 11.14, -24)
    ort("birds", 10, 10, -35)
    laut("bellSmall", 14.1, -28, 1, .3)
    ort("millstones", 19, 2.4, -26)
    laut("oven", 20.86, -25)
    ort("murmur", 21.6, 9.8, -29)
    laut("babble", 22.76, -29, 1, -.28)
    laut("mugs", 26.4, -22, 1)
    ort("bonfire", 27, 4.6, -29)
    ort("wind", 30.7, 14, -36)
    laut("tafelAuf", 32.35, -27)
    laut("knopf", 36.62, -21, 1)
    laut("mugs", 36.64, -25, 2)
    laut("entrollen", 38.56, -29)
    laut("coins", 40.1, -24)
    ort("rain", 41.05, 4.1, -32)
    laut("bell", 42.1, -28)
    ort("gale", 43.8, 10, -29)
    laut("iceCrack", 47.92, -25, 1, .32)
    laut("horn", 50.3, -26)
    for i in range(3):
        laut("march", 52.43 + i * .95, -25, i)
    ort("rain", 55.65, 17.4, -35)
    laut("creak", 57.96, -24)
    laut("thud", 59.32, -19, 1)
    ort("din", 58.6, 16.7, -27)
    ort("fire", 60, 10, -32)
    for i in [7.85, 9.2, 9.6]:
        laut("arrow", 52 + i * K, -21, int(i * 4) % 2, .4 if i < 8 else -.4)
    for i in [8, 8.95, 10, 10.95]:
        laut("thud", 52 + i * K, -17, int(i * 2) % 3)
    laut("logs", 52 + 10 * K, -23)
    laut("shield", 52 + 10.8 * K, -20)
    laut("sword", 52 + 11 * K, -20, 1)
    laut("sword", 52 + 11.5 * K, -19, 2)
    ort("dawn", 74.6, 7.4, -31)
    laut("bellSmall", 75.6, -27)
    laut("rooster", 79.72, -30, 1, -.26)
    band.tofile(ZIEL / "ton.f32")
    # Zweipassmessung mit Reserve für die AAC-Wandlung.
    quelle = [*FF, "-loglevel", "info", "-ar", str(HZ), "-ac", "2", "-f", "f32le", "-i", ZIEL / "ton.f32"]
    norm = "loudnorm=I=-14:TP=-3.9:LRA=10"
    messung = sp.run([*quelle, "-af", norm + ":print_format=json", "-f", "null", "-"],
                     check=True, stderr=sp.PIPE, text=True).stderr
    werte = json.loads(messung[messung.rindex("{"):messung.rindex("}")+1])
    for key in ["I", "TP", "LRA", "thresh"]:
        norm += f":measured_{key}=" + werte["input_" + key.lower()]
    norm += ":offset=" + werte["target_offset"] + ":linear=true"
    sp.run([*quelle, "-af", norm, "-ar", str(HZ), "-c:a", "pcm_s24le", ZIEL / "ton.wav"], check=True)


if __name__ == "__main__":
    mischen()
