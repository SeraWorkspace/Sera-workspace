from __future__ import annotations

import json
import re
import sys
from collections import Counter
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path

NUMBER = re.compile(r"\d+(?:\.\d+)?(?:[eE][-+]?\d+)?")
IDENTIFIER_TAIL = re.compile(r"(?:[A-Za-z_]|[A-Za-z]-)$")

VERDICTS = ("exact", "tolerant", "differ", "missing", "error")
PASSING = frozenset({"exact", "tolerant"})


def tokens(text: str) -> Iterator[tuple[bool, str]]:
    cursor = 0

    for match in NUMBER.finditer(text):
        yield False, text[cursor : match.start()]
        yield True, match.group()
        cursor = match.end()

    yield False, text[cursor:]


def decimals(number: str) -> int:
    mantissa = number.lower().split("e")[0]
    return len(mantissa.split(".")[1]) if "." in mantissa else 0


def close(left: str, right: str) -> bool:
    a, b = float(left), float(right)
    unit = 10.0 ** -max(decimals(left), decimals(right))

    return abs(a - b) <= max(1e-9 * max(abs(a), abs(b)), 1.01 * unit)


@dataclass(slots=True)
class Renaming:
    forward: dict[str, str] = field(default_factory=dict)
    backward: dict[str, str] = field(default_factory=dict)

    def accepts(self, left: str, right: str) -> bool:
        known_right = self.forward.setdefault(left, right)
        known_left = self.backward.setdefault(right, left)

        return known_right == right and known_left == left


def tolerant(reference: str, candidate: str) -> bool:
    left = list(tokens(reference))
    right = list(tokens(candidate))

    if len(left) != len(right):
        return False

    renaming = Renaming()
    previous = ""

    for (is_number, a), (_, b) in zip(left, right):
        if not is_number:
            if a != b:
                return False
            previous = a
            continue

        if a == b:
            continue

        identifier = IDENTIFIER_TAIL.search(previous) and "." not in a + b

        if identifier and renaming.accepts(a, b):
            continue

        if identifier or not close(a, b):
            return False

    return True


def verdict(reference: str, candidate: str | None, error: str | None) -> str:
    if error is not None:
        return "error"

    if candidate is None:
        return "missing"

    if candidate == reference:
        return "exact"

    return "tolerant" if tolerant(reference, candidate) else "differ"


@dataclass(slots=True)
class Report:
    language: str
    counts: dict[str, Counter] = field(default_factory=dict)
    failures: list[str] = field(default_factory=list)
    manifest_equal: bool = True
    typed_expected: int = 0
    typed_missing: list[str] = field(default_factory=list)

    def add(self, kind: str, case_id: str, outcome: str) -> None:
        self.counts.setdefault(kind, Counter())[outcome] += 1

        if outcome not in PASSING:
            self.failures.append(f"{outcome:8} {case_id}")

    @property
    def passed(self) -> bool:
        return self.manifest_equal and not self.failures and not self.typed_missing

    def row(self, kind: str) -> str:
        counts = self.counts.get(kind, Counter())
        total = sum(counts.values())
        good = sum(counts[v] for v in PASSING)

        return f"{good}/{total}"


def compare(reference: dict, results: dict) -> Report:
    report = Report(results["language"])
    report.manifest_equal = results.get("manifest") == reference["manifest"]

    typed = results.get("typed", {})
    report.typed_expected = typed.get("expected", 0)
    report.typed_missing = typed.get("missing", [])

    outputs = results.get("outputs", {})
    errors = results.get("errors", {})

    for case in reference["cases"]:
        if case.get("panic") or case.get("output") is None:
            continue

        outcome = verdict(case["output"], outputs.get(case["id"]), errors.get(case["id"]))
        report.add(case["kind"], case["id"], outcome)

    return report


def markdown(reports: list[Report]) -> str:
    lines = [
        "| Language | Manifest | Families x variants | Methods and aliases | Typed wrappers |",
        "|---|---|---:|---:|---:|",
    ]

    for report in reports:
        manifest = "same" if report.manifest_equal else "DIFFERS"
        typed = report.typed_expected - len(report.typed_missing)

        lines.append(
            f"| {report.language} | {manifest} | {report.row('family')} "
            f"| {report.row('method')} | {typed}/{report.typed_expected} |"
        )

    return "\n".join(lines)


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print("usage: compare.py reference.json results.json [results.json ...]", file=sys.stderr)
        return 2

    reference = json.loads(Path(argv[1]).read_text(encoding="utf-8"))

    reports = [
        compare(reference, json.loads(Path(path).read_text(encoding="utf-8")))
        for path in argv[2:]
    ]

    print(markdown(reports))

    for report in reports:
        for line in report.failures[:40] + [f"untyped  {name}" for name in report.typed_missing]:
            print(f"{report.language}: {line}")

        if not report.manifest_equal:
            print(f"{report.language}: the binding's api_manifest differs from the core's")

    return 0 if all(report.passed for report in reports) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
