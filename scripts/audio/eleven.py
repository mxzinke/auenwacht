"""Speak the townsfolk's lines with ElevenLabs, every line once, on as few characters as possible.

  eleven.py plan            what is missing and how many characters it takes; asks nobody anything
  eleven.py account         the plan, the characters left and the voice slots, free of charge
  eleven.py round 1 --design --go    invent the voices of round 1; listen, set `pick` in voices.json
  eleven.py round 1 --speak --go     speak every line of theirs once, then run finish.py --again
  eleven.py round 1 --repair --go    speak those once more that finish.py could not understand
  eleven.py round 1 --free --go      delete the voices, which frees the slots for the next round

A round holds as many roles as the plan has voice slots. Everything bought is kept in AUDIO_HOME/eleven
and never bought twice: stopping and starting again costs nothing. ledger.json counts the characters,
and before every request the sum is held against LIMIT. A line is spoken again only when finish.py
cannot understand it, once, and only with --repair.

The voices are invented from the words in roles.json, none imitates a person. ELEVENLABS_API_KEY
or ELEVENLABS_KEY_FILE holds the key; it needs text to speech, voice generation, voices and user.
Afterwards finish.py encodes the takes like those of voices.py.
"""
import base64, json, os, subprocess, sys, urllib.error, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
HOME = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio'))
WORK, TAKES = HOME / 'eleven', HOME / 'takes'
API = 'https://api.elevenlabs.io/v1/'
DESIGN, SPEAK = os.environ.get('DESIGN', 'eleven_ttv_v3'), os.environ.get('MODEL', 'eleven_v4')
LIMIT, SLOTS = int(os.environ.get('LIMIT', 25000)), int(os.environ.get('SLOTS', 10))
ROLES = json.loads((HERE / 'roles.json').read_text())
LINES = [
    line
    for book in (HERE / 'shouts.json', ROOT / 'src/folk/lines.json')
    for line in json.loads(book.read_text())
    if line['voice'] in ROLES
]
# How freely a mood is played: low is lively, high is even.
STABILITY = {'solemn': 0.6, 'calm': 0.55, 'tired': 0.5, 'dry': 0.45}


def stored(name, empty):
    path = WORK / name
    return json.loads(path.read_text()) if path.exists() else empty


def store(name, value):
    WORK.mkdir(parents=True, exist_ok=True)
    (WORK / name).write_text(json.dumps(value, ensure_ascii=False, indent=1) + '\n')


def key():
    file = os.environ.get('ELEVENLABS_KEY_FILE')
    return Path(file).read_text().strip() if file else os.environ['ELEVENLABS_API_KEY']


def ask(path, body=None, method=None):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(API + path, data, {'xi-api-key': key(), 'content-type': 'application/json'}, method=method)
    try:
        with urllib.request.urlopen(request, timeout=180) as answer:
            return answer.read(), answer.headers.get('character-cost')
    except urllib.error.HTTPError as error:
        sys.exit(f'{path.split("?")[0]}: {error.code} {error.read().decode()[:300]}')


def buy(what, text, path, body):
    """Pay for one text, never beyond LIMIT, and write down what it cost."""
    ledger = stored('ledger.json', [])
    spent = sum(entry['cost'] for entry in ledger)
    if spent + len(text) > LIMIT:
        sys.exit(f'{spent} characters spent, {what} would pass the limit of {LIMIT}')
    answer, cost = ask(path, body)
    ledger.append(dict(what=what, cost=int(cost or len(text))))
    store('ledger.json', ledger)
    return answer


def rounds():
    """The largest parts first, so a round that disappoints is noticed early."""
    share = {role: sum(len(line['text']) for line in LINES if line['voice'] == role) for role in ROLES}
    order = sorted(ROLES, key=lambda role: -share[role])
    return [order[i : i + SLOTS] for i in range(0, len(order), SLOTS)]


def missing(role):
    return [line for line in LINES if line['voice'] == role and not (WORK / f"{line['id']}.0.mp3").exists()]


