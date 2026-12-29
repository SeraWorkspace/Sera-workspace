import json
import re
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from functools import cached_property
from pathlib import Path
from typing import ClassVar

SKIPPED = ("docs/", "previews/", "media/", "theme/")

SCRIPT = r'[ \t]*<script\b[^>]*\bsrc="[^"]*docs/theme/{path}[^"/]*\.js"[^>]*></script>\n?'

CATALOG_MARKS = (
    "data-sp-theme-table",
    "data-sp-theme-palettes",
    'id="sp-showcase-',
    'id="sp-serastudio-catalog-',
)

ML_MARKS = (
    "data-sp-ml-doc",
    "data-sp-ml-category",
    "data-sp-ml-index",
    "data-sp-data-table",
)


@dataclass(frozen=True, slots=True)
class Page:
    rel: str
    document: str

    @property
    def path(self) -> str:
        return self.rel.removeprefix("fr/")

    @property
    def is_live(self) -> bool:
        stem = Path(self.path).stem
        is_chart = self.path.startswith("charts/") and stem != "index"

        return is_chart or stem == "playground" or self.has("data-sp-registry-table")

    def has(self, *marks: str) -> bool:
        return any(mark in self.document for mark in marks)


@dataclass(frozen=True, slots=True)
class Asset:
    path: str
    is_used: Callable[[Page], bool]

    def strip(self, page: Page) -> str:
        if self.is_used(page):
            return page.document

        return re.sub(SCRIPT.format(path=self.path), "", page.document)


ASSETS = (
    Asset("js/doc-registry", lambda page: page.is_live or page.has(*CATALOG_MARKS)),
    Asset("js/method-registry", lambda page: page.is_live),
    Asset("js/ml-registry", lambda page: page.has(*ML_MARKS)),
    Asset("wasm/seraplot-web", lambda page: page.is_live),
    Asset("js/release-links", lambda page: page.has("data-release=")),
)


@dataclass(frozen=True)
class PreviewList:
    src_dir: Path

    marker: ClassVar[str] = "window.SeraPlotBasicPreviews"

    anchor: ClassVar[re.Pattern[str]] = re.compile(
        r'<script\b[^>]*\bsrc="[^"]*docs/theme/js/showcase[^"/]*\.js"'
    )

    @cached_property
    def basic_only(self) -> list[str]:
        folder = self.src_dir / "previews"
        stems = {path.stem for path in folder.glob("*.html")}
        families = (stem.removesuffix("-basic") for stem in stems if stem.endswith("-basic"))

        return sorted(family for family in families if family not in stems)

    def apply(self, page: Page) -> str:
        if not page.has('id="sp-showcase-') or page.has(self.marker):
            return page.document

        script = f"<script>{self.marker} = {json.dumps(self.basic_only)};</script>\n"

        return self.anchor.sub(lambda found: script + found.group(0), page.document, count=1)


@dataclass(frozen=True, slots=True)
class BookAssets:
    out_dir: Path
    previews: PreviewList

    def pages(self) -> Iterator[Page]:
        for path in sorted(self.out_dir.rglob("*.html")):
            rel = path.relative_to(self.out_dir).as_posix()

            if not rel.startswith(SKIPPED):
                yield Page(rel, path.read_text(encoding="utf-8"))

    def trimmed(self, page: Page) -> str:
        document = page.document

        for asset in ASSETS:
            document = asset.strip(Page(page.rel, document))

        return self.previews.apply(Page(page.rel, document))

    def run(self) -> int:
        changed = 0

        for page in self.pages():
            document = self.trimmed(page)

            if document != page.document:
                (self.out_dir / page.rel).write_text(document, encoding="utf-8")
                changed += 1

        return changed
