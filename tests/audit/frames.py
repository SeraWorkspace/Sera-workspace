from __future__ import annotations

import argparse
import asyncio
import json
import os
import subprocess
import sys
import tempfile
from collections.abc import Iterator
from dataclasses import asdict, dataclass, field
from pathlib import Path
from time import monotonic

from playwright.async_api import Browser, CDPSession, Page, Playwright, async_playwright

HERE = Path(__file__).resolve().parent

KNOWN = HERE / "known_frames.json"

PROBE = (HERE / "frames_probe.js").read_text(encoding="utf-8")

SIZES = {
    "10k": 10_000,
    "100k": 100_000,
    "1m": 1_000_000,
}

VIEWPORT = {"width": 1280, "height": 800}

TARGET_FPS = 60

TOLERANCE_FPS = 5

BUILD_SECONDS = 180

OPEN_SECONDS = 60

GESTURE_SECONDS = 1.5

TAKES_NO_POINTS = "null"


@dataclass(frozen=True, slots=True)
class Chart:
    family: str
    variant: str
    kind: str

    @property
    def name(self) -> str:
        return f"{self.family}/{self.variant}"


@dataclass(frozen=True, slots=True)
class Motion:
    fps: float
    longest_ms: float


@dataclass(slots=True)
class Reading:
    chart: Chart
    size: str
    problem: str = ""
    page_mb: float = 0.0
    first_frame_ms: float = 0.0
    heap_mb: float = 0.0
    nodes: int = 0
    motions: dict[str, Motion] = field(default_factory=dict)

    @property
    def slowest(self) -> float:
        return min((motion.fps for motion in self.motions.values()), default=0.0)

    def failures(self) -> Iterator[str]:
        key = f"{self.chart.name}/{self.size}"

        if self.problem:
            yield f"{key}/open"

        for name, motion in self.motions.items():
            if motion.fps < TARGET_FPS - TOLERANCE_FPS:
                yield f"{key}/{name}"


@dataclass(frozen=True, slots=True)
class Area:
    x: float
    y: float
    width: float
    height: float

    def at(self, across: float, down: float) -> tuple[float, float]:
        return self.x + self.width * across, self.y + self.height * down


class Gesture:
    name: str = ""

    async def begin(self, page: Page, area: Area) -> None:
        await page.mouse.move(*area.at(0.5, 0.5))

    async def step(self, page: Page, area: Area, index: int) -> None:
        raise NotImplementedError

    async def end(self, page: Page, area: Area) -> None:
        return None


GESTURES: dict[str, Gesture] = {}


def register(gesture: type[Gesture]) -> type[Gesture]:
    GESTURES[gesture.name] = gesture()

    return gesture


def swing(index: int, period: int) -> float:
    place = index % (2 * period)

    return (place if place < period else 2 * period - place) / period


@register
class Hover(Gesture):
    name = "hover"

    async def step(self, page: Page, area: Area, index: int) -> None:
        await page.mouse.move(*area.at(0.1 + 0.8 * swing(index, 40), 0.35 + 0.3 * swing(index, 9)))


@register
class Zoom(Gesture):
    name = "zoom"

    async def step(self, page: Page, area: Area, index: int) -> None:
        await page.mouse.wheel(0, -60 if index % 16 < 8 else 60)


@register
class Drag(Gesture):
    name = "drag"

    async def begin(self, page: Page, area: Area) -> None:
        await page.mouse.move(*area.at(0.4, 0.4))
        await page.mouse.down()

    async def step(self, page: Page, area: Area, index: int) -> None:
        await page.mouse.move(*area.at(0.4 + 0.2 * swing(index, 24), 0.4 + 0.15 * swing(index, 17)))

    async def end(self, page: Page, area: Area) -> None:
        await page.mouse.up()


class Engine:
    def __init__(self, program: Path, folder: Path) -> None:
        self.program = program
        self.folder = folder

    def catalog(self) -> list[dict]:
        done = subprocess.run([self.program, "--catalog"], capture_output=True, text=True, check=True)

        return json.loads(done.stdout)

    def charts(self, families: set[str], every_variant: bool) -> Iterator[Chart]:
        for family in self.catalog():
            if families and family["name"] not in families:
                continue

            drawn = [variant for variant in family["variants"] if variant["demo"]]
            first = [variant for variant in drawn if variant["default"]] or drawn[:1]

            for variant in drawn if every_variant else first:
                yield Chart(family["name"], variant["key"], family["kind"])

    def draw(self, chart: Chart, size: str) -> Path | None:
        done = subprocess.run(
            [self.program, "--case", chart.family, chart.variant, str(SIZES[size]), "0"],
            env={**os.environ, "SERA_AUDIT_HTML": str(self.folder)},
            capture_output=True,
            text=True,
            timeout=BUILD_SECONDS,
        )

        if done.stdout.strip() == TAKES_NO_POINTS:
            return None

        return self.folder / f"{chart.family}__{chart.variant}__{size}.html"


