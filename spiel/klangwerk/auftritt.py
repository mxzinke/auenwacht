"""What one hears while the title opens, and the piece of music under it.

  auftritt.py [studio] [musik] [laden] [lang] [kurz] [uebergang] [wechsel]     writes godot/klang/auftritt*.mp3 and godot/musik/auftakt.mp3

The owl calls over the water. In the morning two roosters answer from the village below.

Every sound is one the game has already (godot/klang), the music is played by the sampler. The times are those of
bild/src/auftritt.rs: whoever moves one there moves it here.
"""
import json, subprocess, sys
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, sosfilt

sys.path.insert(0, str(Path(__file__).parent))
import score
from sampler import HOME, RATE, hall, limit

GODOT = Path(__file__).resolve().parents[1] / 'godot'
BOOK = json.loads((GODOT / 'klang/sounds.json').read_text())['shots']
OUT = HOME.parent / 'score'
FILES = {}

# Seconds into the long opening. The music begins with the first light, two seconds a bar, and the board falls on its seventh.
MUSIC, HIT = 0.4, 12.4
VORSPIEL = 3


def auftakt():
    """G Mixolydian like the morning: out of a held note into the light, the name in one breath, then quiet company."""
    p = score.Piece(90, 3, 5)
    p.pad('bass', 0, 'G5 G5 F G C F G', 'g1', 0.34)
    p.pad('cellos', 0, 'G5 G5 F G C F G', 'g2', 0.36)
    p.pad('violas', 1, 'G F G C F G', 'd3', 0.3)
    p.pad('shiver', 1, 'G F', 'd4 g4', 0.2)
    p.pad('violins', 2, 'F G C F G', 'c5', 0.3)
    p.harp(1, 'G', '0 1 2 3 4 5', 0.34, low=2)
    p.harp(2, 'F', '0 2 3 4 5 6 5 6 7 6 7 8', 0.46, low=2)
    p.tune('horn', 1, 'd3/3 | c3/1.5 f3/.5 a3/1', 0.42)
    p.tune('alto', 2, 'f4/1 g4/.5 a4/.5 c5/1', 0.5)
    # The name.
    tune = "d5/1.5' b4/.5 g4/1 | c5/1 b4/.5 c5/.5 e5/1 | d5/.5 c5/.5 a4/1 f4/1 | g4/3"
    p.tune('horn', 3, "g3/1.5' g3/.5 d4/1 | c4/1.5 g3/.5 c4/1 | a3/1 c4/1 a3/1 | b3/3", 0.7)
    p.tune('fiddle', 3, tune, 0.6)
    p.tune('alto', 3, tune, 0.62)
    p.tune('tenor', 3, "b4/1.5 g4/.5 d4/1 | e4/1 g4/2 | f4/1 f4/1 c4/1 | d4/3", 0.5)
    p.harp(3, 'G C F G', '0+3 2 3 4 5 4', 0.55, low=2)
    p.harp(3, 'G C F G', '0+2+3 . 2 3 . 2', 0.5, 'lute', 3, 1.4)
    p.drums('big', 3, 1, 'X.....', 0.5)
    p.drums('drum', 3, 4, 'X.xx.x', 0.42)
    p.drums('jingles', 3, 3, '..x.x.', 0.3)
    # Wendelin has something to say: only harp and lute stay.
    p.harp(7, 'G F C G G F C', '0 2 3 4 3 2', 0.34, low=2)
    p.pad('violas', 7, 'G F C G G F C', 'g3', 0.15)
    # The strings step back one after the other, not all at once.
    p.pad('bass', 7, 'G F', 'g1', 0.2)
    p.pad('cellos', 7, 'G F C', 'g2', 0.2)
    p.pad('violins', 7, 'G', 'c5', 0.14)
    p.tune('tenor', 11, 'b3/2 d4/1 | c4/1.5 b3/.5 a3/1 | g3/1 a3/1 c4/1', 0.34, 12)
    p.harp(14, 'G5', '0+2+3+5 . . . . .', 0.34, low=2, ring=5)
    # All of that after three bars of night: one held note, and a harp that feels its way.
    p.parts = [(who, at + p.time(VORSPIEL), length, note, loud) for who, at, length, note, loud in p.parts]
    p.pad('bass', 0, 'G5 G5 G5', 'g1', 0.24)
    p.pad('cellos', 0, 'G5 G5 F', 'g2', 0.24)
    p.pad('violas', 1, 'G5 F', 'd3', 0.18)
    p.harp(0, 'G5', '0 . . 2 . .', 0.26, low=2, ring=4)
    p.harp(1, 'G5', '0 . 2 3 . .', 0.28, low=2, ring=4)
    p.harp(2, 'F', '0 . 2 3 4 .', 0.31, low=2, ring=3.4)
    return p


