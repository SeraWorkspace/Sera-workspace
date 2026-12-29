import argparse
from dataclasses import dataclass
from pathlib import Path
from string import Template

import seraplot as sp
from playwright.sync_api import Browser, sync_playwright
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import get_lexer_for_filename

ROOT = Path(__file__).resolve().parents[1]

FUNNEL = "services/plot/statistical/funnel"

STAGES = ["Visits", "Signups", "Trial", "Paid", "Renewed"]

VALUES = [1000, 720, 480, 310, 190]

VARIANTS = ("basic", "rounded", "chevron", "pyramid", "stepped", "inverted")

STYLE = """
* { box-sizing: border-box }
body { margin: 0; background: transparent; font-family: "Segoe UI", system-ui, sans-serif }
#shot { width: 920px; background: #0d1424; border-radius: 10px; overflow: hidden }
header { padding: 12px 18px; color: #c5cee0; background: #16203a; font-size: 14px }
.highlight { padding: 12px 0; background: #0d1424 }
.highlight pre { margin: 0; padding: 0 18px; font: 14px/1.6 "Cascadia Mono", Consolas, monospace }
.highlight .hll { display: block; margin: 0 -18px; padding: 0 18px }
.highlight .hll { background: #24375f; box-shadow: inset 3px 0 #d8b77c }
.linenos { color: #5f6f8f; padding-right: 18px }
.grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; padding: 14px }
figure { margin: 0; background: #fff; border-radius: 6px; overflow: hidden }
figure iframe { width: 800px; height: 480px; border: 0; transform: scale(.36) }
figure iframe { transform-origin: 0 0; display: block; margin-bottom: -307px }
figcaption { padding: 6px 10px; color: #14213d; font-size: 13px }
"""

PAGE = Template(
    "<!doctype html><meta charset=utf-8><style>$style</style>"
    "<div id=shot><header>$title</header>$body</div>"
)


@dataclass(frozen=True, slots=True)
class CodeShot:
    name: str
    path: str
    first: str
    last: str
    marks: tuple[str, ...] = ()

    def span(self, lines: list[str]) -> range:
        start = self.find(lines, self.first, 0)
        end = self.find(lines, self.last, start)
        return range(start, end + 1)

    def find(self, lines: list[str], text: str, start: int) -> int:
        for index in range(start, len(lines)):
            if text in lines[index]:
                return index

        raise SystemExit(f"{self.name}: `{text}` is no longer in {self.path}")

    def html(self) -> str:
        lines = (ROOT / self.path).read_text(encoding="utf-8").splitlines()
        span = self.span(lines)
        shown = [lines[index] for index in span]
        marked = [self.find(shown, mark, 0) + 1 for mark in self.marks]

        formatter = HtmlFormatter(
            style="one-dark",
            linenos="inline",
            linenostart=span.start + 1,
            hl_lines=marked,
        )

        code = highlight(
            "\n".join(shown),
            get_lexer_for_filename(self.path, stripnl=False),
            formatter,
        )

        colors = formatter.get_style_defs(".highlight")
        return PAGE.substitute(style=colors + STYLE, title=self.path, body=code)


@dataclass(frozen=True, slots=True)
class ChartShot:
    name: str
    title: str
    variants: tuple[str, ...]

    def figure(self, variant: str) -> str:
        chart = sp.funnel("Sales", labels=STAGES, values=VALUES, variant=variant)
        source = chart.html.replace("&", "&amp;").replace('"', "&quot;")
        caption = f'variant="{variant}"'
        return (
            f'<figure><iframe srcdoc="{source}"></iframe>'
            f"<figcaption>{caption}</figcaption></figure>"
        )

    def html(self) -> str:
        figures = "".join(self.figure(variant) for variant in self.variants)
        body = f"<div class=grid>{figures}</div>"
        return PAGE.substitute(style=STYLE, title=self.title, body=body)


SHOTS = (
    CodeShot(
        name="config",
        path=f"{FUNNEL}/config.rs",
        first="chart_config!",
        last=");",
        marks=("chart_config!", "pub variant"),
    ),
    CodeShot(
        name="renderer",
        path=f"{FUNNEL}/rounded.rs",
        first="chart_demo",
        last="escape_xml(&mut b",
        marks=("chart_demo", "pub fn render", "data-idx", "escape_xml(&mut b"),
    ),
    CodeShot(
        name="variants",
        path=f"{FUNNEL}/variant.rs",
        first="plot_family!",
        last="Grouped",
        marks=("pub enum", "Rounded"),
    ),
    CodeShot(
        name="builder",
        path=f"{FUNNEL}/mod.rs",
        first="match v {",
        last="let values",
        marks=("Rounded =>", "sera_alias", "sera_builder"),
    ),
    CodeShot(
        name="contract",
        path="core/audit/contracts.rs",
        first="choropleth/light_land",
        last="reject(html",
        marks=("choropleth/light_land",),
    ),
    ChartShot(
        name="result",
        title="One family, one call: sp.funnel(...)",
        variants=VARIANTS,
    ),
)


def capture(browser: Browser, shot: CodeShot | ChartShot, out: Path) -> None:
    page = browser.new_page(device_scale_factor=2, viewport={"width": 960, "height": 800})
    page.set_content(shot.html(), wait_until="load")
    page.wait_for_timeout(1200 if isinstance(shot, ChartShot) else 0)

    target = out / f"{shot.name}.png"
    page.locator("#shot").screenshot(path=target, omit_background=True)
    page.close()
    print(f"{target.name} {target.stat().st_size // 1024} KB")


def main() -> None:
    parser = argparse.ArgumentParser(description="Capture the code shown in the chart guides.")
    parser.add_argument("--out", type=Path, default=ROOT / "docs/media/guide")
    parser.add_argument("--only", choices=[shot.name for shot in SHOTS])
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()

        for shot in (shot for shot in SHOTS if args.only in (None, shot.name)):
            capture(browser, shot, args.out)

        browser.close()


if __name__ == "__main__":
    main()
