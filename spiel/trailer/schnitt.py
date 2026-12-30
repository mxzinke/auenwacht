"""Bildgenauer Schnitt auf den Kamerafahrten, drei Schrifteinblendungen und Ausspielung."""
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
    titel(ort / "tag.png", [("1. April 1404", 960, 890, 80, 550, "#fff1cb")])
    titel(ort / "frost.png", [("Reicht das Holz?", 960, 890, 80, 550, "#fff1cb")])
    titel(ort / "name.png", [
        ("Unclutter", 960, 332, 54, 600, "#ffe4a8"),
        ("Auenwacht", 960, 487, 194, 750, "#fff0bc"),
        ("Alpha für Mac, Windows und Linux", 960, 658, 56, 575, "#fff6de")])
    bilder = []
    filterkette = []
    for i, (name, a, b, _, _) in enumerate(lesen(klein)):
        pfad = ort / f"{name}.mp4"
        n = round(b * fps) - round(a * fps)
        laenge = sp.check_output(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                                  "stream=nb_frames", "-of", "csv=p=0", pfad])
        if int(laenge) < n:
            raise RuntimeError(f"{name}: nur {int(laenge)} von {n} Bildern")
        bilder += ["-threads", "1", "-i", pfad]
        filterkette.append(f"[{i}:v]trim=end_frame={n},setpts=PTS-STARTPTS[v{i}]")
    count = len(filterkette)
    filterkette.append("".join(f"[v{i}]" for i in range(count)) + f"concat=n={count}:v=1:a=0,fps={fps}[schnitt]")
    vorher = "schnitt"
    for i, (datei, a, b) in enumerate([("tag", .25, 3.2), ("frost", 46.7, 50.85), ("name", 75.9, 80.95)]):
        bilder += ["-framerate", str(fps), "-i", ort / (datei + ".png")]
        filterkette.append(f"[{count+i}:v]scale={mass}:flags=lanczos,format=rgba,loop=-1:1:0,"
                           f"fade=in:st={a}:d=0.55:alpha=1,fade=out:st={b}:d=0.7:alpha=1[{datei}]")
        filterkette.append(f"[{vorher}][{datei}]overlay=shortest=1[o{i}]")
        vorher = f"o{i}"
    # Godots AVI liefert volle JPEG-Pegel. Beide H.264-Fassungen bekommen
    # Videopegel und die HD-Farbmatrix, auch bei schwarzen Blenden.
    filterkette.append(f"[{vorher}]fade=in:d=0.23,fade=out:st=81.2:d=0.8,"
                       "scale=in_range=full:out_range=tv:in_color_matrix=bt601:out_color_matrix=bt709,"
                       "format=yuv420p[v]")
    farbe = ["-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709"]
    sp.run([*FF, *bilder, "-i", ZIEL / "ton.wav", "-filter_complex_threads", "3",
            "-filter_complex", ";".join(filterkette), "-map", "[v]", "-map", f"{count+3}:a", *farbe,
            "-c:v", "libx264", "-threads", "5", "-preset", "fast" if klein else "slow",
            "-crf", "16" if klein else "18", "-maxrate", "8400k", "-bufsize", "15600k",
            "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", film], check=True)
    bogen = ZIEL / ("roh-bogen.jpg" if klein else "bogen.jpg")
    sp.run([*FF, "-i", film, "-vf", "fps=2,scale=320:180,tile=10x17:padding=2:color=0x141d1b",
            "-frames:v", "1", "-q:v", "2", bogen], check=True)
    if not klein:
        sp.run([*FF, "-ss", "0.84", "-i", ort / "stadt.mp4", "-frames:v", "1", "-q:v", "1", ZIEL / "vorschau.jpg"], check=True)
        for nr in (1, 2):
            ziel = ["-an", "-f", "null", "-"] if nr == 1 else [ZIEL / "trailer-klein.mp4"]
            # Auch die kleine Fassung bekommt den unkomprimierten Ton.
            ton = [] if nr == 1 else ["-i", ZIEL / "ton.wav", "-map", "0:v", "-map", "1:a"]
            sp.run([*FF, "-i", film, *ton, "-vf", "scale=1280:720:flags=lanczos", *farbe,
                    "-c:v", "libx264", "-threads", "5", "-preset", "slow", "-b:v", "847k",
                    "-pass", str(nr), "-passlogfile", ort / "pass", "-c:a", "aac", "-b:a", "96k",
                    "-movflags", "+faststart", *ziel], check=True)
