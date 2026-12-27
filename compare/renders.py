import hashlib
import json
import os
import sys
from pathlib import Path

import demos
import seraplot

PALETTE = [0x123456, 0xABCDEF, 0x0F0F0F, 0xFEDCBA, 0x00FF7F]


def missing(kwargs, n):
    out = demos.scaled(kwargs, n)

    for k, a in (out or {}).items():
        if isinstance(a, list) and len(a) == n and all(map(demos.number, a)):
            a[n // 3] = float("nan")

    return out


SHAPES = {
    "demo": lambda k: k,
    "demo palette": lambda k: {**k, "palette": PALETTE},
    "demo color_hex": lambda k: {**k, "color_hex": 0xC0FFEE},
    "300": lambda k: demos.scaled(k, 300),
    "300 palette": lambda k: demos.scaled({**k, "palette": PALETTE}, 300),
    "60 nan": lambda k: missing(k, 60),
}


START, MOTION, END = "var N=X.length,uc=", "var FACES_IN_MOTION", "})();</script></body></html>"


def without_engine(html):
    if not os.environ.get("WITHOUT_ENGINE") or START not in html:
        return html

    start = html.index(START)
    motion = html.find(MOTION)
    start = motion if 0 <= motion < start else start

    return html[:start].rstrip() + html[html.rindex(END):]


def digest(family, variant, kwargs):
    try:
        html = without_engine(demos.build(family, variant, kwargs))
    except BaseException as error:
        return f"error {type(error).__name__}: {error}"[:140]

    return f"{hashlib.sha256(html.encode('utf-8', 'surrogatepass')).hexdigest()[:20]} {len(html)}"


def main(out, only):
    found = {}

    for family, variant, kind in demos.catalog():
        if only and family not in only:
            continue

        kwargs = demos.arguments(family, variant)

        for name, shape in SHAPES.items():
            built = shape(kwargs)

            if built is not None:
                found[f"{family}/{variant}|{name}"] = digest(family, variant, built)

    package = Path(seraplot.__file__).resolve().parent
    engine = max(package.glob("*.[ps][yo]*"), key=lambda path: path.stat().st_size)
    source = {"package": str(package), "engine": hashlib.sha256(engine.read_bytes()).hexdigest()[:16]}

    json.dump({"source": source, "renders": found}, open(out, "w"), indent=0)
    print(source)
    print(len(found), "renders", sum(v.startswith("error") for v in found.values()), "errors")

    for key, value in found.items():
        if value.startswith("error") and key.endswith("|demo"):
            print("raises", key, value)


main(sys.argv[1], sys.argv[2:])
