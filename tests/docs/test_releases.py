import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

sys.path.insert(0, str(ROOT / "tools" / "mdbook"))

from releases import Release, fill, parse  # noqa: E402

REPO = "acme/app"

MARK = f"{{{{latest {REPO}}}}}"

PAGE = f'<a href="https://github.com/{REPO}/releases/download/v{MARK}/app-{MARK}.zip">{MARK}</a>'

COMPLETE = Release("1.0.0", frozenset({"app-1.0.0.zip"}))

UPLOADING = Release("1.1.0", frozenset())


class ReleaseTest(unittest.TestCase):
    def test_the_newest_release_fills_the_page(self) -> None:
        page = fill(PAGE, lambda repo: (COMPLETE,))

        self.assertEqual(
            page,
            f'<a href="https://github.com/{REPO}/releases/download/v1.0.0/app-1.0.0.zip">1.0.0</a>',
        )

    def test_a_release_still_uploading_waits(self) -> None:
        self.assertIn("app-1.0.0.zip", fill(PAGE, lambda repo: (UPLOADING, COMPLETE)))

    def test_a_file_no_release_offers_stops_the_build(self) -> None:
        with self.assertRaises(SystemExit):
            fill(PAGE, lambda repo: (UPLOADING,))

    def test_a_page_without_a_mark_is_left_alone(self) -> None:
        self.assertEqual(fill("plain", lambda repo: ()), "plain")

    def test_a_post_release_keeps_its_suffix(self) -> None:
        found = parse({"tag_name": "v1.0.0.post2", "draft": False, "assets": []})

        self.assertEqual(found, Release("1.0.0.post2", frozenset()))

    def test_drafts_and_other_tags_are_ignored(self) -> None:
        self.assertIsNone(parse({"tag_name": "v2.0.0", "draft": True, "assets": []}))
        self.assertIsNone(parse({"tag_name": "nightly", "draft": False, "assets": []}))


if __name__ == "__main__":
    unittest.main()
