#!/bin/sh
# Compila e monta AppImage, .deb e .tar.gz em target/pacotes.
# Com cargo-zigbuild e zig no PATH, o binário serve do Ubuntu 20.04 para cima; sem eles, só para sistemas como o seu.
# O AppImage precisa do appimagetool no PATH.
set -e
cd "$(dirname "$0")/.."
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); T=x86_64-unknown-linux-gnu; O=$PWD/target/pacotes; mkdir -p "$O"
# sem o nome da pasta de quem compilou dentro do executável
export RUSTFLAGS="--remap-path-prefix=$HOME=. --remap-path-prefix=$PWD=discko"
if command -v cargo-zigbuild >/dev/null && command -v zig >/dev/null; then cargo zigbuild --release -p app --target $T.2.31; else cargo build --release -p app --target $T; fi
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
monta() { # $1: pasta que faz papel de /usr
  install -Dm755 target/$T/release/discko "$1/bin/discko"
  install -Dm644 linux/discko.desktop "$1/share/applications/discko.desktop"
  install -Dm644 app/recursos/discko.png "$1/share/icons/hicolor/256x256/apps/discko.png"
}

D=$W/discko-$V; monta "$D"; cp ../LICENSE "$D/"
tar -C "$W" --owner=0 --group=0 -czf "$O/Discko-Linux-x86_64.tar.gz" "discko-$V"

D=$W/deb; monta "$D/usr"; install -Dm644 ../LICENSE "$D/usr/share/doc/discko/copyright"; mkdir "$D/DEBIAN"
cat > "$D/DEBIAN/control" <<F
Package: discko
Version: $V
Architecture: amd64
Maintainer: Discko <noreply@github.com>
Installed-Size: $(du -sk "$D/usr" | cut -f1)
Depends: libc6 (>= 2.31), libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6
Recommends: gnome-keyring | kwalletmanager
Section: sound
Priority: optional
Homepage: https://github.com/yagodaoud/Discko
Description: A cozy turntable for your second monitor
 Shows what is playing on Spotify or any other music app, on a record player.
F
chmod -R u=rwX,go=rX "$D"; dpkg-deb --root-owner-group -Zxz --build "$D" "$O/Discko-Linux-amd64.deb" >/dev/null

if command -v appimagetool >/dev/null; then
  D=$W/Discko.AppDir; monta "$D/usr"; cp linux/discko.desktop app/recursos/discko.png "$D/"; ln -s discko.png "$D/.DirIcon"; ln -s usr/bin/discko "$D/AppRun"
  ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 appimagetool -n "$D" "$O/Discko-Linux-x86_64.AppImage" >/dev/null 2>&1
fi
ls -la "$O"
