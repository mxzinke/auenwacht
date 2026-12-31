"""Die vollständige Filmmusik und zwölf leise Geräusche aus dem Spiel."""
import json
import subprocess as sp

import numpy as np

from film import ENDE, FF, SPIEL, ZIEL

HZ = 48000
KLANG = SPIEL / "godot/klang"
MUSIK = ZIEL / "musik/musik.wav"
PCM = ["-ar", str(HZ), "-ac", "2", "-f", "f32le"]


def lesen(datei, start=0, dauer=None):
    ausschnitt = [] if dauer is None else ["-ss", str(start), "-t", str(dauer)]
    roh = sp.check_output([*FF, *ausschnitt, "-i", datei, *PCM, "-"])
    return np.frombuffer(roh, np.float32).reshape(-1, 2)


def mischen(ziel, mit_musik=False):
    buch = json.loads((KLANG / "sounds.json").read_text())["shots"]
    band = np.zeros((ENDE * HZ, 2), np.float32)
    musik = MUSIK.is_file()
    if mit_musik and not musik:
        raise FileNotFoundError(MUSIK)
    if musik:
        stueck = lesen(MUSIK)
        if stueck.shape != band.shape:
            raise ValueError(f"{MUSIK}: {len(stueck)/HZ:.4f} statt {ENDE} Sekunden")
        band[:] = stueck
        print("Musik ab Bild 1:", MUSIK, flush=True)
    else:
        print("Musik fehlt noch. Rohschnitt nur mit Geräuschen.", flush=True)

    def laut(name, an, db, nr=0, laenge=None):
        if laenge is None:
            start, dauer = buch[name]["cuts"][nr]
            datei = buch[name]["file"]
            auf, ab = .005, min(.12, dauer * .27)
        else:
            datei, start, dauer = name, 1, laenge
            auf, ab = .6, .85
        x = lesen(KLANG / (datei + ".mp3"), start, dauer)
        i = round(an * HZ)
        t = np.arange(len(x)) / HZ
        f = np.minimum(np.minimum(t / auf, t[::-1] / ab), 1)
        pegel = 10 ** (db / 20) / np.sqrt(np.mean(x ** 2))
        band[i:i+len(x)] += x * (pegel * f[:, None])

    laut("bonfire", 3.78, -36, laenge=4.4)
    laut("chop", 9.33, -29)
    laut("logs", 10.39, -30)
    laut("hammer", 12.93, -30, 1)
    laut("knopf", 36.59, -30, 1)
    laut("gale", 38.88, -36, laenge=8.75)
    laut("horn", 56.9, -30)
    laut("creak", 60.76, -32)
    laut("thud", 61.2, -30, 1)
    laut("arrow", 65.67, -29, 1)
    laut("thud", 68.411, -24, 2)
    laut("rooster", 69.36, -34)

    # Nur eine Verstärkung, damit die Dynamik der Komposition erhalten bleibt.
    # Bei der stummen Probe die Pausen und die leisen Geräusche so belassen.
    roh = band.tobytes()
    db = 0
    if musik:
        messung = sp.run(["ffmpeg", "-nostdin", "-hide_banner", *PCM, "-i", "-",
                          "-af", "loudnorm=print_format=json", "-f", "null", "-"],
                         input=roh, stderr=sp.PIPE, check=True).stderr.decode()
        werte = json.loads(messung[messung.rindex("{"):messung.rindex("}")+1])
        # Beim Export des vollständigen Films fehlen nach Begrenzer und
        # AAC-Kodierung 0,06 LU zum Sollwert der fertigen 192-kbit/s-Spur.
        db = -16 - float(werte["input_i"]) + (.06 if mit_musik else 0)
    master = (f"volume={db:.3f}dB,aresample=96000,"
              "alimiter=limit=0.70:attack=4:release=65:level=false:latency=true,aresample=48000")
    sp.run([*FF, *PCM, "-i", "-", "-af", master, "-c:a", "pcm_s24le", ziel], input=roh, check=True)


if __name__ == "__main__":
    mischen(ZIEL / "ton-3.wav")
