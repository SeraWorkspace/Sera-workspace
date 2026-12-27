from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

from suite.tables import BLOCKS, Report

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent.parent

PAGES = (
    ROOT / "README.md",
    REPO / "docs" / "getting-started" / "intro-seraplot.md",
)

SLOT = re.compile(
    r"(?P<open><!-- benchmark (?P<name>\w+) (?P<language>\w+) -->\n)"
    r".*?"
    r"(?P<close><!-- /benchmark -->)",
    re.DOTALL,
)


def fill(text: str, results: dict) -> str:
    def replace(slot: re.Match) -> str:
        built = BLOCKS[slot["name"]](Report(results, slot["language"]))

        return f"{slot['open']}\n{built}\n\n{slot['close']}"

    return SLOT.sub(replace, text)


def main() -> int:
    parser = argparse.ArgumentParser(description="Write the benchmark tables of the docs")
    parser.add_argument("--results", type=Path, default=ROOT / "results" / "results.json")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--print", action="store_true", dest="show")

    arguments = parser.parse_args()
    results = json.loads(arguments.results.read_text(encoding="utf-8"))

    if arguments.show:
        report = Report(results, "en")
        print("\n\n".join(f"## {name}\n\n{build(report)}" for name, build in BLOCKS.items()))

        return 0

    stale = []

    for page in PAGES:
        before = page.read_text(encoding="utf-8")
        after = fill(before, results)

        if before == after:
            continue

        stale.append(page.relative_to(REPO).as_posix())

        if not arguments.check:
            page.write_text(after, encoding="utf-8", newline="\n")

    for page in stale:
        print("out of date:" if arguments.check else "updated:", page)

    return int(arguments.check and bool(stale))


if __name__ == "__main__":
    sys.exit(main())
