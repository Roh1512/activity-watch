; Inno Setup script for ActivityWatch Watchers Installer
; This installer packages only the watchers (no server) for client machines

#define MyAppName "ActivityWatch Watchers"
#define MyAppVersion GetEnv('AW_VERSION')
#define MyAppPublisher "ActivityWatch Contributors"
#define MyAppURL "https://activitywatch.net/"
#define MyAppExeName "aw-qt.exe"
#define RootDir "..\..\.."
#ifndef DistDir
  #define DistDir "..\..\..\watcher-installers"
#endif
#define WatcherDistDir DistDir + "\watchers"

#pragma verboselevel 9

[Setup]
AppId={{B8F4F226-3244-46E6-901D-0CE8035423E5}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL="https://github.com/ActivityWatch/activitywatch/issues"
DefaultDirName={localappdata}\ActivityWatch\Watchers
DefaultGroupName=ActivityWatch
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#DistDir}
OutputBaseFilename=activitywatch-watchers-setup
SetupIconFile={#RootDir}\aw-qt\media\logo\logo.ico
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "StartMenuEntry"; Description: "Start ActivityWatch Watchers when Windows starts"; GroupDescription: "Windows Startup"; MinVersion: 4,4;

[Files]
; aw-qt executable and dependencies
Source: "{#WatcherDistDir}\aw-qt\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
; aw-watcher-afk executable and dependencies
Source: "{#WatcherDistDir}\aw-watcher-afk\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
; aw-watcher-window executable and dependencies
Source: "{#WatcherDistDir}\aw-watcher-window\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
; Embedded config file with server URL
Source: "{#WatcherDistDir}\watcher-config.json"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
Name: "{userstartup}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: StartMenuEntry

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
procedure InitializeWizard;
begin
  // Any initialization code can go here
end;

