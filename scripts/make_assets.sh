#!/bin/sh
# Regenerates Pipette's artwork from the SVG sources in assets/.
#
#     scripts/make_assets.sh
#
# assets/tray.svg -> assets/tray.png (18 px), assets/tray@2x.png (36 px)
# assets/icon.svg -> Resources/AppIcon.png (1024 px), Resources/AppIcon.icns
# assets/icon-small.svg -> the 16 and 32 px slots of Resources/AppIcon.icns (a simplified drawing)
#
# Needs only the macOS toolchain: swift (WebKit rasterizes the SVGs, see render_svg.swift) and
# iconutil.
set -eu

cd "$(dirname "$0")/.."
render="swift scripts/render_svg.swift"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
iconset="$tmp/AppIcon.iconset"
mkdir "$iconset"

$render assets/tray.svg assets/tray.png:18 "assets/tray@2x.png:36"

# Every size is rendered from the vectors, not scaled down from the 1024 px master.
$render assets/icon.svg \
    Resources/AppIcon.png:1024 \
    "$iconset/icon_32x32@2x.png:64" \
    "$iconset/icon_128x128.png:128" \
    "$iconset/icon_128x128@2x.png:256" \
    "$iconset/icon_256x256.png:256" \
    "$iconset/icon_256x256@2x.png:512" \
    "$iconset/icon_512x512.png:512" \
    "$iconset/icon_512x512@2x.png:1024"

# Below 64 px the full drawing turns to mush, so those slots get the simplified one.
$render assets/icon-small.svg \
    "$iconset/icon_16x16.png:16" \
    "$iconset/icon_16x16@2x.png:32" \
    "$iconset/icon_32x32.png:32"

iconutil -c icns "$iconset" -o Resources/AppIcon.icns

echo "wrote assets/tray.png, assets/tray@2x.png, Resources/AppIcon.png, Resources/AppIcon.icns"
