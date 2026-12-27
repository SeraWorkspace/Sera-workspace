from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import venv
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent.parent
WORK = ROOT / ".work"
ENVIRONMENT = WORK / "venv"
READY = "SERAPLOT_BENCHMARK_READY"


def python() -> Path:
    windows = os.name == "nt"

    return ENVIRONMENT / ("Scripts/python.exe" if windows else "bin/python")


def call(*parts: str | Path, cwd: Path = ROOT) -> None:
    subprocess.run([str(part) for part in parts], cwd=cwd, check=True, stdout=sys.stderr)


def install_seraplot() -> None:
    wheels = WORK / "wheels"
    shutil.rmtree(wheels, ignore_errors=True)

    call(
        python(),
        "-m",
        "maturin",
        "build",
        "--release",
        "--interpreter",
        python(),
        "--out",
        wheels,
        cwd=REPO,
    )

    call(python(), "-m", "pip", "install", "--force-reinstall", "--no-deps", *wheels.glob("*.whl"))


def set_up() -> None:
    if not python().exists():
        venv.create(ENVIRONMENT, with_pip=True)

    call(python(), "-m", "pip", "install", "-q", "-r", ROOT / "requirements.txt")
    install_seraplot()
    call(python(), "-m", "playwright", "install", "chromium")


def options() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Run every SeraPlot benchmark")
    parser.add_argument("--profile", choices=("full", "smoke"), default="full")
    parser.add_argument("--output", type=Path, default=ROOT / "results" / "results.json")
    parser.add_argument("--keep-environment", action="store_true")
    parser.add_argument("--skip", nargs="*", default=(), metavar="SECTION")
    parser.add_argument("--strict", action="store_true")

    return parser.parse_args()


def restart_inside(arguments: argparse.Namespace) -> int:
    if not arguments.keep_environment:
        set_up()

    environment = {
        **os.environ,
        READY: "1",
        "PATH": os.pathsep.join((str(python().parent), os.environ["PATH"])),
    }

    return subprocess.call([python(), __file__, *sys.argv[1:]], env=environment)


def main() -> int:
    arguments = options()

    if os.environ.get(READY) != "1":
        return restart_inside(arguments)

    from suite.measure import Session

    results = Session(arguments.profile, WORK).results(frozenset(arguments.skip))

    arguments.output.parent.mkdir(parents=True, exist_ok=True)
    arguments.output.write_text(json.dumps(results, indent=1) + "\n", encoding="utf-8")

    for error in results["errors"]:
        print("not measured:", error, file=sys.stderr)

    return int(arguments.strict and bool(results["errors"]))


if __name__ == "__main__":
    sys.exit(main())
