import base64
import glob
import os
import pathlib
import sys

from playwright.sync_api import sync_playwright


def main():
    folder, prefix, out = sys.argv[1], sys.argv[2], sys.argv[3]
    files = sorted(glob.glob(os.path.join(folder, prefix + "*.png")))
    cells = []
    for f in files:
        b = base64.b64encode(open(f, "rb").read()).decode()
        cells.append(f"<div style='color:#eee;font:11px sans-serif'>{os.path.basename(f)[:-4]}<br><img style='width:440px' src='data:image/png;base64,{b}'></div>")
    html = "<html><body style='margin:0;background:#222;display:grid;grid-template-columns:repeat(4,440px);gap:4px'>" + "".join(cells) + "</body></html>"
    tmp = os.path.join(folder, "_board.html")
    open(tmp, "w").write(html)
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={"width": 1780, "height": 900})
        pg.goto(pathlib.Path(tmp).resolve().as_uri())
        pg.wait_for_timeout(300)
        pg.screenshot(path=out, full_page=True)
        b.close()
    print(len(files), "tiles")


if __name__ == "__main__":
    main()
