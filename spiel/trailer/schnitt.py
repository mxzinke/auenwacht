"""Bildgenauer Schnitt, Wendelins Einblendungen und Bogen mit Zeitmarken."""
import subprocess as sp
from tempfile import TemporaryDirectory

from PIL import Image, ImageDraw, ImageFilter, ImageFont

from film import EINZUG, ENDE, FF, FPS, SPIEL, ZIEL, arbeitsort, bildzahl, lesen, vorhanden
from ton import mischen

# Alle Maße der Titel beziehen sich auf das 1080p-Bild. Die Maus bedient
# das vollständige Spiel. Im Film bleiben Frage, Wahl und die beiden Leute.
RAHMEN = {"urteil": (1376, 774, 0, 180), "antwort": (1056, 594, 452, 292)}
SCHRIFT = SPIEL / "godot/tafel/schrift"
TEXTE = [
    ("gruss", .08, 3.91, "Willkommen, Herrschaft!", 270),
    ("frage", 30.667, 32.6, "Was soll ich ihnen sagen?", 145),
    ("frost", 39.55, 43.1, "Das Brennholz geht zur Neige.", 144),
    ("ruf", 56, 57.8, "Herrschaft, wacht auf!", 865),
    ("titel", 69.68, 75.58, None, 0),
]


def schrift(name, groesse, gewicht):
    font = ImageFont.truetype(SCHRIFT / f"{name}.ttf", groesse)
    font.set_variation_by_axes([gewicht])
    return font


