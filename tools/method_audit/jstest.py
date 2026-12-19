import argparse
import json
import os

from playwright.sync_api import sync_playwright


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://localhost:3470/tools/method_audit/harness.html")
    ap.add_argument("--families", default="")
    ap.add_argument("--shots", default="")
    ap.add_argument("cases", nargs="+")
    a = ap.parse_args()
    cases = []
    for c in a.cases:
        name, script_path = c.split("=", 1)
        cases.append((name, open(script_path, encoding="utf-8").read()))
    if a.shots:
        os.makedirs(a.shots, exist_ok=True)
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_context(viewport={"width": 1000, "height": 760}).new_page()
        pg.clock.install()
        pg.goto(a.url, wait_until="load")
        pg.evaluate("() => H.init()")
        cat = pg.evaluate("() => H.catalog()")
        fams = [f for f in cat["families"] if not f.endswith("3d") and (not a.families or f in a.families.split(","))]
        for name, script in cases:
            ok, bad = [], []
            for f in fams:
                v = cat["families"][f][0]
                if not pg.evaluate("([f, v]) => H.base(f, v)", [f, v]).get("ok"):
                    continue
                pg.clock.run_for(4000)
                pg.evaluate("() => H.snapBase('static')")
                pg.evaluate("(s) => H.applyScript(s)", script)
                pg.clock.run_for(4000)
                r = pg.evaluate("() => H.measure('static')")
                (ok if r["d"] > 0 and not r["errs"] else bad).append(f if not r["errs"] else f + "!" + r["errs"][0][:60])
                if a.shots and r["d"] > 0:
                    pg.locator("#stage").screenshot(path=os.path.join(a.shots, f"{name}__{f}.png"))
            print(f"{name}: {len(ok)}/{len(ok) + len(bad)} ok")
            print("   no effect/err:", bad)
        b.close()


if __name__ == "__main__":
    main()
