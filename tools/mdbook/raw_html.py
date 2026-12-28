import re

from chapters import preprocess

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


def keep_blocks_whole(content: str) -> str:
    return BLOCKS.sub(keep_whole, content)


if __name__ == "__main__":
    preprocess(keep_blocks_whole)
