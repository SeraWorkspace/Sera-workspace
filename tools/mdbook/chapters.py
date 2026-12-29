import json
import sys
from collections.abc import Callable, Iterator

Edit = Callable[[str], str]


def chapters(node: object) -> Iterator[dict]:
    if isinstance(node, dict):
        if isinstance(node.get("content"), str):
            yield node

        for child in node.values():
            yield from chapters(child)

    elif isinstance(node, list):
        for child in node:
            yield from chapters(child)


def preprocess(edit: Edit) -> None:
    if sys.argv[1:2] == ["supports"]:
        return

    _, book = json.loads(sys.stdin.buffer.read())

    for chapter in chapters(book):
        chapter["content"] = edit(chapter["content"])

    sys.stdout.buffer.write(json.dumps(book).encode("utf-8"))
