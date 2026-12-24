#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 16:33:51.339995
Revised: 2026/12/24 09:53:50.154559

Draw the subscription's mascots for Settings, from the mascots' own code, into `crates/ui/mascot/assets/pictures`.

Run it after a change to one of them:
uv run --no-project --with playwright --with pillow python packaging/mascot_pictures.py
"""

import io
import json
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ASSETS = Path(__file__).parent.parent / "crates/ui/mascot/assets"
VOICES = ("stag", "snake", "spiral", "oak", "maze", "torc", "rose", "tetra", "dna")
SIZE = 360


def main() -> None:
    """Draw each one part of the way through its third level."""
    script = (ASSETS / "mascot.js").read_text(encoding="utf-8")
    style = (ASSETS / "mascot.css").read_text(encoding="utf-8")
    words = {"level": "", "adapted": "", "regressed": "", "poke": ""}
    options = {"accent": "#e0443c", "roman": False, "levelMode": "plaque", "sound": False, "words": words}
    where = {"level": 3, "step": 5, "length": 8}
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for voice in VOICES:
            page = browser.new_page(
                viewport={"width": 360, "height": 480}, reduced_motion="reduce", device_scale_factor=3
            )
            config = json.dumps({"mascot": voice} | options | where)
            page.set_content(
                f"<!DOCTYPE html><style>{style}</style><main class='grid' id='grid'></main>"
                f"<script>window.KARTRES={config}</script><script>{script}</script>"
            )
            page.wait_for_timeout(900)
            picture = Image.open(io.BytesIO(page.locator(".stage > svg").first.screenshot()))
            picture.convert("RGB").resize((SIZE, SIZE), Image.Resampling.LANCZOS).save(
                ASSETS / f"pictures/{voice}.webp", quality=82
            )
        browser.close()


if __name__ == "__main__":
    main()
