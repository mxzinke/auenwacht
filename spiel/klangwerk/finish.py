"""Judge the takes of voices.py, keep the best one of each line and prepare the browser version.
The required takes.json is missing from this checkout.

  finish.py lines.json          listen to new takes, encode the good ones, print what must be spoken again
  finish.py lines.json --again  also write AUDIO_HOME/again.json for `voices.py speak`

A take is good when a speech recogniser understands it, it has a natural pace, ends in silence and does
not clip. The director's choices in takes.json take precedence over the recogniser, which often
mishears dialect, names and laughter. The files become public/voice/<id>.mp3, their lengths src/voices.json.
"""
import difflib, json, os, re, subprocess, sys, tempfile
from pathlib import Path

HOME = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio'))
os.environ.setdefault('HF_HOME', str(HOME / 'models'))
os.environ.setdefault('HF_HUB_OFFLINE', '1')
import numpy as np
import pyloudnorm
import soundfile as sf
from scipy.signal import butter, resample_poly, sosfiltfilt

ROOT = Path(__file__).resolve().parents[2]
RATE, LOUDNESS = 24000, -19.0
CHOICES = json.loads(Path(__file__).with_name('takes.json').read_text())
NUMBERS = dict(zip('null eins zwei drei vier fünf sechs sieben acht neun zehn elf zwölf'.split(), range(13)))


def plain(text):
    """Only the sounds matter: the recogniser spells its own way."""
    words = re.sub(r'[^a-zäöüß0-9 ]', ' ', text.lower().replace('-', ' ')).split()
    text = ' '.join(str(NUMBERS.get(word, word)) for word in words)
    for a, b in (('ß', 'ss'), ('ph', 'f'), ('th', 't'), ('ck', 'k'), ('ah', 'a'), ('eh', 'e'), ('ie', 'i'), ('ih', 'i'), ('oh', 'o'), ('uh', 'u'), ('üh', 'ü'), ('öh', 'ö'), ('äh', 'ä'), ('dt', 't'), ('v', 'f'), (' ', '')):  # fmt: skip
        text = text.replace(a, b)
    return re.sub(r'(.)\1', r'\1', text)


def trimmed(wave):
    level = np.sqrt(np.convolve(wave**2, np.ones(480) / 480, 'same'))
    loud = np.flatnonzero(level > max(0.0025, level.max() * 0.012))
    if not len(loud):
        return wave
    begin, end = max(0, loud[0] - int(0.05 * RATE)), min(len(wave), loud[-1] + int(0.16 * RATE))
    return wave[begin:end]


def polished(wave):
    """One microphone and one loudness for everybody."""
    wave = sosfiltfilt(butter(2, 70, 'highpass', fs=RATE, output='sos'), wave)
    level = pyloudnorm.Meter(RATE, block_size=0.4).integrated_loudness(wave)
    wave = wave * 10 ** ((LOUDNESS - level) / 20)
    # Tame peaks instead of clipping them.
    over = np.abs(wave) > 0.7
    wave[over] = np.sign(wave[over]) * (0.7 + 0.2 * np.tanh((np.abs(wave[over]) - 0.7) / 0.2))
    fade = int(0.03 * RATE)
    wave[:fade] *= np.linspace(0, 1, fade)
    wave[-2 * fade :] *= np.linspace(1, 0, 2 * fade)
    return wave


def judge(model, path, text):
    wave, rate = sf.read(path)
    assert rate == RATE
    speech = trimmed(wave)
    heard = ' '.join(part.text.strip() for part in model.transcribe(resample_poly(speech, 2, 3).astype(np.float32), language='de', beam_size=3)[0])
    likeness = difflib.SequenceMatcher(None, plain(text), plain(heard), autojunk=False).ratio()
    letters = len(re.sub(r'\W', '', text))
    pace = letters / (len(speech) / RATE)
    clipped = float(np.mean(np.abs(wave) > 0.985))
    runs = len(wave) >= int(12.5 * (2.5 + 0.13 * len(text))) * 1920 - 4000
    good = likeness > 0.86 and 6 < pace < 21 and clipped < 1e-4 and not runs
    return dict(heard=heard, likeness=round(likeness, 3), pace=round(pace, 1), seconds=round(len(speech) / RATE, 2), clipped=clipped, runs=runs, good=good)


