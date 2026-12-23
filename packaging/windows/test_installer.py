#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:33:59.066507
Revised: 2026/12/23 18:23:15.538063

Try the Windows installer as a person would, silently: into a folder that holds their own files, over itself, and into
a new folder with the desktop shortcut. It checks the program, its record among the installed apps, both shortcuts and
`kartres --version`, then uninstalls and fails if anything of the app is left or anything of theirs is gone.

It refuses to run beside a real installation, and deletes only its own folder under target/.

Usage: python packaging/windows/test_installer.py [setup.exe]   (default: the workspace version's, in dist/)
"""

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
INSTALLED = {"kartres.exe", "unins000.dat", "unins000.exe"}


def powershell(script: str) -> str:
    """What a line of PowerShell prints."""
    command = ["powershell", "-NoProfile", "-Command", script]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip()


def shortcuts() -> list[Path]:
    """Where the shortcuts go, as Windows resolves the folders (the desktop may be in OneDrive)."""
    folders = (powershell(f"[Environment]::GetFolderPath('{name}')") for name in ("Programs", "DesktopDirectory"))
    return [Path(folder) / "Kartres.lnk" for folder in folders]


def target_of(link: Path) -> Path:
    """The program a shortcut opens."""
    quoted = str(link).replace("'", "''")
    return Path(powershell(f"(New-Object -ComObject WScript.Shell).CreateShortcut('{quoted}').TargetPath"))


def record() -> dict[str, str] | None:
    """What the list of installed apps says of Kartres."""
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RECORD) as key:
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


def install(setup: Path, folder: Path) -> None:
    """Install silently into `folder`, with the desktop shortcut."""
    subprocess.run([str(setup), *SILENT, f"/DIR={folder}", "/TASKS=desktopicon"], check=True)


def uninstall(folder: Path) -> None:
    """Uninstall, and check that all of the app is gone."""
    subprocess.run([str(folder / "unins000.exe"), *SILENT], check=True)
    wait_until(lambda: record() is None and not any((folder / name).exists() for name in INSTALLED))
    left = [str(path) for path in [*(folder / name for name in INSTALLED), *shortcuts()] if path.exists()]
    need(not left, f"the uninstaller left {left}")
    need(record() is None, "the uninstaller left the record among the installed apps")


def check_installed(folder: Path, version: str) -> None:
    """The program, its record, its shortcuts and what it says of itself."""
    found = {path.relative_to(folder).as_posix() for path in folder.rglob("*")}
    need(found == INSTALLED, f"the folder holds {sorted(found)}")
    need(record() is not None, "no record among the installed apps")
    values = record() or {}
    need((values["DisplayName"], values["DisplayVersion"]) == ("Kartres", version), f"the record says {values}")
    program = folder / "kartres.exe"
    for link in shortcuts():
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
    for step in (lambda: install(setup, folder), lambda: install(setup, folder), lambda: uninstall(folder)):
        step()
        need(all(path.is_file() for path in theirs), "files of theirs were deleted")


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
    real = [str(link) for link in shortcuts() if link.exists()]
    need(record() is None and not real, f"Kartres is installed here; not testing beside it {real}")
    folder = SCRATCH / "Kartres"
    try:
        check_their_files_stay(setup)
        for _ in range(2):  # new, then over itself
            install(setup, folder)
            check_installed(folder, version)
        uninstall(folder)
    finally:
        clean_up(SCRATCH)
    print("the installer works")


if __name__ == "__main__":
    main()
