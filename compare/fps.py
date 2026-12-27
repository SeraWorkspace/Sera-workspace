import json
import statistics
import subprocess
import sys
from pathlib import Path

from drive import frames
from playwright.sync_api import sync_playwright

KINDS = ("drag", "wheel")

pages, rounds, out, only = Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4:]


def one(side, name):
    html = (pages / side / f"{name}__10000.html").read_text(encoding="utf-8")

    with sync_playwright() as p:
        browser = p.chromium.launch()
        found = {}

        for kind in KINDS:
            gaps, errors = frames(browser, html, kind)
            found[kind] = (1_000 * len(gaps) / sum(gaps), max(gaps), errors)

        browser.close()

    return found


def spawned(side, name):
    done = subprocess.run(
        [sys.executable, __file__, str(pages), "0", side, name],
        capture_output=True,
        text=True,
    )

    return json.loads(done.stdout) if done.returncode == 0 else print("FAILED", side, name, done.stderr[-300:])


def show(values, digits=1):
    text = f"{statistics.median(values):.{digits}f}"

    return text if len(values) == 1 else f"{text} ({min(values):.{digits}f} to {max(values):.{digits}f})"


def main():
    names = only or sorted(p.stem.removesuffix("__10000") for p in (pages / "base").glob("*__10000.html"))
    results = {}
    print("| Chart | drag before | drag after | wheel before | wheel after | longest before | longest after |")
    print("|---|---:|---:|---:|---:|---:|---:|")

    for name in names:
        runs = {"base": [], "scene": []}

        for _ in range(rounds):
            for side in runs:
                runs[side].append(spawned(side, name))

        if None in runs["base"] + runs["scene"]:
            continue

        results[name] = runs
        cells = [show([r[kind][0] for r in runs[side]]) for kind in KINDS for side in runs]
        longest = [show([max(r[k][1] for k in KINDS) for r in runs[side]], 0) for side in runs]
        errors = [r[k][2] for side in runs for r in runs[side] for k in KINDS if r[k][2]]
        print("|", name.replace("__", "/"), "|", " | ".join(cells + longest), "|", errors[:1] or "", flush=True)

    json.dump(results, open(out, "w"))


if rounds:
    main()
else:
    print(json.dumps(one(sys.argv[3], sys.argv[4])))
