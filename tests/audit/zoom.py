from __future__ import annotations

import asyncio
import json
import os
import sys
from collections import Counter
from contextlib import suppress
from dataclasses import asdict, dataclass, field
from pathlib import Path

from playwright.async_api import Browser, Page, async_playwright

from gestures import zooming


SETTINGS = {
    "viewport": {"width": 1300, "height": 900},
    "workers": int(os.environ.get("SERA_AUDIT_WORKERS", "4")),
    "batch": 60,
    "settle_ms": 900,
    "rest_ms": 350,
    "slack": 1e-6,
}

FLAT = """() => !!document.querySelector('svg')
  && !document.querySelector('canvas,.c3w')"""

STATE = """() => {
  const svg = document.querySelector('svg');
  const area = svg.getBoundingClientRect();
  const text = svg.getAttribute('viewBox');
  const nav = window.__spNavigate;

  return {
    text,
    box: nav ? nav.box() || nav.open().full : null,
    full: nav ? nav.open().full : null,
    drawing: svg.outerHTML.replace(/ style=""/g, ''),
    area: [area.x, area.y, area.width, area.height],
    hidden: [...svg.querySelectorAll('[data-idx]')].filter(e => e.style.display === 'none').length,
  };
}"""

DRAWN = """() => [...document.querySelectorAll('body *')].filter(el => {
  const css = getComputedStyle(el);
  return !el.closest('svg') && css.position === 'absolute' && css.display !== 'none'
    && css.opacity !== '0' && css.borderStyle !== 'none';
}).length"""


@dataclass(frozen=True, slots=True)
class Outcome:
    page: str
    broken: list[str] = field(default_factory=list)


def inside(view: list[float], home: list[float]) -> bool:
    slack = SETTINGS["slack"] * max(home[2:])

    return all(
        view[i] >= home[i] - slack and view[i] + view[i + 2] <= home[i] + home[i + 2] + slack
        for i in (0, 1)
    )


class Inspector:
    def __init__(self, browser: Browser, script: str) -> None:
        self.browser = browser
        self.script = script

    async def inspect(self, path: Path) -> Outcome | None:
        page = await self.browser.new_page(viewport=SETTINGS["viewport"])
        errors: list[str] = []
        page.on("pageerror", lambda error: errors.append(str(error)))

        try:
            await page.goto(path.resolve().as_uri())
            await page.wait_for_timeout(SETTINGS["settle_ms"])

            if not await page.evaluate(FLAT):
                return None

            broken = await self.plain(page) + await self.zoomed(page)

            return Outcome(path.stem, broken + errors[:1])
        except Exception as error:
            return Outcome(path.stem, [f"check failed: {error!r}"[:200]])
        finally:
            with suppress(Exception):
                await page.close()

    async def plain(self, page: Page) -> list[str]:
        home = await page.evaluate(STATE)
        before = await page.evaluate(DRAWN)

        await self.press(page, home["area"], (0.2, 0.2), (0.7, 0.7))
        during = await page.evaluate(DRAWN)

        await page.mouse.up()
        after = await page.evaluate(STATE)

        rules = {
            "a drag draws a box": during <= before,
            "a drag changes the view": after["text"] == home["text"],
            "a drag hides marks": after["hidden"] == home["hidden"],
        }

        return [name for name, holds in rules.items() if not holds]

    async def zoomed(self, page: Page) -> list[str]:
        await page.add_script_tag(content=self.script)

        home = await self.rest(page)
        x, y = self.at(home["area"], (0.3, 0.6))
        await page.mouse.move(x, y)

        wide = await self.wheel(page, 100, 6)
        near = await self.wheel(page, -100, 6)

        await self.press(page, home["area"], (0.1, 0.1), (0.9, 0.9))
        await page.mouse.up()
        moved = await page.evaluate(STATE)

        await page.mouse.move(x, y)
        back = await self.wheel(page, 100, 12)

        await self.wheel(page, -100, 4)
        await page.mouse.dblclick(*self.at(home["area"], (0.01, 0.01)))
        reset = await self.rest(page)

        views = [state["box"] for state in (wide, near, moved, back)]
        full = home["full"]

        rules = {
            "the view leaves the chart": all(inside(view, full) for view in views),
            "the wheel does not zoom in": near["box"][2] < full[2],
            "zooming out does not end on the whole chart": abs(back["box"][2] - full[2]) < 1e-3,
            "a double click does not reset the chart": reset["drawing"] == home["drawing"],
        }

        return [name for name, holds in rules.items() if not holds]

    async def rest(self, page: Page) -> dict:
        await page.mouse.move(1, 1)
        await page.wait_for_timeout(SETTINGS["rest_ms"])

        return await page.evaluate(STATE)

    async def wheel(self, page: Page, by: int, times: int) -> dict:
        for _ in range(times):
            await page.mouse.wheel(0, by)

        await page.wait_for_timeout(80)

        return await page.evaluate(STATE)

    async def press(
        self,
        page: Page,
        area: list[float],
        start: tuple[float, float],
        end: tuple[float, float],
    ) -> None:
        await page.mouse.move(*self.at(area, start))
        await page.mouse.down()
        await page.mouse.move(*self.at(area, end), steps=4)

    @staticmethod
    def at(area: list[float], share: tuple[float, float]) -> tuple[float, float]:
        width, height = SETTINGS["viewport"].values()

        return (
            area[0] + min(area[2], width - area[0]) * share[0],
            area[1] + min(area[3], height - area[1]) * share[1],
        )


async def survey(
    paths: list[Path],
    script: str,
    kind: type[Inspector] = Inspector,
) -> list[Outcome]:
    found: list[Outcome | None] = []
    size = SETTINGS["batch"]

    async with async_playwright() as playwright:
        for start in range(0, len(paths), size):
            gate = asyncio.Semaphore(SETTINGS["workers"])
            browser = await playwright.chromium.launch()
            inspector = kind(browser, script)

            async def guarded(path: Path) -> Outcome | None:
                async with gate:
                    return await inspector.inspect(path)

            found += await asyncio.gather(*map(guarded, paths[start : start + size]))

            with suppress(Exception):
                await browser.close()

    return [outcome for outcome in found if outcome]


def main(
    folder: Path,
    names: list[str],
    script: str,
    kind: type[Inspector] = Inspector,
    title: str = "zoom",
    sound: str = "stay in their frame",
) -> int:
    paths = [
        path
        for path in sorted(folder.glob("*.html"))
        if not names or path.stem in names or path.stem.split("__")[0] in names
    ]

    outcomes = asyncio.run(survey(paths, script, kind))

    if not outcomes:
        print(f"no page drawn in SVG in {folder}", file=sys.stderr)
        return 2

    report = json.dumps([asdict(outcome) for outcome in outcomes], indent=1)
    (folder / f"{title}.json").write_text(report, encoding="utf-8")

    lost = [outcome for outcome in outcomes if outcome.broken]
    reasons = Counter(reason for outcome in lost for reason in outcome.broken)

    print(f"{title}: {len(outcomes) - len(lost)} of {len(outcomes)} SVG variants {sound}")

    for reason, count in reasons.most_common():
        print(f"  {count:3} {reason}")

    for outcome in lost:
        print(f"  {outcome.page}: {', '.join(outcome.broken)}")

    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), sys.argv[2:], zooming()))
