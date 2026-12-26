from __future__ import annotations

import asyncio
import io
import json
import os
import sys
from collections import Counter
from collections.abc import Iterator
from contextlib import suppress
from dataclasses import asdict, dataclass
from enum import Enum
from pathlib import Path

from PIL import Image, ImageChops
from playwright.async_api import Browser, Page, Playwright, async_playwright


HERE = Path(__file__).resolve().parent

PROBE = (HERE / "hover_probe.js").read_text(encoding="utf-8")

SETTINGS = {
    "viewport": {"width": 1300, "height": 900},
    "workers": int(os.environ.get("SERA_AUDIT_WORKERS", "4")),
    "batch": 60,
    "attempts": 3,
    "marks": 3,
    "contrast": 8,
    "band": 3,
    "filled": 0.25,
}

Point = tuple[float, float]


class Verdict(str, Enum):
    SHADED = "shaded"
    GREW = "grew"
    UNCHANGED = "unchanged"
    NO_MARK = "no mark"
    ERROR = "error"


FAILURES = {Verdict.GREW, Verdict.UNCHANGED, Verdict.ERROR}


@dataclass(frozen=True, slots=True)
class Outcome:
    page: str
    verdict: Verdict
    detail: str = ""


@dataclass(frozen=True, slots=True)
class Shift:
    changed: int
    spread: int

    @classmethod
    def between(
        cls,
        before: Image.Image,
        after: Image.Image,
        spot: Point,
        box: list[float] | None,
    ) -> Shift:
        blank = Image.new("RGB", before.size, before.getpixel((1, 1)))

        delta = cls.mask(before, after)
        drawn = cls.mask(before, blank)
        spread = ImageChops.multiply(delta, ImageChops.invert(drawn))
        hidden = drawn.getpixel((round(spot[0]), round(spot[1]))) == 0

        if box:
            spread = ImageChops.multiply(spread, cls.band(before.size, box))
            hidden = cls.count(spread) < SETTINGS["filled"] * cls.count(cls.band(before.size, box))

        return cls(
            changed=cls.count(delta),
            spread=0 if hidden else cls.count(spread),
        )

    @staticmethod
    def band(size: tuple[int, int], box: list[float]) -> Image.Image:
        x, y, width, height = box
        inner = (int(x), int(y), int(x + width) + 1, int(y + height) + 1)
        reach = SETTINGS["band"]

        mask = Image.new("L", size, 0)
        mask.paste(255, (inner[0] - reach, inner[1] - reach, inner[2] + reach, inner[3] + reach))
        mask.paste(0, inner)

        return mask

    @staticmethod
    def mask(a: Image.Image, b: Image.Image) -> Image.Image:
        red, green, blue = ImageChops.difference(a, b).split()
        strongest = ImageChops.lighter(ImageChops.lighter(red, green), blue)

        return strongest.point(lambda v: 255 if v >= SETTINGS["contrast"] else 0)

    @staticmethod
    def count(mask: Image.Image) -> int:
        return mask.histogram()[255]


class Surface:
    async def spots(self, page: Page) -> list[Point]:
        raise NotImplementedError

    async def box(self, page: Page, spot: Point) -> list[float] | None:
        return None


class Vector(Surface):
    async def spots(self, page: Page) -> list[Point]:
        found = await page.evaluate("n => __spHover.targets(n)", SETTINGS["marks"])

        return [tuple(spot) for spot in found]

    async def box(self, page: Page, spot: Point) -> list[float] | None:
        return await page.evaluate("([x, y]) => __spHover.box(x, y)", list(spot))


class Raster(Surface):
    async def spots(self, page: Page) -> list[Point]:
        frame = await page.evaluate("() => __spHover.canvas()")

        if frame is None:
            return []

        quick = await page.evaluate("() => __spHover.scan()")

        if quick is not None:
            return [tuple(quick)]

        for spot in self.grid(*frame):
            await page.mouse.move(*spot)

            if await self.settled(page):
                return [spot]

        return []

    @staticmethod
    def grid(x: float, y: float, width: float, height: float) -> Iterator[Point]:
        for row in range(2, 11):
            for column in range(2, 15):
                yield x + width * column / 16, y + height * row / 12

    @staticmethod
    async def settled(page: Page) -> bool:
        if not await page.evaluate("() => __spHover.tipped()"):
            return False

        await page.wait_for_timeout(90)

        return await page.evaluate("() => __spHover.tipped()")


