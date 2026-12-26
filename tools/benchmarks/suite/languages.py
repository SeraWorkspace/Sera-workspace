from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from abc import ABC, abstractmethod
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
REPO = HERE.parent.parent
DRIVERS = HERE / "languages"

LANGUAGES: dict[str, type[Language]] = {}

NATIVE_FEATURES = ("--no-default-features", "--features", "ffi,sysmon,resvg")

LIBRARY_FILE = {
    "win32": "seraplot.dll",
    "darwin": "libseraplot.dylib",
}.get(sys.platform, "libseraplot.so")


def run(*parts: str | Path, cwd: Path = REPO, env: dict | None = None) -> str:
    program = shutil.which(str(parts[0])) or str(parts[0])

    done = subprocess.run(
        [program, *map(str, parts[1:])],
        cwd=cwd,
        env={**os.environ, **(env or {})},
        stdout=subprocess.PIPE,
        text=True,
    )

    if done.returncode:
        raise RuntimeError(f"{' '.join(map(str, parts))} exited with {done.returncode}")

    return done.stdout


def target() -> Path:
    return Path(os.environ.get("CARGO_TARGET_DIR", REPO / "target"))


class Language(ABC):
    name: str
    tools: tuple[str, ...]

    def __init_subclass__(cls) -> None:
        if hasattr(cls, "name"):
            LANGUAGES[cls.name] = cls

    def __init__(self, work: Path) -> None:
        self.work = work / self.name.replace("+", "p").replace("#", "sharp")

    @classmethod
    def missing(cls) -> list[str]:
        return [tool for tool in cls.tools if shutil.which(tool) is None]

    @abstractmethod
    def build(self) -> None: ...

    @abstractmethod
    def command(self) -> tuple[str | Path, ...]: ...

    def environment(self) -> dict[str, str]:
        return {}

    def fresh_copy(self, *sources: Path) -> None:
        shutil.rmtree(self.work, ignore_errors=True)
        self.work.mkdir(parents=True)

        for source in sources:
            if source.is_dir():
                shutil.copytree(source, self.work / source.name)
            else:
                shutil.copy2(source, self.work)

    def measure(self, payloads: Path, warmup: int, repeat: int) -> dict[str, dict[str, list]]:
        out = run(*self.command(), payloads, str(warmup), str(repeat), env=self.environment())

        return json.loads(out.strip().splitlines()[-1])


class Rust(Language):
    name = "Rust"
    tools = ("cargo",)

    def build(self) -> None:
        run("cargo", "bench", "--no-run", "--bench", "layers", *NATIVE_FEATURES)

    def command(self):
        return ("cargo", "bench", "-q", "--bench", "layers", *NATIVE_FEATURES, "--")


class Python(Language):
    name = "Python"
    tools = ()

    def build(self) -> None:
        return None

    def command(self):
        return (sys.executable, DRIVERS / "python" / "driver.py")


class JavaScript(Language):
    name = "JavaScript"
    tools = ("node", "wasm-pack")

    def build(self) -> None:
        package = REPO / "v2" / "npm"

        run(
            "wasm-pack",
            "build",
            "--target",
            "nodejs",
            "--out-dir",
            "v2/npm/pkg",
            "--no-default-features",
            "--features",
            "js",
        )

        self.fresh_copy(DRIVERS / "node" / "driver.js", package)

    def command(self):
        return ("node", self.work / "driver.js")


class Native(Language):
    @property
    def library(self) -> Path:
        return target() / "release" / LIBRARY_FILE

    def build(self) -> None:
        run("cargo", "build", "--release", "--lib", *NATIVE_FEATURES)
        self.build_driver()

    @abstractmethod
    def build_driver(self) -> None: ...


class CSharp(Native):
    name = "C#"
    tools = ("cargo", "dotnet")

    def build_driver(self) -> None:
        self.fresh_copy(DRIVERS / "csharp", REPO / "v2" / "csharp" / "SeraPlot")

        run(
            "dotnet",
            "build",
            self.work / "csharp" / "driver.csproj",
            "--configuration",
            "Release",
            "--output",
            self.work / "out",
            "--nologo",
            "--verbosity",
            "quiet",
        )

        shutil.copy2(self.library, self.work / "out")

    def command(self):
        return ("dotnet", self.work / "out" / "driver.dll")


class Java(Native):
    name = "Java"
    tools = ("cargo", "java", "mvn")

    def build_driver(self) -> None:
        self.fresh_copy(DRIVERS / "java", REPO / "v2" / "java")

        folder = self.work / "java"
        shutil.copy2(DRIVERS / "java" / "Driver.java", folder)

        run(
            "mvn",
            "-q",
            "-DskipTests",
            "package",
            "dependency:copy-dependencies",
            "-DincludeScope=runtime",
            cwd=folder,
        )

        run("javac", "-cp", self.classpath(), "-d", folder / "target" / "classes", "Driver.java", cwd=folder)

    def classpath(self) -> str:
        built = self.work / "java" / "target"

        return os.pathsep.join(map(str, (built / "classes", built / "dependency" / "*")))

    def command(self):
        return (
            "java",
            f"-Djna.library.path={self.library.parent}",
            "-cp",
            self.classpath(),
            "Driver",
        )


class Cpp(Native):
    name = "C++"
    tools = ("cargo", "c++")

    def build_driver(self) -> None:
        self.fresh_copy(DRIVERS / "cpp" / "driver.cpp")

        run(
            "c++",
            "-std=c++17",
            "-O2",
            "-I",
            REPO / "v2" / "cpp" / "include",
            self.work / "driver.cpp",
            "-L",
            self.library.parent,
            "-lseraplot",
            f"-Wl,-rpath,{self.library.parent}",
            "-o",
            self.work / "driver",
        )

    def command(self):
        return (self.work / "driver",)
