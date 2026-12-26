#!/usr/bin/env python3
"""Holt Wendelins Aufnahmen aus der Browserfassung (586f04bf) und schreibt dazu, wann er was mit welcher Miene sagt:
    vogt.py      (soundfile)
Die Stimme ist von ElevenLabs (eleven_v4, Stimme Callum), siehe godot/lizenzen/Klang.txt."""
import io
import json
import subprocess
from pathlib import Path

import soundfile as sf

KLANG = Path(__file__).resolve().parents[1] / 'godot/klang'
# ab wann, mit welcher Miene, was darunter steht
SAGT = {
    '01': [(0, 'froh', 'Ah! Die neue Herrschaft!'), (2.36, 'vogt', 'Ich hatte eine Rede vorbereitet …'), (4.5, 'beleidigt', 'Die Gans hat sie gefressen.')],
    '26': [(0, 'vogt', 'Schlaft ruhig, Herrschaft.'), (1.62, 'ernst', 'Ich halte Wache.')],
    '27': [(0, 'froh', 'Ihr seid zurück!'), (1.3, 'schelmisch', 'Es ist nichts passiert! Gar nichts!'), (4.0, 'ernst', 'Wieso, was habt Ihr gehört?')],
    '32': [(0, 'besorgt', 'Was? Wer?'), (1.6, 'vogt', 'Ich schlafe nicht! Ich denke!'), (4.1, 'vogt', 'Mit den Augen zu.')],
    '33': [(0, 'vogt', 'Ja?'), (.9, 'ernst', 'JA?!'), (2.0, 'beleidigt', 'Ihr wollt gar nichts.'), (3.6, 'schelmisch', 'Ihr drückt nur gern auf mir herum.')],
    '75': [(0, 'froh', 'Hihi! Nicht da! Da bin ich kitzlig!'), (3.9, 'ernst', 'Ich meine: Herrschaft!')],
    '79': [(0, 'vogt', 'Alles ruhig, Herrschaft.'), (2.2, 'besorgt', 'Was war das?!'), (3.6, 'froh', 'Ach so. Das war ich.')],
    '80': [(0, 'froh', 'Da seid Ihr ja! Ich hatte alles im Griff!'), (3.0, 'ernst', 'Geht bloß nicht in die Küche!')],
    '87': [(0, 'froh', 'Heute hab ich schon drei Sachen geschafft!'), (2.7, 'vogt', 'Aufstehen. Frühstück.'), (4.95, 'froh', 'Und das hier!')],
    '88': [(0, 'vogt', 'Ich hab eine Liste gemacht, was heute zu tun ist.'), (3.0, 'beleidigt', 'Erstens: Liste suchen.')],
    '89': [(0, 'beleidigt', 'Herrschaft, ich hab nur zwei Ohren.'), (3.65, 'ernst', 'Und Ihr seid in BEIDEN!')],
}
buch = {}
for nr, teile in SAGT.items():
    roh = subprocess.run(['git', 'show', f'586f04bf:public/voice/steward_{nr}.mp3'], check=True, capture_output=True).stdout
    (KLANG / f'vogt_{nr}.mp3').write_bytes(roh)
    d, rate = sf.read(io.BytesIO(roh))
    buch[nr] = {'dauer': round(len(d) / rate, 2), 'teile': teile}
(KLANG / 'vogt.json').write_text(json.dumps(buch, ensure_ascii=False, separators=(',', ':')) + '\n')
print(len(buch), sum((KLANG / f'vogt_{k}.mp3').stat().st_size for k in buch) // 1024, 'kB')
