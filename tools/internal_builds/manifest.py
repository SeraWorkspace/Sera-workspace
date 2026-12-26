from __future__ import annotations

import hashlib
import json
import os
import sys
from collections.abc import Iterator
from datetime import datetime, timezone
from pathlib import Path

from catalog import PACKAGES, Package
from version import Version, current

SIZE_LIMIT = 100 * 1024 * 1024
NOT_RUN = "not run"

Entry = dict[str, object]


def smoke_results(folder: Path) -> dict[tuple[str, str], str]:
    results = (
        json.loads(path.read_text(encoding="utf-8"))
        for path in sorted(folder.glob("*.json"))
    )

    return {
        (result["package"], result["platform"]): result["status"]
        for result in results
    }


def status_of(size: int, smoke: dict[str, str]) -> str:
    if size >= SIZE_LIMIT:
        return "oversized"

    passed = [status == "passed" for status in smoke.values()]

    if all(passed):
        return "passed"

    return "partial" if any(passed) else "failed"


def entry(package: Package, folder: Path, results: dict[tuple[str, str], str]) -> Entry:
    smoke = {
        platform: results.get((package.name, platform), NOT_RUN)
        for platform in package.platforms
    }

    described: Entry = {
        "name": package.name,
        "language": package.language,
        "artifact": package.artifact,
        "status": "missing",
        "smoke": smoke,
    }

    found = sorted(folder.glob(package.pattern))

    if not found:
        return described

    file = found[0]
    size = file.stat().st_size

    return {
        **described,
        "status": status_of(size, smoke),
        "file": file.name,
        "size": size,
        "sha256": hashlib.sha256(file.read_bytes()).hexdigest(),
    }


def document(version: Version, entries: list[Entry]) -> Entry:
    environment = os.environ
    run = (
        f"{environment.get('GITHUB_SERVER_URL', '')}"
        f"/{environment.get('GITHUB_REPOSITORY', '')}"
        f"/actions/runs/{environment.get('GITHUB_RUN_ID', '')}"
    )

    return {
        "schema": 1,
        "commit": version.commit,
        "committed": version.committed.isoformat(),
        "built": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "number": int(version.number),
        "version": version.crate,
        "versions": {
            "python": version.python,
            "npm": version.semver,
            "nuget": version.semver,
            "java": version.maven,
            "cpp": version.semver,
        },
        "run": run,
        "packages": entries,
    }


def summary(version: Version, entries: list[Entry]) -> Iterator[str]:
    yield f"## Internal builds {version.crate}"
    yield ""
    yield "| Package | Status | Smoke tests | File | Size |"
    yield "|---|---|---|---|---|"

    for item in entries:
        smoke = ", ".join(f"{name}: {status}" for name, status in item["smoke"].items())
        size = f"{item.get('size', 0) / 1024 / 1024:.1f} MB"

        yield f"| {item['name']} | {item['status']} | {smoke} | {item.get('file', '-')} | {size} |"


def main(argv: list[str]) -> int:
    packages, results, out = map(Path, argv[1:])

    version = current()
    statuses = smoke_results(results)
    entries = [entry(package, packages, statuses) for package in PACKAGES.values()]

    out.write_text(
        json.dumps(document(version, entries), indent=2) + "\n",
        encoding="utf-8",
    )

    text = "\n".join(summary(version, entries)) + "\n"
    print(text)

    if "GITHUB_STEP_SUMMARY" in os.environ:
        Path(os.environ["GITHUB_STEP_SUMMARY"]).write_text(text, encoding="utf-8")

    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
