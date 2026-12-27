#!/bin/bash
# One order builds the game for Mac (Apple Silicon), Linux and Windows:  packen.sh [linux|mac|windows]
# The Mac library is made on Linux: zig links against stubs that only name the
# frameworks of Apple; every symbol is looked up when the game starts.
# The library for Windows is made here as well, zig brings all that MinGW would. Godot for Windows is always the one off the shelf.
# Our own Godot (eigenes-godot/) goes along if its templates lie in ~/.cache/auenwacht-godot/eigene, STANGE=1 takes the one off the shelf anyway.
# FERN=1: the library for Linux comes from the rented server, see werkzeug/fern. AUS=folder: where the parcels go.
set -e
cd "$(dirname "$0")"
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/auenwacht-spiel}
aus=${AUS:-$PWD/aus}
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
sign=${RCODESIGN:-$HOME/.cache/auenwacht-sign/rcodesign}
wer=$1
will() { [ -z "$wer" ] || [ "$wer" = "$1" ]; }
v=$(sed -n 's/^config\/version="\(.*\)"/\1/p' godot/project.godot)
mkdir -p "$aus" godot/bin
python3 lizenzen.py pruefen

# Godot reports success over many a failure: what counts is what lies there afterwards.
exportiere() { # preset target log command...
  local ziel=$2 log=$3 gut=0; set -- "${@:4}" --path godot --export-release "$1" "$2"
  "$@" > "$log" 2>&1 || gut=$?
  grep -iE "^(SHADER )?ERROR" "$log" | grep -v leaked || true
  grep "^FARBEN" "$log" || true
  [ $gut = 0 ] && [ -s "$ziel" ] || { echo "Export gescheitert ($gut), siehe $log" >&2; exit 1; }
}
# The shaders go along translated, or the first start takes a minute longer. They are the same as long as no shader changes.
# For Linux they are made here. For the Mac only a Mac can make them: .github/workflows/shader-backen.yml in our Godot,
# its result belongs into this folder as Mac.zip. What does not fit any more the game translates itself.
vorrat=${FARBEN:-$HOME/.cache/auenwacht-farben}
farben() { # preset
  export AUENWACHT_FARBEN=$aus/farben-$1
  rm -rf "$AUENWACHT_FARBEN"
  # Shaders are found by a key that also holds the shader texts of the engine. An archive from another Godot is dead weight.
  local eigen=${EIGENE:-$HOME/.cache/auenwacht-godot/eigene} soll=stange backer=$G
  if [ -z "$STANGE" ] && [ -s "$eigen/linux_release.x86_64" ]; then soll=$(cat eigenes-godot/SHADER) backer=$eigen/linux_editor.x86_64; fi
  if [ "$1" = Linux ] && [ -x "$backer" ] && ! diff -q <(unzip -p "$vorrat/$1.zip" stand.txt 2>/dev/null | grep -E "^(shader|godot) ") <(echo "godot $soll"; werkzeug/shaderstand) >/dev/null; then
    GODOT=$backer GODOT_SHADERS=${soll#stange} XVFB=1 werkzeug/shaderbacken "$1" "$vorrat/$1.zip" || echo "Shader NICHT gebacken, der erste Start dauert länger" >&2
  fi
  [ -s "$vorrat/$1.zip" ] || { echo "Ohne fertige Shader: $vorrat/$1.zip fehlt" >&2; return 0; }
  unzip -p "$vorrat/$1.zip" stand.txt | grep -qx "godot $soll" || { echo "Ohne fertige Shader: $vorrat/$1.zip stammt aus einem anderen Godot" >&2; return 0; }
  mkdir -p "$AUENWACHT_FARBEN"; unzip -q "$vorrat/$1.zip" -d "$AUENWACHT_FARBEN"
  local alt; alt=$(diff <(grep ^shader "$AUENWACHT_FARBEN/stand.txt") <(werkzeug/shaderstand) | sed -n 's/^> shader [0-9a-f]* //p' | tr '\n' ' ')
  if [ -n "$alt" ]; then echo "Fertige Shader für $1 sind älter als: $alt" >&2; fi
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

if will linux; then
  if [ -n "$FERN" ]; then
    KASTEN=1 HOL=release/libbild.so HIN=godot/bin/neu.so werkzeug/fern cargo build --release -p bild
    mv godot/bin/neu.so godot/bin/libauenwacht.so
  else
    cargo build --release -p bild
    cp "$CARGO_TARGET_DIR/release/libbild.so" godot/bin/libauenwacht.so
  fi
fi
if will windows; then
  uvx --from cargo-zigbuild --with ziglang cargo-zigbuild zigbuild --release -p bild --target x86_64-pc-windows-gnu
  cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/bild.dll" godot/bin/auenwacht.dll
fi
if will mac; then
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
if will mac; then
  rm -rf "$aus/mac" "$aus/Auenwacht-$v-Mac.zip"; mkdir -p "$aus/mac"
  vorlage mac
  farben Mac
  exportiere Mac "$aus/mac/spiel.zip" "$aus/mac.log" "${daten[@]}" "$G" --headless
  (cd "$aus/mac" && unzip -q spiel.zip && rm spiel.zip)
  "$sign" sign "$aus/mac/Auenwacht.app" > "$aus/sign.log" 2>&1 || { tail "$aus/sign.log" >&2; exit 1; }
  da "$aus/mac/Auenwacht.app/Contents/"{Info.plist,MacOS/Auenwacht,Resources/Auenwacht.pck,Frameworks/libauenwacht.dylib,_CodeSignature/CodeResources}
  # Under its last name only once it is whole.
  (cd "$aus/mac" && zip -qry ../halb.zip Auenwacht.app && mv ../halb.zip "../Auenwacht-$v-Mac.zip")
fi
if will linux; then
  rm -rf "$aus/linux" "$aus/Auenwacht-$v-Linux.tar.gz"; mkdir -p "$aus/linux/Auenwacht"
  vorlage linux
  farben Linux
  exportiere Linux "$aus/linux/Auenwacht/Auenwacht" "$aus/linux.log" "${daten[@]}" "$G" --headless
  da "$aus/linux/Auenwacht/"{Auenwacht,Auenwacht.pck,libauenwacht.so}
  tar czf "$aus/halb.tar.gz" -C "$aus/linux" Auenwacht
  mv "$aus/halb.tar.gz" "$aus/Auenwacht-$v-Linux.tar.gz"
fi
if will windows; then
  rm -rf "$aus/windows" "$aus/Auenwacht-$v-Windows.zip"; mkdir -p "$aus/windows/Auenwacht"
  # Its shaders are the ones for Linux: both speak Vulkan.
  farben Linux
  exportiere Windows "$aus/windows/Auenwacht/Auenwacht.exe" "$aus/windows.log" "$G" --headless
  da "$aus/windows/Auenwacht/"{Auenwacht.exe,Auenwacht.pck,auenwacht.dll}
  (cd "$aus/windows" && zip -qry ../halb.zip Auenwacht && mv ../halb.zip "../Auenwacht-$v-Windows.zip")
fi
rm -rf "$aus/vorlagen" "$aus"/farben-*
ls -lh "$aus"
