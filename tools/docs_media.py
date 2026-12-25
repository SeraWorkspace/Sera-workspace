import argparse
import gzip
import io
import json
import re
import sys
import tempfile
from dataclasses import dataclass
from functools import cache, cached_property
from pathlib import Path
from string import Template
from typing import Iterable, Iterator, Mapping

import seraplot as sp
from PIL import Image, ImageChops, ImageOps, ImageStat
from playwright.sync_api import sync_playwright

from docs_seo import Registry, SummaryReader, chart_name, is_chart_page

ROOT = Path(__file__).resolve().parents[1]

DOCS = ROOT / "docs"

TEMPLATE_DIR = Path(__file__).with_name("media_templates")


@dataclass(frozen=True, slots=True)
class Settings:
    preview_size: tuple[int, int] = (960, 540)
    share_size: tuple[int, int] = (1200, 630)
    tile_size: tuple[int, int] = (540, 390)
    tiles: int = 4
    share_limit: int = 300_000
    render_wait_ms: int = 900
    scene_wait_ms: int = 1800
    svg_fidelity: float = 0.965
    twin_similarity: float = 0.992
    webp_quality: int = 80
    site_label: str = "seraworkspace.github.io/Sera-workspace"


SETTINGS = Settings()

SECTION_KICKERS = {
    "2d": "2D chart",
    "3d": "3D chart",
    "map": "Map chart",
}

CURATED_VARIANTS = {
    "area": ("stacked", "spline", "gradient", "ribbon"),
    "bar": ("grouped", "stacked", "circular", "population_pyramid"),
    "boxplot": ("basic", "notched", "swarm", "violin"),
    "bubble_map": ("proportional", "globe", "pulse", "pie_markers"),
    "candlestick": ("basic", "heikin", "volume", "indicators"),
    "choropleth": ("sequential", "diverging", "orthographic", "bivariate"),
    "chord": ("basic", "ribbon", "directed", "bipartite"),
    "dendrogram": ("vertical", "radial", "elegant", "bloom"),
    "flow_map": ("arc", "ribbon", "track", "range_rings"),
    "funnel": ("basic", "chevron", "pyramid", "conversion"),
    "gauge": ("radial", "arc270", "segmented", "concentric"),
    "heatmap": ("annotated", "correlation", "density", "polar"),
    "hexbin": ("basic", "weighted", "voronoi", "bloom"),
    "line": ("multi", "spline", "filled", "band"),
    "lollipop": ("basic", "cleveland", "circular", "duel"),
    "pie": ("donut", "nightingale", "nested", "waffle"),
    "radar": ("filled", "stacked", "polar_bar", "petal"),
    "sankey": ("basic", "ribbon", "hourglass", "beacon"),
    "scatter": ("categorical", "regression", "sized", "continuous_hue"),
    "sunburst": ("basic", "donut", "outlined", "depth_fade"),
    "treemap": ("basic", "nested", "heat", "voronoi"),
    "violin": ("basic", "box", "split", "horizontal"),
    "waterfall": ("basic", "stepped", "arrowed", "trend"),
    "wordcloud": ("basic", "network", "bubble", "cosmos"),
}

SVG_CLEANUP = (
    (re.compile(r"<script\b.*?</script>", re.S | re.I), ""),
    (re.compile(r"<!--.*?-->", re.S), ""),
    (re.compile(r">\s+<"), "><"),
    (re.compile(r"(\d\.\d)\d+"), r"\1"),
)

SVG_OPEN = re.compile(r"<svg\b[^>]*>", re.I)

SVG_SIZE = re.compile(r'\s(width|height)="([\d.]+)(?:px)?"', re.I)


@cache
def template(name: str) -> Template:
    return Template((TEMPLATE_DIR / name).read_text(encoding="utf-8"))


def render(name: str, /, **values: object) -> str:
    return template(name).substitute(**values)


def gzip_size(text: str) -> int:
    return len(gzip.compress(text.encode("utf-8"), compresslevel=9))


def similarity(left: Image.Image, right: Image.Image) -> float:
    a = ImageOps.grayscale(left)
    b = ImageOps.grayscale(right.resize(left.size))
    mean = ImageStat.Stat(ImageChops.difference(a, b)).mean[0]

    return 1 - mean / 255


