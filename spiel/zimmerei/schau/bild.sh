#!/bin/bash
set -eu
cd "$(dirname "$0")"
export MESA_VK_WSI_DEBUG=sw
if [ -f ../../../.local/gpu/node.so ]; then
 export LD_PRELOAD="$PWD/../../../.local/gpu/node.so"
fi
exec xvfb-run -a -s "-screen 0 2560x1664x24" "${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}" --resolution "${GROESSE:-1280x900}" --audio-driver Dummy --path . -- "$@"
