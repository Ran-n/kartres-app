#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 07:49:44.703887
Revised: 2026/12/23 08:00:47.690793

Train a whole session in the real web build, in headless Edge, and check what a person would see.

Usage: uv run --with playwright python -I tests/web/flow.py <built public folder> [--shots DIR]
It checks: no sideways or vertical overflow on a small and a large phone, no errors on the console, the mascot's frame
playing at the end, an open session found again after a reload, the log kept, and every language and theme.
"""

import argparse
import functools
import http.server
import re
import threading
from pathlib import Path

from playwright.sync_api import ConsoleMessage, Page, expect, sync_playwright

SIZES = {"small": (360, 640), "large": (412, 915)}
LANGS = ["Galego", "English", "Español", "Português", "Français", "Deutsch", "Esperanto"]
OVERFLOW = """() => { const s = document.querySelector('.screen'), d = document.documentElement;
  return [d.scrollWidth - d.clientWidth, s.scrollWidth - s.clientWidth, s.scrollHeight - s.clientHeight]; }"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    """Serves the build without a line per request."""

    def log_message(self, *_args: object) -> None:
        """Say nothing."""


def serve(folder: Path) -> tuple[http.server.ThreadingHTTPServer, str]:
    """Serve `folder` on a free port."""
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def speaks(message: ConsoleMessage) -> bool:
    """Whether a console line is the app's own complaint: not dx's reload socket, nor the missing tab icon."""
    text = f"{message.text} {message.location.get('url', '')}"
    return message.type in ("error", "warning") and "_dioxus" not in text and "favicon.ico" not in text


class Walk:
    """One walk through the app, with a picture and an overflow check at every screen."""

    def __init__(self, page: Page, name: str, shots: Path | None) -> None:
        """Keep the page and where its pictures go."""
        self.page, self.name, self.shots = page, name, shots
        self.failures: list[str] = []

    def look(self, screen: str, *, scrolls: bool = False) -> None:
        """Check the screen fits, and picture it."""
        self.page.wait_for_timeout(150)
        across, inside, down = self.page.evaluate(OVERFLOW)
        if across > 0 or inside > 0 or (down > 0 and not scrolls):
            self.failures.append(f"{self.name}/{screen}: overflows by {across}, {inside}, {down}")
        self.picture(screen)

    def picture(self, screen: str) -> None:
        """Picture the screen as it is now."""
        if self.shots:
            self.page.screenshot(path=str(self.shots / f"{self.name}-{screen}.png"))

    def tap(self, name: str) -> None:
        """Tap a button by its name."""
        self.page.get_by_role("button", name=name, exact=True).click()


def train(walk: Walk) -> None:
    """Train one day, meeting every screen on the way."""
    page = walk.page
    expect(page.get_by_role("heading", name="Push day")).to_be_visible(timeout=20_000)
    walk.look("today")
    walk.tap("Begin")
    walk.look("set")
    walk.tap("More weight")
    walk.tap("All 8 done")
    walk.look("felt")
    walk.tap("Solid")
    walk.look("rest")
    page.reload()
    expect(page.get_by_role("button", name="Continue", exact=True)).to_be_visible(timeout=20_000)
    walk.tap("Continue")
    expect(page.get_by_role("heading", name="Set 2")).to_be_visible()
    walk.tap("Fewer")
    walk.look("fewer")
    walk.tap("Done")
    finish(page)
    expect(page.locator(".spoken")).to_contain_text("Charged.")
    walk.picture("end-start")
    mascot = page.frame_locator("#mascot")
    expect(mascot.locator(".said")).to_have_text("Charged")
    walk.picture("end-word")
    expect(mascot.locator(".note")).to_be_visible()
    page.wait_for_timeout(1_300)
    walk.picture("end")
    walk.tap("Done")
    expect(page.get_by_role("heading", name="Pull day")).to_be_visible()
    walk.look("today-after")


def finish(page: Page) -> None:
    """Answer every set left as hard, skipping the rests."""
    for _ in range(40):
        page.locator(".feels button").nth(3).click()
        page.wait_for_timeout(60)
        if page.locator(".leave").count():
            return
        page.get_by_role("button", name="Skip", exact=True).click()
        page.locator(".act").first.click()
    raise AssertionError("the session never ended")


def languages(walk: Walk) -> None:
    """Show the main screens in every language and the settings in both themes."""
    page = walk.page
    page.locator(".icon").click()
    walk.look("settings", scrolls=True)
    page.locator(".figures button").nth(1).click()
    for lang in LANGS:
        page.locator(".line").last.click()
        walk.tap(lang)
        walk.look(f"settings-{lang}", scrolls=True)
        page.locator(".quiet").click()
        walk.look(f"today-{lang}")
        page.locator(".act").click()
        walk.look(f"set-{lang}")
        page.locator(".act").first.click()
        walk.look(f"felt-{lang}")
        page.locator(".feels button").nth(2).click()
        walk.look(f"rest-{lang}")
        page.reload()
        page.locator(".icon").click(timeout=20_000)


def run(url: str, shots: Path | None) -> list[str]:
    """Walk both phones, night on one and day on the other."""
    failures: list[str] = []
    with sync_playwright() as p:
        browser = p.chromium.launch(channel="msedge", args=["--mute-audio"])
        for (name, (width, height)), scheme in zip(SIZES.items(), ("dark", "light"), strict=True):
            context = browser.new_context(viewport={"width": width, "height": height}, color_scheme=scheme, locale="en-GB")
            page = context.new_page()
            page.on("pageerror", lambda e, n=name: failures.append(f"{n}: {e}"))
            page.on("console", lambda m, n=name: speaks(m) and failures.append(f"{n}: {m.text}"))
            page.goto(url)
            walk = Walk(page, name, shots)
            train(walk)
            kept = page.evaluate("Object.keys(localStorage).filter(k => k.startsWith('kartres-record-')).length")
            if kept < 10:
                failures.append(f"{name}: only {kept} records kept")
            languages(walk)
            failures += walk.failures
            context.close()
        browser.close()
    return failures


def main() -> None:
    """Serve the build, walk it, and fail with the list of what went wrong."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path)
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    server, url = serve(args.build)
    try:
        failures = run(url, args.shots)
    finally:
        server.shutdown()
    lines = [re.sub(r"\s+", " ", f)[:300] for f in dict.fromkeys(failures)]
    if lines:
        raise SystemExit("\n".join(lines))
    print("the whole flow works")


if __name__ == "__main__":
    main()
