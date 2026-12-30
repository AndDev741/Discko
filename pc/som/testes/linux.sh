#!/bin/bash
# Ponta a ponta no Linux, num D-Bus só do teste: ./testes/linux.sh CAMINHO_DO_OUVIR
[ -n "$DENTRO" ] || { DENTRO=1 exec dbus-run-session -- bash "$0" "$@"; }
aqui=$(cd "$(dirname "$0")" && pwd); dados=$(mktemp -d); mkdir -p "$dados/applications"
trap 'rm -rf "$dados"' EXIT
# um "spotify" instalado que na verdade é o player de teste
printf '[Desktop Entry]\nName=Spotify\nExec=python3 "%s/player.py" spotify parado 9 %%U\n' "$aqui" > "$dados/applications/spotify.desktop"
export XDG_DATA_HOME=$dados XDG_DATA_DIRS=$dados
sed 's/#.*//' <<'FIM' | "$1" &
esperar 1
apps                # navegador perde do app de música
estado
volume 20 45
proxima
esperar 2
buscar 40
esperar 0.5
estado
tocar
esperar 1
estado
tocar
aleatorio on
repetir faixa
esperar 2.5
estado              # o que ficou depois de a promessa vencer
frente
endereco spotify:track:zzz
esperar 5
estado              # fechou: continua à mostra, parado
volume 3
proxima
tocar               # abre de novo e toca
esperar 6
estado
esperar 8
endereco spotify:album:abc
esperar 4
estado
sair
FIM
python3 "$aqui/player.py" firefox.instance_1_2 tocando 5 &
python3 "$aqui/player.py" spotify tocando 11 &
wait %1
echo "guardado:"; cat "$dados/discko/ultima.txt"
