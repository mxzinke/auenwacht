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

    # Am Tor. Der zweite Schlag hängt noch über dem Schwarz.
    def stoss(an, nr):
        laut("thud", an, -18, nr)
        laut("taborBass", an, -22, nr)
        laut("logs", an + .012, -23, 0)
        laut("stone", an + .075, -27, nr, -.24)

    ort("din", 0, 4.12, -24)
    ort("fire", 0, 4.06, -30)
    laut("creak", 0, -25, 1)
    stoss(.71, 0)
    laut("span", 1.52, -24)
    laut("arrow", 1.98, -20, 1, .34)
    laut("span", 2.46, -26, 1, -.2)
    laut("arrow", 2.85, -22, 0, -.33)
    laut("creak", 3.02, -27, 2)
    stoss(3.91, 1)
    band[:round(4.09 * HZ)] *= 1.32
    band[round(4.09 * HZ):round(4.68 * HZ)] *= np.linspace(1.32, 0, round(.59 * HZ))[:, None]
    band[round(4.68 * HZ):] = 0

    ort("crickets", 5.79, 6.7, -34)
    ort("bonfire", 5.94, 6.58, -30)
    laut("nightingale", 6.81, -31, 0, -.3)
    laut("geese", 10.77, -33, 1, .43)

    # „Werktag“. Das erste Achtel gehört der Axt. Vor dem Urteil
    # tritt die Musik zurück und mit dem ersten Schnee bricht sie ab.
    spur(GODOT / "musik/werktag.mp3", 11.95, 14 * W + .07, -21.2, ab=.09)
    a, b, c = (round(t * HZ) for t in (27.91, 28.45, 35.8))
    band[a:b] *= np.linspace(1, .72, b-a)[:, None]
    band[b:c] *= .72
    laut("chop", 11.99, -19)
    laut("chop", 12.25, -20, 1)
    laut("creak", 12.38, -26, 2, -.22)
    laut("logs", 12.86, -23)
    laut("frameSaw", 13.05, -30)
    laut("hammer", 14.19, -22)
    laut("hammer", 14.87, -22, 1)
    ort("birds", 14.3, 5.8, -34)
    ort("millstones", 15.92, 1.86, -28)
    laut("oven", 16.97, -27)
    ort("murmur", 17.12, 4.86, -28)
    laut("babble", 18.37, -28, 1, -.28)
    laut("mugs", 19.91, -27, 1)
    ort("bonfire", 20.48, 2, -32)
    laut("cheer", 20.88, -32)
    ort("leaves", 21.8, 7.3, -36)
    laut("hammer", 23.01, -26, 0, -.33)
    laut("hammer", 23.88, -26, 1, .3)
    laut("bellSmall", 25.56, -27, 1, .28)
    ort("wind", 27.8, 8.44, -36)
    laut("tafelAuf", 30.07, -25)
    laut("knopf", 32.83, -21, 1)
    laut("entrollen", 34.18, -27)
    laut("coins", 34.94, -22)

    # Vom eisigen Wind zur Kelter. Das Horn nimmt die Rückkehr zum Tor vorweg.
    ort("gale", 35.34, 8.96, -27)
    laut("iceCrack", 35.74, -25, 1, .32)
    laut("march", 37.85, -32)
    laut("bell", 40.13, -32)
    ort("birds", 43.81, 4.4, -30)
    laut("pour", 44.27, -27)
    ort("brook", 45.1, 3.21, -32)
    laut("horn", 46.36, -23)

    # Ab Takt 21 von „Kampf“. Der letzte Schlag beendet auch die Musik.
    def k(viertel):
        return 48 + viertel * K / 4

    spur(GODOT / "musik/kampf.mp3", 48, 7.5 * K, -16.3, 20 * K, .04, .045)
    ort("rain", 47.32, 15, -36)
    laut("creak", 48.5, -24)
    laut("thud", 50.07, -19, 1)
    ort("din", 49.54, 12.85, -23.5)
    ort("fire", 50.33, 11.88, -30)
    for i in range(3):
        laut("march", k(5 + 2 * i), -26, i)
    laut("shield", k(10.16), -25, 1)
    laut("span", k(13.45), -24)
    laut("arrow", k(15.97), -20, 0, .35)
    laut("knock", k(17.2), -25)
    laut("arrow", k(18.47), -23, 1, -.32)
    stoss(k(21.3), 2)
    laut("span", k(23), -23, 1)
    laut("arrow", k(24), -21, 1, .25)
    laut("swipe", k(24.77), -25)
    laut("sword", k(25), -21, 1)
    laut("shield", k(26), -22)
    laut("sword", k(27), -21, 2)
    laut("creak", k(27.93), -25, 2)
    stoss(k(29.66), 1)
    a, b = round(62.29 * HZ), round(62.55 * HZ)
    band[a:b] *= np.linspace(1, 0, b-a)[:, None] ** 2
    band[b:] = 0

    ort("dawn", 62.78, 5.22, -30)
    laut("rooster", 62.92, -25, 0, -.26)
    laut("bellSmall", 63.7, -30)
    # Fester Pegel für den ganzen Film. Den Ausklang im Schnee nicht
    # hochziehen. Nur kurze Spitzen begrenzen, mit Reserve für AAC.
    master = "aresample=96000,volume=3.5dB,alimiter=limit=0.61:attack=4:release=52:level=false:latency=true,aresample=48000"
    sp.run([*FF, "-ar", str(HZ), "-ac", "2", "-f", "f32le", "-i", "-", "-af", master,
            "-c:a", "pcm_s24le", ZIEL / "ton.wav"], input=band.tobytes(), check=True)


if __name__ == "__main__":
    mischen()
