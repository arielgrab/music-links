#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."

swift build -c release

# Sufixo .noindex impede o Spotlight de listar esta cópia junto com a instalada em /Applications.
APP="build.noindex/Music Links.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp .build/release/MusicLinks "$APP/Contents/MacOS/MusicLinks"
cp Resources/Info.plist "$APP/Contents/Info.plist"
cp Resources/AppIcon.icns Resources/MenuBarIcon.png Resources/MenuBarIcon@2x.png "$APP/Contents/Resources/"
# VERSION=x.y.z sobrescreve a versão do Info.plist (o workflow de release passa a da tag).
if [ -n "${VERSION:-}" ]; then
    plutil -replace CFBundleShortVersionString -string "$VERSION" "$APP/Contents/Info.plist"
fi
codesign --force --sign - "$APP"

echo "App gerado em: $APP"
