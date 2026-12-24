#!/usr/bin/env python3
"""Builds the whole film out of the running game.

  bauen.py                 records what is missing and joins it
  bauen.py 7-baum 11-markt records these anew and joins
  bauen.py --nur-schnitt   only joins

Needs a built game, ffmpeg and xvfb-run. Records in ~/.cache/auenwacht-ablage/film, half an hour for everything, two hours next to other helpers.
"""
import gzip, hashlib, math, os, subprocess, sys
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
    ("18-strasse", "mauer", 0.7, 8.4, "werktag"),
    ("19-pflaster", "mauer", 0.3, 4.6, None),
    ("6-stadt", "stufe4", 1.0, 8.0, None),
    ("7-baum", "hand", 1.6, 5.6, None),
    ("11-markt", "hand", 0.2, 5.0, None),
    ("20-regen", "mauer", 0.3, 4.8, None),
    ("21-ring", "mauer", 0.2, 9.0, None),
    ("24-bauen", "bau", 0.0, 4.4, None),
    ("17-runde", "tor", 0.0, 4.8, "abend"),
    ("22-tor", "wacht", 0.4, 4.8, None),
    ("23-sturm", "wacht", 0.3, 5.2, "kampf"),
    ("26-wehrgang", "wacht", 0.3, 5.0, None),
    ("25-ramme", "wacht", 0.9, 5.6, None),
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


FF = ["ffmpeg", "-nostdin", "-v", "error", "-y"]


def teile(guete):
    """Every scene and every fade is encoded alone, so that ffmpeg never holds more than one of them in memory."""
    ort = WERK / "teile"
    ort.mkdir(exist_ok=True)
    fertig, n = [], len(SCHNITT)

    def rechne(name, ein, netz, dauer):
        was = [*ein, "-filter_complex", netz, "-map", "[v]", "-frames:v", round(dauer * 30), "-an", "-c:v", "libx264", "-threads", 2, "-preset", "medium",
               "-crf", guete, "-maxrate", "9M", "-bufsize", "18M", "-pix_fmt", "yuv420p", "-video_track_timescale", 15360]
        # Named after what went in: a piece that has not changed is not encoded again.
        marke = hashlib.md5(repr([(str(x), x.stat().st_mtime) if isinstance(x, Path) else x for x in was]).encode()).hexdigest()[:10]
        fertig.append(ort / f"{name}-{marke}.mp4")
        if not fertig[-1].exists():
            halb = fertig[-1].with_suffix(".halb.mp4")
            lauf(*FF, "-threads", 2, *was, halb)
            halb.rename(fertig[-1])

    for i, (name, _, von, dauer, _) in enumerate(SCHNITT):
        ab, bis = von + BLENDE * (i > 0), von + dauer - BLENDE * (i < n - 1)
        netz = "[0:v]setpts=PTS-STARTPTS,fps=30,format=yuv420p"
        if i == 0:
            netz += ",fade=t=in:d=0.5"
        if i == n - 1:
            netz += f",fade=t=out:st={bis - ab - 1.2:.2f}:d=1.2"
        rechne(f"{i:02}-szene", ["-ss", f"{ab:.3f}", "-t", f"{bis - ab:.3f}", "-i", WERK / f"{name}.mp4"], netz + "[v]", bis - ab)
        if i < n - 1:
            nach, _, dann, *_ = SCHNITT[i + 1]
            ein = ["-ss", f"{bis:.3f}", "-t", BLENDE, "-i", WERK / f"{name}.mp4", "-ss", f"{dann:.3f}", "-t", BLENDE, "-i", WERK / f"{nach}.mp4"]
            glatt = "setpts=PTS-STARTPTS,fps=30,format=yuv420p"
            netz = f"[0:v]{glatt}[a];[1:v]{glatt}[b];[a][b]blend=all_expr='A*(1-(N+1)/{BLENDE * 30 + 1})+B*(N+1)/{BLENDE * 30 + 1}'[v]"
            rechne(f"{i:02}-blende", ein, netz, BLENDE)
    return fertig


