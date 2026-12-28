from __future__ import annotations

import shutil
import sys
import tempfile
from collections.abc import Iterable
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "internal_builds"))

from catalog import PACKAGES, Package  # noqa: E402
from smoke import SMOKES  # noqa: E402
from version import current  # noqa: E402

from compare import Difference, differences, ids, known  # noqa: E402
from report import Result  # noqa: E402

RUNNERS = HERE / "runners"
OUTPUTS = "sortie été 東京"

SHOWN = 12
KEPT = 25

REDRAW = (
    "cargo test --release --no-default-features --features audit,ffi,sysmon "
    '--test audit -- --corpus "$PWD/corpus"'
)

ADVICE = f"""
No reference drawing is stored in the repository: the Rust engine draws them again in every run,
from the same commit. A chart that was changed on purpose needs no update here. A difference means
that this package does not draw what the engine draws on Linux from the same source.

Draw the reference again, on Linux:
  {REDRAW}

Compare a package with it:
  python tools/compatibility/check.py <package> <platform> <packages> corpus results
"""


def draw(package: Package, packages: Path, corpus: Path, room: Path) -> Path:
    built = next(iter(sorted(packages.glob(package.pattern))), None)

    if built is None:
        raise FileNotFoundError(f"{package.name} was not built")

    runner = SMOKES[package.language](built.resolve(), room, current(), RUNNERS)

    outputs = room / OUTPUTS
    outputs.mkdir()
    shutil.copy(corpus / "cases.tsv", room)

    runner.install()
    runner.sample()

    return outputs


def explain(found: Difference, package: Package, platform: str) -> str | None:
    entries = (
        entry.reason
        for entry in known()
        if entry.explains(package.language, platform, found.case)
    )

    return next(entries, None)


def keep(found: Iterable[Difference], outputs: Path, folder: Path) -> None:
    for item in found:
        for path in outputs.glob(f"{item.case}.*"):
            folder.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, folder)


def describe(found: tuple[Difference, ...], explained: int) -> None:
    for item in found[:SHOWN]:
        print(f"::group::{item.case}\n{item.detail}\n::endgroup::")

    if explained:
        print(f"{explained} differences have a reason in tools/compatibility/known.json")

    if found:
        print(f"::error::{len(found)} drawings differ from the Rust reference")
        print(ADVICE)


def main(argv: list[str]) -> int:
    name, platform, packages, corpus, results = argv[1:]
    package = PACKAGES[name]

    sys.stdout.reconfigure(encoding="utf-8")

    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        room = Path(folder).resolve()
        outputs = draw(package, Path(packages), Path(corpus), room)
        found = tuple(differences(Path(corpus), outputs))

        fresh = tuple(item for item in found if explain(item, package, platform) is None)
        keep(fresh[:KEPT], outputs, Path(results) / "drawings" / f"{name}-{platform}")

    total = len(ids(Path(corpus) / "cases.tsv"))

    result = Result(
        language=package.language,
        platform=platform,
        package=name,
        version=current().base,
        commit=current().commit,
        total=total,
        same=total - len(found),
        explained=len(found) - len(fresh),
        different=tuple(item.case for item in fresh),
    )

    result.save(Path(results))
    describe(fresh, result.explained)
    print(f"{name} on {platform}: {result.same} of {result.total} identical to the Rust reference")

    return 0 if result.passed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
