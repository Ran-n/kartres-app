#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 07:49:44.703887
Revised: 2026/12/24 13:47:23.951063

Make an account, answer onboarding and train a whole session in the real web build, in headless Chromium, and check
what a person would see. The account server is a stand-in (`account_server.py`), or a real one with --server.

Usage: uv run --with playwright python -I tests/web/flow.py <built public folder> [--shots DIR]
It checks: no sideways or vertical overflow on a small and a large phone, no errors on the console, the mascot's frame
playing at the end, an open session found again after a reload, the log sent to the account and found on a second
device, a start without a connection, months of training with a subscription, a lost level, the plan made again from
Settings with the body alone, and every language and theme.
"""

import argparse
import re
import sys
import threading
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

from playwright.sync_api import Browser, Page, expect, sync_playwright

# `python -I` leaves this folder out
sys.path.insert(0, str(Path(__file__).parent))
from account_server import Accounts, serve_accounts
from months import fallen, history, pro, subscribe
from real_server import RealAccounts
from veteran import past
from walker import PACE, PASSWORD, SETTINGS, Walk, finish, press, serve, speaks

WAITING = "() => Object.keys(localStorage).some(k => k.startsWith('kartres-outbox-'))"
# pixels a point; packaging/readme_pictures.py asks for more
SCALE = 1
SIZES = {"small": (360, 640), "large": (412, 915)}
SCHEMES = ("dark", "light")
LANGS = ["Galego", "English", "Español", "Português", "Français", "Deutsch", "Esperanto"]


def register(walk: Walk) -> None:
    """Make an account, after one try with a weak password, and keep its recovery code."""
    page = walk.page
    expect(page.get_by_role("button", name="Create an account")).to_be_visible(timeout=20_000)
    walk.look("welcome")
    walk.tap("Create an account")
    page.get_by_label("Username").fill(f"walker-{walk.name}")
    page.get_by_label("Password").fill("short")
    walk.look("register")
    walk.tap("Create an account")
    expect(page.get_by_role("alert")).to_contain_text("10 to 128")
    walk.look("register-weak")
    page.get_by_label("Password").fill(PASSWORD)
    walk.tap("Create an account")
    expect(page.get_by_role("heading", name="Keep this code")).to_be_visible()
    page.reload()
    expect(page.get_by_role("heading", name="Keep this code")).to_be_visible(timeout=20_000)
    walk.look("code")
    walk.tap("I’ve kept it")


def second_device(walk: Walk, page: Page) -> None:
    """Sign in somewhere else, find the training there, and sign out."""
    other = walk.beside(page)
    other.tap("I have an account")
    page.get_by_label("Username").fill(f"walker-{walk.name}")
    page.get_by_label("Password").fill("not the password")
    other.look("sign-in")
    other.tap("Sign in")
    expect(page.get_by_role("alert")).to_contain_text("is wrong")
    page.get_by_label("Password").fill(PASSWORD)
    # signed in, and then the connection drops: a plan must not be asked for while the account may have one
    page.route("**/v1/records?*", lambda route: route.abort())
    other.tap("Sign in")
    expect(page.get_by_text("can’t be reached")).to_be_visible(timeout=20_000)
    other.look("fetch")
    page.unroute("**/v1/records?*")
    other.tap("Try again")
    expect(page.get_by_role("heading", name="Pull day")).to_be_visible(timeout=20_000)
    leave_it(other)


def leave_it(other: Walk) -> None:
    """Look at the account and sign this device out: nothing of it stays."""
    page = other.page
    press(page.get_by_role("button", name=SETTINGS))
    press(page.get_by_role("button", name="Account"))
    expect(page.get_by_text("Everything is saved")).to_be_visible()
    press(page.get_by_role("button", name="Devices 2"))
    expect(page.get_by_text("this one")).to_be_visible()
    other.look("account", scrolls=True)
    press(page.get_by_role("button", name="Sign out", exact=True))
    press(page.locator(".picks .act").last)
    expect(page.get_by_role("button", name="Create an account")).to_be_visible()
    left = page.evaluate("Object.keys(localStorage).filter(k => /record|outbox|account/.test(k))")
    if left:
        other.failures.append(f"{other.name}: signing out left {left}")


def without_connection(walk: Walk) -> None:
    """Begin with the server out of reach, and meet the questions in every language."""
    page = walk.page
    expect(page.get_by_role("button", name="Start now")).to_be_visible(timeout=20_000)
    walk.look("welcome-offline")
    press(page.get_by_role("button", name="Start now"))
    expect(page.get_by_role("heading", name="What do you train for?")).to_be_visible()
    asked(walk)


def onboard(walk: Walk) -> None:
    """Answer every question, going back once, and begin from the week."""
    page = walk.page
    expect(page.get_by_role("heading", name="What do you train for?")).to_be_visible(timeout=20_000)
    walk.look("ask-goal")
    walk.tap("More strength")
    walk.look("ask-days")
    press(page.locator("[data-back]"))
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
    press(walk.page.locator(".leave"))


def body_only(walk: Walk) -> None:
    """Make the plan again with the body alone, and do a set of it."""
    page = walk.page
    press(page.get_by_role("button", name=SETTINGS))
    press(page.get_by_role("button", name="Your plan"))
    expect(page.get_by_role("button", name="Bigger muscles")).to_have_attribute("aria-pressed", "true")
    for answer in ("Being fit", "2 days a week", "Some months", "Just my body", "Knees", "Nothing hurts"):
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
    # a finger that bounces answers the set, never the question that takes its place
    page.get_by_role("button", name="All 8 done", exact=True).dblclick()
    page.wait_for_timeout(PACE)
    expect(page.get_by_role("heading", name="How did it feel?")).to_be_visible()
    walk.look("felt")
    walk.tap("Solid")
    walk.look("rest")
    come_back(walk)
    finish(page)
    see_the_end(walk)


def come_back(walk: Walk) -> None:
    """Find the open session after a reload, and do fewer reps than asked."""
    page = walk.page
    page.reload()
    expect(page.get_by_role("button", name="Continue", exact=True)).to_be_visible(timeout=20_000)
    expect(page.get_by_text("find your weight")).to_have_count(0)
    walk.tap("Continue")
    expect(page.get_by_role("heading", name="Set 2")).to_be_visible()
    walk.tap("Fewer")
    walk.look("fewer")
    walk.tap("Done")


def see_the_end(walk: Walk) -> None:
    """Watch the session's result, and go on to the next day."""
    page = walk.page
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


