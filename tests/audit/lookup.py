from __future__ import annotations

import argparse
import os
import statistics
import subprocess
import sys
import tempfile
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

from playwright.sync_api import Browser, sync_playwright

POINTS = 1_000_000

CHARTS = (
    ("scatter", "basic"),
    ("bubble", "basic"),
)

VIEWPORT = {"width": 1280, "height": 800}

STEPS = 60

USUAL_MS = 34

LONGEST_MS = 400

START = """() => {
    const gaps = window.__gaps = [];
    let last = performance.now();

    const tick = (now) => {
        gaps.push(now - last);
        last = now;
        requestAnimationFrame(tick);
    };

    requestAnimationFrame(tick);
}"""


@dataclass(frozen=True, slots=True)
class Pace:
    chart: str
    usual_ms: float
    longest_ms: float

    def faults(self) -> Iterator[str]:
        if self.usual_ms > USUAL_MS:
            yield f"{self.chart}: a frame takes {self.usual_ms:.0f} ms, at most {USUAL_MS} expected"

        if self.longest_ms > LONGEST_MS:
            yield f"{self.chart}: a freeze of {self.longest_ms:.0f} ms, over {LONGEST_MS}"


def draw(engine: Path, folder: Path, family: str, variant: str) -> Path:
    subprocess.run(
        [engine, "--case", family, variant, str(POINTS), "0"],
        env={**os.environ, "SERA_AUDIT_HTML": str(folder)},
        stdout=subprocess.DEVNULL,
        check=True,
    )

    page = folder / f"{family}__{variant}__1m.html"

    if not page.exists():
        raise SystemExit(f"{engine.name} wrote no page for {family}")

    return page


def hover(browser: Browser, path: Path) -> Pace:
    page = browser.new_page(viewport=VIEWPORT, device_scale_factor=1)

    page.goto(path.as_uri(), wait_until="load")
    page.wait_for_timeout(500)

    box = page.locator("canvas").first.bounding_box()

    page.evaluate(START)

    for step in range(STEPS):
        across = 0.1 + 0.8 * step / STEPS
        down = 0.1 + 0.8 * (step * 7 % STEPS) / STEPS

        page.mouse.move(box["x"] + box["width"] * across, box["y"] + box["height"] * down)
        page.wait_for_timeout(16)

    gaps = page.evaluate("() => window.__gaps.slice(1)")
    page.close()

    return Pace(path.stem, statistics.median(gaps), max(gaps))


def main() -> int:
    parser = argparse.ArgumentParser(description="Hovering a million points never freezes the page")
    parser.add_argument("engine", type=Path, help="the audit test program")
    engine = parser.parse_args().engine.resolve()

    with tempfile.TemporaryDirectory() as folder, sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        paces = [hover(browser, draw(engine, Path(folder), *chart)) for chart in CHARTS]
        browser.close()

    for pace in paces:
        print(f"{pace.chart}: {pace.usual_ms:.0f} ms a frame, longest {pace.longest_ms:.0f} ms")

    faults = [fault for pace in paces for fault in pace.faults()]

    for fault in faults:
        print(fault, file=sys.stderr)

    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
