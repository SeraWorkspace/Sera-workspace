import argparse
import io
import json
import re
import sys
import tempfile
from dataclasses import dataclass
from functools import cache, cached_property
from html import escape
from pathlib import Path
from string import Template
from typing import Iterable, Iterator, Mapping

import seraplot as sp
from PIL import Image, ImageChops, ImageStat
from playwright.sync_api import sync_playwright

from docs_media_picks import PICKS
from docs_seo import SITE, Registry, SummaryReader, chart_name, chart_share_path, is_chart_page

ROOT = Path(__file__).resolve().parents[1]

DOCS = ROOT / "docs"

TEMPLATE_DIR = Path(__file__).with_name("media_templates")


@dataclass(frozen=True, slots=True)
class Settings:
    tiles: int = 4
    side_width: int = 250
    chart_size: tuple[int, int] = (560, 340)
    preview_size: tuple[int, int] = (960, 600)
    pixel_ratio: int = 2
    render_wait_ms: int = 900
    scene_wait_ms: int = 1600
    zoom_wait_ms: int = 250
    zoom_steps: int = 10
    zoom_notch: int = 120
    ink_threshold: int = 24
    min_ink: float = 0.004
    min_change: float = 0.12
    crop_padding: int = 24
    palette_colors: int = 256


SETTINGS = Settings()

TITLE_SIZES = (
    (9, 54),
    (13, 46),
    (24, 40),
    (999, 33),
)

GRIDS = {
    1: (1, 1),
    2: (1, 2),
    3: (2, 2),
    4: (2, 2),
}

CAPTION_COLORS = {
    True: "#f3f4f6",
    False: "#374151",
}

FIRST_TITLE = re.compile(r'(sp\.\w+\(\s*)"[^"]*"')

PREVIEW_LINK = re.compile(r"previews/([\w-]+)\.html")

SCENE_PREVIEW = re.compile(r"-(plane|theme|scene)-")

FLAT_STYLE = """
html, body { background: transparent }
body, body div { border-radius: 0 !important; box-shadow: none !important }
"""

CONTENT_SIZE = """
() => {
  const root = document.documentElement;
  return [root.scrollWidth, root.scrollHeight];
}
"""


@cache
def template(name: str) -> Template:
    return Template((TEMPLATE_DIR / name).read_text(encoding="utf-8"))


def render(name: str, /, **values: object) -> str:
    return template(name).substitute(**values)


def ink_mask(image: Image.Image) -> Image.Image:
    background = Image.new("RGB", image.size, image.getpixel((2, 2)))
    red, green, blue = ImageChops.difference(image, background).split()
    strongest = ImageChops.lighter(ImageChops.lighter(red, green), blue)

    return strongest.point(lambda value: 255 if value > SETTINGS.ink_threshold else 0)


def coverage(mask: Image.Image) -> float:
    return ImageStat.Stat(mask).mean[0] / 255


def change(left: Image.Image, right: Image.Image) -> float:
    if left.size != right.size:
        return 1.0

    drawn = coverage(ImageChops.lighter(ink_mask(left), ink_mask(right)))
    moved = coverage(ink_mask_between(left, right))

    return moved / drawn if drawn else 0.0


def ink_mask_between(left: Image.Image, right: Image.Image) -> Image.Image:
    gray = ImageChops.difference(left, right).convert("L")

    return gray.point(lambda value: 255 if value > SETTINGS.ink_threshold else 0)


def cropped(image: Image.Image) -> Image.Image:
    box = ink_mask(image).getbbox()

    if box is None:
        return image

    pad = SETTINGS.crop_padding
    left, top, right, bottom = box

    return image.crop(
        (
            max(left - pad, 0),
            max(top - pad, 0),
            min(right + pad, image.width),
            min(bottom + pad, image.height),
        )
    )


def touches_edge(image: Image.Image) -> bool:
    box = ink_mask(image).getbbox()

    if box is None:
        return False

    left, top, right, bottom = box

    return left <= 2 or top <= 2 or right >= image.width - 2 or bottom >= image.height - 2


def label(key: str) -> str:
    words = key.replace("_", " ").replace("-", " ")

    return words[:1].upper() + words[1:]


@dataclass(frozen=True, slots=True)
class ChartPage:
    rel: str
    label: str

    @property
    def section(self) -> str:
        return self.rel.split("/")[1]

    @property
    def stem(self) -> str:
        return Path(self.rel).stem

    @property
    def source(self) -> Path:
        return (DOCS / self.rel).with_suffix(".md")

    @property
    def share(self) -> Path:
        return DOCS / chart_share_path(self.rel)

    @property
    def is_scene(self) -> bool:
        return self.section == "3d"


@dataclass(frozen=True, slots=True)
class Shot:
    key: str
    image: Image.Image


class Catalog:
    def __init__(self, *, src_dir: Path) -> None:
        self.src_dir = src_dir

    def pages(self) -> Iterator[ChartPage]:
        for rel, page in SummaryReader(src_dir=self.src_dir).read().items():
            if is_chart_page(rel):
                yield ChartPage(rel=rel, label=page.label)


