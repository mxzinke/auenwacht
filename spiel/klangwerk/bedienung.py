"""Dry sounds at the desk. Run before auftritt.py wechsel, which uses two of the cuts."""
import json, re, subprocess

import numpy as np
from scipy.signal import butter, sosfilt

from auftritt import GODOT, RATE, clip

KLANG = GODOT / 'klang'
rng = np.random.default_rng(413)


def norm(x):
    return x / np.abs(x).max()


def band(x, lo, hi):
    return sosfilt(butter(2, [lo, hi], btype='bandpass', fs=RATE, output='sos'), x)


def wood(i, speed, ms):
    """Just the first contact from the knocks in wood.mp3, before the rebound."""
    x = clip('knock', [2, 3, 0, 4][i], speed).mean(axis=1)
    first = max(0, np.argmax(np.abs(x) > 0.045) - 70)
    x = x[first:first + round(ms * RATE / 1000)]
    t = np.linspace(0, 1, len(x))
    return norm(band(x, 105, 5200) * (1 - t)**2)


def paper(ms, pitch, tear=False):
    """Flex of a sheet and tiny fractures. A tear has gaps where the fibres hold."""
    n = round(ms * RATE / 1000)
    t = np.linspace(0, 1, n)
    noise = rng.normal(size=n)
    grain = np.interp(t, np.linspace(0, 1, ms // 4), rng.uniform(0.1, 1, ms // 4))
    body = band(noise, 280 * pitch, 980 * pitch)
    edge = band(noise, 1350 * pitch, 6200 * pitch)
    x = body * (1 - t) + edge * grain * (0.25 + 0.65 * t)
    if tear:
        x *= grain**2
    # The edge snaps as it bends.
    for _ in range(ms // (5 if tear else 13)):
        at = rng.integers(n - 400)
        x[at:at+400] += edge[at:at+400] * np.exp(-np.arange(400) / rng.uniform(30, 115)) * rng.uniform(0.4, 1.6)
    return norm(x * np.sin(np.pi * t)**(0.45 if tear else 1.3))


def mix(ms, peak, *parts):
    x = np.zeros(round(ms * RATE / 1000))
    for at, level, sound in parts:
        start = round(at * RATE / 1000)
        x[start:start + len(sound)] += level * sound
    return norm(x) * peak


def detail(name, i, start, ms, high=5600):
    x = clip(name, i).mean(axis=1)
    first = round(start * RATE / 1000)
    x = band(x[first:first + round(ms * RATE / 1000)], 80, high)
    return norm(x * np.interp(np.linspace(0, 1, len(x)), [0, 0.02, 0.5, 1], [0, 1, 0.92, 0]))


def year(i):
    bell = clip('bellSmall', i).mean(axis=1)[:RATE]
    return mix(1060, 0.33, (8, 1, norm(bell * np.linspace(1, 0, RATE)**2)), (135, 0.39, paper(394, 0.75)))


def takes():
    return {
        'biss': [mix(185 + 10*i, 0.37, (5, 1, wood(i, 2.2, 42)), (20, 0.75, paper(132 + 10*i, 1.18, True)))
                 for i in range(4)],
        'kauen': [mix(149, 0.28, (4, 0.8, paper(95, 0.62, True)), (30 + 7*i, 0.67, wood(i, 1.6, 48)),
                      (68, 0.45, paper(58, 0.69))) for i in range(3)],
        'knopf': [mix(109, 0.31, (5, 1, wood(i, 1.28, 83)), (8, 0.14, paper(56, 0.58))) for i in range(4)],
        'tafelAuf': [mix(265, 0.31, (5, 0.68, wood(i, 1.12, 72)), (14, 1, paper(218, 0.85))) for i in range(3)],
        'tafelZu': [mix(196, 0.34, (5, 0.38, paper(105, 0.7)), (63, 1, wood(i, 0.93, 116))) for i in range(3)],
        'seite': [mix(316, 0.27, (6, 0.44, paper(79, 1.2)), (52, 1, paper(175 + 12*i, 0.89)),
                      (200 + 12*i, 0.76, paper(69, 0.61))) for i in range(3)],
        'buchAuf': [mix(418, 0.34, (8, 0.65, wood(i, 1.42, 75)), (40, 0.74, paper(224, 0.61)),
                        (210, 1, wood(i+1, 0.73, 173)), (231, 0.42, paper(143, 1.05))) for i in range(2)],
        'buchZu': [mix(275, 0.35, (5, 0.6, paper(148, 0.74)), (93, 1, wood(i, 0.65, 155)),
                       (103, 0.52, paper(75, 0.51))) for i in range(2)],
        'entrollen': [mix(573, 0.31, (4, 0.72, wood(i, 0.92, 83)), (17, 0.65, paper(431, 0.64)),
                          *[(a, 0.62, paper(98, 0.91)) for a in (51, 179, 273, 346)],
                          (412, 1, wood(i+1, 0.79, 138))) for i in range(3)],
        'jahresblatt': [year(i) for i in range(2)],
        'fehler': [mix(161, 0.34, (5, 1, detail('clunk', i, 0, 136, 1700))) for i in [0, 1, 3]],
        'bauplatz': [mix(327, 0.38, (4, 1, detail('logs', 1, a, 213)),
                         (131, 0.72, wood(i, 0.88, 158))) for i, a in enumerate([32, 326, 610])],
        'taler': [mix(260, 0.34, (4, 1, detail('coins', i, a, 230, 8500))) for i, a in [(0, 354), (1, 270), (0, 621)]],
    }


def write():
    path = KLANG / 'sounds.json'
    text = path.read_text()
    gap = np.zeros(RATE // 4)
    waves, pos, entries = [gap], len(gap), []
    for name, sounds in takes().items():
        cuts = []
        for x in sounds:
            cuts.append(json.dumps([round(pos / RATE, 3), round(len(x) / RATE, 3)]))
            waves.extend([x, gap])
            pos += len(x) + len(gap)
        rows = ',\n        '.join(cuts)
        entries.append(f'    "{name}": {{\n      "file": "bedienung",\n      "cuts": [\n        {rows}\n      ]\n    }}')
    # Preserve the other banks byte for byte.
    text = re.sub(r',\n    "[^"]+": \{\n      "file": "bedienung",.*?\n    \}', '', text, flags=re.S)
    head, tail = text.split('\n  },\n  "beds"')
    text = head + ',\n' + ',\n'.join(entries) + '\n  },\n  "beds"' + tail
    json.loads(text)
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', '1', '-i', '-',
                    '-b:a', '128k', str(KLANG / 'bedienung.mp3')], input=np.concatenate(waves).astype('f4').tobytes(), check=True)
    path.write_text(text)


if __name__ == '__main__':
    write()
