import json
from functools import cache
from pathlib import Path
from typing import Any, Callable

import numpy as np

from .plan import DRAWN_BY, Workload

TITLE = "Benchmark"
WIDTH = 900
HEIGHT = 500
BINS = 30

Data = dict[str, Any]

MAKERS: dict[str, Callable[[np.random.Generator, int], Data]] = {}


def maker(*charts: str):
    def register(make):
        MAKERS.update(dict.fromkeys(charts, make))

        return make

    return register


@maker("bar", "pie")
def categories(rng: np.random.Generator, size: int) -> Data:
    return {
        "labels": [f"item {i}" for i in range(size)],
        "values": rng.uniform(1, 1_000, size).round(2),
    }


@maker("histogram")
def sample(rng: np.random.Generator, size: int) -> Data:
    return {"values": rng.normal(50, 15, size).round(4)}


@maker("line")
def walk(rng: np.random.Generator, size: int) -> Data:
    return {
        "x": np.arange(size, dtype=float),
        "y": rng.normal(0, 1, size).cumsum().round(4),
    }


@maker("jagged")
def noise(rng: np.random.Generator, size: int) -> Data:
    return {
        "x": np.arange(size, dtype=float),
        "y": rng.uniform(0, 1_000, size).round(2),
    }


@maker("scatter")
def cloud(rng: np.random.Generator, size: int) -> Data:
    return {
        "x": rng.normal(50, 15, size).round(4),
        "y": rng.normal(50, 15, size).round(4),
    }


@cache
def make(workload: Workload) -> Data:
    rng = np.random.default_rng([workload.size, len(workload.chart)])

    return MAKERS[workload.chart](rng, workload.size)


def seraplot_arguments(workload: Workload) -> Data:
    options: Data = {
        "title": TITLE,
        "width": WIDTH,
        "height": HEIGHT,
        "max_points": workload.size,
    }

    if workload.chart == "histogram":
        options["bins"] = BINS

    return {**options, **make(workload)}


def write_payloads(folder: Path, workloads: tuple[Workload, ...]) -> None:
    folder.mkdir(parents=True, exist_ok=True)

    for workload in workloads:
        if workload.chart in DRAWN_BY:
            continue

        arguments = {
            key: value.tolist() if isinstance(value, np.ndarray) else value
            for key, value in seraplot_arguments(workload).items()
        }

        (folder / f"{workload.key}.json").write_text(json.dumps(arguments), encoding="utf-8")