def master(path, choice):
    wave, rate = sf.read(path)
    assert rate == RATE
    first = round(choice.get('start', 0) * rate)
    last = round(choice.get('end', len(wave) / rate) * rate)
    return polished(trimmed(wave[first:last]))


def encode(best, choice, dest):
    wave = master(best, choice)
    bitrate = choice.get('kbps', 56)
    with tempfile.NamedTemporaryFile(suffix='.wav') as file:
        sf.write(file.name, wave, RATE)
        command = ['ffmpeg', '-v', 'error', '-y', '-i', file.name, '-map_metadata', '-1', '-c:a', 'libmp3lame']
        # At the compact speech rate, spend more bits on consonants than pauses.
        if bitrate <= 32:
            command += ['-abr', '1', '-cutoff', '9800']
        command += ['-b:a', f'{bitrate}k']
        with tempfile.NamedTemporaryFile(suffix='.mp3') as target:
            subprocess.run([*command, target.name], check=True)
            encoded = target.read()
            if not dest.exists() or dest.read_bytes() != encoded:
                dest.write_bytes(encoded)
    return round(len(wave) / RATE, 2)


def main():
    from faster_whisper import WhisperModel

    lines = json.loads(Path(sys.argv[1]).read_text())
    book = HOME / 'judged.json'
    judged = json.loads(book.read_text()) if book.exists() else {}
    # Lines that are not in the list keep their recording, among them the steward's (steward.py).
    voices = ROOT / 'src/voices.json'
    lengths = json.loads(voices.read_text()) if voices.exists() else {}
    model, spoken, again = None, [], []
    out = ROOT / 'public/voice'
    out.mkdir(parents=True, exist_ok=True)
    for line in lines:
        choice = CHOICES.get(line['id'], {})
        takes = sorted(p for p in (HOME / 'takes').glob(line['id'] + '.*.wav') if p.stem.split('.')[-1].isdigit())
        for path in takes:
            if path.name not in judged:
                model = model or WhisperModel('small', device='cpu', compute_type='int8', cpu_threads=2)
                judged[path.name] = judge(model, path, line['text'])
                book.write_text(json.dumps(judged, ensure_ascii=False, indent=1))
        if not takes:
            continue
        best = max(takes, key=lambda path: (judged[path.name]['good'], judged[path.name]['likeness']))
        approved = next((p for p in takes if p.name == f"{line['id']}.{choice.get('take')}.wav"), None)
        if approved:
            best = approved
        verdict = judged[best.name]
        if not verdict['good'] and not approved:
            print(line['id'], verdict, '|', line['text'])
            again.append(line | dict(take=1 + max(int(p.stem.split('.')[-1]) for p in takes)))
        if verdict['likeness'] < 0.7 and not approved:
            continue
        lengths[line['id']] = encode(best, choice if approved else {}, out / f"{line['id']}.mp3")
        spoken.append(dict(file=best.name, voice=line['voice']))
    voices.write_text(json.dumps(lengths, indent=2) + '\n')
    (HOME / 'spoken.json').write_text(json.dumps(spoken))
    if '--again' in sys.argv:
        (HOME / 'again.json').write_text(json.dumps(again, ensure_ascii=False))
    size = sum(path.stat().st_size for path in out.glob('*.mp3')) / 1048576
    print(f'{len(spoken)} of {len(lines)} lines, {sum(lengths.values()):.0f} s, {size:.1f} MiB, {len(again)} to repeat')


if __name__ == '__main__':
    main()
