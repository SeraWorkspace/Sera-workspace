from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from queue import Queue
from threading import Thread

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PACKAGE = ROOT / "v2" / "npm"
BAR = ROOT / "tools" / "internal_builds" / "samples" / "bar.json"

TIMEOUT = 120

BROWSERS = (
    "google-chrome",
    "chromium",
    "chrome",
    "msedge",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
)

NODE = """
const seraplot = require(process.argv[1]);
const chart = seraplot.call('bar', process.env.BAR);

console.log(JSON.stringify({ svg: chart.exportSvg(), info: chart.chartInfo() }));
"""


class Handler(SimpleHTTPRequestHandler):
    extensions_map = {
        **SimpleHTTPRequestHandler.extensions_map,
        ".mjs": "text/javascript",
        ".wasm": "application/wasm",
    }

    def __init__(self, answers: Queue[dict], *arguments: object) -> None:
        self.answers = answers
        super().__init__(*arguments)

    def translate_path(self, path: str) -> str:
        if path == "/bar.json":
            return str(BAR)

        if path.startswith("/package/"):
            return str(PACKAGE / path.removeprefix("/package/"))

        return str(HERE / path.lstrip("/"))

    def do_POST(self) -> None:
        length = int(self.headers["Content-Length"])
        self.answers.put(json.loads(self.rfile.read(length)))

        self.send_response(204)
        self.end_headers()

    def log_message(self, *arguments: object) -> None:
        return


def browser() -> str:
    found = next(filter(None, map(shutil.which, BROWSERS)), None)

    if found is None:
        raise FileNotFoundError("no Chrome, Chromium or Edge on this system")

    return found


def in_browser() -> dict:
    answers: Queue[dict] = Queue()
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, answers))

    Thread(target=server.serve_forever, daemon=True).start()

    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        command = [
            browser(),
            "--headless=new",
            "--no-first-run",
            f"--user-data-dir={profile}",
            f"http://127.0.0.1:{server.server_port}/page.html",
        ]

        process = subprocess.Popen(command, stderr=subprocess.DEVNULL)

        try:
            return answers.get(timeout=TIMEOUT)
        finally:
            process.terminate()
            process.wait()
            server.shutdown()


def in_node() -> dict:
    done = subprocess.run(
        ["node", "-e", NODE, str(PACKAGE)],
        capture_output=True,
        check=True,
        encoding="utf-8",
        env={**os.environ, "BAR": BAR.read_text(encoding="utf-8")},
    )

    return json.loads(done.stdout)


def main() -> int:
    drawn = in_browser()
    assert "error" not in drawn, drawn["error"]

    small, large = drawn["small"], drawn["large"]

    assert small["type"] == large["type"] == "image/png", drawn
    assert large["bytes"] > small["bytes"] > 0, drawn
    assert large["width"] == 3 * small["width"], drawn
    assert large["height"] == 3 * small["height"], drawn
    assert "no SVG" in drawn["scene"], drawn["scene"]

    expected = in_node()
    assert {key: drawn[key] for key in expected} == expected, "Node and the browser differ"

    print(f"PNG of {small['width']} x {small['height']}, same SVG and chartInfo as in Node")
    return 0


if __name__ == "__main__":
    sys.exit(main())
