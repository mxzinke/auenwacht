"""The voice of the frozen lake, made from nothing but numbers: godot/klang/ice.mp3 and its cuts in sounds.json.
High notes run through a sheet of ice faster than low ones, so a crack far out arrives as a falling chirp."""
import json, re, subprocess
from pathlib import Path

import numpy as np

RATE = 32000
KLANG = Path(__file__).resolve().parents[1] / 'godot/klang'
rng = np.random.default_rng(1207)


def crack(seconds, top, bottom, near):
    n = int(seconds * RATE)
    t = np.arange(n) / RATE
    out = np.zeros(n)
    # One break, and the same one again from the far shores.
    for k in range(7):
        at = int((0.0 if k == 0 else 0.05 + 0.13 * k + rng.uniform(0, 0.08)) * RATE)
        s = t[: n - at]
        fall = 0.045 + 0.02 * k
        f = bottom + (top - bottom) * (fall / (s + fall)) ** 1.5
        ring = np.sin(2 * np.pi * np.cumsum(f) / RATE + rng.uniform(0, 6)) * np.exp(-s / (0.16 + 0.05 * k)) * (1 - np.exp(-s / 0.0015))
        out[at:] += ring * 0.62**k
    # The snap itself: a few dry ticks close by, and a dull push from below.
    for _ in range(int(3 + 9 * near)):
        at, long = int(abs(rng.normal(0, 0.09)) * RATE), int(0.012 * RATE)
        tick = rng.standard_normal(long) * np.exp(-np.arange(long) / (0.0016 * RATE))
        out[at : at + long] += np.diff(tick, prepend=0) * near * rng.uniform(0.15, 0.55)
    out += np.sin(2 * np.pi * 64 * t * (1 + 0.3 * np.exp(-t / 0.05))) * np.exp(-t / 0.2) * 0.5
    out[-3200:] *= np.linspace(1, 0, 3200)
    return out / np.abs(out).max() * 0.7


def creak(seconds):
    """Sheet rubs on sheet: many small slips, closer together and then further apart."""
    n = int(seconds * RATE)
    out, at = np.zeros(n + RATE), 0.04
    while at < seconds - 0.15:
        u = at / seconds
        long = int(0.05 * RATE)
        s = np.arange(long) / RATE
        f = 340 + 260 * np.sin(3 * u) + rng.uniform(-30, 30)
        slip = (np.sin(2 * np.pi * f * s) + 0.5 * np.sin(2 * np.pi * f * 2.76 * s)) * np.exp(-s / 0.009)
        out[int(at * RATE) :][:long] += slip * np.sin(np.pi * u) ** 1.2 * rng.uniform(0.6, 1)
        at += 0.013 + 0.05 * abs(u - 0.45) + rng.uniform(0, 0.007)
    out = out[:n]
    return out / np.abs(out).max() * 0.5


families = {
    'iceCrack': [crack(1.7, 3600, 170, 0.7), crack(2.1, 2700, 120, 0.3), crack(1.5, 4300, 230, 1.0), crack(2.2, 3100, 95, 0.15)],
    'iceCreak': [creak(1.1), creak(1.5), creak(0.8)],
}
index = json.loads((KLANG / 'sounds.json').read_text())
wave, at = [], 0.25
wave.append(np.zeros(int(0.25 * RATE)))
for name, takes in families.items():
    index['shots'][name] = {'file': 'ice', 'cuts': []}
    for x in takes:
        index['shots'][name]['cuts'].append([round(at, 3), round(len(x) / RATE, 3)])
        wave += [x, np.zeros(int(0.25 * RATE))]
        at += len(x) / RATE + 0.25
raw = np.concatenate(wave).astype(np.float32).tobytes()
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', '1', '-i', '-', '-b:a', '80k', str(KLANG / 'ice.mp3')], input=raw, check=True)
# Only these entries change, the rest of the file keeps its shape.
text = (KLANG / 'sounds.json').read_text()
for name in families:
    text = re.sub(r'    "%s": \{.*?\n    \},?\n' % name, '', text, flags=re.S)
cuts = lambda name: ',\n'.join('        ' + json.dumps(c) for c in index['shots'][name]['cuts'])
new = ''.join(',\n    "%s": {\n      "file": "ice",\n      "cuts": [\n%s\n      ]\n    }' % (n, cuts(n)) for n in families)
head, tail = re.split(r',?\n  \},\n  "beds"', text)
text = head + new + '\n  },\n  "beds"' + tail
json.loads(text)
(KLANG / 'sounds.json').write_text(text)
