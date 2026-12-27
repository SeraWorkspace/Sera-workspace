import hashlib
import os
import posixpath
import re
import shutil
import subprocess
import sys
import unittest
from functools import cache
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]

BOOK = ROOT / os.environ.get("BOOK_DIR", "book/html")

SITE = "https://seraworkspace.github.io/Sera-workspace/"

SAMPLE = "charts/2d/bar.html"

NOINDEX = ("print.html", "toc.html", "404.html")

HOME = ("index.html", "introduction.html")

SKIPPED = ("docs/", "css/", "fonts/", "FontAwesome/", "previews/", "media/")

REGIONS = {"en": "en_US", "fr": "fr_FR"}

PATTERNS = {
    "language": re.compile(r'<html\b[^>]*?\blang="([^"]*)"'),
    "canonical": re.compile(r'<link rel="canonical" href="([^"]*)">'),
    "alternate": re.compile(r'<link rel="alternate" hreflang="([^"]*)" href="([^"]*)">'),
    "region": re.compile(r'<meta property="og:locale" content="([^"]*)">'),
    "og_url": re.compile(r'<meta property="og:url" content="([^"]*)">'),
    "block": re.compile(r'<div class="lang-(en|fr)"([^>]*)>'),
    "location": re.compile(r"<loc>([^<]*)</loc>"),
    "link": re.compile(
        r'<[a-z][^>]*?\s(?:href|src|data-src|poster)="(?![a-z][a-z\d+.-]*:|/|#)([^"]+)"',
        re.I,
    ),
}


def build() -> None:
    command = (sys.executable, str(ROOT / "tools/docs_seo.py"), str(BOOK), str(ROOT / "docs"))
    subprocess.run(command, check=True, cwd=ROOT, stdout=subprocess.DEVNULL)


def digests() -> dict[str, str]:
    paths = (*pages().values(), BOOK / "sitemap.xml")
    return {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}


@cache
def pages() -> dict[str, Path]:
    found = {path.relative_to(BOOK).as_posix(): path for path in BOOK.rglob("*.html")}
    return {rel: path for rel, path in found.items() if not rel.startswith(SKIPPED)}


@cache
def read(rel: str) -> str:
    return pages()[rel].read_text(encoding="utf-8")


@cache
def sitemap() -> tuple[str, ...]:
    text = (BOOK / "sitemap.xml").read_text(encoding="utf-8")
    return tuple(PATTERNS["location"].findall(text))


@cache
def exists(target: str) -> bool:
    return not target.startswith("..") and (BOOK / target).exists()


def split(rel: str) -> tuple[str, str]:
    return ("fr", rel.removeprefix("fr/")) if rel.startswith("fr/") else ("en", rel)


def url(*, language: str, rel: str) -> str:
    prefix = "fr/" if language == "fr" else ""
    return SITE + prefix + ("" if rel in HOME else rel)


def paired() -> dict[str, str]:
    return {
        rel: read(rel)
        for rel in pages()
        if split(rel)[1] not in NOINDEX and f"fr/{split(rel)[1]}" in pages()
    }


class LocaleTest(unittest.TestCase):
    def test_every_bilingual_page_has_a_french_url(self) -> None:
        missing = [
            rel
            for rel in pages()
            if split(rel)[0] == "en"
            and rel not in NOINDEX
            and '<div class="lang-fr"' in read(rel)
            and f"fr/{rel}" not in pages()
        ]

        self.assertIn(f"fr/{SAMPLE}", pages())
        self.assertEqual(missing, [])

    def test_each_page_names_itself(self) -> None:
        for rel, document in paired().items():
            language, base = split(rel)
            own = url(language=language, rel=base)

            with self.subTest(page=rel):
                self.assertEqual(PATTERNS["canonical"].findall(document), [own])
                self.assertEqual(PATTERNS["og_url"].findall(document), [own])
                self.assertEqual(PATTERNS["language"].findall(document), [language])
                self.assertEqual(PATTERNS["region"].findall(document), [REGIONS[language]])

    def test_alternates_are_reciprocal(self) -> None:
        for rel, document in paired().items():
            base = split(rel)[1]
            expected = {
                "en": url(language="en", rel=base),
                "fr": url(language="fr", rel=base),
                "x-default": url(language="en", rel=base),
            }
            found = PATTERNS["alternate"].findall(document)

            with self.subTest(page=rel):
                self.assertEqual(len(found), len(expected))
                self.assertEqual(dict(found), expected)

    def test_only_the_page_language_is_visible(self) -> None:
        for rel, document in paired().items():
            language = split(rel)[0]
            other = "en" if language == "fr" else "fr"

            with self.subTest(page=rel):
                self.assertIn(f"<style>.lang-{other}{{display:none}}</style>", document)

                if language == "fr":
                    blocks = PATTERNS["block"].findall(document)
                    hidden = {code: "none" in style for code, style in blocks}

                    self.assertEqual(hidden, {"en": True, "fr": False})

    def test_french_chart_headings_reach_the_page_outline(self) -> None:
        document = (BOOK / "fr" / SAMPLE).read_text(encoding="utf-8")
        french = document.split('<div class="lang-fr"', 1)[1]
        found = re.findall(r'<h2 id="([^"]+)"><a class="header" href="#([^"]+)">', french)

        self.assertTrue(found)
        self.assertTrue(all(key == anchor for key, anchor in found))
        self.assertEqual(len(re.findall(r'\sid="(?:signature|signature-1)"', document)), 2)

    def test_sitemap_lists_both_versions_only_once(self) -> None:
        expected = {url(language=split(rel)[0], rel=split(rel)[1]) for rel in paired()}

        self.assertEqual(len(sitemap()), len(set(sitemap())))
        self.assertLessEqual(expected, set(sitemap()))

    def test_service_pages_stay_out_of_the_index(self) -> None:
        for name in NOINDEX:
            for rel in (name, f"fr/{name}"):
                with self.subTest(page=rel):
                    self.assertNotIn(SITE + rel, sitemap())

                    if rel in pages():
                        self.assertIn('<meta name="robots" content="noindex', read(rel))
                        self.assertNotIn('rel="alternate"', read(rel))

    def test_french_links_reach_existing_files(self) -> None:
        for rel in pages():
            if split(rel)[0] != "fr":
                continue

            with self.subTest(page=rel):
                self.assertLessEqual(self.broken(rel), self.broken(split(rel)[1]))

    def test_second_run_changes_nothing(self) -> None:
        before = digests()
        build()

        self.assertEqual(digests(), before)

    def test_copied_english_page_is_replaced(self) -> None:
        before = digests()
        shutil.copyfile(BOOK / SAMPLE, BOOK / "fr" / SAMPLE)
        build()

        self.assertEqual(digests(), before)

    @staticmethod
    def broken(rel: str) -> set[str]:
        folder = posixpath.dirname(rel)
        links = (re.split(r"[?#]", link)[0] for link in PATTERNS["link"].findall(read(rel)))
        paths = (posixpath.join(folder, unquote(link)) for link in links if link)
        targets = {posixpath.normpath(path) for path in paths}

        return {target for target in targets if not exists(target)}


if __name__ == "__main__":
    unittest.main()
