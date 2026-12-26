from __future__ import annotations

import subprocess
import sys
from dataclasses import dataclass
from functools import cache
from pathlib import Path

from sets import SETS

ROOT = Path(__file__).resolve().parents[2]
WASM_TARGET = "wasm32-unknown-unknown"
WASM_SYS_ALLOWED = frozenset({"js-sys", "web-sys"})

BINDING_FREE = frozenset({"eframe", "winit", "reqwest", "tokio", "sysinfo", "pyo3", "numpy"})
CODEC_FREE = frozenset({"exr", "tiff", "jpeg-decoder", "image-webp", "qoi"})
GUI_FREE = frozenset({"eframe", "winit"})

FORBIDDEN: dict[str, frozenset[str]] = {
    "minimal": BINDING_FREE | CODEC_FREE | {"wasm-bindgen", "candle-core", "resvg"},
    "ffi": BINDING_FREE | CODEC_FREE | {"wasm-bindgen"},
    "js": BINDING_FREE | CODEC_FREE,
    "native-release": GUI_FREE | {"pyo3", "numpy", "wasm-bindgen", "exr", "tiff"},
    "wheel": GUI_FREE | {"wasm-bindgen"},
}


@dataclass(frozen=True, slots=True)
class Footprint:
    set_name: str
    target: str | None = None

    @property
    def command(self) -> list[str]:
        target = ["--target", self.target] if self.target else []

        return [
            "cargo",
            "tree",
            *SETS[self.set_name].args,
            *target,
            "-e",
            "normal",
            "--prefix",
            "none",
        ]

    @property
    def crates(self) -> frozenset[str]:
        return crates_of(tuple(self.command))

    def violations(self, forbidden: frozenset[str]) -> list[str]:
        return sorted(self.crates & forbidden)


@cache
def crates_of(command: tuple[str, ...]) -> frozenset[str]:
    output = subprocess.run(
        command,
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout

    lines = (line for line in output.splitlines() if line.strip())

    return frozenset(line.split(" ", 1)[0] for line in lines)


def native() -> int:
    rows = ["| Set | Crates | Forbidden crates found |", "|---|---:|---|"]
    failures = 0

    for set_name, forbidden in FORBIDDEN.items():
        footprint = Footprint(set_name)
        found = footprint.violations(forbidden)
        failures += bool(found)

        listed = ", ".join(found) or "none"
        rows.append(f"| `{set_name}` | {len(footprint.crates)} | {listed} |")

    print("\n".join(rows))
    return 1 if failures else 0


def wasm() -> int:
    footprint = Footprint("js", WASM_TARGET)
    system = sorted(
        name
        for name in footprint.crates
        if name.endswith("-sys") and name not in WASM_SYS_ALLOWED
    )

    listed = ", ".join(system) or "none"
    print(f"wasm32 js build: {len(footprint.crates)} crates, system crates: {listed}")
    return 1 if system else 0


MODES = {
    "native": native,
    "wasm": wasm,
}


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[1] not in MODES:
        print(f"usage: footprint.py <{'|'.join(MODES)}>", file=sys.stderr)
        return 2

    return MODES[argv[1]]()


if __name__ == "__main__":
    sys.exit(main(sys.argv))
