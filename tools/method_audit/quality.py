import argparse
import json

from playwright.sync_api import sync_playwright


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://localhost:3470/tools/method_audit/harness.html")
    ap.add_argument("--out", required=True)
    ap.add_argument("--families", default="")
    a = ap.parse_args()
    rows = []
    with sync_playwright() as p:
        b = p.chromium.launch()
        ctx = b.new_context(viewport={"width": 1000, "height": 760})
        pg = ctx.new_page()
        pg.clock.install()
        pg.goto(a.url, wait_until="load")
        pg.evaluate("() => H.init()")
        cat = pg.evaluate("() => H.catalog()")
        for fam, variants in cat["families"].items():
            if a.families and fam not in a.families.split(","):
                continue
            for v in variants:
                base = pg.evaluate("([f, v]) => H.base(f, v)", [fam, v])
                if not base.get("ok"):
                    rows.append({"family": fam, "variant": v, "base_fail": True})
                    continue
                pg.clock.run_for(4000)
                q = pg.evaluate("() => H.quality()")
                q.update({"family": fam, "variant": v})
                rows.append(q)
        b.close()
    json.dump(rows, open(a.out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    bad = [r for r in rows if r.get("base_fail") or r.get("dupTitle", 0) > 1 or r.get("clipped") or r.get("errs") or r.get("scrollX")]
    print(f"variants={len(rows)} with_issues={len(bad)}")
    for r in bad:
        print(r["family"], r["variant"], "FAIL" if r.get("base_fail") else "", "dupTitle=%s" % r.get("dupTitle"), "clipped=%s" % r.get("clipped"), r.get("clippedSample", ""), "scrollX" if r.get("scrollX") else "", r.get("errs", ""))


if __name__ == "__main__":
    main()
