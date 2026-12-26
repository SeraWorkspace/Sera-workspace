from __future__ import annotations

import sys
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PAGE = ROOT / "docs" / "about" / "compatibility.md"

sys.path.insert(0, str(HERE.parent / "internal_builds"))

from catalog import PLATFORMS  # noqa: E402

from compare import NORMALISERS, known  # noqa: E402
from report import Result, by_cell, load  # noqa: E402

LANGUAGES = {
    "python": "Python",
    "npm": "JavaScript (WASM)",
    "nuget": "C#",
    "java": "Java",
    "cpp": "C++",
}

SYSTEMS = {
    "linux-x64": "Linux x64",
    "win-x64": "Windows x64",
    "macos-arm64": "macOS arm64",
}


@dataclass(frozen=True, slots=True)
class Words:
    language: str
    of: str
    explained: str
    failed: str
    absent: str
    source: str
    none: str
    normalised: str
    reasons: str


WORDS = {
    "en": Words(
        language="Language",
        of="{same} of {total} identical",
        explained="{count} explained below",
        failed="{count} differ",
        absent="not run",
        source="SeraPlot {version}, commit `{commit}`.",
        none="Nothing is removed from the drawings before they are compared.",
        normalised="Removed from both drawings before they are compared:",
        reasons="Differences with a known reason:",
    ),
    "fr": Words(
        language="Langage",
        of="{same} sur {total} identiques",
        explained="{count} expliqués plus bas",
        failed="{count} différents",
        absent="non exécuté",
        source="SeraPlot {version}, commit `{commit}`.",
        none="Rien n'est retiré des dessins avant la comparaison.",
        normalised="Retiré des deux dessins avant la comparaison :",
        reasons="Différences dont la raison est connue :",
    ),
}


def cell(results: list[Result] | None, words: Words) -> str:
    if not results:
        return words.absent

    same = sum(result.same for result in results)
    total = sum(result.total for result in results)
    explained = sum(result.explained for result in results)
    different = sum(len(result.different) for result in results)

    notes = (
        (words.explained, explained),
        (words.failed, different),
    )

    parts = [words.of.format(same=same, total=total)]
    parts.extend(text.format(count=count) for text, count in notes if count)

    return ", ".join(parts)


def row(cells: list[str]) -> str:
    return f"| {' | '.join(cells)} |"


def matrix(results: tuple[Result, ...], words: Words) -> Iterator[str]:
    cells = by_cell(results)

    yield row([words.language, *(SYSTEMS[name] for name in PLATFORMS)])
    yield row(["---"] * (len(PLATFORMS) + 1))

    for language, title in LANGUAGES.items():
        found = (cells.get((language, platform)) for platform in PLATFORMS)
        yield row([title, *(cell(results, words) for results in found)])


def notes(words: Words) -> Iterator[str]:
    if NORMALISERS:
        yield words.normalised
        yield ""
        yield from (f"- {item.name}: {item.reason}" for item in NORMALISERS)
    else:
        yield words.none

    if known():
        yield ""
        yield words.reasons
        yield ""
        yield from (f"- {reason}" for reason in dict.fromkeys(item.reason for item in known()))


def section(results: tuple[Result, ...], words: Words) -> str:
    newest = results[0]

    lines = (
        *matrix(results, words),
        "",
        words.source.format(version=newest.version, commit=newest.commit[:8]),
        "",
        *notes(words),
    )

    return "\n".join(lines)


def marks(language: str) -> tuple[str, str]:
    return f"<!-- compatibility:{language} -->", f"<!-- /compatibility:{language} -->"


def filled(page: str, language: str, text: str) -> str:
    start, end = marks(language)
    before, rest = page.split(start, 1)
    _, after = rest.split(end, 1)

    return f"{before}{start}\n\n{text}\n\n{end}{after}"


def main(argv: list[str]) -> int:
    results = load(Path(argv[1]))

    if not results:
        print("::error::no compatibility result to publish")
        return 1

    page = PAGE.read_text(encoding="utf-8")

    for language, words in WORDS.items():
        page = filled(page, language, section(results, words))

    PAGE.write_text(page, encoding="utf-8", newline="\n")
    print(section(results, WORDS["en"]))

    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv))
