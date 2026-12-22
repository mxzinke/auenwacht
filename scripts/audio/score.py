"""The music of Auenwacht: short pieces in the old modes, written for this game.

  score.py [name ...]    render to AUDIO_HOME/score/<name>.wav

Notes read `pitch/beats`; r rests, ~ ties a grace note to the next tone, ' marks an accent.
"""
import subprocess, sys
from pathlib import Path

import numpy as np
import soundfile as sf

from sampler import HOME, RATE, Instrument, Stage, hall, midi

PIPES = 'vcsl/Aerophones/Edge-blown Aerophones/'
STRINGS = 'vcsl/Chordophones/'
DRUMS = 'vcsl/Membranophones/Struck Membranophones/'
BAND = {
    'harp': lambda: Instrument(STRINGS + 'Composite Chordophones/Folk Harp', soft='_v2_', release=0.7, gain=1.5),
    'lute': lambda: Instrument(STRINGS + 'Composite Chordophones/Strumstick/Finger', '_vl[12]_', soft='_vl1_', release=0.25, gain=1.0),
    'psaltery': lambda: Instrument(STRINGS + 'Zithers/Psaltery, Bowed and Plucked/LongBow', attack=0.09, release=0.5, gain=0.21, sustain=True),
    'plucked': lambda: Instrument(STRINGS + 'Zithers/Psaltery, Bowed and Plucked/Pluck', release=0.6, gain=0.9),
    'alto': lambda: Instrument(PIPES + 'Baroque Alto Recorder/Sustain', attack=0.03, release=0.09, gain=0.62, sustain=True),
    'tenor': lambda: Instrument(PIPES + 'Baroque Tenor Recorder/Sustain', attack=0.035, release=0.1, gain=0.8, sustain=True),
    'soprano': lambda: Instrument(PIPES + 'Baroque Soprano Recorder/Sustain', attack=0.02, release=0.07, gain=0.42, sustain=True),
    'basspipe': lambda: Instrument(PIPES + 'Baroque Bass Recorder/Sustain', attack=0.04, release=0.08, gain=0.69, sustain=True),
    'tongue': lambda: Instrument(PIPES + 'Baroque Alto Recorder/Staccato', release=0.065, gain=1.65),
    'short': lambda: Instrument('vsco/Strings/Cello Section/spic', soft='_v1_', release=0.16, gain=2.3),
    'dance': lambda: Instrument('vsco/Strings/Solo Violin/spic', soft='_v1_', release=0.12, gain=1.55),
    'call': lambda: Instrument('vsco/Brass/F Horn/stac', '_v[23]_', soft='_v2_', release=0.19, gain=2.4),
    'rope': lambda: Instrument(DRUMS + 'Snare Drum, Rope Tension/Low', '_ns_', soft='_vl1_', release=0.25, gain=1.5),
    'organ': lambda: Instrument(PIPES + "Renaissance Organ/8'", attack=0.25, release=0.6, gain=0.5, sustain=True),
    'fiddle': lambda: Instrument('vsco/Strings/Solo Violin/Arco Vib', soft='_p', attack=0.05, release=0.14, gain=0.55, sustain=True, octave=0),
    'violins': lambda: Instrument('vsco/Strings/Violin Section/susVib', soft='_v1', attack=0.5, release=0.8, gain=0.5, sustain=True),
    # The players' low E sings almost only its fifth overtone, so their D takes its place.
    'violas': lambda: Instrument('vsco/Strings/Viola Section/susvib', 'susvib_(?!E2)', soft='_v1_', attack=0.45, release=0.8, gain=0.4, sustain=True),
    'cellos': lambda: Instrument('vsco/Strings/Cello Section/susvib', soft='_v1_', attack=0.35, release=0.7, gain=0.5, sustain=True),
    'bowed': lambda: Instrument('vsco/Strings/Cello Section/susvib', soft='_v1_', attack=0.03, release=0.12, gain=0.8, sustain=True),
    'bass': lambda: Instrument('vsco/Strings/Solo Contrabass/SusVib', soft='_v1_', attack=0.3, release=0.7, gain=0.8, sustain=True),
    'shiver': lambda: Instrument('vsco/Strings/Violin Section/Trem', soft='_v1', attack=0.6, release=0.6, gain=0.4, sustain=True),
    'horn': lambda: Instrument('vsco/Brass/F Horn/sus', '_v[23]_', soft='_v2_', attack=0.06, release=0.35, gain=0.8, sustain=True),
    'drum': lambda: Instrument(DRUMS + 'Frame Drum', 'HDrumL_Hit_', soft='_v2_', release=2, gain=1.5),
    'tap': lambda: Instrument(DRUMS + 'Frame Drum', 'HDrumS_(HitMuted|Hand)', soft='_v2_|Hand', release=2, gain=0.75),
    'big': lambda: Instrument(DRUMS + 'Bass Drum 2', 'hit_(mp|mf|f)', soft='_mp|_mf', release=3, gain=1.5),
    'jingles': lambda: Instrument('vcsl/Idiophones/Struck Idiophones/Tambourine 1', 'Hit|Shake', soft='_v1_|Shake', release=2, gain=0.35),
}
SEATS = dict(
    basspipe=(-0.08, 0.37), tongue=(0.12, 0.32), short=(0.22, 0.27), dance=(0.24, 0.28), call=(-0.35, 0.48), rope=(-0.27, 0.24),
    harp=(-0.28, 0.34), lute=(0.3, 0.26), psaltery=(0.2, 0.75), plucked=(-0.4, 0.5), alto=(0.12, 0.42), tenor=(-0.1, 0.42),
    soprano=(0.1, 0.36), organ=(0.0, 0.8), fiddle=(0.24, 0.42), violins=(-0.35, 0.7), violas=(0.3, 0.44), cellos=(0.38, 0.36),
    bowed=(0.34, 0.4), bass=(0.1, 0.4), shiver=(-0.4, 0.8), horn=(-0.35, 0.9), drum=(-0.08, 0.35), tap=(0.2, 0.3),
    big=(0.0, 0.5), jingles=(0.42, 0.4),
)  # fmt: skip
CHORDS = {
    'Dm': 'd f a', 'D5': 'd a d', 'C': 'c e g', 'F': 'f a c', 'G': 'g b d', 'Am': 'a c e', 'A5': 'a e a', 'Em': 'e g b', 'G5': 'g d g', 'D': 'd f# a',
}  # fmt: skip


