from __future__ import annotations

import pickle
import unittest
import warnings
from typing import Callable, NamedTuple

import seraplot as sp

DATA = {"labels": ["a", "b"], "values": [1, 2]}


class Opaque:
    pass


def bar(**kwargs):
    return sp.bar("t", **{**DATA, **kwargs})


class Case(NamedTuple):
    code: str
    base: type[Exception]
    argument: str
    call: Callable[[], object]


CASES = [
    Case("unknown_argument", TypeError, "palete", lambda: bar(palete=[1])),
    Case("wrong_type", TypeError, "width", lambda: bar(width="wide")),
    Case("wrong_type", TypeError, "values", lambda: bar(values=[1, "two"])),
    Case("wrong_type", TypeError, "values", lambda: bar(values=Opaque())),
    Case("invalid_color", ValueError, "color_hex", lambda: bar(color_hex="no colour")),
    Case("out_of_range", ValueError, "opacity", lambda: bar(opacity=7)),
    Case("unknown_value", ValueError, "variant", lambda: bar(variant="grouppped")),
    Case("unknown_value", ValueError, "theme", lambda: bar(theme="aurorra")),
    Case("unknown_value", ValueError, "name", lambda: sp.theme("dakr")),
    Case("length_mismatch", ValueError, "values", lambda: bar(values=[1])),
    Case("length_mismatch", ValueError, "values", lambda: bar(values=[1.0] * 5000)),
    Case("missing_argument", TypeError, "values", lambda: sp.bar("t", labels=["a"])),
    Case("empty_data", ValueError, "values", lambda: bar(labels=[], values=[])),
    Case("unknown_argument", TypeError, "colr", lambda: bar().hline(1, colr="red")),
    Case("missing_argument", TypeError, "value", lambda: bar().hline()),
    Case("wrong_type", TypeError, "value", lambda: bar().hline("high")),
]


class Errors(unittest.TestCase):
    def test_every_mistake_is_explained(self):
        for code, base, argument, call in CASES:
            with self.subTest(code=code, argument=argument):
                with self.assertRaises(base) as caught:
                    call()

                error = caught.exception

                self.assertIsInstance(error, sp.SeraPlotError)
                self.assertIsInstance(error, sp.errors.ERRORS[code])
                self.assertEqual(error.code, code)

                named = [error, *error.others]

                self.assertIn(argument, [fault.argument for fault in named])
                self.assertTrue(all(fault.fix and fault.function for fault in named))

    def test_data_without_a_name_is_explained(self):
        with self.assertRaises(sp.MisplacedArgumentError) as caught:
            sp.bar("t", ["a"], [1])

        error = caught.exception

        self.assertIsInstance(error, TypeError)
        self.assertEqual(error.name, "MisplacedArgumentError")
        self.assertIn('bar("title", labels=..., values=...)', error.fix)

    def test_a_missing_measure_is_named(self):
        cases = {
            "series": lambda: sp.bar("t", variant="grouped", labels=["a"]),
            "values": lambda: sp.pulse("t", labels=["a"]),
            "edges_i": lambda: sp.arc_diagram("t", labels=["a", "b"]),
        }

        for argument, call in cases.items():
            with self.subTest(argument=argument):
                with self.assertRaises(sp.MissingArgumentError) as caught:
                    call()

                self.assertEqual(caught.exception.argument, argument)

    def test_every_builder_explains_a_misspelled_keyword(self):
        for family in sp.chart_variants():
            draw = getattr(sp, family, None)

            if draw is None:
                continue

            with self.subTest(family=family):
                with self.assertRaises(sp.UnknownArgumentError):
                    draw("t", **DATA, widht=3)

    def test_every_error_class_is_public(self):
        for error in sp.errors.ERRORS.values():
            self.assertIs(getattr(sp, error.__name__), error)
            self.assertTrue(issubclass(error, ValueError))

    def test_missing_values_are_data(self):
        for values in ([1, float("nan")], [0, 0]):
            self.assertTrue(bar(values=values))

    def test_an_unread_keyword_is_told(self):
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            sp.pie("t", **DATA, iso_level=2)

        self.assertTrue(any("iso_level" in str(note.message) for note in caught))
        self.assertTrue(all(note.category is sp.SeraPlotWarning for note in caught))

    def test_methods_keep_their_name_and_their_colours(self):
        chart = bar()

        self.assertEqual(sp.Chart.hline.__name__, "hline")
        self.assertTrue(chart.hline(1, color="red"))
        self.assertEqual(pickle.loads(pickle.dumps(chart)).html, chart.html)

    def test_an_unknown_function_names_the_closest_one(self):
        with self.assertRaisesRegex(AttributeError, "did you mean 'treemap'"):
            sp.treemapp


if __name__ == "__main__":
    unittest.main()
