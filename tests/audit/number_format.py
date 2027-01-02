from __future__ import annotations

import asyncio
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path

from playwright.async_api import Page, Playwright, async_playwright

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "bindings" / "chart_methods" / "js.rs"

CONSTANT = re.compile(r"SP_NUMBER_FORMAT_JS: &str = concat!\((.*?)\n\);", re.DOTALL)
LITERAL = re.compile(r'^\s*(".*"),$', re.MULTILINE)

ANSWER_SECONDS = 20
ENTRANCE_MS = 900
SETTLE_MS = 300

MARKS = "svg rect[data-idx], svg circle[data-idx]"

WRITE = """texts => {
  const tip = document.getElementById('sp-tip');
  tip.innerHTML = texts.map(text => `<b>${text}</b>`).join('');
}"""

READ = "() => [...document.querySelectorAll('#sp-tip b')].map(node => node.textContent)"

SHOWN = "() => document.getElementById('sp-tip').classList.contains('sp-vis')"


@dataclass(frozen=True, slots=True)
class Style:
    locale: str | None
    sep: str | None
    expected: tuple[str, ...]

    @property
    def name(self) -> str:
        return f"locale {self.locale}, separator {self.sep!r}"

    def script(self) -> str:
        settings = json.dumps({"locale": self.locale, "sep": self.sep})

        return f"window.__sp_number_format__={settings};{formatter()};"


WRITTEN = ("42", "42.50", "12345", "1234567.25")

STYLES = (
    Style(None, " ", ("42", "42.50", "12 345", "1 234 567.25")),
    Style(None, ".", ("42", "42.50", "12.345", "1.234.567.25")),
    Style(None, "", ("42", "42.50", "12345", "1234567.25")),
    Style(None, "'", ("42", "42.50", "12'345", "1'234'567.25")),
    Style("en-US", None, ("42", "42.50", "12,345", "1,234,567.25")),
    Style("de-DE", None, ("42", "42,50", "12.345", "1.234.567,25")),
    Style("fr-FR", " ", ("42", "42,50", "12 345", "1 234 567,25")),
)


def formatter() -> str:
    found = CONSTANT.search(SOURCE.read_text(encoding="utf-8"))

    if not found:
        raise SystemExit(f"no number formatter in {SOURCE.name}")

    return "".join(json.loads(line) for line in LITERAL.findall(found[1]))


async def point_at(page: Page, box: dict[str, float]) -> None:
    x = box["x"] + box["width"] / 2
    y = box["y"] + box["height"] / 2

    await page.mouse.move(x, y)
    await page.mouse.move(x + 2, y + 2)


async def judge(page: Page, path: Path, style: Style) -> str | None:
    await page.goto(path.as_uri(), wait_until="load")
    await page.add_script_tag(content=style.script())
    await page.wait_for_timeout(ENTRANCE_MS)
    await point_at(page, await page.locator(MARKS).first.bounding_box())
    await page.wait_for_timeout(SETTLE_MS)

    if not await page.evaluate(SHOWN):
        return "no tooltip on hover"

    await page.evaluate(WRITE, list(WRITTEN))
    await page.wait_for_timeout(SETTLE_MS)

    shown = tuple(await page.evaluate(READ))

    return None if shown == style.expected else f"{shown} instead of {style.expected}"


async def inspect(playwright: Playwright, path: Path, style: Style) -> str | None:
    browser = await playwright.chromium.launch()

    try:
        page = await browser.new_page()

        return await asyncio.wait_for(judge(page, path, style), ANSWER_SECONDS)
    except asyncio.TimeoutError:
        return f"the page stops answering for {ANSWER_SECONDS} s"
    finally:
        await browser.close()


async def survey(path: Path) -> list[str]:
    faults = []

    async with async_playwright() as playwright:
        for style in STYLES:
            fault = await inspect(playwright, path, style)
            print(f"{style.name}: {fault or 'formatted once'}", flush=True)

            if fault:
                faults.append(fault)

    return faults


def main(path: Path) -> int:
    return int(bool(asyncio.run(survey(path))))


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]) / "bar__basic.html"))
