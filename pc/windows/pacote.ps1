# Compila e monta o instalador e o zip em target\pacotes. Precisa do Rust e do Inno Setup 6.
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
$versao = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
# sem o nome da pasta de quem compilou dentro do executável
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=. --remap-path-prefix=$PWD=discko"
cargo build --release -p app
if ($LASTEXITCODE) { exit 1 }
New-Item -ItemType Directory -Force target\pacotes | Out-Null
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Falta o Inno Setup 6: winget install JRSoftware.InnoSetup' }
& $iscc /Qp "/DVersao=$versao" windows\discko.iss
if ($LASTEXITCODE) { exit 1 }
Compress-Archive -Force -Path target\release\discko.exe -DestinationPath target\pacotes\Discko-Windows-Portable.zip
Get-ChildItem target\pacotes | Select-Object Name, Length
