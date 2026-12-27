import json
import sys
from pathlib import Path
from time import perf_counter

import seraplot


def call_ms(chart: str, arguments: dict) -> float:
    started = perf_counter()
    getattr(seraplot, chart)(**arguments).html

    return (perf_counter() - started) * 1_000


def main(folder: str, warmup: str, repeat: str) -> None:
    seraplot.set_auto_display(False)

    results = {}

    for path in sorted(Path(folder).glob("*.json")):
        chart = path.stem.partition("-")[0]
        arguments = json.loads(path.read_text(encoding="utf-8"))

        for _ in range(int(warmup)):
            call_ms(chart, arguments)

        results[path.stem] = {
            "call": [call_ms(chart, arguments) for _ in range(int(repeat))],
        }

    print(json.dumps(results))


main(*sys.argv[1:])
