"""Cut the recordings into the short sounds and the endless layers of the game.

  effects.py            build everything: public/sound/*.mp3 and src/sounds.json
  effects.py wood bells only these families or layers

Sources live in AUDIO_HOME: raw/ (Wikimedia Commons, see recordings.txt), aporee/ (radio aporee on
archive.org) and dl/ (the instrument libraries VCSL and VSCO 2 CE). docs/ASSETS.md names their
authors and licences.
"""
import json, os, subprocess, sys, tempfile
from pathlib import Path

import numpy as np
import pyloudnorm
import soundfile as sf
from scipy.ndimage import uniform_filter1d
from scipy.signal import butter, istft, resample_poly, sosfiltfilt, stft

HOME = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio'))
ROOT = Path(__file__).resolve().parents[2]
OUT, INDEX = ROOT / 'public/sound', ROOT / 'src/sounds.json'
RATE = 32000
VCSL, VSCO = 'dl/vcsl/', 'dl/vsco/Percussion/'
DRUMS = VCSL + 'Membranophones/Struck Membranophones/'


def source(name):
    """A recording by its short name, or a file of the libraries."""
    if name.startswith('dl/'):
        return next((HOME / Path(name).parent).glob(Path(name).name))
    # The archive numbers its items with five digits, Commons files go by their hash.
    return next(HOME.glob(f'aporee/aporee_{name}_*' if len(name) == 5 else f'raw/{name}*'))


def read(name, at=0.0, seconds=600.0, channels=1):
    command = ['ffmpeg', '-v', 'error', '-ss', str(at), '-t', str(seconds), '-i', str(source(name))]
    command += ['-ac', str(channels), '-ar', str(RATE), '-f', 'f32le', '-']
    data = np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, np.float32)
    return data.reshape(-1, channels).astype(np.float64)


def band(x, low=None, high=None, order=2):
    if low:
        x = sosfiltfilt(butter(order, low, 'highpass', fs=RATE, output='sos'), x, axis=0)
    if high and high < RATE / 2:
        x = sosfiltfilt(butter(order, high, 'lowpass', fs=RATE, output='sos'), x, axis=0)
    return x


def clean(x, noise, much=0.9):
    """Turn down what the recording also contains when nothing happens."""
    size = 1024
    floor = np.quantile(np.abs(stft(noise[:, 0], RATE, nperseg=size)[2]), 0.45, axis=1)[:, None]
    out = []
    for side in x.T:
        _, _, bins = stft(side, RATE, nperseg=size)
        power = np.abs(bins) ** 2
        keep = np.maximum(1 - much, 1 - (2.6 * floor) ** 2 / np.maximum(power, 1e-12))
        keep = uniform_filter1d(uniform_filter1d(keep, 3, axis=0), 5, axis=1)
        out.append(istft(bins * np.clip(keep, 1 - much, 1), RATE, nperseg=size)[1][: len(side)])
    return np.stack(out, axis=1)


def pitched(x, speed):
    return x if speed == 1 else resample_poly(x, 200, round(200 * speed), axis=0)


def shape(x, attack=0.003, release=0.06, peak=0.8):
    a, r = max(1, int(attack * RATE)), min(len(x), int(release * RATE))
    x = x.copy()
    x[:a] *= np.linspace(0, 1, a)[:, None]
    x[-r:] *= np.cos(np.linspace(0, np.pi / 2, r))[:, None] ** 2
    return x * peak / max(1e-9, np.abs(x).max())


def cuts(name, spots, low=90, high=None, speed=1.0, denoise=0.0, attack=0.003, release=0.06, early=0.008, peak=0.8):
    """Spots are (start, length) in seconds, or bare names of whole library files."""
    whole = read(name)
    if denoise:
        whole = clean(whole, whole, denoise)
    whole = band(whole, low, high)
    out = []
    for at, length in spots:
        part = whole[max(0, int((at - early) * RATE)) : int((at + length) * RATE)]
        out.append(shape(pitched(part, speed), attack, release, peak))
    return out


def files(names, seconds=1.2, low=30, high=None, speed=1.0, release=0.2, peak=0.8):
    out = []
    for name in names:
        x = band(read(name), low, high)
        loud = np.abs(x[:, 0])
        begin = max(0, int(np.argmax(loud > 0.05 * loud.max())) - 60)
        out.append(shape(pitched(x[begin : begin + int(seconds * RATE)], speed), 0.001, release, peak))
    return out


