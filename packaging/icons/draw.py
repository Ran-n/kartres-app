#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:22:56.939914
Revised: 2026/12/23 18:22:56.939914

Draw the app's icon, the wheel part of the way through its cycle, from the mascot's own code.

Writes `packaging/icons/icon.png` (1024 px, the wheel inside the circle every Android launcher keeps) and
`packaging/icons/kartres.ico` (the wheel filling it, for Windows and the browser's tab).

Run it after a change to the wheel: uv run --no-project --with playwright --with pillow python packaging/icons/draw.py
"""

import io
import json
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1] / "crates/ui/mascot/assets"
BACKGROUND = "#1b1a19"
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
# the guide rings round the wheel say nothing at an icon's size
BARE = """() => { const svg = document.querySelector('.stage > svg');
  document.querySelector('style').append(`*{background:none!important}`);
  for (const ring of svg.querySelectorAll('circle, path')) {
    const dashed = getComputedStyle(ring).strokeDasharray !== 'none';
    if (dashed && ring.getAttribute('pathLength') !== '100') ring.style.opacity = 0;
  }
  }"""


def wheel() -> Image.Image:
    """The wheel alone, on nothing, cut to its edges."""
    config = {
        "mascot": "wheel",
        "accent": "#e0443c",
        "roman": False,
        "levelMode": "plaque",
        "sound": False,
        "words": {"level": "", "adapted": "", "regressed": "", "poke": ""},
        "level": 3,
        "step": 5,
        "length": 8,
    }
    script, style = ((ASSETS / f"mascot.{kind}").read_text(encoding="utf-8") for kind in ("js", "css"))
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 360, "height": 480}, reduced_motion="reduce", device_scale_factor=6)
        page.set_content(
            f"<!DOCTYPE html><style>{style}</style><main class='grid' id='grid'></main>"
            f"<script>window.KARTRES={json.dumps(config)}</script><script>{script}</script>"
        )
        page.wait_for_timeout(900)
        page.evaluate(BARE)
        shot = page.locator(".stage > svg").first.screenshot(omit_background=True)
        browser.close()
    picture = Image.open(io.BytesIO(shot)).convert("RGBA")
    return picture.crop(picture.getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox())


def on_square(figure: Image.Image, size: int, part: float) -> Image.Image:
    """The figure in the middle of a square, taking `part` of its side."""
    side = round(size * part)
    small = figure.resize((side, round(side * figure.height / figure.width)), Image.Resampling.LANCZOS)
    square = Image.new("RGBA", (size, size), BACKGROUND)
    square.alpha_composite(small, ((size - small.width) // 2, (size - small.height) // 2))
    return square.convert("RGB")


def main() -> None:
    """Draw both."""
    figure = wheel()
    on_square(figure, 1024, 0.6).save(HERE / "icon.png", optimize=True)
    on_square(figure, 256, 0.94).save(HERE / "kartres.ico", sizes=[(s, s) for s in SIZES])


if __name__ == "__main__":
    main()
