# Discko

[English](README.md)

Um toca-discos aconchegante pro seu segundo monitor. Mostra o que está tocando no Spotify, no Spotifast ou no Apple Music. Feito em Swift nativo, leve de CPU e memória.

![Discko](docs/discko.webp)

## Instalar

1. [Baixe o Discko.dmg](https://github.com/yagodaoud/Discko/releases/latest/download/Discko.dmg)
2. Abra e arraste o Discko pra Aplicativos.
3. Abra o Discko. Na primeira vez o macOS bloqueia, porque o app não é autenticado pela Apple. Vá em **Ajustes do Sistema → Privacidade e Segurança** e clique em **Abrir Mesmo Assim**.

Precisa de macOS 14 ou mais novo e de um Mac com chip Apple.

## O que faz

- Play, pausa, pular, avançar, volume, aleatório e repetir, com seus álbuns recentes na prateleira
- Letra sincronizada na parede; clique num verso pra pular até ele
- Cenas de manhã, noite e chuva, ou nas cores da capa do álbum
- Janela, tela cheia ou um relógio quando a música para

**Fila e busca no Spotify** são opcionais. Precisam de Spotify Premium e de um app seu no Spotify, de graça; o Discko mostra o passo a passo. Não existe servidor do Discko. As letras vêm do [LRCLIB](https://lrclib.net).

## Compilar

Precisa das ferramentas de linha de comando da Apple (`xcode-select --install`).

```sh
git clone https://github.com/yagodaoud/Discko.git
cd Discko
sh build.sh
open build/Discko.app
```

## Apoiar

O Discko é de graça. Se gostou, dá pra me pagar um café:

[![GitHub Sponsors](https://img.shields.io/badge/GitHub_Sponsors-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/yagodaoud)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-FF5E5B?style=for-the-badge&logo=kofi&logoColor=white)](https://ko-fi.com/yagodaoud)

- **Pix (chave aleatória):** `630e3820-672f-41b4-b9d3-277e46708acf`
- **Bitcoin:** `bc1quzsglc3w6v6sks8mtrlk2jmxk835hqmvffty7w`

## Licença

[MIT](LICENSE). Sem ligação com Spotify, Apple ou Spotifast.
