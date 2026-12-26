"""Thunder, made from nothing but numbers: godot/klang/donner_{nah,mittel,fern}.mp3.
A flash is a crooked channel some kilometres long. Every piece of it cracks at the same moment, but the far ones are heard later:
that is what makes one clap roll. Air takes the high notes on the way."""
import subprocess
from pathlib import Path

import numpy as np

RATE = 44100
KLANG = Path(__file__).resolve().parents[1] / 'godot/klang'
C = 340.0
# The air is reckoned in shells of distance.
EDGES = [0, 120, 200, 320, 480, 680, 920, 1200, 1550, 2000, 2600, 3400, 1e9]


def channel(rng, away, high, inside, step):
    """From the ground up to the cloud, then level through it, as points in metres around the listener."""
    p, d, out = np.array([away, 0.0, 0.0]), np.array([0.0, 0.0, 1.0]), []
    length, left, bend = 0.0, 0.0, np.zeros(3)
    while length < high * 1.25 + inside:
        # Long stretches between sharp bends: one that lies square to the ear arrives all at once, as a clap of its own.
        if left <= 0:
            left, bend = rng.uniform(40, 260), rng.normal(0, 0.9, 3) * np.array([1, 1, 0.6])
        goal = (np.array([0.0, 0.0, 1.0]) if p[2] < high else np.array([0.1, 0.8, 0.0])) + bend
        d = 0.6 * d + 0.4 * goal / np.linalg.norm(goal) + rng.normal(0, 0.16, 3)
        d /= np.linalg.norm(d)
        out.append((p.copy(), d.copy()))
        p = p + d * step
        length += step
        left -= step
    return np.array([x[0] for x in out]), np.array([x[1] for x in out])


def smooth(n):
    return 1 << int(np.ceil(np.log2(n)))


def lowpass(x, cut):
    m = smooth(len(x))
    f = np.fft.rfftfreq(m, 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x, m) / (1 + (f / cut) ** 2), m)[: len(x)]


def highpass(x, cut):
    m = smooth(len(x))
    f = np.fft.rfftfreq(m, 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x, m) * (f / cut) ** 2 / (1 + (f / cut) ** 2), m)[: len(x)]


def thunder(seed, away, seconds, high=1500, inside=3200, strokes=3):
    rng = np.random.default_rng(seed)
    n = int(seconds * RATE)
    ears = np.zeros((2, n))
    pos, way = channel(rng, away, high, inside, 4.0)
    first = np.linalg.norm(pos, axis=1).min()
    for k in range(strokes):
        late = 0.0 if k == 0 else rng.uniform(0.05, 0.11) * k
        loud = 1.0 if k == 0 else 0.55 / k
        for e, ear in enumerate((-0.1, 0.1)):
            r = np.linalg.norm(pos - np.array([0, ear * 14, 0]), axis=1)
            # A piece seen from the side is loud, one that points at the ear is not.
            side = np.sqrt(np.clip(1 - (np.einsum('ij,ij->i', way, pos) / np.linalg.norm(pos, axis=1)) ** 2, 0.02, 1))
            pan = 0.75 + 0.25 * np.sign(ear) * pos[:, 1] / r
            # No two pieces are equally strong, so none has the same length of wave: one alone would sound like tin.
            kind = rng.integers(0, 6, len(r))
            for a, b in zip(EDGES, EDGES[1:]):
                for q in range(6):
                    here = (r >= a) & (r < b) & (kind == q)
                    at = ((r[here] - first) / C + late + 0.02) * RATE
                    keep = at < n - 1
                    if not keep.any():
                        continue
                    hits = np.zeros(n)
                    np.add.at(hits, at[keep].astype(int), ((side**2)[here] * pan[here] / r[here] ** 0.9)[keep] * loud * rng.uniform(0.3, 1.7, keep.sum()))
                    w = int((0.002 + 0.0011 * q) * (1 + min(a, 2600) / 900) * RATE)
                    size = smooth(n + w)
                    layer = np.fft.irfft(np.fft.rfft(hits, size) * np.fft.rfft(np.linspace(1, -1, w), size), size)[:n]
                    ears[e] += lowpass(layer, 6500 / (1 + a / 170)) / w**0.5
    # The slopes of the valley throw it back.
    for late, loud in ((0.42, 0.3), (0.95, 0.2), (1.7, 0.13)):
        s = int(late * RATE)
        ears[:, s:] += lowpass(ears[0], 420)[: n - s] * loud * np.array([[1.0], [0.8]])
    ears = np.array([highpass(x, 38) for x in ears])
    # What rolls on after the clap stays audible beside it, and small speakers get some of the deep notes an octave up.
    t = np.arange(n) / RATE
    level = np.sqrt(lowpass((ears**2).mean(0), 2.5).clip(1e-12))
    ears = ears / (level + 0.12 * level.max()) ** 0.35
    ears /= np.abs(ears).max()
    ears = np.tanh(ears * 2.6 + 0.12) - np.tanh(0.12)
    ears = np.array([highpass(x, 34) for x in ears])
    fade = np.clip((seconds - t) / (seconds * 0.45), 0, 1) ** 1.6 * np.clip(t / (0.004 + (away / 2600) ** 2 * 0.7), 0, 1)
    ears *= fade
    return ears / np.abs(ears).max()


for name, seed, away, seconds, loud in (('nah', 11, 90, 8.0, 0.95), ('mittel', 23, 900, 9.0, 0.8), ('fern', 38, 2600, 10.0, 0.6)):
    x = thunder(seed, away, seconds, strokes=3 if name == 'nah' else 2) * loud
    raw = x.T.astype(np.float32).tobytes()
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', '2', '-i', '-', '-b:a', '112k', str(KLANG / f'donner_{name}.mp3')], input=raw, check=True)
