#!/usr/bin/env bash
# Collect the Tauri package and the standalone host after a release build.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
output="$PWD/target/release-archives"
mkdir -p "$output"
version=$(node -p "require('./package.json').version")
deb="target/release/bundle/deb/Auenwacht_${version}_amd64.deb"
test "$(dpkg-deb -f "$deb" Version)" = "$version"
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
install -m 644 "$deb" "$output/Auenwacht-Linux-amd64.deb"
tar -czf "$output/Auenwacht-LAN-Linux-amd64.tar.gz" LICENSE -C docs ZWEIKAMPF.txt \
    -C ../public licenses -C ../target/release auenwacht-lan