def titel(datei, name, zeile, y):
    bild = Image.new("RGBA", (1920, 1080))

    def text(wort, x, y, font, farbe="#fff3d4", rand=2):
        maske = Image.new("L", bild.size)
        ImageDraw.Draw(maske).text((x, y + 4), wort, 250, font=font, anchor="mm", stroke_width=rand+3)
        schatten = Image.new("RGBA", bild.size, "#17130f")
        schatten.putalpha(maske.filter(ImageFilter.GaussianBlur(7)))
        bild.alpha_composite(schatten)
        ImageDraw.Draw(bild).text((x, y), wort, farbe, font=font, anchor="mm",
                                  stroke_width=rand, stroke_fill="#392619")

    def unclutter(mitte, y):
        # Vektormaße aus der 160er Vorlage von Unclutter. Erst bei der
        # Ausgabe auf 4 % Bildhöhe rastern, auch die runden Linienenden.
        zeichen = Image.new("RGBA", (640, 640))
        stift = ImageDraw.Draw(zeichen)
        stift.rounded_rectangle((0, 0, 639, 639), 144, "#2a5b44")
        stift.ellipse((216, 136, 424, 344), "white")
        stift.rounded_rectangle((160, 416, 480, 448), 16, "white")
        font = schrift("SourceSans3", 42, 650)
        breite = round(font.getlength("Unclutter"))
        x = mitte - (44+14+breite)//2
        text("Unclutter", x+58+breite//2, y-1, font, "#fff8e9", 1)
        bild.alpha_composite(zeichen.resize((44, 44), Image.Resampling.LANCZOS), (x, y-22))

    if name == "titel":
        text("Auenwacht", 960, 435, schrift("Alegreya", 207, 725), "#fff0bc", 3)
        text("Alpha für Mac, Windows und Linux", 960, 613, schrift("Alegreya", 65, 600))
        unclutter(960, 747)
    else:
        text(zeile, 960, y, schrift("Alegreya", 91 if name == "gruss" else 85, 625))
    bild.save(datei)


def ausschnitt(name):
    if name not in RAHMEN:
        return ""
    # Probe und große Aufnahme dürfen im Rohschnitt zusammenlaufen.
    return "crop=" + ":".join(f"{v}*ih/1080" for v in RAHMEN[name]) + ","


def pruefen(namen, stufe):
    """Alle Viertelsekunden vor Schrift und Blenden, dazu das letzte Bild."""
    ziel = ZIEL / "befunde" / ("trailer-3" if stufe == "gross" else "roh-4")
    ziel.mkdir(exist_ok=True, parents=True)
    w, h = 544, 306
    font = schrift("SourceSans3", 20, 600)
    for name, a, b, stand, _ in lesen():
        if stand == "-" or namen and name not in namen:
            continue
        anfang, ende = round(a*FPS), round(b*FPS)
        anzahl = ende - anfang + (EINZUG if name == "haus" else 0)
        folge = [round(i*FPS/4) for i in range(anzahl) if round(i*FPS/4) < anzahl]
        if folge[-1] != anzahl - 1:
            folge.append(anzahl - 1)
        bilder = "+".join(f"eq(n,{n})" for n in folge)
        kette = f"select='{bilder}',{ausschnitt(name)}scale={w}:{h}:flags=area"
        ort = arbeitsort(stufe) / f"{name}.mp4"
        spalten = min(4, len(folge))
        zeilen = (len(folge) + spalten - 1) // spalten
        bogen = Image.new("RGB", (w*spalten, (h+27)*zeilen), "#122321")
        stift = ImageDraw.Draw(bogen)
        with sp.Popen([*FF, "-threads", "2", "-i", ort, "-filter_threads", "1", "-vf", kette,
                       "-fps_mode", "passthrough", "-an", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                      stdout=sp.PIPE) as film:
            for i, n in enumerate(folge):
                x, y = i % spalten * w, i // spalten * (h+27)
                bogen.paste(Image.frombytes("RGB", (w, h), film.stdout.read(w*h*3)), (x, y))
                quelle = stand[1:]
                if name == "haus" and n >= ende - anfang:
                    quelle += " · Blende"
                if name == "tal":
                    from zeitraffer import TAGE
                    i = n * len(TAGE) // anzahl
                    quelle = "Tag " + " / ".join(map(str, TAGE[i:i+2]))
                zeile = f"{(anfang+n)/FPS:.2f} s    {name}  ·  Bild {n}   ·   {quelle}"
                stift.text((x+6, y+h), zeile, fill="#ffebc1", font=font)
            if film.stdout.read(1) or film.wait():
                raise RuntimeError(f"{name}: Fehler beim Lesen der Bilder")
        bogen.save(ziel / f"{name}.jpg", quality=94, subsampling=0)
        print(name, len(folge), flush=True)


def kontaktbogen(film, ziel, viertel):
    w, h, steg, spalten = 320, 180, 25, 8
    # 30 B/s ergeben abwechselnd acht und sieben Bilder je Viertelsekunde.
    pro_s = 4 if viertel else 2
    auswahl = f"not(mod(n,{FPS//2}))"
    if viertel:
        auswahl += f"+eq(mod(n,{FPS//2}),{round(FPS/4)})"
    zeilen = (ENDE * pro_s + spalten - 1) // spalten
    bogen = Image.new("RGB", ((w+2)*spalten, (h+steg)*zeilen), "#14211e")
    stift = ImageDraw.Draw(bogen)
    font = schrift("SourceSans3", 18, 600)
    folge = list(lesen())
    with sp.Popen([*FF, "-threads", "2", "-i", film, "-filter_threads", "2", "-vf",
                   f"select='{auswahl}',scale={w}:{h}:flags=area", "-fps_mode", "passthrough",
                   "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=sp.PIPE) as bilder:
        for i in range(ENDE * pro_s):
            x, y = (i % spalten)*(w+2), (i // spalten)*(h+steg)
            bogen.paste(Image.frombytes("RGB", (w, h), bilder.stdout.read(w*h*3)), (x, y))
            sek, bruch = divmod(i, pro_s)
            name = next(n for n, a, b, *_ in folge if a <= i/pro_s < b)
            stift.text((x+7, y+h+1), f"{sek//60:02}:{sek%60:02},{100*bruch//pro_s:02}", "#ffe4a8", font)
            stift.text((x+100, y+h+1), name, "#edf3eb", font)
        if bilder.stdout.read(1) or bilder.wait():
            raise RuntimeError("Fehler beim Lesen des Films")
    bogen.save(ziel, quality=94, subsampling=0)


def versand(film, ton, ort):
    # Die stark bewegten Bauphasen brauchen mehr Platz als die ruhigen
    # Bilder. Zwei Durchgänge verteilen das Bitbudget über den ganzen Film.
    klein = ort / "klein.mp4"
    with TemporaryDirectory(dir=ort) as arbeit:
        quelle = [*FF, "-threads", "2", "-i", film]
        video = ["-map", "0:v", "-filter_threads", "2", "-vf", "scale=1280:720:flags=lanczos",
                 "-c:v", "libx264", "-threads", "4", "-preset", "slow", "-b:v", "900k",
                 "-pix_fmt", "yuv420p", "-passlogfile", arbeit + "/lauf"]
        sp.run([*quelle, *video, "-pass", "1", "-an", "-f", "null", "-"], check=True)
        sp.run([*quelle, "-i", ton, *video, "-pass", "2", "-map", "1:a", "-c:a", "aac",
                "-b:a", "96k", "-movflags", "+faststart", klein], check=True)
    if bildzahl(klein) != ENDE * FPS or klein.stat().st_size >= 9_800_000:
        raise RuntimeError("Versandfassung zu groß oder unvollständig")
    klein.replace(ZIEL / "trailer-3-klein.mp4")


def vorschau(film, ort):
    bild = ort / "vorschau.jpg"
    sp.run([*FF, "-ss", "55.8", "-threads", "2", "-i", film, "-frames:v", "1",
            "-filter_threads", "2", "-vf", "scale=in_color_matrix=bt709:out_color_matrix=bt601:"
            "in_range=tv:out_range=full", "-pix_fmt", "yuvj444p", "-q:v", "1", bild], check=True)
    bild.replace(ZIEL / "vorschau-3.jpg")


def schneiden(stufe):
    klein = stufe == "probe"
    mass = "1280x720" if klein else "1920x1080"
    ort = arbeitsort(stufe)
    name = "roh-4" if klein else "trailer-3"
    ausgabe = ort / "schnitt.mp4"
    ton = ort / "ton.wav"
    mischen(ton, mit_musik=not klein)
    eingaben, kette, teile = [], [], []
    nr = 0
    for i, (n, a, b, stand, spur) in enumerate(lesen()):
        anzahl = round(b*FPS) - round(a*FPS)
        teile.append(f"[v{i}]")
        if stand == "-":
            kette.append(f"color=black:s={mass}:r={FPS},format=yuv420p,trim=end_frame={anzahl}[v{i}]")
            continue
        if n == "haus":
            bauzeit = anzahl
            anzahl += EINZUG
        pfad = ort / f"{n}.mp4"
        if not vorhanden(pfad, spur, anzahl):
            raise RuntimeError(f"{n}: Aufnahme aktualisieren")
        eingaben += ["-threads", "1", "-i", pfad]
        # JPEG-Pegel und Farbmatrix des Spiels vor der Schrift in HD-Video umrechnen.
        kette.append(f"[{nr}:v]trim=end_frame={anzahl},setpts=PTS-STARTPTS,{ausschnitt(n)}"
                     f"scale={mass}:flags=lanczos:in_range=full:out_range=tv:"
                     f"in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p,setsar=1[v{i}]")
        if n == "einzug":
            # Der Bau und die Hausvergabe sind zwei Aufnahmen am selben
            # Ort. Über die ganze Blende stimmt der Sonnenstand überein.
            einzug, haus = teile.pop(), teile.pop()
            kette.append(f"{haus}fps={FPS},format=yuv444p[bau]")
            kette.append(f"{einzug}fps={FPS},format=yuv444p[rauch]")
            kette.append(f"[bau][rauch]xfade=transition=fade:duration={EINZUG/FPS}:offset={bauzeit/FPS},"
                         "format=yuv420p[haus]")
            teile.append("[haus]")
        nr += 1
    kette.append("".join(teile)+f"concat=n={len(teile)}:v=1:a=0,fps={FPS}[schnitt]")
    vorher = "schnitt"
    for i, (datei, a, b, zeile, y) in enumerate(TEXTE):
        png = ort / (datei + ".png")
        titel(png, datei, zeile, y)
        eingaben += ["-framerate", str(FPS), "-i", png]
        dauer = .48 if b-a > 3 else .22
        kette.append(f"[{nr}:v]scale={mass}:flags=lanczos:out_color_matrix=bt709,format=yuva420p,"
                     f"loop={round((b-a)*FPS)-1}:1:0,fade=in:d={dauer}:alpha=1,"
                     f"fade=out:st={b-a-dauer}:d={dauer}:alpha=1,setpts=PTS+{a}/TB[schrift{i}]")
        kette.append(f"[{vorher}][schrift{i}]overlay=eof_action=pass[o{i}]")
        vorher = f"o{i}"
        nr += 1
    kette.append(f"[{vorher}]fade=out:st=75.25:d=0.72[v]")
    sp.run([*FF, *eingaben, "-i", ton, "-filter_complex_threads", "3", "-filter_complex", ";".join(kette),
            "-map", "[v]", "-map", f"{nr}:a", "-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709",
            "-color_trc", "bt709", "-color_primaries", "bt709", "-c:v", "libx264", "-threads", "4",
            "-preset", "fast" if klein else "slow", "-crf", "16" if klein else "18",
            "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", ausgabe], check=True)
    if bildzahl(ausgabe) != ENDE * FPS:
        raise RuntimeError("Länge des Films stimmt nicht")
    kontaktbogen(ausgabe, ort / "bogen.jpg", viertel=not klein)
    if not klein:
        versand(ausgabe, ton, ort)
        vorschau(ausgabe, ort)
    ausgabe.replace(ZIEL / (name + ".mp4"))
    (ort / "bogen.jpg").replace(ZIEL / (name + "-bogen.jpg"))
