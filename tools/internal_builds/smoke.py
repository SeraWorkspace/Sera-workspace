from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
import venv
from abc import ABC, abstractmethod
from pathlib import Path
from zipfile import ZipFile

from catalog import PACKAGES
from version import ROOT, Version, current

SAMPLES = Path(__file__).resolve().parent / "samples"
WINDOWS = sys.platform == "win32"
TIMEOUT = 900

SMOKES: dict[str, type[Smoke]] = {}


class Smoke(ABC):
    language: str

    def __init_subclass__(cls) -> None:
        SMOKES[cls.language] = cls

    def __init__(
        self,
        package: Path,
        room: Path,
        version: Version,
        samples: Path = SAMPLES,
    ) -> None:
        self.package = package
        self.room = room
        self.version = version
        self.samples = samples

    @property
    def variables(self) -> dict[str, str]:
        return {
            "SMOKE_VERSION": self.version.crate,
            "SMOKE_BAR": (SAMPLES / "bar.json").read_text(encoding="utf-8").strip(),
            "SMOKE_HOVER": (SAMPLES / "hover.json").read_text(encoding="utf-8").strip(),
        }

    def run(self, program: str | Path, *arguments: str | Path) -> None:
        command = [
            shutil.which(str(program)) or str(program),
            *map(str, arguments),
        ]

        print("$", *command, flush=True)

        subprocess.run(
            command,
            cwd=self.room,
            env={**os.environ, **self.variables},
            check=True,
            timeout=TIMEOUT,
        )

    def copy_sample(self) -> None:
        shutil.copytree(self.samples / self.language, self.room, dirs_exist_ok=True)

    @abstractmethod
    def install(self) -> None: ...

    @abstractmethod
    def sample(self) -> None: ...

    def draw(self) -> None:
        self.sample()


class PythonSmoke(Smoke):
    language = "python"

    @property
    def python(self) -> Path:
        folder = "Scripts" if WINDOWS else "bin"

        return self.room / "venv" / folder / "python"

    def install(self) -> None:
        self.copy_sample()
        venv.create(self.room / "venv", with_pip=True)
        self.run(self.python, "-m", "pip", "install", self.package)

    def sample(self) -> None:
        self.run(self.python, "sample.py")

    def draw(self) -> None:
        self.run(self.python, ROOT / "tools" / "release" / "smoke.py")
        self.sample()


class NpmSmoke(Smoke):
    language = "npm"

    def install(self) -> None:
        self.copy_sample()
        self.run("npm", "init", "--yes")
        self.run("npm", "install", self.package)

    def sample(self) -> None:
        self.run("node", "sample.js")


class NugetSmoke(Smoke):
    language = "nuget"

    @property
    def variables(self) -> dict[str, str]:
        return {
            **super().variables,
            "NUGET_PACKAGES": str(self.room / "cache"),
            "SERAPLOT_VERSION": self.version.semver,
        }

    def install(self) -> None:
        self.copy_sample()

        feed = self.room / "feed"
        feed.mkdir()
        shutil.copy(self.package, feed)

        self.run("dotnet", "restore")

    def sample(self) -> None:
        self.run("dotnet", "run", "--no-restore")


class JavaSmoke(Smoke):
    language = "java"

    def maven(self, *arguments: str) -> None:
        self.run(
            "mvn",
            "-B",
            "-ntp",
            f"-Dmaven.repo.local={self.room / 'repository'}",
            f"-Dseraplot.version={self.version.maven}",
            *arguments,
        )

    def install(self) -> None:
        self.copy_sample()
        self.maven("install:install-file", f"-Dfile={self.package}")

    def sample(self) -> None:
        self.maven("compile", "exec:java")


class CppSmoke(Smoke):
    language = "cpp"

    @property
    def program(self) -> Path:
        return self.room / "build" / ("sample.exe" if WINDOWS else "sample")

    @property
    def variables(self) -> dict[str, str]:
        return {
            **super().variables,
            "SERAPLOT_TARGET_DIR": str(self.room / "lib"),
        }

    def install(self) -> None:
        self.copy_sample()

        with ZipFile(self.package) as bundle:
            bundle.extractall(self.room)

        if WINDOWS:
            self.run("cmd", "/c", "build.bat", "sample.cpp")
            return

        library = self.room / "lib"
        self.program.parent.mkdir(exist_ok=True)

        self.run(
            "c++",
            "-std=c++17",
            "-Iinclude",
            "sample.cpp",
            f"-L{library}",
            "-lseraplot",
            f"-Wl,-rpath,{library}",
            "-o",
            self.program,
        )

    def sample(self) -> None:
        self.run(self.program)


def verdict(name: str, packages: Path) -> str:
    package = PACKAGES[name]
    found = sorted(packages.glob(package.pattern))

    if not found:
        print(f"::error::{name} was not built")
        return "missing"

    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as room:
        smoke = SMOKES[package.language](found[0].resolve(), Path(room).resolve(), current())

        try:
            smoke.install()
            smoke.draw()
        except (OSError, subprocess.SubprocessError) as error:
            print(f"::error::{name} failed its smoke test: {error}")
            return "failed"

    return "passed"


def main(argv: list[str]) -> int:
    name, platform, packages, results = argv[1:]
    status = verdict(name, Path(packages))

    out = Path(results)
    out.mkdir(parents=True, exist_ok=True)

    result = {
        "package": name,
        "platform": platform,
        "status": status,
    }

    (out / f"{name}@{platform}.json").write_text(json.dumps(result), encoding="utf-8")
    print(f"{name} on {platform}: {status}")

    return 0 if status == "passed" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
