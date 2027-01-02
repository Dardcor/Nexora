#define AppVersion GetEnv("NEXORA_VERSION")
#if AppVersion == ""
  #error NEXORA_VERSION is required
#endif
#ifdef ARM64
  #define AppArch "arm64"
  #define AllowedArch "arm64"
#else
  #define AppArch "x64"
  #define AllowedArch "x64compatible and not arm64"
#endif

[Setup]
AppId={{0B9DC7D3-6BA9-4B26-9899-11391AB970EA}
AppName=Nexora
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\Nexora
DefaultGroupName=Nexora
PrivilegesRequired=lowest
ArchitecturesAllowed={#AllowedArch}
ArchitecturesInstallIn64BitMode={#AllowedArch}
OutputDir=..\dist
OutputBaseFilename=nexora-windows-{#AppArch}-setup
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\Nexora.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\dist\nexora-windows-{#AppArch}.exe"; DestDir: "{app}"; DestName: "Nexora.exe"; Flags: ignoreversion
Source: "..\dist\MicrosoftEdgeWebView2Setup.exe"; Flags: dontcopy

[Icons]
Name: "{group}\Nexora"; Filename: "{app}\Nexora.exe"
Name: "{group}\Uninstall Nexora"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\Nexora.exe"; Description: "Open Nexora"; Flags: nowait postinstall skipifsilent unchecked

[Code]
function WebView2Installed: Boolean;
var
  Version: String;
  Key: String;
begin
  Key := 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  Result := False;
  if RegQueryStringValue(HKLM32, Key, 'pv', Version) then
    Result := (Version <> '') and (Version <> '0.0.0.0');
  if not Result and RegQueryStringValue(HKCU, Key, 'pv', Version) then
    Result := (Version <> '') and (Version <> '0.0.0.0');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ExitCode: Integer;
begin
  Result := '';
  if WebView2Installed then
    Exit;
  if MsgBox('Nexora needs Microsoft Edge WebView2 Runtime. Install it now? An internet connection is required.',
    mbConfirmation, MB_YESNO) <> IDYES then
  begin
    Result := 'Install WebView2 Runtime and run Setup again.';
    Exit;
  end;
  ExtractTemporaryFile('MicrosoftEdgeWebView2Setup.exe');
  if not Exec(ExpandConstant('{tmp}\MicrosoftEdgeWebView2Setup.exe'), '/silent /install',
    '', SW_SHOW, ewWaitUntilTerminated, ExitCode) then
    Result := 'Could not start the WebView2 installer.'
  else if not WebView2Installed then
    Result := 'WebView2 Runtime could not be installed. Check your connection and try again.';
end;
