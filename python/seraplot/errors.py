from __future__ import annotations

import builtins
import json
from typing import Any

from .seraplot import _error_kinds


class SeraPlotError(ValueError):
    code: str = "error"
    name: str = "SeraPlotError"
    function: str = ""
    variant: str | None = None
    argument: str | None = None
    problem: str = ""
    received: str = ""
    expected: str = ""
    fix: str = ""
    choices: tuple[str, ...] = ()
    others: tuple[SeraPlotError, ...] = ()


class SeraPlotWarning(UserWarning):
    pass


def _declare(code: str, name: str, bases: list[str]) -> type[SeraPlotError]:
    parents = (SeraPlotError, *(getattr(builtins, base) for base in bases))

    fields = {
        "code": code,
        "name": name,
        "__module__": __name__,
    }

    return type(name, parents, fields)


ERRORS: dict[str, type[SeraPlotError]] = {
    code: _declare(code, name, bases) for code, name, bases in _error_kinds()
}

globals().update({error.__name__: error for error in ERRORS.values()})

__all__ = ["SeraPlotError", "SeraPlotWarning", "ERRORS", *(error.__name__ for error in ERRORS.values())]


def _build(fields: dict[str, Any]) -> SeraPlotError:
    kind = ERRORS.get(fields["code"], SeraPlotError)
    error = kind(fields.get("message") or fields["problem"])

    error.others = tuple(_build(other) for other in fields.pop("others", ()))
    error.choices = tuple(fields.pop("choices", ()))

    for name in ("function", "variant", "argument", "problem", "received", "expected", "fix"):
        setattr(error, name, fields.get(name))

    return error


def from_json(text: str) -> SeraPlotError:
    return _build(json.loads(text))
