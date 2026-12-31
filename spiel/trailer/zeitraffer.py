"""Das Tal. Je zwei benachbarte Bauzustände laufen unter derselben Sonne."""

from pathlib import Path
import subprocess as sp
import sys

import numpy as np

from film import FF, FPS, SPIEL, bildzahl, drehen


# Die Mauer wächst zwischen den Tagen 16 und 23. Ab Tag 31 wird der
# Kirchturm sichtbar. Erst zum Sonnenaufgang steht die ganze Stadt.
TAGE = (14, 15, 16, 17, 19, 20, 21, 23, 24, 26, 28, 30, 31, 32, 34, 39)


def tal(ziel, text, mass, anzahl):
    if anzahl % len(TAGE):
        raise ValueError("Für jede Bauphase gleich viele Bilder vorsehen.")
    blende = anzahl // len(TAGE)
    stunde = np.interp(np.arange(anzahl) / anzahl,
                       [0, .13, .30, .48, .57, .645, .69, .74, .83, 1],
                       [6.15, 8.6, 14.7, 18.5, 20.25, 21.3, 27.5, 28.95, 30.1, 31.7]) % 24
    ort = ziel / "bauphasen"
    ort.mkdir(exist_ok=True)
    for i, tag in enumerate(TAGE):
        stand = f"+trailer3-tag{tag}" if tag != 39 else "+trailer-tal7"
        von, bis = max(0, i - 1) * blende, (i + 1) * blende
        licht = [f"licht {s:.5f}" for s in stunde[von:bis]]
        vor = text.split("\nlos\n")[0].splitlines()[1:]
        vor.insert(vor.index("warte 12"), licht[0])
        spur = "\n".join([f"# {stand}", *vor, "los", *licht, "warte 8", "ende", ""])
        print(f"Tal, Tag {tag}, Bilder {von} bis {bis-1}", flush=True)
        drehen(ort, f"tag{tag}", stand, spur, mass, bis-von, schnell=True)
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
