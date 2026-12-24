#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 07:49:44.703887
Revised: 2026/12/24 09:53:50.323397

Make an account, answer onboarding and train a whole session in the real web build, in headless Chromium, and check
what a person would see. The account server is a stand-in (`account_server.py`), or a real one with --server.

Usage: uv run --with playwright python -I tests/web/flow.py <built public folder> [--shots DIR]
It checks: no sideways or vertical overflow on a small and a large phone, no errors on the console, the mascot's frame
playing at the end, an open session found again after a reload, the log sent to the account and found on a second
device, a start without a connection, the plan made again from Settings with the
body alone, and every language and theme.
"""

import argparse
import functools
import http.server
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from playwright.sync_api import Browser, ConsoleMessage, Page, expect, sync_playwright

sys.path.insert(0, str(Path(__file__).parent))

# `python -I` leaves this folder out
from real_server import RealAccounts

from account_server import Accounts, serve_accounts
from veteran import past

PASSWORD = "correct horse battery"
SETTINGS = re.compile("^(Settings|Axustes|Ajustes|Definições|Réglages|Einstellungen|Agordoj)$")
WAITING = "() => Object.keys(localStorage).some(k => k.startsWith('kartres-outbox-'))"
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
    """Whether a console line is the app's own complaint: not dx's reload socket, the missing tab
    icon, nor the browser's note of an answer that says no."""
    text = f"{message.text} {message.location.get('url', '')}"
    return (
        message.type in ("error", "warning")
        and "_dioxus" not in text
        and "favicon.ico" not in text
        and "/v1/" not in text
    )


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
    other = Walk(page, walk.name, walk.shots)
    other.tap("I have an account")
    page.get_by_label("Username").fill(f"walker-{walk.name}")
    page.get_by_label("Password").fill("not the password")
    other.look("sign-in")
    other.tap("Sign in")
    expect(page.get_by_role("alert")).to_contain_text("is wrong")
    page.get_by_label("Password").fill(PASSWORD)
    other.tap("Sign in")
    expect(page.get_by_role("heading", name="Pull day")).to_be_visible(timeout=20_000)
    page.get_by_role("button", name=SETTINGS).click()
    page.get_by_role("button", name="Account").click()
    expect(page.get_by_text("Everything is saved")).to_be_visible()
    page.get_by_role("button", name="Devices 2").click()
    expect(page.get_by_text("this one")).to_be_visible()
    other.look("account", scrolls=True)
    page.get_by_role("button", name="Sign out", exact=True).click()
    page.locator(".picks .act").last.click()
    expect(page.get_by_role("button", name="Create an account")).to_be_visible()
    left = page.evaluate("Object.keys(localStorage).filter(k => /record|outbox|account/.test(k))")
    if left:
        walk.failures.append(f"{walk.name}: signing out left {left}")


def history(walk: Walk, page: Page) -> None:
    """Sign in to an account with months behind it, and look at all of them."""
    old = Walk(page, walk.name, walk.shots)
    old.failures = walk.failures
    old.tap("I have an account")
    page.get_by_label("Username").fill(f"veteran-{walk.name}")
    page.get_by_label("Password").fill(PASSWORD)
    old.tap("Sign in")
    page.get_by_role("button", name="Your history").click(timeout=20_000)
    old.look("history")
    for name, screen in (("Sessions 40", "sessions"), ("Strength", "strength"), ("Levels Level", "levels")):
        page.get_by_role("button", name=name).click()
        if screen == "sessions":
            page.locator(".line").first.click()
            expect(page.get_by_text("rough day")).to_be_visible()
        old.look(f"history-{screen}", scrolls=True)
        if screen != "levels":
            page.locator("[data-back]").click()
    page.get_by_role("button", name="See it again").first.click()
    expect(page.frame_locator("#mascot").locator(".note")).to_be_visible(timeout=15_000)
    page.wait_for_timeout(2_000)
    page.locator(".leave").click()
    page.get_by_role("button", name="Body weight").click()
    page.get_by_role("textbox").fill("78,3")
    old.tap("Save")
    expect(page.get_by_text("78.3 kg").first).to_be_visible()
    page.locator(".chart rect").nth(2).hover()
    old.look("history-weight", scrolls=True)
    page.get_by_role("button", name="Remove", exact=True).first.click()
    old.tap("Tap again to remove it")
    expect(page.get_by_text("78.3 kg")).to_have_count(0)
    page.locator("[data-back]").click()
    page.get_by_role("button", name="Cardio").click()
    page.get_by_role("combobox").select_option("Rowing")
    page.get_by_role("textbox").first.fill("20")
    old.tap("Save")
    expect(page.get_by_text("Rowing · 20 min")).to_be_visible()
    old.look("history-cardio", scrolls=True)


COACH = """Torso
Bench press 4x6-8 2 min 70 kg
Sled push 3x20 45 s

Legs
Squat 5x5
Leg curl 3x12"""


