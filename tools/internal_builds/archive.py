from __future__ import annotations

import sys
from collections.abc import Iterator
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from catalog import PLATFORMS, Platform
from version import ROOT, current

CPP = ROOT / "v2" / "cpp"

SHARED_FILES = {
    "include/chart.hpp": CPP / "include" / "chart.hpp",
    "include/seraplot.g.h": CPP / "include" / "seraplot.g.h",
    "README.md": CPP / "README.md",
    "LICENSE": ROOT / "LICENSE",
}

PLATFORM_FILES = {
    "win-x64": {
        "build.bat": CPP / "build.bat",
    },
}


def contents(platform: Platform, library: Path) -> Iterator[tuple[str, Path]]:
    yield from SHARED_FILES.items()
    yield from PLATFORM_FILES.get(platform.name, {}).items()

    yield f"lib/{platform.library}", library

    if platform.name == "win-x64":
        yield "lib/seraplot.dll.lib", library.with_suffix(".lib")


def pack(platform: Platform, library: Path, out: Path) -> Path:
    archive = out / f"seraplot-cpp-{current().semver}-{platform.name}.zip"

    with ZipFile(archive, "w", ZIP_DEFLATED) as bundle:
        for name, path in contents(platform, library):
            bundle.write(path, name)

    return archive


def main(argv: list[str]) -> int:
    natives, out = map(Path, argv[1:])
    out.mkdir(parents=True, exist_ok=True)

    packed = [
        pack(platform, natives / platform.native, out)
        for platform in PLATFORMS.values()
        if (natives / platform.native).is_file()
    ]

    for archive in packed:
        print(f"{archive.name}: {archive.stat().st_size} bytes")

    return 0 if packed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
