import hashlib
import json
import re
import sys

import demos
from cases import GROUPS

LARGE = {
    "geometry": [("hexbin/neural", 10_000), ("hexbin/bloom", 100_000), ("cartogram/dorling", 10_000), ("cartogram/demers", 10_000)],
    "category": [("circos/basic", 10_000), ("bubble/split", 100_000)],
}

out = {}

for group in sys.argv[2].split(","):
    cases = {case.name: case for case in GROUPS[group]}

    for name, size in LARGE[group]:
        html = cases[name].build(size)().html
        out[f"{name}|{size}"] = f"{hashlib.sha256(html.encode()).hexdigest()[:20]} {len(html)}"

json.dump(out, open(sys.argv[1], "w"))
print(json.dumps(out, indent=0))
