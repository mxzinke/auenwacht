#!/usr/bin/env bash
# Package the audited universal2 binaries when building away from a Mac.
# macOS release builders can use "npm run package -- --bundles app" instead.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
input=target/universal2-apple-darwin/release
output="$PWD/target/release-archives"
signer="${RCODESIGN:-rcodesign}"
mkdir -p "$output"
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
app="$staging/Auenwacht.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 "$input/auenwacht" "$app/Contents/MacOS/auenwacht"
install -m 644 src-tauri/icons/icon.icns "$app/Contents/Resources/icon.icns"
install -m 755 "$input/auenwacht-lan" "$staging/auenwacht-lan"
python3 - "$app" <<'PY'
import json, plistlib, pathlib, sys
config=json.loads(pathlib.Path("src-tauri/tauri.conf.json").read_text())
plist={
    **plistlib.loads(pathlib.Path("src-tauri/Info.plist").read_bytes()),
    "CFBundleInfoDictionaryVersion":"6.0",
    "CFBundlePackageType":"APPL",
    "CFBundleIdentifier":config["identifier"],
    "CFBundleDisplayName":config["productName"],
    "CFBundleName":config["productName"],
    "CFBundleIconFile":"icon.icns",
    "CFBundleExecutable":"auenwacht",
    "CFBundleShortVersionString":config["version"],
    "CFBundleVersion":config["version"],
    "LSMinimumSystemVersion":config["bundle"]["macOS"]["minimumSystemVersion"],
    "LSApplicationCategoryType":"public.app-category.strategy-games",
    "NSHighResolutionCapable":True,
}
app=pathlib.Path(sys.argv[1])
(app/"Contents/Info.plist").write_bytes(plistlib.dumps(plist))
PY
# Avoid inheriting a release identity or uploading to an external service.
"$signer" sign -C /dev/null --timestamp-url none "$app"
"$signer" sign -C /dev/null --timestamp-url none --binary-identifier io.github.mxzinke.auenwacht.lan "$staging/auenwacht-lan"
test -s "$app/Contents/_CodeSignature/CodeResources"
# rcodesign 0.29's verify subcommand expects a CMS envelope even for ad-hoc
# builds. Read both code directories and compare every sealed page instead.
python3 scripts/check-macos.py "$signer" "$app/Contents/MacOS/auenwacht" "$staging/auenwacht-lan"
if command -v codesign >/dev/null; then
  codesign --verify --deep --strict --verbose=2 "$app"
  codesign --verify --strict --verbose=2 "$staging/auenwacht-lan"
fi
cp LICENSE "$staging/LICENSE"
cp -r public/licenses "$staging/"
cp docs/ZWEIKAMPF.txt "$staging/"
(
  cd "$staging"
  zip -q -r -9 -y Auenwacht-Mac.zip Auenwacht.app LICENSE licenses
  tar -czf Auenwacht-Mac.app.tar.gz Auenwacht.app
  tar -czf Auenwacht-LAN-Mac.tar.gz auenwacht-lan ZWEIKAMPF.txt LICENSE licenses
  mv Auenwacht-Mac.zip Auenwacht-Mac.app.tar.gz Auenwacht-LAN-Mac.tar.gz "$output/"
)
