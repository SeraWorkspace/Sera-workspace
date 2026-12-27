from __future__ import annotations

import asyncio
import json
import os
import re
import sys
from collections import Counter
from collections.abc import Callable
from contextlib import suppress
from dataclasses import asdict, dataclass, field
from pathlib import Path

from playwright.async_api import Browser, Page, Playwright, async_playwright


HERE = Path(__file__).resolve().parent

PROBE = (HERE / "toggle_probe.js").read_text(encoding="utf-8")

SETTINGS = {
    "viewport": {"width": 1300, "height": 900},
    "workers": int(os.environ.get("SERA_AUDIT_WORKERS", "4")),
    "batch": 60,
    "settle_ms": 1000,
    "rapid_ms": 40,
}

LEGENDS = ("<g data-legend", "__sp_legend_pos__=", "hidden[gi]=!hidden[gi]")

Shape = tuple[str, str | None, str, str]
State = list[Shape]


@dataclass(frozen=True, slots=True)
class Trial:
    home: State
    alone: list[State]
    orders: list[State]
    empty: State
    back: State
    errors: list[str]


@dataclass(frozen=True, slots=True)
class Outcome:
    page: str
    items: int
    broken: list[str] = field(default_factory=list)


Rule = Callable[[Trial], bool]

RULES: dict[str, Rule] = {}


def rule(name: str) -> Callable[[Rule], Rule]:
    def register(check: Rule) -> Rule:
        RULES[name] = check
        return check

    return register


def of(state: State, role: str) -> State:
    return [shape for shape in state if shape[0] == role]


def style(state: State) -> set[int]:
    texts = [shape[3] for shape in of(state, "tick")]
    numbers = [t for t in texts if re.fullmatch(r"-?[\d,]+(\.\d+)?[kM%]?", t)]

    return {len(t.partition(".")[2].rstrip("kM%")) for t in numbers}


@rule("the hidden item stays")
def leaves(trial: Trial) -> bool:
    return all(len(of(s, "mark")) < len(of(trial.home, "mark")) for s in trial.alone)


@rule("the others keep their place")
def follows(trial: Trial) -> bool:
    home = {tuple(shape) for shape in of(trial.home, "mark")}
    left = [shape for s in trial.alone for shape in of(s, "mark")]
    owned = any(shape[1] is not None for shape in left)

    return not owned or any(tuple(shape) not in home for shape in left)


@rule("the result depends on the click order")
def commutes(trial: Trial) -> bool:
    return all(state == trial.orders[0] for state in trial.orders)


@rule("showing everything does not restore the original")
def restores(trial: Trial) -> bool:
    return trial.back == trial.home


@rule("the tick style is lost")
def keeps_ticks(trial: Trial) -> bool:
    plain = style(trial.home)

    return all(len(style(s)) <= max(1, len(plain)) for s in [*trial.alone, *trial.orders])


@rule("hiding everything leaves marks")
def empties(trial: Trial) -> bool:
    return not [shape for shape in of(trial.empty, "mark") if shape[1] is not None]


@rule("the page raises an error")
def quiet(trial: Trial) -> bool:
    return not trial.errors


class Inspector:
    def __init__(self, browser: Browser) -> None:
        self.browser = browser

    async def inspect(self, path: Path) -> Outcome:
        page = await self.browser.new_page(viewport=SETTINGS["viewport"])
        errors: list[str] = []
        page.on("pageerror", lambda error: errors.append(str(error)))

        try:
            await page.add_init_script(PROBE)
            await page.goto(path.resolve().as_uri())
            await page.wait_for_timeout(SETTINGS["settle_ms"])

            count = len(await page.evaluate("() => __spToggle.names()"))

            if count == 0:
                return Outcome(path.stem, 0)

            trial = await self.trial(page, count, errors)
            broken = [name for name, holds in RULES.items() if not holds(trial)]

            return Outcome(path.stem, count, broken)
        except Exception as error:
            return Outcome(path.stem, 0, [f"check failed: {error!r}"[:200]])
        finally:
            with suppress(Exception):
                await page.close()

    async def trial(self, page: Page, count: int, errors: list[str]) -> Trial:
        home = await self.state(page)
        alone = []

        for item in range(min(count, 8)):
            alone.append(await self.after(page, [item]))
            await self.after(page, [item])

        most = list(range(count - 1)) or [0]
        orders = []

        for order in (most, most[::-1], most[1::2] + most[::2]):
            orders.append(await self.after(page, order))
            await self.after(page, order[1:] + order[:1])

        empty = await self.after(page, list(range(count)))
        back = await self.after(page, list(range(count))[::-1])

        return Trial(home, alone, orders, empty, back, errors)

    async def after(self, page: Page, clicks: list[int]) -> State:
        for item in clicks:
            await page.evaluate("i => __spToggle.click(i)", item)
            await page.wait_for_timeout(SETTINGS["rapid_ms"])

        await page.wait_for_timeout(SETTINGS["settle_ms"])

        return await self.state(page)

    @staticmethod
    async def state(page: Page) -> State:
        return await page.evaluate("() => __spToggle.state()")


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
    outcomes: list[Outcome] = []
    size = SETTINGS["batch"]

    async with async_playwright() as playwright:
        for start in range(0, len(paths), size):
            outcomes += await sweep(playwright, paths[start : start + size])

    return outcomes


def legended(path: Path) -> bool:
    html = path.read_text(encoding="utf-8")

    return any(mark in html for mark in LEGENDS)


def wanted(page: str, names: list[str]) -> bool:
    return not names or page in names or page.split("__")[0] in names


def main(folder: Path, names: list[str]) -> int:
    paths = [
        path
        for path in sorted(folder.glob("*.html"))
        if wanted(path.stem, names) and legended(path)
    ]

    if not paths:
        print(f"no page with a legend in {folder}", file=sys.stderr)
        return 2

    outcomes = asyncio.run(survey(paths))
    report = json.dumps([asdict(o) for o in outcomes], indent=1)
    (folder / "toggle.json").write_text(report, encoding="utf-8")

    sound = {o.page for o in outcomes if not o.broken}
    reasons = Counter(reason for o in outcomes for reason in o.broken)

    print(f"toggle: {len(sound)} of {len(outcomes)} variants with a legend are sound")

    for reason, count in reasons.most_common():
        print(f"  {count:3} {reason}")

    lost = [o for o in outcomes if o.broken]

    for outcome in lost:
        print(f"  {outcome.page}: {', '.join(outcome.broken)}")

    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), sys.argv[2:]))
