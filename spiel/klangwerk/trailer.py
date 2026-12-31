"""Auenwacht, trailer III. One village, one tune, from the cart to the gate.

    ~/.cache/auenwacht-audio/venv/bin/python spiel/klangwerk/trailer.py

Uses the game's local CC0 sample library (AUDIO_HOME/dl, including the
two single vowels in chor/ listed in recordings.txt), numpy, scipy,
soundfile, pyloudnorm and ffmpeg. Only writes musik.wav and musik.mp3 in
~/.cache/auenwacht-ablage/schaufenster/trailer/musik (or the given directory).
"""
import subprocess
import sys
from collections import Counter
from copy import copy
from pathlib import Path

import numpy as np
import pyloudnorm
import soundfile as sf
from scipy.signal import butter, fftconvolve, resample_poly, sosfiltfilt

from sampler import HOME, Instrument, RATE, Stage, hall, limit, longer
from score import BAND, DRUMS, SEATS, Piece

OUT = Path.home() / '.cache/auenwacht-ablage/schaufenster/trailer/musik'
MASTER = 48000
CUT, TITLE, END = 68.6, 69, 76

# To move an edit, change its second coordinate. The players follow the
# conductor, including the pick-ups and the fader moves. The audio never
# gets stretched. Black, title and delivery length remain locked.
CUTS = [(0, 0), (8, 8), (19, 19), (29, 29), (39, 39), (48, 48), (56, 56), (CUT, CUT), (TITLE, TITLE), (END, END)]


def film_time(t):
    return np.interp(t, *zip(*CUTS))


# A fifth out, a step further, then home. In winter the sixth and third fall.
CALL = "d4/2' a4/1 b4/2 a4/1 | f#4/2 e4/1 d4/3"
ANSWER = 'g4/2 b4/1 c5/2 b4/1 | a4/3'


class Passage(Piece):
    """Write in beats and conduct in film time. The bar lines stay on the cuts."""

    def __init__(self, start, lengths, beats=6, rubato=0.014):
        super().__init__(beats * 60 / lengths[0], beats, 1404 + start)
        self.marks = start + np.cumsum([0, *lengths])
        self.rubato = rubato

    def clock(self, seconds):
        bar = seconds / self.time(1)
        i = min(max(0, int(bar)), len(self.marks) - 2)
        a, b = self.marks[i:i + 2]
        return a + (bar - i) * (b - a) + self.rubato * np.sin(2 * np.pi * bar)

    def notes(self):
        for who, at, duration, note, force in self.parts:
            start = self.clock(at)
            yield start, who, self.clock(at + duration) - start, note, force


def arrival():
    p = Passage(0, [2] * 4, rubato=0.042)
    p.tune('tenor', 0, 'r/.22 d4/1.83 a4/.95 b4/1.93 a4/1.07 | f#4/2 e4/1 d4/2.42 r/.58', .51, legato=.98)
    p.tune('tenor', 2, ANSWER + ' r/1.05 a4/.95 e4/1', .5, legato=.94)
    return p


def building():
    p = Passage(8, [2, 2, 1.8, 1.8, 1.7, 1.7])
    p.tune('tenor', 0, CALL, .61, legato=.95)
    p.tune('tenor', 2, ANSWER + ' r/1 g4/1 a4/1', .58, legato=.93)
    p.tune('fiddle', 3, 'r/3 e4/2 f#4/1 | g4/2 d5/1 e5/2 d5/1 | c5/2 b4/1 a4/2 g4/1', .56, legato=.94)
    p.tune('tenor', 4, 'b4/3 g4/2 r/1 | e4/2 g4/1 a4/1 b4/1 c5/1', .43)
    p.harp(0, 'D D', '0+2 . 2 3 . 2', .53, 'lute', ring=.58)
    p.harp(2, 'G Am G C', '0 2 . 3 2 1', .49, 'lute', ring=.47)
    p.harp(0, 'D D G Am G C', '0 . . 2 . .', .51, low=2, ring=1.2)
    p.tune('short', 2, 'g2/1 r/2 d3/1 r/2 | a2/1 r/2 e3/1 r/2 | g2/2 r/1 b2/2 r/1 | c3/2 r/1 g2/1 a2/1 c3/1', .39)
    p.drums('drum', 0, 2, 'X..o..', .46)
    p.drums('drum', 2, 3, 'X.ox..', .49)
    p.drums('drum', 5, 1, 'X..xox', .54)
    p.drums('tap', 3, 3, '..x..o', .43)
    return p


