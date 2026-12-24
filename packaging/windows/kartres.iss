; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/02 09:11:29.644537
;+ Revised: 	2026/12/24 23:01:49.549378
; ------------------------------------------------------------------------------

; Kartres's installer: for all users, into Program Files with administrator rights. The dialog, or /CURRENTUSER, installs
; for this user alone instead, into %LOCALAPPDATA%\Programs\Kartres. An update keeps the kind the copy has.
; Built by build.py, which passes every define below.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\kartres.exe
#endif
#ifndef OutputDir
  #error OutputDir must be passed: /DOutputDir=folder
#endif
#ifndef OutputName
  #error OutputName must be passed: /DOutputName=<asset name without .exe>
#endif
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; Must equal RUNNING_MUTEX in crates/platform/desktop/src/running_mark.rs; the mutex checked is
; this name, a colon and the install folder (folder_mutex_name there).
#define RunningMutex "kartres-running"
#define AppDisplayName "Kartres"

[Setup]
; Never change: a newer installer upgrades in place, and the app updates this record
; (crates/platform/updater/src/registration.rs checks the two agree). Inno reads "{{" as one "{".
AppId={{003CFBA9-0DCC-4A64-A1FB-31FDDC8E40A3}
AppName={#AppDisplayName}
AppVersion={#AppVersion}
; The plain name: "Kartres version X" would go stale after an in-app update.
AppVerName={#AppDisplayName}
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/kartres-app
AppSupportURL=https://github.com/Ran-n/kartres-app/issues
AppUpdatesURL=https://github.com/Ran-n/kartres-app/releases
; {autopf} is Program Files for all users, %LOCALAPPDATA%\Programs for one.
DefaultDirName={autopf}\{#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=auto
; "dialog" has to stay: without it Setup ignores UsePreviousPrivileges, which keeps an existing copy of its own kind and in
; its folder. A copy for one user (all of them, up to 0.2.0) would then become a second one, for all users.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\icons\kartres.ico
UninstallDisplayIcon={app}\kartres.exe
UninstallDisplayName={#AppDisplayName}
LicenseFile={#LicenseFile}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup closes a running copy itself (Restart Manager, forced: the window of a running copy is
; not always one Restart Manager asks). RestartApplications=no: Setup never starts the app except
; the [Run] entry below and, for an update, the reopening in [Code].
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "galician"; MessagesFile: "Galician.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
; off by default: the desktop shortcut is opt-in
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable release, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "kartres.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppDisplayName}"; Filename: "{app}\kartres.exe"
Name: "{autodesktop}\{#AppDisplayName}"; Filename: "{app}\kartres.exe"; Tasks: desktopicon

[Run]
; A normal install offers to open the app at the end; a silent one never does.
Filename: "{app}\kartres.exe"; Description: "{cm:LaunchProgram,Kartres}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; What an in-app update set aside, or left from an interrupted one (crates/platform/desktop/src/swap.rs): the old program until the next restart, a staged copy, and the write probe.
Type: files; Name: "{app}\kartres.exe.old"
Type: files; Name: "{app}\kartres.exe.new"
Type: files; Name: "{app}\kartres.exe.probe"
; The log of an update for all users (ALL_USERS_LOG in crates/platform/updater/src/install/setup.rs).
Type: files; Name: "{app}\kartres-setup.log"

; Uninstalling removes only what was installed. The training and the settings stay in %APPDATA%\Breren\kartres.

[CustomMessages]
english.StillRunning=Kartres is running. Close it, then click OK to go on, or Cancel to stop.
galician.StillRunning=Kartres está aberto. Pécheo e prema Aceptar para seguir, ou Cancelar para parar.
spanish.StillRunning=Kartres está abierto. Ciérrelo y pulse Aceptar para seguir, o Cancelar para parar.
portuguese.StillRunning=O Kartres está aberto. Feche-o e clique em OK para continuar, ou em Cancelar para parar.
french.StillRunning=Kartres est ouvert. Fermez-le, puis cliquez sur OK pour continuer ou sur Annuler pour arrêter.
german.StillRunning=Kartres läuft noch. Schließen Sie es und klicken Sie auf OK, um fortzufahren, oder auf Abbrechen.
english.Newer=Kartres %1 is installed, and this is the older %2. The older one may not read everything the newer one saved. Install it anyway?
galician.Newer=Kartres %1 está instalado e este é o %2, máis antigo. Pode que non saiba ler todo o que gardou o máis novo. Quere instalalo igualmente?
spanish.Newer=Kartres %1 está instalado y este es el %2, más antiguo. Puede que no sepa leer todo lo que guardó el más nuevo. ¿Quiere instalarlo de todos modos?
portuguese.Newer=O Kartres %1 está instalado e este é o %2, mais antigo. Pode não saber ler tudo o que o mais recente guardou. Quer instalá-lo mesmo assim?
french.Newer=Kartres %1 est installé et celui-ci est le %2, plus ancien. Il ne saura peut-être pas lire tout ce que le plus récent a enregistré. L’installer quand même ?
german.Newer=Kartres %1 ist installiert, und dies ist die ältere Version %2. Sie kann vielleicht nicht alles lesen, was die neuere gespeichert hat. Trotzdem installieren?

[Code]
// An older version over a newer one is asked about first; a silent install goes on.
function InitializeSetup(): Boolean;
var
  Installed: String;
  Theirs, Ours: Int64;
begin
  Result := True;
  if not RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{003CFBA9-0DCC-4A64-A1FB-31FDDC8E40A3}_is1', 'DisplayVersion', Installed) then
    Exit;
  if StrToVersion(Installed, Theirs) and StrToVersion('{#NumericVersion}', Ours) and (ComparePackedVersion(Theirs, Ours) > 0) then
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('Newer'), [Installed, '{#AppVersion}']), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDYES) = IDYES;
end;

// The running mark of a copy in this folder, as the app names it (folder_mutex_name in
// crates/platform/desktop/src/running_mark.rs): a copy running anywhere else doesn't count.
function RunningName(const Folder: String): String;
var
  Path: String;
begin
  Path := Lowercase(Folder);
  StringChangeEx(Path, '\', '/', True);
  // CheckForMutexes takes a comma-separated list.
  StringChangeEx(Path, ',', ';', True);
  while (Length(Path) > 0) and (Path[Length(Path)] = '/') do
    Delete(Path, Length(Path), 1);
  Result := '{#RunningMutex}:' + Path;
end;

// Whether the app's shortcut in Folder (the Start menu's or the desktop's) is spelled as the
// current name. Windows keeps the spelling of a file written over, so Setup renames it.
procedure MatchShortcutName(const Folder: String);
var
  Found: TFindRec;
  OldName: String;
begin
  if not FindFirst(AddBackslash(Folder) + '{#AppDisplayName}.lnk', Found) then
    Exit;
  OldName := Found.Name;
  FindClose(Found);
  // Pascal Script compares strings with case.
  if (OldName <> '{#AppDisplayName}.lnk') and
    not RenameFile(AddBackslash(Folder) + OldName, AddBackslash(Folder) + '{#AppDisplayName}.lnk') then
    Log('A shortcut''s name could not be corrected: ' + OldName);
end;

// The app's own update runs Setup with these (crates/platform/updater/src/install/setup.rs): /WAITQUIT=<seconds>
// waits for the closing copy to end, and /DIR is the folder the installed copy is in. For one user, /PENDING=<note>
// names the note to delete when Setup finishes. For all users, /REOPEN=<COMPUTER\name> says whose app it is instead:
// Setup is an administrator's then, and writes or deletes nothing in a folder of the person's, which any program of
// theirs can turn into a link to somewhere else. A reinstall passes none of them.
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// Setup closes a running copy itself (CloseApplications), but a copy closing to update is waited for:
// it ends on its own and keeps its last settings. Past the wait, Setup stops before changing anything.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
  Name: String;
begin
  Result := '';
  Name := RunningName(ExpandConstant('{app}'));
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and CheckForMutexes(Name) do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  if (Seconds > 0) and CheckForMutexes(Name) then
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Note: String;
begin
  if CurStep = ssPostInstall then
  begin
    MatchShortcutName(ExpandConstant('{autoprograms}'));
    MatchShortcutName(ExpandConstant('{autodesktop}'));
  end
  else if CurStep = ssDone then
  begin
    // The note goes only when the install finished: a failed or stopped update leaves it for the app.
    Note := SwitchValue('PENDING');
    if not IsAdminInstallMode and (Note <> '') and FileExists(Note) and not DeleteFile(Note) then
      Log('The update''s note could not be deleted: ' + Note);
  end;
end;

// After the app's own update, finished or not, the app comes back on its own, as a window. Nothing reopens after a plain install or reinstall. A copy still running (Setup stopped before
// it closed) is left alone: this program has no single-instance lock, so a second copy would show twice.
// As an administrator Setup may run as another account, whose password was given: the app would open as theirs.
function MayReopen(): Boolean;
begin
  if IsAdminInstallMode then
    Result := CompareText(SwitchValue('REOPEN'), GetEnv('USERDOMAIN') + '\' + GetEnv('USERNAME')) = 0
  else
    Result := SwitchValue('PENDING') <> '';
end;

procedure DeinitializeSetup();
var
  Folder, ProgramPath: String;
  Code: Integer;
  Started: Boolean;
begin
  if not MayReopen() then
    Exit;
  Folder := SwitchValue('DIR');
  if Folder = '' then
  begin
    Log('The app could not be reopened: no install folder was given.');
    Exit;
  end;
  if CheckForMutexes(RunningName(Folder)) then
  begin
    Log('The app is still running, so it is not reopened.');
    Exit;
  end;
  ProgramPath := AddBackslash(Folder) + 'kartres.exe';
  if not FileExists(ProgramPath) then
  begin
    Log('The app could not be reopened: ' + ProgramPath + ' is missing.');
    Exit;
  end;
  // A setup for all users runs as an administrator, which the app must not: Explorer starts it as the person. Explorer
  // doesn't pass this setup's environment on, which the update test needs, so a setup for one user starts it itself.
  if IsAdminInstallMode then
    Started := Exec(ExpandConstant('{win}\explorer.exe'), '"' + ProgramPath + '"', '', SW_SHOWNORMAL, ewNoWait, Code)
  else
    Started := Exec(ProgramPath, '', '', SW_SHOWNORMAL, ewNoWait, Code);
  if not Started then
    Log('The app could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and Restart Manager only helps Setup: ask the user to quit
// first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
var
  Name: String;
begin
  Result := True;
  Name := RunningName(ExpandConstant('{app}'));
  while CheckForMutexes(Name) do
  begin
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;
