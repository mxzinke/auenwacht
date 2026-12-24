#!/bin/bash
# bild.sh name [x z distance yaw pitch hour day seed frames fall_time]
set -eu
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/auenwacht-landschaft}
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
mkdir -p bilder bin
touch bilder/.gdignore
cargo build --release --quiet -p schau
cp "$CARGO_TARGET_DIR"/release/libschau.*so bin/
ln -sfn ../../godot/natur natur
"$G" --headless --path . --import >bilder/import.log 2>&1
if grep -qs 'mipmaps/generate=false' natur/*.png.import; then
    sed -i 's|mipmaps/generate=false|mipmaps/generate=true|' natur/*.png.import
    "$G" --headless --path . --import >>bilder/import.log 2>&1
fi
export MESA_VK_WSI_DEBUG=sw
if [ -f ../../../.local/gpu/node.so ]; then export LD_PRELOAD=$PWD/../../../.local/gpu/node.so; fi
exec xvfb-run -a -s "-screen 0 2560x1664x24" "$G" --path . --resolution "${GROESSE:-1280x800}" --audio-driver Dummy -- "$@"