class Engine:
    @cached_property
    def variants(self) -> Mapping[str, dict]:
        return json.loads(sp._chart_variants_json())

    def family(self, page: ChartPage) -> str | None:
        name = page.stem.replace("-", "_")

        candidates = (
            name,
            sp._alias_resolve(name),
            name.replace("3d", "_3d"),
            name.removesuffix("3d"),
        )

        known = (family for family in candidates if family in self.variants)

        return next(known, name if sp.demo(name) else None)

    def keys(self, family: str | None) -> list[str]:
        if family is None:
            return []

        entry = self.variants.get(family, {})

        return [variant["key"] for variant in entry.get("variants", [])] or ["basic"]

    def html(self, family: str, key: str, *, size: tuple[int, int]) -> str:
        scope: dict[str, object] = {}
        exec(FIRST_TITLE.sub(r'\1""', sp.demo(family, key), count=1), scope)

        return scope["c"].size(*size).html


class Browser:
    def __init__(self, *, work_dir: Path) -> None:
        self.work_dir = work_dir
        self.counter = 0

    def __enter__(self) -> "Browser":
        self.playwright = sync_playwright().start()
        self.browser = self.playwright.chromium.launch()
        self.pages = {
            ratio: self.browser.new_page(device_scale_factor=ratio)
            for ratio in (1, SETTINGS.pixel_ratio)
        }

        return self

    def __exit__(self, *exc: object) -> None:
        self.browser.close()
        self.playwright.stop()

    def file(self, suffix: str) -> Path:
        self.counter += 1

        return self.work_dir / f"doc-{self.counter}{suffix}"

    def write(self, text: str) -> Path:
        path = self.file(".html")
        path.write_text(text, encoding="utf-8")

        return path

    def card(self, html: str, *, size: tuple[int, int]) -> Image.Image:
        page = self.pages[1]
        self.open(page, self.write(html), size=size)

        return self.picture(page.screenshot())

    def chart(self, path: Path, *, size: tuple[int, int]) -> Image.Image:
        page = self.pages[SETTINGS.pixel_ratio]
        self.open(page, path, size=size)
        page.add_style_tag(content=FLAT_STYLE)
        page.wait_for_timeout(SETTINGS.render_wait_ms)

        self.grow(page, size=size)

        return self.picture(page.screenshot())

    def scene(self, path: Path, *, size: tuple[int, int]) -> Image.Image:
        page = self.pages[SETTINGS.pixel_ratio]
        self.open(page, path, size=(size[0], size[1] + 40))
        page.add_style_tag(content=FLAT_STYLE)
        page.wait_for_timeout(SETTINGS.scene_wait_ms)

        canvas = page.locator("canvas").first
        image = self.picture(canvas.screenshot())

        for _ in range(SETTINGS.zoom_steps):
            if not touches_edge(image):
                break

            canvas.hover()
            page.mouse.wheel(0, SETTINGS.zoom_notch)
            page.wait_for_timeout(SETTINGS.zoom_wait_ms)
            image = self.picture(canvas.screenshot())

        return image

    @staticmethod
    def open(page: object, path: Path, *, size: tuple[int, int]) -> None:
        page.set_viewport_size({"width": size[0], "height": size[1]})
        page.goto(path.as_uri(), wait_until="load")

    @staticmethod
    def grow(page: object, *, size: tuple[int, int]) -> None:
        width, height = page.evaluate(CONTENT_SIZE)

        if width <= size[0] and height <= size[1]:
            return

        page.set_viewport_size({"width": max(width, size[0]), "height": max(height, size[1])})
        page.wait_for_timeout(SETTINGS.zoom_wait_ms)

    @staticmethod
    def picture(png: bytes) -> Image.Image:
        return Image.open(io.BytesIO(png)).convert("RGB")


SOURCES: Registry[type] = Registry()


class Source:
    def __init__(self, *, engine: Engine, browser: Browser) -> None:
        self.engine = engine
        self.browser = browser

    def keys(self, page: ChartPage) -> list[str]:
        raise NotImplementedError

    def path(self, page: ChartPage, key: str) -> Path:
        raise NotImplementedError

    def size(self) -> tuple[int, int]:
        raise NotImplementedError

    def shot(self, page: ChartPage, key: str) -> Shot:
        path = self.path(page, key)
        text = path.read_text(encoding="utf-8")
        capture = self.browser.scene if page.is_scene and "<canvas" in text else self.browser.chart

        return Shot(key=key, image=capture(path, size=self.size()))


@SOURCES.register("demo")
class DemoSource(Source):
    def keys(self, page: ChartPage) -> list[str]:
        return self.engine.keys(self.engine.family(page))

    def path(self, page: ChartPage, key: str) -> Path:
        html = self.engine.html(self.engine.family(page), key, size=self.size())

        return self.browser.write(html)

    def size(self) -> tuple[int, int]:
        return SETTINGS.chart_size


