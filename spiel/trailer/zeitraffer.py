"""Das Tal. Je zwei benachbarte Bauzustände laufen unter derselben Sonne."""

from pathlib import Path
import subprocess as sp
import sys

import numpy as np

from film import FF, FPS, SPIEL, bildzahl, drehen


# Die Mauer wächst zwischen den Tagen 16 und 23. Ab Tag 31 wird der
# Kirchturm sichtbar. Erst zum Sonnenaufgang steht die ganze Stadt.
TAGE = (14, 15, 16, 17, 19, 20, 21, 23, 24, 26, 28, 30, 31, 32, 34, 39)


def tal(ziel, text, mass, anzahl, neu=False):
    if anzahl % len(TAGE):
        raise ValueError("Für jede Bauphase gleich viele Bilder vorsehen.")
    blende = anzahl // len(TAGE)
    stunde = np.interp(np.arange(anzahl) / FPS,
                       [0, .6, 1.4, 2.8, 3.6, 4.3, 4.8, 5.1, 5.6, 6, 6.6, 7.2, 8],
                       [5.9, 6.45, 9.5, 16.7, 19.4, 20.4, 21.8, 23, 27, 28.65, 29.39, 29.88, 30.16]) % 24
    # »licht« bewegt die Sonne. Laternen und Fenster folgen jedoch der
    # Spieluhr. Zum Abend lassen wir das Licht in den Häusern angehen,
    # zwischen 21 und 22 Uhr sind die meisten Bewohner noch wach.
    uhr = (6, 7, 9, 12, 15, 17, 18, 19, 20, 21, 21.2, 21.3, 5, 5.35, 5.8, 6.15)
    assert len(uhr) == len(TAGE)
    ort = ziel / "bauphasen"
    ort.mkdir(exist_ok=True)
    for i, tag in enumerate(TAGE):
        stand = f"+trailer3-tag{tag}" if tag != 39 else "+trailer-tal7"
        von, bis = max(0, i - 1) * blende, (i + 1) * blende
        licht = [f"licht {s:.5f}" for s in stunde[von:bis]]
        vor = text.split("\nlos\n")[0].splitlines()[1:]
        vor[3:3] = [f"uhr 0 {uhr[i]} 4", licht[0]]
        spur = "\n".join([f"# {stand}", *vor, "los", *licht, "warte 8", "ende", ""])
        print(f"Tal, Tag {tag}, Bilder {von} bis {bis-1}", flush=True)
        drehen(ort, f"tag{tag}", stand, spur, mass, bis-von, schnell=True, neu=neu)
    sp.run([SPIEL / "werkzeug/dran", "spiel", sys.executable, Path(__file__).resolve(),
            ziel, mass, str(blende)], check=True)
    (ziel / "tal.spur").write_text(text)


def verbinden(ziel, mass, blende):
    # Die Bildpaare sind auf dieselbe Sekunde im Sonnenlauf belichtet.
    # Überblenden in den ursprünglichen, vollen JPEG-Pegeln des Spiels.
    w, h = map(int, mass.split("x"))
    pfad = ziel / "tal.neu.mp4"
    out = [*FF, "-f", "rawvideo", "-s", mass, "-pixel_format", "yuvj420p", "-r", str(FPS),
           "-i", "-", "-c:v", "libx264", "-threads", "4", "-preset", "fast", "-crf", "14",
           "-pix_fmt", "yuvj420p", "-color_range", "pc", pfad]
    with sp.Popen(out, stdin=sp.PIPE) as film:
        for i, tag in enumerate(TAGE):
            datei = ziel / "bauphasen" / f"tag{tag}.mp4"
            roh = sp.check_output([*FF, "-threads", "2", "-i", datei, "-pix_fmt", "yuvj420p",
                                   "-f", "rawvideo", "-"])
            x = np.frombuffer(roh, np.uint8).reshape(-1, w*h*3//2)
            if i:
                for j, (a, b) in enumerate(zip(alt, x)):
                    t = j / blende
                    t = np.float32(t*t*(3-2*t))
                    bild = np.rint(a*(np.float32(1)-t) + b*t).astype(np.uint8)
                    film.stdin.write(bild)
            alt = x[blende:2*blende] if i else x[:blende]
        film.stdin.write(alt)
        film.stdin.close()
        if film.wait() or bildzahl(pfad) != blende * len(TAGE):
            raise RuntimeError("Zeitraffer unvollständig")
    pfad.replace(ziel / "tal.mp4")


if __name__ == "__main__":
    verbinden(Path(sys.argv[1]), sys.argv[2], int(sys.argv[3]))
