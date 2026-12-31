"""Bildgenauer Schnitt auf den Kamerafahrten, Schrifteinblendungen und Ausspielung."""
import subprocess as sp
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from film import FF, SPIEL, ZIEL, lesen
from ton import mischen


def titel(datei, zeilen):
    bild = Image.new("RGBA", (1920, 1080))
    for wort, x, y, groesse, gewicht, farbe in zeilen:
        schrift = ImageFont.truetype(SPIEL / "godot/tafel/schrift/Alegreya.ttf", groesse)
        schrift.set_variation_by_axes([gewicht])
        maske = Image.new("L", bild.size)
        ImageDraw.Draw(maske).text((x, y + 5), wort, 245, font=schrift, anchor="mm", stroke_width=4)
        schatten = Image.new("RGBA", bild.size, "#101a1a")
        schatten.putalpha(maske.filter(ImageFilter.GaussianBlur(8)))
        bild.alpha_composite(schatten)
        ImageDraw.Draw(bild).text((x, y), wort, farbe, font=schrift, anchor="mm",
                                  stroke_width=2, stroke_fill="#392619")
    bild.save(datei)


def schneiden(stufe):
    klein = stufe == "probe"
    fps = 15 if klein else 30
    mass = "640x360" if klein else "1920x1080"
    ort = ZIEL / stufe
    film = ZIEL / ("roh.mp4" if klein else "trailer.mp4")
    mischen()
    # Zeit bis zum vollständigen Verschwinden der Schrift, in Sekunden.
    texte = [
        ("rueckblick", 4.12, 5.94, [("Dreieinhalb Jahre früher", 960, 514, 105, 600, "#ffe9ba")]),
        ("lager", 6.85, 11.72, [("Acht Leute. Und ein Haus zu wenig.", 960, 894, 88, 600, "#fff1cb")]),
        ("bitte", 28.12, 30.1, [("Mach es mal allen recht.", 960, 147, 90, 600, "#fff1cb")]),
        ("frost", 36.87, 39.95, [("Reicht das Holz?", 960, 150, 96, 600, "#fff1cb")]),
        ("name", 63.53, 67.74, [
            ("Unclutter", 960, 332, 58, 600, "#ffe4a8"),
            ("Auenwacht", 960, 487, 194, 750, "#fff0bc"),
            ("Alpha für Mac, Windows und Linux", 960, 658, 62, 575, "#fff6de")]),
    ]
    # Ausschnitte in Pixeln eines 1080p-Fensters. Im fertigen Film
    # kommen diese drei Einstellungen aus einem doppelt so großen Bild.
    rahmen = {"urteil": (992, 558, 0, 352), "antwort": (832, 468, 520, 298), "steuer": (1216, 684, 342, 220)}
    bilder = []
    filterkette = []
    for i, (name, a, b, stand, _) in enumerate(lesen()):
        pfad = ort / f"{name}.mp4"
        n = round(b * fps) - round(a * fps)
        if stand == "-":
            filterkette.append(f"color=black:s={mass}:r={fps},format=yuvj420p,trim=end_frame={n}[v{i}]")
            continue
        laenge = sp.check_output(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                                  "stream=nb_frames", "-of", "csv=p=0", pfad])
        if int(laenge) < n:
            raise RuntimeError(f"{name}: nur {int(laenge)} von {n} Bildern")
        eingang = len(bilder)
        bilder.append(pfad)
        zusatz = ""
        if name in rahmen:
            rand = ":".join(str(v if klein else 2 * v) for v in rahmen[name])
            zusatz = f"crop={rand},scale={mass}:flags=lanczos:in_range=full:out_range=full,setsar=1,"
        filterkette.append(f"[{eingang}:v]trim=end_frame={n},{zusatz}setpts=PTS-STARTPTS[v{i}]")
    count = len(filterkette)
    eingaben = [wort for pfad in bilder for wort in ("-threads", "1", "-i", pfad)]
    filterkette.append("".join(f"[v{i}]" for i in range(count)) + f"concat=n={count}:v=1:a=0,fps={fps}[schnitt]")
    vorher = "schnitt"
    for i, (datei, a, b, zeilen) in enumerate(texte):
        png = ort / (datei + ".png")
        titel(png, zeilen)
        eingaben += ["-framerate", str(fps), "-i", png]
        dauer = .38 if b - a > 3 else .15
        filterkette.append(f"[{len(bilder)+i}:v]scale={mass}:flags=lanczos,format=rgba,loop=-1:1:0,"
                           f"fade=in:st={a}:d={dauer}:alpha=1,fade=out:st={b-dauer}:d={dauer}:alpha=1[{datei}]")
        filterkette.append(f"[{vorher}][{datei}]overlay=shortest=1[o{i}]")
        vorher = f"o{i}"
    # Godots AVI liefert volle JPEG-Pegel. Beide H.264-Fassungen bekommen
    # Videopegel und die HD-Farbmatrix, auch bei schwarzen Blenden.
    filterkette.append(f"[{vorher}]fade=out:st=67.42:d=0.58,"
                       "scale=in_range=full:out_range=tv:in_color_matrix=bt601:out_color_matrix=bt709,"
                       "format=yuv420p[v]")
    farbe = ["-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709"]
    sp.run([*FF, *eingaben, "-i", ZIEL / "ton.wav", "-filter_complex_threads", "3",
            "-filter_complex", ";".join(filterkette), "-map", "[v]", "-map", f"{len(bilder)+len(texte)}:a", *farbe,
            "-c:v", "libx264", "-threads", "5", "-preset", "fast" if klein else "slow",
            "-crf", "16" if klein else "18", "-maxrate", "9900k", "-bufsize", "15600k",
            "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", film], check=True)
    bogen = ZIEL / ("roh-bogen.jpg" if klein else "bogen.jpg")
    sp.run([*FF, "-i", film, "-vf", "fps=2,scale=320:180,tile=8x17:padding=2:color=0x141d1b",
            "-frames:v", "1", "-q:v", "2", bogen], check=True)
    if not klein:
        sp.run([*FF, "-ss", "0.77", "-i", ort / "stoss.mp4", "-frames:v", "1", "-q:v", "1", ZIEL / "vorschau.jpg"], check=True)
        for nr in (1, 2):
            ziel = ["-an", "-f", "null", "-"] if nr == 1 else [ZIEL / "trailer-klein.mp4"]
            # Auch die kleine Fassung bekommt den unkomprimierten Ton.
            ton = [] if nr == 1 else ["-i", ZIEL / "ton.wav", "-map", "0:v", "-map", "1:a"]
            sp.run([*FF, "-i", film, *ton, "-vf", "scale=1280:720:flags=lanczos", *farbe,
                    "-c:v", "libx264", "-threads", "5", "-preset", "slow", "-b:v", "1010k",
                    "-pass", str(nr), "-passlogfile", ort / "pass", "-c:a", "aac", "-b:a", "96k",
                    "-movflags", "+faststart", *ziel], check=True)