def subscribe(walk: Walk, page: Page, accounts: Accounts | RealAccounts) -> None:
    """Meet the lock, subscribe, and dress the mascot in what it gave."""
    old = Walk(page, walk.name, walk.shots)
    old.failures = walk.failures
    page.locator("[data-back]").click()
    page.locator("[data-back]").click()
    page.get_by_role("button", name=SETTINGS).click()
    old.tap("Oak")
    if isinstance(accounts, RealAccounts):
        granted(old, accounts)
    else:
        paid(old)
    old.tap("DNA")
    page.locator(".figures.many").evaluate("e => e.scrollIntoView({block: 'center'})")
    old.look("settings-mascots", scrolls=True)
    old.tap("Oak")
    for line, choice in (("Mascot’s colour", "Jade"), ("Level shown", "Ogham strokes"), ("Numerals", "I, II, III")):
        page.get_by_role("button", name=line).click()
        old.tap(choice)
    old.look("settings-paid", scrolls=True)


def paid(walk: Walk) -> None:
    """Pay on the page that opens."""
    page = walk.page
    expect(page.get_by_text("€2.99 a month")).to_be_visible()
    walk.look("shop", scrolls=True)
    with page.expect_popup():
        walk.tap("Subscribe")
    expect(page.get_by_text("Subscribed")).to_be_visible(timeout=15_000)
    expect(page.get_by_text("It renews on 15 Jan 2099.")).to_be_visible()
    walk.look("shop-on", scrolls=True)
    page.locator("[data-back]").click()


def granted(walk: Walk, accounts: RealAccounts) -> None:
    """Find subscribing closed, be given a subscription by the server's owner, and meet it at the next start."""
    page = walk.page
    expect(page.get_by_text("Subscribing isn’t open yet.")).to_be_visible()
    walk.look("shop-closed", scrolls=True)
    accounts.subscribe(f"veteran-{walk.name}")
    page.reload()
    page.get_by_role("button", name=SETTINGS).click(timeout=20_000)
    page.get_by_role("button", name="Subscription").click()
    expect(page.get_by_text("Subscribed")).to_be_visible(timeout=15_000)
    walk.look("shop-granted", scrolls=True)
    page.locator("[data-back]").click()


def pro(walk: Walk, page: Page) -> None:
    """Paste a coach's plan, change it, add an exercise of one's own, and train it."""
    old = Walk(page, walk.name, walk.shots)
    old.failures = walk.failures
    page.get_by_role("button", name="Pro mode").click()
    expect(page.locator(".day")).to_have_count(5)
    old.look("pro", scrolls=True)
    old.tap("Paste a coach’s plan")
    page.get_by_role("textbox").fill("nothing here")
    old.tap("Read it")
    expect(page.get_by_role("alert")).to_be_visible()
    page.get_by_role("textbox").fill(COACH)
    old.look("pro-paste", scrolls=True)
    old.tap("Read it")
    expect(page.locator(".day")).to_have_count(2)
    page.get_by_role("button", name="Bench press 4 × 6–8").click()
    page.get_by_label("Sets").fill("2")
    page.get_by_label("Add (kg)").fill("1,25")
    page.get_by_label("Tops to adapt").fill("1")
    page.get_by_label("Fails to ease off").click()
    expect(page.get_by_role("button", name="Bench press 2 × 6–8")).to_be_visible()
    old.look("pro-numbers", scrolls=True)
    page.get_by_role("button", name="Add an exercise").first.click()
    old.look("pro-pick", scrolls=True)
    if page.evaluate("document.querySelector('.screen').scrollTop"):
        walk.failures.append(f"{walk.name}: the exercises to choose from don't start at the top")
    old.tap("Make one of your own")
    page.get_by_role("textbox").fill("Tyre flip")
    old.tap("Body")
    old.look("pro-make", scrolls=True)
    old.tap("Add an exercise")
    expect(page.get_by_role("button", name="Tyre flip")).to_be_visible()
    old.tap("Save the routine")
    expect(page.get_by_role("heading", name="Torso")).to_be_visible()
    expect(page.get_by_text("70 kg × 6")).to_be_visible()
    old.look("pro-today")
    old.tap("Begin")
    old.tap("More weight")
    expect(page.get_by_text("71.25", exact=True)).to_be_visible()
    old.tap("All 6 done")
    old.look("pro-felt")
    finish(page)
    page.wait_for_timeout(2_200)
    old.picture("pro-end")
    old.tap("Done")
    expect(page.get_by_role("heading", name="Legs")).to_be_visible()


def without_connection(walk: Walk, page: Page) -> None:
    """Begin with the server out of reach."""
    expect(page.get_by_role("button", name="Start now")).to_be_visible(timeout=20_000)
    Walk(page, walk.name, walk.shots).look("welcome-offline")
    page.get_by_role("button", name="Start now").click()
    expect(page.get_by_role("heading", name="What do you train for?")).to_be_visible()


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
    page.get_by_role("button", name=SETTINGS).click()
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
    page.get_by_role("button", name=SETTINGS).click()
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
        page.get_by_role("button", name=SETTINGS).click(timeout=20_000)
    asked(walk)


