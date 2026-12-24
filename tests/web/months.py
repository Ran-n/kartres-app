#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:39:56.646046
Revised: 2026/12/24 20:30:03.676394

The walk through an account with months of training behind it: its history, the subscription, Pro mode and a lost level.
"""

from playwright.sync_api import expect

from account_server import Accounts
from real_server import RealAccounts
from walker import PASSWORD, SETTINGS, Walk, finish, press


def history(old: Walk) -> None:
    """Sign in to an account with months behind it, and look at all of them."""
    page = old.page
    old.tap("I have an account")
    page.get_by_label("Username").fill(f"veteran-{old.name}")
    page.get_by_label("Password").fill(PASSWORD)
    old.tap("Sign in")
    press(page.get_by_role("button", name="Your history"), timeout=20_000)
    old.look("history")
    sessions_and_levels(old)
    press(page.locator("[data-back]"))
    weigh(old)
    press(page.locator("[data-back]"))
    row(old)


def sessions_and_levels(old: Walk) -> None:
    """Open a session, the strength and the levels, and see a level's moment again."""
    page = old.page
    for name, screen in (("Sessions 40", "sessions"), ("Strength", "strength"), ("Levels Level", "levels")):
        press(page.get_by_role("button", name=name))
        if screen == "sessions":
            press(page.locator(".line").first)
            expect(page.get_by_text("rough day")).to_be_visible()
        old.look(f"history-{screen}", scrolls=True)
        if screen != "levels":
            press(page.locator("[data-back]"))
    press(page.get_by_role("button", name="See it again").first)
    expect(page.frame_locator("#mascot").locator(".note")).to_be_visible(timeout=15_000)
    page.wait_for_timeout(2_000)
    press(page.locator(".leave"))


def weigh(old: Walk) -> None:
    """Log a body weight and take it back."""
    page = old.page
    press(page.get_by_role("button", name="Body weight"))
    page.get_by_role("textbox").fill("78,3")
    old.tap("Save")
    weighed = page.get_by_text("78.3 kg").filter(visible=True)
    expect(weighed.first).to_be_visible()
    page.locator(".chart rect").nth(2).hover()
    old.look("history-weight", scrolls=True)
    press(page.get_by_role("button", name="Remove", exact=True).first)
    old.tap("Tap again to remove it")
    expect(weighed).to_have_count(0)


def row(old: Walk) -> None:
    """Log some cardio."""
    page = old.page
    press(page.get_by_role("button", name="Cardio"))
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


# what a browser does to a window opened too long after the touch: nothing happens, and nothing says so
HOLD_ONE_BACK = """() => {
  const real = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () { HTMLAnchorElement.prototype.click = real; };
}"""


def subscribe(old: Walk, accounts: Accounts | RealAccounts) -> None:
    """Meet the lock, subscribe, and dress the mascot in what it gave."""
    page = old.page
    press(page.locator("[data-back]"))
    press(page.locator("[data-back]"))
    press(page.get_by_role("button", name=SETTINGS))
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
        press(page.get_by_role("button", name=line))
        old.tap(choice)
    old.look("settings-paid", scrolls=True)


def paid(walk: Walk) -> None:
    """Pay on the page that opens."""
    page = walk.page
    expect(page.get_by_text("€2.99 a month")).to_be_visible()
    walk.look("shop", scrolls=True)
    page.evaluate(HOLD_ONE_BACK)
    walk.tap("Subscribe")
    with page.expect_popup():
        walk.tap("It didn’t open? Open it here")
    expect(page.get_by_text("Subscribed")).to_be_visible(timeout=15_000)
    expect(page.get_by_text("It renews on 15 Jan 2099.")).to_be_visible()
    walk.look("shop-on", scrolls=True)
    press(page.locator("[data-back]"))


