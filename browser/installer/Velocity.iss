#ifndef AppVersion
  #define AppVersion "0.2.57"
#endif
[Setup]
AppId={{C593EC4C-3510-4BA7-BD88-8C5FD17A4C88}
AppName=Velocity Browser
AppVersion={#AppVersion}
AppPublisher=Velocity
DefaultDirName={localappdata}\Programs\Velocity Browser
DefaultGroupName=Velocity Browser
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=Velocity-Setup
SetupIconFile=..\assets\velocity.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=no
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\Velocity.exe
VersionInfoVersion={#AppVersion}.0
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts"; Flags: unchecked
[Files]
Source: "..\dist\Velocity.exe"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\Velocity Browser"; Filename: "{app}\Velocity.exe"
Name: "{autodesktop}\Velocity Browser"; Filename: "{app}\Velocity.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\Velocity.exe"; Parameters: "--setup-after-install"; Description: "Launch Velocity Browser and complete first-time setup"; Flags: nowait postinstall skipifsilent
[Code]
function HasWebView2(): Boolean;
var
  V: String;
  Key: String;
begin
  Key := 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  Result := (RegQueryStringValue(HKLM32, Key, 'pv', V) and (V <> '') and (V <> '0.0.0.0')) or
            (RegQueryStringValue(HKCU, Key, 'pv', V) and (V <> '') and (V <> '0.0.0.0'));
end;
function InitializeSetup(): Boolean;
var
  ErrorCode: Integer;
begin
  Result := HasWebView2();
  if not Result then begin
    if MsgBox('Velocity requires the Microsoft Edge WebView2 Evergreen Runtime. Open the official Microsoft download page, install the runtime, then run Velocity Setup again?', mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', 'https://developer.microsoft.com/microsoft-edge/webview2/', '', '', SW_SHOWNORMAL, ewNoWait, ErrorCode);
  end;
end;



