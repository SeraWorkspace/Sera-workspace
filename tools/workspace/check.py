from __future__ import annotations

import json
import subprocess
import sys
import tomllib
from collections.abc import Callable, Iterator
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MEMBERS = frozenset({"seraplot", "seraplot-macros"})
MANIFESTS = frozenset({"Cargo.toml", "seraplot-macros/Cargo.toml"})

Check = Callable[[], Iterator[str]]
CHECKS: dict[str, Check] = {}


def check(name: str) -> Callable[[Check], Check]:
    def register(fn: Check) -> Check:
        CHECKS[name] = fn
        return fn

    return register


def run(*command: str) -> str:
    return subprocess.run(
        command,
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout


@cache
def metadata() -> dict:
    return json.loads(run("cargo", "metadata", "--no-deps", "--format-version", "1"))


def manifest(relative: str) -> dict:
    return tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))


@check("tracked manifests")
def tracked_manifests() -> Iterator[str]:
    tracked = frozenset(run("git", "ls-files", "*Cargo.toml").split())

    for extra in sorted(tracked - MANIFESTS):
        yield f"{extra} is a manifest outside the workspace"

    for missing in sorted(MANIFESTS - tracked):
        yield f"{missing} is not tracked"


@check("workspace members")
def workspace_members() -> Iterator[str]:
    root = Path(metadata()["workspace_root"]).resolve()
    names = frozenset(package["name"] for package in metadata()["packages"])

    if root != ROOT:
        yield f"workspace root is {root}, expected {ROOT}"

    if names != MEMBERS:
        yield f"workspace members are {sorted(names)}, expected {sorted(MEMBERS)}"


@check("one place for versions")
def member_dependencies() -> Iterator[str]:
    for relative in sorted(MANIFESTS - {"Cargo.toml"}):
        for name, spec in manifest(relative).get("dependencies", {}).items():
            if not (isinstance(spec, dict) and spec.get("workspace") is True):
                yield f"{relative}: {name} declares its own version"


@check("one crate compiles lib.rs")
def single_lib() -> Iterator[str]:
    targets = [
        (package["name"], target["src_path"])
        for package in metadata()["packages"]
        for target in package["targets"]
        if Path(target["src_path"]).resolve() == ROOT / "lib.rs"
    ]

    if len(targets) != 1:
        yield f"lib.rs is compiled by {targets}"


def main() -> int:
    failures = [
        f"{name}: {problem}"
        for name, fn in CHECKS.items()
        for problem in fn()
    ]

    for line in failures or ["workspace: single source of truth holds"]:
        print(line)

    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
