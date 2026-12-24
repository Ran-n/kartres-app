#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:33:59.066507
Revised: 2026/12/24 23:01:49.641864

Try the Windows installer as a person would, silently: into a folder that holds their own files, over itself, and into
a new folder with the desktop shortcut. It checks the program, its record among the installed apps, both shortcuts and
`kartres --version`, then uninstalls and fails if anything of the app is left or anything of theirs is gone.

Those copies are for this user alone, which only the first run of each says: the next must keep to it. With
administrator rights it then installs as a new person would, for all users, and updates that copy as the app does.

It refuses to run beside a real installation, and deletes only its own folder under target/.

Usage: python packaging/windows/test_installer.py [setup.exe]   (default: the workspace version's, in dist/)
"""

import ctypes
import os
import shutil
import subprocess
import sys
import time
import tomllib
import winreg
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRATCH = ROOT / "target" / "installer-test"
RECORD = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{003CFBA9-0DCC-4A64-A1FB-31FDDC8E40A3}_is1"
SILENT = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
PROGRAMS = Path(os.environ["PROGRAMFILES"]) / "Kartres"
COPIES = f"Get-Process kartres -EA SilentlyContinue | ? Path -like '{PROGRAMS}*'"
ONE_USER, ALL_USERS = winreg.HKEY_CURRENT_USER, winreg.HKEY_LOCAL_MACHINE
INSTALLED = {"kartres.exe", "unins000.dat", "unins000.exe"}
LOG = "kartres-setup.log"  # beside the program after an update for all users


def powershell(script: str) -> str:
    """What a line of PowerShell prints."""
    command = ["powershell", "-NoProfile", "-Command", script]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip()


def shortcuts(whose: int = ONE_USER) -> list[Path]:
    """Where the shortcuts go, as Windows resolves the folders (the desktop may be in OneDrive)."""
    names = ("Programs", "DesktopDirectory") if whose == ONE_USER else ("CommonPrograms", "CommonDesktopDirectory")
    folders = (powershell(f"[Environment]::GetFolderPath('{name}')") for name in names)
    return [Path(folder) / "Kartres.lnk" for folder in folders]


def target_of(link: Path) -> Path:
    """The program a shortcut opens."""
    quoted = str(link).replace("'", "''")
    return Path(powershell(f"(New-Object -ComObject WScript.Shell).CreateShortcut('{quoted}').TargetPath"))


def record(whose: int = ONE_USER) -> dict[str, str] | None:
    """What the list of installed apps says of the copy for this user, or for all."""
    try:
        with winreg.OpenKey(whose, RECORD) as key:
            names = ("DisplayName", "DisplayVersion", "InstallLocation")
            return {name: str(winreg.QueryValueEx(key, name)[0]) for name in names}
    except FileNotFoundError:
        return None


def need(holds: bool, otherwise: str) -> None:
    """Fail with a reason."""
    if not holds:
        raise SystemExit(f"installer test: {otherwise}")


def wait_until(done: Callable[[], bool]) -> None:
    """The uninstaller finishes in a copy of itself, after the one started has ended."""
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline and not done():
        time.sleep(0.5)


def install(setup: Path, folder: Path, *more: str) -> None:
    """Install silently into `folder`, with the desktop shortcut."""
    subprocess.run([str(setup), *SILENT, f"/DIR={folder}", "/TASKS=desktopicon", *more], check=True)


def uninstall(folder: Path, whose: int = ONE_USER) -> None:
    """Uninstall, and check that all of the app is gone."""
    subprocess.run([str(folder / "unins000.exe"), *SILENT], check=True)
    wait_until(lambda: record(whose) is None and not any((folder / name).exists() for name in INSTALLED))
    left = [str(path) for path in [*(folder / name for name in INSTALLED), *shortcuts(whose)] if path.exists()]
    need(not left, f"the uninstaller left {left}")
    need(record(whose) is None, "the uninstaller left the record among the installed apps")


def check_installed(folder: Path, version: str, whose: int = ONE_USER) -> None:
    """The program, its record, its shortcuts and what it says of itself."""
    found = {path.relative_to(folder).as_posix() for path in folder.rglob("*")}
    need(found - {LOG} == INSTALLED, f"the folder holds {sorted(found)}")
    values = record(whose) or {}
    need(bool(values), "no record among the installed apps")
    need((values["DisplayName"], values["DisplayVersion"]) == ("Kartres", version), f"the record says {values}")
    program = folder / "kartres.exe"
    for link in shortcuts(whose):
        need(link.is_file() and target_of(link).resolve() == program.resolve(), f"{link} doesn't open the program")
    said = subprocess.run([str(program), "--version"], capture_output=True, text=True, timeout=30, check=True).stdout
    need(said.strip() == f"Kartres {version}", f"--version said {said!r}")


def check_their_files_stay(setup: Path) -> None:
    """In a folder of the person's own, installing, installing again and uninstalling touch only the app."""
    folder = SCRATCH / "Their folder"
    theirs = [folder / "mine.txt", folder / "sub" / "also mine.txt"]
    for path in theirs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("kept", encoding="utf-8")
    steps = (
        lambda: install(setup, folder, "/CURRENTUSER"),
        lambda: install(setup, folder),
        lambda: uninstall(folder),
    )
    for step in steps:
        step()
        need(all(path.is_file() for path in theirs), "files of theirs were deleted")


def kill_copies() -> None:
    """End the copies that run from Program Files. One may end by itself first, an error to Stop-Process."""
    powershell(f"{COPIES} | Stop-Process -Force -EA SilentlyContinue; exit 0")
    wait_until(lambda: not copies())


def copies() -> int:
    """How many copies run from Program Files."""
    return int(powershell(f"@({COPIES}).Count; exit 0"))


def update_for_all(setup: Path) -> None:
    """Run it as the app does, as another account's administrator and then as this one's."""
    note, me = SCRATCH / "pending.txt", f"{os.environ['USERDOMAIN']}\\{os.environ['USERNAME']}"
    note.parent.mkdir(parents=True, exist_ok=True)
    note.write_text("an update", encoding="utf-8")
    as_the_app = ["/ALLUSERS", f"/LOG={PROGRAMS / LOG}", f"/PENDING={note}", "/WAITQUIT=5"]
    install(setup, PROGRAMS, *as_the_app, "/REOPEN=ANOTHER\\account")
    need(note.exists(), "an administrator's setup deleted a file it was pointed to")
    time.sleep(5)
    need(copies() == 0, "the app opened as another account")
    install(setup, PROGRAMS, *as_the_app, f"/REOPEN={me}")
    need((PROGRAMS / LOG).is_file(), "the update left no log beside the program")
    wait_until(lambda: copies() > 0)
    need(copies() > 0, "the app didn't open again after its update")
    time.sleep(5)
    need(copies() > 0, "the app opened again after its update, and closed by itself")
    kill_copies()


def check_all_users(setup: Path, version: str) -> None:
    """Asked for nothing, it installs for all users, and keeps to that when it updates."""
    try:
        subprocess.run([str(setup), *SILENT, "/TASKS=desktopicon"], check=True)
        check_installed(PROGRAMS, version, ALL_USERS)
        need(record() is None, "a copy for all users wrote this user's record")
        update_for_all(setup)
        check_installed(PROGRAMS, version, ALL_USERS)
        uninstall(PROGRAMS, ALL_USERS)
        need(not (PROGRAMS / LOG).exists(), "the uninstaller left the update's log")
    finally:
        kill_copies()
        if (PROGRAMS / "unins000.exe").is_file():
            subprocess.run([str(PROGRAMS / "unins000.exe"), *SILENT], check=False)
        shutil.rmtree(SCRATCH, ignore_errors=True)


def clean_up(scratch: Path) -> None:
    """Whatever a failed run left installed in `scratch` or under it, and the folder."""
    values = record()
    if values and Path(values["InstallLocation"]).resolve().is_relative_to(scratch.resolve()):
        uninstaller = Path(values["InstallLocation"]) / "unins000.exe"
        if uninstaller.is_file():
            subprocess.run([str(uninstaller), *SILENT], check=False)
            wait_until(lambda: record() is None)
    shutil.rmtree(scratch, ignore_errors=True)


def main() -> None:
    """Try the installer."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    named = ROOT / "dist" / f"kartres-{version}-windows-x86_64-setup.exe"
    setup = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else named
    need(setup.is_file(), f"{setup} is missing: build it first (packaging/windows/build.py)")
    kinds = (ONE_USER, ALL_USERS)
    real = [str(link) for whose in kinds for link in shortcuts(whose) if link.exists()]
    need(not any(map(record, kinds)) and not real, f"Kartres is installed here; not testing beside it {real}")
    folder = SCRATCH / "Kartres"
    try:
        check_their_files_stay(setup)
        for said in (["/CURRENTUSER"], []):  # new, then over itself
            install(setup, folder, *said)
            check_installed(folder, version)
            need(record(ALL_USERS) is None, "a copy for one user became one for all")
        uninstall(folder)
    finally:
        clean_up(SCRATCH)
    is_admin = bool(ctypes.windll.shell32.IsUserAnAdmin())
    if is_admin:
        check_all_users(setup, version)
    print("the installer works" + ("" if is_admin else "; for all users was not tried: it needs administrator rights"))


if __name__ == "__main__":
    main()
