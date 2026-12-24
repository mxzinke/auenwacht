#!/bin/bash
# Packs both probes for the Mac (Apple Silicon) and Linux: packen.sh
# Needs bauen.sh and mac/bauen.sh first. RCODESIGN names the signing tool.
set -e
cd "$(dirname "$0")"
W=$PWD
aus=${AUS:-$W/../.local/pakete}
G=${GODOT:-$HOME/.cache/auenwacht-godot/linux/Godot_v4.8-stable_linux.x86_64}
sign=${RCODESIGN:-$(ls "$HOME"/.cache/auenwacht-sign/rcodesign 2>/dev/null)}
rm -rf "$aus" && mkdir -p "$aus/mac" "$aus/linux"

# Bevy, Mac
app="$aus/mac/Probe Bevy.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources"
cp "$HOME/.cache/auenwacht-probe-mac/aarch64-apple-darwin/release/probe-bevy" "$app/MacOS/"
cat > "$app/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>probe-bevy</string>
<key>CFBundleIdentifier</key><string>de.auenwacht.probe-bevy</string>
<key>CFBundleName</key><string>Probe Bevy</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.games</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
rsync -a --exclude '*.import' gut/ "$app/Resources/gut/"
# Bevy, Linux
mkdir -p "$aus/linux/bevy"
cp "$HOME/.cache/auenwacht-probe/release/probe-bevy" "$aus/linux/bevy/"
rsync -a --exclude '*.import' gut/ "$aus/linux/bevy/gut/"

# Godot
godot/einlesen.sh
"$G" --headless --path godot --export-release Mac "$aus/godot-mac.zip"
(cd "$aus/mac" && unzip -q ../godot-mac.zip && rm ../godot-mac.zip)
mkdir -p "$aus/linux/godot"
"$G" --headless --path godot --export-release Linux "$aus/linux/godot/probe-godot"

for a in Bevy Godot; do
  "$sign" sign "$aus/mac/Probe $a.app"
done
cd "$aus/mac" && zip -qry ../Auenwacht-Proben-Mac.zip . && zip -qry ../Auenwacht-Probe-Bevy-Mac.zip "Probe Bevy.app"
cd "$aus/linux" && tar czf ../Auenwacht-Proben-Linux.tar.gz .
ls -lh "$aus"