def summer():
    p = Passage(19, [5/3] * 6)
    # A running bass under the dancers. The fiddle carries the answer while
    # the piper inhales, then the two turn in opposite directions.
    p.tune('tenor', 0, CALL, .7, legato=.93)
    p.tune('fiddle', 0, 'f#4/2 e4/1 d4/2 e4/1 | d4/3 r/1 a3/1 d4/1', .4)
    p.tune('fiddle', 2, "g4/2' b4/1 d5/2 b4/1 | c5/1 b4/1 a4/1 e5/2 d5/1", .69, legato=.94)
    p.tune('tenor', 2, 'b4/3 g4/2 r/1 | e4/2 a4/1 c5/3', .37)
    p.tune('alto', 4, "d5/2' c5/1 b4/1 a4/1 g4/1 | a4/1 b4/1 c5/1 d5/2 r/1", .64, legato=.9)
    p.tune('fiddle', 4, 'b4/2 a4/1 g4/1 f#4/1 e4/1 | e4/2 g4/1 f#4/2 r/1', .48)
    p.harp(0, 'D Bm G Am G', '0 . 2+3 1 . 2', .51, 'lute', ring=.42)
    p.tune('lute', 5, 'c4/1 e4/1 g4/1 d4/2 r/1', .49)
    p.tune('short', 0, 'd3/2 r/1 a2/2 r/1 | b2/2 r/1 f#3/1 a2/1 b2/1 | g2/2 r/1 d3/2 r/1 | a2/2 r/1 e3/2 r/1 | g2/2 r/1 b2/2 r/1 | c3/2 a2/1 d3/2 r/1', .54)
    p.pad('cellos', 0, 'D Bm G Am G', 'g2', .2)
    p.drums('drum', 0, 4, 'X.ox.x', .52)
    p.drums('drum', 4, 1, 'X.x.x.', .55)
    p.drums('drum', 5, 1, 'X..X..', .52)
    p.drums('jingles', 0, 5, '..x..o', .4)
    p.drums('tap', 2, 3, '.x..ox', .37)
    return p


def argument():
    p = Passage(29, [5/3] * 6, rubato=.027)
    # One wants the rising fifth, the other keeps insisting on the last word.
    p.tune('lute', 0, 'd4/2 a4/1 b4/1 r/1 a4/1 | f#4/2 e4/1 d4/2 r/1', .77, legato=.78)
    p.tune('dance', 0, 'r/3 d4/1 r/1 d4/1 | r/3 a3/1 d4/1 f#4/1', .55)
    p.tune('basspipe', 1, 'r/3 d4/2 e4/1 | g4/2 d4/1 e4/1 r/1 d4/1 | b3/2 a3/1 g3/2 r/1', .45, legato=.78)
    p.harp(0, 'D D G G', '0 . . 2 . .', .44, low=2, ring=.48)
    p.tune('dance', 2, 'r/1 b4/1 r/2 b4/1 r/1 | d5/1 b4/1 g4/1 a4/1 b4/1 d5/1', .61)
    p.tune('lute', 3, 'g3/1 b3/1 d4/1 g4/2 r/1 | a3/2 e4/1 c4/3 | d3/2 a3/1 d4/2 r/1', .64)
    p.tune('basspipe', 4, "a3/2' e4/1 c4/2 a3/1 | d4/2.2 a3/2.6 r/1.2", .57, legato=.86)
    p.tune('dance', 4, 'r/3 e4/1 r/1 c4/1 | a3/1 r/5', .48)
    p.drums('tap', 0, 3, 'x....o', .31)
    return p


