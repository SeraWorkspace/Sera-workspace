from __future__ import annotations

from pathlib import Path


ASSETS = Path(__file__).resolve().parents[2] / "services" / "plot" / "interaction" / "assets"

NAVIGATION = ("ticks", "shape", "stage", "axes", "sheet", "navigate")
SELECTION = (*NAVIGATION, "select")

START = "window.__spNavigate && window.__spNavigate.start();"


def source(names: tuple[str, ...]) -> str:
    return "\n".join((ASSETS / f"{name}.js").read_text(encoding="utf-8") for name in names)


def zooming() -> str:
    return f"{source(NAVIGATION)}\n{START}"


def selecting() -> str:
    return source(SELECTION)
