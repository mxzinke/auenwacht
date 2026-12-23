#!/usr/bin/env bash
# Linux packages after "npm run build": the desktop app as .deb and .tar.gz,
# and the host for two browsers. The .deb replaces the Tauri package in place.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
test -s dist/index.html || { echo "Zuerst die Webausgabe bauen: npm run build"; exit 1; }
output="$PWD/target/release-archives"
version=$(node -p "require('./package.json').version")
mkdir -p "$output"
# Also builds the host without embedded pages, for the app and the archive.
node desktop/build.mjs linux-x64
lan=target/x86_64-unknown-linux-gnu/release/auenwacht-lan
app=target/desktop/linux-x64/auenwacht
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT

# Same package name and launcher as before, so dpkg and the Tauri updater
# treat it as the next edition.
root="$staging/deb"
install -d "$root/DEBIAN" "$root/usr/lib" "$root/usr/bin" "$root/usr/share/applications" \
  "$root/usr/share/icons/hicolor/512x512/apps" "$root/usr/share/doc/auenwacht"
cp -a "$app" "$root/usr/lib/auenwacht"
ln -s ../lib/auenwacht/auenwacht "$root/usr/bin/auenwacht"
# Chromium falls back to this helper where user namespaces are closed.
chmod 4755 "$root/usr/lib/auenwacht/chrome-sandbox"
install -m 644 desktop/icons/icon.png "$root/usr/share/icons/hicolor/512x512/apps/auenwacht.png"
install -m 644 LICENSE "$root/usr/share/doc/auenwacht/copyright"
cat > "$root/usr/share/applications/Auenwacht.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Auenwacht
Comment=Baut Burgen, schmiedet Bündnisse und führt Eure Wache durch die Hirschmark.
Exec=auenwacht %U
Icon=auenwacht
Terminal=false
Categories=Game;StrategyGame;
StartupWMClass=Auenwacht
EOF
cat > "$root/DEBIAN/control" <<EOF
Package: auenwacht
Version: $version
Architecture: amd64
Maintainer: Auenwacht contributors <https://github.com/mxzinke/auenwacht>
Installed-Size: $(du -sk "$root" | cut -f1)
Depends: libgtk-3-0t64 | libgtk-3-0, libnss3, libasound2t64 | libasound2, libcups2t64 | libcups2, libgbm1, libxkbcommon0
Recommends: mesa-vulkan-drivers, xdg-utils
Section: games
Priority: optional
Homepage: https://github.com/mxzinke/auenwacht
Description: Mittelalterliches Aufbauspiel im gemalten Licht der Hirschmark
 Baut Burgen, schmiedet Bündnisse und führt Eure Wache durch die Hirschmark.
EOF
deb="$output/Auenwacht-Linux-amd64.deb"
dpkg-deb --root-owner-group -Zxz --build "$root" "$deb" >/dev/null
test "$(dpkg-deb -f "$deb" Version)" = "$version"
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
dpkg-deb -c "$deb" | grep -- '-rwsr-xr-x root/root .*chrome-sandbox' >/dev/null

tar -czf "$output/Auenwacht-Linux-amd64.tar.gz" -C target/desktop/linux-x64 auenwacht
mkdir "$staging/lan"
cp -a "$lan" LICENSE docs/ZWEIKAMPF.txt "$staging/lan/"
cp -a public/licenses dist "$staging/lan/"
mv "$staging/lan/dist" "$staging/lan/web"
tar -czf "$output/Auenwacht-LAN-Linux-amd64.tar.gz" -C "$staging/lan" .
ls -l "$output"/Auenwacht-Linux-amd64.* "$output"/Auenwacht-LAN-Linux-amd64.tar.gz
