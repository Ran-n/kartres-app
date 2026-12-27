#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:46:20.306671
Revised: 2026/12/27 11:41:56.111518

Update the real Windows app to a newer version, as a person would, from a release served on this computer.

It builds the app twice in debug (as it is, and as 9.9.9), since only a debug build takes a test key and another place
to ask. Then, for a portable copy and for an installed one: the app starts, finds 9.9.9 by itself within seconds,
however recent its last check was, is told to update, closes, and the new version starts and says so. First, the same
file signed by a stranger is refused and the program stays as it was. No window is shown, and nothing outside
target/update-test is touched but the installer's record, which is taken away again; it refuses to run where Kartres is
installed.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/update.py [--built]
(--built: use the last run's two builds)
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path += [str(ROOT / "packaging"), str(ROOT / "packaging" / "windows"), str(ROOT / "tests")]
from appended_assets import append
from build import find_iscc, pack
from forge import NEWER, Forge, new_key
from release_files import version
from test_installer import clean_up, record, uninstall, wait_until

APP = ROOT / "crates" / "app" / "kartres"
BUILT = ROOT / "target" / "dx" / "kartres" / "debug" / "windows" / "app"
SCRATCH = ROOT / "target" / "update-test"
OFFERED_MS = 300_000  # a start took two minutes on a busy computer
AT_ONCE_S = 40  # from a check made just before the start to the offer, once the window is there


def free_port() -> int:
    """A port nothing listens on."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def build(of: str) -> None:
    """The app in debug as version `of`, one file with its assets inside."""
    env = os.environ | ({} if of == version() else {"KARTRES_TEST_VERSION": of})
    shutil.rmtree(BUILT, ignore_errors=True)
    subprocess.run(["dx", "build", "--platform", "desktop"], cwd=APP, check=True, env=env)
    program = SCRATCH / f"{of}.exe"
    shutil.copyfile(BUILT / "kartres.exe", program)
    append(program, BUILT / "assets")


def newer_release() -> Forge:
    """The newer version's portable program and installer, on a forge."""
    folder = SCRATCH / "forge"
    folder.mkdir()
    portable, setup = (folder / f"kartres-{NEWER}-windows-x86_64-{form}.exe" for form in ("portable", "setup"))
    shutil.copyfile(SCRATCH / f"{NEWER}.exe", portable)
    pack(find_iscc(), portable, (NEWER, setup))
    return Forge([portable, setup])


class Copy:
    """One copy of the app, with its own data, seen through its web view's debug port."""

    def __init__(self, folder: Path, forge: Forge, key: str) -> None:
        """Say where it is, whom it asks and which key it trusts."""
        self.program, self.port = folder / "kartres.exe", free_port()
        self.data = SCRATCH / f"data-{folder.name}"
        self.env = os.environ | {
            "KARTRES_HIDDEN_WINDOW": "1",
            "KARTRES_DATA_DIR": str(self.data),
            "KARTRES_UPDATE_DIR": str(self.data / "downloads"),
            "KARTRES_RELEASE_TARGET": "windows-x86_64",
            "KARTRES_UPDATE_SOURCES": forge.sources,
            "KARTRES_UPDATE_KEY": key,
            "KARTRES_SERVER": "http://127.0.0.1:9",
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={self.port}",
        }

    def start(self) -> None:
        """Start it."""
        subprocess.Popen([str(self.program)], env=self.env)

    def says(self) -> str:
        """The version of the program on the disk; empty between the old file leaving and the new one coming."""
        command = [str(self.program), "--version"]
        try:
            return subprocess.run(command, capture_output=True, text=True, check=True, timeout=30).stdout.strip()
        except OSError:
            return ""

    def running(self) -> bool:
        """Whether a copy runs from this folder."""
        script = f"(Get-Process kartres -EA SilentlyContinue | ? Path -eq '{self.program}' | Measure-Object).Count"
        command = ["powershell", "-NoProfile", "-Command", script]
        return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip() != "0"

    def stop(self) -> None:
        """End it, and wait until it has."""
        script = f"Get-Process kartres -EA SilentlyContinue | ? Path -eq '{self.program}' | Stop-Process -Force"
        subprocess.run(["powershell", "-NoProfile", "-Command", script], check=False)
        wait_until(lambda: not self.running())


def window_of(playwright: object, copy: Copy) -> Page:
    """The app's page, once its web view answers."""
    deadline = time.monotonic() + 60
    while True:
        try:
            browser = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{copy.port}")
            return browser.contexts[0].pages[0]
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(0.5)


def check_update(playwright: object, copy: Copy, picture: str) -> None:
    """The copy finds the newer version by itself, updates when told, and starts again as it."""
    copy.data.mkdir(parents=True, exist_ok=True)
    (copy.data / "updates.json").write_text(
        json.dumps({"checked_at": int(time.time()), "automatic": False, "skipped": NEWER})
    )
    copy.start()
    page = window_of(playwright, copy)
    opened = time.monotonic()
    news = page.locator(".news")
    expect(news).to_contain_text(f"Kartres {NEWER}", timeout=OFFERED_MS)
    if (took := time.monotonic() - opened) > AT_ONCE_S:
        raise SystemExit(f"the offer came {took:.0f} s after the window")
    # Settings can't be reached before signing in: the message comes whatever was chosen there, and can't be passed over
    expect(news.locator(".pair button")).to_have_count(1)
    page.screenshot(path=str(SCRATCH / f"{picture}-offered.png"))
    news.get_by_role("button").first.click()
    wait_until(lambda: copy.says() == f"Kartres {NEWER}")
    time.sleep(3)  # the old copy's web view lets go of the port
    page = window_of(playwright, copy)
    expect(page.locator(".news")).to_contain_text(NEWER, timeout=30_000)
    page.screenshot(path=str(SCRATCH / f"{picture}-updated.png"))
    copy.stop()


def check_refusal(playwright: object, copy: Copy) -> None:
    """A stranger's signature is refused, and the program stays as it was."""
    before = copy.program.read_bytes()
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(NEWER, timeout=OFFERED_MS)
    news.get_by_role("button").first.click()
    expect(news.locator(".pair button")).to_have_count(2, timeout=60_000)
    page.screenshot(path=str(SCRATCH / "refused.png"))
    copy.stop()
    if copy.program.read_bytes() != before:
        raise SystemExit("a file signed by a stranger replaced the program")


def place_portable(name: str) -> Path:
    """A folder with the program as it is now, as a person keeps a portable one."""
    folder = SCRATCH / name
    folder.mkdir()
    shutil.copyfile(SCRATCH / f"{version()}.exe", folder / "kartres.exe")
    return folder


def install() -> Path:
    """The program as it is now, put in place by its installer."""
    folder, setup = SCRATCH / "installed", SCRATCH / "setup.exe"
    pack(find_iscc(), SCRATCH / f"{version()}.exe", (version(), setup))
    silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER"]
    subprocess.run([str(setup), *silent, f"/DIR={folder}"], check=True)
    return folder


def prepare() -> None:
    """Empty the scratch folder's own folders and build both versions, unless `--built` says they are."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    for left in SCRATCH.iterdir():
        if left.is_dir():
            shutil.rmtree(left)
    if "--built" not in sys.argv[1:]:
        build(NEWER)
        build(version())


def check_listed() -> None:
    """The installed apps list says the newer version."""
    if (said := (record() or {}).get("DisplayVersion")) != NEWER:
        raise SystemExit(f"the installed apps list says {said}")


def main() -> None:
    """Build, then update each kind of copy."""
    if record() is not None:
        raise SystemExit("Kartres is installed here; not testing beside it")
    prepare()
    ours, stranger = SCRATCH / "release.key", SCRATCH / "stranger.key"
    key, forge, copies = new_key(ours), newer_release(), []
    new_key(stranger)
    try:
        with sync_playwright() as playwright:
            forge.sign(stranger)
            copies.append(Copy(place_portable("refused"), forge, key))
            check_refusal(playwright, copies[-1])
            forge.sign(ours)
            copies.append(Copy(place_portable("portable"), forge, key))
            check_update(playwright, copies[-1], "portable")
            copies.append(Copy(install(), forge, key))
            check_update(playwright, copies[-1], "installed")
        check_listed()
        uninstall(copies[-1].program.parent)
    finally:
        for copy in copies:
            copy.stop()
        forge.server.shutdown()
        clean_up(SCRATCH / "installed")
    print("both kinds of copy update themselves, and a stranger's file is refused")


if __name__ == "__main__":
    main()
