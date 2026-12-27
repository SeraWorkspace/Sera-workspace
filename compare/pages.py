import sys
from pathlib import Path

import demos

folder, kinds, sizes = Path(sys.argv[1]), sys.argv[2].split(","), sys.argv[3].split(",")
folder.mkdir(parents=True, exist_ok=True)
written = 0

for family, variant, kind in demos.catalog():
    if kind not in kinds:
        continue

    kwargs = demos.arguments(family, variant)

    for size in sizes:
        built = kwargs if size == "demo" else demos.scaled({**kwargs, "max_points": int(size)}, int(size))

        if built is None:
            continue

        html = demos.build(family, variant, built)

        if len(html) > 20_000_000:
            continue

        (folder / f"{family}__{variant}__{size}.html").write_text(html, encoding="utf-8")
        written += 1

print(written, "pages in", folder)
