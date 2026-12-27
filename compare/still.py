import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from drive import PERFORMANCE_CAVEAT, stills
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

NAMES = ("rest", "moving", "rotated", "zoomed")
STRONG = 24
WORKERS = 4

pages, mode, keep, side = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), sys.argv[4]


def distance(a, b):
    if a.size != b.size:
        return -1, -1, -1

    counts = ImageChops.difference(a, b).convert("L").histogram()
    total = sum(counts)
    any_share = 100 * sum(counts[1:]) / total
    strong_share = 100 * sum(counts[STRONG:]) / total

    return round(any_share, 4), round(strong_share, 4), max(i for i, c in enumerate(counts) if c)


def head_page(name):
    html = (pages / side / name).read_text(encoding="utf-8")

    return html.replace(PERFORMANCE_CAVEAT, PERFORMANCE_CAVEAT.replace("true", "false")) if mode == "smooth" else html


def compare(browser, name):
    a, before = stills(browser, (pages / "base" / name).read_text(encoding="utf-8"))
    b, after = stills(browser, head_page(name))
    row = {n: distance(u, v) for n, u, v in zip(NAMES, a, b)}

    for n, u, v in zip(NAMES, a, b):
        if row[n][1] > 0.3 or row[n][1] < 0:
            sheet = Image.new("RGB", (u.width + v.width, max(u.height, v.height)))
            sheet.paste(u, (0, 0))
            sheet.paste(v, (u.width, 0))
            sheet.save(keep / f"{Path(name).stem}.{n}.png")

    return row, before, after


def shard(names):
    rows = {}

    with sync_playwright() as p:
        browser = p.chromium.launch()

        for name in names:
            try:
                rows[name] = compare(browser, name)
            except Exception as error:
                rows[name] = (None, [], [str(error).splitlines()[0]])
                browser.close()
                browser = p.chromium.launch()

        browser.close()

    return rows


def main():
    keep.mkdir(exist_ok=True, parents=True)
    names = sorted(p.name for p in (pages / "base").glob("*.html") if (pages / side / p.name).exists())
    rows = {}

    with ProcessPoolExecutor(WORKERS) as pool:
        for part in pool.map(shard, [names[i::WORKERS * 4] for i in range(WORKERS * 4)]):
            rows.update(part)

    json.dump(rows, open(keep / "rows.json", "w"), indent=0)

    for name, (row, before, after) in sorted(rows.items()):
        if row is None or before != after:
            print("ERRORS", name, before[:2], after[:2])

    for size in ("demo", "10000"):
        kept = {k: r[0] for k, r in rows.items() if r[0] and f"__{size}." in k}

        for n in NAMES:
            equal = sum(r[n][0] == 0 for r in kept.values())
            strong = sorted(((r[n][1], k) for k, r in kept.items()), reverse=True)
            print(mode, size, n, len(kept), "pages,", equal, "exactly equal, widest strong differences", strong[:6])


if __name__ == "__main__":
    main()
