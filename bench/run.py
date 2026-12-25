import json
import statistics
import subprocess
import sys
import time

import numpy as np

import seraplot as sp

sp.set_auto_display(False)

N = 1_000_000
RNG = np.random.default_rng(7)
GROUPS = [f"g{i}" for i in range(5)]


def timed(build, repeat=5):
    runs = []

    for _ in range(repeat):
        started = time.perf_counter()
        chart = build()
        runs.append(time.perf_counter() - started)

    html = chart.html if hasattr(chart, "html") else str(chart)
    return {"median_ms": round(statistics.median(runs) * 1000, 1), "html_kb": round(len(html) / 1024, 1)}


def import_ms(repeat=15):
    code = "import time;t=time.perf_counter();import seraplot;print(time.perf_counter()-t)"
    runs = [float(subprocess.run([sys.executable, "-c", code], capture_output=True, text=True).stdout) for _ in range(repeat)]
    return round(statistics.median(runs) * 1000, 2)


values = RNG.normal(size=N)
labels = [GROUPS[i % len(GROUPS)] for i in range(N)]

cases = {
    "import": import_ms(),
    "box_1m_numpy": timed(lambda: sp.boxplot("b", labels=labels, values=values)),
    "box_1m_list": timed(lambda: sp.boxplot("b", labels=labels, values=values.tolist())),
    "line_1m": timed(lambda: sp.line("l", labels=[str(i) for i in range(N)], values=values.tolist()), repeat=3),
    "bar_10k": timed(lambda: sp.bar("b", labels=[str(i) for i in range(10_000)], values=values[:10_000].tolist())),
}

print(json.dumps(cases, indent=1))
