import os
import subprocess
from pathlib import Path

from playwright.sync_api import sync_playwright

WATCH = """(() => {
    const own = HTMLCanvasElement.prototype.getContext;
    window.__seen = [];
    HTMLCanvasElement.prototype.getContext = function (kind, options) {
        const found = own.call(this, kind, options);
        if (kind !== "2d") {
            const info = found && found.getExtension("WEBGL_debug_renderer_info");
            window.__seen.push([kind, JSON.stringify(options), found && found.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : found.RENDERER)]);
        }
        return found;
    };
})()"""

for family in ("slope3d", "hive3d", "area3d"):
    subprocess.run(["./engine", "--case", family, "basic", "10000", "0"], env={**os.environ, "SERA_AUDIT_HTML": "."}, stdout=subprocess.DEVNULL, check=True)

with sync_playwright() as p:
    browser = p.chromium.launch()
    print(browser.version)
    for path in sorted(Path(".").glob("*3d__basic__10k.html")):
        page = browser.new_page()
        page.add_init_script(WATCH)
        page.goto(path.resolve().as_uri())
        page.wait_for_timeout(1500)
        page.mouse.move(500, 300)
        page.mouse.down()
        page.mouse.move(600, 350, steps=8)
        page.wait_for_timeout(1500)
        page.mouse.up()
        print(path.stem, page.evaluate("() => window.__seen"))
    browser.close()
