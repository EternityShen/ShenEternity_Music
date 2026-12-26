; =============================================================================
; ShenEternityMusic Windows 安装包脚本 (Inno Setup 6)
; 由 package_windows.ps1 调用，可通过 /D 参数覆盖：
;   /DAppVersion=<版本号>   默认 0.1.0
;   /DChineseLang=1         检测到中文语言包时加入简体中文安装界面
; =============================================================================

#define AppName "ShenEternityMusic"
#define AppExeName "shen_eternity_music.exe"

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
; 固定 AppId，保证后续版本升级时能识别为同一应用
AppId={{40E1905D-D2BE-443B-9031-EA5BE456F20D}}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Shen
AppPublisherURL=https://github.com/EternityShen/ShenEternity_Music
AppSupportURL=https://github.com/EternityShen/ShenEternity_Music/issues
AppUpdatesURL=https://github.com/EternityShen/ShenEternity_Music/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; 单用户安装，无需管理员权限 / UAC 弹窗
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir=..
OutputBaseFilename={#AppName}_{#AppVersion}_win64_setup
SetupIconFile=..\crates\shen_eternity_music\assets\icon.ico
UninstallDisplayIcon={app}\icon.ico
LicenseFile=..\LICENSE
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
#ifdef ChineseLang
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\shen_eternity_music.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\shen_eternity_music\assets\icon.ico"; DestDir: "{app}"; DestName: "icon.ico"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\icon.ico"
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
