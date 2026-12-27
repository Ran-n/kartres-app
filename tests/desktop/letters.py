#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 22:18:39.155068
Revised: 2026/12/27 11:41:56.049439

Type quickly in the real Windows app, and find every letter there.

The app hears of a letter a moment after the page has it. Whatever it writes back must not undo the letters typed since,
which the web app, where both are one program, can't show. No window is shown.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/letters.py [--built]
(--built: use the last debug build)
"""

import shutil
import subprocess
import sys
from types import SimpleNamespace

from playwright.sync_api import Page, expect, sync_playwright
from update import APP, BUILT, SCRATCH, Copy, window_of

NAME, PASSWORD, TIMES = "quick-brown-fox-jumps-over", "correct horse battery staple", 5


def type_everything(page: Page) -> None:
    """Fill the form for a new account at once, as many times as asked."""
    page.get_by_role("button", name="Create an account").click()
    for label, text in (("Username", NAME), ("Password", PASSWORD)):
        field = page.get_by_label(label)
        for _ in range(TIMES):
            field.click()
            page.keyboard.press("Control+A")
            page.keyboard.press("Delete")
            page.keyboard.type(text)
            page.wait_for_timeout(300)  # for whatever comes back late
            expect(field).to_have_value(text)
    page.get_by_role("button", name="Show").click()
    expect(page.get_by_label("Password")).to_have_value(PASSWORD)
    expect(page.get_by_role("button", name="Create an account")).to_be_enabled()
    expect(page).to_have_title("Kartres")


def main() -> None:
    """Build the app and type in it."""
    if "--built" not in sys.argv[1:]:
        subprocess.run(["dx", "build", "--platform", "desktop"], cwd=APP, check=True)
    shutil.rmtree(SCRATCH / "data-app", ignore_errors=True)
    copy = Copy(BUILT, SimpleNamespace(sources="http://127.0.0.1:9/a|http://127.0.0.1:9/b"), "")
    try:
        with sync_playwright() as playwright:
            copy.start()
            page = window_of(playwright, copy)
            page.locator(".languages > button").click()
            page.locator(".languages button[lang=en]").click()
            type_everything(page)
    finally:
        copy.stop()
    print("every letter typed is there")


if __name__ == "__main__":
    main()
