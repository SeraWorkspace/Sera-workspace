from __future__ import annotations

import json
import os
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

from catalog import PACKAGES, PLATFORMS, Platform
from version import current

Row = dict[str, str]
Matrix = Callable[[], Iterator[Row]]
MATRICES: dict[str, Matrix] = {}

MAIN_ONLY = ("macos-arm64",)


def matrix(name: str) -> Callable[[Matrix], Matrix]:
    def register(fn: Matrix) -> Matrix:
        MATRICES[name] = fn
        return fn

    return register


def platforms() -> dict[str, Platform]:
    skipped = MAIN_ONLY if os.environ.get("GITHUB_EVENT_NAME") == "pull_request" else ()

    return {name: platform for name, platform in PLATFORMS.items() if name not in skipped}


def interpreters(platform: str, pythons: tuple[str, ...]) -> str:
    if platform != "linux-x64":
        return ""

    return " ".join(f"-i {python}" for python in pythons)


@matrix("wheels")
def wheels() -> Iterator[Row]:
    for platform in platforms().values():
        yield {
            "platform": platform.name,
            "runner": platform.runner,
            "target": platform.wheel_target,
            "manylinux": platform.manylinux,
            "python": platform.pythons[0],
            "interpreters": interpreters(platform.name, platform.pythons),
        }


@matrix("natives")
def natives() -> Iterator[Row]:
    for platform in platforms().values():
        yield {
            "platform": platform.name,
            "runner": platform.runner,
            "target": platform.rust_target,
            "file": platform.native,
        }


@matrix("smokes")
def smokes() -> Iterator[Row]:
    built = platforms()

    for package in PACKAGES.values():
        for name in filter(built.get, package.platforms):
            yield {
                "package": package.name,
                "language": package.language,
                "artifact": package.artifact,
                "platform": name,
                "runner": built[name].runner,
                "python": package.python,
            }


def main() -> int:
    outputs = {
        name: json.dumps({"include": list(rows())})
        for name, rows in MATRICES.items()
    }

    outputs["version"] = current().crate

    lines = "".join(f"{name}={value}\n" for name, value in outputs.items())
    print(lines)

    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(lines)

    return 0


if __name__ == "__main__":
    sys.exit(main())
