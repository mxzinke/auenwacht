"""Speak the townsfolk's lines with Qwen3-TTS (Apache-2.0) on the CPU.

  voices.py design [role ...]      invent one speaking voice per role from roles.json
  voices.py speak lines.json       speak every line with the invented voices, in the order given

The voices are described in words and synthesised; no recording of a person is involved.
AUDIO_HOME points at the model cache and work folder (default ~/.cache/auenwacht-audio).
One process needs about 8 GB. It speaks BATCH lines at once, because reading the weights from memory is
the bottleneck and a batch reads them only once; put lines of similar length next to each other. WORKERS
above 1 adds processes, THREADS gives each of them more cores. Eight-bit
weights would be smaller, but this model answers them with gibberish.
"""
import os

for name in ('OMP_NUM_THREADS', 'MKL_NUM_THREADS', 'OPENBLAS_NUM_THREADS'):
    os.environ[name] = os.environ.get('THREADS', '1')
import json, multiprocessing, sys, time, zlib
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
    torch.manual_seed(zlib.crc32(batch[0]['name'].encode()) + 7919 * batch[0]['take'])
    text = [job['text'] for job in batch]
    same = dict(language=['German'] * len(batch), max_new_tokens=max(map(limit, text)))
    if 'instruct' in batch[0]:
        waves, rate = MODEL.generate_voice_design(text=text, instruct=[job['instruct'] for job in batch], **same)
    else:
        waves, rate = MODEL.generate_voice_clone(text=text, voice_clone_prompt=[PROMPTS[job['voice']] for job in batch], **same)
    for job, wave in zip(batch, waves):
        sf.write(job['path'], np.asarray(wave), rate)
    told = ' '.join(f"{job['name']}.{job['take']}:{len(wave) / rate:.1f}s" for job, wave in zip(batch, waves))
    return f'{told} in {time.time() - begin:.0f}s'


def run(kind, jobs):
    global MODEL
    jobs = [job for job in jobs if not os.path.exists(job['path'])]
    if not jobs:
        return
    MODEL = load(kind)
    if kind == 'speak':
        cast = json.loads((HOME / 'cast/chosen.json').read_text())
        for role in {job['voice'] for job in jobs}:
            reference = dict(ref_audio=str(HOME / 'cast' / cast[role]), ref_text=ROLES[role]['text'])
            PROMPTS[role] = MODEL.create_voice_clone_prompt(**reference)[0]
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
        takes = range(int(os.environ.get('TAKES', '2')))
        jobs = [dict(ROLES[r], name=r, take=t, path=str(out / f'{r}-{t}.wav')) for t in takes for r in sys.argv[2:] or ROLES]
    else:
        out = HOME / 'takes'
        jobs = []
        for line in json.loads(Path(sys.argv[2]).read_text()):
            role, take = 'bandit' if line.get('trade') == 'bandit' else line['voice'], line.get('take', 0)
            jobs.append(dict(name=line['id'], voice=role, text=line['text'], take=take, path=str(out / f"{line['id']}.{take}.wav")))
    out.mkdir(parents=True, exist_ok=True)
    run(sys.argv[1], jobs)
