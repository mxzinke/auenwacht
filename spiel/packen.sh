#!/bin/bash
# One order builds the game for Mac (Apple Silicon) and Linux:  packen.sh [linux|mac]
# The Mac library is made on Linux: zig links against stubs that only name the
# frameworks of Apple; every symbol is looked up when the game starts.
# Our own Godot (eigenes-godot/) goes along if its templates lie in ~/.cache/auenwacht-godot/eigene, STANGE=1 takes the one off the shelf anyway.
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
python3 lizenzen.py pruefen

# Godot reports success over many a failure: what counts is what lies there afterwards.
exportiere() { # preset target log command...
  local ziel=$2 log=$3 gut=0; set -- "${@:4}" --path godot --export-release "$1" "$2"
  "$@" > "$log" 2>&1 || gut=$?
  grep -iE "^(SHADER )?ERROR" "$log" | grep -v leaked || true
  [ $gut = 0 ] && [ -s "$ziel" ] || { echo "Export gescheitert ($gut), siehe $log" >&2; exit 1; }
}
# Which Godot goes into the parcel. The editor finds its templates below the folder for its data, so ours get such a folder of their own.
vorlage() { # mac|linux
  local v=4.8.stable eigen=${EIGENE:-$HOME/.cache/auenwacht-godot/eigene} stange=${XDG_DATA_HOME:-$HOME/.local/share}/godot/export_templates t
  case $1 in mac) t=godot_macos_release.arm64 ;; *) t=linux_release.x86_64 ;; esac
  daten=()
  if [ -n "$STANGE" ] || [ ! -s "$eigen/$t" ]; then echo "Godot für $1: von der Stange"; return; fi
  eigenes-godot/pruefe.sh "$eigen" "$1" || exit 1
  rm -rf "$aus/vorlagen"; mkdir -p "$aus/vorlagen/godot/export_templates/$v"
  cp "$stange/$v/version.txt" "$aus/vorlagen/godot/export_templates/$v/"
  if [ "$1" = mac ]; then
    mkdir -p "$aus/vorlagen/macos_template.app/Contents/MacOS"
    install -m 755 "$eigen/$t" "$aus/vorlagen/macos_template.app/Contents/MacOS/"
    cp "$stange/$v/macos.zip" "$aus/vorlagen/godot/export_templates/$v/"
    (cd "$aus/vorlagen" && zip -q "godot/export_templates/$v/macos.zip" "macos_template.app/Contents/MacOS/$t")
  else
    install -m 755 "$eigen/$t" "$aus/vorlagen/godot/export_templates/$v/"
  fi
  daten=(env "XDG_DATA_HOME=$aus/vorlagen")
  echo "Godot für $1: unser eigenes, $eigen/$t"
}
da() { for f; do [ -s "$f" ] || { echo "Im Paket fehlt $f" >&2; exit 1; }; done; }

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
  vorlage mac
  exportiere Mac "$aus/mac/spiel.zip" "$aus/mac.log" "${daten[@]}" "$G" --headless
  (cd "$aus/mac" && unzip -q spiel.zip && rm spiel.zip)
  "$sign" sign "$aus/mac/Auenwacht.app" > "$aus/sign.log" 2>&1 || { tail "$aus/sign.log" >&2; exit 1; }
  da "$aus/mac/Auenwacht.app/Contents/"{Info.plist,MacOS/Auenwacht,Resources/Auenwacht.pck,Frameworks/libauenwacht.dylib,_CodeSignature/CodeResources}
  # Under its last name only once it is whole.
  (cd "$aus/mac" && zip -qry ../halb.zip Auenwacht.app && mv ../halb.zip "../Auenwacht-$v-Mac.zip")
fi
if [ "$1" != mac ]; then
  rm -rf "$aus/linux" "$aus/Auenwacht-$v-Linux.tar.gz"; mkdir -p "$aus/linux/Auenwacht"
  vorlage linux
  # The shaders go along translated. For that Godot wants a screen, any will do; without one the game does it at its first start.
  # What a Mac needs only the editor on a Mac can make.
  if command -v xvfb-run >/dev/null; then
    rm -rf godot/.godot/shader_cache
    exportiere Linux "$aus/linux/Auenwacht/Auenwacht" "$aus/linux.log" "${daten[@]}" xvfb-run -a -s "-screen 0 1280x800x24" "$G" --audio-driver Dummy
    ls godot/.godot/shader_cache >/dev/null 2>&1 && echo "Shader gebacken" || echo "Shader NICHT gebacken, siehe $aus/linux.log"
    # Or a new machine would look faster here than it is.
    rm -rf godot/.godot/shader_cache
  else
    exportiere Linux "$aus/linux/Auenwacht/Auenwacht" "$aus/linux.log" "${daten[@]}" "$G" --headless
  fi
  da "$aus/linux/Auenwacht/"{Auenwacht,Auenwacht.pck,libauenwacht.so}
  tar czf "$aus/halb.tar.gz" -C "$aus/linux" Auenwacht
  mv "$aus/halb.tar.gz" "$aus/Auenwacht-$v-Linux.tar.gz"
fi
rm -rf "$aus/vorlagen"
ls -lh "$aus"
