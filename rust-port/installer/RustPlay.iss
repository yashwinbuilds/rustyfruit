; Inno Setup 6 script for RustPlay (Windows 10/11 x64)
#define MyAppName "RustPlay"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "RustPlay Project"
#define MyAppURL "https://github.com/yashwinbuilds/rustyfruit"
#define MyAppExeName "rustplay.exe"
#define StageDir "..\dist\RustPlay-0.1.0-win64"

[Setup]
AppId={{8D6B9E12-4F4A-4C9E-9A71-6B4E0C8A7F10}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=RustPlay-{#MyAppVersion}-win64-Setup
SetupIconFile={#StageDir}\rustplay.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "registerassoc"; Description: "Register RustPlay in Open With, Default Apps, and ""Play with RustPlay"" menu"; GroupDescription: "Windows integration:"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs; Excludes: "Install-RustPlay.ps1,Uninstall-RustPlay.ps1"

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\rustplay.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\rustplay.ico"; Tasks: desktopicon

[Registry]
; App registration (makes RustPlay appear in Windows "Open with" & Default Apps)
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{#MyAppName}"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\RustPlay\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#MyAppName}"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\RustPlay\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "RustPlay Media Player"; Tasks: registerassoc
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: "Software\RustPlay\Capabilities"; Tasks: registerassoc; Flags: uninsdeletevalue

; Folder context menu: "Play folder with RustPlay"
Root: HKA; Subkey: "Software\Classes\Directory\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play folder with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Directory\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\Directory\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc

; Per-extension ProgID, OpenWithProgids, SupportedTypes, Capabilities, and "Play with RustPlay" verb (28 formats)
Root: HKA; Subkey: "Software\Classes\RustPlay.mp4"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MP4)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mp4\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mp4\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mp4"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mp4"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "RustPlay.mp4"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m4v"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (M4V)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.m4v\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m4v\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.m4v"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m4v"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4v"; ValueData: "RustPlay.m4v"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mkv"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MKV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mkv\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mkv\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mkv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mkv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "RustPlay.mkv"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.avi"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (AVI)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.avi\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.avi\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.avi"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".avi"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".avi"; ValueData: "RustPlay.avi"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mov"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MOV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mov\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mov\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mov"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mov"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mov"; ValueData: "RustPlay.mov"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wmv"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (WMV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.wmv\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wmv\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.wmv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".wmv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wmv"; ValueData: "RustPlay.wmv"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.flv"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (FLV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.flv\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.flv\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.flv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".flv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flv"; ValueData: "RustPlay.flv"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.webm"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (WEBM)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.webm\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.webm\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.webm"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".webm"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "RustPlay.webm"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mpg"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MPG)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mpg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mpg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mpg\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mpg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mpg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpg"; ValueData: "RustPlay.mpg"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mpeg"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MPEG)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mpeg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mpeg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mpeg\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mpeg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mpeg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpeg"; ValueData: "RustPlay.mpeg"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ts"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (TS)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.ts\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ts\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.ts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".ts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ts"; ValueData: "RustPlay.ts"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m2ts"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (M2TS)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.m2ts\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m2ts\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.m2ts\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.m2ts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m2ts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m2ts"; ValueData: "RustPlay.m2ts"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mts"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MTS)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mts\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mts\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mts\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mts"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mts"; ValueData: "RustPlay.mts"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.3gp"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (3GP)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.3gp\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.3gp\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.3gp\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.3gp"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".3gp"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".3gp"; ValueData: "RustPlay.3gp"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ogv"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (OGV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.ogv\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ogv\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.ogv\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.ogv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".ogv"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogv"; ValueData: "RustPlay.ogv"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.vob"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (VOB)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.vob\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.vob\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.vob\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.vob"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".vob"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".vob"; ValueData: "RustPlay.vob"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mp3"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (MP3)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.mp3\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.mp3\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.mp3"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mp3"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp3"; ValueData: "RustPlay.mp3"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m4a"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (M4A)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.m4a\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m4a\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.m4a"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m4a"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4a"; ValueData: "RustPlay.m4a"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.aac"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (AAC)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.aac\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.aac\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.aac\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.aac"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".aac"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aac"; ValueData: "RustPlay.aac"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.flac"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (FLAC)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.flac\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.flac\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.flac"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".flac"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flac"; ValueData: "RustPlay.flac"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wav"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (WAV)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.wav\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wav\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.wav"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".wav"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wav"; ValueData: "RustPlay.wav"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ogg"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (OGG)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.ogg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.ogg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.ogg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".ogg"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogg"; ValueData: "RustPlay.ogg"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.opus"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (OPUS)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.opus\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.opus\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.opus"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".opus"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".opus"; ValueData: "RustPlay.opus"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wma"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (WMA)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.wma\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.wma\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.wma\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.wma"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".wma"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wma"; ValueData: "RustPlay.wma"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (M3U)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.m3u\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.m3u"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m3u"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m3u"; ValueData: "RustPlay.m3u"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u8"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (M3U8)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u8\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.m3u8\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.m3u8\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.m3u8"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m3u8"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m3u8"; ValueData: "RustPlay.m3u8"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u8\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u8\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m3u8\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.xspf"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (XSPF)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.xspf\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.xspf\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.xspf\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.xspf"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".xspf"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xspf"; ValueData: "RustPlay.xspf"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xspf\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xspf\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xspf\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.pls"; ValueType: string; ValueName: ""; ValueData: "RustPlay Media (PLS)"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\RustPlay.pls\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\RustPlay.pls\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\.pls\OpenWithProgids"; ValueType: string; ValueName: "RustPlay.pls"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".pls"; ValueData: ""; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\RustPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".pls"; ValueData: "RustPlay.pls"; Tasks: registerassoc; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pls\shell\PlayWithRustPlay"; ValueType: string; ValueName: ""; ValueData: "Play with RustPlay"; Tasks: registerassoc; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pls\shell\PlayWithRustPlay"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: registerassoc
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pls\shell\PlayWithRustPlay\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: registerassoc

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