def plan():
    designs = stored('voices.json', {})
    total = 0
    for number, roles in enumerate(rounds(), 1):
        invent = sum(len(ROLES[role]['text']) for role in roles if role not in designs)
        speak = [line for role in roles for line in missing(role)]
        letters = sum(len(line['text']) for line in speak)
        total += invent + letters
        print(f'Round {number}: {len(roles)} voices {invent} + {len(speak)} lines {letters} = {invent + letters}   {" ".join(roles)}')
    short = [role for role in ROLES if not 100 <= len(ROLES[role]['text']) <= 1000]
    spent = sum(entry['cost'] for entry in stored('ledger.json', []))
    print(f'Together {total}, spent so far {spent}, limit {LIMIT}')
    if short:
        print('Voice samples need 100 to 1000 characters:', *short)


def account():
    about = json.loads(ask('user/subscription')[0])
    for name in ('tier', 'character_count', 'character_limit', 'voice_slots_used', 'voice_limit', 'voice_add_edit_counter', 'max_voice_add_edits'):
        print(f'{name}: {about.get(name)}')
    return about


def design(role):
    voices = stored('voices.json', {})
    if role not in voices:
        text = ROLES[role]['text']
        body = dict(voice_description=ROLES[role]['instruct'], text=text, model_id=DESIGN)
        previews = json.loads(buy('voice ' + role, text, 'text-to-voice/design', body))['previews']
        for i, preview in enumerate(previews):
            (WORK / f'{role}-{i}.mp3').write_bytes(base64.b64decode(preview['audio_base_64']))
        voices[role] = dict(previews=[preview['generated_voice_id'] for preview in previews], pick=0)
        store('voices.json', voices)
    return voices


def speak(role, line, take=0):
    out = WORK / f"{line['id']}.{take}.mp3"
    if not out.exists():
        voice = stored('voices.json', {})[role]['voice']
        body = dict(
            text=line['text'],
            model_id=SPEAK,
            language_code='de',
            seed=11 + take,
            voice_settings=dict(stability=STABILITY.get(line.get('mood'), 0.3)),
        )
        out.write_bytes(buy(f"{line['id']}.{take}", line['text'], f'text-to-speech/{voice}?output_format=mp3_44100_128', body))
    TAKES.mkdir(parents=True, exist_ok=True)
    wave = TAKES / f"{line['id']}.{take}.wav"
    if not wave.exists():
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', out, '-ac', '1', '-ar', '24000', wave], check=True)


def play(number, steps):
    roles = rounds()[number - 1]
    if 'design' in steps:
        for role in roles:
            design(role)
            print(role, 'ready to hear:', *sorted(str(path) for path in WORK.glob(role + '-?.mp3')))
    voices = stored('voices.json', {})
    if 'speak' in steps:
        for role in roles:
            if not voices[role].get('voice') and missing(role):
                chosen = voices[role]['previews'][voices[role]['pick']]
                body = dict(voice_name='Auenwacht ' + role, voice_description=ROLES[role]['instruct'], generated_voice_id=chosen)
                voices[role]['voice'] = json.loads(ask('text-to-voice', body)[0])['voice_id']
                store('voices.json', voices)
            for line in [line for line in LINES if line['voice'] == role]:
                speak(role, line)
            print(role, 'spoken')
    if 'repair' in steps:
        again = json.loads((HOME / 'again.json').read_text())
        for line in again:
            if line['voice'] in roles and line['take'] == 1:
                speak(line['voice'], line, 1)
    if 'free' in steps:
        for role in roles:
            if voices[role].get('voice'):
                ask('voices/' + voices[role].pop('voice'), method='DELETE')
                store('voices.json', voices)


command = sys.argv[1] if len(sys.argv) > 1 else 'plan'
if command == 'plan':
    plan()
elif command == 'account':
    account()
elif command == 'round':
    steps = [word[2:] for word in sys.argv[3:] if word != '--go'] or ['design']
    if '--go' not in sys.argv:
        sys.exit('This spends characters. Look at `plan` first, then add --go and one of --design --speak --repair --free.')
    play(int(sys.argv[2]), steps)
else:
    sys.exit(__doc__)
