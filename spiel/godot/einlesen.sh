#!/bin/bash
# Lets Godot read shapes and pictures; a second time for the smaller copies.
cd "$(dirname "$0")"
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
"$G" --headless --path . --import 2>&1 | grep -iE "error" | grep -v "class_name" | head
neu=$(grep -rl "mipmaps/generate=false" --include=*.png.import stoffe leute natur 2>/dev/null)
if [ -n "$neu" ]; then
  sed -i 's/mipmaps\/generate=false/mipmaps\/generate=true/' $neu
  "$G" --headless --path . --import >/dev/null 2>&1
fi
exit 0