def languages(walk: Walk) -> None:
    """Show the main screens in every language and the settings in both themes."""
    page = walk.page
    press(page.get_by_role("button", name=SETTINGS))
    walk.look("settings", scrolls=True)
    press(page.locator(".figures button").nth(1))
    for lang in LANGS:
        press(page.locator(".line").last)
        walk.tap(lang)
        walk.look(f"settings-{lang}", scrolls=True)
        press(page.locator(".quiet"))
        walk.look(f"today-{lang}")
        press(page.locator(".act"))
        if not page.locator(".stepper").count():
            walk.look(f"know-{lang}")
            press(page.locator(".act").first)
        walk.look(f"set-{lang}")
        press(page.locator(".act").first)
        walk.look(f"felt-{lang}")
        press(page.locator(".feels button").nth(2))
        walk.look(f"rest-{lang}")
        page.reload()
        press(page.get_by_role("button", name=SETTINGS), timeout=20_000)


def asked(walk: Walk) -> None:
    """Show onboarding in every language, to its last question and back."""
    page = walk.page
    for lang in LANGS:
        page.locator(".tongue").select_option(label=lang)
        for step in range(5):
            walk.look(f"ask{step}-{lang}")
            press(page.locator(".act" if step == 4 else ".feels button").first)
        walk.look(f"ask5-{lang}")
        for _ in range(5):
            press(page.locator("[data-back]"))


def account_in(walk: Walk) -> None:
    """Show the account's screens in every language, then delete the account."""
    page = walk.page
    for lang in LANGS:
        press(page.locator(".line").last)
        walk.tap(lang)
        press(page.locator(".line").first)
        for i in range(page.locator(".line").count()):
            if i != 2:  # downloads the data
                press(page.locator(".line").nth(i))
        walk.look(f"account-{lang}", scrolls=True)
        press(page.locator("[data-back]"))
    press(page.locator(".line").last)
    walk.tap("English")
    press(page.locator(".line").first)
    with page.expect_download() as download:
        press(page.get_by_role("button", name="Download my data"))
    if "walker" not in download.value.path().read_text(encoding="utf-8"):
        walk.failures.append(f"{walk.name}: the download holds no account")
    press(page.get_by_role("button", name="Delete account"))
    page.get_by_label("Password").fill(PASSWORD)
    press(page.locator(".picks .act"))
    expect(page.get_by_role("button", name="Create an account")).to_be_visible()


