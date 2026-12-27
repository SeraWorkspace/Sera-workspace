from __future__ import annotations

import functools
import inspect
import json
from typing import Any, Callable

from .errors import InternalError
from .seraplot import _chart_call, _method_params

REFUSED = (TypeError, ValueError, OverflowError)

PANIC = "PanicException"


def _is_panic(error: BaseException) -> bool:
    return type(error).__name__ == PANIC


def _named(name: str, args: tuple[Any, ...], kwargs: dict[str, Any]) -> dict[str, Any] | None:
    params = _method_params(name)

    if params is None or len(args) > len(params):
        return None

    placed = dict(zip(params, args))

    if placed.keys() & kwargs.keys():
        return None

    return {**placed, **kwargs}


def _plain(value: Any) -> Any:
    if hasattr(value, "tolist"):
        return value.tolist()

    raise TypeError(f"a value of type {type(value).__name__} cannot be sent to the engine")


def _broken(name: str, error: BaseException) -> InternalError:
    raised = InternalError(f"chart.{name}(): the method could not be applied: {error}")

    raised.function = f"chart.{name}"
    raised.problem = str(error)

    return raised


def _retry(chart: Any, name: str, given: dict[str, Any], error: BaseException) -> Any:
    try:
        text = json.dumps(given, default=_plain)
    except REFUSED:
        raise error from None

    return type(chart)(_chart_call(chart.html, name, text))


def explained(name: str, method: Callable[..., Any]) -> Callable[..., Any]:
    @functools.wraps(method)
    def call(self: Any, *args: Any, **kwargs: Any) -> Any:
        try:
            return method(self, *args, **kwargs)

        except REFUSED as error:
            refusal = error

        except BaseException as error:
            if not _is_panic(error):
                raise

            raise _broken(name, error) from None

        given = _named(name, args, kwargs)

        if given is None:
            raise refusal

        return _retry(self, name, given, refusal)

    return call


def explain_methods(chart: type) -> type:
    for name, method in list(vars(chart).items()):
        if not name.startswith("_") and inspect.ismethoddescriptor(method):
            setattr(chart, name, explained(name, method))

    return chart
