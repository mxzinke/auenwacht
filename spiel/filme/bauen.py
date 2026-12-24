#!/usr/bin/env python3
"""Builds the whole film out of the running game.

  bauen.py                 records what is missing and joins it
  bauen.py 7-baum 11-markt records these anew and joins
  bauen.py --nur-schnitt   only joins

Needs a built game, ffmpeg and xvfb-run. Records in ~/.cache/auenwacht-ablage/film, about 15 to 40 minutes for everything.
"""
import gzip, os, subprocess, sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
ABLAGE = Path.home() / ".cache/auenwacht-ablage"
WERK = ABLAGE / "film"
ZIEL = ABLAGE / "zeigen"
MUSIK = HIER.parent / "godot/musik"
BLENDE = 0.5
MBYTE = 57
# name, village, first second, seconds, music from here on (a name of godot/musik)
SCHNITT = [
    ("1-anfang", "", 0.0, 13.4, "morgen"),
    ("2-tragen", "neu", 0.0, 3.8, None),
    ("3-huette", "neu", 0.0, 5.7, None),
    ("4-axt", "neu", 0.8, 6.2, None),
    ("5-tor", "tor", 0.2, 6.0, None),
    ("18-strasse", "mauer", 0.3, 8.0, "werktag"),
    ("19-pflaster", "mauer", 0.3, 4.6, None),
    ("6-stadt", "stufe4", 1.0, 8.0, None),
    ("7-baum", "hand", 1.6, 5.6, None),
    ("11-markt", "hand", 0.2, 6.0, None),
    ("20-regen", "mauer", 0.3, 4.8, None),
    ("21-ring", "mauer", 0.2, 9.0, None),
    ("24-bauen", "bau", 0.0, 5.6, None),
    ("17-runde", "tor", 0.0, 4.8, "abend"),
    ("22-tor", "wacht", 0.4, 4.8, None),
    ("23-sturm", "wacht", 0.3, 5.5, "kampf"),
    ("25-ramme", "wacht", 0.0, 3.6, None),
    ("26-wehrgang", "wacht", 0.5, 6.5, None),
    ("15-winter", "stufe4", 2.0, 7.0, "winter"),
]


# These pieces begin very softly, the film takes them a little later.
ANLAUF = {"werktag": 7, "abend": 4, "winter": 6}


def lauf(*a, **k):
    if subprocess.run([str(x) for x in a], **k).returncode:
        sys.exit(f"{a[0]} failed")


def nimm(name, stand):
    neu = WERK / "neu.json"
    spur = WERK / f"{name}.spur"
    spur.write_text((HIER / f"{name}.txt").read_text().replace("@NEU@", str(neu)))
    mehr = ["--titel", "--saat", "0"]
    if stand:
        p = neu
        if stand != "neu":
            p = WERK / f"{stand}.json"
            p.write_bytes(gzip.decompress((HIER / f"staende/{stand}.json.gz").read_bytes()))
        mehr = ["--stand", p]
    lauf(HIER.parent / "film.sh", spur, WERK / f"{name}.mp4", *mehr, env=os.environ | {"CRF": "14", "EILE": "fast"})


