#ifndef AppVersion
  #define AppVersion "0.4.3"
#endif
#define LLVMVersion "23.1.7"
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
Name: "llvm"; Description: "Install LLVM {#LLVMVersion} for native builds (about 640 MB download)"; GroupDescription: "Build tools and integrations:"; Flags: checkedonce; Check: not IsLLVMAvailable
Name: "vscode"; Description: "Install Gold support in Visual Studio Code"; GroupDescription: "Build tools and integrations:"; Flags: unchecked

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
  LLVMDownloadUrl = 'https://github.com/llvm/llvm-project/releases/download/llvmorg-23.1.7/LLVM-23.1.7-win64.msi';
  LLVMInstallerSha256 = 'cd0b22824b56c238f1049d87d62e849469b1cc8e8101b594e1d96d66d12ddbac';

var
  DownloadPage: TDownloadWizardPage;

procedure InitializeWizard;
begin
  DownloadPage := CreateDownloadPage(
    'Downloading LLVM',
    'Gold uses Clang from LLVM to build native programs. The installer is about 640 MB.',
    nil);
  DownloadPage.ShowBaseNameInsteadOfUrl := True;
end;

function IsLLVMAvailable: Boolean;
var
  ClangPath: string;
  ExitCode: Integer;
begin
  ClangPath := GetEnv('MELT_CLANG');
  Result := (ClangPath <> '') and FileExists(ClangPath);
  if Result then
    exit;

  Result := FileExists(ExpandConstant('{autopf64}\LLVM\bin\clang.exe')) or
    FileExists(ExpandConstant('{pf32}\LLVM\bin\clang.exe')) or
    FileExists(ExpandConstant('{localappdata}\Programs\LLVM\bin\clang.exe'));
  if Result then
    exit;

  Result := Exec(ExpandConstant('{sys}\where.exe'), 'clang.exe', '', SW_HIDE,
    ewWaitUntilTerminated, ExitCode) and (ExitCode = 0);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  ErrorText: string;
begin
  Result := True;
  if (CurPageID = wpReady) and WizardIsTaskSelected('llvm') and
    not IsLLVMAvailable then
  begin
    DownloadPage.Clear;
    DownloadPage.Add(LLVMDownloadUrl, 'LLVM-{#LLVMVersion}-win64.msi', LLVMInstallerSha256);
    DownloadPage.Show;
    try
      try
        DownloadPage.Download;
        Result := True;
      except
        if DownloadPage.AbortedByUser then
          ErrorText := 'LLVM download canceled.'
        else
          ErrorText := Format('%s: %s', [DownloadPage.LastBaseNameOrUrl, GetExceptionMessage]);
        SuppressibleMsgBox(ErrorText, mbCriticalError, MB_OK, IDOK);
        Result := False;
      end;
    finally
      DownloadPage.Hide;
    end;
  end;
end;

procedure InstallLLVM;
var
  MsiPath: string;
  ErrorCode: Integer;
begin
  if not WizardIsTaskSelected('llvm') or IsLLVMAvailable then
    exit;

  MsiPath := ExpandConstant('{tmp}\LLVM-{#LLVMVersion}-win64.msi');
  if not ShellExec('runas', ExpandConstant('{sys}\msiexec.exe'),
    '/i "' + MsiPath + '" /norestart', '', SW_SHOWNORMAL, ewWaitUntilTerminated, ErrorCode) then
    SuppressibleMsgBox(
      'LLVM was not installed. GoldMelt is installed, but native builds need Clang. ' +
      'Run this setup again and select the LLVM build tools task. ' + SysErrorMessage(ErrorCode),
      mbError, MB_OK, IDOK)
  else if not IsLLVMAvailable then
    SuppressibleMsgBox(
      'GoldMelt is installed, but LLVM was not detected after its installer closed. ' +
      'Native builds need Clang; you can rerun this setup or install LLVM manually.',
      mbError, MB_OK, IDOK);
end;

procedure AddInstallDirectoryToUserPath;
var
  ExistingPath, NewPath, InstallDirectory, Remaining, Entry: string;
  StartPosition, SeparatorPosition: Integer;
begin
  InstallDirectory := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, UserEnvironmentKey, 'Path', ExistingPath) then
    ExistingPath := '';
  NewPath := InstallDirectory;
  StartPosition := 1;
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
    if (Trim(Entry) <> '') and (Lowercase(Trim(Entry)) <> Lowercase(InstallDirectory)) then
      NewPath := NewPath + ';' + Entry;
  end;
  RegWriteExpandStringValue(HKCU, UserEnvironmentKey, 'Path', NewPath);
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
  begin
    AddInstallDirectoryToUserPath;
    InstallLLVM;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemoveInstallDirectoryFromUserPath;
end;
