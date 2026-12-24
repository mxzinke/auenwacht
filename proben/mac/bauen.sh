#!/bin/bash
# Builds the probes for Apple Silicon on Linux: mac/bauen.sh [bevy|godot]
# zig brings no Apple frameworks. Our stubs only name them; every symbol is
# looked up when the program starts on the Mac. No file of Apple is needed.
set -e
W=$(cd "$(dirname "$0")/.." && pwd)
stub=$HOME/.cache/auenwacht-mac-stub
mkdir -p "$stub/lib" "$stub/frameworks"
tbd() { # name path file
  cat > "$3" <<T
--- !tapi-tbd
tbd-version: 4
targets: [ arm64-macos, x86_64-macos ]
install-name: '$2'
current-version: 1
compatibility-version: 1
exports:
  - targets: [ arm64-macos, x86_64-macos ]
    symbols: [ _auenwacht_stub_$1 ]
...
T
}
for f in AppKit ApplicationServices Carbon Cocoa ColorSync CoreFoundation CoreGraphics CoreMedia CoreServices CoreText CoreVideo Foundation IOKit Metal QuartzCore Security SystemConfiguration UniformTypeIdentifiers; do
  mkdir -p "$stub/frameworks/$f.framework"
  # Apple calls these two C; with A the program does not start.
  case $f in AppKit|Foundation) v=C ;; *) v=A ;; esac
  tbd $f "/System/Library/Frameworks/$f.framework/Versions/$v/$f" "$stub/frameworks/$f.framework/$f.tbd"
done
tbd objc /usr/lib/libobjc.A.dylib "$stub/lib/libobjc.tbd"
tbd iconv /usr/lib/libiconv.2.dylib "$stub/lib/libiconv.tbd"
export RUSTFLAGS="-L $stub/lib -C link-arg=-F$stub/frameworks -C link-arg=-Wl,-undefined,dynamic_lookup"
ziel=aarch64-apple-darwin
if [ "$1" != godot ]; then
  cd "$W/bevy"
  CARGO_TARGET_DIR=$HOME/.cache/auenwacht-probe-mac cargo zigbuild --release --target $ziel
fi
if [ "$1" != bevy ]; then
  cd "$W/godot/rust"
  CARGO_TARGET_DIR=$HOME/.cache/auenwacht-probe-godot-mac cargo zigbuild --release --target $ziel
  mkdir -p ../bin
  cp $HOME/.cache/auenwacht-probe-godot-mac/$ziel/release/libprobe_godot.dylib ../bin/
fi
