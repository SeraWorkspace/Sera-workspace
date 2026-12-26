import json
from pathlib import Path

import seraplot as sp

CASES = Path("cases.tsv")
OUTPUTS = Path("sortie été 東京")

SVG = "@svg"


def pairs(steps):
    return zip(steps[::2], steps[1::2])


def draw(function, args, steps):
    chart = getattr(sp, function)(**json.loads(args))

    for method, options in pairs(steps):
        if method == SVG:
            return chart.to_svg()

        chart = getattr(chart, method)(**json.loads(options))

    return chart


def write(case, function, args, *steps):
    target = OUTPUTS / f"{case}.html"

    try:
        drawing = draw(function, args, steps)

        if isinstance(drawing, str):
            target.write_text(drawing, encoding="utf-8", newline="")
        else:
            drawing.save(str(target))
    except Exception as error:
        report = f"{type(error).__name__}: {error}"
        target.with_suffix(".error").write_text(report, encoding="utf-8")


sp.set_auto_display(False)

for line in CASES.read_text(encoding="utf-8").splitlines():
    write(*line.split("\t"))