def winter():
    p = Passage(39, [2.25] * 4, rubato=.05)
    p.tune('fiddle', 0, 'd4/2 a4/1 bb4/2 a4/1 | f4/2 e4/1 d4/2.15 r/.85', .35, legato=.98)
    p.tune('fiddle', 2, 'bb3/2 f4/1 e4/1.9 d4/1.1 | a3/5.82 r/.18', .29, legato=.97)
    return p


def spring():
    p = Passage(48, [2] * 4, beats=4)
    # First the same seven notes over a new bass, then the village spreads
    # beyond the octave. The horn takes up the fifth under the high strings.
    broad = "d4/1.5' a4/.5 b4/1.5 a4/.5 | f#4/1.5 e4/.5 d4/2"
    p.tune('tenor', 0, broad, .7)
    p.tune('fiddle', 0, broad, .74, 12, .98)
    p.tune('horn', 0, 'd3/2 g3/2 | b2/2 f#3/1 d3/1', .54)
    p.tune('violins', 0, 'f#4/2 g4/2 | a4/2 b4/2', .56)
    p.tune('violas', 0, 'a3/2 b3/2 | d4/4', .46)
    p.tune('bass', 0, 'd2/4 | b1/4 | g1/4 | a1/4', .41)
    p.tune('bowed', 0, 'd3/2 g2/2 | b2/3 a2/1 | g2/2 d3/2 | a2/2 e3/1 a2/1', .42)
    p.tune('horn', 2, "g3/1.5' d4/.5 b3/1 d4/1 | a3/2 e3/1 a3/1", .58)
    p.tune('fiddle', 2, 'g4/1.5 d5/.5 e5/1 d5/1 | a5/2 g5/.5 f#5/.5 e5/1', .84, legato=.98)
    p.tune('alto', 2, 'b4/1.5 a4/.5 g4/1 b4/1 | d5/2 c#5/1 a4/1', .66)
    p.tune('violins', 2, 'd5/2 b4/2 | f#5/2 e5/2', .63)
    p.tune('violas', 2, 'b3/2 d4/2 | a3/4', .53)
    p.harp(0, 'D Bm G A5', '0+3 2 3 . 5 4 3 2', .52, low=2, ring=1.1)
    p.harp(0, 'D Bm G A5', '0+2+3 . 2 . 3 . 2 1', .56, 'lute', ring=.69)
    p.drums('big', 0, 1, 'X...', .54)
    p.drums('big', 2, 2, 'X...', .55)
    p.drums('drum', 0, 3, 'X..ox.xx', .57)
    p.drums('drum', 3, 1, 'X.x.Xxxx', .64)
    p.drums('jingles', 0, 3, '..x...o.', .43)
    p.drums('rope', 3, 1, '........o.oxoxxX', .53)
    # The long vowels open out behind the call. A second horn on the far
    # side answers in short notes, with the low strings in contrary motion.
    p.tune('choir', 0, 'd3/2 g3/2 | f#3/2 d3/2 | g3/4 | e3/4', .60)
    p.tune('choir', 0, 'a3/2 b3/2 | d4/4 | b3/4 | a3/4', .55)
    p.tune('call', 0, 'd4/1 r/2 a3/1 | b3/1 r/1 f#3/1 a3/1', .49)
    p.tune('call', 2, 'g3/1 r/1 d4/1 b3/1 | a3/1 r/1 e3/1 a3/1', .61)
    p.tune('violins', 0, 'd5/2 b4/2 | f#4/2 d5/2 | g4/2 g5/2 | a5/2 a4/2', .43)
    p.tune('kettle', 0, "d3/1.5' r/2.5 | b2/1 r/2 a2/1 | g2/1.5' r/1.5 d3/1 | a2/1 r/1 a2/1 r/1", .69)
    p.tune('roll', 3, 'r/2 c4/2', .56)
    return p


