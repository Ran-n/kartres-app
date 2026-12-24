#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:22:56.939914
Revised: 2026/12/24 20:02:25.927500

Draw the app's icons from the logo, `packaging/icons/logo.svg`: a barbell woven as one ribbon, rising.

Writes `packaging/icons/icon.png` (1024 px, the logo inside the circle every Android launcher keeps) and
`packaging/icons/kartres.ico` (the logo filling it, for Windows and the browser's tab).

Run it after a change to the logo: uv run --no-project --with playwright --with pillow python packaging/icons/draw.py
"""

import io
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
BACKGROUND = "#1b1a19"
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def logo() -> Image.Image:
    """The logo alone, on nothing, cut to its edges."""
    drawing = (HERE / "logo.svg").read_text(encoding="utf-8")
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 512, "height": 512}, device_scale_factor=4)
        page.set_content(f"<!DOCTYPE html><style>body{{margin:0}}</style>{drawing}")
        shot = page.screenshot(omit_background=True)
        browser.close()
    picture = Image.open(io.BytesIO(shot)).convert("RGBA")
    return picture.crop(picture.getchannel("A").getbbox())


def on_square(figure: Image.Image, size: int, part: float) -> Image.Image:
    """The figure in the middle of a square, taking `part` of its side."""
    side = round(size * part)
    small = figure.resize((side, round(side * figure.height / figure.width)), Image.Resampling.LANCZOS)
    square = Image.new("RGBA", (size, size), BACKGROUND)
    square.alpha_composite(small, ((size - small.width) // 2, (size - small.height) // 2))
    return square.convert("RGB")


def main() -> None:
    """Draw both."""
    figure = logo()
    on_square(figure, 1024, 0.55).save(HERE / "icon.png", optimize=True)
    on_square(figure, 256, 0.94).save(HERE / "kartres.ico", sizes=[(s, s) for s in SIZES])


if __name__ == "__main__":
    main()