def schneide():
    ein, bild, ton, musik, t = [], [], [], [], 0.0
    n = len(SCHNITT)
    for i, (name, _, von, dauer, m) in enumerate(SCHNITT):
        ein += ["-ss", von, "-t", dauer, "-i", WERK / f"{name}.mp4"]
        bild.append(f"[{i}:v]setpts=PTS-STARTPTS,format=yuv420p,fps=30[b{i}]")
        # The sounds overlap like the pictures.
        ton.append(f"[{i}:a]asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d={BLENDE},afade=t=out:st={dauer - BLENDE:.2f}:d={BLENDE},adelay={round(t * 1000)}:all=1[t{i}]")
        if m:
            musik.append((m, t))
        t += dauer - BLENDE
    ende = t + BLENDE
    alt, t = "b0", 0.0
    for i in range(1, n):
        t += SCHNITT[i - 1][3] - BLENDE
        bild.append(f"[{alt}][b{i}]xfade=transition=fade:duration={BLENDE}:offset={t:.3f}[x{i}]")
        alt = f"x{i}"
    bild.append(f"[{alt}]fade=t=in:d=0.5,fade=t=out:st={ende - 1.2:.2f}:d=1.2[v]")
    for k, (m, von) in enumerate(musik):
        bis = musik[k + 1][1] + 1.2 if k + 1 < len(musik) else ende
        ein += ["-ss", ANLAUF.get(m, 0), "-t", f"{bis - von:.2f}", "-i", MUSIK / f"{m}.mp3"]
        ton.append(f"[{n + k}:a]aresample=48000,afade=t=in:d={0.3 if not k else 1.2},afade=t=out:st={bis - von - 1.6:.2f}:d=1.6,adelay={round(von * 1000)}:all=1[t{n + k}]")
    alle = n + len(musik)
    # The village a little louder than in the game, so that it is heard beside the music.
    laut = " ".join(["1.6"] * n + ["0.75"] * len(musik))
    ton.append("".join(f"[t{i}]" for i in range(alle)) + f"amix=inputs={alle}:normalize=0:duration=longest:weights={laut},loudnorm=I=-17:TP=-1.5:LRA=11,aresample=48000,afade=t=out:st={ende - 1.5:.2f}:d=1.5[a]")
    netz = ";".join(bild + ton)
    ZIEL.mkdir(parents=True, exist_ok=True)
    aus = ZIEL / "auenwacht-film.mp4"
    rate = int(MBYTE * 8e6 / ende - 170e3)
    gemein = ["ffmpeg", "-v", "error", "-y", *ein, "-filter_complex", netz, "-map", "[v]", "-t", f"{ende:.2f}", "-c:v", "libx264", "-preset", "slow", "-b:v", rate, "-maxrate", rate * 2, "-bufsize", rate * 4, "-pix_fmt", "yuv420p"]
    lauf(*gemein, "-map", "[a]", "-c:a", "aac", "-pass", 1, "-passlogfile", WERK / "pass", "-f", "null", "/dev/null")
    lauf(*gemein, "-map", "[a]", "-c:a", "aac", "-b:a", "160k", "-pass", 2, "-passlogfile", WERK / "pass", "-movflags", "+faststart", aus)
    print(f"{aus}: {ende:.1f} s, {aus.stat().st_size / 1e6:.1f} MB")
    bogen(aus)


# Twelve stills: segment and the second inside the cut.
BOGEN = [("1-anfang", 12.8), ("3-huette", 4.0), ("5-tor", 4.0), ("18-strasse", 5.2), ("19-pflaster", 2.0), ("6-stadt", 3.0), ("11-markt", 3.0), ("20-regen", 2.0), ("21-ring", 6.5), ("17-runde", 2.5), ("26-wehrgang", 5.5), ("15-winter", 6.5)]


def bogen(film):
    ab, t = {}, 0.0
    for name, _, _, dauer, _ in SCHNITT:
        ab[name] = t
        t += dauer - BLENDE
    bilder = []
    for k, (name, s) in enumerate(BOGEN):
        bilder.append(WERK / f"bogen{k:02}.png")
        lauf("ffmpeg", "-v", "error", "-y", "-ss", f"{ab[name] + s:.2f}", "-i", film, "-frames:v", 1, "-vf", "scale=800:-1", bilder[-1])
    lauf("montage", *bilder, "-tile", "3x4", "-geometry", "+6+6", "-background", "#1c1712", "-quality", 88, ZIEL / "film-bogen.jpg")


if __name__ == "__main__":
    WERK.mkdir(parents=True, exist_ok=True)
    wahl = [a for a in sys.argv[1:] if not a.startswith("-")]
    if "--nur-schnitt" not in sys.argv:
        for name, stand, *_ in SCHNITT:
            if name in wahl or not wahl and not (WERK / f"{name}.mp4").exists():
                nimm(name, stand)
    schneide()