def siege():
    p = Passage(56, [1.8] * 7, beats=4, rubato=.008)
    # Three, three, two. Leave the top of the first bar to the horn in the film.
    tread = "d3/.5' d3/.5 a2/.5 d3/.5' d3/.5 a2/.5 f3/.5 e3/.5"
    p.tune('short', 0, tread + " | d3/.5 d3/.5 a2/.5 d3/.5' f3/.5 a3/.5 g3/.5 e3/.5", .69, legato=.81)
    p.tune('short', 2, "bb2/.5' bb2/.5 f3/.5 bb2/.5 d3/.5 f3/.5 d3/.5 bb2/.5 | c3/.5' c3/.5 g2/.5 c3/.5 e3/.5 g3/.5 e3/.5 c3/.5", .71, legato=.81)
    p.tune('short', 4, tread + " | g2/.5' g2/.5 d3/.5 g2/.5 bb2/.5 d3/.5 g3/.5 f3/.5 | a2/.5' a2/.5 e3/.5 a2/.5 c#3/.5 e3/.5 a3/.5 c#4/.5", .78, legato=.82)
    p.tune('bass', 0, 'd2/8 | bb1/4 | c2/4 | d2/4 | g1/4 | a1/4', .28)
    p.tune('bowed', 0, 'd2/3 a2/1 | d2/1.5 a2/.5 bb2/1 a2/1 | f2/1.5 e2/.5 d2/2', .52)
    p.tune('horn', 1, "d3/1.5' a3/.5 bb3/1 a3/1 | f3/1.5 e3/.5 d3/1 r/1", .61, legato=.95)
    p.tune('shiver', 1, 'a4/4 | f4/4 | g4/4 | a4/4 | bb4/4 | c#5/4', .37)
    p.tune('fiddle', 2, 'r/2 d4/.5 f4/.5 a4/.5 bb4/.5 | c5/1.5 g4/.5 a4/1 g4/1 | d5/1.5 a4/.5 bb4/1 a4/1', .65)
    p.tune('horn', 3, 'c3/1.5 g3/.5 a3/1 g3/1 | d3/2 a3/2 | bb3/1.5 a3/.5 g3/1 d3/1 | a3/3 e3/1', .67)
    p.tune('dance', 4, 'd4/.5 a3/.5 d4/.5 f4/.5 d4/.5 a3/.5 f4/.5 a4/.5 | g4/.5 d4/.5 g4/.5 bb4/.5 g4/.5 d4/.5 g4/.5 bb4/.5 | a4/.5 e4/.5 a4/.5 c#5/.5 a4/.5 c#5/.5 e5/.5 r/.5', .59)
    p.tune('violins', 5, 'bb4/1.5 a4/.5 g4/2 | a4/2 c#5/2', .67)
    p.tune('bowed', 5, 'g2/2 d3/2 | a2/4', .52)
    for i, pattern in enumerate(['X.....x.', 'X..x..x.', 'X.......', 'X..x..x.', 'X...x.x.', 'X..x..x.', 'X...x...']):
        p.drums('big', i, 1, pattern, .56 + .022*i)
    p.drums('drum', 0, 2, 'X..oxoX.x.o.X.xo', .68)
    p.drums('drum', 2, 3, 'X.xoX.x.X..oX.xx', .57)
    p.drums('drum', 5, 2, 'X.x.X.oxX.xoX.xx', .63)
    p.drums('rope', 0, 1, 'X.....x.....x..o', .46)
    p.drums('rope', 1, 2, '....x..o....X.x.', .44)
    p.drums('rope', 3, 2, 'X...o.x.X...x.xx', .47)
    p.drums('rope', 5, 1, 'X...x.X.o.x.X.x.', .55)
    p.drums('rope', 6, 1, 'X...x.x.oxoxxXXX', .62)
    p.tune('kettle', 0, "d3/1' r/2 a2/1 | d3/1.5 r/1.5 a2/1 | bb2/2' r/2 | c3/1.5 r/1.5 g2/1", .72)
    p.tune('kettle', 4, "d3/1 r/2 d3/1 | g2/1.5' r/1.5 d3/1 | a2/1.5' r/1 a2/.5 a2/1", .8)
    p.tune('roll', 6, 'r/1.5 c4/2.5', .66)
    p.tune('call', 1, 'd4/1 r/2 a3/1 | bb3/1 r/1 f3/1 d3/1 | c4/1 r/2 g3/1 | d4/1 r/1 a3/1 d4/1', .56)
    p.tune('call', 5, "g3/1' r/1 d4/1 g3/1 | a3/1' r/1 e3/1 a3/1", .65)
    p.tune('violins', 1, 'd4/4 | bb3/2 f4/2 | e4/4 | f4/2 d4/2 | d4/4 | e4/4', .46)
    p.tune('violas', 2, 'f3/2 d3/2 | g3/4 | a3/4 | g3/4 | a3/4', .39)
    p.tune('choir', 2, 'd3/4 | c3/4 | d3/4 | g3/4 | e3/4', .43)
    p.tune('choir', 2, 'bb3/4 | g3/4 | a3/4 | bb3/4 | a3/4', .38)
    return p


