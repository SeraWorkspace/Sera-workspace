import argparse
import collections
import json

GOOD = ("visible", "hover_only", "interaction")
HIDING = {"no_axes", "no_x_axis", "no_y_axis", "no_value", "no_title", "no_legend", "hide_grid", "highlight_group", "highlight", "no_background", "dim_above", "dim_below", "desaturate", "set_opacity", "downsample"}
BAD = ("throws", "js_error", "broken")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("result")
    ap.add_argument("--method", default="")
    ap.add_argument("--top", type=int, default=200)
    a = ap.parse_args()
    with open(a.result, encoding="utf-8") as fh:
        rows = [json.loads(line) for line in fh if line.strip()]
    for r in rows:
        if r["verdict"] == "broken" and r["method"] in HIDING:
            r["verdict"] = "visible"

    if a.method:
        for r in rows:
            if r["method"] == a.method:
                print(r["family"], r["variant"], r["verdict"], r.get("msg", ""), r.get("errs", ""))
        return

    per = collections.defaultdict(collections.Counter)
    fams = collections.defaultdict(set)
    for r in rows:
        per[r["method"]][r["verdict"]] += 1
        if r["verdict"] in GOOD:
            fams[r["method"]].add(r["family"])

    total_fams = len({r["family"] for r in rows})
    bad = [(m, sum(c[v] for v in BAD)) for m, c in per.items() if sum(c[v] for v in BAD)]
    bad.sort(key=lambda x: -x[1])
    print(f"== methods with failures ({len(bad)}) ==")
    for m, n in bad[: a.top]:
        print(f"{m:32s} {n:5d}  {dict(per[m])}")

    print(f"\n== family coverage (of {total_fams}) ==")
    cov = sorted(((len(fams[m]), m) for m in per), key=lambda x: x[0])
    for n, m in cov[: a.top]:
        print(f"{n:3d}  {m:32s} {dict(per[m])}")

    overall = collections.Counter(r["verdict"] for r in rows)
    print("\n== overall ==")
    print(dict(overall))


if __name__ == "__main__":
    main()
