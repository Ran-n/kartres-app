#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:46:20.306671
Revised: 2026/12/23 18:23:18.720070

Update the real Windows app to a newer version, as a person would, from a release served on this computer.

It builds the app twice in debug (as it is, and as 9.9.9), since only a debug build takes a test key and another place
to ask. Then, for a portable copy and for an installed one: the app starts, finds 9.9.9 by itself within a minute and a
bit, is told to update, closes, and the new version starts and says so. First, the same file signed by a stranger is
refused and the program stays as it was. No window is shown, and nothing outside target/update-test is touched but the
installer's record, which is taken away again; it refuses to run where Kartres is installed.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/update.py [--built]
(--built: use the last run's two builds)
"""

import functools
import http.server
import json
import os
import shutil
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path += [str(ROOT / "packaging"), str(ROOT / "packaging" / "windows")]
from appended_assets import append
from build import find_iscc, pack
from release_files import version, write_checksum
from test_installer import clean_up, record, uninstall, wait_until

APP = ROOT / "crates" / "app" / "kartres"
BUILT = ROOT / "target" / "dx" / "kartres" / "debug" / "windows" / "app"
SCRATCH = ROOT / "target" / "update-test"
NEWER = "9.9.9"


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


def sign_tool(*arguments: str) -> str:
    """`kartres-sign`, built as the newer version so that it takes its files."""
    command = ["cargo", "run", "--quiet", "--package", "kartres-sign", "--", *arguments]
    env = os.environ | {"KARTRES_TEST_VERSION": NEWER}
    return subprocess.run(command, cwd=ROOT, check=True, env=env, capture_output=True, text=True).stdout


def new_key(name: str) -> str:
    """A key for this run; gives its public half."""
    secret = SCRATCH / f"{name}.key"
    secret.unlink(missing_ok=True)
    return sign_tool("keygen", str(secret)).splitlines()[1]


class Quiet(http.server.SimpleHTTPRequestHandler):
    """Serves the release without a line per request."""

    def log_message(self, *_args: object) -> None:
        """Say nothing."""


class Forge:
    """The newer version's release, served as GitHub and GitLab describe one."""

    def __init__(self) -> None:
        """Put the newer portable program and installer up, each with its checksum."""
        self.folder = SCRATCH / "forge"
        self.folder.mkdir()
        names = [f"kartres-{NEWER}-windows-x86_64-{form}.exe" for form in ("portable", "setup")]
        self.files = [self.folder / name for name in names]
        shutil.copyfile(SCRATCH / f"{NEWER}.exe", self.files[0])
        pack(find_iscc(), self.files[0], (NEWER, self.files[1]))
        for file in self.files:
            write_checksum(file)
        handler = functools.partial(Quiet, directory=str(self.folder))
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.address = f"http://127.0.0.1:{self.server.server_port}"
        self.describe()

    def describe(self) -> None:
        """What the two forges answer."""
        names = [file.name + ending for file in self.files for ending in ("", ".b3", ".minisig")]
        links = [{"name": name, "browser_download_url": f"{self.address}/{name}"} for name in names]
        github = {"tag_name": f"v{NEWER}", "html_url": f"{self.address}/page", "assets": links}
        (self.folder / "github").write_text(json.dumps(github), encoding="utf-8")
        assets = {"links": [{"name": name, "url": f"{self.address}/{name}"} for name in names]}
        gitlab = {"tag_name": f"v{NEWER}", "_links": {"self": f"{self.address}/page"}, "assets": assets}
        (self.folder / "gitlab").write_text(json.dumps(gitlab), encoding="utf-8")

    def sign(self, key: str) -> None:
        """Sign both files with one of this run's keys."""
        for file in self.files:
            file.with_name(file.name + ".minisig").unlink(missing_ok=True)
        sign_tool("sign", str(SCRATCH / f"{key}.key"), *map(str, self.files))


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
            "KARTRES_UPDATE_SOURCES": f"{forge.address}/github|{forge.address}/gitlab",
            "KARTRES_UPDATE_KEY": key,
            "KARTRES_SERVER": "http://127.0.0.1:9",
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={self.port}",
        }

    def start(self) -> None:
        """Start it."""
        subprocess.Popen([str(self.program)], env=self.env)

    def says(self) -> str:
        """The version of the program on the disk."""
        command = [str(self.program), "--version"]
        return subprocess.run(command, capture_output=True, text=True, check=True, timeout=30).stdout.strip()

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
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(f"Kartres {NEWER}", timeout=100_000)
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
    expect(news).to_contain_text(NEWER, timeout=100_000)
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
    subprocess.run([str(setup), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", f"/DIR={folder}"], check=True)
    return folder


def main() -> None:
    """Build, then update each kind of copy."""
    if record() is not None:
        raise SystemExit("Kartres is installed here; not testing beside it")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    for left in SCRATCH.iterdir():
        if left.is_dir():
            shutil.rmtree(left)
    if "--built" not in sys.argv[1:]:
        build(NEWER)
        build(version())
    key, forge, copies = new_key("release"), Forge(), []
    new_key("stranger")
    try:
        with sync_playwright() as playwright:
            forge.sign("stranger")
            copies.append(Copy(place_portable("refused"), forge, key))
            check_refusal(playwright, copies[-1])
            forge.sign("release")
            copies.append(Copy(place_portable("portable"), forge, key))
            check_update(playwright, copies[-1], "portable")
            copies.append(Copy(install(), forge, key))
            check_update(playwright, copies[-1], "installed")
        said = (record() or {}).get("DisplayVersion")
        if said != NEWER:
            raise SystemExit(f"the installed apps list says {said}")
        uninstall(copies[-1].program.parent)
    finally:
        for copy in copies:
            copy.stop()
        forge.server.shutdown()
        clean_up(SCRATCH / "installed")
    print("both kinds of copy update themselves, and a stranger's file is refused")


if __name__ == "__main__":
    main()
