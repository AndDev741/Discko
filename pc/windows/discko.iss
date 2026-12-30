; Instalador do Windows: só para a pessoa, sem pedir senha de administrador.
#ifndef Versao
  #define Versao "0.0.0"
#endif
[Setup]
AppId={{6E0B3B52-5D0E-4C53-9B62-D15CC0D15CC0}
AppName=Discko
AppVersion={#Versao}
AppVerName=Discko {#Versao}
AppPublisher=Discko
AppPublisherURL=https://github.com/yagodaoud/Discko
VersionInfoVersion={#Versao}
DefaultDirName={localappdata}\Programs\Discko
DisableProgramGroupPage=yes
DisableDirPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=Discko-Windows-Setup
OutputDir=..\target\pacotes
SetupIconFile=..\app\recursos\discko.ico
UninstallDisplayIcon={app}\discko.exe
UninstallDisplayName=Discko
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "..\target\release\discko.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"

[Icons]
Name: "{autoprograms}\Discko"; Filename: "{app}\discko.exe"
Name: "{autodesktop}\Discko"; Filename: "{app}\discko.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\discko.exe"; Description: "{cm:LaunchProgram,Discko}"; Flags: nowait postinstall skipifsilent
; o próprio Discko chamou o instalador para se atualizar: abre de novo no fim
Filename: "{app}\discko.exe"; Flags: nowait; Check: Atualizando

[UninstallDelete]
; só o que dá para baixar de novo; preferências e recentes ficam para uma reinstalação
Type: filesandordirs; Name: "{localappdata}\Discko"

[Code]
function Atualizando: Boolean;
begin
  Result := ExpandConstant('{param:abrir|0}') = '1';
end;
