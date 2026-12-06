#!/bin/zsh
# Builds Pipette.app into ./build. Pass `install` to copy it to /Applications and launch it.
# Set SIGN_IDENTITY to sign with a real certificate instead of ad-hoc.
set -euo pipefail
cd "${0:A:h}"

cargo build --release

app=build/Pipette.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/Pipette "$app/Contents/MacOS/Pipette"
cp Resources/Info.plist "$app/Contents/Info.plist"
cp Resources/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"
if [[ -n "${SIGN_IDENTITY:-}" ]]; then
  # Distribution build: hardened runtime and a secure timestamp are required for notarization.
  codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$app"
else
  codesign --force --sign - "$app"
fi
echo "Built $app"

if [[ "${1:-}" == "install" ]]; then
  pkill -x Pipette || true
  rm -rf /Applications/Pipette.app
  cp -R "$app" /Applications/Pipette.app
  open /Applications/Pipette.app
  echo "Installed /Applications/Pipette.app"
fi
