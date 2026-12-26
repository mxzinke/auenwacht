#!/usr/bin/env python3
"""Holt Wendelins Aufnahmen aus der Browserfassung (586f04bf) und schreibt dazu, wann er was sagt und wie weit der Mund aufgeht:
    vogt.py      (numpy, soundfile)
Die Stimme ist von ElevenLabs (eleven_v4, Stimme Callum), siehe lizenzen/Klang.txt."""
import io
import json
import subprocess
from pathlib import Path

import numpy as np
import soundfile as sf

KLANG = Path(__file__).resolve().parents[1] / 'godot/klang'
# ab wann, mit welcher Miene, was darunter steht
SAGT = {
    '01': [(0, 'froh', 'Ah! Die neue Herrschaft!'), (2.36, 'vogt', 'Ich hatte eine Rede vorbereitet …'), (4.5, 'still', 'Die Gans hat sie gefressen.')],
    '26': [(0, 'vogt', 'Schlaft ruhig, Herrschaft.'), (1.62, 'still', 'Ich halte Wache.')],
    '27': [(0, 'froh', 'Ihr seid zurück!'), (1.3, 'vogt', 'Es ist nichts passiert! Gar nichts!'), (4.0, 'ernst', 'Wieso, was habt Ihr gehört?')],
    '32': [(0, 'still', 'Was? Wer?'), (1.6, 'vogt', 'Ich schlafe nicht! Ich denke!'), (4.1, 'still', 'Mit den Augen zu.')],
    '33': [(0, 'vogt', 'Ja?'), (.9, 'ernst', 'JA?!'), (2.0, 'still', 'Ihr wollt gar nichts.'), (3.6, 'vogt', 'Ihr drückt nur gern auf mir herum.')],
    '75': [(0, 'froh', 'Hihi! Nicht da! Da bin ich kitzlig!'), (3.9, 'ernst', 'Ich meine: Herrschaft!')],
    '79': [(0, 'vogt', 'Alles ruhig, Herrschaft.'), (2.2, 'ernst', 'Was war das?!'), (3.6, 'froh', 'Ach so. Das war ich.')],
    '80': [(0, 'froh', 'Da seid Ihr ja! Ich hatte alles im Griff!'), (3.0, 'ernst', 'Geht bloß nicht in die Küche!')],
    '87': [(0, 'froh', 'Heute hab ich schon drei Sachen geschafft!'), (2.7, 'vogt', 'Aufstehen. Frühstück.'), (4.95, 'froh', 'Und das hier!')],
    '88': [(0, 'vogt', 'Ich hab eine Liste gemacht, was heute zu tun ist.'), (3.0, 'still', 'Erstens: Liste suchen.')],
    '89': [(0, 'still', 'Herrschaft, ich hab nur zwei Ohren.'), (3.65, 'ernst', 'Und Ihr seid in BEIDEN!')],
}
JE = 25
buch = {}
for nr, teile in SAGT.items():
    roh = subprocess.run(['git', 'show', f'586f04bf:public/voice/steward_{nr}.mp3'], check=True, capture_output=True).stdout
    (KLANG / f'vogt_{nr}.mp3').write_bytes(roh)
    d, rate = sf.read(io.BytesIO(roh))
    d = d if d.ndim == 1 else d.mean(1)
    n = rate // JE
    h = np.array([np.sqrt((d[i:i + n] ** 2).mean()) for i in range(0, len(d), n)])
    h = np.clip(h / np.percentile(h, 93), 0, 1) ** .7
    # A jaw opens quicker than it closes.
    for i in range(1, len(h)):
        h[i] = max(h[i], h[i - 1] * .55)
    h[h < .16] = 0
    buch[nr] = {'dauer': round(len(d) / rate, 2), 'mund': [int(round(x * 9)) for x in h], 'teile': teile}
(KLANG / 'vogt.json').write_text(json.dumps(buch, ensure_ascii=False, separators=(',', ':')) + '\n')
print(len(buch), sum((KLANG / f'vogt_{k}.mp3').stat().st_size for k in buch) // 1024, 'kB')