def rund(p, bars, loudness):
    """A piece without a beginning and an end: what still rings at the seam rings on at the front."""
    wave = p.render('auftakt', loudness)
    n = int(p.time(bars) * RATE)
    ring = wave[n:]
    wave = wave[:n].copy()
    wave[: len(ring)] += ring[:n]
    return wave


def warten():
    """Under the dark lane, for as long as the game is being read: almost nothing."""
    p = score.Piece(90, 3, 8)
    p.pad('bass', 0, 'G5 G5 G5 G5 C C G5 G5 F F G5 G5', 'g1', 0.2)
    p.pad('cellos', 0, 'G5 G5 G5 G5 C C G5 G5 F F G5 G5', 'g2', 0.2)
    p.pad('violas', 2, 'G5 G5 C C G5 G5 F F G5', 'd3', 0.14)
    for bar, chord, pattern in [(0, 'G5', '0 . . 2 . .'), (2, 'G5', '. . 3 . . 2'), (4, 'C', '0 . 2 . . .'), (6, 'G5', '3 . . 5 . .'), (8, 'F', '0 . . 2 . 4'), (10, 'G5', '3 . 2 . . .')]:
        p.harp(bar, chord, pattern, 0.24, low=2, ring=4.5)
    write(limit(rund(p, 12, -27), 0.85), GODOT / 'klang/warten.mp3', 'warten')