def klang(ende, ziel):
    ein, ton, musik, t = [], [], [], 0.0
    n = len(SCHNITT)
    for i, (name, _, von, dauer, m) in enumerate(SCHNITT):
        ein += ["-ss", von, "-t", dauer, "-vn", "-i", WERK / f"{name}.mp4"]
        # The sounds overlap like the pictures.
        ton.append(f"[{i}:a]asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d={BLENDE},afade=t=out:st={dauer - BLENDE:.2f}:d={BLENDE},adelay={round(t * 1000)}:all=1[t{i}]")
        if m:
            musik.append((m, t))
        t += dauer - BLENDE
    for k, (m, von) in enumerate(musik):
        bis = musik[k + 1][1] + 1.2 if k + 1 < len(musik) else ende
        ein += ["-ss", ANLAUF.get(m, 0), "-t", f"{bis - von:.2f}", "-i", MUSIK / f"{m}.mp3"]
        ton.append(f"[{n + k}:a]aresample=48000,afade=t=in:d={0.3 if not k else 1.2},afade=t=out:st={bis - von - 1.6:.2f}:d=1.6,adelay={round(von * 1000)}:all=1[t{n + k}]")
    alle = n + len(musik)
    # The village a little louder than in the game, so that it is heard beside the music.
    laut = " ".join(["1.6"] * n + ["0.75"] * len(musik))
    ton.append("".join(f"[t{i}]" for i in range(alle)) + f"amix=inputs={alle}:normalize=0:duration=longest:weights={laut},loudnorm=I=-17:TP=-1.5:LRA=11,aresample=48000,afade=t=out:st={ende - 1.5:.2f}:d=1.5[a]")
    lauf(*FF, *ein, "-filter_complex_threads", 2, "-filter_complex", ";".join(ton), "-map", "[a]", "-t", f"{ende:.2f}", "-c:a", "aac", "-b:a", "160k", ziel)


def schneide():
    ende = sum(s[3] for s in SCHNITT) - BLENDE * (len(SCHNITT) - 1)
    ZIEL.mkdir(parents=True, exist_ok=True)
    aus, ton, guete = ZIEL / "auenwacht-film.mp4", WERK / "ton.m4a", 19
    klang(ende, ton)
    while True:
        alle = teile(guete)
        gross = (sum(t.stat().st_size for t in alle) + ton.stat().st_size) / 1e6
        if gross <= MBYTE:
            break
        guete += max(1, round(6 * math.log2(gross / MBYTE) + 0.5))
        print(f"{gross:.1f} MB, once more with crf {guete}", flush=True)
    liste = WERK / "teile.txt"
    liste.write_text("".join(f"file '{t}'\n" for t in alle))
    lauf(*FF, "-f", "concat", "-safe", 0, "-i", liste, "-i", ton, "-map", "0:v", "-map", "1:a", "-c", "copy", "-movflags", "+faststart", aus)
    print(f"{aus}: {ende:.1f} s, {aus.stat().st_size / 1e6:.1f} MB, crf {guete}")
    bogen(aus)


# Twelve stills: segment and the second inside the cut.
BOGEN = [("1-anfang", 12.8), ("3-huette", 4.0), ("5-tor", 4.0), ("18-strasse", 5.2), ("19-pflaster", 2.0), ("6-stadt", 3.0), ("11-markt", 3.0), ("20-regen", 3.4), ("21-ring", 6.5), ("17-runde", 2.5), ("26-wehrgang", 1.5), ("15-winter", 5.6)]


def bogen(film):
    ab, t = {}, 0.0
    for name, _, _, dauer, _ in SCHNITT:
        ab[name] = t
        t += dauer - BLENDE
    bilder = []
    for k, (name, s) in enumerate(BOGEN):
        bilder.append(WERK / f"bogen{k:02}.png")
        lauf(*FF, "-ss", f"{ab[name] + s:.2f}", "-i", film, "-frames:v", 1, "-vf", "scale=800:-1", bilder[-1])
    lauf("montage", *bilder, "-tile", "3x4", "-geometry", "+6+6", "-background", "#1c1712", "-quality", 88, ZIEL / "film-bogen.jpg")


if __name__ == "__main__":
    WERK.mkdir(parents=True, exist_ok=True)
    wahl = [a for a in sys.argv[1:] if not a.startswith("-")]
    if "--nur-schnitt" not in sys.argv:
        for name, stand, *_ in SCHNITT:
            if name in wahl or not wahl and not (WERK / f"{name}.mp4").exists():
                nimm(name, stand)
    schneide()
