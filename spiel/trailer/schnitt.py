"""Bildgenauer Schnitt, Wendelins Einblendungen und Bogen mit Zeitmarken."""
import subprocess as sp

from PIL import Image, ImageDraw, ImageFilter, ImageFont

from film import EINZUG, ENDE, FF, FPS, SPIEL, ZIEL, arbeitsort, bildzahl, lesen, vorhanden
from ton import mischen

# Alle Maße der Titel beziehen sich auf das 1080p-Bild. Die Maus bedient
# das vollständige Spiel. Im Film bleiben Frage, Wahl und die beiden Leute.
RAHMEN = {"urteil": (1376, 774, 0, 180), "antwort": (1056, 594, 452, 292)}
SCHRIFT = SPIEL / "godot/tafel/schrift"
TEXTE = [
    ("gruss", .08, 3.91, "Willkommen, Herrschaft!", 916),
    ("zeichen", 1.1, 7.72, None, 0),
    ("frage", 29, 31.48, "Was soll ich ihnen sagen?", 145),
    ("frost", 39.55, 43.1, "Das Brennholz geht zur Neige.", 144),
    ("ruf", 56, 58.1, "Herrschaft, wacht auf!", 141),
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
    elif name == "zeichen":
        unclutter(1734, 1000)
    else:
        text(zeile, 960, y, schrift("Alegreya", 91 if name == "gruss" else 85, 625))
    bild.save(datei)


def kontaktbogen(film, ziel):
    w, h, steg, spalten = 320, 180, 25, 8
    zeilen = (ENDE * 2 + spalten - 1) // spalten
    bogen = Image.new("RGB", ((w+2)*spalten, (h+steg)*zeilen), "#14211e")
    stift = ImageDraw.Draw(bogen)
    font = schrift("SourceSans3", 18, 600)
    folge = list(lesen())
    with sp.Popen([*FF, "-threads", "2", "-i", film, "-filter_threads", "2", "-vf",
                   f"select='not(mod(n,{FPS//2}))',scale={w}:{h}:flags=area", "-fps_mode", "passthrough",
                   "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=sp.PIPE) as bilder:
        for i in range(ENDE * 2):
            x, y = (i % spalten)*(w+2), (i // spalten)*(h+steg)
            bogen.paste(Image.frombytes("RGB", (w, h), bilder.stdout.read(w*h*3)), (x, y))
            name = next(n for n, a, b, *_ in folge if a <= i/2 < b)
            stift.text((x+7, y+h+1), f"{i//120:02}:{i//2%60:02},{5*(i%2)}", "#ffe4a8", font)
            stift.text((x+100, y+h+1), name, "#edf3eb", font)
        if bilder.stdout.read(1) or bilder.wait():
            raise RuntimeError("Fehler beim Lesen des Films")
    bogen.save(ziel, quality=94, subsampling=0)


def schneiden(stufe):
    klein = stufe == "probe"
    mass = "1280x720" if klein else "1920x1080"
    ort = arbeitsort(stufe)
    name = "roh-3" if klein else "trailer-3"
    ausgabe = ort / "schnitt.mp4"
    ton = ort / "ton.wav"
    mischen(ton)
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
        rand = ""
        if n in RAHMEN:
            rand = "crop=" + ":".join(str(v if klein else 2*v) for v in RAHMEN[n]) + ","
        # JPEG-Pegel und Farbmatrix des Spiels vor der Schrift in HD-Video umrechnen.
        kette.append(f"[{nr}:v]trim=end_frame={anzahl},setpts=PTS-STARTPTS,{rand}"
                     f"scale={mass}:flags=lanczos:in_range=full:out_range=tv:"
                     f"in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p,setsar=1[v{i}]")
        if n == "einzug":
            # Der Bau und die Hausvergabe sind zwei Aufnahmen am selben
            # Ort. Die letzten acht Bilder decken sich im Sonnenstand.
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
            "-color_trc", "bt709", "-color_primaries", "bt709", "-c:v", "libx264", "-threads", "5",
            "-preset", "fast" if klein else "slow", "-crf", "16" if klein else "18",
            "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", ausgabe], check=True)
    if bildzahl(ausgabe) != ENDE * FPS:
        raise RuntimeError("Länge des Films stimmt nicht")
    kontaktbogen(ausgabe, ort / "bogen.jpg")
    ausgabe.replace(ZIEL / (name + ".mp4"))
    (ort / "bogen.jpg").replace(ZIEL / (name + "-bogen.jpg"))
