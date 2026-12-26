from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

import seraplot as sp

CHART_REF = "$chart"


def resolve(args: dict[str, Any], outputs: dict[str, str]) -> dict[str, Any]:
    def value(item: Any) -> Any:
        if isinstance(item, dict) and CHART_REF in item:
            return sp.Chart(outputs[item[CHART_REF]])
        return item

    return {key: value(item) for key, item in args.items()}


def family(case: dict, outputs: dict[str, str]) -> str:
    return getattr(sp, case["name"])(**case["args"]).html


def method(case: dict, outputs: dict[str, str]) -> str:
    chart = sp.Chart(outputs[case["base"]])
    bound = getattr(chart, case["name"])

    return bound(**resolve(case["args"], outputs)).html


RENDERERS = {
    "family": family,
    "method": method,
}


def typed(manifest: dict) -> dict:
    names = [
        name
        for spec in manifest["chart_methods"]
        for name in [spec["name"], *spec["aliases"]]
    ]

    missing = sorted({name for name in names if not hasattr(sp.Chart, name)})
    return {"expected": len(set(names)), "missing": missing}


def main(argv: list[str]) -> int:
    reference = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
    outputs: dict[str, str] = {}
    errors: dict[str, str] = {}

    for case in reference["cases"]:
        if case.get("panic"):
            continue

        try:
            outputs[case["id"]] = RENDERERS[case["kind"]](case, outputs)
        except Exception as error:
            errors[case["id"]] = f"{type(error).__name__}: {error}"

    results = {
        "language": "python",
        "manifest": sp.api_manifest(),
        "typed": typed(reference["manifest"]),
        "outputs": outputs,
        "errors": errors,
    }

    Path(argv[2]).write_text(json.dumps(results), encoding="utf-8")
    print(f"python: {len(outputs)} rendered, {len(errors)} errors")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