class Piece:
    def __init__(self, tempo, bar, seed=1):
        self.beat, self.bar, self.at = 60 / tempo, bar, 0.0
        self.parts, self.random = [], np.random.default_rng(seed)

    def time(self, bars):
        return bars * self.bar * self.beat

    def tune(self, who, bar, text, force=0.6, up=0, legato=1.0, swell=0.14):
        """A sung line: phrases breathe, downbeats weigh a little more, small notes hurry."""
        tokens = text.replace('|', ' ').split()
        total = sum(float(t.split('/')[1].rstrip("'")) for t in tokens)
        at = bar * self.bar
        begin = at
        for token in tokens:
            name, length = token.split('/')
            accent = 0.13 if length.endswith("'") else 0.0
            length = float(length.rstrip("'"))
            if name != 'r':
                phrase = np.sin(np.pi * min(1, (at - begin + length / 2) / total)) - 0.45
                strong = 0.06 if at % self.bar < 0.01 else 0.0
                loud = np.clip(force + swell * phrase + strong + accent + self.random.normal(0, 0.02), 0.12, 1)
                grace, _, name = name.rpartition('~')
                moment = at * self.beat + self.random.normal(0, 0.007)
                if grace:
                    self.parts.append((who, moment - 0.02, 0.085, midi(grace) + up, loud * 0.8))
                    moment += 0.07
                duration = length * self.beat * legato - (0.07 if grace else 0)
                if who in ('alto', 'tenor', 'basspipe', 'soprano', 'horn'):
                    duration = min(duration, length * self.beat * 0.96)
                    if (at + length) % (4 * self.bar) == 0:
                        duration -= 0.09
                self.parts.append((who, moment, max(duration, 0.06), midi(name) + up, loud))
            at += length
        return at / self.bar

    def harp(self, bar, chords, pattern, force=0.45, who='harp', low=3, ring=2.4):
        """Broken chords: the pattern names steps through root, third, fifth and their octaves."""
        for index, chord in enumerate(chords.split()):
            tones = [midi(t + str(low)) for t in CHORDS[chord].split()]
            tones = [t if i == 0 or t > tones[0] else t + 12 for i, t in enumerate(tones)]
            steps = pattern.split()
            for number, step in enumerate(steps):
                if step == '.':
                    continue
                when = (bar + index) * self.bar + number * self.bar / len(steps)
                for voice, part in enumerate(step.split('+')):
                    degree = int(part)
                    note = tones[degree % 3] + 12 * (degree // 3)
                    loud = force + (0.12 if number == 0 else 0) - 0.03 * (number % 2) + self.random.normal(0, 0.03)
                    self.parts.append((who, when * self.beat + voice * 0.016 + self.random.normal(0, 0.008), ring, note, np.clip(loud, 0.1, 1)))

    def pad(self, who, bar, chords, voices, force=0.4, length=1):
        """Held notes under the tune; a voice that stays on its note is tied over the bar line."""
        held = {}
        names = chords.split() + ['end']
        for index, chord in enumerate(names):
            wanted = set()
            if chord != 'end':
                tones = [midi(t + '0') % 12 for t in CHORDS[chord].split()]
                for voice in voices.split():
                    near = midi(voice)
                    wanted.add(min((n for n in range(near - 7, near + 8) if n % 12 in tones), key=lambda n: abs(n - near)))
            for note in [n for n in held if n not in wanted]:
                start = held.pop(note)
                self.parts.append((who, self.time(bar + start * length), self.time((index - start) * length) + 0.12, note, force + self.random.normal(0, 0.02)))
            for note in wanted:
                held.setdefault(note, index)

    def drums(self, who, bar, bars, pattern, force=0.5):
        steps = pattern.replace(' ', '')
        for index in range(bars):
            for number, step in enumerate(steps):
                if step in 'xXo':
                    when = (bar + index + number / len(steps)) * self.bar * self.beat + self.random.normal(0, 0.005)
                    loud = force + dict(X=0.2, x=0.0, o=-0.2)[step] + self.random.normal(0, 0.035)
                    self.parts.append((who, max(0, when), 1.6, 60, float(np.clip(loud, 0.08, 1))))

    def render(self, name, loudness):
        # Shared timing curve returns to zero at each bar line, including loop joins.
        CACHE.clear()
        space = dict(nacht=2.5, werktag=1.1, fest=0.95, fehde=1.05, kampf=1.25, wache=1.9).get(name, 1.65)
        room = hall(space)
        wet = 0.33 if space < 1.4 else 0.46
        stage = Stage(max(at + length for _, at, length, _, _ in self.parts), 5)
        for who, at, length, note, loud in self.parts:
            if who == 'fiddle' and length < 0.34:
                who = 'dance'
            if who == 'alto' and length < 0.32:
                who = 'tongue'
            if who == 'plucked' and note < 68:
                who = 'harp'
            at += self.beat * 0.022 * np.sin(2 * np.pi * at / self.time(1))
            pan, send = SEATS[who]
            sound = player(who).note(note, length, float(loud))
            if name in ('fehde', 'kampf') and who in ('rope', 'drum', 'big'):
                sound *= 2.2 if who == 'rope' else 1.65
                send *= 0.56
            stage.put(sound, at + 0.05, pan, send)
        return stage.master(room, loudness, wet)


CACHE = {}


def player(who):
    if who not in CACHE:
        CACHE[who] = BAND[who]()
    return CACHE[who]


def morgen():
    """First light, G Mixolydian: harp and alto recorder, later a second voice below."""
    p = Piece(84, 3, 11)
    a = 'g4/2 a4/1 | b4/1.5 c5/.5 d5/1 | c5/1 a4/1 f4/1 | g4/3 | b4/2 c5/1 | d5/1.5 e5/.5 d5/1 | c5/.5 b4/.5 a4/1 f4/1 | a4~g4/3'
    b = 'd5/2 e5/1 | f5/1.5 e5/.5 d5/1 | c5/1 d5/1 e5/1 | e5~d5/3 | b4/1 c5/1 d5/1 | c5/1.5 b4/.5 a4/1 | g4/1 f4/1 a4/1 | a4~g4/3'
    under = 'd4/3 | g4/2 f4/1 | e4/1 f4/2 | d4/3 | g4/2 a4/1 | b4/1.5 c5/.5 b4/1 | a4/1 f4/1 c4/1 | d4/3'
    ca, cb = 'G G F G G G F G', 'G Dm C G G F F G'
    soft, flow = '0 2 3 4 3 2', '0 2 4 5 4 3'
    p.harp(0, 'G5 G F G', soft, 0.36, low=2)
    p.harp(4, ca, soft, 0.4, low=2)
    p.tune('alto', 4, a, 0.5)
    p.harp(12, ca, flow, 0.44, low=2)
    p.tune('alto', 12, a, 0.56)
    p.tune('tenor', 16, under.split('|', 4)[4], 0.47)
    p.pad('violas', 12, 'G G F G', 'g3', 0.19)
    p.harp(20, cb, flow, 0.47, low=2)
    p.tune('alto', 20, b, 0.62)
    p.pad('violas', 24, 'G F F G', 'b3', 0.22)
    p.pad('cellos', 20, cb, 'g2', 0.3)
    p.harp(28, ca, soft, 0.4, low=2)
    p.tune('tenor', 28, a.rsplit('|', 2)[0] + '| e5/1 d5/.5 c5/.5 a4/1 | f4/1 g4/2', 0.5)
    p.harp(36, 'G F G5', soft, 0.33, low=2)
    p.harp(39, 'G5', '0+2+3+5 . . . . .', 0.3, low=2, ring=5)
    return p


def werktag():
    """People at work, D Dorian in six: plucked strings, a hand drum, tenor recorder and fiddle take turns."""
    p = Piece(212, 6, 12)
    a = "d4/2' e4/1 f4/2 e4/1 | d4/2 c4/1 a3/3 | c4/2 d4/1 e4/2 c4/1 | d4/3 a4/3 | d4/2' e4/1 f4/2 g4/1 | a4/2 g4/1 e4/3 | f4/1 e4/1 d4/1 e4/2 c4/1 | e4~d4/6"
    b = "a4/2' a4/1 g4/2 e4/1 | f4/2 g4/1 a4/3 | g4/2 f4/1 e4/2 d4/1 | f4~e4/3 c4/3 | d4/2' e4/1 f4/2 e4/1 | d4/2 c4/1 b3/2 c4/1 | a3/1 b3/1 c4/1 e4/2 c4/1 | e4~d4/6"
    ca, cb = 'Dm Am C Dm Dm Am C D5', 'Am F C C Dm G Am D5'
    strum, walk = '0 . 2 3 . 2', '0 2 3 4 3 2'
    beat, light = 'X.o x.o', 'x.. o..'
    p.harp(0, 'D5 D5 C D5', strum, 0.5, 'lute', 3, 1.2)
    p.drums('drum', 2, 2, light, 0.4)
    at = 4
    for who, tune, chords, mate in [
        ('tenor', a, ca, None), ('tenor', b, cb, 'harp'), ('fiddle', a, ca, 'harp'), ('fiddle', b, cb, 'harp'),
        ('both', a, ca, 'harp'), ('both', b, cb, 'harp'), ('tenor', a, ca, None),
    ]:  # fmt: skip
        p.harp(at, chords, strum, 0.5, 'lute', 3, 1.2)
        if mate:
            p.harp(at, chords, walk, 0.3, low=2, ring=1.4)
        if who in ('tenor', 'both'):
            p.tune('tenor', at, tune, 0.62, 12, 0.94)
        if who in ('fiddle', 'both'):
            p.tune('fiddle', at, tune, 0.42 if who == 'fiddle' else 0.36, 12 if who == 'fiddle' else 0, 0.97)
        skip = 4 if at == 20 else 0
        p.drums('drum', at + skip, 8 - skip, beat if mate else light, 0.44 if mate else 0.36)
        if who == 'both':
            p.pad('bowed', at, chords, 'd3', 0.3)
            if at == 36:
                p.drums('tap', at, 8, '..x o.x', 0.36)
        at += 8
    p.harp(at, 'D5 C D5', strum, 0.42, 'lute', 3, 1.4)
    p.harp(at + 3, 'D5', '0+2+3 . . . . .', 0.4, 'lute', 3, 4)
    p.drums('drum', at + 3, 1, 'x.....', 0.34)
    return p


def wanderung():
    """A wide afternoon, A Dorian: the fiddle walks, harp and low strings keep it company."""
    p = Piece(88, 4, 13)
    a = 'e4/1 g4/1 a4/1.5 b4/.5 | c5/1 b4/.5 a4/.5 b4/1 g4/1 | a4/1.5 g4/.5 e4/1 d4/1 | f#4~e4/4 | e4/1 g4/1 a4/1.5 b4/.5 | c5/1 d5/.5 c5/.5 b4/1 g4/1 | f#4/1 g4/.5 e4/.5 g4/1 b4/1 | b4~a4/4'
    b = 'e5/1.5 d5/.5 c5/1 b4/1 | c5/.5 b4/.5 a4/1 g4/2 | f#4/1 a4/1 d5/1 c5/1 | b4/3 r/1 | e5/1.5 d5/.5 c5/1 b4/1 | d5/1 c5/.5 b4/.5 a4/1 g4/1 | e4/1 g4/1 b4/1 g4/1 | b4~a4/4'
    ca, cb = 'Am G Am Em Am G Em Am', 'Am C D Em C G Em Am'
    roll = '0 2 3 . 5 4 . 2'
    p.harp(0, 'A5 G5 A5', '0 2 3 5 3 2 3 2', 0.34, low=2)
    p.harp(3, ca, '0 2 3 5 3 2 3 2', 0.38, low=2)
    p.tune('fiddle', 3, a, 0.4)
    p.pad('cellos', 7, 'Am G Em Am', 'a2', 0.24)
    p.harp(11, cb, roll, 0.45, low=2)
    p.tune('alto', 11, b, 0.56)
    p.pad('violas', 15, 'C G Em Am', 'e3', 0.21)
    p.pad('cellos', 11, cb, 'a2', 0.32)
    p.harp(19, ca, roll, 0.42, low=2)
    p.tune('fiddle', 19, a, 0.46)
    p.tune('tenor', 19, 'c4/2 e4/2 | e4/2 d4/2 | e4/2 c4/1 b3/1 | b3/4 | c4/2 e4/2 | e4/2 d4/2 | d4/2 e4/2 | e4/4', 0.4)
    p.pad('cellos', 23, 'Am G Em Am', 'a2', 0.24)
    p.harp(27, 'A5 G5', '0 2 3 5 3 2 3 2', 0.32, low=2)
    p.harp(29, 'A5', '0+2+3+5 . . . . . . .', 0.3, low=2, ring=6)
    return p


def abend():
    """Smoke over the roofs, D Dorian: tenor recorder, harp and dark strings."""
    p = Piece(66, 3, 14)
    a = 'a4/2 g4/1 | f4/1.5 g4/.5 a4/1 | e4/2 c4/1 | e4~d4/3 | f4/2 g4/1 | a4/1 c5/1 b4/1 | g4/1.5 f4/.5 e4/1 | g4~a4/3'
    b = 'd5/2 c5/1 | b4/1.5 c5/.5 a4/1 | g4/2 a4/1 | g4~f4/3 | e4/1 f4/1 g4/1 | a4/2 f4/1 | e4/1.5 d4/.5 c4/1 | e4~d4/3'
    ca, cb = 'Dm Dm C Dm F Am C Am', 'Dm G C F C Dm Am D5'
    sway = '0 2 3 4 3 2'
    p.harp(0, 'D5 D5', '0 . 2 3 . 2', 0.3, low=2)
    p.harp(2, ca, '0 . 2 4 3 .', 0.36, low=2)
    p.tune('tenor', 2, a, 0.5, 0, 1.03)
    p.pad('cellos', 6, 'F Am C Am', 'd3', 0.26)
    p.harp(10, cb, sway, 0.4, low=2)
    p.tune('tenor', 10, b, 0.56, 0, 1.03)
    p.pad('cellos', 10, cb, 'a2', 0.28)
    p.pad('violas', 14, 'C Dm Am D5', 'a3', 0.2)
    p.harp(18, ca, sway, 0.38, low=2)
    p.tune('fiddle', 18, a, 0.36, 0, 1.03)
    p.pad('violas', 22, 'F Am C Am', 'a3', 0.22)
    p.pad('cellos', 18, 'Dm Dm C Dm', 'd2', 0.25)
    p.harp(26, 'Dm C Dm', '0 . 2 3 . 2', 0.3, low=2)
    p.tune('tenor', 26, 'f4/2 e4/1 | g4/1.5 f4/.5 e4/1 | e4~d4/5', 0.38)
    p.harp(29, 'D5', '0+2+3 . . . . .', 0.28, low=2, ring=6)
    p.pad('cellos', 26, 'Dm C D5 D5', 'd3 a2', 0.24)
    return p


def nacht():
    """Stars over the keep: tenor recorder over a small organ, two bowed notes answer."""
    p = Piece(54, 4, 15)
    line = 'a4/3 g4/1 | e4/4 | f4/2 g4/2 | d4/4 | r/2 d4/1 e4/1 | g4/3 a4/1 | c5/2 b4/1 g4/1 | a4/4 | r/4 | d5/3 c5/1 | a4/4 | g4/2 e4/2 | d4/6 r/2'
    chords = 'Am C F D5 D5 G C Am Am Dm F C D5 D5'
    p.pad('organ', 0, 'D5 ' + chords, 'd3 a3', 0.3)
    p.pad('bass', 6, 'G C Am Am Dm F C D5 D5', 'd2', 0.18)
    p.tune('tenor', 1, line, 0.35, 0, 0.89)
    p.tune('psaltery', 10, 'r/2 c5/1 d5/1', 0.22)
    for bar, notes in [(0, 'd3 a3 d4'), (2, 'c3 g3 e4'), (4, 'd3 a3 f4'), (6, 'g3 d4 b4'), (8, 'a3 e4 c5'), (9, 'e4 a4 e5'), (11, 'f3 c4 a4'), (13, 'd3 a3 d4 a4'), (14, 'd4 a4 d5')]:
        for index, note in enumerate(notes.split()):
            p.tune('harp', bar + (0.5 + index * 0.5) / 4, f'{note}/4', 0.32 - 0.02 * index)
    return p


def winter():
    """Snow on the thatch, A Aeolian: plucked psaltery like icicles, a slow bow, distant violins."""
    p = Piece(72, 3, 16)
    a = 'e4/2 d4/1 | c4/1 b3/1 a3/1 | b3/2 g3/1 | a3/3 | c4/2 d4/1 | e4/1 g4/1 e4/1 | d4/2 b3/1 | a3/3'
    b = 'a4/2 g4/1 | e4/1 d4/1 c4/1 | d4/2 e4/1 | b3/3 | c4/1 d4/1 e4/1 | d4/1 b3/1 g3/1 | a3/2 g3/1 | a3/3'
    ca, cb = 'Am Am G Am C C G Am', 'Am C G Em C G Am Am'
    ice = '. 3 . 4 . 5'
    p.harp(0, 'A5 A5', '3 . 5 . 4 .', 0.3, 'plucked', 3, 2)
    p.harp(2, ca, ice, 0.26, 'plucked', 3, 2)
    p.harp(2, ca, '0 . . 2 . .', 0.34, low=2)
    p.tune('fiddle', 2, a, 0.32, 0, 0.94)
    p.harp(10, cb, ice, 0.28, 'plucked', 3, 2)
    p.harp(10, cb, '0 . 2 3 . .', 0.36, low=2)
    p.tune('basspipe', 10, b, 0.43, 0, 0.92)
    p.pad('violas', 12, 'G Em', 'b3', 0.17)
    p.pad('cellos', 14, 'C G Am Am', 'a2', 0.22)
    p.harp(18, ca, ice, 0.27, 'plucked', 3, 2)
    p.harp(18, ca, '0 . 2 3 . 2', 0.36, low=2)
    p.tune('harp', 18, a, 0.64, 0, 1.2)
    p.tune('plucked', 22, 'r/2 b4/1 | c5/1 e5/1 c5/1 | b4/2 r/1 | a4/3', 0.37)
    p.pad('violins', 22, 'C C G Am', 'e4', 0.16)
    p.harp(26, 'A5 G5', '3 . 5 . 4 .', 0.26, 'plucked', 3, 2)
    p.harp(28, 'A5', '0+2+3 . . 5 . .', 0.28, low=2, ring=5)
    return p


def gefahr():
    """Riders on the ridge: a low drone, a heartbeat, a horn that nobody blows for fun. Loops."""
    p = Piece(72, 4, 17)
    p.pad('bass', 0, 'D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5', 'd2', 0.26)
    p.pad('cellos', 0, 'D5 D5 D5 D5 C C D5 D5 D5 D5 F F D5 D5', 'd3 a2', 0.42)
    p.drums('drum', 0, 14, 'xo...... x.......'.replace(' ', ''), 0.5)
    p.drums('big', 4, 10, 'x...............', 0.34)
    p.drums('tap', 8, 6, '..o...o.x.o...oo', 0.36)
    p.tune('horn', 2, 'd3/1.5 a3/2.5 | r/4 | r/4 | d3/1 a3/1 c4/2 | a3/4 | r/4 | r/4 | d3/1 a3/1 d4/2 | c4/2 a3/2 | g3/4 | a3/4', 0.42)
    p.pad('shiver', 4, 'D5 D5 D5 D5 F F D5 D5 D5 D5', 'a4', 0.22)
    p.tune('bowed', 6, 'd3/.5 e3/.5 f3/1 e3/2 | d3/.5 e3/.5 f3/1 g3/2 | f3/.5 e3/.5 d3/1 c3/2 | d3/4 | d3/.5 e3/.5 f3/1 e3/2 | f3/.5 g3/.5 a3/1 g3/2 | f3/.5 e3/.5 d3/1 c3/2 | d3/4', 0.42)
    return p


def kampf():
    """Shield wall, D Dorian: drums first, low strings drive, horns and fiddle answer."""
    p = Piece(126, 4, 18)
    drive = "d3/.5' d3/.5 a3/.5 d3/.5 f3/.5' d3/.5 g3/.5 e3/.5 | d3/.5' d3/.5 a3/.5 d3/.5 c4/.5' a3/.5 g3/.5 e3/.5"
    lift = "f3/.5' f3/.5 c4/.5 f3/.5 a3/.5' f3/.5 c4/.5 a3/.5 | g3/.5' g3/.5 d4/.5 g3/.5 b3/.5' g3/.5 a3/.5 e3/.5"
    call = "d4/1.5' a3/.5 d4/1 e4/1 | f4/1.5' e4/.5 d4/1 c4/1 | d4/1.5' a3/.5 c4/1 g3/1 | a3/4"
    reply = "f4/1.5' g4/.5 a4/1 f4/1 | g4/1.5' f4/.5 e4/1 c4/1 | d4/1' f4/1 e4/1 c4/1 | d4/4"
    big, hand, tap = 'X...x...X.x.x...', 'X.xoX.xoX.xoXxox', '..x...x...x.x.xx'
    p.drums('big', 0, 32, big, 0.55)
    p.drums('drum', 0, 12, hand, 0.57)
    p.drums('drum', 16, 16, 'X..xX.oxX..xXxox', 0.56)
    p.drums('rope', 2, 10, '....x..o....X.x.', 0.46)
    p.drums('rope', 23, 1, 'X...x.x.oxoxxXXX', 0.55)
    p.drums('rope', 24, 8, 'X...o.x.X...x.xx', 0.54)
    p.drums('tap', 4, 8, tap, 0.4)
    for bar in range(2, 32, 2):
        p.tune('short', bar, lift if bar in (12, 20, 28) else drive, 0.72, 0, 0.85)
        if bar in (2, 6, 14, 18, 22, 26, 30):
            p.tune('bowed', bar, 'd2/2 a2/1 c3/1 | d2/3 r/1', 0.53)
    p.tune('horn', 4, call, 0.62, -12, 0.95)
    p.tune('fiddle', 8, reply, 0.64, 0, 0.92)
    p.tune('fiddle', 16, call, 0.62, 12, 0.9)
    p.pad('shiver', 12, 'F G Dm Dm Dm Dm C Am F G Dm Dm', 'a4', 0.3)
    p.tune('horn', 20, reply, 0.62, -12, 0.94)
    p.tune('fiddle', 24, call, 0.6, 12, 0.9)
    p.tune('horn', 24, call, 0.66, -12, 0.95)
    p.tune('horn', 28, reply, 0.68, -12, 0.95)
    p.pad('bass', 0, 'D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 D5 F G D5 D5 D5 D5 D5 D5 F G D5 D5 D5 D5 D5 D5 F G D5 D5', 'd2', 0.42)
    return p


def fest():
    """An estampie for wet shoes, G Mixolydian: every strain ends open, then closed."""
    p = Piece(330, 6, 19)
    head = "g4/2' a4/1 b4/2 c5/1 | d5/2 b4/1 d5/3 | c5/2 b4/1 a4/2 c5/1 |"
    opened, closed = ' b4/2 a4/1 f4/1 g4/1 a4/1', ' b4/1 a4/1 f4/1 a4~g4/3'
    second = "d5/2' e5/1 f5/2 e5/1 | d5/2 c5/1 b4/3 | c5/1 b4/1 a4/1 c5/2 a4/1 |"
    third = "g5/2' g5/1 f5/2 d5/1 | e5/2 f5/1 d5/3 | c5/1 d5/1 e5/1 d5/2 b4/1 |"
    chords, high = ('G G F F', 'G G F G5'), ('G G F F', 'G G F G5')
    beat = 'X.xo.x'
    strum = '0 . 2+3 0 2+3 .'
    p.harp(0, 'G5 G5 F G5', strum, 0.5, 'lute', 3, 0.7)
    p.drums('drum', 0, 4, beat, 0.5)
    at = 4
    for turn, (tune, who) in enumerate([(head, 'soprano'), (second, 'soprano'), (third, 'both'), (head, 'fiddle'), (second, 'fiddle'), (third, 'both'), (head, 'both')]):
        for half, end in enumerate((opened, closed)):
            if who in ('soprano', 'both'):
                p.tune('alto', at, tune + end, 0.53, 0, 0.86, 0.06)
            if who in ('fiddle', 'both'):
                p.tune('fiddle', at, tune + end, 0.56 if who == 'fiddle' else 0.4, 0 if tune == third or who == 'fiddle' else -12, 0.88, 0.06)
            p.harp(at, chords[half], strum, 0.52, 'lute', 3, 0.7)
            if turn not in (0, 3):
                p.pad('bowed', at, 'G5 G5 F ' + ('F' if not half else 'G5'), 'g2 d3', 0.3)
            p.drums('drum', at, 4, beat, 0.52)
            if turn in (2, 5, 6):
                p.drums('jingles', at, 4, '..x..x', 0.5)
            if turn > 4:
                p.drums('tap', at, 4, 'x.xxox', 0.4)
            at += 4
    p.harp(at, 'G5', '0+2+3 . . . . .', 0.6, 'lute', 3, 2.5)
    p.drums('drum', at, 1, 'X.....', 0.6)
    return p


def sieg():
    p = Piece(112, 4, 21)
    p.tune('call', 0, "d3/1' a3/.5 a3/.5", 0.76)
    p.tune('fiddle', 0.5, "d4/2' | c4/1 e4/1 d4/3.5", 0.62)
    p.tune('horn', 0.5, "d3/2 | c3/1 e3/1 d3/3.5", 0.67)
    p.tune('horn', 0, "d3/2 d3/2 | e3/1 a3/1 a3/3.5", 0.5)
    p.drums('drum', 0, 2, 'X..xx.x.X.x.X...', 0.55)
    p.harp(1.5, 'D', '0+2+3+4+5+6 . . .', 0.6, low=2, ring=4)
    return p


def fall():
    p = Piece(60, 4, 22)
    p.tune('bowed', 0, 'f3/1.5 e3/.5 d3/1 c3/1 | d3/4', 0.45, 0, 1.05)
    p.pad('bass', 0, 'D5 D5', 'd2', 0.34)
    p.drums('drum', 0, 1, 'x.......', 0.4)
    p.drums('drum', 1.01, 1, 'x.......', 0.34)
    return p


def fehde():
    """Outside the palisade. A Phrygian neighbour rubs against the open E."""
    p = Piece(88, 4, 33)
    p.pad('bass', 0, 'Em Em Em Em', 'e2', 0.26, 4)
    call = "e3/1.5 f3/.5 e3/1 b2/1 | c3/2 r/1 d3/1 | e3/2 f3/1 g3/1 | f3/2 e3/1 r/1"
    answer = "b3/1 c4/.5 b3/.5 a3/1 g3/1 | f3/2 e3/1 r/1 | a3/1 g3/1 f3/1 d3/1 | e3/3 r/1"
    for bar in (0, 4, 8, 12):
        p.drums('drum', bar, 3, 'X..o..x...x.....', 0.42 if bar < 8 else 0.55)
        p.drums('rope', bar + 2, 2, '....o.x.....x..o', 0.32)
        p.harp(bar, 'Em F Am Em', '0 . . 2 3 . 2 .', 0.38, 'lute', 3, 0.55)
        p.tune('short', bar, "e3/1 r/.5 b2/.5 e3/1 r/1 | f3/1 c3/1 f3/1 r/1 | a2/1 r/1 c3/1 b2/1 | e3/1 r/3", 0.55)
    p.tune('bowed', 2, call, 0.43)
    p.tune('basspipe', 6, answer, 0.53, 12, 0.88)
    p.tune('bowed', 10, answer, 0.46)
    p.tune('fiddle', 10, call, 0.38, 12, 0.86)
    p.drums('big', 8, 6, 'X.......', 0.45)
    p.tune('bowed', 14, 'b2/2 c3/1 b2/1 | f3/2 e3/2', 0.32)
    return p


def wache():
    """A second, organ-free night on the ramparts. Two players trade the last word."""
    p = Piece(58, 3, 34)
    p.harp(0, 'Am G Am Em F G Am Am', '0 . 2 . 4 .', 0.32, low=2, ring=3)
    p.tune('basspipe', 1, 'e4/2 d4/1 | c4/2 a3/1 | b3/3 | r/1 c4/1 a3/1 | g3/2 b3/1 | a3/3', 0.36)
    p.tune('harp', 7, 'e4/1 a4/1 b4/1 | c5/2 a4/1 | g4/1 e4/2 | d4/2 c4/1 | a3/3', 0.44)
    p.pad('violas', 8, 'F C G Am', 'a3', 0.21)
    p.tune('basspipe', 12, 'a3/2 b3/1 | c4/1 b3/1 g3/1 | a3/3', 0.28)
    p.harp(12, 'Am G A5', '0 . . 2 . .', 0.26, low=2, ring=4)
    return p


def bach():
    """An afternoon away from the workshop, in five (3+2)."""
    p = Piece(138, 5, 35)
    p.harp(0, 'G5 F G G5 C G F G5 G5 F G G5 C G F G5', '0 . 2 3 .', 0.41, 'lute', 3, 1)
    a = 'g4/2 a4/1 b4/2 | c5/1 a4/2 f4/2 | g4/1 a4/1 b4/1 d5/2 | b4/3 r/2'
    b = 'e5/2 d5/1 c5/2 | b4/1 g4/2 d4/2 | f4/1 a4/1 c5/1 a4/2 | g4/3 r/2'
    p.tune('alto', 0, a + ' ' + b, 0.41, 0, 0.9)
    p.tune('fiddle', 8, a + ' ' + b, 0.39, 0, 0.91)
    p.drums('tap', 4, 8, 'x..o.', 0.29)
    p.harp(12, 'C G F G5', '0 2 4 3 2', 0.31, low=2)
    p.harp(16, 'G5', '0+2+3 . . . .', 0.38, low=2, ring=4)
    return p


PIECES = dict(fehde=fehde, wache=wache, bach=bach, morgen=morgen, werktag=werktag, wanderung=wanderung, abend=abend, nacht=nacht, winter=winter, gefahr=gefahr, kampf=kampf, fest=fest, sieg=sieg, fall=fall)  # fmt: skip
LOUD = dict(fehde=-20, wache=-21.8, bach=-19.5, kampf=-16.5, gefahr=-20.0, nacht=-21.5, winter=-20.5, fest=-17.5, sieg=-16.5, fall=-19.0)

if __name__ == '__main__':
    out = HOME.parent / 'score'
    out.mkdir(parents=True, exist_ok=True)
    music = Path(__file__).resolve().parents[2] / "public/music"
    for name in sys.argv[1:] or PIECES:
        wave = PIECES[name]().render(name, LOUD.get(name, -19.0))
        sf.write(out / f'{name}.wav', wave, RATE, subtype='PCM_16')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', str(out / f'{name}.wav'), '-map_metadata', '-1',
                        '-c:a', 'libmp3lame', '-b:a', '96k', str(music / f'{name}.mp3')], check=True)
        print(f'{name}: {len(wave) / RATE:.1f}s peak {np.abs(wave).max():.2f}', flush=True)
