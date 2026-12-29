from __future__ import annotations

import array
import json
import re
import sys
import threading
import unittest
import warnings
from collections import Counter
from typing import Callable, NamedTuple

import seraplot as sp

try:
    import numpy as np
except ImportError:
    np = None

try:
    import pandas as pd
except ImportError:
    pd = None

try:
    import polars as pl
except ImportError:
    pl = None

SMALL = 10
LARGE = 5_000
CHARTS = ("scatter", "line", "histogram", "bar", "boxplot")


def shape(chart: sp.Chart) -> str:
    return re.sub(r"(?<=[a-z_])\d+(?=['\"\]_ ])", "", chart.html)


def column(size: int) -> list[float]:
    return [((at * 37) % 101) * 0.25 for at in range(size)]


HIDDEN_LABEL = re.compile(r'<text[^>]* display="none"')

CROWDED = {
    "gauge": {
        "title": "Crowded",
        "value": 72,
        "min_val": 0,
        "max_val": 100,
        "label": "Score",
        "variant": "radial",
    },
    "line": {
        "title": "Crowded",
        "x_labels": ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] * 2,
        "values": [102, 108, 101, 96, 89, 94, 110, 124, 119, 131, 127, 142, 138, 151],
        "variant": "momentum",
    },
}


def crossings(draw: Callable[[], object]) -> Counter:
    seen = Counter()

    def watch(frame, event, function):
        if event in ("call", "c_call"):
            seen[event] += 1

    sys.setprofile(watch)

    try:
        draw()
    finally:
        sys.setprofile(None)

    return seen


def calls_for(chart: str, values: object) -> dict[str, object]:
    size = len(values)

    if chart in ("scatter", "line"):
        return {"x": values, "y": values}

    if chart == "boxplot":
        return {"labels": ["a"], "series": [values]}

    return {"labels": [str(at) for at in range(size)], "values": values}


class Crossings(unittest.TestCase):
    def test_the_number_of_calls_does_not_depend_on_the_number_of_points(self):
        for chart in CHARTS:
            with self.subTest(chart=chart):
                draw = getattr(sp, chart)
                small, large = (calls_for(chart, column(size)) for size in (SMALL, LARGE))

                draw(**small)

                self.assertEqual(
                    crossings(lambda: draw(**small)),
                    crossings(lambda: draw(**large)),
                )

    def test_a_chart_is_drawn_by_one_native_call(self):
        given = calls_for("scatter", column(LARGE))
        seen = crossings(lambda: sp.scatter(**given))

        self.assertLessEqual(seen["c_call"], 2)
        self.assertLessEqual(seen["call"], 2)


class Labels(unittest.TestCase):
    def test_colliding_labels_are_hidden_as_they_are_from_text(self):
        for chart, given in CROWDED.items():
            with self.subTest(chart=chart):
                drawn = getattr(sp, chart)(**given)
                written = sp.Chart(sp.seraplot._sera_call(chart, json.dumps(given)))

                self.assertRegex(drawn.html, HIDDEN_LABEL)
                self.assertEqual(shape(written), shape(drawn))


class Kind(NamedTuple):
    name: str
    build: Callable[[list[float]], object]


def reversed_view(values: list[float]) -> object:
    return np.array(values[::-1])[::-1]


def read_only(values: list[float]) -> object:
    items = np.array(values)
    items.setflags(write=False)

    return items


def one_column_of_a_table(values: list[float]) -> object:
    return np.array([values, values]).T[:, 0]


def unaligned(values: list[float]) -> object:
    record = np.zeros(len(values), dtype=[("flag", "u1"), ("value", "f8")])
    record["value"] = values

    return record["value"]


PLAIN_KINDS = (
    Kind("tuple", tuple),
    Kind("array", lambda values: array.array("d", values)),
    Kind("memoryview", lambda values: memoryview(array.array("d", values))),
)

NUMPY_KINDS = (
    Kind("float64", lambda values: np.array(values)),
    Kind("float32", lambda values: np.array(values, dtype="f4")),
    Kind("float16", lambda values: np.array(values, dtype="f2")),
    Kind("big endian", lambda values: np.array(values, dtype=">f8")),
    Kind("reversed", reversed_view),
    Kind("read only", read_only),
    Kind("table column", one_column_of_a_table),
    Kind("unaligned", unaligned),
    Kind("scalars", lambda values: list(np.array(values))),
)

PANDAS_KINDS = (
    Kind("pandas", lambda values: pd.Series(values)),
    Kind("pandas nullable", lambda values: pd.Series(values, dtype="Float64")),
)

POLARS_KINDS = (Kind("polars", lambda values: pl.Series(values)),)

