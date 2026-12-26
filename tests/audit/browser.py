from __future__ import annotations

import asyncio
import json
import os
import statistics
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Callable, Iterator

from playwright.async_api import Browser, Page, async_playwright


HERE = Path(__file__).resolve().parent

KNOWN = HERE / "known_browser.json"

PROBE = (HERE / "browser_probe.js").read_text(encoding="utf-8")

FRAME_MS = 1000 / 60

TIER = "10k"

SETTINGS = {
    "runs": int(os.environ.get("SERA_AUDIT_RUNS", "3")),
    "timeout_ms": 30_000,
    "viewport": {"width": 1280, "height": 800},
}

ALWAYS_GATED = ("dom_nodes", "heap_mb")


@dataclass(frozen=True, slots=True)
class Box:
    x: float
    y: float
    w: float
    h: float

    def at(self, fx: float, fy: float) -> tuple[float, float]:
        return self.x + self.w * fx, self.y + self.h * fy


@dataclass(frozen=True, slots=True)
class Frames:
    fps: float
    dropped: int
    p95_ms: float

    @classmethod
    def of(cls, stamps: list[float]) -> Frames | None:
        if len(stamps) < 3:
            return None

        gaps = sorted(b - a for a, b in zip(stamps, stamps[1:]))
        span = stamps[-1] - stamps[0]

        return cls(
            fps=(len(stamps) - 1) / span * 1000,
            dropped=sum(max(0, round(g / FRAME_MS) - 1) for g in gaps),
            p95_ms=gaps[int(0.95 * (len(gaps) - 1))],
        )


@dataclass(frozen=True, slots=True)
class Case:
    family: str
    variant: str
    path: Path

    @classmethod
    def parse(cls, path: Path) -> Case | None:
        parts = path.stem.split("__")

        if len(parts) != 3 or parts[2] != TIER:
            return None

        return cls(parts[0], parts[1], path)

    def key(self, metric: str) -> str:
        return f"{self.family}/{self.variant}/{TIER}/{metric}"


class Gesture:
    name: str = ""
    metric: str = ""
    settle_ms: int = 300

    async def perform(self, page: Page, box: Box) -> bool:
        raise NotImplementedError


GESTURES: dict[str, Gesture] = {}


def register(cls: type[Gesture]) -> type[Gesture]:
    GESTURES[cls.name] = cls()
    return cls


@register
class Hover(Gesture):
    name = "hover"
    metric = "hover_fps"
    settle_ms = 150

    async def perform(self, page: Page, box: Box) -> bool:
        await page.evaluate("() => { __spAudit.latencies = []; __spAudit.pending = null; __spAudit.timingInput = true; }")

        for i in range(40):
            fy = 0.5 + 0.3 * ((i % 10) / 9 - 0.5)

            await page.mouse.move(*box.at(0.05 + 0.9 * i / 39, fy))

        return True


@register
class Drag(Gesture):
    name = "drag"
    metric = "drag_fps"
    settle_ms = 600

    async def perform(self, page: Page, box: Box) -> bool:
        await page.mouse.move(*box.at(0.3, 0.3))
        await page.mouse.down()

        for i in range(1, 13):
            f = 0.3 + 0.4 * i / 12

            await page.mouse.move(*box.at(f, f))

        await page.mouse.up()
        await page.mouse.dblclick(*box.at(0.5, 0.5))

        return True


@register
class Legend(Gesture):
    name = "legend"
    metric = "legend_fps"
    settle_ms = 400

    async def perform(self, page: Page, box: Box) -> bool:
        spots = await page.evaluate(
            """() => Array.from(document.querySelectorAll('[data-legend]'))
                .slice(0, 3)
                .map(e => e.getBoundingClientRect())
                .filter(r => r.width > 0 && r.height > 0)
                .map(r => [r.left + r.width / 2, r.top + r.height / 2])"""
        )

        for _ in range(2):
            for x, y in spots:
                await page.mouse.click(x, y)
                await page.wait_for_timeout(100)

        return bool(spots)


class Probe:
    def __init__(self, browser: Browser) -> None:
        self.browser = browser

    async def run(self, case: Case) -> dict[str, float]:
        context = await self.browser.new_context(
            viewport=SETTINGS["viewport"],
            device_scale_factor=1,
        )

        await context.add_init_script(PROBE)

        page = await context.new_page()

        try:
            return await self.measure(page, case)
        finally:
            await context.close()

    async def measure(self, page: Page, case: Case) -> dict[str, float]:
        cdp = await page.context.new_cdp_session(page)

        await cdp.send("Performance.enable")
        await page.goto(case.path.as_uri(), wait_until="load", timeout=SETTINGS["timeout_ms"])
        await page.wait_for_function("() => __spAudit.ready !== null", timeout=SETTINGS["timeout_ms"])

        values = await self.opening(page)
        counters = await cdp.send("Performance.getMetrics")
        named = {m["name"]: m["value"] for m in counters["metrics"]}

        values["heap_mb"] = named.get("JSHeapUsedSize", 0) / 2**20

        box = await self.target(page)

        if box is None:
            return values

        for gesture in GESTURES.values():
            frames = await self.record(page, gesture, box)

            if frames is not None:
                values[gesture.metric] = frames.fps

        latencies = await page.evaluate("() => { __spAudit.timingInput = false; return __spAudit.latencies; }")

        if latencies:
            ordered = sorted(latencies)
            values["hover_ms"] = ordered[int(0.95 * (len(ordered) - 1))]

        return values

    async def opening(self, page: Page) -> dict[str, float]:
        seen = await page.evaluate(
            """() => ({
                ready: __spAudit.ready,
                tasks: __spAudit.longTasks || [],
                nodes: document.getElementsByTagName('*').length,
            })"""
        )

        blocking = [d for start, d in seen["tasks"] if start <= seen["ready"]]

        return {
            "ready_ms": seen["ready"],
            "tbt_ms": sum(max(0.0, d - 50) for d in blocking),
            "dom_nodes": seen["nodes"],
        }

    async def target(self, page: Page) -> Box | None:
        found = await page.evaluate(
            """() => {
                let best = null;
                let area = 0;

                for (const el of document.querySelectorAll('svg, canvas')) {
                    const r = el.getBoundingClientRect();

                    if (r.width > 40 && r.height > 40 && r.width * r.height > area) {
                        area = r.width * r.height;
                        best = [r.left, r.top, r.width, r.height];
                    }
                }

                return best;
            }"""
        )

        return Box(*found) if found else None

    async def record(self, page: Page, gesture: Gesture, box: Box) -> Frames | None:
        await page.evaluate("() => { __spAudit.frames = []; __spAudit.recording = true; }")

        performed = await gesture.perform(page, box)

        await page.wait_for_timeout(gesture.settle_ms)

        stamps = await page.evaluate("() => { __spAudit.recording = false; return __spAudit.frames; }")

        return Frames.of(stamps) if performed else None


