#!/bin/sh
# Compila e monta build/Discko.app
set -e
cd "$(dirname "$0")"
A=build/Discko.app/Contents
rm -rf build/Discko.app; mkdir -p $A/MacOS $A/Resources
swiftc -O -swift-version 5 -target "$(uname -m)-apple-macos14.0" nativo/*.swift -o $A/MacOS/Discko
cp -R nativo/img $A/Resources/; cp icone/Discko.icns $A/Resources/
cat > $A/Info.plist <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>local.discko.app</string>
<key>CFBundleName</key><string>Discko</string>
<key>CFBundleExecutable</key><string>Discko</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>CFBundleDevelopmentRegion</key><string>pt-BR</string>
<key>CFBundleLocalizations</key><array><string>pt-BR</string></array>
<key>CFBundleIconFile</key><string>Discko</string>
<key>LSApplicationCategoryType</key><string>public.app-category.music</string>
<key>NSAppleEventsUsageDescription</key><string>Para mostrar a música que está tocando no Spotify ou no Música e controlar play, pausa e faixa.</string>
</dict></plist>
P
codesign --force --sign - build/Discko.app
echo "Pronto: $PWD/build/Discko.app"
