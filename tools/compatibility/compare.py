from __future__ import annotations

import json
import re
from collections.abc import Iterator
from dataclasses import dataclass
from fnmatch import fnmatchcase
from functools import cache
from pathlib import Path

HERE = Path(__file__).resolve().parent
KNOWN = HERE / "known.json"

CONTEXT = 90


@dataclass(frozen=True, slots=True)
class Normaliser:
    name: str
    pattern: re.Pattern[str]
    replacement: str
    reason: str

    def apply(self, text: str) -> str:
        return self.pattern.sub(self.replacement, text)


NORMALISERS: tuple[Normaliser, ...] = ()


@dataclass(frozen=True, slots=True)
class Known:
    reason: str
    language: str = "*"
    platform: str = "*"
    case: str = "*"

    def explains(self, language: str, platform: str, case: str) -> bool:
        pairs = (
            (language, self.language),
            (platform, self.platform),
            (case, self.case),
        )

        return all(fnmatchcase(value, pattern) for value, pattern in pairs)


@dataclass(frozen=True, slots=True)
class Difference:
    case: str
    detail: str


@cache
def known() -> tuple[Known, ...]:
    entries = json.loads(KNOWN.read_text(encoding="utf-8"))

    return tuple(Known(**entry) for entry in entries)


def normalised(path: Path) -> str:
    text = path.read_bytes().decode("utf-8", errors="backslashreplace")

    for normaliser in NORMALISERS:
        text = normaliser.apply(text)

    return text


def first_change(expected: str, actual: str) -> int:
    pairs = enumerate(zip(expected, actual))

    return next(
        (at for at, (old, new) in pairs if old != new),
        min(len(expected), len(actual)),
    )


def excerpt(text: str, at: int) -> str:
    return repr(text[max(0, at - CONTEXT) : at + CONTEXT])


def described(expected: str, actual: str) -> str:
    at = first_change(expected, actual)

    return "\n".join(
        (
            f"at character {at}, {len(expected)} expected, {len(actual)} drawn",
            f"  expected {excerpt(expected, at)}",
            f"  drawn    {excerpt(actual, at)}",
        )
    )


def ids(cases: Path) -> tuple[str, ...]:
    lines = cases.read_text(encoding="utf-8").splitlines()

    return tuple(line.split("\t", 1)[0] for line in lines)


def outcome(folder: Path, case: str) -> Path | None:
    candidates = (folder / f"{case}.html", folder / f"{case}.error")

    return next((path for path in candidates if path.is_file()), None)


def difference(case: str, reference: Path, outputs: Path) -> Difference | None:
    expected = outcome(reference, case)
    actual = outcome(outputs, case)

    if expected is None:
        return Difference(case, "no reference drawing")

    if expected.suffix == ".error":
        return Difference(case, f"the engine drew nothing: {normalised(expected)[:400]}")

    if actual is None:
        return Difference(case, "nothing was written")

    if expected.suffix != actual.suffix:
        return Difference(case, f"{actual.suffix[1:]}: {normalised(actual)[:400]}")

    old, new = normalised(expected), normalised(actual)

    return None if old == new else Difference(case, described(old, new))


def differences(corpus: Path, outputs: Path) -> Iterator[Difference]:
    for case in ids(corpus / "cases.tsv"):
        found = difference(case, corpus / "outputs", outputs)

        if found is not None:
            yield found
