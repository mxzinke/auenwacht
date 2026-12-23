#!/usr/bin/env bash
# Windows x64 after "npm run build": one folder in a zip, as Steam takes it.
# Built on Linux with the Rust target x86_64-pc-windows-gnu and MinGW
# (gcc-mingw-w64-x86-64). Not yet started on a real Windows machine.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
test -s dist/index.html || { echo "Zuerst die Webausgabe bauen: npm run build"; exit 1; }
output="$PWD/target/release-archives"
mkdir -p "$output"
node desktop/build.mjs win32-x64
cp LICENSE target/desktop/win32-x64/Auenwacht/LICENSE.txt
rm -f "$output/Auenwacht-Windows-x64.zip"
(cd target/desktop/win32-x64 && zip -q -r -9 "$output/Auenwacht-Windows-x64.zip" Auenwacht)
ls -l "$output/Auenwacht-Windows-x64.zip"
