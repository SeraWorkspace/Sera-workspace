from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tempfile
from abc import ABC, abstractmethod
from pathlib import Path
from typing import NamedTuple, Optional

from pip._vendor.packaging.tags import sys_tags
from pip._vendor.packaging.utils import parse_wheel_filename

from deploy_key import ssh_environment

BUILDS = "git@github.com:SeraWorkspace/seraplot-builds.git"
TIMEOUT = 600


class Options(NamedTuple):
    key: str
    remote: str


class Wheel(NamedTuple):
    path: Path
    version: str
    commit: str


class Unavailable(Exception):
    pass


def compatible(manifest: dict) -> dict:
    ranks = {tag: rank for rank, tag in reversed(list(enumerate(sys_tags())))}
    ranked = []

    for item in manifest["packages"]:
        if item["language"] != "python" or item["status"] != "passed":
            continue

        *_, tags = parse_wheel_filename(item["file"])
        matches = [ranks[tag] for tag in tags if tag in ranks]

        if matches:
            ranked.append((min(matches), item["name"], item))

    if not ranked:
        python = ".".join(map(str, sys.version_info[:2]))
        raise Unavailable(f"no tested wheel for Python {python} on {sys.platform}")

    return min(ranked)[-1]


def verified(path: Path, item: dict, manifest: dict) -> Wheel:
    digest = hashlib.sha256(path.read_bytes()).hexdigest()

    if digest != item["sha256"]:
        raise Unavailable(f"{path.name} does not match its sha256")

    return Wheel(path, manifest["versions"]["python"], manifest["commit"])


class Source(ABC):
    name: str

    def __init__(self, options: Options, room: Path) -> None:
        self.options = options
        self.room = room

    @property
    def configured(self) -> bool:
        return True

    @abstractmethod
    def fetch(self) -> Wheel: ...


class BuildsRepository(Source):
    name = "seraplot-builds"

    @property
    def configured(self) -> bool:
        return bool(self.options.key) or self.options.remote != BUILDS

    def git(self, environment: dict, *arguments: str) -> None:
        subprocess.run(("git", *arguments), env=environment, check=True, timeout=TIMEOUT)

    def fetch(self) -> Wheel:
        clone = self.room / "seraplot-builds"

        with ssh_environment(self.options.key) as environment:
            self.git(
                environment,
                "clone",
                "--quiet",
                "--depth=1",
                "--filter=blob:none",
                "--no-checkout",
                "--branch=latest",
                self.options.remote,
                str(clone),
            )
            self.git(environment, "-C", str(clone), "checkout", "HEAD", "--", "manifest.json")

            manifest = json.loads((clone / "manifest.json").read_text(encoding="utf-8"))
            item = compatible(manifest)
            file = f"packages/{item['file']}"

            self.git(environment, "-C", str(clone), "checkout", "HEAD", "--", file)

        return verified(clone / file, item, manifest)


SOURCES = (BuildsRepository,)


def pip(*arguments: str) -> None:
    subprocess.run((sys.executable, "-m", "pip", "install", *arguments), check=True)


def first_wheel(options: Options, room: Path) -> tuple[str, Optional[Wheel]]:
    for kind in SOURCES:
        source = kind(options, room)

        if not source.configured:
            continue

        try:
            return source.name, source.fetch()
        except (
            Unavailable,
            KeyError,
            OSError,
            ValueError,
            subprocess.SubprocessError,
        ) as error:
            print(f"::warning::no internal SeraPlot build from {source.name}: {error}")

    return "PyPI", None


def report(**outputs: str) -> None:
    lines = "".join(f"{name}={value}\n" for name, value in outputs.items())
    print(lines)

    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(lines)


def main() -> int:
    options = Options(
        key=os.environ.pop("SERAPLOT_BUILDS_READ_KEY", ""),
        remote=os.environ.get("SERAPLOT_BUILDS_REMOTE") or BUILDS,
    )

    with tempfile.TemporaryDirectory() as folder:
        source, wheel = first_wheel(options, Path(folder))

        if wheel is None:
            print("::warning::falling back to the published SeraPlot from PyPI")
            pip("--upgrade", "seraplot")
            report(source=source, version="", commit="")
            return 0

        pip(str(wheel.path))

    print(f"::notice::SeraPlot {wheel.version} installed from {source}")
    report(source=source, version=wheel.version, commit=wheel.commit)

    return 0


if __name__ == "__main__":
    sys.exit(main())
