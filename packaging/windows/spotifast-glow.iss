; Instalador de Spotifast Glow, para Inno Setup 6.3 o posterior:
;
;   iscc /DVersion=1.0.1 /DBinary=...\spotifast.exe /DOutputDir=... packaging\windows\spotifast-glow.iss
;
; No pide permisos de administrador: se instala solo para el usuario. Tiene
; identidad propia, así que Windows no lo confunde con Spotifast oficial.
; No se queda con los enlaces spotify:, que siguen siendo de quien los tenga.

#ifndef Version
  #error Falta /DVersion
#endif
#ifndef Binary
  #error Falta /DBinary
#endif
#ifndef OutputDir
  #error Falta /DOutputDir
#endif
#define AppName "Spotifast Glow"
#define Exe "spotifast.exe"
#define Web "https://github.com/bntkpp/spotifast-glow"

[Setup]
; No cambiar nunca: así reconoce Windows una versión nueva del mismo programa.
AppId={{7D0B8E52-3C6F-4B0E-9A57-5B1E6C2F9D41}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=bntkpp
AppPublisherURL={#Web}
AppSupportURL={#Web}/issues
AppUpdatesURL={#Web}/releases
DefaultDirName={localappdata}\Programs\{#AppName}
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutputDir}
OutputBaseFilename=spotifast-glow-instalador
SetupIconFile=spotifast.ico
UninstallDisplayIcon={app}\{#Exe}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
VersionInfoVersion={#Version}.0

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Binary}"; DestDir: "{app}"; DestName: "{#Exe}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#Exe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#Exe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#Exe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
Filename: "{#Web}#primer-uso-unos-5-minutos"; Description: "Ver la guía de primer uso"; Flags: shellexec nowait postinstall skipifsilent; Languages: es

[Code]
// La X solo esconde la app junto al reloj. Cierra la copia instalada, y solo
// esa, antes de reemplazarla o quitarla.
procedure CloseInstalled;
var
  Locator, Services, Processes, Process, Path: Variant;
  Index: Integer;
  Closed: Boolean;
begin
  Closed := False;
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT * FROM Win32_Process WHERE Name = ''{#Exe}''');
    for Index := 0 to Processes.Count - 1 do begin
      Process := Processes.ItemIndex(Index);
      Path := Process.ExecutablePath;
      if not VarIsNull(Path) then
        if CompareText(Path, ExpandConstant('{app}\{#Exe}')) = 0 then begin
          Process.Terminate(0);
          Closed := True;
        end;
    end;
  except
    Log('No se pudo cerrar la app: ' + GetExceptionMessage);
  end;
  if Closed then
    Sleep(1500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseInstalled;
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    CloseInstalled;
end;
