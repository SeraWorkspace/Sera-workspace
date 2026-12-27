import re
from collections.abc import Iterator
from dataclasses import dataclass
from typing import ClassVar

HEADINGS = re.compile(
    r"(?P<skipped><(?P<block>script|style|pre)\b.*?</(?P=block)>"
    r'|<div class="sp-panel-source">\s*<h2\b)'
    r"|<h2>(?P<title>.*?)</h2>",
    re.S | re.I,
)

IDENTIFIER = re.compile(r'\sid="([^"]+)"')

TAG = re.compile(r"<[^>]+>")


def slug(title: str) -> str:
    text = TAG.sub("", title).strip().lower()

    return "".join(
        "-" if char.isspace() else char
        for char in text
        if char.isalnum() or char.isspace() or char in "-_"
    )


@dataclass(frozen=True, slots=True)
class Outline:
    taken: set[str]

    markup: ClassVar[str] = '<h2 id="{key}"><a class="header" href="#{key}">{title}</a></h2>'

    @classmethod
    def of(cls, document: str) -> "Outline":
        return cls(set(IDENTIFIER.findall(document)))

    def candidates(self, stem: str) -> Iterator[str]:
        yield stem

        number = 1

        while True:
            yield f"{stem}-{number}"

            number += 1

    def reserve(self, title: str) -> str:
        key = next(key for key in self.candidates(slug(title)) if key not in self.taken)
        self.taken.add(key)

        return key

    def heading(self, match: re.Match[str]) -> str:
        if match.group("skipped"):
            return match.group(0)

        title = match.group("title")

        return self.markup.format(key=self.reserve(title), title=title)

    def apply(self, block: str) -> str:
        return HEADINGS.sub(self.heading, block)
