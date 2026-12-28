from __future__ import annotations

import sys
from pathlib import Path

from playwright.async_api import Page

from gestures import selecting
from zoom import Inspector, main


LISTEN = """() => {
  window.told = [];
  document.addEventListener('sp:select', event => told.push(event.detail.length));
}"""

TOLD = "() => told.slice()"

MARKS = "() => document.querySelectorAll('svg [data-idx]').length"

START, END = (0.3, 0.35), (0.62, 0.75)


class Selector(Inspector):
    async def plain(self, page: Page) -> list[str]:
        return []

    async def zoomed(self, page: Page) -> list[str]:
        await page.add_script_tag(content=self.script)
        await page.evaluate(LISTEN)

        home = await self.rest(page)
        total = await page.evaluate(MARKS)

        await self.press(page, home["area"], START, END)
        await page.mouse.up()

        picked = await self.rest(page)
        left = await page.evaluate(MARKS)
        told = await page.evaluate(TOLD)

        await page.keyboard.press("Escape")
        reset = await self.rest(page)

        rules = {
            "the selection does not change the view": picked["box"][2] < home["full"][2],
            "the selection is not announced once": len(told) == 1,
            "marks are added": left <= total,
            "Escape does not reset the chart": reset["drawing"] == home["drawing"],
        }

        return [name for name, holds in rules.items() if not holds]


if __name__ == "__main__":
    sys.exit(
        main(
            Path(sys.argv[1]),
            sys.argv[2:],
            selecting(),
            kind=Selector,
            title="selection",
            sound="select a part and come back",
        )
    )