def title():
    p = Passage(TITLE, [2, 2, 3], rubato=.038)
    p.tune('tenor', 0, "d4/2 a4/1 b4/2 a4/1 | f#4/2 e4/3.32 r/.68 | d4/3.15", .52, legato=.96)
    p.harp(0, 'D', '0 2 3 . . 2', .41, low=2, ring=2)
    p.tune('harp', 1, 'b2/1.5 d3/.5 a2/2 e3/1 a3/1', .43)
    p.harp(2, 'D', '0+2+3+4 . . . . .', .44, low=2, ring=2.6)
    return p


def choir():
    """Two recorded male vowels. Leave the breath and closing consonant out."""
    voices = []
    for file, start, stop, note in [('48171_538964-hq.mp3', .08, 2.28, 52.22), ('663189_3130497-hq.mp3', 1.05, 4.55, 58)]:
        audio, rate = sf.read(HOME / 'chor' / file, always_2d=True)
        wave = audio[round(rate * start):round(rate * stop)].mean(axis=1)
        wave = resample_poly(wave, RATE, rate)
        voices.append((wave / np.sqrt(np.mean(wave**2)), note))
    return voices


def sing(stage, voices, at, length, pitch, force):
    """Four seats to a part. Different breaths and natural vowel changes."""
    source, root = voices[1 if pitch >= 55 else 0]
    rng = stage.random
    t = np.arange(round((length + .5) * RATE)) / RATE
    for pan in (-.68, -.23, .23, .68):
        ratio = 2 ** ((pitch - root + rng.normal(0, .085)) / 12)
        start = rng.uniform(.0, .36) * RATE
        pos = start + t * RATE * ratio
        take = source
        if pos[-1] >= len(source):
            take = longer(source[:, None], int(pos[-1]) + 2)[:, 0]
        wave = np.interp(pos, np.arange(len(take)), take)
        envelope = np.minimum(1, t / rng.uniform(.27, .49)) * np.clip((length + .5 - t) / .4, 0, 1)
        wave *= envelope * (.84 + .16 * np.sin(np.pi * t / length)) * force * .054
        onset = at - rng.uniform(.075, .15)
        wave = wave[:round(CUT * RATE) - int(onset * RATE)]
        stage.put(wave[:, None], onset, pan, .86)


