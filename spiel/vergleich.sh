#!/bin/bash
# Fixed save, camera and clock. Run on Linux with Xvfb or on a Mac with GODOT set.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$HOME/.cache/auenwacht-spiel"}
export GODOT=${GODOT:-"$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64"}
ziel="$PWD/../docs/bilder/vergleich"
mkdir -p "$ziel" "$HOME/.cache"
arbeit=$(mktemp -d "$HOME/.cache/auenwacht-vergleich.XXXXXX")
trap 'rm -rf "$arbeit"' EXIT
# Isolate preferences, import files and the binary from a running game.
export XDG_DATA_HOME="$arbeit/daten"
mkdir -p "$arbeit/godot/bin"
tar -C godot --exclude=.godot --exclude=bin -cf - . | tar -C "$arbeit/godot" -xf -
cargo build --locked --profile schnell -p bild
start=()
if [[ $(uname) == Darwin ]]; then
    cp "$CARGO_TARGET_DIR/schnell/libbild.dylib" "$arbeit/godot/bin/libauenwacht.dylib"
else
    cp "$CARGO_TARGET_DIR/schnell/libbild.so" "$arbeit/godot/bin/libauenwacht.so"
    start=(xvfb-run -a -s "-screen 0 1440x900x24")
    export MESA_VK_WSI_DEBUG=sw
    if [[ -f ../.local/gpu/node.so ]]; then export LD_PRELOAD="$PWD/../.local/gpu/node.so"; fi
fi
bash "$arbeit/godot/einlesen.sh"
bild() {
    "${start[@]}" "$GODOT" --path "$arbeit/godot" --audio-driver Dummy --fixed-fps 30 --resolution 1440x900 -- \
        --bild "$arbeit/$1.png" --stand "$arbeit/godot/titel.json" --ort "$2" --weit "$3" --dreh "$4" --neig "$5" \
        --tag "$6" --stunde "$7" --lauf 0 --bilder 32 --nackt 1
    test -s "$arbeit/$1.png"
}
bild dorfplatz-morgen -1,-5 32 -.52 .48 21 5.18
bild hafen-abend      19,25 51 1.24 .42 21 18.81
bild burg-winternacht -8,-62 65 .57 .47 30 23
mv "$arbeit"/*.png "$ziel/"
printf 'Vergleichsbilder in %s\n' "$ziel"
