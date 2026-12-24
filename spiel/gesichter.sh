#!/bin/bash
# Paints the small heads for the panels: gesichter.sh
set -e
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
t=$(mktemp -d); mkdir -p godot/tafel/gesicht
xvfb-run -a -s "-screen 0 1024x768x24" "$G" --path godot --resolution 512x512 res://gesichter.tscn -- "$t" >/dev/null 2>&1 || true
unset LD_PRELOAD
"${PYTHON:-$HOME/.cache/auenwacht-py/bin/python}" - "$t" godot/tafel/gesicht <<'P'
import sys, glob, os
from PIL import Image, ImageDraw, ImageFilter
for f in glob.glob(sys.argv[1] + '/*.png'):
    b = Image.open(f).convert('RGBA').resize((1024, 1024), Image.LANCZOS)
    m = Image.new('L', b.size); ImageDraw.Draw(m).ellipse((60, 60, 964, 964), fill=255)
    aus = Image.new('RGBA', b.size); d = ImageDraw.Draw(aus)
    for r, c in ((14, '#2a1710'), (24, '#c98c47'), (40, '#7a4a26'), (54, '#2a1710')):
        d.ellipse((r, r, 1024 - r, 1024 - r), fill=c)
    aus.paste(b, (0, 0), m)
    aus.resize((160, 160), Image.LANCZOS).save(os.path.join(sys.argv[2], os.path.basename(f)))
P
rm -r "$t"; ls godot/tafel/gesicht