def players(names):
    band = {name: BAND[name]() for name in sorted(names - {'rope', 'choir', 'roll', 'kettle'})}
    band['roll'] = Instrument(DRUMS + 'Bass Drum 2', 'roll_fast_f.wav', release=.19, gain=.63, sustain=True)
    kettle = Instrument(DRUMS + 'Timpani 1/Hit', 'Timpani[123]_Hit_v4', release=.45, gain=2.3)
    # These three drums are labelled by size. First strong partial in MIDI.
    for take in kettle.takes:
        take['pitch'] = {1: 41.7, 2: 46.7, 3: 49.5}[int(take['name'][7])]
    band['kettle'] = kettle
    # The low rope drum with the snares engaged carries the rolls over the bass.
    band['rope'] = Instrument(DRUMS + 'Snare Drum, Rope Tension/Low', '_tsn_', soft='_vl1_|_vl2_', release=.25, gain=1.5)
    return band


def tenor_take(instrument, pitch, length, count):
    # The tenor has only one take per sampled pitch. Alternate neighbouring
    # fingerings and avoid the very slow-speaking low E on a passing note.
    near = sorted(instrument.takes, key=lambda take: abs(take['pitch'] - pitch))
    choices = [t for t in near if abs(t['pitch'] - pitch) < 2.15 and round(t['pitch']) > 60]
    if pitch == 64 and length < .6:
        take = next(t for t in choices if round(t['pitch']) == 66)
    else:
        take = choices[0 if pitch == 62 else count % len(choices)]
    pipe = copy(instrument)
    pipe.takes = [take]
    return pipe


# The bow has to start moving before the beat. Times are in seconds.
LEAD = dict(fiddle=.04, dance=.024, short=.048, bowed=.05, horn=.045, call=.038, kettle=.009,
            violins=.17, violas=.15, bass=.1, tenor=.023, basspipe=.036)
GAIN = dict(big=1.94, rope=2.15, drum=1.82, short=.88, bowed=.83, bass=.93, call=.81)
PAN = dict(SEATS, call=(.45, .57), horn=(-.21, .71), violins=(-.46, .67), violas=(.43, .5),
           kettle=(.12, .39), roll=(.0, .44), rope=(-.1, .34))


def play():
    passages = [arrival(), building(), summer(), argument(), winter(), spring(), siege(), title()]
    notes = sorted(note for p in passages for note in p.notes())
    instruments = players({n[1] for n in notes})
    counts = Counter()
    stage = Stage(END, seed=1404)
    voices = choir()
    for at, who, length, pitch, force in notes:
        start = film_time(at)
        length = film_time(at + length) - start
        if who == 'choir':
            sing(stage, voices, start, length, pitch, force)
            continue
        solo = 38.9 <= at < 47.9
        if who == 'fiddle' and length < .32 and not solo:
            who = 'dance'
        pan, send = PAN[who]
        inst = instruments[who]
        if who == 'tenor':
            inst = tenor_take(inst, pitch, length, counts[pitch])
            counts[pitch] += 1
        hit = who in ('rope', 'drum', 'tap', 'jingles', 'big', 'kettle', 'roll')
        lead = LEAD.get(who, 0)
        drift = stage.random.normal(0, .13 if hit else .018)
        wave = inst.note(pitch + drift, length + lead * .65, force)
        gain = GAIN.get(who, 1)
        if who == 'tenor':
            gain *= {71: .87, 67: 1.12, 72: 1.14, 64: 1.13}.get(pitch, 1)
        if who == 'fiddle' and solo:
            # The winter bow grows into the change of mode, still alone.
            wave = .48 * wave + .52 * sosfiltfilt(butter(1, 1350, fs=RATE, output='sos'), wave, axis=0)
            send *= 1.4
            if at > 45.5:
                wave *= np.linspace(.84, 1.9, len(wave))[:, None]
        if 47.8 < at < 56 and who == 'fiddle' and pitch >= 78:
            gain *= .81
        if at > 55.9 and who == 'short':
            gain *= 1.1
        if who == 'roll':
            wave *= np.minimum(np.arange(len(wave)) / (length * RATE), 1)[:, None] ** 1.4
        if who == 'rope' and (at < 56 or at > 67.6):
            gain *= 1.46
        if who == 'big':
            # Damp the skin between strokes to leave the next one clear.
            wave *= np.exp(-np.arange(len(wave)) / (.43 * RATE))[:, None]
        if hit:
            send *= .68
        if at < 7.9 or at > CUT or solo:
            pan *= .36
            send *= 1.28
        onset = max(TITLE if at > CUT else 0, start - lead)
        if at < CUT:
            wave = wave[:round(CUT * RATE) - int(onset * RATE)]
        stage.put(wave * gain, onset, pan, send)
    return stage


