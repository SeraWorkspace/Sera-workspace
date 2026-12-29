from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "internal_builds"))

from catalog import PLATFORMS, Platform  # noqa: E402

SCHEDULED = ("schedule", "workflow_dispatch")
QUICK = ("linux-x64",)
SCARCE = ("macos-arm64",)

COMPLETE = (
    "tools/compatibility/",
    ".github/actions/compatibility/",
    ".github/workflows/compatibility.yml",
    "v2/cpp/",
)


def changed() -> tuple[str, ...]:
    done = subprocess.run(
        ["git", "diff", "--name-only", "HEAD^1", "HEAD"],
        capture_output=True,
        check=True,
        encoding="utf-8",
    )

    return tuple(done.stdout.splitlines())


def complete(event: str) -> bool:
    if event in SCHEDULED:
        return True

    return any(path.startswith(COMPLETE) for path in changed())


def platforms(event: str) -> Iterator[Platform]:
    every = complete(event)

    for platform in PLATFORMS.values():
        if every or platform.name in QUICK:
            yield platform


def row(platform: Platform) -> dict[str, str | bool]:
    return {
        "platform": platform.name,
        "runner": platform.runner,
        "scarce": platform.name in SCARCE,
        "wheel": platform.wheel_target,
        "manylinux": platform.manylinux,
        "target": platform.rust_target,
        "file": platform.native,
        "python": platform.pythons[0],
        "tag": f"cp{platform.pythons[0].replace('.', '')}",
        "interpreters": "-i 3.11" if platform.name == "linux-x64" else "",
    }


def main() -> int:
    event = os.environ.get("GITHUB_EVENT_NAME", "pull_request")
    rows = json.dumps({"include": [row(platform) for platform in platforms(event)]})

    print(rows)

    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"platforms={rows}\n")

    return 0


if __name__ == "__main__":
    sys.exit(main())
