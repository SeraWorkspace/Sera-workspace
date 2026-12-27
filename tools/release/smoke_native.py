from __future__ import annotations

import ctypes
import json
import sys
from pathlib import Path


def text(lib: ctypes.CDLL, symbol: str, *args: bytes) -> str | None:
    fn = getattr(lib, symbol)
    fn.restype = ctypes.c_void_p
    pointer = fn(*args)

    if pointer is None:
        return None

    value = ctypes.string_at(pointer).decode("utf-8")
    lib.seraplot_free(ctypes.c_void_p(pointer))
    return value


def explains_a_refused_call(lib: ctypes.CDLL) -> bool:
    drawn = text(lib, "sera_call", b"bar", b'{"labels":["a"],"values":[1],"palete":[1]}')
    error = json.loads(text(lib, "sera_last_error") or "{}")

    return drawn is None and error.get("argument") == "palete" and "palette" in error["fix"]


def main(argv: list[str]) -> int:
    lib = ctypes.CDLL(str(Path(argv[1]).resolve()))

    version = text(lib, "sera_version")
    methods = json.loads(text(lib, "sera_chart_methods_json"))
    html = text(lib, "sera_call", b"bar", b'{"title":"smoke","labels":["a","b"],"values":[1,2]}')

    explained = explains_a_refused_call(lib)

    print(f"loaded {argv[1]}: version {version}, {len(methods)} chart methods, {len(html)} bytes")
    return 0 if "<svg" in html and len(methods) > 100 and explained else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
