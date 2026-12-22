"""A small offline sampler: plays the CC0 instruments of VCSL and VSCO 2 CE into a reverberant room."""
import os, re
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.ndimage import map_coordinates
from scipy.signal import butter, fftconvolve, sosfilt, sosfiltfilt

RATE = 44100
HOME = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio')) / 'dl'
STEP = dict(c=0, d=2, e=4, f=5, g=7, a=9, b=11)


def midi(name):
    """d4, f#3, bb2 ... with c4 = 60."""
    found = re.fullmatch(r'([a-g])([#b]?)(-?\d)', name.lower())
    return 12 * (int(found[3]) + 1) + STEP[found[1]] + dict([('#', 1), ('b', -1), ('', 0)])[found[2]]


def hertz(note):
    return 440 * 2 ** ((note - 69) / 12)


def tuned(wave, note):
    """True pitch of a recording near its label, by autocorrelation."""
    mono = wave.mean(axis=1)
    onset = int(np.argmax(np.abs(mono) > 0.25 * np.abs(mono).max()))
    part = mono[onset + 6000 : onset + 6000 + 16384]
    if len(part) < 6000:
        part = mono[onset : onset + 16384]
    part = (part - part.mean()) * np.hanning(len(part))
    size = 2 ** int(np.ceil(np.log2(len(part) * 2)))
    auto = np.fft.irfft(np.abs(np.fft.rfft(part, size)) ** 2)
    window = np.fft.irfft(np.abs(np.fft.rfft(np.hanning(len(part)), size)) ** 2)
    auto = auto[: len(part) // 2] / np.maximum(window[: len(part) // 2], 1e-3 * window[0])
    auto /= auto[0]
    centre = RATE / hertz(note)
    low, high = max(1, int(centre * 0.965)), int(centre * 1.036) + 2
    lag = low + int(np.argmax(auto[low:high]))
    a, b, c = auto[lag - 1 : lag + 2]
    bend = a - 2 * b + c
    exact = lag + (0.5 * (a - c) / bend if bend else 0)
    return 69 + 12 * np.log2(RATE / exact / 440)


class Instrument:
    """All recordings of one articulation; a note takes the nearest one and shifts it to pitch.

    Both libraries label middle C as C3, except for the solo violin.
    """

    def __init__(self, folder, pattern=r'', soft=None, attack=0.0, release=0.12, gain=1.0, sustain=False, octave=12):
        self.takes = []
        self.attack, self.release, self.gain, self.sustain = attack, release, gain, sustain
        self.used = {}
        self.random = np.random.default_rng(42)
        for path in sorted(HOME.glob(folder + '/*.wav')):
            if not re.search(pattern, path.name):
                continue
            label = re.search(r'_([A-G]#?)(\d)_', path.name)
            wave, rate = sf.read(path, always_2d=True, dtype='float32')
            if rate != RATE:
                spots = np.arange(0, len(wave) - 1, rate / RATE)
                wave = np.stack([np.interp(spots, np.arange(len(wave)), side) for side in wave.T], axis=1)
            wave = wave[:, :2] if wave.shape[1] > 1 else np.repeat(wave, 2, axis=1)
            level = np.abs(wave).max(axis=1)
            begin = max(0, int(np.argmax(level > 0.03 * level.max())) - 90)
            wave = wave[begin : begin + RATE * 11]
            pitch = tuned(wave, midi(label[1] + label[2]) + octave) if label else 60.0
            quiet = bool(soft and re.search(soft, path.name))
            strength = np.sqrt(np.mean(wave[: RATE * 2 // 3] ** 2)) if sustain else np.abs(wave).max()
            self.takes.append(dict(wave=wave / max(strength, 1e-6), pitch=pitch, soft=quiet, name=path.name))
        assert self.takes, folder

    def note(self, note, seconds, force):
        # Pick an articulation, never two simultaneous attacks. Use only real
        # round robins of the closest nominal pitch, regardless of earlier pieces.
        quiet = self.random.random() < np.clip((0.63 - force) / 0.26, 0, 1)
        layer = [t for t in self.takes if t['soft'] == quiet] or self.takes
        nearest = min(layer, key=lambda t: abs(t['pitch'] - note))
        if abs(note - nearest['pitch']) > 3.2:
            raise ValueError(f"{nearest['name']} too far from MIDI {note}")
        choices = [t for t in layer if round(t['pitch']) == round(nearest['pitch'])]
        take = min(choices, key=lambda t: (self.used.get(t['name'], 0), self.random.random()))
        self.used[take['name']] = self.used.get(take['name'], 0) + 1
        ratio = 2 ** ((note - take['pitch']) / 12)
        wave, count = take['wave'], int((seconds + self.release * 2.2) * RATE)
        if self.sustain and count * ratio > len(wave) - 2000:
            wave = longer(wave, int(count * ratio) + 4000)
        spots = np.arange(count) * ratio
        spots = spots[spots < len(wave) - 2]
        out = np.stack([map_coordinates(side, [spots], order=3, mode='nearest') for side in wave.T], axis=1)
        shape = np.ones(len(out))
        if self.attack:
            rise = min(int(self.attack * RATE), len(out))
            shape[:rise] = np.sin(np.linspace(0, np.pi / 2, rise)) ** 2
        hold = int(seconds * RATE)
        if self.sustain and seconds > 0.65:
            # One breath or bow. Ease off before the next articulation.
            t = np.minimum(np.arange(len(out)) / hold, 1)
            shape *= 0.84 + 0.19 * np.sin(t * np.pi) - 0.11 * t
        if hold < len(out):
            shape[hold:] *= np.exp(-np.arange(len(out) - hold) / (self.release * RATE / 2.2))
        tail = min(400, len(out))
        shape[-tail:] *= np.linspace(1, 0, tail)
        return out * shape[:, None] * self.gain * 0.16 * (0.25 + 0.75 * force) ** 1.3


def longer(wave, count):
    """Stretch a held tone by overlapping its steady middle with itself."""
    low, high = int(len(wave) * 0.3), int(len(wave) * 0.72)
    middle, fade = wave[low:high], min(RATE // 2, (high - low) // 3)
    ramp = np.sin(np.linspace(0, np.pi / 2, fade))[:, None]
    # Align a nearby cycle instead of repeatedly crossfading opposite phases.
    search = min(1600, fade // 2)
    if search > 32:
        ref = wave[high - fade:high].mean(axis=1)
        probe = wave[low - search:low + fade + search].mean(axis=1)
        offset = np.argmax(fftconvolve(probe, ref[::-1], mode='valid')) - search
        middle = wave[low + offset:high]
    out = wave[:high].copy()
    while len(out) < count:
        joined = out[-fade:] * ramp[::-1] + middle[:fade] * ramp
        out = np.concatenate([out[:-fade], joined, middle[fade:]])
    return out


def hall(seconds=2.6, bright=5200, seed=3):
    """A plastered chapel: early reflections first, then noise whose treble dies sooner."""
    random = np.random.default_rng(seed)
    count = int(RATE * seconds)
    time = np.arange(count) / RATE
    out = np.zeros((count, 2))
    edges = [90, 350, 1200, 3200, bright]
    for index in range(len(edges) - 1):
        band = butter(2, [edges[index], edges[index + 1]], 'bandpass', fs=RATE, output='sos')
        decay = seconds * [0.9, 1.0, 0.8, 0.5][index]
        noise = sosfilt(band, random.standard_normal((count, 2)), axis=0)
        out += noise * np.exp(-6.9 * time / decay)[:, None] * [0.7, 1, 0.75, 0.45][index]
    out[: int(0.022 * RATE)] = 0
    out *= np.minimum(1, time / 0.06)[:, None] ** 0.5
    out /= np.sqrt(np.sum(out**2) / 2)
    for delay, loud in [(0.013, 0.32), (0.021, 0.27), (0.029, 0.22), (0.037, 0.2), (0.047, 0.15)]:
        for side in (0, 1):
            out[int((delay + 0.0031 * side * random.uniform(0.6, 1.4)) * RATE), side] += loud * random.choice([-1, 1])
    return out


class Stage:
    def __init__(self, seconds, seed=7):
        self.dry = np.zeros((int(RATE * (seconds + 6)), 2))
        self.wet = np.zeros_like(self.dry)
        self.random = np.random.default_rng(seed)
        self.end = seconds

    def put(self, wave, at, pan=0.0, send=0.3):
        start = max(0, int(at * RATE))
        wave = wave[: len(self.dry) - start]
        left, right = np.cos((pan + 1) * np.pi / 4) * 1.41, np.sin((pan + 1) * np.pi / 4) * 1.41
        # Keep some of the recorded width and lean the instrument to its chair.
        centre = wave.mean(axis=1, keepdims=True)
        wave = (centre * 0.55 + wave * 0.45) * [left, right]
        self.dry[start : start + len(wave)] += wave
        self.wet[start : start + len(wave)] += wave * send

    def master(self, room, loudness=-19.0, wet=0.55):
        import pyloudnorm

        mix = self.dry + wet * np.stack([fftconvolve(self.wet[:, s], room[:, s])[: len(self.wet)] for s in (0, 1)], axis=1)
        mix = sosfiltfilt(butter(2, 32, 'highpass', fs=RATE, output='sos'), mix, axis=0)
        level = np.abs(mix).max(axis=1)
        last = len(level) - int(np.argmax(level[::-1] > 0.0009 * level.max()))
        mix = mix[: min(len(mix), last + RATE // 4)]
        fade = min(len(mix), RATE * 2)
        mix[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade))[:, None]
        mix *= 10 ** ((loudness - pyloudnorm.Meter(RATE).integrated_loudness(mix)) / 20)
        return limit(mix)


def limit(mix, ceiling=0.8):
    """Look-ahead limiter: only the rare peaks above the ceiling are turned down."""
    from scipy.ndimage import maximum_filter1d, uniform_filter1d

    need = np.maximum(1, np.abs(mix).max(axis=1) / ceiling)
    need = uniform_filter1d(maximum_filter1d(need, 1100), 1000)
    return mix / need[:, None]
