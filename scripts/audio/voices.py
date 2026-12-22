"""Speak the townsfolk's lines with Qwen3-TTS (Apache-2.0) on the CPU.

  voices.py design [role ...]      invent one speaking voice per role from roles.json
  voices.py speak lines.json       speak every line with the invented voices, in the order given

The voices are described in words and synthesised; no recording of a person is involved.
AUDIO_HOME points at the model cache and work folder (default ~/.cache/auenwacht-audio).
WORKERS processes share one copy of the weights. Each runs on a single thread, because the
many small steps of the model spend more time waiting for helpers than they gain from them.
"""
import os

for name in ('OMP_NUM_THREADS', 'MKL_NUM_THREADS', 'OPENBLAS_NUM_THREADS'):
    os.environ[name] = '1'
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
torch.set_num_threads(1)
torch.set_num_interop_threads(1)
MODEL, PROMPTS = None, {}


def load(kind):
    kinds = dict(design='VoiceDesign', speak='Base')
    path = snapshot_download(f'Qwen/Qwen3-TTS-12Hz-1.7B-{kinds[kind]}', local_files_only=True)
    model = Qwen3TTSModel.from_pretrained(path, device_map='cpu', dtype=torch.float32)
    # Reading the weights from memory is the bottleneck, so a quarter of the bytes helps a lot.
    each = {torch.nn.Linear: torch.ao.quantization.per_channel_dynamic_qconfig}
    torch.ao.quantization.quantize_dynamic(model.model.talker, each, dtype=torch.qint8, inplace=True)
    return model


def limit(text):
    """The codec runs at 12.5 frames a second; nobody here needs more than 0.13 s per letter."""
    return int(12.5 * (2.5 + 0.13 * len(text)))


def voice(job):
    begin = time.time()
    torch.manual_seed(zlib.crc32(job['name'].encode()) + 7919 * job['take'])
    text, length = job['text'], dict(language='German', max_new_tokens=limit(job['text']))
    if 'instruct' in job:
        waves, rate = MODEL.generate_voice_design(text=text, instruct=job['instruct'], **length)
    else:
        waves, rate = MODEL.generate_voice_clone(text=text, voice_clone_prompt=[PROMPTS[job['voice']]], **length)
    sf.write(job['path'], np.asarray(waves[0]), rate)
    return f"{job['name']}.{job['take']}: {len(waves[0]) / rate:.1f}s of speech in {time.time() - begin:.0f}s"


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
    with multiprocessing.get_context('fork').Pool(int(os.environ.get('WORKERS', '4'))) as pool:
        for done in pool.imap_unordered(voice, jobs):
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
