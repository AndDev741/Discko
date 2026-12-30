@echo off
rem Ponta a ponta no Windows, na sessao da pessoa: windows.cmd PASTA_DOS_EXEMPLOS
rem So comanda o tocador de teste (fixado no roteiro); os outros players sao apenas lidos.
setlocal
set APPDATA=%TEMP%\discko-som
del "%~1\tocador.log" 2>nul
start "" /b "%~1\tocador.exe" 12 tocando
"%~1\ouvir.exe" < "%~dp0windows.txt"
echo ------- o que o tocador recebeu
type "%~1\tocador.log"
rmdir /s /q "%APPDATA%"
