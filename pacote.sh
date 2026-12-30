#!/bin/sh
# Compila e monta build/Discko.dmg, pronto para a página de Releases
set -e
cd "$(dirname "$0")"
sh build.sh
P=$(mktemp -d); trap 'rm -rf "$P"' EXIT
cp -R build/Discko.app "$P/"; ln -s /Applications "$P/Applications"
hdiutil create -quiet -ov -volname Discko -srcfolder "$P" -format UDZO build/Discko.dmg
echo "Pronto: $PWD/build/Discko.dmg"
