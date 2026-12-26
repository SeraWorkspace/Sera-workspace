from __future__ import annotations

import re
import subprocess
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

CRATE_VERSION = re.compile(r'^version = "(\d+)\.(\d+)\.\d+[^"]*"', re.MULTILINE)
STAMP = "%Y%m%d%H%M%S"


def git(*arguments: str) -> str:
    return subprocess.run(
        ("git", *arguments),
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
    ).stdout.strip()


@dataclass(frozen=True)
class Version:
    base: str
    commit: str
    committed: datetime

    @property
    def number(self) -> str:
        return self.committed.strftime(STAMP)

    @property
    def mark(self) -> str:
        return f"g{self.commit[:8]}"

    @property
    def crate(self) -> str:
        return f"{self.base}-dev.{self.number}+{self.mark}"

    @property
    def python(self) -> str:
        return f"{self.base}.dev{self.number}+{self.mark}"

    @property
    def semver(self) -> str:
        return f"{self.base}-dev.{self.number}.{self.mark}"

    @property
    def maven(self) -> str:
        return f"{self.base}-alpha-dev.{self.number}.{self.mark}"


def next_minor(manifest: str) -> str:
    found = CRATE_VERSION.search(manifest)

    if not found:
        raise ValueError("Cargo.toml carries no version")

    major, minor = found.groups()

    return f"{major}.{int(minor) + 1}.0"


def current() -> Version:
    seconds = int(git("show", "-s", "--format=%ct", "HEAD"))

    return Version(
        base=next_minor(git("show", "HEAD:Cargo.toml")),
        commit=git("rev-parse", "HEAD"),
        committed=datetime.fromtimestamp(seconds, timezone.utc),
    )
