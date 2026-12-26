#!/bin/bash
# One order builds the game for Mac (Apple Silicon) and Linux:  packen.sh [linux|mac]
# The Mac library is made on Linux: zig links against stubs that only name the
# frameworks of Apple; every symbol is looked up when the game starts.
# FERN=1: the library for Linux comes from the rented server, see werkzeug/fern. AUS=folder: where the parcels go.
set -e
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/auenwacht-spiel}
aus=${AUS:-$PWD/aus}
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
sign=${RCODESIGN:-$HOME/.cache/auenwacht-sign/rcodesign}
v=$(sed -n 's/^config\/version="\(.*\)"/\1/p' godot/project.godot)
mkdir -p "$aus" godot/bin

if [ "$1" != mac ]; then
  if [ -n "$FERN" ]; then
    KASTEN=1 HOL=release/libbild.so HIN=godot/bin/neu.so werkzeug/fern cargo build --release -p bild
    mv godot/bin/neu.so godot/bin/libauenwacht.so
  else
    cargo build --release -p bild
    cp "$CARGO_TARGET_DIR/release/libbild.so" godot/bin/libauenwacht.so
  fi
fi
if [ "$1" != linux ]; then
  stub=$HOME/.cache/auenwacht-mac-stub
  mkdir -p "$stub/lib" "$stub/frameworks"
  tbd() { # name path file
    printf -- "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64-macos ]\ninstall-name: '%s'\ncurrent-version: 1\ncompatibility-version: 1\nexports:\n  - targets: [ arm64-macos ]\n    symbols: [ _auenwacht_stub_%s ]\n...\n" "$2" "$1" > "$3"
  }
  for f in CoreFoundation CoreServices Foundation Security SystemConfiguration; do
    mkdir -p "$stub/frameworks/$f.framework"
    case $f in Foundation) a=C ;; *) a=A ;; esac
    tbd $f "/System/Library/Frameworks/$f.framework/Versions/$a/$f" "$stub/frameworks/$f.framework/$f.tbd"
  done
  tbd objc /usr/lib/libobjc.A.dylib "$stub/lib/libobjc.tbd"
  tbd iconv /usr/lib/libiconv.2.dylib "$stub/lib/libiconv.tbd"
  RUSTFLAGS="-L $stub/lib -C link-arg=-F$stub/frameworks -C link-arg=-Wl,-undefined,dynamic_lookup" \
    uvx --from cargo-zigbuild --with ziglang cargo-zigbuild zigbuild --release -p bild --target aarch64-apple-darwin
  cp "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/libbild.dylib" godot/bin/libauenwacht.dylib
fi
godot/einlesen.sh
godot/vorrat.sh
if [ "$1" != linux ]; then
  rm -rf "$aus/mac" "$aus/Auenwacht-$v-Mac.zip"; mkdir -p "$aus/mac"
  "$G" --headless --path godot --export-release Mac "$aus/mac/spiel.zip" 2>&1 | grep -iE "^ERROR" | grep -v leaked || true
  (cd "$aus/mac" && unzip -q spiel.zip && rm spiel.zip)
  "$sign" sign "$aus/mac/Auenwacht.app" 2>&1 | tail -1
  (cd "$aus/mac" && zip -qry "../Auenwacht-$v-Mac.zip" Auenwacht.app)
fi
if [ "$1" != mac ]; then
  rm -rf "$aus/linux"; mkdir -p "$aus/linux/Auenwacht"
  # The shaders go along translated. For that Godot wants a screen, any will do; without one the game does it at its first start.
  # What a Mac needs only the editor on a Mac can make.
  if command -v xvfb-run >/dev/null; then
    rm -rf godot/.godot/shader_cache
    xvfb-run -a -s "-screen 0 1280x800x24" "$G" --audio-driver Dummy --path godot --export-release Linux "$aus/linux/Auenwacht/Auenwacht" > "$aus/linux/log" 2>&1 || true
    grep -iE "^(SHADER )?ERROR" "$aus/linux/log" | grep -v leaked || true
    ls godot/.godot/shader_cache >/dev/null 2>&1 && echo "Shader gebacken" || echo "Shader NICHT gebacken, siehe $aus/linux/log"
    # Or a new machine would look faster here than it is.
    rm -rf godot/.godot/shader_cache
  else
    "$G" --headless --path godot --export-release Linux "$aus/linux/Auenwacht/Auenwacht" 2>&1 | grep -iE "^ERROR" | grep -v leaked || true
  fi
  tar czf "$aus/Auenwacht-$v-Linux.tar.gz" -C "$aus/linux" Auenwacht
fi
ls -lh "$aus"
