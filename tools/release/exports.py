from __future__ import annotations

import os
import shutil
import struct
import subprocess
import tempfile
import time
from collections.abc import Callable
from functools import partial
from pathlib import Path
from zipfile import ZipFile

import seraplot as sp

Check = Callable[[Path], None]
CHECKS: list[Check] = []

GIF_FRAME = b"\x21\xf9\x04"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
ROOM = "sortie été 東京"

LIVE_ROWS = 600
PUSH_GAP = 0.2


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
def a_large_chart_is_a_png_of_its_own_size(room: Path) -> None:
    for family in (sp.line, sp.scatter):
        for count in (10_000, 100_000):
            chart = family(
                "Mesures",
                x=[step / 100 for step in range(count)],
                y=[step % 997 for step in range(count)],
                width=900,
                height=420,
            )

            path = room / f"{count}.png"
            chart.export_png(path, scale=1.0)
            png = path.read_bytes()

            assert size(png) == (932, 452), size(png)
            assert len(png) > 10_000, len(png)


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
def a_report_takes_a_path_and_numbers_its_companions(room: Path) -> None:
    charts = [bar("Revenue"), bar("Margin")]

    sp.export_pdf_report(charts, room / "rapport.v2.pdf")
    sp.export_board_html(charts, room / "tableau.html")

    assert (room / "rapport.v2.pdf").read_bytes().startswith(b"%PDF")

    for page, chart in enumerate(charts, start=1):
        assert (room / f"rapport.v2_p{page}.html").read_bytes() == chart.html.encode("utf-8")

    names = sorted(path.name for path in room.iterdir())
    assert not [name for name in names if name.endswith(".tmp")], names


@check
def the_word_link_opens_a_companion_with_spaces_and_accents(room: Path) -> None:
    bar().export_docx(room / "été 東.docx")

    with ZipFile(room / "été 東.docx") as document:
        links = document.read("word/_rels/document.xml.rels").decode("utf-8")

    assert "%C3%A9t%C3%A9%20%E6%9D%B1.html" in links, links


def recorded(room: Path) -> tuple[sp.Chart, str]:
    values = [float(row % 90) for row in range(LIVE_ROWS)]
    chart = sp.bar("Live", labels=[f"L{row}" for row in range(LIVE_ROWS)], values=values)
    recording = str(room / "session.spls")

    chart.record(recording)
    chart.push([0, 1], [40.0, 60.0])
    time.sleep(PUSH_GAP)
    chart.push([2], [80.0])
    chart.stop_record()

    return chart, recording


@check
def a_recording_is_exported_to_a_path(room: Path) -> None:
    chart, recording = recorded(room)

    chart.export_gif(room / "séance.gif", recording)
    chart.gif_preview_frame(recording, 0, room / "séance.png")
    chart.export_standalone(room / "séance.html", recording)

    gif = (room / "séance.gif").read_bytes()

    assert gif.startswith(b"GIF89a"), gif[:6]
    assert gif.count(GIF_FRAME) > 1, "the GIF holds one frame"
    assert (room / "séance.png").read_bytes().startswith(PNG_SIGNATURE)
    assert (room / "séance.html").is_file()


def frames(video: Path) -> int:
    done = subprocess.run(
        [
            "ffprobe",
            "-v",
            "error",
            "-count_frames",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "csv=p=0",
            str(video),
        ],
        capture_output=True,
        check=True,
        text=True,
    )

    return int(done.stdout.strip().rstrip(","))


@check
def a_video_holds_several_frames_where_ffmpeg_is_installed(room: Path) -> None:
    if not all(map(shutil.which, ("ffmpeg", "ffprobe"))):
        return

    chart, recording = recorded(room)

    for kind in ("mp4", "webm"):
        video = room / f"séance été.{kind}"
        chart.export_video(video, recording, format=kind)

        assert frames(video) > 1, f"the {kind} holds one frame"


@check
def a_recording_has_no_place_in_a_missing_folder(room: Path) -> None:
    chart, recording = recorded(room)
    absent = room / "absent"

    exports = (
        lambda: chart.export_gif(absent / "a.gif", recording),
        lambda: chart.gif_preview_frame(recording, 0, absent / "a.png"),
        lambda: chart.export_standalone(absent / "a.html", recording),
        lambda: chart.export_video(absent / "a.mp4", recording),
    )

    for export in exports:
        message = refused(FileNotFoundError, export)

        assert "the folder does not exist" in message, message


@check
def a_missing_folder_is_a_file_not_found_error(room: Path) -> None:
    chart = bar()

    exports = (
        chart.save,
        chart.export_svg,
        chart.export_png,
        chart.export_pdf,
        chart.export_docx,
        partial(sp.export_pdf_report, [chart]),
        partial(sp.export_board_html, [chart]),
    )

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
