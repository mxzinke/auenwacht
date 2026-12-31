#!/usr/bin/env python3
"""Auenwacht, vierter Rohschnitt und dritte Fassung. Einstellungen aus dem Spiel aufnehmen und schneiden.

export LIVE_HEIM=$(mktemp -d)
python3 trailer/film.py probe [Einstellung …]    # ohne Namen alle fehlenden
python3 trailer/film.py probe --neu              # nach einer Änderung am Spiel alle
python3 trailer/film.py pruefen [Einstellung …]  # Viertelsekunden aus den Aufnahmen
python3 trailer/film.py schnitt probe
python3 trailer/film.py gross --neu             # kompletter Dreh auf dem aktuellen Spiel
python3 trailer/film.py gross [Einstellung …]    # einzelne Einstellungen nachdrehen
python3 trailer/film.py pruefen gross [Einstellung …]
python3 trailer/film.py schnitt gross

Benötigt den Werkzeugbau, die importierten Spielgrafiken, xvfb-run, ffmpeg,
numpy und Pillow. Unter $ABLAGE liegen schaufenster/staende mit der Partie
trailer-tal1 bis trailer-tal7 und den daraus erspielten Ständen trailer3-*.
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
ENDE = 76
FPS = 30
EINZUG = 20  # Überlappung in Bildern, bis die erste Familie den Ofen heizt


def arbeitsort(stufe):
    return ZIEL / ("probe-4" if stufe == "probe" else "gross-3")


def sonnenlauf(von, bis, anzahl):
    # Die Spielspur verarbeitet alle vier Bilder einen Befehl. Für jede
    # Ausgabephase eine eigene Sonnenposition im Spiel berechnen lassen.
    return [f"licht {von + (bis - von) * i / (anzahl - 1):.5f}" for i in range(anzahl)]


def lesen():
    # Je Block: Name, Eintritt in den Schnitt, Spielstand. Die Befehle vor der Klappe
    # setzen den Blick und lassen das Bild zur Ruhe kommen. Eine Zeile mit + steht nach der Klappe.
    bilder = []
    text = SPUREN.read_text()
    for block in text.strip().split("\n\n"):
        kopf, *spur = block.splitlines()
        name, marke, stand = kopf.split()
        bilder.append((name, float(marke), stand, spur))
    for (name, start, stand, spur), ende in zip(bilder, [b[1] for b in bilder[1:]] + [ENDE]):
        lauf = [z.split() for z in spur if z.startswith("sonne ")]
        vor = [z for z in spur if not z.startswith(("+", "sonne "))]
        nach = [z[1:] for z in spur if z.startswith("+")]
        # In einer Mausspur verstreicht schon während des Klickens Zeit.
        pause = sum(int(z.split()[1]) for z in nach if z.startswith("warte "))
        rest = round(FPS * ende) - round(FPS * start) + 6 - pause
        if lauf:
            (_, von, bis), = lauf
            assert not nach
            # Bei der Schlussfahrt bleibt die Welt in Echtzeit. Nur die
            # Sonne steigt im Takt der Befehle über den Kamm.
            fahrt = any(z.startswith("fahrt ") for z in vor)
            anzahl = rest - 6
            nach = sonnenlauf(float(von), float(bis), anzahl // 4 if fahrt else anzahl)
            if name == "haus":
                # Am Bau von Haus 13 ruhen die Hände nach dem Sockel
                # (Spielsekunde 15–28) und unter dem Dach (37–63).
                # Dort schnell durch, die sichtbaren Arbeitsschritte dehnen.
                for bild, tempo in [(8, 3), (22, 8.8), (33, .88), (74, .58),
                                    (108, 6), (119, 3.65), (136, 1)]:
                    nach[bild] = f"tempo {tempo}"
                # Nur die Pause unter dem gedeckten Dach überspringen.
                # Dazwischen ziehen die Schatten wie zuvor weiter.
                for bild in (110, 112, 114, 116):
                    nach[bild] = "lauf 4.5"
            rest = 8 + (4 * EINZUG if name == "haus" else 0)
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


def bildzahl(pfad):
    return int(sp.check_output(["ffprobe", "-v", "error", "-select_streams", "v:0",
                                "-show_entries", "stream=nb_frames", "-of", "csv=p=0", pfad]))


def vorhanden(datei, text, anzahl):
    # Die letzte Wartezeit liefert nur Nachlauf. Solange die Klappe, alle
    # Aktionen und die nötigen Bilder stimmen, darf der Schnitt sie kürzen.
    spur = datei.with_suffix(".spur")
    return (datei.is_file() and spur.is_file()
            and spur.read_text().splitlines()[:-2] == text.splitlines()[:-2]
            and bildzahl(datei) >= anzahl)


def drehen(ziel, name, stand, text, mass, anzahl, schnell=False, neu=False):
    datei = ziel / f"{name}.mp4"
    spur = ziel / f"{name}.spur"
    if not neu and vorhanden(datei, text, anzahl):
        return datei
    roh = ziel / f"{name}.neu.mp4"
    auftrag = ziel / f"{name}.neu.spur"
    auftrag.write_text(text)
    env = dict(os.environ, GROESSE=mass, BILDER=str(FPS), EILE="veryfast", CRF="14", SPIEL="1")
    # film.sh kann auch nach einem Abbruch das angefangene AVI noch wandeln.
    # Nur eine vollständige Aufnahme mit gültiger Klappe ersetzt die alte.
    for _ in range(2):
        belichtung = sp.run(["werkzeug/dran", "spiel", "./film.sh", auftrag, roh, *laden(stand, ziel)],
                            env=env, cwd=SPIEL, text=True, stdout=sp.PIPE)
        print(belichtung.stdout, flush=True)
        if (belichtung.returncode == 0 and "SPUR los" in belichtung.stdout
                and "brach ab" not in belichtung.stdout and "SPUR ERROR" not in belichtung.stdout
                and bildzahl(roh) >= anzahl * (4 if schnell else 1)):
            break
    else:
        raise RuntimeError(f"{name}: Aufnahme fehlt oder ist unvollständig")
    if schnell:
        # Nur die zweite Belichtung je Vierergruppe. Alle Lichtstimmungen
        # und alle Schatten hat das Spiel selbst gerechnet.
        zeit = ziel / f"{name}.zeit.mp4"
        sp.run(["werkzeug/dran", "spiel", *FF, "-threads", "2", "-i", roh,
                "-vf", f"select='eq(mod(n,4),1)',setpts=N/({FPS}*TB)", "-an", "-c:v",
                "libx264", "-threads", "4", "-preset", "fast", "-crf", "14",
                "-color_range", "pc", "-pix_fmt", "yuvj420p", zeit], cwd=SPIEL, check=True)
        zeit.replace(roh)
    if bildzahl(roh) < anzahl:
        raise RuntimeError(f"{name}: Belichtungen fehlen")
    roh.replace(datei)
    auftrag.replace(spur)
    return datei


def aufnahme(stufe, namen, neu=False):
    ziel = arbeitsort(stufe)
    ziel.mkdir(parents=True, exist_ok=True)
    klein = stufe == "probe"
    if not os.environ.get("LIVE_HEIM"):
        raise SystemExit("Für diesen Dreh ein eigenes LIVE_HEIM setzen.")
    for name, a, b, stand, text in lesen():
        if stand == "-" or namen and name not in namen:
            continue
        print(f"{name} {a:.2f}–{b:.2f} s", flush=True)
        anzahl = round(b * FPS) - round(a * FPS)
        mass = "1280x720" if klein else "1920x1080"
        if name == "urteil":
            mass = "2240x1080" if klein else "4480x2160"
        elif name == "antwort":
            mass = "1920x1080" if klein else "3840x2160"
        if name == "tal":
            from zeitraffer import tal
            tal(ziel, text, mass, anzahl, neu=neu or bool(namen))
        else:
            if name == "haus":
                anzahl += EINZUG
            schnell = "\nlos\nlicht " in text and "\nfahrt " not in text
            drehen(ziel, name, stand, text, mass, anzahl, schnell=schnell, neu=neu or bool(namen))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("befehl", choices=["probe", "gross", "pruefen", "schnitt"])
    parser.add_argument("auswahl", nargs="*")
    parser.add_argument("--neu", action="store_true", help="Auch unveränderte Spuren neu aufnehmen")
    args = parser.parse_args()
    if args.befehl == "schnitt":
        if args.auswahl not in (["probe"], ["gross"]):
            parser.error("schnitt probe oder schnitt gross")
    else:
        namen = args.auswahl
        if args.befehl == "pruefen" and namen[:1] == ["gross"]:
            namen = namen[1:]
        fremd = set(namen) - {n for n, _, _, stand, _ in lesen() if stand != "-"}
        if fremd:
            parser.error(f"Unbekannte Einstellungen: {fremd}")
    if args.befehl in ("probe", "gross"):
        aufnahme(args.befehl, args.auswahl, args.neu)
    elif "spiel" not in os.environ.get("SCHON_DRAN", "").split():
        # Auch die Ausspielung teilt sich die Maschine mit den anderen Läufen.
        import sys
        sp.run([SPIEL / "werkzeug/dran", "spiel", sys.executable, Path(__file__).resolve(),
                args.befehl, *args.auswahl], check=True)
    elif args.befehl == "pruefen":
        from schnitt import pruefen
        pruefen(namen, "gross" if args.auswahl[:1] == ["gross"] else "probe")
    else:
        from schnitt import schneiden
        schneiden(args.auswahl[0])
