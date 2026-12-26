from __future__ import annotations

import json
import os
import sys
from collections.abc import Iterator
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "internal_builds"))

from catalog import PLATFORMS, Platform  # noqa: E402

SCHEDULED = ("schedule", "workflow_dispatch")
RARE = ("macos-arm64",)


def platforms(event: str) -> Iterator[Platform]:
    for platform in PLATFORMS.values():
        if platform.name not in RARE or event in SCHEDULED:
            yield platform


def row(platform: Platform) -> dict[str, str]:
    return {
        "platform": platform.name,
        "runner": platform.runner,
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