def ink(image: Image.Image) -> float:
    gray = ImageOps.grayscale(image)
    background = gray.getpixel((1, 1))
    changed = ImageChops.difference(gray, Image.new("L", gray.size, background))
    histogram = changed.point(lambda value: 255 if value > 24 else 0).histogram()

    return histogram[255] / (gray.size[0] * gray.size[1])


def label(key: str) -> str:
    return key.replace("_", " ")


def spoken_list(words: list[str]) -> str:
    if len(words) < 2:
        return "".join(words)

    return ", ".join(words[:-1]) + " and " + words[-1]


@dataclass(frozen=True, slots=True)
class ChartPage:
    section: str
    stem: str
    label: str

    @property
    def href(self) -> str:
        return f"charts/{self.section}/{self.stem}.html"

    @property
    def webp(self) -> Path:
        return DOCS / "media" / "gallery" / self.section / f"{self.stem}.webp"

    @property
    def svg(self) -> Path:
        return DOCS / "media" / "gallery" / self.section / f"{self.stem}.svg"

    @property
    def share(self) -> Path:
        return DOCS / "media" / "share" / "charts" / self.section / f"{self.stem}.png"

    @property
    def is_scene(self) -> bool:
        return self.section == "3d"


@dataclass(frozen=True, slots=True)
class Rendered:
    key: str
    html: str
    svg: str | None


class Catalog:
    def __init__(self, *, src_dir: Path) -> None:
        self.src_dir = src_dir

    def pages(self) -> Iterator[ChartPage]:
        for rel, page in SummaryReader(src_dir=self.src_dir).read().items():
            if not is_chart_page(rel):
                continue

            section, stem = rel[len("charts/") : -len(".html")].split("/", 1)

            yield ChartPage(section=section, stem=stem, label=page.label)


class Engine:
    @cached_property
    def variants(self) -> Mapping[str, dict]:
        return json.loads(sp._chart_variants_json())

    def family(self, page: ChartPage) -> str | None:
        candidates = (
            page.stem.replace("-", "_"),
            page.stem,
            sp._alias_resolve(page.stem.replace("-", "_")),
        )

        return next((name for name in candidates if name and sp.demo(name)), None)

    def keys(self, family: str) -> list[str]:
        entry = self.variants.get(family) or {}
        listed = [variant["key"] for variant in entry.get("variants", [])]
        default = entry.get("default")

        if default and default not in listed:
            listed.insert(0, default)

        return listed or ["basic"]

    def default(self, family: str) -> str:
        return (self.variants.get(family) or {}).get("default") or self.keys(family)[0]

    def render(self, family: str, key: str, *, size: tuple[int, int]) -> Rendered | None:
        snippet = sp.demo(family, key)

        if not snippet:
            return None

        scope: dict[str, object] = {}

        try:
            exec(snippet.replace(' demo",', '",'), scope)
            chart = scope["c"].size(*size)
        except Exception:
            return None

        return Rendered(key=key, html=chart.html, svg=chart.to_svg())


class Browser:
    def __init__(self, *, work_dir: Path) -> None:
        self.work_dir = work_dir
        self.counter = 0

    def __enter__(self) -> "Browser":
        self.playwright = sync_playwright().start()
        self.browser = self.playwright.chromium.launch()
        self.page = self.browser.new_page()

        return self

    def __exit__(self, *exc: object) -> None:
        self.browser.close()
        self.playwright.stop()

    def write(self, text: str, *, suffix: str) -> Path:
        self.counter += 1
        path = self.work_dir / f"doc-{self.counter}{suffix}"
        path.write_text(text, encoding="utf-8")

        return path

    def shot(self, html: str, *, size: tuple[int, int], wait_ms: int) -> Image.Image:
        path = self.write(html, suffix=".html")

        self.page.set_viewport_size({"width": size[0], "height": size[1]})
        self.page.goto(path.as_uri(), wait_until="load")
        self.page.wait_for_timeout(wait_ms)

        png = self.page.screenshot()

        return Image.open(io.BytesIO(png)).convert("RGB")

    def svg_shot(self, svg: str, *, size: tuple[int, int]) -> Image.Image:
        path = self.write(svg, suffix=".svg")
        page = render("svg-check.html", width=size[0], height=size[1], src=path.as_uri())

        return self.shot(page, size=size, wait_ms=200)