def asked(walk: Walk) -> None:
    """Show onboarding in every language, from Settings and back."""
    page = walk.page
    for lang in LANGS:
        page.locator(".line").last.click()
        walk.tap(lang)
        page.locator(".line").nth(2).click()
        for step in range(5):
            walk.look(f"ask{step}-{lang}")
            page.locator(".act" if step == 4 else ".feels button").first.click()
        walk.look(f"ask5-{lang}")
        for _ in range(6):
            page.locator(".quiet").click()


def account_in(walk: Walk) -> None:
    """Show the account's screens in every language, then delete the account."""
    page = walk.page
    for lang in LANGS:
        page.locator(".line").last.click()
        walk.tap(lang)
        page.locator(".line").first.click()
        for i in range(page.locator(".line").count()):
            if i != 2:  # downloads the data
                page.locator(".line").nth(i).click()
        walk.look(f"account-{lang}", scrolls=True)
        page.locator("[data-back]").click()
    page.locator(".line").last.click()
    walk.tap("English")
    page.locator(".line").first.click()
    with page.expect_download() as download:
        page.get_by_role("button", name="Download my data").click()
    if "walker" not in download.value.path().read_text(encoding="utf-8"):
        walk.failures.append(f"{walk.name}: the download holds no account")
    page.get_by_role("button", name="Delete account").click()
    page.get_by_label("Password").fill(PASSWORD)
    page.locator(".picks .act").click()
    expect(page.get_by_role("button", name="Create an account")).to_be_visible()


def run(urls: tuple[str, str], accounts: Accounts | RealAccounts, shots: Path | None) -> list[str]:
    """Walk both phones at the same time, night on one and day on the other."""
    with ThreadPoolExecutor() as pool:
        walks = [
            pool.submit(walk_phone, urls, accounts, shots, name, scheme)
            for name, scheme in zip(SIZES, ("dark", "light"), strict=True)
        ]
        return [failure for walk in walks for failure in walk.result()]


def phone(browser: Browser, urls: tuple[str, str], name: str, scheme: str) -> Page:
    """Open the app on a phone that has never had it, with its account server at the second address."""
    width, height = SIZES[name]
    context = browser.new_context(viewport={"width": width, "height": height}, color_scheme=scheme, locale="en-GB")
    context.add_init_script(f"try {{ localStorage.setItem('kartres-server', '{urls[1]}'); }} catch {{}}")
    page = context.new_page()
    page.goto(urls[0])
    return page


def walk_phone(
    urls: tuple[str, str], accounts: Accounts | RealAccounts, shots: Path | None, name: str, scheme: str
) -> list[str]:
    """Walk one phone, in a browser of its own."""
    with sync_playwright() as p:
        browser = p.chromium.launch(args=["--mute-audio"])
        page = phone(browser, urls, name, scheme)
        width = SIZES[name][0]
        walk = Walk(page, name, shots)
        page.on("pageerror", lambda e: walk.failures.append(f"{name}: {e}"))
        page.on("console", lambda m: speaks(m) and walk.failures.append(f"{name}: {m.text}"))
        register(walk)
        onboard(walk)
        train(walk)
        page.wait_for_function(f"!({WAITING})()", timeout=10_000)
        kept = page.evaluate("Object.keys(localStorage).filter(k => k.startsWith('kartres-record-')).length")
        if kept < 10:
            walk.failures.append(f"{name}: only {kept} records kept")
        second_device(walk, phone(browser, urls, name, scheme))
        plan = next(r["event"] for r in accounts.records(f"walker-{name}", PASSWORD) if r["event"]["kind"] == "planned")
        accounts.make(f"veteran-{name}", PASSWORD, past(plan, width))
        lifter = phone(browser, urls, name, scheme)
        history(walk, lifter)
        subscribe(walk, lifter, accounts)
        pro(walk, lifter)
        without_connection(walk, phone(browser, (urls[0], "http://127.0.0.1:9"), name, scheme))
        if name == "small":
            body_only(walk)
        languages(walk)
        account_in(walk)
        browser.close()
    return walk.failures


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
    account_server, account_url, stand_in = serve_accounts()
    accounts = RealAccounts(args.server, args.grant) if args.server else stand_in
    account_url = args.server or account_url
    try:
        failures = run((url, account_url), accounts, args.shots)
    finally:
        server.shutdown()
        account_server.shutdown()
    lines = [re.sub(r"\s+", " ", f)[:300] for f in dict.fromkeys(failures)]
    if lines:
        raise SystemExit("\n".join(lines))
    print("the whole flow works")


if __name__ == "__main__":
    main()
