import argparse
import gc
import json
import tempfile
from collections.abc import Callable
from pathlib import Path
from time import perf_counter

from . import data
from .libraries import LIBRARIES, Library
from .plan import Workload

MIN_RUNS = 3

STAGES: dict[str, Callable] = {}


def stage(name: str):
    def register(run):
        STAGES[name] = run

        return run

    return register


def elapsed(marks: list[float], names: tuple[str, ...]) -> dict[str, float]:
    spans = zip(names, marks, marks[1:])

    return {name: (end - start) * 1_000 for name, start, end in spans}


@stage("html")
def to_html(library: Library, workload: Workload, values: data.Data, folder: Path) -> dict:
    marks = [perf_counter()]

    figure = library.figure(workload, values)
    marks.append(perf_counter())

    text = library.html(figure)
    marks.append(perf_counter())

    library.discard(figure)

    return {**elapsed(marks, ("figure", "html")), "bytes": len(text.encode())}


@stage("png")
def to_png(library: Library, workload: Workload, values: data.Data, folder: Path) -> dict:
    path = folder / "chart.png"
    marks = [perf_counter()]

    figure = library.figure(workload, values)
    marks.append(perf_counter())

    library.png(figure, path)
    marks.append(perf_counter())

    library.discard(figure)

    return {**elapsed(marks, ("figure", "png")), "bytes": path.stat().st_size}


def repeat(run: Callable[[], dict], warmup: int, count: int, budget: float) -> list[dict]:
    for _ in range(warmup):
        run()

    runs = []
    started = perf_counter()

    while len(runs) < count:
        gc.collect()
        runs.append(run())

        if len(runs) >= MIN_RUNS and perf_counter() - started > budget:
            break

    return runs


def measure(args: argparse.Namespace) -> list[dict]:
    library = LIBRARIES[args.library]()
    library.load()

    if args.stage == "png":
        library.open_exporter()

    workload = Workload(args.chart, args.size)
    values = data.make(workload)

    try:
        with tempfile.TemporaryDirectory() as folder:
            return repeat(
                lambda: STAGES[args.stage](library, workload, values, Path(folder)),
                args.warmup,
                args.repeat,
                args.budget,
            )
    finally:
        if args.stage == "png":
            library.close_exporter()


def write_page(args: argparse.Namespace) -> list[dict]:
    library = LIBRARIES[args.library]()
    library.load()

    workload = Workload(args.chart, args.size)
    figure = library.figure(workload, data.make(workload))
    Path(args.page).write_text(library.html(figure), encoding="utf-8")

    return []


def load_once(args: argparse.Namespace) -> list[dict]:
    library = LIBRARIES[args.library]()
    started = perf_counter()
    library.load()

    return [{"import": (perf_counter() - started) * 1_000}]


COMMANDS = {
    "html": measure,
    "png": measure,
    "page": write_page,
    "import": load_once,
}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("stage", choices=COMMANDS)
    parser.add_argument("library", choices=LIBRARIES)
    parser.add_argument("--chart", default="bar")
    parser.add_argument("--size", type=int, default=10)
    parser.add_argument("--warmup", type=int, default=0)
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--budget", type=float, default=30.0)
    parser.add_argument("--page")

    args = parser.parse_args()

    print(json.dumps(COMMANDS[args.stage](args)))


if __name__ == "__main__":
    main()