class SvgPreview:
    def __init__(self, raw: str) -> None:
        self.raw = raw

    @cached_property
    def text(self) -> str:
        text = self.raw

        for pattern, replacement in SVG_CLEANUP:
            text = pattern.sub(replacement, text)

        return SVG_OPEN.sub(self.fitted_open, text, count=1)

    @staticmethod
    def fitted_open(match: re.Match[str]) -> str:
        tag = match.group(0)
        sizes = dict(SVG_SIZE.findall(tag))

        if "viewBox" not in tag and {"width", "height"} <= sizes.keys():
            tag = tag[:-1] + f' viewBox="0 0 {sizes["width"]} {sizes["height"]}">'

        if "xmlns=" not in tag:
            tag = tag[:-1] + ' xmlns="http://www.w3.org/2000/svg">'

        return tag

    @property
    def weight(self) -> int:
        return gzip_size(self.text)


PRODUCTS: Registry[type] = Registry()


class Job:
    name: str = ""

    def __init__(self, *, engine: Engine, browser: Browser) -> None:
        self.engine = engine
        self.browser = browser
        self.notes: list[str] = []

    def run(self, pages: Iterable[ChartPage]) -> None:
        for page in pages:
            self.notes.append(self.make(page))

    def make(self, page: ChartPage) -> str:
        raise NotImplementedError

    def wait(self, page: ChartPage) -> int:
        return SETTINGS.scene_wait_ms if page.is_scene else SETTINGS.render_wait_ms

    def finish(self) -> None:
        pass


@PRODUCTS.register("gallery")
class GalleryJob(Job):
    name = "gallery"

    def __init__(self, **kwargs: object) -> None:
        super().__init__(**kwargs)
        self.entries: list[dict[str, str]] = []

    def make(self, page: ChartPage) -> str:
        family = self.engine.family(page)
        rendered = family and self.engine.render(
            family,
            self.engine.default(family),
            size=SETTINGS.preview_size,
        )

        choice = self.choose(page, rendered=rendered or None)

        if choice is None:
            return f"{page.href}: no preview"

        self.entries.append(
            {
                "section": page.section,
                "href": page.href,
                "title": page.label,
                "src": choice.relative_to(DOCS).as_posix(),
            }
        )

        return f"{page.href}: {choice.suffix[1:]} {choice.stat().st_size} bytes"

    def choose(self, page: ChartPage, *, rendered: Rendered | None) -> Path | None:
        if rendered is None:
            return page.svg if page.svg.exists() else page.webp if page.webp.exists() else None

        reference = self.browser.shot(
            rendered.html,
            size=SETTINGS.preview_size,
            wait_ms=self.wait(page),
        )

        if not page.webp.exists() or page.is_scene:
            self.save_webp(page, reference)

        svg = self.faithful_svg(rendered, reference=reference)

        if svg is None or svg.weight >= page.webp.stat().st_size:
            page.svg.unlink(missing_ok=True)
            return page.webp

        page.svg.write_text(svg.text, encoding="utf-8", newline="\n")
        page.webp.unlink(missing_ok=True)

        return page.svg

    def faithful_svg(self, rendered: Rendered, *, reference: Image.Image) -> SvgPreview | None:
        if not rendered.svg:
            return None

        svg = SvgPreview(rendered.svg)
        image = self.browser.svg_shot(svg.text, size=SETTINGS.preview_size)

        if ink(image) < 0.01:
            return None

        if similarity(reference, image) < SETTINGS.svg_fidelity:
            return None

        return svg

    @staticmethod
    def save_webp(page: ChartPage, image: Image.Image) -> None:
        page.webp.parent.mkdir(parents=True, exist_ok=True)
        image.save(page.webp, "WEBP", quality=SETTINGS.webp_quality, method=6)

    def finish(self) -> None:
        manifest = DOCS / "media" / "gallery" / "manifest.json"
        data = {"size": list(SETTINGS.preview_size), "entries": self.entries}

        manifest.write_text(
            json.dumps(data, indent=1, ensure_ascii=False) + "\n",
            encoding="utf-8",
            newline="\n",
        )


