"""The steward's voice. Speaks steward.json with ElevenLabs and writes what the game plays.

  ELEVENLABS_API_KEY=… steward.py speak [id …]   ask for missing takes, stop when the month's characters are used up
  steward.py finish                              master every take: public/voice/<id>.mp3, lengths into src/voices.json

steward.json holds the words with stage directions in brackets, the subtitles are in src/folk/lines.json.
"""
import json, os, subprocess, sys, urllib.error, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TAKES = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio')) / 'steward'
VOICE, MODEL = 'N2lVS1w4EtoT3dr4eOWO', 'eleven_v4'  # Callum, one of the built-in voices
SCRIPT = json.loads((HERE / 'steward.json').read_text())
MOOD = {l['id']: l['mood'] for l in json.loads((ROOT / 'src/folk/lines.json').read_text())}
# A whisper stays below an alarm, in LUFS.
LOUD = {'urgent': -17, 'solemn': -22, 'calm': -23}
# Whoever tells something in his everyday voice gets a little more gravel. Shouts and whispers have their own.
GRAVEL = (
    'rubberband=pitch=0.9715:formant=preserved,asplit[a][b];'
    '[b]highpass=f=220,lowpass=f=3600,volume=10dB,asoftclip=type=atan:threshold=0.4:oversample=4,volume=-10dB[g];'
    '[a][g]amix=inputs=2:normalize=0:weights=0.9 0.3,'
)

# What the ear asked for, in seconds of the mastered take: start later, or lift [from, to, dB].
EDITS = {
    'steward_10': {'start': 1.3},
    'steward_14': {'lift': [6.45, 99, 3]},
    'steward_19': {'start': 0.75},
    'steward_23': {'lift': [4.75, 6.05, -3]},
    'steward_32': {'start': 0.66},
    'steward_49': {'cut': [1.7, 2.24]},
    'steward_50': {'lift': [3.8, 99, 3]},
    'steward_56': {'start': 0.69},
    'steward_67': {'lift': [5.1, 99, 7]},
    'steward_75': {'lift': [0, 1.3, -4]},
    'steward_90': {'start': 0.77},
    'steward_93': {'lift': [5.25, 99, 10]},
}


def edited(edit):
    if 'start' in edit:
        return f",atrim=start={edit['start']},asetpts=PTS-STARTPTS,afade=in:d=0.008"
    if 'cut' in edit:
        a, b = edit['cut']
        return f',asplit[p][q];[p]atrim=0:{a}[r];[q]atrim={b},asetpts=PTS-STARTPTS[s];[r][s]concat=n=2:v=0:a=1'
    a, b, level = edit['lift']
    ramp = f'min(1,max(0,(t-{a})/0.04))*min(1,max(0,({b}-t)/0.05))'
    return f",volume='pow(10,{level}/20*{ramp})':eval=frame,alimiter=limit=0.85:level=0"


def speak(ids):
    TAKES.mkdir(parents=True, exist_ok=True)
    for i in ids:
        out = TAKES / f'{i}.mp3'
        if out.exists():
            continue
        settings = {'stability': 0.1}
        body = {'text': SCRIPT[i], 'model_id': MODEL, 'language_code': 'de', 'seed': 11, 'voice_settings': settings}
        request = urllib.request.Request(
            f'https://api.elevenlabs.io/v1/text-to-speech/{VOICE}?output_format=mp3_44100_128',
            json.dumps(body).encode(),
            {'xi-api-key': os.environ['ELEVENLABS_API_KEY'], 'content-type': 'application/json'},
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as r:
                out.write_bytes(r.read())
                print(i, 'characters', r.headers.get('character-cost'), flush=True)
        except urllib.error.HTTPError as e:
            sys.exit(f'{i}: {e.code} {e.read().decode()[:300]}')


def finish():
    lengths = json.loads((ROOT / 'src/voices.json').read_text())
    for i in SCRIPT:
        take = TAKES / f'{i}.mp3'
        if not take.exists():
            continue
        mood, out = MOOD[i], ROOT / f'public/voice/{i}.mp3'
        trim = 'silenceremove=start_periods=1:start_threshold=-48dB:start_silence=0.04'
        chain = f'highpass=f=70,{trim},areverse,{trim.replace("0.04", "0.15")},areverse,'
        chain += '' if mood in LOUD else GRAVEL
        chain += f'loudnorm=I={LOUD.get(mood, -19)}:TP=-1.5:LRA=11'
        if i in EDITS:
            chain += edited(EDITS[i])
        encode = ['-ac', '1', '-ar', '24000', '-b:a', '48k', '-map_metadata', '-1']
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', take, '-filter_complex', chain, *encode, out], check=True)
        probe = ['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', out]
        lengths[i] = round(float(subprocess.check_output(probe)), 2)
        print(i, lengths[i])
    (ROOT / 'src/voices.json').write_text(json.dumps(lengths, indent=2) + '\n')


if sys.argv[1] == 'speak':
    speak(sys.argv[2:] or list(SCRIPT))
else:
    finish()
