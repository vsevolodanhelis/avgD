; AvgD — Inno Setup installer (per-user, no UAC).
; Build: ISCC.exe /DAppVersion=1.0.1 /DSourceRoot=dist\stage-inno installer\inno\AvgD.iss

#ifndef AppVersion
  #define AppVersion "1.0.1"
#endif
#ifndef SourceRoot
  #define SourceRoot "..\..\dist\stage-inno"
#endif
#ifndef ArtifactsDir
  #define ArtifactsDir "..\..\dist\artifacts"
#endif

[Setup]
AppId={{8E4F0C9A-2A77-4E1D-9B3D-6E2A1C7F5D10}
AppName=AvgD
AppVersion={#AppVersion}
AppVerName=AvgD {#AppVersion}
AppPublisher=AvgD
AppPublisherURL=https://github.com/vsevolodanhelis/avgD
AppSupportURL=https://github.com/vsevolodanhelis/avgD/issues
DefaultDirName={localappdata}\Programs\AvgD
DefaultGroupName=AvgD
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#ArtifactsDir}
OutputBaseFilename=AvgD-{#AppVersion}-setup
SetupIconFile=..\..\crates\avgd-server\resources\avgd.ico
UninstallDisplayIcon={app}\avgd.exe
UninstallDisplayName=AvgD
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion}
VersionInfoProductName=AvgD
VersionInfoProductVersion={#AppVersion}
VersionInfoCompany=AvgD
VersionInfoDescription=AvgD - PEP registry
VersionInfoCopyright=(c) 2026 AvgD

[Languages]
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceRoot}\avgd.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceRoot}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceRoot}\install.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceRoot}\seed\registry.db"; DestDir: "{app}\seed"; Flags: ignoreversion
Source: "{#SourceRoot}\README.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#SourceRoot}\LICENSE"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#SourceRoot}\THIRD_PARTY_NOTICES.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#SourceRoot}\USER_GUIDE.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#SourceRoot}\CHANGELOG.md"; DestDir: "{app}\docs"; Flags: ignoreversion

[Icons]
Name: "{group}\AvgD"; Filename: "{app}\avgd.exe"
Name: "{group}\Посібник користувача"; Filename: "{app}\docs\USER_GUIDE.md"
Name: "{group}\Видалити AvgD"; Filename: "{uninstallexe}"
Name: "{autodesktop}\AvgD"; Filename: "{app}\avgd.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\avgd.exe"; Description: "{cm:LaunchProgram,AvgD}"; Flags: nowait postinstall skipifsilent

[Code]
function HasWebView2(): Boolean;
begin
  Result :=
    RegKeyExists(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}') or
    RegKeyExists(HKLM, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}') or
    RegKeyExists(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    if not HasWebView2() then
      MsgBox('WebView2 Runtime не знайдено.' + #13#10 +
             'AvgD відкриє інтерфейс у браузері за замовчуванням. Для рідного вікна встановіть WebView2 Runtime: ' +
             'https://developer.microsoft.com/microsoft-edge/webview2/', mbInformation, MB_OK);
end;