@PRODUCTS.register("share")
class ShareJob(Job):
    name = "share"

    def make(self, page: ChartPage) -> str:
        family = self.engine.family(page)

        if family is None:
            return f"{page.href}: no family"

        tiles = list(self.tiles(page, family=family))

        if not tiles:
            return f"{page.href}: nothing rendered"

        card = self.card(page, family=family, tiles=tiles)
        size = self.save(card, path=page.share)

        return f"{page.href}: {', '.join(key for key, _ in tiles)} {size} bytes"

    def order(self, family: str) -> list[str]:
        keys = self.engine.keys(family)
        curated = [key for key in CURATED_VARIANTS.get(family, ()) if key in keys]

        return curated + [key for key in keys if key not in curated]

    def tiles(self, page: ChartPage, *, family: str) -> Iterator[tuple[str, Image.Image]]:
        kept: list[Image.Image] = []

        for key in self.order(family):
            if len(kept) == SETTINGS.tiles:
                return

            rendered = self.engine.render(family, key, size=SETTINGS.tile_size)

            if rendered is None:
                continue

            image = self.browser.shot(
                rendered.html,
                size=SETTINGS.tile_size,
                wait_ms=self.wait(page),
            )

            if ink(image) < 0.01:
                continue

            if any(similarity(image, other) > SETTINGS.twin_similarity for other in kept):
                continue

            kept.append(image)

            yield key, image

    def card(
        self,
        page: ChartPage,
        *,
        family: str,
        tiles: list[tuple[str, Image.Image]],
    ) -> Image.Image:
        name = chart_name(page.label)
        count = len(self.engine.keys(family))
        sources = [self.browser.write("", suffix=".png") for _ in tiles]

        for (_, image), path in zip(tiles, sources):
            image.save(path)

        html = render(
            "share-card.html",
            width=SETTINGS.share_size[0],
            height=SETTINGS.share_size[1],
            logo=(DOCS / "theme" / "images" / "logo_banner.png").as_uri(),
            kicker=f"{SECTION_KICKERS[page.section]} · {count} variants",
            title=name[0].upper() + name[1:],
            title_size=self.title_size(name),
            variants=spoken_list([label(key) for key, _ in tiles]).capitalize() + ".",
            url=SETTINGS.site_label,
            columns=self.track(len(tiles), axis=0),
            rows=self.track(len(tiles), axis=1),
            tiles="".join(self.tile(index, path) for index, path in enumerate(sources)),
        )

        return self.browser.shot(html, size=SETTINGS.share_size, wait_ms=200)

    @staticmethod
    def tile(index: int, path: Path) -> str:
        return render("share-tile.html", index=index, src=path.as_uri())

    @staticmethod
    def track(count: int, *, axis: int) -> str:
        columns, rows = {1: (1, 1), 2: (1, 2), 3: (2, 2)}.get(count, (2, 2))

        return "repeat(%d, 1fr)" % (columns, rows)[axis]

    @staticmethod
    def title_size(name: str) -> int:
        steps = ((14, 52), (22, 44), (999, 36))

        return next(size for limit, size in steps if len(name) <= limit)

    @staticmethod
    def save(image: Image.Image, *, path: Path) -> int:
        path.parent.mkdir(parents=True, exist_ok=True)
        image.save(path, "PNG", optimize=True)

        if path.stat().st_size > SETTINGS.share_limit:
            image.quantize(colors=256, method=Image.Quantize.MEDIANCUT).save(
                path,
                "PNG",
                optimize=True,
            )

        return path.stat().st_size


def selected(pages: Iterable[ChartPage], *, only: set[str]) -> list[ChartPage]:
    return [page for page in pages if not only or page.stem in only]


def main(argv: list[str]) -> None:
    parser = argparse.ArgumentParser(
        description="Render docs previews and share cards with SeraPlot",
    )
    parser.add_argument("jobs", nargs="*", default=["gallery", "share"])
    parser.add_argument("--only", default="")
    args = parser.parse_args(argv)

    only = {stem for stem in args.only.split(",") if stem}
    pages = selected(Catalog(src_dir=DOCS).pages(), only=only)
    engine = Engine()

    with tempfile.TemporaryDirectory() as work, Browser(work_dir=Path(work)) as browser:
        for name in args.jobs:
            job = PRODUCTS[name](engine=engine, browser=browser)
            job.run(pages)

            if not only:
                job.finish()

            print("\n".join(job.notes))


if __name__ == "__main__":
    main(sys.argv[1:])
