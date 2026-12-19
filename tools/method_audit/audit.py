import argparse
import collections
import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

from playwright.sync_api import sync_playwright

ARG_OVERRIDES = {
    "gradient": {"colorscale": "viridis"},
    "palette": {"colors": [15680580, 2278750, 3900150, 16096779]},
    "rotate": {"deg": 90},
    "hover": {"on": False},
    "downsample": {"n": 3, "method": "lttb"},
    "set_opacity": {"value": 0.35},
    "sort_by": {"order": "asc"},
    "highlight_range": {"low": 0, "high": 1, "color": "#ef4444", "opacity": 0.35},
    "annotate_gap": {"idx1": 0, "idx2": 2, "color": "#ef4444"},
    "corner_radius_bars": {"radius": "10"},
    "outliers": {"threshold_std": 0.5, "color": "#ef4444"},
    "change_points": {"threshold_std": 0.5, "color": "#ef4444"},
    "inject_css": {"css": "svg{filter:grayscale(1)}"},
    "inject_js": {"js": "document.body.style.outline='3px solid red'"},
    "hover_slots": {"slots_json": "[{\"label\":\"Audit\"}]"},
    "callout": {"index": 1, "text": "Note", "color": "#ef4444"},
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


PRELUDE = {
    "sparse_grid": ["show_grid"],
    "hide_grid": ["show_grid"],
}

INTERACTION = {"zoom", "lasso", "pick", "focus_mode", "compare_ticker", "hover_family", "no_select", "group", "draw_tool", "responsive", "csp_safe", "animate", "range_slider", "export_button", "png_button", "range_buttons"}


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


def classify(method, v):
    return "interaction" if v == "no_effect" and method in INTERACTION else v


class Session:
    def __init__(self, pw, url):
        self.pw = pw
        self.url = url
        self.browser = None
        self.page = None

    def start(self):
        self.close()
        self.browser = self.pw.chromium.launch()
        ctx = self.browser.new_context(viewport={"width": 1000, "height": 760})
        self.page = ctx.new_page()
        self.page.set_default_timeout(30000)
        self.page.clock.install()
        self.page.goto(self.url, wait_until="load")
        self.page.evaluate("() => H.init()")

    def close(self):
        try:
            if self.browser:
                self.browser.close()
        except Exception:
            pass
        self.browser = None

    def baseline(self, family, variant, prelude=()):
        pg = self.page
        base = pg.evaluate("([f, v, p]) => H.base(f, v, p)", [family, variant, list(prelude)])
        if not base.get("ok"):
            return None
        pg.clock.run_for(4000)
        pg.evaluate("() => H.snapBase('static')")
        pg.evaluate("() => H.hover()")
        pg.clock.run_for(600)
        pg.evaluate("() => H.snapBase('hover')")
        return base.get("n", 3)

    def cell(self, method, args):
        pg = self.page
        res = pg.evaluate("([m, a]) => H.apply(m, a)", [method, json.dumps(args)])
        static = hover = None
        if res.get("status") == "applied":
            pg.clock.run_for(4000)
            static = pg.evaluate("() => H.measure('static')")
            if static["d"] == 0:
                pg.evaluate("() => H.hover()")
                pg.clock.run_for(600)
                hover = pg.evaluate("() => H.measure('hover')")
        row = {"method": method, "verdict": classify(method, verdict(res, static or {}, hover)), "args": args}
        if res.get("msg"):
            row["msg"] = res["msg"]
        if static and static.get("errs"):
            row["errs"] = static["errs"]
        return row


class Sink:
    def __init__(self, path):
        self.path = path
        self.lock = threading.Lock()
        self.done = set()
        self.count = 0
        if os.path.exists(path):
            with open(path, encoding="utf-8") as fh:
                for line in fh:
                    try:
                        r = json.loads(line)
                    except ValueError:
                        continue
                    self.done.add((r["family"], r["variant"], r["method"]))
        self.fh = open(path, "a", encoding="utf-8")

    def write(self, row):
        with self.lock:
            self.fh.write(json.dumps(row, ensure_ascii=False) + "\n")
            self.fh.flush()
            self.count += 1


def run_group(s, sink, catalog, family, variant, prelude, todo):
    try:
        n = s.baseline(family, variant, prelude)
    except Exception as e:
        s.start()
        for m in todo:
            sink.write({"family": family, "variant": variant, "method": m, "verdict": "harness_crash", "msg": str(e)[:160]})
        return
    if n is None:
        for m in todo:
            sink.write({"family": family, "variant": variant, "method": m, "verdict": "base_fail"})
        return
    for m in todo:
        args = args_for(m, catalog["params"].get(m), n)
        try:
            row = s.cell(m, args)
        except Exception as e:
            row = {"method": m, "verdict": "harness_crash", "args": args, "msg": str(e)[:160]}
            s.start()
            try:
                if s.baseline(family, variant, prelude) is None:
                    return
            except Exception:
                s.start()
                return
        row.update({"family": family, "variant": variant})
        sink.write(row)


def worker(url, jobs, catalog, methods, sink):
    with sync_playwright() as pw:
        s = Session(pw, url)
        s.start()
        for family, variant in jobs:
            todo = [m for m in methods if (family, variant, m) not in sink.done]
            groups = {}
            for m in todo:
                groups.setdefault(tuple(PRELUDE.get(m, ())), []).append(m)
            for prelude, group in groups.items():
                run_group(s, sink, catalog, family, variant, prelude, group)
        s.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://localhost:3470/tools/method_audit/harness.html")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--methods", default="")
    ap.add_argument("--families", default="")
    ap.add_argument("--first-variant-only", action="store_true")
    ap.add_argument("--redo", default="")
    a = ap.parse_args()

    with sync_playwright() as pw:
        s = Session(pw, a.url)
        s.start()
        catalog = s.page.evaluate("() => H.catalog()")
        s.close()

    canonical = [m for m in catalog["methods"] if m in catalog["params"]]
    methods = [m for m in canonical if not a.methods or m in a.methods.split(",")]
    fams = {f: v for f, v in catalog["families"].items() if not f.endswith("3d") and (not a.families or f in a.families.split(","))}
    jobs = [(f, vs[0]) for f, vs in fams.items()] if a.first_variant_only else [(f, v) for f, vs in fams.items() for v in vs]
    total = len(jobs) * len(methods)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    if a.redo and os.path.exists(a.out):
        redo = set(a.redo.split(","))
        with open(a.out, encoding="utf-8") as fh:
            keep = [line for line in fh if line.strip() and json.loads(line)["method"] not in redo]
        with open(a.out, "w", encoding="utf-8") as fh:
            fh.writelines(keep)
    sink = Sink(a.out)
    print(f"families={len(fams)} jobs={len(jobs)} methods={len(methods)} cells={total} resumed={len(sink.done)}", flush=True)

    stop = threading.Event()

    def report():
        while not stop.wait(30):
            print(f"progress {len(sink.done) + sink.count}/{total}", flush=True)

    threading.Thread(target=report, daemon=True).start()
    buckets = [jobs[i::a.workers] for i in range(a.workers)]
    with ThreadPoolExecutor(max_workers=a.workers) as ex:
        futs = [ex.submit(worker, a.url, b, catalog, methods, sink) for b in buckets if b]
        for f in futs:
            try:
                f.result()
            except Exception as e:
                print(f"worker failed: {e}", flush=True)
    stop.set()

    counts = collections.Counter()
    with open(a.out, encoding="utf-8") as fh:
        for line in fh:
            counts[json.loads(line)["verdict"]] += 1
    print(json.dumps(dict(counts), indent=1))


if __name__ == "__main__":
    sys.exit(main())