class Session:
    def __init__(self, browser: Browser) -> None:
        self.browser = browser

    async def read(self, chart: Chart, size: str, path: Path) -> Reading:
        reading = Reading(chart, size, page_mb=path.stat().st_size / 2**20)
        context = await self.browser.new_context(viewport=VIEWPORT, device_scale_factor=1)

        try:
            await context.add_init_script(PROBE)
            page = await context.new_page()
            devtools = await context.new_cdp_session(page)

            await asyncio.wait_for(self.open(page, devtools, path, reading), OPEN_SECONDS)
            await self.move(page, reading)
        except (TimeoutError, asyncio.TimeoutError):
            reading.problem = f"no frame within {OPEN_SECONDS} s"
        finally:
            await context.close()

        return reading

    async def open(self, page: Page, devtools: CDPSession, path: Path, reading: Reading) -> None:
        await devtools.send("Performance.enable")
        await page.goto(path.as_uri(), wait_until="load", timeout=0)
        await page.wait_for_function("() => __frames.first !== null", timeout=0)

        counters = await devtools.send("Performance.getMetrics")
        named = {metric["name"]: metric["value"] for metric in counters["metrics"]}

        reading.first_frame_ms = await page.evaluate("() => __frames.first")
        reading.nodes = await page.evaluate("() => document.getElementsByTagName('*').length")
        reading.heap_mb = named["JSHeapUsedSize"] / 2**20

    async def move(self, page: Page, reading: Reading) -> None:
        found = await page.evaluate("() => __frames.area()")

        if found is None:
            reading.problem = "nothing drawn"
            return

        area = Area(*found)
        await page.evaluate("() => __frames.settle()")

        for name, gesture in GESTURES.items():
            reading.motions[name] = await self.time(page, gesture, area)

    async def time(self, page: Page, gesture: Gesture, area: Area) -> Motion:
        await gesture.begin(page, area)
        await page.evaluate("() => __frames.start()")

        deadline = monotonic() + GESTURE_SECONDS
        index = 0

        while monotonic() < deadline:
            await gesture.step(page, area, index)
            index += 1

        motion = Motion(*await page.evaluate("() => __frames.stop()"))

        await gesture.end(page, area)
        await page.evaluate("() => __frames.settle()")

        return motion


def table(readings: list[Reading]) -> str:
    names = tuple(GESTURES)

    head = ["Chart", "Points", *(f"{name} fps" for name in names), "longest frame", "first frame", "heap", "page", "nodes"]
    lines = [f"| {' | '.join(head)} |", f"|---|---:{'|---:' * (len(head) - 2)}|"]

    for reading in sorted(readings, key=lambda reading: (reading.slowest, reading.chart.name)):
        if reading.problem:
            cells = [reading.problem] + [""] * (len(head) - 3)
        else:
            longest = max(motion.longest_ms for motion in reading.motions.values())

            cells = [
                *(f"{reading.motions[name].fps:.0f}" for name in names),
                f"{longest:,.0f} ms",
                f"{reading.first_frame_ms:,.0f} ms",
                f"{reading.heap_mb:,.0f} MB",
                f"{reading.page_mb:,.1f} MB",
                f"{reading.nodes:,}",
            ]

        lines.append(f"| {' | '.join([f'`{reading.chart.name}`', reading.size, *cells])} |")

    return "\n".join(lines) + "\n"


def options() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Frame rate of every chart family on large data")
    parser.add_argument("engine", type=Path, help="the audit test program")
    parser.add_argument("--only", default="", help="families, separated by commas")
    parser.add_argument("--sizes", default=",".join(SIZES), help="sizes, separated by commas")
    parser.add_argument("--kinds", default="", help="2d, 3d or map, separated by commas")
    parser.add_argument("--every-variant", action="store_true")
    parser.add_argument("--part", default="1/1", help="run one part of the list, for example 2/4")
    parser.add_argument("--out", type=Path, default=Path("target/tmp/frames"))
    parser.add_argument("--bless", action="store_true", help="rewrite the list of known slow charts")

    return parser.parse_args()


def chosen(text: str) -> set[str]:
    return {part for part in text.split(",") if part}


async def survey(arguments: argparse.Namespace) -> list[Reading]:
    readings = []
    kinds = chosen(arguments.kinds)
    part, parts = map(int, arguments.part.split("/"))

    with tempfile.TemporaryDirectory() as folder:
        engine = Engine(arguments.engine.resolve(), Path(folder))
        charts = [
            chart
            for chart in engine.charts(chosen(arguments.only), arguments.every_variant)
            if not kinds or chart.kind in kinds
        ]

        async with async_playwright() as playwright:
            for chart in charts[part - 1 :: parts]:
                for size in arguments.sizes.split(","):
                    readings.append(await read(playwright, engine, chart, size))

    return [reading for reading in readings if reading is not None]


async def read(playwright: Playwright, engine: Engine, chart: Chart, size: str) -> Reading | None:
    try:
        path = engine.draw(chart, size)
    except subprocess.TimeoutExpired:
        return Reading(chart, size, problem=f"not built within {BUILD_SECONDS} s")

    if path is None:
        return None

    if not path.exists():
        return Reading(chart, size, problem="not built")

    browser = await playwright.chromium.launch()

    try:
        reading = await Session(browser).read(chart, size, path)
    except Exception as error:
        reading = Reading(chart, size, problem=str(error).splitlines()[0])
    finally:
        await browser.close()
        path.unlink()

    print(table([reading]).splitlines()[-1], file=sys.stderr, flush=True)

    return reading


def main() -> int:
    arguments = options()
    readings = asyncio.run(survey(arguments))

    arguments.out.mkdir(parents=True, exist_ok=True)
    (arguments.out / "frames.md").write_text(table(readings), encoding="utf-8")
    (arguments.out / "frames.json").write_text(
        json.dumps([asdict(reading) for reading in readings], indent=1),
        encoding="utf-8",
    )

    failures = sorted(key for reading in readings for key in reading.failures())

    if arguments.bless:
        KNOWN.write_text(json.dumps(failures, indent=2) + "\n", encoding="utf-8")

    known = set(json.loads(KNOWN.read_text(encoding="utf-8"))) if KNOWN.exists() else set()
    fresh = [key for key in failures if key not in known]

    print(f"{len(readings)} charts, {len(failures)} below {TARGET_FPS} fps, {len(fresh)} new")

    for key in fresh:
        print(f"  new: {key}", file=sys.stderr)

    return int(bool(fresh))


if __name__ == "__main__":
    sys.exit(main())
