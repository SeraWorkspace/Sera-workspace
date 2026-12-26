from __future__ import annotations

import os
import struct
import tempfile
from collections.abc import Callable
from pathlib import Path

import seraplot as sp

Check = Callable[[Path], None]
CHECKS: list[Check] = []

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
ROOM = "sortie été 東京"


def check(fn: Check) -> Check:
    CHECKS.append(fn)
    return fn


def bar(title: str = "Chiffre d'affaires été") -> sp.Chart:
    return sp.bar(title, labels=["Q1", "Q2"], values=[120, 180])


def refused(kind: type[Exception], action: Callable[[], object]) -> str:
    try:
        action()
    except kind as error:
        return str(error)

    raise AssertionError(f"{kind.__name__} was expected")


def size(png: bytes) -> tuple[int, int]:
    assert png.startswith(PNG_SIGNATURE), png[:8]

    return struct.unpack(">II", png[16:24])


@check
def html_and_svg_are_written_byte_for_byte(room: Path) -> None:
    chart = bar()

    chart.save(str(room / "chart n° 1.html"))
    chart.export_svg(room / "chart n° 1.svg")

    assert (room / "chart n° 1.html").read_bytes() == chart.html.encode("utf-8")
    assert (room / "chart n° 1.svg").read_bytes() == chart.to_svg().encode("utf-8")


@check
def the_scale_of_a_png_multiplies_its_size(room: Path) -> None:
    chart = bar()

    chart.export_png(room / "small.png", scale=1.0)
    chart.export_png(str(room / "large.png"), scale=4.0)

    small = size((room / "small.png").read_bytes())
    large = size((room / "large.png").read_bytes())

    assert large == tuple(4 * side for side in small), (small, large)


@check
def the_text_of_a_png_is_drawn_with_or_without_system_fonts(room: Path) -> None:
    bar("Revenue").export_png(room / "a.png")
    bar("Margin").export_png(room / "b.png")

    assert (room / "a.png").read_bytes() != (room / "b.png").read_bytes()


@check
def reports_are_written(room: Path) -> None:
    chart = bar()

    chart.export_pdf(str(room / "rapport été.pdf"))
    chart.export_docx(str(room / "rapport été.docx"))

    assert (room / "rapport été.pdf").read_bytes().startswith(b"%PDF")
    assert (room / "rapport été.docx").read_bytes().startswith(b"PK")
    assert (room / "rapport été.html").is_file()


@check
def a_missing_folder_is_a_file_not_found_error(room: Path) -> None:
    chart = bar()
    exports = (chart.save, chart.export_svg, chart.export_png)

    for export in exports:
        path = room / "absent" / "chart.out"
        message = refused(FileNotFoundError, lambda: export(path))

        assert "the folder does not exist" in message, message


@check
def a_read_only_target_is_a_permission_error(room: Path) -> None:
    if hasattr(os, "geteuid") and os.geteuid() == 0:
        return

    target = room / "locked.html"
    target.write_text("old", encoding="utf-8")
    target.chmod(0o444)

    try:
        message = refused(PermissionError, lambda: bar().save(target))
        assert "read-only" in message, message
        assert target.read_text(encoding="utf-8") == "old"
    finally:
        target.chmod(0o644)


@check
def a_png_that_cannot_exist_says_why(room: Path) -> None:
    path = room / "impossible.png"
    scene = sp.scatter3d("cube", x=[1, 2], y=[1, 2], z=[1, 2])

    assert "too large" in refused(ValueError, lambda: bar().export_png(path, scale=500.0))
    assert "SVG" in refused(ValueError, lambda: scene.export_png(path))
    assert not path.exists()


def run_all() -> str:
    for run in CHECKS:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            room = Path(folder) / ROOM
            room.mkdir()

            try:
                run(room)
            except Exception as error:
                name = run.__name__.replace("_", " ")
                raise AssertionError(f"{name}: {type(error).__name__}: {error}") from error

    return f"{len(CHECKS)} checks"