SURFACES: tuple[Surface, ...] = (Vector(), Raster())


class Inspector:
    def __init__(self, browser: Browser) -> None:
        self.browser = browser

    async def inspect(self, path: Path) -> Outcome:
        try:
            page = await self.browser.new_page(viewport=SETTINGS["viewport"])
        except Exception as error:
            return Outcome(path.stem, Verdict.ERROR, repr(error)[:200])

        try:
            await page.goto(path.resolve().as_uri())
            await page.evaluate(PROBE)
            await page.evaluate("() => __spHover.hide()")
            await page.wait_for_timeout(150)

            return await self.judge(page, path.stem)
        except Exception as error:
            return Outcome(path.stem, Verdict.ERROR, repr(error)[:200])
        finally:
            with suppress(Exception):
                await page.close()

    async def judge(self, page: Page, name: str) -> Outcome:
        for surface in SURFACES:
            spots = await surface.spots(page)

            if spots:
                return await self.compare(page, name, surface, spots)

        return Outcome(name, Verdict.NO_MARK)

    async def compare(
        self,
        page: Page,
        name: str,
        surface: Surface,
        spots: list[Point],
    ) -> Outcome:
        shifts = []

        for spot in spots:
            await page.mouse.move(1, 1)
            await page.wait_for_timeout(120)

            still = await self.shot(page)
            rest = await surface.box(page, spot)

            await page.mouse.move(*spot)
            await page.wait_for_timeout(160)

            live = await surface.box(page, spot)

            if rest and live and any(abs(a - b) > 0.5 for a, b in zip(rest, live)):
                return Outcome(name, Verdict.GREW, f"mark box changed at {spot}")

            shifts.append(Shift.between(still, await self.shot(page), spot, rest))

        detail = " ".join(f"{s.changed}/{s.spread}" for s in shifts)

        if any(s.changed == 0 for s in shifts):
            return Outcome(name, Verdict.UNCHANGED, detail)

        if any(s.spread > max(6, 0.02 * s.changed) for s in shifts):
            return Outcome(name, Verdict.GREW, detail)

        return Outcome(name, Verdict.SHADED, detail)

    @staticmethod
    async def shot(page: Page) -> Image.Image:
        return Image.open(io.BytesIO(await page.screenshot())).convert("RGB")


async def sweep(playwright: Playwright, paths: list[Path]) -> list[Outcome]:
    gate = asyncio.Semaphore(SETTINGS["workers"])
    browser = await playwright.chromium.launch()
    inspector = Inspector(browser)

    async def guarded(path: Path) -> Outcome:
        async with gate:
            return await inspector.inspect(path)

    try:
        return await asyncio.gather(*map(guarded, paths))
    finally:
        with suppress(Exception):
            await browser.close()


async def survey(paths: list[Path]) -> list[Outcome]:
    found: dict[str, Outcome] = {}
    size = SETTINGS["batch"]

    async with async_playwright() as playwright:
        for start in range(0, len(paths), size):
            pending = paths[start : start + size]

            for _ in range(SETTINGS["attempts"]):
                outcomes = await sweep(playwright, pending)
                found.update((o.page, o) for o in outcomes)
                pending = [p for p in pending if found[p.stem].verdict is Verdict.ERROR]

                if not pending:
                    break

            print(f"hover: {len(found)}/{len(paths)}", file=sys.stderr, flush=True)

    return list(found.values())


def main(folder: Path) -> int:
    paths = sorted(folder.glob("*.html"))

    if not paths:
        print(f"no page in {folder}", file=sys.stderr)
        return 2

    outcomes = asyncio.run(survey(paths))
    tally = Counter(o.verdict.value for o in outcomes)
    failures = [o for o in outcomes if o.verdict in FAILURES]

    report = json.dumps([asdict(o) for o in outcomes], indent=1)
    (folder / "hover.json").write_text(report, encoding="utf-8")

    silent = sorted(o.page for o in outcomes if o.verdict is Verdict.NO_MARK)

    print(f"hover: {len(outcomes)} pages, {dict(tally)}")
    print(f"  no mark to hover: {', '.join(silent) or 'none'}")

    for outcome in failures:
        print(f"  {outcome.page}: {outcome.verdict.value} {outcome.detail}")

    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))
