import platform
import statistics
import sys

from cases import GROUPS
from runner import run

ROUNDS = 5
REPEAT = 5
LIMIT = 90

packages = dict(zip(("before", "after"), sys.argv[1:3]))
group = sys.argv[3]


def show(runs):
    if not runs:
        return f"> {LIMIT} s"

    middle = statistics.median(runs)
    digits = 2 if middle < 10 else 1

    return f"{middle:,.{digits}f} ({min(runs):,.{digits}f} to {max(runs):,.{digits}f})"


print(f"{ROUNDS} processes per side, interleaved, {REPEAT} calls each (25 up to 1,000 items) after 3 warm-up calls, ms")
print(platform.platform(), platform.python_version(), "\n")
print("| Chart | items | before | after | ratio | same bytes |")
print("|---|---:|---:|---:|---:|---|")

for case in GROUPS[group]:
    for size in case.sizes:
        runs = {side: [] for side in packages}
        digests = {side: None for side in packages}
        stalled = set()

        for _ in range(ROUNDS):
            for side, package in packages.items():
                if side in stalled:
                    continue

                result = run(package, "time", group, case.name, size, REPEAT if size > 1_000 else 25, timeout=LIMIT)

                if result is None:
                    stalled.add(side)
                    continue

                runs[side].append(result["ms"])
                digests[side] = result["digest"]

        both = all(runs.values())
        before, after = runs["before"], runs["after"]
        ratio = f"x{statistics.median(before) / statistics.median(after):.1f}" if both else ""
        same = digests["before"] == digests["after"] if both else "not comparable"

        print(f"| {case.name} | {size:,} | {show(before)} | {show(after)} | {ratio} | {same} |", flush=True)
