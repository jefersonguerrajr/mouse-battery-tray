; Instalador do Inno Setup. Gere antes o binário com `cargo build --release`.
; A versão pode vir de fora: iscc /DAppVersion=1.2.3 instalador.iss
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId=ScyroxBattery
AppName=Scyrox Battery
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\ScyroxBattery
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
UninstallDisplayIcon={app}\scyrox-tray.exe
OutputDir=target\instalador
OutputBaseFilename=ScyroxBattery-Setup-{#AppVersion}

[Files]
Source: "target\release\scyrox-tray.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Scyrox Battery"; Filename: "{app}\scyrox-tray.exe"

[Run]
Filename: "{app}\scyrox-tray.exe"; Description: "Abrir o Scyrox Battery"; Flags: nowait postinstall

[UninstallDelete]
Type: filesandordirs; Name: "{localappdata}\ScyroxBattery"

[Code]
// O app não tem janela, então é encerrado à força antes de copiar ou remover.
procedure EncerrarApp;
var Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im scyrox-tray.exe', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  EncerrarApp;
  Result := '';
end;

procedure CurUninstallStepChanged(Etapa: TUninstallStep);
begin
  if Etapa = usUninstall then
  begin
    EncerrarApp;
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'ScyroxBattery');
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run', 'ScyroxBattery');
  end;
end;
