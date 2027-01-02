from __future__ import annotations

import argparse
import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops
from playwright.sync_api import Browser, Page, Playwright, sync_playwright

ROOT = Path(__file__).resolve().parents[2]

NAVIGATE = (ROOT / "services/plot/interaction/assets/navigate.js").read_text(encoding="utf-8")

VIEWPORT = {"width": 1000, "height": 700}

STRONG = 48

SETTLED_MS = 700

STILL = "() => document.getAnimations().every((one) => one.playState !== 'running')"

STRONG_SHARE = 1.5

SPOTS = tuple((across / 10, down / 8) for across in range(1, 10) for down in range(1, 8))

TIP = """() => {
    const tip = document.getElementById("sp-tip");

    return tip && tip.classList.contains("sp-vis") ? tip.innerText : "";
}"""

REPAINT_MS = 300

FADE = "(value) => { document.documentElement.style.opacity = value; }"


@dataclass(frozen=True, slots=True)
class Pair:
    name: str
    svg: Page
    canvas: Page

    def both(self, act: Callable[[Page], object]) -> tuple[object, object]:
        return act(self.svg), act(self.canvas)


Check = Callable[[Pair], Iterator[str]]

CHECKS: dict[str, Check] = {}


def register(check: Check) -> Check:
    CHECKS[check.__name__] = check

    return check


def settle(page: Page) -> None:
    page.wait_for_timeout(SETTLED_MS)
    page.wait_for_function(STILL)
    page.wait_for_timeout(SETTLED_MS)


def picture(page: Page) -> Image.Image:
    for opacity in ("0.999", ""):
        page.evaluate(FADE, opacity)
        page.wait_for_timeout(REPAINT_MS)

    return Image.open(BytesIO(page.screenshot())).convert("RGB")


def distance(first: Image.Image, second: Image.Image) -> float:
    counts = ImageChops.difference(first, second).convert("L").histogram()

    return 100 * sum(counts[STRONG:]) / sum(counts)


def spot(page: Page, across: float, down: float) -> tuple[float, float]:
    box = page.locator("svg").first.bounding_box()

    return box["x"] + box["width"] * across, box["y"] + box["height"] * down


def compared(pair: Pair, when: str) -> Iterator[str]:
    share = distance(*pair.both(picture))

    print(f"  {pair.name} {when}: {share:.3f}% of pixels differ strongly", flush=True)

    if share > STRONG_SHARE:
        yield f"{when}: {share:.2f}% of pixels differ strongly"


@register
def rest(pair: Pair) -> Iterator[str]:
    yield from compared(pair, "at rest")


@register
def hover(pair: Pair) -> Iterator[str]:
    shown = 0

    for place in SPOTS:

        def read(page: Page) -> str:
            page.mouse.move(*spot(page, *place))
            page.wait_for_timeout(60)

            return page.evaluate(TIP)

        svg, canvas = pair.both(read)
        shown += bool(svg)

        if svg != canvas:
            yield f"tooltip at {place}: {svg!r} became {canvas!r}"

    print(f"  {pair.name} hover: {shown} of {len(SPOTS)} places show a tooltip")


@register
def pin(pair: Pair) -> Iterator[str]:
    def click(page: Page) -> str:
        page.mouse.click(*spot(page, 0.35, 0.6))
        page.mouse.move(2, 2)
        page.wait_for_timeout(60)
        text = page.evaluate(TIP)
        page.keyboard.press("Escape")

        return text

    svg, canvas = pair.both(click)

    if svg != canvas:
        yield f"pinned tooltip: {svg!r} became {canvas!r}"


@register
def keyboard(pair: Pair) -> Iterator[str]:
    def walk(page: Page) -> list[str]:
        page.evaluate("() => document.querySelector('[data-idx][tabindex=\"0\"]').focus()")
        texts = [page.evaluate(TIP)]

        for key in ("ArrowRight", "ArrowRight", "End", "Home"):
            page.keyboard.press(key)
            texts.append(page.evaluate(TIP).splitlines()[0])

        page.evaluate("() => document.activeElement.blur()")

        return texts

    svg, canvas = pair.both(walk)

    if svg[0] != canvas[0]:
        yield f"focused tooltip: {svg[0]!r} became {canvas[0]!r}"

    print(f"  {pair.name} keyboard: {svg[1:]} and {canvas[1:]}")


@register
def zoom(pair: Pair) -> Iterator[str]:
    def closer(page: Page) -> None:
        if not page.evaluate("() => !!window.__spNavigate"):
            page.add_script_tag(content=NAVIGATE)

        page.mouse.move(*spot(page, 0.4, 0.5))

        for _ in range(12):
            page.mouse.wheel(0, -100)

        page.mouse.move(2, 2)
        settle(page)

    def reset(page: Page) -> None:
        page.evaluate("() => __spNavigate.reset()")
        settle(page)

    for when in ("zoomed in", "zoomed in further"):
        pair.both(closer)
        yield from compared(pair, when)

    pair.both(reset)

    yield from compared(pair, "after leaving the zoom")


@register
def legend(pair: Pair) -> Iterator[str]:
    def press(page: Page) -> bool:
        entry = page.locator("[data-legend]")

        if not entry.count():
            return False

        entry.nth(1).click()
        page.mouse.move(2, 2)
        settle(page)

        return True

    for when in ("after a legend click", "after a second one"):
        if any(pair.both(press)):
            yield from compared(pair, when)


def opened(browser: Browser, path: Path, errors: list[str]) -> Page:
    page = browser.new_page(viewport=VIEWPORT, device_scale_factor=1)

    page.on("pageerror", lambda error: errors.append(f"{path.name}: {error}"))
    page.goto(path.as_uri(), wait_until="load")
    settle(page)

    return page


def failures(playwright: Playwright, folder: Path, keep: Path | None) -> Iterator[str]:
    for path in sorted(folder.glob("*__svg.html")):
        name = path.stem.removesuffix("__svg")
        browser = playwright.chromium.launch()
        errors: list[str] = []
        pair = Pair(
            name,
            opened(browser, path, errors),
            opened(browser, folder / f"{name}__canvas.html", errors),
        )

        if keep:
            keep.mkdir(parents=True, exist_ok=True)
            pair.svg.screenshot(path=keep / f"{name}__svg.png")
            pair.canvas.screenshot(path=keep / f"{name}__canvas.png")

        for check in CHECKS.values():
            yield from (f"{name}: {found}" for found in check(pair))

        yield from errors

        browser.close()


def main() -> int:
    parser = argparse.ArgumentParser(description="Large charts look and act as in SVG")
    parser.add_argument("pages", type=Path)
    parser.add_argument("--keep", type=Path, help="keep the screenshots in this folder")
    arguments = parser.parse_args()

    with sync_playwright() as playwright:
        found = list(failures(playwright, arguments.pages.resolve(), arguments.keep))

    for line in found:
        print(line, file=sys.stderr)

    return int(bool(found))


if __name__ == "__main__":
    sys.exit(main())