def mixdown(stage):
    # The stroke on black cuts off the room as well as the players. Start the
    # room anew for the title so no trace of the drum roll can bleed through.
    room = hall(1.85, 5100, 13)
    mix = np.zeros((END * RATE, 2))
    for section in (slice(0, round(CUT * RATE)), slice(TITLE * RATE, END * RATE)):
        dry, send = stage.dry[section], stage.wet[section]
        wet = fftconvolve(send, room, axes=0)[:len(dry)]
        mix[section] = dry + .44 * wet
    mix = sosfiltfilt(butter(2, 34, 'highpass', fs=RATE, output='sos'), mix, axis=0)
    mix = resample_poly(mix, MASTER, RATE, axis=0)
    t = np.arange(len(mix)) / MASTER
    # Ride the soloists and leave headroom for the return of the full band.
    levels = [
        (0, 1), (4, 1.3), (7.5, 1.7), (8.5, .15), (15, .55), (19, 0),
        (22, .45), (26, .95), (28.6, 1), (29, 4.5), (31, 4.5), (33, 2.3),
        (36.5, 1.5), (37.5, 0), (39, 4.4), (42, 4.4), (43, 6), (46.8, 6),
        (47.75, 4), (48, -4.9), (50.5, -5.6), (52, -5.3), (54, -4.0),
        (55.9, -3.5), (56.2, -.5), (57.6, -.5), (58, -2.15), (59.6, -3.15), (61, -4.2), (63.2, -3.5),
        (64.9, -3.65), (65.4, -3.75), (68.6, -3.25), (69, 1), (73, 1), (75, -1.5),
    ]
    times, gains = zip(*levels)
    mix *= (10 ** (np.interp(t, film_time(times), gains) / 20))[:, None]
    cut = round(CUT * MASTER)
    mix[cut - 384:cut] *= np.cos(np.linspace(0, np.pi/2, 384))[:, None]
    mix[cut:TITLE * MASTER] = 0
    mix[TITLE * MASTER:TITLE * MASTER + 96] *= np.linspace(0, 1, 96)[:, None]
    mix[-MASTER:] *= np.cos(np.linspace(0, np.pi/2, MASTER))[:, None]
    meter = pyloudnorm.Meter(MASTER)
    mix *= 10 ** ((-17 - meter.integrated_loudness(mix)) / 20)
    return limit(mix, .735)


def render(out):
    out.mkdir(parents=True, exist_ok=True)
    wave = mixdown(play())
    assert wave.shape == (END * MASTER, 2)
    assert not wave[round(CUT * MASTER):TITLE * MASTER].any()
    sf.write(out / 'musik.wav', wave, MASTER, subtype='PCM_24')
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', out / 'musik.wav', '-map_metadata', '-1',
                    '-c:a', 'libmp3lame', '-b:a', '256k', out / 'musik.mp3'], check=True)


if __name__ == '__main__':
    render(Path(sys.argv[1]) if len(sys.argv) > 1 else OUT)
