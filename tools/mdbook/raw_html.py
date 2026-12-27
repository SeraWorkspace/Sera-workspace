import json
import re
import sys
from collections.abc import Iterator

FENCE = r"^[ \t]*(?P<fence>`{3,}|~{3,}).*?^[ \t]*(?P=fence)[ \t]*$"

RAW_PRE = r"^[ \t]{0,3}<(?:pre\b|[^\n]*?<pre\b).*?</pre>"

BLOCKS = re.compile(f"{FENCE}|(?P<pre>{RAW_PRE})", re.MULTILINE | re.DOTALL)

BLANK_LINES = re.compile(r"\r?\n(?:[ \t]*\r?\n)+")

LINE_BREAK = "&#10;"


def encode_blank_lines(match: re.Match[str]) -> str:
    blank = match.group().count("\n") - 1

    return LINE_BREAK * blank + "\n"


def keep_whole(match: re.Match[str]) -> str:
    if match.group("pre") is None:
        return match.group()

    return BLANK_LINES.sub(encode_blank_lines, match.group())


def chapters(node: object) -> Iterator[dict]:
    if isinstance(node, dict):
        if isinstance(node.get("content"), str):
            yield node

        for child in node.values():
            yield from chapters(child)

    elif isinstance(node, list):
        for child in node:
            yield from chapters(child)


def main() -> None:
    if sys.argv[1:2] == ["supports"]:
        return

    _, book = json.loads(sys.stdin.buffer.read())

    for chapter in chapters(book):
        chapter["content"] = BLOCKS.sub(keep_whole, chapter["content"])

    sys.stdout.buffer.write(json.dumps(book).encode("utf-8"))


if __name__ == "__main__":
    main()
