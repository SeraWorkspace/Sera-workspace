import argparse
import gzip
import re
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, Iterator

from PIL import Image, ImageChops, ImageStat

from docs_media import (
    DOCS,
    SETTINGS,
    Browser,
    Catalog,
    ChartPage,
    Engine,
    coverage,
    ink_mask,
    padded,
    render,
)
from docs_media_picks import PICKS
from docs_seo import gallery_path, gallery_vector_path


@dataclass(frozen=True, slots=True)
class Limits:
    fidelity: float = 0.985
    ink: float = 0.002


LIMITS = Limits()

CLEANUP = (
    (re.compile(r"<(script|style|title)\b.*?</\1>", re.S), ""),
    (re.compile(r"<!--.*?-->", re.S), ""),
    (re.compile(r'\s(?:data-[\w-]+|role|tabindex|aria-[\w-]+)="[^"]*"'), ""),
    (re.compile(r">\s+<"), "><"),
)

BACKGROUND = "<style>.sp-bg{fill:#fff}</style>"

COORDINATES = re.compile(r'(?<=\s)(d|points|transform|[xy][12]?|[cr][xy]|r|width|height)="[^"]*"')

LONG_DECIMAL = re.compile(r"(\d\.\d)\d+")

OPEN_TAG = re.compile(r"<svg\b[^>]*>")

SIZE = re.compile(r'\s(width|height)="([\d.]+)"')

VIEW_BOX = re.compile(r'\sviewBox="([\d.\s-]+)"')


def similarity(left: Image.Image, right: Image.Image) -> float:
    difference = ImageChops.difference(left.convert("L"), right.convert("L"))

    return 1 - ImageStat.Stat(difference).mean[0] / 255


def gzip_size(text: str) -> int:
    return len(gzip.compress(text.encode("utf-8"), compresslevel=9))


class VectorPreview:
    def __init__(self, raw: str) -> None:
        opening = OPEN_TAG.search(raw).group(0)
        size = dict(SIZE.findall(opening))

        self.size = (round(float(size["width"])), round(float(size["height"])))
        self.view_box = self.read_view_box(opening)
        self.body = self.cleaned(raw[raw.index(opening) + len(opening) :])

    def read_view_box(self, opening: str) -> tuple[float, ...]:
        match = VIEW_BOX.search(opening)

        if match is None:
            return (0, 0, *self.size)

        return tuple(float(value) for value in match.group(1).split())

    @staticmethod
    def cleaned(text: str) -> str:
        for pattern, replacement in CLEANUP:
            text = pattern.sub(replacement, text)

        return COORDINATES.sub(
            lambda match: LONG_DECIMAL.sub(r"\1", match.group(0)),
            text,
        )

    def text(self, view_box: tuple[float, ...] | None = None) -> str:
        values = " ".join(f"{value:g}" for value in view_box or self.view_box)

        opening = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{values}">'

        return opening + BACKGROUND + self.body

    def tightened(self, image: Image.Image) -> tuple[float, ...]:
        left, top, right, bottom = padded(ink_mask(image).getbbox(), size=image.size)
        x, y, width, height = self.view_box
        scale_x = width / image.width
        scale_y = height / image.height

        return (
            round(x + left * scale_x),
            round(y + top * scale_y),
            round((right - left) * scale_x),
            round((bottom - top) * scale_y),
        )


class Gallery:
    def __init__(self, *, engine: Engine, browser: Browser) -> None:
        self.engine = engine
        self.browser = browser

    def run(self, pages: Iterable[ChartPage]) -> Iterator[str]:
        for page in pages:
            path = DOCS / gallery_vector_path(page.rel)
            text = None if page.is_scene else self.preview(page)

            if text is None:
                path.unlink(missing_ok=True)
                yield f"{page.rel} webp"
                continue

            path.write_text(text, encoding="utf-8", newline="\n")
            yield f"{page.rel} svg {gzip_size(text)}"

    def preview(self, page: ChartPage) -> str | None:
        family = self.engine.family(page)
        keys = self.engine.keys(family)
        picks = [key for key in PICKS.get(page.family, ()) if key in keys]

        for key in dict.fromkeys((*picks[:1], *keys[:1])):
            text = self.vector(self.engine.svg(family, key))

            if text and gzip_size(text) < (DOCS / gallery_path(page.rel)).stat().st_size:
                return text

        return None

    def vector(self, raw: str | None) -> str | None:
        if not raw:
            return None

        preview = VectorPreview(raw)
        expected = self.shot(raw, size=preview.size)
        image = self.shot(preview.text(), size=preview.size)

        if coverage(ink_mask(image)) < LIMITS.ink:
            return None

        if similarity(expected, image) < LIMITS.fidelity:
            return None

        return preview.text(preview.tightened(image))

    def shot(self, svg: str, *, size: tuple[int, int]) -> Image.Image:
        path = self.browser.file(".svg")
        path.write_text(svg, encoding="utf-8")

        page = render(
            "svg-check.html",
            width=size[0],
            height=size[1],
            src=path.as_uri(),
        )

        return self.browser.chart(self.browser.write(page), size=size)


def main(argv: list[str]) -> None:
    parser = argparse.ArgumentParser(description="Render the showcase previews with SeraPlot")
    parser.add_argument("--only", nargs="*", default=[], help="page stems to render")
    args = parser.parse_args(argv)

    pages = [
        page for page in Catalog(src_dir=DOCS).pages() if not args.only or page.stem in args.only
    ]

    with tempfile.TemporaryDirectory() as work, Browser(work_dir=Path(work)) as browser:
        for note in Gallery(engine=Engine(), browser=browser).run(pages):
            print(note, flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
