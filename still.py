import json
import os
import shutil
import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

SIDES = ("base", "scene")
charts = [
    (family["name"], variant["key"], variant["default"])
    for family in json.loads(subprocess.run(["engines/engine-base/engine", "--catalog"], capture_output=True, check=True).stdout)
    if family["kind"] == "3d"
    for variant in family["variants"]
    if variant["demo"]
]


def draw(side, family, variant):
    folder = Path("pages") / side
    folder.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [f"engines/engine-{side}/engine", "--case", family, variant, "10000", "0"],
        env={**os.environ, "SERA_AUDIT_HTML": str(folder)},
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=True,
    )
    return folder / f"{family}__{variant}__10k.html"


def picture(browser, path):
    page = browser.new_page(viewport={"width": 1000, "height": 700})
    page.goto(path.resolve().as_uri())
    page.wait_for_timeout(700)
    shot = Image.open(BytesIO(page.screenshot())).convert("RGB")
    page.close()
    return shot


differ = {"scene": [], "control": []}

with sync_playwright() as p:
    browser = p.chromium.launch()

    for family, variant, default in charts:
        base, scene = (draw(side, family, variant) for side in SIDES)

        if not base.exists():
            continue

        first = picture(browser, base)

        for name, path in (("scene", scene), ("control", base)):
            if ImageChops.difference(first, picture(browser, path)).getbbox():
                differ[name].append(f"{family}/{variant}")

        for side, path in zip(SIDES, (base, scene)):
            if default:
                Path("gpu", side).mkdir(parents=True, exist_ok=True)
                shutil.copy(path, Path("gpu", side))
            path.unlink()

    browser.close()

print(len(charts), "charts; different at rest:", {name: (len(found), found[:20]) for name, found in differ.items()})
