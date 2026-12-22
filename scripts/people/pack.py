"""Copies a built figure into public/people: binary as is, images as WebP.

python3 scripts/people/pack.py <gen dir> <name>...   (needs Pillow)
"""

import os
import shutil
import sys

import numpy as np
from PIL import Image

here = os.path.dirname(os.path.abspath(__file__))
dest = os.path.join(here, '..', '..', 'public', 'people')
os.makedirs(dest, exist_ok=True)
gen = sys.argv[1]
for name in sys.argv[2:]:
    shutil.copy(os.path.join(gen, name + '.bin'), os.path.join(dest, name + '.bin'))
    c = np.load(os.path.join(gen, name + '_c.npy'))
    Image.fromarray(c, 'RGBA').save(os.path.join(dest, name + '.webp'), 'WEBP', quality=86, method=6, exact=False)
    n = np.load(os.path.join(gen, name + '_n.npy'))
    Image.fromarray(n, 'RGB').save(os.path.join(dest, name + '_n.webp'), 'WEBP', quality=90, method=6)
    sizes = {f: os.path.getsize(os.path.join(dest, f)) for f in (name + '.bin', name + '.webp', name + '_n.webp')}
    print(name, sizes, sum(sizes.values()))