def clip(name, index=0, pitch=1.0):
    shot = BOOK[name]
    if shot['file'] not in FILES:
        raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', str(GODOT / f"klang/{shot['file']}.mp3"), '-f', 'f32le', '-ac', '2', '-ar', str(RATE), '-'], capture_output=True, check=True).stdout
        FILES[shot['file']] = np.frombuffer(raw, np.float32).reshape(-1, 2)
    start, length = shot['cuts'][index % len(shot['cuts'])]
    wave = FILES[shot['file']][int(start * RATE) : int((start + length) * RATE)].astype(float)
    if pitch != 1:
        spots = np.arange(0, len(wave) - 1, pitch)
        wave = np.stack([np.interp(spots, np.arange(len(wave)), side) for side in wave.T], axis=1)
    fade = min(300, len(wave) // 4)
    wave[:60] *= np.linspace(0, 1, 60)[:, None]
    wave[-fade:] *= np.linspace(1, 0, fade)[:, None]
    return wave


def bed(name, begin=0.0):
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-ss', str(begin), '-i', str(GODOT / f'klang/{name}.mp3'), '-f', 'f32le', '-ac', '2', '-ar', str(RATE), '-'], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(float)


class Scene:
    def __init__(self, seconds):
        self.dry = np.zeros((int(seconds * RATE), 2))
        self.valley = np.zeros_like(self.dry)
        self.random = np.random.default_rng(3)

    def put(self, wave, at, loud, pan=0.0, far=0.0, dull=0.0):
        """far: how much of it comes back from the slopes. dull: how much of the highs the air has taken."""
        wave = wave / max(1e-6, np.abs(wave).max())
        if dull:
            wave = sosfilt(butter(1, 14000 * (1 - dull) ** 2 + 400, 'lowpass', fs=RATE, output='sos'), wave, axis=0)
        start = int(at * RATE)
        wave = wave[: len(self.dry) - start]
        side = np.array([np.cos((pan + 1) * np.pi / 4), np.sin((pan + 1) * np.pi / 4)]) * 1.41
        middle = wave.mean(axis=1, keepdims=True)
        wave = (0.6 * middle + 0.4 * wave) * side * loud
        self.dry[start : start + len(wave)] += wave * (1 - 0.35 * far)
        self.valley[start : start + len(wave)] += wave * far

    def shot(self, name, at, loud, pan=0.0, far=0.2, dull=0.0, index=None, pitch=1.0):
        index = int(self.random.integers(99)) if index is None else index
        self.put(clip(name, index, pitch), at, loud, pan, far, dull)

    def lay(self, name, curve, begin=0.0):
        """A bed whose loudness follows (time, value) points."""
        wave = bed(name, begin)
        while len(wave) < len(self.dry):
            wave = np.concatenate([wave, wave])
        wave = wave[: len(self.dry)] / np.sqrt(np.mean(wave**2))
        t = np.arange(len(self.dry)) / RATE
        self.dry += wave * np.interp(t, *zip(*curve))[:, None] * 0.1

    def finish(self, name, loudness):
        import pyloudnorm

        room = hall(2.9, 4200, 9)
        wet = np.stack([fftconvolve(self.valley[:, s], room[:, s])[: len(self.dry)] for s in (0, 1)], axis=1)
        # The opposite slope answers.
        echo = np.zeros_like(wet)
        for delay, loud, swap in [(0.34, 0.16, False), (0.61, 0.09, True)]:
            n = int(delay * RATE)
            echo[n:] += (self.valley[:-n, ::-1] if swap else self.valley[:-n]) * loud
        mix = self.dry + 0.5 * wet + echo
        n = int(1.5 * RATE)
        mix[-n:] *= np.cos(np.linspace(0, np.pi / 2, n))[:, None]
        mix *= 10 ** ((loudness - pyloudnorm.Meter(RATE).integrated_loudness(mix)) / 20)
        write(limit(mix, 0.85), GODOT / f'klang/{name}.mp3', name)


def write(wave, path, name):
    sf.write(OUT / f'{name}.wav', wave, RATE, subtype='PCM_16')
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', str(OUT / f'{name}.wav'), '-map_metadata', '-1', '-c:a', 'libmp3lame', '-b:a', '112k', str(path)], check=True)
    print(f'{name}: {len(wave) / RATE:.1f} s, peak {np.abs(wave).max():.2f}, {path.stat().st_size // 1024} kB')


def studio():
    """The moon clears the cloud. A drop in the pond, then its deeper, longer echo."""
    s = Scene(7.8)
    s.lay('wind', [(0, 0), (.7, .12), (2.1, .17), (4.8, .075), (6.6, .08), (7.8, 0)])
    s.lay('brook', [(0, 0), (.65, .21), (1.8, .16), (3.4, .065), (5, 0)], 5.)
    s.lay('leaves', [(0, 0), (.4, .04), (1.9, .13), (3.85, 0)], 2.)
    s.shot('owl', .28, .23, -.46, .74, .23, 0)
    t = np.arange(int(.37 * RATE)) / RATE
    drop = np.sin(2 * np.pi * (620 * t + 1070 * (t - .042 * (1 - np.exp(-t / .042)))))
    drop *= np.exp(-27 * t) * (1 - np.exp(-2400 * t))
    s.put(np.repeat(drop[:, None], 2, axis=1), 2.92, .17, .08, .74)
    t = np.arange(3 * RATE) / RATE
    ring = sum(a * np.sin(2 * np.pi * f * t) * np.exp(-b * t) for f, a, b in
               [(196, .7, 2.1), (392, .55, 1.25), (393.3, .21, 1.6), (784, .17, 1.95), (1175, .15, 3.1), (1991, .06, 5.)])
    s.put(np.repeat((ring * (1 - np.exp(-32 * t)))[:, None], 2, axis=1), 3.92, .25, far=.48)
    s.finish('studio', -24)


def sign(s, at):
    """The board falls into its chains, jerks, and swings to rest."""
    for k in range(9):
        s.shot('coins' if k % 3 == 1 else 'clunk', at - 0.55 + k * 0.055 + 0.01 * (k % 2), 0.10 + 0.02 * k, -0.35, 0.1, 0.15, k, 1.25 + 0.06 * (k % 4))
    s.shot('thud', at, 0.55, -0.35, 0.25, index=1, pitch=0.8)
    s.shot('clunk', at + 0.01, 0.5, -0.35, 0.3, index=2, pitch=0.8)
    s.shot('sword', at + 0.02, 0.07, -0.3, 0.4, 0.3, 1, 0.55)
    for k, (t, loud) in enumerate([(0.32, 0.34), (1.25, 0.24), (2.2, 0.15), (3.1, 0.09)]):
        s.shot('creak', at + t, loud, -0.35 + 0.1 * (-1) ** k, 0.15, index=k, pitch=0.92 + 0.05 * k)


def boards(s, at, count=6):
    for k in range(count):
        s.shot('knock', at + 0.13 * k, 0.26, -0.4, 0.12, index=k, pitch=0.85 + 0.04 * (k % 3))
        s.shot('clunk', at + 0.13 * k + 0.02, 0.10, -0.4, 0.1, 0.2, k, 1.3)


def lang():
    s = Scene(26)
    s.lay('wind', [(0, 0), (0.8, 0.12), (7, 0.13), (12, 0.04), (17, 0)])
    # The bell of the night, on the beat of the music, each stroke a little nearer to the day.
    for at, loud in [(0.4, 0.30), (4.4, 0.36), (8.4, 0.44)]:
        s.shot('bell', at, loud, 0.35, 0.8, 0.25, 0, BELL)
    # First sunlight in the lane, then an answer behind the roofs.
    # In the last half-second of the long take two hens start clucking.
    ruf = clip('rooster', 0)[:int(2.065 * RATE)].copy()
    ende = int(.075 * RATE)
    ruf[-ende:] *= np.linspace(1., 0., ende)[:, None]
    s.put(ruf, 7.52, .43, -.24, .26, .12)
    s.shot('rooster', 10.26, .22, .37, .71, .38, 1)
    sign(s, HIT)
    boards(s, 14.15)
    s.finish('auftritt', -22)


def kurz():
    """For whoever is in a hurry: bell and board. The hit lies at 1.7 s."""
    s = Scene(9)
    s.shot('bell', 0.2, 0.42, 0.35, 0.8, 0.25, 0, BELL)
    sign(s, 1.7)
    boards(s, 2.35)
    s.finish('auftritt_kurz', -22)


def feder(rng, dauer, laut=1.0):
    """One stroke of the quill: paper noise whose colour follows how fast the hand goes."""
    n = int(dauer * RATE)
    t = np.linspace(0, 1, n)
    tempo = np.sin(np.pi * t) ** 0.6 * (0.75 + 0.25 * np.sin(2 * np.pi * (t * rng.uniform(1, 3) + rng.uniform())))
    r = rng.standard_normal(n)
    tief = sosfilt(butter(2, [1500, 3600], 'bandpass', fs=RATE, output='sos'), r)
    hoch = sosfilt(butter(2, [3800, 8500], 'bandpass', fs=RATE, output='sos'), r)
    # The nib catches in the fibres.
    korn = np.interp(np.arange(n), np.arange(0, n + 90, 90), rng.uniform(0.35, 1, n // 90 + 2))
    w = (tief * (1 - 0.6 * tempo) + 1.3 * hoch * tempo) * tempo * korn * laut
    return np.stack([w, w], axis=1)


def uebergang():
    """While the map draws itself: the quill, and a lute beside it. Runs in a circle."""
    p = score.Piece(90, 3, 6)
    p.harp(0, 'G Em C D G Em', '0 2 3 4 3 2', 0.36, 'lute', 3, 2.2)
    p.pad('cellos', 0, 'G Em C D G Em', 'g2', 0.16)
    p.tune('alto', 1, 'g4/2 b4/1 | c5/1.5 b4/.5 a4/1 | a4/3', 0.26)
    laute = rund(p, 6, -26)
    s = Scene(len(laute) / RATE)
    rng = np.random.default_rng(8)
    ende = len(laute) / RATE - 0.5
    t = 0.12
    while t < ende - 0.4:
        for k in range(int(rng.integers(2, 7))):
            d = rng.uniform(0.07, 0.34)
            if t + d > ende:
                break
            s.put(feder(rng, d), t, rng.uniform(0.07, 0.17), rng.uniform(-0.35, 0.35), 0.06)
            t += d + rng.uniform(0.015, 0.07)
        t += rng.uniform(0.12, 0.5)
    federn = s.dry / np.sqrt(np.mean(s.dry**2)) * np.sqrt(np.mean(laute**2)) * 0.27
    write(limit(laute + federn, 0.85), GODOT / 'klang/karte.mp3', 'karte')


def sturz():
    """Through the paper and the clouds down into the valley."""
    s = Scene(2.6)
    n = int(1.9 * RATE)
    t = np.arange(n) / RATE
    r = np.random.default_rng(4).standard_normal((n, 2))
    w = np.zeros((n, 2))
    for f, um in [(260, 0.62), (620, 0.56), (1500, 0.50), (3300, 0.46)]:
        band = sosfilt(butter(1, [f * 0.6, f * 1.6], 'bandpass', fs=RATE, output='sos'), r, axis=0)
        w += band * np.exp(-(((t - um) / (0.22 + 0.10 * (t > um))) ** 2))[:, None] * (500 / f) ** 0.25
    s.put(w, 0.0, 0.5, 0, 0.3)
    s.shot('entrollen', 0.02, 0.30, 0, 0.1, index=0, pitch=1.2)
    s.finish('sturz', -23)


def buch():
    """The wax breaks, the strap tears, the lid falls open and the leaves settle."""
    s = Scene(2.6)
    s.shot('knopf', 0.18, 0.47, 0.0, 0.06, 0.1, 2, 1.2)
    s.shot('stoneCut', 0.19, 0.22, 0.0, 0.1, 0.2, 1, 1.6)
    s.shot('tafelAuf', 0.24, 0.31, 0.0, 0.05, 0.0, 0, 0.85)
    for k, a in enumerate((0.46, 0.55, 0.61, 0.70)):
        s.shot('knopf', a, 0.10 - 0.015 * k, 0.3 * (-1) ** k, 0.1, 0.2, k, 1.5)
    s.shot('creak', 0.50, 0.30, -0.1, 0.12, 0.25, 1, 0.85)
    s.shot('thud', 1.06, 0.50, -0.45, 0.15, 0.3, 1, 0.9)
    s.shot('seite', 0.92, 0.40, 0.0, 0.1, 0.0, 0, 1.0)
    s.finish('buchauf', -24)


# So that the bell stands in the key of the piece, see `python auftritt.py glocke`.
BELL = 0.677

if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    was = sys.argv[1:] or ['studio', 'musik', 'laden', 'lang', 'kurz', 'uebergang']
    if 'glocke' in was:
        wave = clip('bell', 0).mean(axis=1)[4000 : 4000 + 2**17]
        spec = np.abs(np.fft.rfft(wave * np.hanning(len(wave))))
        for i in sorted(np.argsort(spec)[-300:], key=lambda i: -spec[i])[:14]:
            f = i * RATE / 2**17
            print(f'{f:.1f} Hz  {69 + 12 * np.log2(f / 440):.2f}  {spec[i] / spec.max():.2f}')
    if 'studio' in was:
        studio()
    if 'musik' in was:
        write(auftakt().render('auftakt', -17.5), GODOT / 'musik/auftakt.mp3', 'auftakt')
    if 'laden' in was:
        warten()
    if 'lang' in was:
        lang()
    if 'kurz' in was:
        kurz()
    if 'uebergang' in was:
        uebergang()
    if 'uebergang' in was or 'wechsel' in was:
        sturz(), buch()
