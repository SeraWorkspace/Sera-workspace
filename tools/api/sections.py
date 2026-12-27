import re
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

Entries = Mapping[str, str]

SECTIONS: dict[str, "Section"] = {}


def register(name: str, kind: "type[Section]" = None) -> Callable:
    def decorate(collect: Callable[..., Iterable[tuple[str, str]]]) -> Callable:
        section = kind or Section
        SECTIONS[name] = section(name=name, collect=collect)
        return collect

    return decorate


@dataclass(frozen=True, slots=True)
class Section:
    name: str
    collect: Callable[..., Iterable[tuple[str, str]]]

    def snapshot(self) -> dict[str, str]:
        return dict(sorted(self.collect()))

    def compatible(self, recorded: str, current: str) -> bool:
        return recorded == current

    def broken(self, recorded: Entries, current: Entries) -> Iterable[str]:
        for key, value in recorded.items():
            if key not in current:
                yield f"{self.name}: '{key}' disappeared"

            elif not self.compatible(value, current[key]):
                yield f"{self.name}: '{key}' changed from '{value}' to '{current[key]}'"

    def added(self, recorded: Entries, current: Entries) -> Iterable[str]:
        return (f"{self.name}: '{key}'" for key in current if key not in recorded)


class Signatures(Section):
    def compatible(self, recorded: str, current: str) -> bool:
        before = split_parameters(recorded)
        after = split_parameters(current)

        kept = after[: len(before)] == before
        optional = all("=" in item or item.startswith("*") for item in after[len(before) :])

        return kept and optional


def split_parameters(signature: str) -> list[str]:
    inner = signature.strip().removeprefix("(").removesuffix(")")

    return [item.strip() for item in re.split(r",(?![^\[\(]*[\]\)])", inner) if item.strip()]


@cache
def source(relative: str) -> str:
    return (ROOT / relative).read_text(encoding="utf-8-sig")


def names(relative: str, pattern: str) -> Iterable[tuple[str, str]]:
    return ((match, "") for match in re.findall(pattern, source(relative), re.MULTILINE))
