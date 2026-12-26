from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

from deploy_key import ssh_environment

REMOTE = "git@github.com:SeraWorkspace/seraplot-builds.git"
BRANCH = "latest"

IDENTITY = (
    "-c",
    "user.name=github-actions[bot]",
    "-c",
    "user.email=41898282+github-actions[bot]@users.noreply.github.com",
)


@dataclass(frozen=True)
class Checkout:
    folder: Path
    environment: dict[str, str]

    def git(self, *arguments: str, check: bool = True) -> str:
        return subprocess.run(
            ("git", *arguments),
            cwd=self.folder,
            env=self.environment,
            check=check,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        ).stdout.strip()

    def delivered_number(self, remote: str) -> int:
        if not self.git("ls-remote", remote, f"refs/heads/{BRANCH}"):
            return 0

        self.git("fetch", "--quiet", "--depth=1", remote, BRANCH)

        return json.loads(self.git("show", "FETCH_HEAD:manifest.json"))["number"]

    def push(self, remote: str, message: str) -> str:
        self.git("add", "--all")
        self.git(*IDENTITY, "commit", "--quiet", "--message", message)
        self.git("push", "--quiet", "--force", remote, f"HEAD:refs/heads/{BRANCH}")

        head = self.git("rev-parse", "HEAD")
        remote_head = self.git("ls-remote", remote, f"refs/heads/{BRANCH}").split()[0]

        if remote_head != head:
            raise RuntimeError(f"{BRANCH} is at {remote_head}, expected {head}")

        return head


def fill(folder: Path, manifest: Path, packages: Path) -> list[str]:
    document = json.loads(manifest.read_text(encoding="utf-8"))
    files = [item["file"] for item in document["packages"] if item["status"] == "passed"]

    shelf = folder / "packages"
    shelf.mkdir()

    for file in files:
        shutil.copy(packages / file, shelf / file)

    shutil.copy(manifest, folder / "manifest.json")

    return files


def deliver(options: argparse.Namespace, checkout: Checkout) -> int:
    document = json.loads(options.manifest.read_text(encoding="utf-8"))

    checkout.git("init", "--quiet", "--initial-branch", BRANCH)
    delivered = checkout.delivered_number(options.remote)

    if delivered > document["number"]:
        print(f"::warning::{BRANCH} already holds the newer build {delivered}, nothing pushed")
        return 0

    files = fill(checkout.folder, options.manifest, options.packages)

    if not files:
        print("::error::no package passed its smoke tests, nothing delivered")
        return 1

    head = checkout.push(options.remote, f"build: SeraPlot {document['version']}")
    print(f"::notice::{len(files)} packages delivered on {BRANCH} as {head}")

    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("packages", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--remote", default=REMOTE)
    options = parser.parse_args()

    key = os.environ.pop("SERAPLOT_BUILDS_WRITE_KEY", "")

    if options.remote == REMOTE and not key:
        print("::warning::SERAPLOT_BUILDS_WRITE_KEY is not set, private delivery skipped")
        return 0

    with ssh_environment(key) as environment, tempfile.TemporaryDirectory() as folder:
        return deliver(options, Checkout(Path(folder), environment))


if __name__ == "__main__":
    sys.exit(main())