@dataclass(frozen=True)
class Stage:
    """One phone to walk on: its size's name and its theme, the site, the accounts, and where the pictures go."""

    name: str
    scheme: str
    site: str
    accounts: Accounts | RealAccounts
    shots: Path | None
    trained: threading.Event = field(default_factory=threading.Event)

    def open(self, browser: Browser, *, server: str | None = None) -> Page:
        """Open the app on a phone that has never had it, with `server` in place of the account server."""
        width, height = SIZES[self.name]
        context = browser.new_context(
            viewport={"width": width, "height": height},
            color_scheme=self.scheme,
            locale="en-GB",
            device_scale_factor=SCALE,
        )
        address = server or self.accounts.address
        context.add_init_script(f"try {{ localStorage.setItem('kartres-server', '{address}'); }} catch {{}}")
        page = context.new_page()
        page.set_default_timeout(12_000)
        page.goto(self.site)
        return page

    def walk(self, part: Callable[[Stage, Browser, Walk], None]) -> list[str]:
        """Walk one part, in a browser of its own; gives what went wrong."""
        with sync_playwright() as p:
            browser = p.chromium.launch(args=["--mute-audio"])
            page = self.open(browser)
            walk = Walk(page, self.name, self.shots)
            page.on("pageerror", lambda e: walk.failures.append(f"{self.name}: {e}"))
            page.on("console", lambda m: speaks(m) and walk.failures.append(f"{self.name}: {m.text}"))
            part(self, browser, walk)
            browser.close()
        return walk.failures


def beginner(stage: Stage, browser: Browser, walk: Walk) -> None:
    """Go from a new account to deleting it."""
    page = walk.page
    register(walk)
    onboard(walk)
    train(walk)
    page.wait_for_function(f"!({WAITING})()", timeout=10_000)
    stage.trained.set()
    kept = page.evaluate("Object.keys(localStorage).filter(k => k.startsWith('kartres-record-')).length")
    if kept < 10:
        walk.failures.append(f"{walk.name}: only {kept} records kept")
    second_device(walk, stage.open(browser))
    if stage.name == "small":
        body_only(walk)
    languages(walk)
    account_in(walk)


def veteran(stage: Stage, browser: Browser, walk: Walk) -> None:
    """Go through an account with months behind it, and one that lost a level."""
    if not stage.trained.wait(120):
        raise SystemExit(f"{stage.name}: there is no plan to train for months")
    log = stage.accounts.records(f"walker-{stage.name}", PASSWORD)
    plan = next(r["event"] for r in log if r["event"]["kind"] == "planned")
    width = SIZES[stage.name][0]
    stage.accounts.make(f"veteran-{stage.name}", PASSWORD, past(plan, width))
    stage.accounts.make(f"fallen-{stage.name}", PASSWORD, past(plan, width + 1, falls=True))
    history(walk)
    subscribe(walk, stage.accounts)
    pro(walk)
    fallen(walk.beside(stage.open(browser)))


def offline(stage: Stage, browser: Browser, walk: Walk) -> None:
    """Begin with the server out of reach."""
    without_connection(walk.beside(stage.open(browser, server="http://127.0.0.1:9")))


def run(site: str, accounts: Accounts | RealAccounts, shots: Path | None) -> list[str]:
    """Walk both phones, night on one and day on the other, every part at the same time."""
    stages = [Stage(name, scheme, site, accounts, shots) for name, scheme in zip(SIZES, SCHEMES, strict=True)]
    with ThreadPoolExecutor() as pool:
        walks = [pool.submit(stage.walk, part) for stage in stages for part in (beginner, veteran, offline)]
        return [failure for walk in walks for failure in walk.result()]


def main() -> None:
    """Serve the build, walk it, and fail with the list of what went wrong."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path)
    parser.add_argument("--shots", type=Path)
    parser.add_argument(
        "--server", help="the address of a running kartres-server with a fresh database, in place of the stand-in"
    )
    parser.add_argument(
        "--grant", help="the command that gives an account of --server a subscription; its name and days are added"
    )
    args = parser.parse_args()
    if bool(args.server) != bool(args.grant):
        parser.error("--server and --grant go together")
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    server, url = serve(args.build)
    account_server, stand_in = serve_accounts()
    accounts = RealAccounts(args.server, args.grant) if args.server else stand_in
    try:
        failures = run(url, accounts, args.shots)
    finally:
        server.shutdown()
        account_server.shutdown()
    lines = [re.sub(r"\s+", " ", f)[:300] for f in dict.fromkeys(failures)]
    if lines:
        raise SystemExit("\n".join(lines))
    print("the whole flow works")


if __name__ == "__main__":
    main()
