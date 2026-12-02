; Installateur Parcora (Inno Setup). Compilation : iscc /DAppVersion=X.Y.Z /DSourceExe=chemin\Parcora.exe installer\parcora.iss
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\Parcora.exe"
#endif

[Setup]
AppId={{6F1D2A4E-9B7C-4C58-A3E1-5D0C8B2F7A91}
AppName=Parcora
AppVersion={#AppVersion}
AppPublisher=Parcora
DefaultDirName={localappdata}\Programs\Parcora
DefaultGroupName=Parcora
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=Parcora-Setup-{#AppVersion}
SetupIconFile=..\assets\parcora.ico
UninstallDisplayIcon={app}\Parcora.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "Créer un raccourci sur le Bureau"; GroupDescription: "Raccourcis :"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "Parcora.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Parcora"; Filename: "{app}\Parcora.exe"
Name: "{autodesktop}\Parcora"; Filename: "{app}\Parcora.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Parcora.exe"; Description: "Lancer Parcora"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "schtasks.exe"; Parameters: "/Delete /F /TN ""Parcora Rappels"""; Flags: runhidden; RunOnceId: "DelTask"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Parcora"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "ParcoraRappels"; Flags: uninsdeletevalue dontcreatekey

[UninstallDelete]
Type: files; Name: "{app}\Parcora.update.exe"
