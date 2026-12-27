#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:39:57.246010
Revised: 2026/12/27 11:53:35.612030

What every walk through the web app uses: the build served, taps paced like a person's, and a picture and an overflow
check at every screen.
"""

import functools
import http.server
import math
import re
import sys
import threading
import time
from pathlib import Path

from playwright.sync_api import ConsoleMessage, Locator, Page, expect

LANGS = ["Galego", "English", "Español", "Português", "Français", "Deutsch", "Esperanto"]
PASSWORD = "correct horse battery"
SETTINGS = re.compile("^(Settings|Axustes|Ajustes|Definições|Réglages|Einstellungen|Agordoj)$")
# how long the app takes a second tap in the same place for a bounce, and a little more
PACE, NEAR = 320, 40
OVERFLOW = """() => { const s = document.querySelector('.screen'), d = document.documentElement;
  return [d.scrollWidth - d.clientWidth, s.scrollWidth - s.clientWidth, s.scrollHeight - s.clientHeight]; }"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    """Serves the build without a line per request."""

    def log_message(self, *_args: object) -> None:
        """Say nothing."""


class Server(http.server.ThreadingHTTPServer):
    """A server that queues what two browsers ask for at once: the usual queue of five refuses some of it."""

    request_queue_size = 128

    def handle_error(self, request: object, client_address: object) -> None:
        """Say nothing of a browser that closed in the middle of an answer."""
        if not isinstance(sys.exception(), ConnectionError):
            super().handle_error(request, client_address)


def serve(folder: Path) -> tuple[http.server.ThreadingHTTPServer, str]:
    """Serve `folder` on a free port."""
    server = Server(("127.0.0.1", 0), functools.partial(Quiet, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def speaks(message: ConsoleMessage) -> bool:
    """Whether a console line is the app's own complaint: not dx's reload socket, the missing tab
    icon, nor the browser's note of an answer that says no."""
    text = f"{message.text} {message.location.get('url', '')}"
    return (
        message.type in ("error", "warning")
        and "_dioxus" not in text
        and "favicon.ico" not in text
        and "/v1/" not in text
    )


# where and when each page was last tapped
taps: dict[Page, tuple[float, float, float]] = {}


def press(target: Locator, *, timeout: float | None = None) -> None:
    """Tap something, late enough to be no bounce of the tap before: the app drops those."""
    target.scroll_into_view_if_needed(timeout=timeout)
    box = target.bounding_box() or {"x": 0, "y": 0, "width": 0, "height": 0}
    x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
    last_x, last_y, at = taps.get(target.page, (0, 0, 0))
    since = (time.monotonic() - at) * 1000
    if since < PACE and math.hypot(x - last_x, y - last_y) < NEAR:
        target.page.wait_for_timeout(PACE - since)
    target.click(timeout=timeout)
    taps[target.page] = (x, y, time.monotonic())


class Walk:
    """One walk through the app, with a picture and an overflow check at every screen."""

    def __init__(self, page: Page, name: str, shots: Path | None) -> None:
        """Keep the page and where its pictures go."""
        self.page, self.name, self.shots = page, name, shots
        self.failures: list[str] = []

    def beside(self, page: Page) -> Walk:
        """Go on in another page, adding to the same failures."""
        other = Walk(page, self.name, self.shots)
        other.failures = self.failures
        return other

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
        press(self.page.get_by_role("button", name=name, exact=True))

    def speak(self, lang: str) -> None:
        """Change the language, from the flag."""
        press(self.page.locator(".languages > button"))
        press(self.page.locator(".languages li button", has_text=lang))
        expect(self.page.locator(".languages ul")).to_have_count(0)
        expect(self.page.locator(".languages > button")).to_have_attribute("aria-label", re.compile(f": {lang}$"))

    def see_languages(self, screen: str) -> None:
        """Look at the list of languages, and close it without choosing: with Escape, and with a press elsewhere."""
        button, listed = self.page.locator(".languages > button"), self.page.locator(".languages li")
        press(button)
        expect(listed.locator(".flag svg")).to_have_count(len(LANGS))
        expect(listed).to_have_text(LANGS)
        expect(self.page.locator(".languages [aria-current]")).to_have_count(1)
        self.look(screen, scrolls=True)
        for _ in range(len(LANGS) + 1):  # out of the list and past it
            self.page.keyboard.press("Tab")
        self.page.keyboard.press("Escape")
        expect(listed).to_have_count(0)
        expect(button).to_be_focused()
        press(button)
        self.page.wait_for_timeout(PACE)
        self.page.mouse.click(5, 300)
        expect(listed).to_have_count(0)


def finish(page: Page) -> None:
    """Answer every set left as hard, skipping the rests."""
    for _ in range(40):
        press(page.locator(".feels button").nth(3))
        page.wait_for_timeout(60)
        if page.locator(".leave").count():
            return
        press(page.get_by_role("button", name="Skip", exact=True))
        if page.get_by_role("button", name="Find it with me").count():
            press(page.get_by_role("button", name="Find it with me"))
        press(page.locator(".act").first)
    raise AssertionError("the session never ended")
