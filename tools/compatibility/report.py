from __future__ import annotations

import json
from collections.abc import Iterable, Iterator
from dataclasses import asdict, dataclass, field
from pathlib import Path


@dataclass(frozen=True, slots=True)
class Result:
    language: str
    platform: str
    package: str
    version: str
    commit: str
    total: int
    same: int
    explained: int
    different: tuple[str, ...] = field(default=())

    @property
    def passed(self) -> bool:
        return self.total > 0 and not self.different

    def save(self, folder: Path) -> Path:
        folder.mkdir(parents=True, exist_ok=True)

        path = folder / f"{self.package}@{self.platform}.json"
        path.write_text(json.dumps(asdict(self), indent=2) + "\n", encoding="utf-8")

        return path


def read(path: Path) -> Result:
    fields = json.loads(path.read_text(encoding="utf-8"))

    return Result(**{**fields, "different": tuple(fields["different"])})


def load(folder: Path) -> tuple[Result, ...]:
    return tuple(read(path) for path in sorted(folder.rglob("*@*.json")))


def by_cell(results: Iterable[Result]) -> dict[tuple[str, str], list[Result]]:
    cells: dict[tuple[str, str], list[Result]] = {}

    for result in results:
        cells.setdefault((result.language, result.platform), []).append(result)

    return cells


def failing(results: Iterable[Result]) -> Iterator[Result]:
    return (result for result in results if not result.passed)