def granted(walk: Walk, accounts: RealAccounts) -> None:
    """Find subscribing closed, be given a subscription by the server's owner, and meet it at the next start."""
    page = walk.page
    expect(page.get_by_text("Subscribing isn’t open yet.")).to_be_visible()
    walk.look("shop-closed", scrolls=True)
    accounts.subscribe(f"veteran-{walk.name}")
    page.reload()
    press(page.get_by_role("button", name=SETTINGS), timeout=20_000)
    press(page.get_by_role("button", name="Subscription"))
    expect(page.get_by_text("Subscribed")).to_be_visible(timeout=15_000)
    walk.look("shop-granted", scrolls=True)
    press(page.locator("[data-back]"))


def pro(old: Walk) -> None:
    """Paste a coach's plan, change it, add an exercise of one's own, and train it."""
    page = old.page
    press(page.get_by_role("button", name="Pro mode"))
    expect(page.locator(".day")).to_have_count(5)
    old.look("pro", scrolls=True)
    paste(old)
    set_numbers(old)
    make_exercise(old)
    old.tap("Save the routine")
    train_own(old)
    keep_own(old)


def paste(old: Walk) -> None:
    """Paste text without a plan, then the coach's."""
    page = old.page
    old.tap("Paste a coach’s plan")
    page.get_by_role("textbox").fill("nothing here")
    old.tap("Read it")
    expect(page.get_by_role("alert")).to_be_visible()
    page.get_by_role("textbox").fill(COACH)
    old.look("pro-paste", scrolls=True)
    old.tap("Read it")
    expect(page.locator(".day")).to_have_count(2)


def set_numbers(old: Walk) -> None:
    """Change the numbers of one exercise."""
    page = old.page
    press(page.get_by_role("button", name="Bench press 4 × 6–8"))
    page.get_by_label("Sets").fill("2")
    page.get_by_label("Add (kg)").fill("1,25")
    page.get_by_label("Tops to adapt").fill("1")
    press(page.get_by_label("Fails to ease off"))
    expect(page.get_by_role("button", name="Bench press 2 × 6–8")).to_be_visible()
    old.look("pro-numbers", scrolls=True)


def make_exercise(old: Walk) -> None:
    """Add an exercise nobody knows."""
    page = old.page
    press(page.get_by_role("button", name="Add an exercise").first)
    old.look("pro-pick", scrolls=True)
    if page.evaluate("document.querySelector('.screen').scrollTop"):
        old.failures.append(f"{old.name}: the exercises to choose from don't start at the top")
    old.tap("Make one of your own")
    page.get_by_role("textbox").fill("Tyre flip")
    old.tap("Body")
    old.look("pro-make", scrolls=True)
    old.tap("Add an exercise")
    expect(page.get_by_role("button", name="Tyre flip")).to_be_visible()


def train_own(old: Walk) -> None:
    """Train the first day of the routine."""
    page = old.page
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


def keep_own(old: Walk) -> None:
    """Begin to answer the plan's questions again, and be told that the routine would go."""
    page = old.page
    press(page.get_by_role("button", name=SETTINGS))
    press(page.get_by_role("button", name="Your plan"))
    expect(page.get_by_role("alert")).to_contain_text("replaces your own routine")
    old.look("settings-replan", scrolls=True)
    press(page.locator("[data-back]"))
    expect(page.get_by_role("heading", name="Legs")).to_be_visible()


def fallen(old: Walk) -> None:
    """Sign in to an account that lost a level, with less motion asked for, and see that moment again."""
    page = old.page
    page.emulate_media(reduced_motion="reduce")
    old.tap("I have an account")
    page.get_by_label("Username").fill(f"fallen-{old.name}")
    page.get_by_label("Password").fill(PASSWORD)
    old.tap("Sign in")
    press(page.get_by_role("button", name="Your history"), timeout=20_000)
    press(page.get_by_role("button", name="Levels Level"))
    expect(page.get_by_text("Back to level").first).to_be_visible()
    old.look("levels-lost", scrolls=True)
    # the newest is first
    press(page.get_by_role("button", name="See it again").first)
    expect(page.frame_locator("#mascot").locator(".note")).to_be_visible(timeout=15_000)
    page.wait_for_timeout(1_500)
    old.picture("end-lost")
    press(page.locator(".leave"))