def median_of(runs: list[dict[str, float]]) -> dict[str, float]:
    names = {k for run in runs for k in run}

    return {k: statistics.median(run[k] for run in runs if k in run) for k in sorted(names)}


def budgets(report: Path) -> dict[str, dict]:
    metrics = json.loads(report.read_text(encoding="utf-8"))["metrics"]

    return {m["id"]: m for m in metrics if m["id"].endswith(f".{TIER}")}


def verdict(gauge: dict, value: float) -> str:
    kind, (passing, warning) = next(iter(gauge.items()))

    if kind == "at_least":
        return "pass" if value >= passing else "warn" if value >= warning else "fail"

    return "pass" if value <= passing else "warn" if value <= warning else "fail"


def judged(case: Case, values: dict[str, float], table: dict[str, dict]) -> Iterator[dict]:
    for name, value in values.items():
        metric = table.get(f"{name}.{TIER}")

        if metric is None:
            continue

        yield {
            "key": case.key(f"{name}.{TIER}"),
            "metric": metric["id"],
            "value": round(value, 2),
            "verdict": verdict(metric["gauge"], value),
        }


def gated(check: dict, timing: bool) -> bool:
    return timing or check["metric"].split(".")[0] in ALWAYS_GATED


def markdown(checks: list[dict], table: dict[str, dict]) -> str:
    lines = ["# SeraPlot browser fluidity audit", ""]
    lines += ["| Metric | Unit | Budget | Claim |", "|---|---|---|---|"]

    for m in table.values():
        lines.append(f"| `{m['id']}` | {m['unit']} | {json.dumps(m['gauge'])} | {m['claim']} |")

    failing = [c for c in checks if c["verdict"] != "pass"]

    lines += ["", f"## Over budget ({len(failing)})", ""]
    lines += ["| Case | Value | Verdict |", "|---|---:|---|"]

    for c in sorted(failing, key=lambda c: (c["metric"], c["key"])):
        lines.append(f"| `{c['key']}` | {c['value']} | {c['verdict']} |")

    return "\n".join(lines) + "\n"


async def survey(cases: list[Case], log: Callable[[str], None]) -> dict[Case, dict[str, float]]:
    out: dict[Case, dict[str, float]] = {}

    async with async_playwright() as p:
        browser = await p.chromium.launch(headless=True)
        probe = Probe(browser)

        for case in cases:
            log(f"browser audit: {case.family}/{case.variant}")

            runs = []

            for _ in range(SETTINGS["runs"]):
                try:
                    runs.append(await probe.run(case))
                except Exception as error:
                    log(f"  {error}".splitlines()[0])

            if runs:
                out[case] = median_of(runs)

        await browser.close()

    return out


def main() -> int:
    html = Path(os.environ["SERA_AUDIT_HTML"]).resolve()
    report_dir = Path(os.environ.get("SERA_AUDIT_OUT", "target/tmp/audit"))
    only = {f for f in os.environ.get("SERA_AUDIT_ONLY", "").split(",") if f}
    trace = os.environ.get("SERA_AUDIT_TRACE") == "1"
    timing = os.environ.get("SERA_AUDIT_GATE_TIME") == "1"

    table = budgets(report_dir / "report.json")
    cases = [c for c in map(Case.parse, sorted(html.glob("*.html"))) if c]
    cases = [c for c in cases if not only or c.family in only]

    log = (lambda m: print(m, file=sys.stderr)) if trace else (lambda m: None)
    values = asyncio.run(survey(cases, log))

    checks = [c for case, v in values.items() for c in judged(case, v, table)]

    (report_dir / "browser.json").write_text(json.dumps(checks, indent=1), encoding="utf-8")
    (report_dir / "browser.md").write_text(markdown(checks, table), encoding="utf-8")

    failures = sorted({c["key"] for c in checks if c["verdict"] == "fail" and gated(c, timing)})

    if os.environ.get("SERA_AUDIT_BLESS") == "1":
        KNOWN.write_text(json.dumps(failures, indent=2) + "\n", encoding="utf-8")

    known = set(json.loads(KNOWN.read_text(encoding="utf-8"))) if KNOWN.exists() else set()
    fresh = [k for k in failures if k not in known]

    print(f"browser audit report: {report_dir / 'browser.md'}")

    for k in fresh:
        print(f"  new: {k}", file=sys.stderr)

    return 1 if fresh else 0


if __name__ == "__main__":
    sys.exit(main())
