#!/bin/bash
# Pictures or numbers of both probes on the real chip of this machine, without a screen.
# proben/bild.sh bevy|godot --bild PREFIX [motif [hour]] ... | --messen FILE
cd "$(dirname "$0")"
wer=$1; shift
export MESA_VK_WSI_DEBUG=sw
[ -f ../.local/gpu/node.so ] && export LD_PRELOAD=$PWD/../.local/gpu/node.so
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
g=${GROESSE:-1280x800}
if [ "$wer" = bevy ]; then
  b=$HOME/.cache/auenwacht-probe/release/probe-bevy
  [ "$1" = --messen ] && exec xvfb-run -a -s "-screen 0 2560x1664x24" "$b" "$@" --fenster --groesse "$g"
  exec "$b" "$@" --groesse "$g"
else
  exec xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path godot --resolution "$g" -- "$@"
fi
