from __future__ import annotations

from collections.abc import Iterator
from dataclasses import dataclass


@dataclass(frozen=True)
class Platform:
    name: str
    runner: str
    wheel_target: str
    manylinux: str
    wheel_tag: str
    rust_target: str
    library: str
    native: str
    pythons: tuple[str, ...]


@dataclass(frozen=True)
class Package:
    name: str
    language: str
    artifact: str
    pattern: str
    platforms: tuple[str, ...]
    python: str = "3.12"


PLATFORMS = {
    platform.name: platform
    for platform in (
        Platform(
            name="linux-x64",
            runner="ubuntu-latest",
            wheel_target="x86_64",
            manylinux="auto",
            wheel_tag="*linux*x86_64",
            rust_target="x86_64-unknown-linux-gnu",
            library="libseraplot.so",
            native="seraplot-linux-x64.so",
            pythons=("3.11", "3.12"),
        ),
        Platform(
            name="win-x64",
            runner="windows-latest",
            wheel_target="x64",
            manylinux="",
            wheel_tag="win_amd64",
            rust_target="x86_64-pc-windows-msvc",
            library="seraplot.dll",
            native="seraplot-win-x64.dll",
            pythons=("3.11",),
        ),
        Platform(
            name="macos-arm64",
            runner="macos-latest",
            wheel_target="aarch64-apple-darwin",
            manylinux="",
            wheel_tag="macosx*arm64",
            rust_target="aarch64-apple-darwin",
            library="libseraplot.dylib",
            native="seraplot-macos-arm64.dylib",
            pythons=("3.11",),
        ),
    )
}


def wheels() -> Iterator[Package]:
    for platform in PLATFORMS.values():
        for python in platform.pythons:
            tag = f"cp{python.replace('.', '')}"

            yield Package(
                name=f"python-{platform.name}-{tag}",
                language="python",
                artifact=f"package-python-{platform.name}",
                pattern=f"seraplot-*-{tag}-{tag}-{platform.wheel_tag}.whl",
                platforms=(platform.name,),
                python=python,
            )


def archives() -> Iterator[Package]:
    for platform in PLATFORMS.values():
        yield Package(
            name=f"cpp-{platform.name}",
            language="cpp",
            artifact="package-cpp",
            pattern=f"seraplot-cpp-*-{platform.name}.zip",
            platforms=(platform.name,),
        )


PACKAGES = {
    package.name: package
    for package in (
        *wheels(),
        Package("npm", "npm", "package-npm", "seraplot-*.tgz", ("linux-x64",)),
        Package("nuget", "nuget", "package-nuget", "SeraPlot.*.nupkg", tuple(PLATFORMS)),
        Package("java", "java", "package-java", "seraplot-*.jar", tuple(PLATFORMS)),
        *archives(),
    )
}
