import argparse
import os

from playwright.sync_api import sync_playwright


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://localhost:3470/tools/method_audit/harness.html")
    ap.add_argument("--out", required=True)
    ap.add_argument("cells", nargs="+")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    with sync_playwright() as p:
        b = p.chromium.launch()
        ctx = b.new_context(viewport={"width": 920, "height": 680})
        pg = ctx.new_page()
        pg.clock.install()
        pg.goto(a.url, wait_until="load")
        pg.evaluate("() => H.init()")
        for cell in a.cells:
            parts = cell.split(":")
            fam, var = parts[0], parts[1]
            method = parts[2] if len(parts) > 2 else ""
            args = parts[3] if len(parts) > 3 else "{}"
            pg.evaluate("([f, v]) => H.base(f, v)", [fam, var])
            if method:
                pg.evaluate("([m, a]) => H.apply(m, a)", [method, args])
            pg.clock.run_for(4000)
            name = "__".join(x for x in (fam, var, method) if x) + ".png"
            pg.locator("#stage").screenshot(path=os.path.join(a.out, name))
            print(name)
        b.close()


if __name__ == "__main__":
    main()
