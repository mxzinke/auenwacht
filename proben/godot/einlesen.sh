#!/bin/bash
# Lets Godot read the shapes and pictures. A second time, because pictures come
# in without their smaller copies until we ask for them.
cd "$(dirname "$0")"
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
"$G" --headless --path . --import >/dev/null 2>&1
if grep -lq "mipmaps/generate=false" ../gut/*.png.import; then
  sed -i 's/mipmaps\/generate=false/mipmaps\/generate=true/' ../gut/*.png.import
  "$G" --headless --path . --import >/dev/null 2>&1
fi
exit 0
