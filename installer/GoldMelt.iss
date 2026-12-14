#ifndef AppVersion
  #define AppVersion "0.4.0"
#endif
#ifndef StageDir
  #define StageDir "dist"
#endif

[Setup]
AppId={{C53F5FC5-96CA-4AAC-BFAB-A98A74B4A078}
AppName=Gold and Melt
AppVersion={#AppVersion}
AppPublisher=GoldMelt
AppPublisherURL=https://github.com/shanbase/GoldMelt
AppSupportURL=https://github.com/shanbase/GoldMelt/issues
AppUpdatesURL=https://github.com/shanbase/GoldMelt/releases
DefaultDirName={localappdata}\Programs\GoldMelt
DefaultGroupName=Gold and Melt
UninstallDisplayName=Gold and Melt {#AppVersion}
UninstallDisplayIcon={app}\melt.exe
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#StageDir}
OutputBaseFilename=GoldMelt-Setup-{#AppVersion}-x64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
CloseApplications=force
RestartApplications=no

[Tasks]
Name: "vscode"; Description: "Install Gold support in Visual Studio Code"; GroupDescription: "Optional integrations:"; Flags: unchecked

[Files]
Source: "{#StageDir}\melt.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\forge.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\gold-language-{#AppVersion}.vsix"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\GoldMelt releases"; Filename: "https://github.com/shanbase/GoldMelt/releases"

[Run]
Filename: "{cmd}"; Parameters: "/C code --install-extension ""{app}\gold-language-{#AppVersion}.vsix"" --force"; Description: "Install the Gold extension in Visual Studio Code"; Flags: runhidden waituntilterminated postinstall skipifsilent; Tasks: vscode; Check: IsVSCodeCliAvailable

[Code]
const
  UserEnvironmentKey = 'Environment';

procedure AddInstallDirectoryToUserPath;
var
  ExistingPath, InstallDirectory: string;
begin
  InstallDirectory := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, UserEnvironmentKey, 'Path', ExistingPath) then
    ExistingPath := '';
  if Pos(';' + Lowercase(InstallDirectory) + ';', ';' + Lowercase(ExistingPath) + ';') = 0 then
  begin
    if (ExistingPath <> '') and (ExistingPath[Length(ExistingPath)] <> ';') then
      ExistingPath := ExistingPath + ';';
    ExistingPath := ExistingPath + InstallDirectory;
    RegWriteExpandStringValue(HKCU, UserEnvironmentKey, 'Path', ExistingPath);
  end;
end;

procedure RemoveInstallDirectoryFromUserPath;
var
  ExistingPath, NewPath, InstallDirectory, Remaining, Entry: string;
  StartPosition, SeparatorPosition: Integer;
begin
  InstallDirectory := Lowercase(ExpandConstant('{app}'));
  if not RegQueryStringValue(HKCU, UserEnvironmentKey, 'Path', ExistingPath) then
    exit;
  StartPosition := 1;
  NewPath := '';
  while StartPosition <= Length(ExistingPath) do
  begin
    Remaining := Copy(ExistingPath, StartPosition, Length(ExistingPath) - StartPosition + 1);
    SeparatorPosition := Pos(';', Remaining);
    if SeparatorPosition > 0 then
    begin
      Entry := Copy(Remaining, 1, SeparatorPosition - 1);
      StartPosition := StartPosition + SeparatorPosition;
    end
    else
    begin
      Entry := Remaining;
      StartPosition := Length(ExistingPath) + 1;
    end;
    if Lowercase(Trim(Entry)) <> InstallDirectory then
    begin
      if NewPath <> '' then
        NewPath := NewPath + ';';
      NewPath := NewPath + Entry;
    end;
  end;
  if NewPath = '' then
    RegDeleteValue(HKCU, UserEnvironmentKey, 'Path')
  else
    RegWriteExpandStringValue(HKCU, UserEnvironmentKey, 'Path', NewPath);
end;

function IsVSCodeCliAvailable: Boolean;
var
  ResultCode: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\where.exe'), 'code', '', SW_HIDE,
    ewWaitUntilTerminated, ResultCode) and (ResultCode = 0);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    AddInstallDirectoryToUserPath;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemoveInstallDirectoryFromUserPath;
end;
