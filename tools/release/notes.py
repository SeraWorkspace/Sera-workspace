from __future__ import annotations

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

CHANGELOG = ROOT / "CHANGELOG.md"
SECTION = re.compile(r"^## (\S+)")


def section_lines(lines: list[str], version: str) -> Iterator[str]:
    inside = False

    for line in lines:
        heading = SECTION.match(line)

        if heading:
            inside = heading.group(1) == version
            continue

        if inside:
            yield line


def notes(tag: str) -> str:
    version = tag.removeprefix("refs/tags/").removeprefix("v")

    if not CHANGELOG.is_file():
        return ""

    lines = CHANGELOG.read_text(encoding="utf-8").splitlines()

    return "\n".join(section_lines(lines, version)).strip()


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: notes.py <tag>, for example v2.9.0", file=sys.stderr)
        return 2

    print(notes(argv[1]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
