#!/bin/bash
# bild.sh name [x z distance yaw pitch hour day seed frames fall_time]
set -eu
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/auenwacht-landschaft}
if [ "$(uname -s)" = Darwin ]; then
    G=${GODOT:-/Applications/Godot.app/Contents/MacOS/Godot}
    lib=libschau.dylib
else
    G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
    lib=libschau.so
fi
mkdir -p bilder bin
touch bilder/.gdignore
cargo build --release --quiet -p schau
cp "$CARGO_TARGET_DIR/release/$lib" "bin/$lib.neu"
mv "bin/$lib.neu" "bin/$lib"
ln -sfn ../../godot/natur natur
"$G" --headless --path . --import >bilder/import.log 2>&1
if grep -qs 'mipmaps/generate=false' natur/*.png.import; then
    for datei in natur/*.png.import; do
        sed 's|mipmaps/generate=false|mipmaps/generate=true|' "$datei" >"$datei.neu"
        mv "$datei.neu" "$datei"
    done
    "$G" --headless --path . --import >>bilder/import.log 2>&1
fi
set -- "$G" --path . --resolution "${GROESSE:-1280x800}" --audio-driver Dummy -- "$@"
if [ "$lib" = libschau.dylib ]; then exec "$@"; fi
export MESA_VK_WSI_DEBUG=sw
if [ -f ../../../.local/gpu/node.so ]; then export LD_PRELOAD=$PWD/../../../.local/gpu/node.so; fi
exec xvfb-run -a -s "-screen 0 2560x1664x24" "$@"
