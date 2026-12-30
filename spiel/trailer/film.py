#!/usr/bin/env python3
"""Auenwacht, Build.19. Aus dem Spiel aufnehmen und die beiden Filme schneiden.

python3 trailer/film.py probe [Einstellung …]    # ohne Namen alle fehlenden
python3 trailer/film.py schnitt probe
python3 trailer/film.py gross [Einstellung …]
python3 trailer/film.py schnitt gross

Benötigt den Werkzeugbau, die importierten Spielgrafiken, xvfb-run, ffmpeg,
numpy und Pillow. Unter $ABLAGE liegen briefe/staende sowie schaufenster/staende
mit den zusätzlichen Spielständen trailer-haus, trailer-sturm und hopfenlese-0.
"""
import argparse
import gzip
import os
from pathlib import Path
import subprocess as sp

SPIEL = Path(__file__).resolve().parents[1]
ABLAGE = Path(os.environ.get("ABLAGE", Path.home() / ".cache/auenwacht-ablage")).resolve()
ZIEL = ABLAGE / "schaufenster/trailer"
SPUREN = Path(__file__).with_name("bilder.spur")
FF = ["ffmpeg", "-nostdin", "-loglevel", "error", "-y"]
ENDE = 82
W = 360 / 212  # Sechs Achtel in „Werktag“
K = 240 / 126  # Vier Viertel in „Kampf“


def zeit(marke):
    if marke[0] == "W":
        return 4 + float(marke[1:]) * W
    if marke[0] == "K":
        return 52 + float(marke[1:]) * K
    return float(marke)


def lesen(klein=False):
    # Je Block: Name, Eintritt in den Schnitt, Spielstand. Die Kamera
    # läuft vor der Klappe an. Eine Zeile mit + steht nach der Klappe.
    bilder = []
    # Bei der schmalen Kopfleiste rückt die Steuertafel nach oben.
    text = SPUREN.read_text().format(steuer_y=202 if klein else 296)
    for block in text.strip().split("\n\n"):
        kopf, *spur = block.splitlines()
        name, marke, stand = kopf.split()
        bilder.append((name, zeit(marke), stand, spur))
    for (name, start, stand, spur), ende in zip(bilder, [b[1] for b in bilder[1:]] + [ENDE]):
        vor = [z for z in spur if not z.startswith("+")]
        nach = [z[1:] for z in spur if z.startswith("+")]
        # In einer Mausspur verstreicht schon während des Klickens Zeit.
        pause = sum(int(z.split()[1]) for z in nach if z.startswith("warte "))
        rest = round(30 * (ende - start)) + 10 - pause
        assert rest > 0
        zeilen = [f"# {stand}", "still", *vor, "los", *nach, f"warte {rest}", "ende"]
        yield name, start, ende, stand, "\n".join(zeilen) + "\n"


def laden(stand, ziel):
    if stand.startswith("@"):
        return ["--saat", stand[1:], "--gruendung"]
    if stand.startswith("/"):
        pfad = ziel / f"{stand[1:]}.json"
        quelle = SPIEL / "filme/staende" / (pfad.name + ".gz")
        pfad.write_bytes(gzip.decompress(quelle.read_bytes()))
    elif stand.startswith("+"):
        pfad = ABLAGE / "schaufenster/staende" / f"{stand[1:]}.json"
    else:
        pfad = ABLAGE / "briefe/staende" / f"{stand}.json"
    if not pfad.is_file():
        raise FileNotFoundError(pfad)
    return ["--stand", pfad]


def aufnahme(stufe, namen):
    ziel = ZIEL / stufe
    ziel.mkdir(parents=True, exist_ok=True)
    klein = stufe == "probe"
    for name, a, b, stand, text in lesen(klein):
        datei = ziel / f"{name}.mp4"
        spur = ziel / f"{name}.spur"
        if namen and name not in namen:
            continue
        if not namen and datei.exists() and spur.exists() and spur.read_text() == text:
            continue
        print(f"{name} {a:.2f}–{b:.2f} s", flush=True)
        neu = ziel / f"{name}.neu.mp4"
        auftrag = ziel / f"{name}.neu.spur"
        auftrag.write_text(text)
        # Bei 640 Pixeln begrenzt das Spiel den Maßstab der Leisten.
        # Für Mausspuren die Fensterproportionen der Endfassung erhalten.
        ui = klein and "film\n" in text
        mass = "1280x720" if ui else "640x360" if klein else "1920x1080"
        env = dict(os.environ, GROESSE=mass, BILDER="15" if klein else "30", EILE="veryfast", CRF="14", SPIEL="1")
        sp.run(["werkzeug/dran", "spiel", "./film.sh", auftrag, neu, *laden(stand, ziel)],
               env=env, cwd=SPIEL, check=True)
        if ui:
            quelle = ziel / f"{name}.ui.mp4"
            neu.replace(quelle)
            sp.run([*FF, "-i", quelle, "-vf", "scale=640:360:flags=lanczos", "-an", "-crf", "14", neu], check=True)
        neu.replace(datei)
        auftrag.replace(spur)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("befehl", choices=["probe", "gross", "schnitt"])
    parser.add_argument("auswahl", nargs="*")
    args = parser.parse_args()
    if args.befehl == "schnitt":
        if args.auswahl not in (["probe"], ["gross"]):
            parser.error("schnitt probe oder schnitt gross")
        from schnitt import schneiden
        schneiden(args.auswahl[0])
    else:
        fremd = set(args.auswahl) - {n for n, *_ in lesen()}
        if fremd:
            parser.error(f"Unbekannte Einstellungen: {fremd}")
        aufnahme(args.befehl, args.auswahl)
