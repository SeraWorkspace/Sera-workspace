import hashlib
import json
import re
import statistics
import sys
import time

import seraplot as sp
from cases import GROUPS

sp.set_auto_display(False)

IDS = re.compile(r"sp\d+|c3d\d+")


def digest(chart):
    html = chart.html if hasattr(chart, "html") else str(chart)

    return hashlib.sha256(html.encode()).hexdigest()[:16], len(html)


def demos():
    out = {}

    for family, entry in sorted(sp.chart_variants().items()):
        for variant in entry["variants"]:
            key = f"{family}/{variant['key']}"

            try:
                out[key] = digest(sp.demo(family, variant["key"]))
            except Exception as error:
                out[key] = f"{type(error).__name__}: {error}"[:120]

    return out


def scaled():
    return {
        f"{case.name} {size}": digest(case.build(size)())
        for group in GROUPS.values()
        for case in group
        for size in case.sizes[:2]
    }


def timed(group, name, size, repeat):
    case = next(c for c in GROUPS[group] if c.name == name)

    for _ in range(3):
        case.build(case.sizes[0])()

    call = case.build(size)
    runs = []

    for _ in range(repeat):
        started = time.perf_counter()
        chart = call()
        runs.append((time.perf_counter() - started) * 1000)

        if sum(runs) > 20_000:
            break

    return {"ms": statistics.median(runs), "digest": digest(chart)}


mode, *rest = sys.argv[1:]

if mode == "identity":
    result = {**demos(), **scaled()}
else:
    result = timed(rest[0], rest[1], int(rest[2]), int(rest[3]))

print(json.dumps(result))