WHOLE_TYPES = ("i1", "u1", "i2", "u2", "i4", "u4", "i8", "u8", ">i4")


class Memory(unittest.TestCase):
    def assert_same(self, chart: str, values: list, given: object):
        draw = getattr(sp, chart)

        self.assertEqual(
            shape(draw(**calls_for(chart, values))),
            shape(draw(**calls_for(chart, given))),
        )

    def test_every_kind_of_column_draws_the_same_chart(self):
        kinds = (
            *PLAIN_KINDS,
            *(NUMPY_KINDS if np else ()),
            *(PANDAS_KINDS if pd else ()),
            *(POLARS_KINDS if pl else ()),
        )

        for chart in CHARTS:
            for size in (SMALL, LARGE):
                for kind in kinds:
                    with self.subTest(chart=chart, size=size, kind=kind.name):
                        values = column(size)

                        self.assert_same(chart, values, kind.build(values))

    @unittest.skipUnless(np, "needs NumPy")
    def test_every_whole_number_type_draws_the_same_chart(self):
        for size in (SMALL, LARGE):
            values = [at % 100 for at in range(size)]

            for kind in WHOLE_TYPES:
                with self.subTest(size=size, kind=kind):
                    self.assert_same("scatter", values, np.array(values, dtype=kind))

    @unittest.skipUnless(np, "needs NumPy")
    def test_a_table_draws_the_same_heatmap_in_both_memory_orders(self):
        rows = [column(40) for _ in range(30)]

        names = {
            "labels": [f"row {at}" for at in range(30)],
            "col_labels": [f"column {at}" for at in range(40)],
        }

        expected = shape(sp.heatmap(matrix=rows, **names))

        for order in ("C", "F"):
            with self.subTest(order=order):
                table = np.array(rows, order=order)

                self.assertEqual(expected, shape(sp.heatmap(matrix=table, **names)))

    def test_every_way_to_write_a_gap_draws_the_same_chart(self):
        values = column(LARGE)

        for chart in CHARTS:
            drawn = {
                shape(getattr(sp, chart)(**calls_for(chart, [values[0], gap, *values[2:]])))
                for gap in (None, float("nan"), float("inf"), float("-inf"))
            }

            with self.subTest(chart=chart):
                self.assertEqual(1, len(drawn))

    def test_a_chart_without_a_title_has_an_empty_one(self):
        for chart in CHARTS:
            given = calls_for(chart, column(SMALL))

            given.pop("title", None)

            with self.subTest(chart=chart):
                self.assertEqual(
                    shape(getattr(sp, chart)(title="", **given)),
                    shape(getattr(sp, chart)(**given)),
                )

    def test_a_title_must_be_text(self):
        with self.assertRaises(TypeError):
            sp.bar(title=2024, labels=["a"], values=[1.0])

    @unittest.skipUnless(pl, "needs Polars")
    def test_a_polars_gap_is_a_missing_value(self):
        values = [None, *column(LARGE)[1:]]

        self.assertEqual(
            shape(sp.scatter(x=values, y=values)),
            shape(sp.scatter(x=pl.Series(values), y=pl.Series(values))),
        )

    def test_no_memory_is_held_after_the_call(self):
        values = array.array("d", column(LARGE))
        chart = sp.scatter(x=values, y=values)
        before = chart.html

        values.append(1.0)
        values[0] = 1e9

        self.assertEqual(before, chart.html)


class Threads(unittest.TestCase):
    def test_charts_drawn_at_the_same_time_do_not_mix(self):
        inputs = [[value + at for value in column(LARGE)] for at in range(4)]
        expected = [shape(sp.histogram(values=values)) for values in inputs]
        drawn = [None] * len(inputs)

        def draw(at: int):
            for _ in range(5):
                drawn[at] = shape(sp.histogram(values=inputs[at]))

        threads = [threading.Thread(target=draw, args=(at,)) for at in range(len(inputs))]

        for thread in threads:
            thread.start()

        for thread in threads:
            thread.join()

        self.assertEqual(expected, drawn)


class Refused(unittest.TestCase):
    def test_a_list_that_contains_itself_is_refused(self):
        loop = []
        loop.append(loop)

        with self.assertRaises(RecursionError):
            sp.bar(labels=["a"], values=loop)

    def test_an_error_raised_by_a_value_reaches_the_caller(self):
        class Broken:
            def tolist(self):
                raise LookupError("broken")

        with self.assertRaisesRegex(LookupError, "broken"):
            sp.bar(labels=["a"], values=Broken())

    def test_a_warning_points_to_the_line_of_the_call(self):
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            sp.bar(labels=["a"], values=[1], palete=[1])

        self.assertEqual([__file__], [warning.filename for warning in caught])


if __name__ == "__main__":
    unittest.main()
