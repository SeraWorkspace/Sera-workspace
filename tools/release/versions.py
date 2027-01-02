from __future__ import annotations

import json
import re
import sys
import tomllib
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

POST_RELEASE = re.compile(r"\.post\d+$")

Reader = Callable[[Path], str]
READERS: dict[str, tuple[str, Reader, bool]] = {}


@dataclass(frozen=True, slots=True)
class Finding:
    manifest: str
    found: str
    expected: str

    @property
    def ok(self) -> bool:
        return self.found == self.expected

    @property
    def line(self) -> str:
        verdict = "ok  " if self.ok else "FAIL"
        return f"{verdict} {self.manifest}: {self.found} (expected {self.expected})"


def reader(
    name: str,
    path: str,
    *,
    keeps_post: bool = False,
) -> Callable[[Reader], Reader]:
    def register(fn: Reader) -> Reader:
        READERS[name] = (path, fn, keeps_post)
        return fn

    return register


def first_match(pattern: str, text: str) -> str:
    found = re.search(pattern, text, re.MULTILINE)

    return found.group(1) if found else "missing"


@reader("crate", "Cargo.toml")
def crate(path: Path) -> str:
    return tomllib.loads(path.read_text(encoding="utf-8"))["package"]["version"]


@reader("python", "pyproject.toml", keeps_post=True)
def python(path: Path) -> str:
    return tomllib.loads(path.read_text(encoding="utf-8"))["project"]["version"]


@reader("npm", "v2/npm/package.json")
def npm(path: Path) -> str:
    return json.loads(path.read_text(encoding="utf-8"))["version"]


@reader("nuget", "v2/csharp/SeraPlot/SeraPlot.csproj")
def nuget(path: Path) -> str:
    return first_match(r"<Version>([^<]+)</Version>", path.read_text(encoding="utf-8"))


@reader("maven", "v2/java/pom.xml")
def maven(path: Path) -> str:
    return first_match(r"^    <version>([^<]+)</version>", path.read_text(encoding="utf-8"))


@reader("citation", "CITATION.cff", keeps_post=True)
def citation(path: Path) -> str:
    return first_match(r'^version:\s*"?([^"\s]+)"?', path.read_text(encoding="utf-8"))


def expected_versions(tag: str) -> tuple[str, str]:
    full = tag.removeprefix("refs/tags/").removeprefix("v")

    return full, POST_RELEASE.sub("", full)


def findings(tag: str) -> list[Finding]:
    full, base = expected_versions(tag)

    return [
        Finding(
            manifest=f"{name} ({path})",
            found=read(ROOT / path),
            expected=full if keeps_post else base,
        )
        for name, (path, read, keeps_post) in READERS.items()
    ]


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: versions.py <tag>, for example v2.9.0")
        return 2

    results = findings(argv[1])

    for result in results:
        print(result.line)

    return 0 if all(result.ok for result in results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
