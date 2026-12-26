from __future__ import annotations

import sys
from collections.abc import Callable

import exports
import seraplot as sp

Check = Callable[[], str]
CHECKS: dict[str, Check] = {}

FLOORS = {
    "chart methods": 100,
    "chart families": 50,
}


def check(name: str) -> Callable[[Check], Check]:
    def register(fn: Check) -> Check:
        CHECKS[name] = fn
        return fn

    return register


@check("version")
def version() -> str:
    return sp.__version__


@check("bar renders")
def bar() -> str:
    chart = sp.bar("smoke", labels=["a", "b", "c"], values=[1.0, 2.0, 3.0])

    assert "<svg" in chart.html, "bar() returned no SVG"
    return f"{len(chart.html)} bytes"


@check("chart method applies")
def chart_method() -> str:
    chart = sp.bar("smoke", labels=["a", "b"], values=[1.0, 2.0]).title("titled")

    assert "titled" in chart.html, "title() left no trace"
    return "title()"


@check("theme skin applies")
def theme_skin() -> str:
    sp.theme("ledger")

    try:
        chart = sp.bar("smoke", labels=["a", "b"], values=[1.0, 2.0])
    finally:
        sp.reset_theme()

    assert 'data-sp-skin="ledger"' in chart.html, "the ledger theme left no skin"
    return "ledger"


@check("hover_unified applies")
def hover_unified() -> str:
    chart = sp.line("smoke", labels=["a", "b"], values=[1.0, 2.0]).hover_unified(
        x_labels=["a", "b"],
        series=[[1.0, 2.0], [3.0, 4.0]],
        names=["first", "second"],
    )

    assert "window.__sp_unified__" in chart.html, "hover_unified left no script"
    return "2 series"


@check("registries populated")
def registries() -> str:
    found = {
        "chart methods": len(sp.chart_methods()),
        "chart families": len(sp.chart_variants()),
    }

    starved = {name: count for name, count in found.items() if count < FLOORS[name]}

    assert not starved, f"registries below their floor: {starved}"
    return ", ".join(f"{count} {name}" for name, count in found.items())


@check("exports")
def files() -> str:
    return exports.run_all()


def main() -> int:
    failures = 0

    for name, fn in CHECKS.items():
        try:
            print(f"ok   {name}: {fn()}")
        except Exception as error:
            failures += 1
            print(f"FAIL {name}: {error}")

    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
