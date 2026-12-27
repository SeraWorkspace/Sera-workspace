import json
import sys
from pathlib import Path

from .libraries import LIBRARIES

VIEWPORT = {"width": 1280, "height": 800}
TIMEOUT_MS = 60_000

WATCH = """
(() => {
  const ready = () => {
    try {
      return document.readyState === 'complete' && (%s);
    } catch {
      return false;
    }
  };

  const moving = () => document.getAnimations().some((animation) => (
    animation.playState === 'running'
    && Number.isFinite(animation.effect.getComputedTiming().endTime)
  ));

  const steps = [['drawn', ready], ['settled', () => !moving()]];
  const seen = {};

  const mark = (name) => requestAnimationFrame(() => {
    seen[name] = performance.now();
  });

  const watch = () => {
    if (steps[0][1]()) {
      mark(steps.shift()[0]);
    }

    if (steps.length) {
      requestAnimationFrame(watch);
    }
  };

  window.__seen = seen;
  requestAnimationFrame(watch);
})();
"""


def moments_ms(browser, page_path: Path, ready: str) -> dict[str, float]:
    context = browser.new_context(viewport=VIEWPORT)

    try:
        page = context.new_page()
        page.add_init_script(WATCH % ready)
        page.goto(page_path.as_uri(), timeout=TIMEOUT_MS)
        page.wait_for_function("window.__seen.settled > 0", timeout=TIMEOUT_MS)

        return page.evaluate("window.__seen")
    finally:
        context.close()


def main(folder: Path, warmup: int, repeat: int) -> dict:
    from playwright.sync_api import Error, sync_playwright

    runs: dict[str, dict[str, list[float]]] = {}
    failed: dict[str, str] = {}
    pages = sorted(folder.resolve().glob("*.html"))

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()

        for turn in range(warmup + repeat):
            for path in pages:
                if path.stem in failed:
                    continue

                library = path.stem.partition("-")[0]

                try:
                    found = moments_ms(browser, path, LIBRARIES[library].ready)
                except Error as error:
                    failed[path.stem] = str(error).splitlines()[0]
                    continue

                if turn < warmup:
                    continue

                kept = runs.setdefault(path.stem, {})

                for moment, value in found.items():
                    kept.setdefault(moment, []).append(value)

        version = browser.version
        browser.close()

    return {"chromium": version, "runs": runs, "failed": failed}


if __name__ == "__main__":
    print(json.dumps(main(Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]))))
