import argparse
import json
import sys
from pathlib import Path

import runtime
import static
from sections import SECTIONS

SNAPSHOT = Path(__file__).with_name("public_api.json")

COMMANDS = {}

GUIDANCE = """
The public API changed in a way that breaks existing callers.

If this is an accident, restore the old name, signature or keyword. A rename keeps the old name
as an alias.

If it is on purpose:
  1. read docs/about/stability.md, section "Breaking changes";
  2. rebuild the extension from your branch: maturin develop;
  3. run: python tools/api/snapshot.py update
  4. commit tools/api/public_api.json and say what breaks in the pull request.
"""


def command(function):
    COMMANDS[function.__name__] = function

    return function


def current() -> dict[str, dict[str, str]]:
    return {name: section.snapshot() for name, section in sorted(SECTIONS.items())}


@command
def update() -> int:
    text = json.dumps(current(), indent=1, sort_keys=True, ensure_ascii=False)

    SNAPSHOT.write_text(text + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {SNAPSHOT}")

    return 0


@command
def check() -> int:
    recorded = json.loads(SNAPSHOT.read_text(encoding="utf-8"))
    live = current()
    broken, added = [], []

    for name, entries in recorded.items():
        section = SECTIONS.get(name)

        if section is None:
            broken.append(f"{name}: the whole section is no longer collected")
            continue

        broken.extend(section.broken(entries, live[name]))
        added.extend(section.added(entries, live[name]))

    for line in added:
        print(f"new, not in the snapshot yet: {line}")

    for line in broken:
        print(f"BROKEN {line}", file=sys.stderr)

    if broken:
        print(GUIDANCE, file=sys.stderr)

        return 1

    total = sum(map(len, recorded.values()))
    print(f"public API kept: {total} recorded entries, {len(added)} new")

    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Record or check the public API of SeraPlot")
    parser.add_argument("action", choices=sorted(COMMANDS))

    return COMMANDS[parser.parse_args().action]()


if __name__ == "__main__":
    sys.exit(main())