def together(*parts):
    """Lay sounds over each other: (wave, start in seconds, gain)."""
    out = np.zeros((max(int(at * RATE) + len(x) for x, at, _ in parts), 1))
    for x, at, gain in parts:
        begin = int(at * RATE)
        out[begin : begin + len(x)] += x * gain
    return shape(out, 0.001, 0.05)


def horn(notes, seconds):
    """A cow horn from the watch tower: two players of the French horn, a little out of tune and far away."""
    from sampler import RATE as FULL, Instrument, Stage, hall, midi

    player = Instrument('vsco/Brass/F Horn/sus', '_v[23]_', soft='_v2_', attack=0.05, release=0.3, sustain=True)
    stage = Stage(seconds)
    for note, at, length, force in notes:
        stage.put(player.note(midi(note) - 0.1, length, force), at, -0.2, 0.7)
        stage.put(player.note(midi(note) + 0.12, length * 0.97, force * 0.8), at + 0.03, 0.25, 0.9)
    wave = stage.master(hall(2.2), -18.0, 0.8).mean(axis=1, keepdims=True)
    return shape(resample_poly(wave, RATE // 100, FULL // 100, axis=0)[: int(seconds * RATE)], 0.01, 1.2)


def swords():
    clash = ['26e33869b4', 'cc3bc1e828', 'ef669b48e1', '0f05357155', 'e15e1f463c']
    return files(clash, 1.3, 180, release=0.3)


def spoken(role, count):
    """Snatches of the villagers' own lines, for the talk one cannot quite follow."""
    lines = json.loads((HOME / 'spoken.json').read_text())
    return [HOME / 'takes' / line['file'] for line in lines if line['voice'] in role][:count]


def talk(path):
    data = subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-ac', '1', '-ar', str(RATE), '-f', 'f32le', '-'], capture_output=True, check=True).stdout  # fmt: skip
    return np.frombuffer(data, np.float32).reshape(-1, 1).astype(np.float64)


CROWD = ('farmer_m', 'farmer_f', 'miller', 'baker_f', 'merchant', 'old_f', 'old_m', 'fisher', 'craftsman')


def babble():
    out = []
    for path in spoken(CROWD, 60)[3::5]:
        x = band(talk(path), 160, 1500)
        out.append(shape(x[: int(2.6 * RATE)], 0.05, 0.4))
    return out


def applause(seed, seconds=3.8, hands=60):
    """Bare hands in the open: every pair claps at its own pace and with its own hollow."""
    random = np.random.default_rng(seed)
    out, count = np.zeros((int(seconds * RATE), 1)), int(0.06 * RATE)
    time = np.arange(count) / RATE
    for _ in range(hands):
        hollow, pace, near = random.uniform(700, 1900), random.uniform(0.2, 0.32), random.uniform(0.15, 1)
        at, last = random.uniform(0, 0.6), seconds - random.uniform(0.1, 1.8)
        while at < last:
            clap = random.standard_normal((count, 1)) * (np.exp(-time / 0.006) * np.minimum(1, time / 0.0012))[:, None]
            clap = band(clap, hollow * 0.75, hollow * 1.5) + 0.12 * band(clap, 2200, 5200)
            begin = int(at * RATE)
            out[begin : begin + count] += clap[: len(out) - begin] * near * random.uniform(0.6, 1)
            at += pace * random.uniform(0.9, 1.1)
    out = roomy(np.repeat(out, 2, axis=1), 0.5).mean(axis=1, keepdims=True)
    return shape(out, 0.01, 1.2)


def hurray():
    """The villagers of shouts.json, all at once and none of them together."""
    voices = [band(talk(path), 160, 6000) for path in sorted((HOME / 'takes').glob('crowd_*.wav'))]
    out = []
    for seed in (1, 2, 3):
        random = np.random.default_rng(seed)
        parts = [(shape(pitched(x, random.uniform(0.94, 1.08)), 0.01, 0.1), random.uniform(0, 0.5), random.uniform(0.4, 1)) for x in random.permutation(np.array(voices, dtype=object))[:5]]
        out.append(shape(together(*parts)[: int(3.4 * RATE)], 0.02, 1.0))
    return out


ANVIL = [(18.02, 0.7), (78.0, 0.9), (18.76, 0.68), (62.28, 0.65), (16.52, 0.7), (77.07, 0.85), (19.48, 0.68)]
FAMILIES = {
    'smith': dict(
        anvil=lambda: cuts('8028311ca1', ANVIL, 150, release=0.3),
        anvilTap=lambda: cuts('3cf8410514', [(2.58, 0.45), (3.64, 0.45), (4.69, 0.45), (7.35, 0.5), (9.49, 0.45)], 250, release=0.2),
        bellows=lambda: cuts('0b482e5913', [(67.12, 1.5), (31.27, 1.45), (38.18, 1.4), (29.04, 1.1)], 120, 6000, denoise=0.7, attack=0.15, release=0.4),
        quench=lambda: cuts('56b4af220b', [(3.0, 1.6), (12.0, 1.3)], 700, attack=0.02, release=1.1),
    ),
    'wood': dict(
        chop=lambda: cuts('47547', [(142.96, 0.4), (196.1, 0.4), (198.26, 0.4), (199.6, 0.45), (117.75, 0.45), (184.38, 0.35), (182.19, 0.4)], 60, release=0.15),
        logs=lambda: cuts('47547', [(109.75, 0.9), (2.98, 1.9)], 80),
        chisel=lambda: cuts('3ff701b160', [(31.26, 0.33), (29.8, 0.37), (44.76, 0.3), (27.63, 0.3), (39.44, 0.32), (58.94, 0.34), (46.2, 0.35)], 300, speed=1.32, release=0.1),
        saw=lambda: cuts('0799a95bc7', [(27.07, 2.95), (30.3, 3.05), (33.49, 2.7)], 250, denoise=0.5, attack=0.02, release=0.15),
        plane=lambda: cuts('1123d23226', [(47.31, 1.5), (52.73, 1.55), (41.84, 1.35), (49.01, 1.55)], 250, denoise=0.5, attack=0.03, release=0.12),
        hammer=lambda: cuts('49125b6455', [(9.13, 0.3), (5.3, 0.3), (27.83, 0.3), (6.7, 0.3), (7.13, 0.3), (22.23, 0.3), (32.72, 0.3)], 120, speed=0.82, release=0.1),
        knock=lambda: cuts('a62b3be0aa', [(10.5, 0.44), (13.47, 0.45), (18.11, 0.3), (32.66, 0.4), (3.71, 0.4)], 70, release=0.12),
        clunk=lambda: cuts('a62b3be0aa', [(26.5, 0.3), (26.14, 0.25), (19.25, 0.4)], 60, 3500, speed=0.8, release=0.12) + cuts('29b9821c33', [(3.89, 0.35)], 60),
        creak=lambda: cuts('a9e0cfdf6d', [(26.92, 0.9), (196.0, 1.0), (142.85, 1.1), (5.14, 0.8), (94.34, 1.35)], 180, denoise=0.8, attack=0.02, release=0.15),
        groan=lambda: cuts('a9e0cfdf6d', [(169.87, 2.1), (21.07, 1.9)], 90, 4000, speed=0.6, denoise=0.8, attack=0.05, release=0.3),
    ),
    'yard': dict(
        rooster=lambda: cuts('31a18ee41b', [(2.9, 2.5)], 350, denoise=0.6) + cuts('45dce68db2', [(2.5, 1.65)], 350, denoise=0.6),
        hen=lambda: cuts('9a5e2673be', [(3.8, 2.07), (0.07, 1.5), (6.16, 1.54)], 300, denoise=0.7) + cuts('dca32e1150', [(7.04, 0.65), (3.68, 0.65), (16.05, 0.65), (19.89, 1.4)], 300, denoise=0.7),
        geese=lambda: cuts('60688253ec', [(1.07, 0.6), (2.83, 0.72), (0.1, 0.6)], 300, denoise=0.7),
        sheep=lambda: cuts('28756', [(18.67, 1.0)], 200, denoise=0.6, release=0.15) + cuts('b9f1e382cd', [(0.57, 1.1)], 200, denoise=0.6) + cuts('35890b0f6a', [(131.31, 1.95), (93.48, 1.75)], 150, denoise=0.6, release=0.2) + cuts('c93b9b02fa', [(24.06, 1.6), (10.02, 1.45), (19.01, 1.2)], 200, denoise=0.6, release=0.2),
        neigh=lambda: cuts('23393', [(42.93, 2.1)], 250, 7000, denoise=0.7, release=0.3),
        hoof=lambda: cuts('e195d9e554', [(3.25, 0.19), (3.55, 0.2), (4.12, 0.2), (12.36, 0.15), (13.81, 0.2), (22.54, 0.2)], 90, release=0.06),
    ),
    'wild': dict(
        owl=lambda: cuts('40802', [(161.4, 3.2), (79.2, 3.8), (153.3, 3.7)], 350, 2600, denoise=0.85, attack=0.05, release=0.4),
        crow=lambda: cuts('15133', [(188.47, 1.75), (100.0, 0.5), (101.32, 0.9)], 500, 7000, denoise=0.9, attack=0.02, release=0.2),
        blackbird=lambda: cuts('e83f2fb93a', [(6.98, 1.4), (24.93, 2.25), (11.06, 1.65), (20.57, 2.5), (16.32, 3.2), (57.54, 1.25)], 900, denoise=0.95, attack=0.02, release=0.2),
        songbird=lambda: cuts('27852', [(33.57, 2.3), (46.76, 3.5), (74.64, 3.5), (69.36, 1.2)], 1200, denoise=0.95, attack=0.02, release=0.25),
        nightingale=lambda: cuts('13424', [(64.57, 2.4), (96.39, 1.8), (80.38, 2.4), (47.68, 2.65), (37.61, 2.2), (124.3, 2.3)], 900, denoise=0.95, attack=0.02, release=0.25),
        woodpecker=lambda: cuts('34945', [(36.78, 0.75), (5.05, 0.85), (23.48, 0.8), (55.19, 0.85)], 300, 7000, denoise=0.92, release=0.2),
        thunder=lambda: cuts('4aca0f3754', [(66.2, 9.0), (81.0, 6.5), (93.2, 6.5)], 25, 900, attack=0.4, release=2.5),
    ),
    'bells': dict(
        bell=lambda: cuts('ab38407ef3', [(0.62, 5.6)], 70, speed=0.75, denoise=0.8, attack=0.001, release=2.0),
        bellSmall=lambda: cuts('ab38407ef3', [(0.62, 4.6)], 90, speed=1.25, denoise=0.8, attack=0.001, release=1.8),
    ),
    'fair': dict(
        taborBass=lambda: files([DRUMS + f'Frame Drum/HDrumL_Hit_v{v}_rr{r}_Sum.wav' for v, r in ((3, 1), (3, 2), (2, 1), (2, 2))], 0.9),
        taborLight=lambda: files([DRUMS + f'Frame Drum/HDrumS_HitMuted_v{v}_rr{r}_Sum.wav' for v, r in ((3, 1), (3, 2), (2, 1), (2, 2))], 0.4),
        hurray=hurray,
        cheer=lambda: [applause(seed) for seed in (1, 2)],
    ),
    'talk': dict(babble=babble),
    'signals': dict(
        # Soft wood under the fingertip.
        tap=lambda: files([VSCO + f'LogDrumHi_MedM_v1_rr{r}_Sum.wav' for r in (1, 2)] + [VSCO + 'LogDrumLo_MedM_v1_rr1_Sum.wav'], 0.22, 120, 3800, speed=1.25, release=0.14),
        horn=lambda: [horn([('d3', 0, 0.75, 0.62), ('a3', 0.7, 2.0, 0.66)], 4.2)],
        sword=swords,
        swipe=lambda: files(['3b88ebb9bb'], 0.6, 250, release=0.15) + files(['3b88ebb9bb'], 0.6, 250, speed=0.85, release=0.15),
        arrow=lambda: files(['3b88ebb9bb'], 0.5, 900, speed=1.4, release=0.2) + files(['3b88ebb9bb'], 0.5, 900, speed=1.7, release=0.2),
        thud=lambda: [
            together((knock, 0, 0.8), (drum, 0, 0.9))
            for knock, drum in zip(
                cuts('a62b3be0aa', [(18.11, 0.22), (32.66, 0.3), (3.71, 0.3)], 70, 2500, speed=0.75),
                files([DRUMS + f'Frame Drum/HDrumL_HitMuted_v3_rr{r}_Sum.wav' for r in (1, 2)] + [DRUMS + 'Frame Drum/HDrumL_HitMuted_v2_rr1_Sum.wav'], 0.3, 40, 900),
            )
        ],
    ),
}


def layer(name, at, seconds, low=60, high=None, denoise=0.0, speed=1.0, even=0.6, wide=2):
    """A stretch without events. `even` pulls slow swells together so that the loop does not give itself away."""
    x = read(name, at, seconds, wide)
    if denoise:
        x = clean(x, x, denoise)
    x = pitched(band(x, low, high), speed)
    if x.shape[1] == 1:
        x = widen(x)
    level = np.sqrt(uniform_filter1d((x**2).mean(axis=1), int(2.5 * RATE), mode='nearest')) + 1e-6
    return x * (np.median(level) / level)[:, None] ** even


def widen(x):
    """A mono recording gets room: the other ear hears another moment of it."""
    shift = int(len(x) * 0.37)
    other = np.concatenate([x[shift:], x[:shift]])
    seam, ramp = int(0.5 * RATE), None
    at = len(x) - shift
    ramp = np.sin(np.linspace(0, np.pi, 2 * seam)) if seam < min(at, len(x) - at) else None
    if ramp is not None:
        other[at - seam : at + seam] *= (1 - ramp)[:, None]
    return np.concatenate([x * 0.8 + other * 0.45, x * 0.45 + other * 0.8], axis=1)


def crickets(seconds=26, seed=5):
    """Field crickets: three or four quick pulses near 4.6 kHz, a few times a second, every one with his own beat."""
    random = np.random.default_rng(seed)
    out = np.zeros((int(seconds * RATE), 2))
    for index in range(9):
        near = 1.0 if index < 2 else random.uniform(0.12, 0.45)
        tone, beat = random.uniform(4250, 4950), random.uniform(0.34, 0.62)
        pan, pulses = random.uniform(0.1, 0.9), random.integers(3, 5)
        at = random.uniform(0, 1)
        while at < seconds - 0.3:
            if random.random() < 0.05:
                at += random.uniform(0.8, 3)
            for pulse in range(pulses):
                count = int(0.017 * RATE)
                time = np.arange(count) / RATE
                sound = np.sin(2 * np.pi * (tone * time - 9000 * time**2)) * np.sin(np.pi * time / 0.017) ** 1.3
                sound += 0.12 * np.sin(4 * np.pi * tone * time) * np.sin(np.pi * time / 0.017) ** 2
                begin = int((at + pulse * 0.034) * RATE)
                loud = near * (0.6 + 0.4 * pulse / pulses) * random.uniform(0.85, 1)
                if begin + count < len(out):
                    out[begin : begin + count] += (sound * loud)[:, None] * [np.cos(pan * np.pi / 2), np.sin(pan * np.pi / 2)]
            at += beat * random.uniform(0.97, 1.03)
    # The meadow itself: a thin breath of many more, too far away to count.
    haze = band(random.standard_normal((len(out), 2)), 4100, 5300, 3) * 0.012
    return out + haze


def spread(waves, seconds, gap, seed, near=(0.25, 1.0), high=(900, 4000)):
    """Many short sounds at random places of a crowd."""
    random = np.random.default_rng(seed)
    out, at, turn = np.zeros((int(seconds * RATE), 2)), 0.0, 0
    order = random.permutation(len(waves))
    while at < seconds:
        x = waves[order[turn % len(order)]]
        turn += 1
        close = random.uniform(*near)
        x = band(x, None, high[0] + (high[1] - high[0]) * close) * close
        begin = int(at * RATE)
        x = x[: len(out) - begin]
        pan = random.uniform(0.08, 0.92)
        out[begin : begin + len(x)] += x * [np.cos(pan * np.pi / 2), np.sin(pan * np.pi / 2)]
        at += random.exponential(gap)
    return out


def murmur():
    waves = [shape(band(talk(path), 150), 0.05, 0.2, 0.5) for path in spoken(CROWD, 70)]
    return roomy(spread(waves, 28, 0.42, 11, (0.2, 0.75), (500, 2600)), 0.5)


def din():
    clang, thud = swords(), FAMILIES['signals']['thud']()
    hoof = FAMILIES['yard']['hoof']()
    crowd = [shape(band(talk(path), 200, 2600), 0.01, 0.1) for path in sorted((HOME / 'takes').glob('shout_*.wav'))]
    out = spread(clang, 26, 0.55, 3, (0.15, 0.8), (2500, 9000)) + 0.8 * spread(thud, 26, 0.35, 4)
    return roomy(out + 0.5 * spread(hoof, 26, 0.16, 6, (0.1, 0.6)) + 0.5 * spread(crowd, 26, 1.5, 7, (0.3, 0.8)), 0.6)


def roomy(x, wet):
    from sampler import RATE as FULL, hall
    from scipy.signal import fftconvolve

    room = resample_poly(hall(1.1, 4200), RATE // 100, FULL // 100, axis=0)
    room /= np.sqrt((room**2).sum() / 2)
    return x + wet * np.stack([fftconvolve(x[:, s], room[:, s])[: len(x)] for s in (0, 1)], axis=1)


LAYERS = dict(
    brook=lambda: layer('14413', 14, 28, 120),
    lake=lambda: layer('54205', 196, 27, 90, denoise=0.3, even=0.3),
    wind=lambda: layer('14378', 64, 40, 70, 3000, even=0.4),
    gale=lambda: layer('37592', 40, 38, 60, 5000, speed=0.85, even=0.3),
    leaves=lambda: layer('27288', 40, 32, 300, even=0.4),
    dawn=lambda: layer('49119', 206, 34, 700, 11000, denoise=0.75),
    birds=lambda: layer('17972', 38, 32, 900, 11000, denoise=0.75),
    crickets=crickets,
    frogs=lambda: layer('17778', 108, 28, 200, 7000, denoise=0.4),
    rain=lambda: layer('25787', 60, 30, 150),
    murmur=murmur,
    millstones=lambda: layer('d56c25bf81', 8, 26, 50, 5000),
    forgefire=lambda: layer('50a515531c', 0.5, 17, 90, even=0.3),
    bonfire=lambda: layer('27776', 8, 28, 90, even=0.3),
    din=din,
)
STEREO_RATE = dict(rain=80, crickets=56, wind=56, gale=56, murmur=56, millstones=56)


def encode(wave, path, rate):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(suffix='.wav') as file:
        sf.write(file.name, wave, RATE, subtype='PCM_24')
        command = ['ffmpeg', '-v', 'error', '-y', '-i', file.name, '-map_metadata', '-1', '-c:a', 'libmp3lame']
        subprocess.run([*command, '-b:a', f'{rate}k', str(path)], check=True)


def family(name):
    """All sounds of a family in one file, with silence between them."""
    gap, index = np.zeros((int(0.25 * RATE), 1)), {}
    parts, at = [gap], len(gap)
    for shot, make in FAMILIES[name].items():
        index[shot] = dict(file=name, cuts=[])
        for wave in make():
            index[shot]['cuts'].append([round(at / RATE, 3), round(len(wave) / RATE, 3)])
            parts += [wave, gap]
            at += len(wave) + len(gap)
    encode(np.concatenate(parts), OUT / f'{name}.mp3', 64)
    return index


def bed(name):
    from sampler import limit

    wave = LAYERS[name]()
    wave = limit(wave * 10 ** ((-23 - pyloudnorm.Meter(RATE).integrated_loudness(wave)) / 20), 0.7)
    encode(wave, OUT / f'{name}.mp3', STEREO_RATE.get(name, 64))
    return dict(seconds=round(len(wave) / RATE, 2))


if __name__ == '__main__':
    sys.path.insert(0, str(Path(__file__).parent))
    index = json.loads(INDEX.read_text()) if INDEX.exists() else dict(shots={}, beds={})
    for name in sys.argv[1:] or [*FAMILIES, *LAYERS]:
        if name in FAMILIES:
            made = family(name)
            index['shots'] = {k: v for k, v in index['shots'].items() if v['file'] not in (name, 'none')} | made
            told = {shot: len(value['cuts']) for shot, value in made.items()}
        else:
            index['beds'][name] = told = bed(name)
        print(name, told, f"{(OUT / f'{name}.mp3').stat().st_size // 1024} kB", flush=True)
        INDEX.write_text(json.dumps(index, indent=1) + '\n')
