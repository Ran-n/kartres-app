#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 07:49:44.703887
Revised: 2026/12/23 13:47:58.849329

Answer onboarding, then train a whole session in the real web build, in headless Edge, and check what a person would see.

Usage: uv run --with playwright python -I tests/web/flow.py <built public folder> [--shots DIR]
It checks: no sideways or vertical overflow on a small and a large phone, no errors on the console, the mascot's frame
playing at the end, an open session found again after a reload, the log kept, the plan made again from Settings with the
body alone, and every language and theme.
"""

import argparse
import functools
import http.server
import re
import threading
from concurrent.futures import ThreadPoolExecutor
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


class Server(http.server.ThreadingHTTPServer):
    """A server that queues what two browsers ask for at once: the usual queue of five refuses some of it."""

    request_queue_size = 128


def serve(folder: Path) -> tuple[http.server.ThreadingHTTPServer, str]:
    """Serve `folder` on a free port."""
    server = Server(("127.0.0.1", 0), functools.partial(Quiet, directory=str(folder)))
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


def onboard(walk: Walk) -> None:
    """Answer every question, going back once, and begin from the week."""
    page = walk.page
    expect(page.get_by_role("heading", name="What do you train for?")).to_be_visible(timeout=20_000)
    walk.look("ask-goal")
    walk.tap("More strength")
    walk.look("ask-days")
    page.locator("[data-back]").click()
    expect(page.get_by_role("button", name="More strength")).to_have_attribute("aria-pressed", "true")
    walk.tap("Bigger muscles")
    walk.tap("5 days a week")
    walk.look("ask-experience")
    walk.tap("Years")
    walk.look("ask-equipment")
    walk.tap("A gym")
    walk.look("ask-sore")
    walk.tap("Knees")
    walk.look("ask-sore-knees")
    walk.tap("Done")
    walk.look("ask-mascot")
    walk.tap("Wheel")
    wake(walk)
    expect(page.get_by_text("Squat → Hip thrust (knees)")).to_be_visible()
    walk.look("week", scrolls=True)
    walk.tap("Later")


def wake(walk: Walk) -> None:
    """Watch the mascot come to life, and go on to the week."""
    expect(walk.page.frame_locator("#mascot").locator(".note")).to_be_visible(timeout=15_000)
    walk.page.wait_for_timeout(1_200)
    walk.picture("waking")
    walk.page.locator(".leave").click()


def body_only(walk: Walk) -> None:
    """Make the plan again with the body alone, and do a set of it."""
    page = walk.page
    page.locator(".icon").click()
    page.get_by_role("button", name="Your plan").click()
    expect(page.get_by_role("button", name="Bigger muscles")).to_have_attribute("aria-pressed", "true")
    for answer in ("Being fit", "2 days a week", "Some months", "Just my body", "Knees", "Nothing hurts", "Triskele"):
        walk.tap(answer)
    wake(walk)
    walk.look("week-body", scrolls=True)
    walk.tap("Begin")
    expect(page.get_by_role("button", name="More weight")).to_have_count(0)
    walk.look("set-body")
    walk.tap("All 6 done")
    walk.tap("Felt nothing")
    expect(page.get_by_text("11 reps")).to_be_visible()
    walk.look("rest-body")
    walk.tap("Skip")
    walk.tap("All 11 done")
    finish(page)
    page.wait_for_timeout(2_200)
    walk.tap("Done")


def train(walk: Walk) -> None:
    """Train one day, meeting every screen on the way."""
    page = walk.page
    expect(page.get_by_role("heading", name="Push day")).to_be_visible(timeout=20_000)
    walk.look("today")
    walk.tap("Begin")
    walk.look("know")
    walk.tap("I know it")
    weight = page.get_by_role("textbox")
    weight.fill("")
    expect(page.get_by_role("button", name="Done", exact=True)).to_be_disabled()
    weight.fill("61,3")
    walk.look("usual")
    weight.press("Enter")
    expect(page.get_by_text("62.5", exact=True)).to_be_visible()
    walk.look("set")
    walk.tap("More weight")
    walk.tap("All 8 done")
    walk.look("felt")
    walk.tap("Solid")
    walk.look("rest")
    page.reload()
    expect(page.get_by_role("button", name="Continue", exact=True)).to_be_visible(timeout=20_000)
    expect(page.get_by_text("find your weight")).to_have_count(0)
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
        if page.get_by_role("button", name="Find it with me").count():
            page.get_by_role("button", name="Find it with me").click()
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
        if not page.locator(".stepper").count():
            walk.look(f"know-{lang}")
            page.locator(".act").first.click()
        walk.look(f"set-{lang}")
        page.locator(".act").first.click()
        walk.look(f"felt-{lang}")
        page.locator(".feels button").nth(2).click()
        walk.look(f"rest-{lang}")
        page.reload()
        page.locator(".icon").click(timeout=20_000)
    asked(walk)


def asked(walk: Walk) -> None:
    """Show onboarding in every language, from Settings and back."""
    page = walk.page
    for lang in LANGS:
        page.locator(".line").last.click()
        walk.tap(lang)
        page.locator(".line").first.click()
        for step in range(5):
            walk.look(f"ask{step}-{lang}")
            page.locator(".act" if step == 4 else ".feels button").first.click()
        walk.look(f"ask5-{lang}")
        for _ in range(6):
            page.locator(".quiet").click()


def run(url: str, shots: Path | None) -> list[str]:
    """Walk both phones at the same time, night on one and day on the other."""
    with ThreadPoolExecutor() as pool:
        walks = [pool.submit(walk_phone, url, shots, name, scheme) for name, scheme in zip(SIZES, ("dark", "light"), strict=True)]
        return [failure for walk in walks for failure in walk.result()]


def walk_phone(url: str, shots: Path | None, name: str, scheme: str) -> list[str]:
    """Walk one phone, in a browser of its own."""
    width, height = SIZES[name]
    with sync_playwright() as p:
        browser = p.chromium.launch(channel="msedge", args=["--mute-audio"])
        page = browser.new_page(viewport={"width": width, "height": height}, color_scheme=scheme, locale="en-GB")
        walk = Walk(page, name, shots)
        page.on("pageerror", lambda e: walk.failures.append(f"{name}: {e}"))
        page.on("console", lambda m: speaks(m) and walk.failures.append(f"{name}: {m.text}"))
        page.goto(url)
        onboard(walk)
        train(walk)
        kept = page.evaluate("Object.keys(localStorage).filter(k => k.startsWith('kartres-record-')).length")
        if kept < 10:
            walk.failures.append(f"{name}: only {kept} records kept")
        if name == "small":
            body_only(walk)
        languages(walk)
        browser.close()
    return walk.failures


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
