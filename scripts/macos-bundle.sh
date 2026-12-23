#!/usr/bin/env bash
# The universal Mac app after "npm run build" and a universal build of the host
# (docs/AUSGABEN.md). Ad-hoc signed with rcodesign and checked as far as Linux
# allows. Auenwacht-Mac.app.tar.gz is also what the Tauri edition updates to.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
lan=target/universal2-apple-darwin/release/auenwacht-lan
signer="${RCODESIGN:-rcodesign}"
output="$PWD/target/release-archives"
test -s dist/index.html || { echo "Zuerst die Webausgabe bauen: npm run build"; exit 1; }
test -x "$lan" || { echo "Zuerst den Gastgeber für beide Mac-Prozessoren bauen, siehe docs/AUSGABEN.md"; exit 1; }
mkdir -p "$output"
node desktop/build.mjs darwin-universal "$lan"
app=target/desktop/darwin-universal/Auenwacht.app
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT

# No identity, no timestamp server, no upload. The app and its helpers get the
# hardened runtime with the entitlements for V8, as a later notarization wants.
# AUENWACHT_RUNTIME=0 leaves the runtime off.
sign=(--entitlements-xml-file desktop/entitlements.plist)
for helper in "$app"/Contents/Frameworks/*.app; do
  sign+=(--entitlements-xml-file "Contents/Frameworks/${helper##*/}:desktop/entitlements.plist")
  if [ "${AUENWACHT_RUNTIME:-1}" != 0 ]; then sign+=(--code-signature-flags "Contents/Frameworks/${helper##*/}:runtime"); fi
done
if [ "${AUENWACHT_RUNTIME:-1}" != 0 ]; then sign+=(--code-signature-flags runtime); fi
"$signer" sign -C /dev/null --timestamp-url none "${sign[@]}" \
  --binary-identifier "Contents/MacOS/auenwacht-lan:io.github.mxzinke.auenwacht.lan" "$app"
mkdir "$staging/lan"
install -m 755 "$lan" "$staging/lan/auenwacht-lan"
"$signer" sign -C /dev/null --timestamp-url none --binary-identifier io.github.mxzinke.auenwacht.lan \
  "$staging/lan/auenwacht-lan"
# rcodesign 0.29's verify expects a CMS envelope even for ad-hoc builds.
# Read the code directories and compare every sealed page and file instead.
python3 scripts/check-macos.py "$signer" "$app" "$staging/lan/auenwacht-lan"
python3 - "$app" "$(node -p "require('./package.json').version")" <<'PY'
import plistlib, sys
plist = plistlib.load(open(sys.argv[1] + "/Contents/Info.plist", "rb"))
assert plist["CFBundleIdentifier"] == "io.github.mxzinke.auenwacht"
assert plist["CFBundleExecutable"] == "Auenwacht"
assert plist["CFBundleShortVersionString"] == sys.argv[2]
assert "Resources/app.asar" in plist["ElectronAsarIntegrity"]
PY
if command -v codesign >/dev/null; then
  codesign --verify --deep --strict --verbose=2 "$app"
  codesign --verify --strict --verbose=2 "$staging/lan/auenwacht-lan"
fi

cp -a "$app" LICENSE "$staging/"
cp -a public/licenses "$staging/"
cp -a LICENSE docs/ZWEIKAMPF.txt public/licenses "$staging/lan/"
cp -a dist "$staging/lan/web"
(
  cd "$staging"
  zip -q -r -9 -y Auenwacht-Mac.zip Auenwacht.app LICENSE licenses
  tar --owner=0 --group=0 --numeric-owner -czf Auenwacht-Mac.app.tar.gz Auenwacht.app
  tar --owner=0 --group=0 --numeric-owner -czf Auenwacht-LAN-Mac.tar.gz -C lan .
  mv Auenwacht-Mac.zip Auenwacht-Mac.app.tar.gz Auenwacht-LAN-Mac.tar.gz "$output/"
)
ls -l "$output"/Auenwacht-Mac.* "$output"/Auenwacht-LAN-Mac.tar.gz