@SOURCES.register("preview")
class PreviewSource(Source):
    def keys(self, page: ChartPage) -> list[str]:
        links = dict.fromkeys(PREVIEW_LINK.findall(page.source.read_text(encoding="utf-8")))
        prefix = page.stem + "-"

        return [
            link.removeprefix(prefix)
            for link in links
            if link.startswith(prefix) and not SCENE_PREVIEW.search(link)
        ]

    def path(self, page: ChartPage, key: str) -> Path:
        return DOCS / "previews" / f"{page.stem}-{key}.html"

    def size(self) -> tuple[int, int]:
        return SETTINGS.preview_size


class ShareCards:
    def __init__(self, *, engine: Engine, browser: Browser) -> None:
        self.engine = engine
        self.browser = browser
        self.sources = [source(engine=engine, browser=browser) for source in SOURCES]

    def run(self, pages: Iterable[ChartPage]) -> Iterator[tuple[ChartPage, list[str]]]:
        for page in pages:
            shots = list(self.shots(page))

            if shots:
                self.save(self.card(page, shots=shots), path=page.share)

            yield page, [shot.key for shot in shots]

    def choices(self, page: ChartPage) -> list[tuple[Source, str]]:
        found: dict[str, Source] = {}

        for source in self.sources:
            for key in source.keys(page):
                found.setdefault(key, source)

        curated = PICKS.get(page.stem.replace("-", "_"), ())
        order = dict.fromkeys((*curated, *found))

        return [(found[key], key) for key in order if key in found]

    def shots(self, page: ChartPage) -> Iterator[Shot]:
        kept: list[Shot] = []

        for source, key in self.choices(page):
            if len(kept) == SETTINGS.tiles:
                return

            shot = source.shot(page, key)

            if coverage(ink_mask(shot.image)) < SETTINGS.min_ink:
                continue

            if any(change(shot.image, other.image) < SETTINGS.min_change for other in kept):
                continue

            kept.append(shot)

            yield shot

    def card(self, page: ChartPage, *, shots: list[Shot]) -> Image.Image:
        name = chart_name(page.label)
        columns, rows = GRIDS[len(shots)]
        width, height = SITE.share_size

        html = render(
            "share-card.html",
            width=width,
            height=height,
            side_width=SETTINGS.side_width,
            logo=(DOCS / "theme" / "images" / "logo_banner.png").as_uri(),
            title=escape(name[0].upper() + name[1:]),
            title_size=self.title_size(name),
            count=self.count(page, shown=len(shots)),
            languages=SITE.languages_long,
            columns=columns,
            rows=rows,
            tiles="".join(self.tile(shot) for shot in shots),
        )

        return self.browser.card(html, size=SITE.share_size)

    def count(self, page: ChartPage, *, shown: int) -> str:
        total = max(len(self.engine.keys(self.engine.family(page))), shown)

        return f"{total} variants" if total > 1 else ""

    def tile(self, shot: Shot) -> str:
        image = cropped(shot.image)
        path = self.browser.file(".png")
        image.save(path)

        background = shot.image.getpixel((2, 2))

        return render(
            "share-tile.html",
            src=path.as_uri(),
            caption=escape(label(shot.key)),
            background="rgb(%d, %d, %d)" % background,
            color=CAPTION_COLORS[sum(background) < 384],
        )

    @staticmethod
    def title_size(name: str) -> int:
        return next(size for limit, size in TITLE_SIZES if len(name) <= limit)

    @staticmethod
    def save(image: Image.Image, *, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)

        image.quantize(
            colors=SETTINGS.palette_colors,
            method=Image.Quantize.MEDIANCUT,
        ).save(path, "PNG", optimize=True)


class ShareManifest:
    path = DOCS / SITE.chart_share_manifest

    def update(self, entries: Mapping[str, list[str]]) -> None:
        merged = {**self.read(), **entries}

        self.path.write_text(
            json.dumps(dict(sorted(merged.items())), indent=1) + "\n",
            encoding="utf-8",
            newline="\n",
        )

    def read(self) -> dict[str, list[str]]:
        if not self.path.exists():
            return {}

        return json.loads(self.path.read_text(encoding="utf-8"))


def main(argv: list[str]) -> None:
    parser = argparse.ArgumentParser(description="Render the chart share cards with SeraPlot")
    parser.add_argument("--only", nargs="*", default=[], help="page stems to render")
    args = parser.parse_args(argv)

    pages = [
        page for page in Catalog(src_dir=DOCS).pages() if not args.only or page.stem in args.only
    ]

    entries: dict[str, list[str]] = {}

    with tempfile.TemporaryDirectory() as work, Browser(work_dir=Path(work)) as browser:
        for page, keys in ShareCards(engine=Engine(), browser=browser).run(pages):
            entries[page.rel] = keys
            print(page.rel, *keys, flush=True)

    ShareManifest().update(entries)


if __name__ == "__main__":
    main(sys.argv[1:])
