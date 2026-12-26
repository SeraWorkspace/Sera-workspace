import json
import os

import seraplot as sp

EXPECTED = (
    "<svg",
    'data-sp-skin="ledger"',
    "window.__sp_unified__",
)

version = os.environ["SMOKE_VERSION"]
bar = json.loads(os.environ["SMOKE_BAR"])
hover = json.loads(os.environ["SMOKE_HOVER"])

assert sp.__version__ == version, f"{sp.__version__} is not {version}"

sp.theme("ledger")
chart = sp.bar(bar.pop("title"), **bar).hover_unified(**hover)

for mark in EXPECTED:
    assert mark in chart.html, f"{mark} is missing"

print("ok", version)
