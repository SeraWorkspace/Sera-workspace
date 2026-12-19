import argparse
import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

from playwright.sync_api import sync_playwright

ARG_OVERRIDES = {
    "gradient": {"colorscale": "viridis"},
    "palette": {"name": "viridis"},
    "set_bg": {"color": "#1e293b"},
    "font": {"family": "Georgia"},
    "title": {"text": "Audit title"},
    "subtitle": {"text": "Audit subtitle"},
    "caption": {"text": "Audit caption"},
    "watermark": {"text": "AUDIT"},
    "x_label": {"text": "X label"},
    "y_label": {"text": "Y label"},
    "title_color": {"color": "#ef4444"},
    "highlight": {"index": 1, "color": "#ef4444"},
}


def sample(ty, name, n):
    t = str(ty or "").lower().replace("| none", "").strip()
    nm = str(name or "").lower()
    if t.startswith("bool"):
        return True
    if t in ("int", "i64", "u64"):
        return 1 if ("idx" in nm or "index" in nm) else 24
    if t.startswith("float"):
        return 0.6 if any(k in nm for k in ("opacity", "frac", "ratio", "alpha", "dim")) else 2.5
    if t.startswith("str"):
        if "color" in nm:
            return "#ef4444"
        if any(k in nm for k in ("position", "pos")):
            return "bottom"
        if any(k in nm for k in ("scale", "colorscale")):
            return "viridis"
        if "font" in nm or "family" in nm:
            return "Georgia"
        return "Audit"
    if t.startswith("list[str]"):
        return [f"S{i}" for i in range(n)]
    if t.startswith("list[float]") or t.startswith("list[int]"):
        return [float(i + 1) for i in range(n)]
    if t.startswith("list"):
        return []
    if t.startswith("dict"):
        return {}
    return None


def args_for(method, params, n):
    if method in ARG_OVERRIDES:
        return ARG_OVERRIDES[method]
    out = {}
    for p in params or []:
        v = sample(p["ty"], p["name"], n)
        if v is not None:
            out[p["name"]] = v
    return out


def verdict(apply_res, static, hover):
    st = apply_res.get("status")
    if st == "throws":
        return "throws"
    if st in ("noop", "empty"):
        return st
    if static["errs"] and len(static["errs"]) > static["baseErrs"]:
        return "js_error"
    if static["baseVisible"] > 4 and static["visible"] < static["baseVisible"] * 0.5:
        return "broken"
    if static["d"] > 0:
        return "visible"
    if hover and hover["d"] > 0:
        return "hover_only"
    return "no_effect"


def worker(url, jobs, catalog, methods, results, lock, progress):
    with sync_playwright() as p:
        browser = p.chromium.launch()
        ctx = browser.new_context(viewport={"width": 1000, "height": 760})
        page = ctx.new_page()
        page.clock.install()
        page.goto(url, wait_until="load")
        page.evaluate("() => H.init()")
        for family, variant in jobs:
            base = page.evaluate("([f, v]) => H.base(f, v)", [family, variant])
            if not base.get("ok"):
                with lock:
                    for m in methods:
                        results.append({"family": family, "variant": variant, "method": m, "verdict": "base_fail"})
                    progress[0] += len(methods)
                continue
            n = base.get("n", 3)
            page.clock.run_for(4000)
            page.evaluate("() => H.snapBase('static')")
            page.evaluate("() => H.hover()")
            page.clock.run_for(600)
            page.evaluate("() => H.snapBase('hover')")
            for m in methods:
                args = args_for(m, catalog["params"].get(m), n)
                res = page.evaluate("([m, a]) => H.apply(m, a)", [m, json.dumps(args)])
                static = hover = None
                if res.get("status") == "applied":
                    page.clock.run_for(4000)
                    static = page.evaluate("() => H.measure('static')")
                    if static["d"] == 0:
                        page.evaluate("() => H.hover()")
                        page.clock.run_for(600)
                        hover = page.evaluate("() => H.measure('hover')")
                v = verdict(res, static or {}, hover) if static or res.get("status") != "applied" else "no_measure"
                row = {"family": family, "variant": variant, "method": m, "verdict": v, "args": args}
                if res.get("msg"):
                    row["msg"] = res["msg"]
                if static and static.get("errs"):
                    row["errs"] = static["errs"]
                with lock:
                    results.append(row)
                    progress[0] += 1
            page.evaluate("() => H.reloadBase()")
        browser.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://localhost:3470/tools/method_audit/harness.html")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--methods", default="")
    ap.add_argument("--families", default="")
    ap.add_argument("--first-variant-only", action="store_true")
    a = ap.parse_args()

    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page()
        pg.goto(a.url, wait_until="load")
        pg.evaluate("() => H.init()")
        catalog = pg.evaluate("() => H.catalog()")
        b.close()

    canonical = [m for m in catalog["methods"] if m in catalog["params"]]
    methods = [m for m in canonical if not a.methods or m in a.methods.split(",")]
    fams = {f: v for f, v in catalog["families"].items() if not a.families or f in a.families.split(",")}
    jobs = [(f, vs[0]) for f, vs in fams.items()] if a.first_variant_only else [(f, v) for f, vs in fams.items() for v in vs]
    total = len(jobs) * len(methods)
    print(f"families={len(fams)} jobs={len(jobs)} methods={len(methods)} cells={total}", flush=True)

    buckets = [jobs[i::a.workers] for i in range(a.workers)]
    results, lock, progress = [], threading.Lock(), [0]

    def report():
        while progress[0] < total:
            threading.Event().wait(30)
            print(f"progress {progress[0]}/{total}", flush=True)

    threading.Thread(target=report, daemon=True).start()
    with ThreadPoolExecutor(max_workers=a.workers) as ex:
        futs = [ex.submit(worker, a.url, b, catalog, methods, results, lock, progress) for b in buckets if b]
        for f in futs:
            f.result()

    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as fh:
        json.dump({"catalog": {"families": fams, "methods": methods}, "results": results}, fh, ensure_ascii=False)
    counts = {}
    for r in results:
        counts[r["verdict"]] = counts.get(r["verdict"], 0) + 1
    print(json.dumps(counts, indent=1))


if __name__ == "__main__":
    sys.exit(main())
