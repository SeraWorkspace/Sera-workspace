import json
import os
import re
import sys
import unittest
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

BOOK = ROOT / os.environ.get("BOOK_DIR", "book/html")

sys.path.insert(0, str(ROOT / "tools"))

from docs_assets import ASSETS, BookAssets, Page, PreviewList  # noqa: E402

PREVIEWS = PreviewList(ROOT / "docs")

EVERYTHING = {asset.path for asset in ASSETS}

LIVE = {"js/doc-registry", "js/method-registry", "wasm/seraplot-web"}

EXPECTED = {
    "about/faq.html": set(),
    "charts/2d/bar.html": LIVE,
    "getting-started/chart-methods.html": LIVE,
    "config/themes.html": {"js/doc-registry"},
    "ml/adaboost.html": {"js/ml-registry"},
    "tooling/desktop.html": {"js/release-links"},
    "tooling/vscode.html": {"js/release-links"},
}

BASIC_ONLY = re.compile(re.escape(PreviewList.marker) + r" = (\[[^\]]*\]);")


@cache
def book() -> dict[str, Page]:
    return {page.rel: page for page in BookAssets(BOOK, PREVIEWS).pages()}


def loaded(page: Page) -> set[str]:
    return {
        path
        for path in EVERYTHING
        if re.search(rf'<script\b[^>]*\bsrc="[^"]*docs/theme/{path}[^"/]*\.js"', page.document)
    }


class AssetTest(unittest.TestCase):
    def test_pages_load_only_what_they_use(self) -> None:
        for path, expected in EXPECTED.items():
            for rel in (path, f"fr/{path}"):
                if rel in book():
                    with self.subTest(page=rel):
                        self.assertEqual(loaded(book()[rel]), expected)

    def test_every_chart_page_keeps_the_live_scripts(self) -> None:
        charts = [page for page in book().values() if page.path.startswith("charts/")]
        live = [page for page in charts if not page.path.endswith("/index.html")]

        self.assertTrue(live)

        for page in live:
            with self.subTest(page=page.rel):
                self.assertLessEqual(LIVE, loaded(page))

    def test_the_showcase_knows_which_previews_exist(self) -> None:
        folder = ROOT / "docs" / "previews"
        pages = [page for page in book().values() if page.has('id="sp-showcase-')]

        self.assertTrue(pages)

        for family in PREVIEWS.basic_only:
            self.assertFalse((folder / f"{family}.html").exists())
            self.assertTrue((folder / f"{family}-basic.html").exists())

        for page in pages:
            with self.subTest(page=page.rel):
                found = BASIC_ONLY.findall(page.document)

                self.assertEqual([json.loads(names) for names in found], [PREVIEWS.basic_only])


if __name__ == "__main__":
    unittest.main()
