from __future__ import annotations

import shutil
import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Native:
    files: tuple[str, ...]
    rid: str
    jna: str
    library: str

    def find(self, folders: list[Path]) -> Path | None:
        candidates = (folder / file for folder in folders for file in self.files)

        return next((path for path in candidates if path.is_file()), None)


NATIVES = (
    Native(("seraplot-linux-x64.so",), "linux-x64", "linux-x86-64", "libseraplot.so"),
    Native(("seraplot-linux-arm64.so",), "linux-arm64", "linux-aarch64", "libseraplot.so"),
    Native(("seraplot-macos-x64.dylib",), "osx-x64", "darwin-x86-64", "libseraplot.dylib"),
    Native(("seraplot-macos-arm64.dylib",), "osx-arm64", "darwin-aarch64", "libseraplot.dylib"),
    Native(("seraplot-win-arm64.dll",), "win-arm64", "win32-aarch64", "seraplot.dll"),
    Native(("seraplot-win-x64.dll", "seraplot.dll"), "win-x64", "win32-x86-64", "seraplot.dll"),
)

LAYOUTS: dict[str, Callable[[Native], Path]] = {
    "nuget": lambda native: Path("v2/csharp/SeraPlot/runtimes", native.rid, "native"),
    "maven": lambda native: Path("v2/java/src/main/resources", native.jna),
}


def stage(layout: Callable[[Native], Path], folders: list[Path]) -> Iterator[Path]:
    for native in NATIVES:
        source = native.find(folders)

        if source is None:
            continue

        target = layout(native) / native.library
        (ROOT / target).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, ROOT / target)

        yield target


def main(argv: list[str]) -> int:
    if len(argv) < 3 or argv[1] not in LAYOUTS:
        print(f"usage: stage.py <{'|'.join(LAYOUTS)}> <folder>...")
        return 2

    staged = list(stage(LAYOUTS[argv[1]], [Path(folder) for folder in argv[2:]]))

    for path in staged:
        print(path.as_posix())

    return 0 if staged else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
