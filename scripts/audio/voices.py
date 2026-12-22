"""Speak the townsfolk's lines with Qwen3-TTS (Apache-2.0) on the CPU.

  voices.py design [role ...]      invent one speaking voice per role from roles.json
  voices.py speak scripts/audio/shouts.json   make the festival cheers and alarm references first
  voices.py speak src/folk/lines.json         speak every line in order, respecting takes.json

Use the same cached synthetic references to retain the cast. Batch composition and sampling
affect the generated performances. A fresh cast and its takes need another listening pass.

The voices are described in words and synthesised; no recording of a person is involved.
AUDIO_HOME points at the model cache and work folder (default ~/.cache/auenwacht-audio).
Allow 16 GB for a process with a large batch. It speaks BATCH lines at once, because reading the weights from memory is
the bottleneck and a batch reads them only once; put lines of similar length next to each other. WORKERS
above 1 adds processes, THREADS gives each of them more cores. Eight-bit
weights would be smaller, but this model answers them with gibberish.
"""
import os

for name in ('OMP_NUM_THREADS', 'MKL_NUM_THREADS', 'OPENBLAS_NUM_THREADS'):
    os.environ[name] = os.environ.get('THREADS', '1')
import json, multiprocessing, sys, time, zlib
from dataclasses import replace
from pathlib import Path

HOME = Path(os.environ.get('AUDIO_HOME', Path.home() / '.cache/auenwacht-audio'))
os.environ.setdefault('HF_HOME', str(HOME / 'models'))
os.environ.setdefault('HF_HUB_OFFLINE', '1')
import numpy as np
import soundfile as sf
import torch
from huggingface_hub import snapshot_download
from qwen_tts import Qwen3TTSModel

HERE = Path(__file__).parent
ROLES = json.loads((HERE / 'roles.json').read_text())
torch.set_num_threads(int(os.environ.get('THREADS', '1')))
torch.set_num_interop_threads(1)
MODEL, PROMPTS = None, {}


def load(kind):
    kinds = dict(design='VoiceDesign', speak='Base')
    path = snapshot_download(f'Qwen/Qwen3-TTS-12Hz-1.7B-{kinds[kind]}', local_files_only=True)
    return Qwen3TTSModel.from_pretrained(path, device_map='cpu', dtype=torch.float32)


def limit(text):
    """The codec runs at 12.5 frames a second; nobody here needs more than 0.13 s per letter."""
    return int(12.5 * (2.5 + 0.13 * len(text)))


def voice(batch):
    begin = time.time()
    print('Starting', ' '.join(job['name'] for job in batch), flush=True)
    torch.manual_seed(zlib.crc32(batch[0]['name'].encode()) + 7919 * batch[0]['take'])
    text = [job['text'] for job in batch]
    same = dict(language=['German'] * len(batch), max_new_tokens=max(map(limit, text)))
    if 'instruct' in batch[0]:
        waves, rate = MODEL.generate_voice_design(text=text, instruct=[job['instruct'] for job in batch], **same)
    else:
        waves, rate = MODEL.generate_voice_clone(text=text, voice_clone_prompt=[PROMPTS[job['voice'], job['style']] for job in batch], **same)
    for job, wave in zip(batch, waves):
        temp = Path(job['path']).with_suffix('.part.wav')
        sf.write(temp, np.asarray(wave), rate)
        temp.replace(job['path'])
    told = ' '.join(f"{job['name']}.{job['take']}:{len(wave) / rate:.1f}s" for job, wave in zip(batch, waves))
    return f'{told} in {time.time() - begin:.0f}s'


def run(kind, jobs):
    global MODEL
    jobs = [job for job in jobs if not os.path.exists(job['path'])]
    if not jobs:
        return
    MODEL = load(kind)
    # The neural vocoder alone can double peak memory when a large text batch
    # contains long references. Decode short groups after joint text inference.
    tokenizer = MODEL.model.speech_tokenizer
    decode = tokenizer.decode

    def grouped(encoded):
        if not isinstance(encoded, list) or len(encoded) <= 2:
            return decode(encoded)
        output = []
        print('Decoding', len(encoded), 'takes', flush=True)
        for i in range(0, len(encoded), 2):
            audio, rate = decode(encoded[i:i + 2])
            output.extend(audio)
        return output, rate

    tokenizer.decode = grouped
    if kind == 'speak':
        custom = HOME / 'cast/chosen.json'
        cast = json.loads(custom.read_text()) if custom.exists() else {}
        for role, spec in ROLES.items():
            cast.setdefault(role, f"{role}-{spec.get('reference', 0)}.wav")
        # Keep the speaker embedding. An alarm can borrow the projection of
        # a shouted take from the synthetic cast instead of the fireside reading.
        shouts = {x['id']: x['text'] for x in json.loads((HERE / 'shouts.json').read_text())}
        prompts = {}
        for role in {job[k] for job in jobs for k in ('voice', 'style')}:
            if role in shouts:
                wav, text = HOME / 'takes' / f'{role}.0.wav', shouts[role]
            else:
                wav, text = HOME / 'cast' / cast[role], ROLES[role]['text']
            prompts[role] = MODEL.create_voice_clone_prompt(ref_audio=str(wav), ref_text=text)[0]
        for job in jobs:
            role, style = job['voice'], job['style']
            PROMPTS[role, style] = replace(prompts[style], ref_spk_embedding=prompts[role].ref_spk_embedding)
    size = int(os.environ.get('BATCH', '4'))
    batches = [jobs[i : i + size] for i in range(0, len(jobs), size)]
    workers = int(os.environ.get('WORKERS', '1'))
    if workers == 1:
        for batch in batches:
            print(voice(batch), flush=True)
        return
    with multiprocessing.get_context('fork').Pool(workers) as pool:
        for done in pool.imap_unordered(voice, batches):
            print(done, flush=True)


if __name__ == '__main__':
    if sys.argv[1] == 'design':
        out = HOME / 'cast'
        first = int(os.environ.get('FIRST_TAKE', '0'))
        roles = sys.argv[2:] or list(ROLES)
        count = int(os.environ.get('TAKES', '2'))
        # A fresh cast needs the higher numbered references selected in roles.json too.
        total = {r: count if 'TAKES' in os.environ or first else max(count, 1 + ROLES[r].get('reference', 0))
                 for r in roles}
        jobs = [dict(ROLES[r], name=r, take=t, path=str(out / f'{r}-{t}.wav'))
                for t in range(first, first + max(total.values())) for r in roles if t < first + total[r]]
    else:
        out = HOME / 'takes'
        jobs = []
        choices = json.loads((HERE / 'takes.json').read_text())
        for line in json.loads(Path(sys.argv[2]).read_text()):
            if 'take' not in line:
                line = choices.get(line['id'], {}) | line
            role, take = 'bandit' if line.get('trade') == 'bandit' else line['voice'], line.get('take', 0)
            jobs.append(dict(name=line['id'], voice=role, style=line.get('style', role),
                             text=line.get('delivery', line['text']), take=take,
                             path=str(out / f"{line['id']}.{take}.wav")))
    out.mkdir(parents=True, exist_ok=True)
    run(sys.argv[1], jobs)
