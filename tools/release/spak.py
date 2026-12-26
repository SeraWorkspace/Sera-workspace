from __future__ import annotations

import struct
import sys
import zlib
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

PACK = ROOT / "asset" / "maps.spak"
SOURCES = ROOT / "asset" / "maps"

MAGIC = b"SPAK"
VERSION = 1
RAW_DEFLATE = -15

HEADER = struct.Struct("<4sHI")
KEY_LENGTH = struct.Struct("<H")
SIZES = struct.Struct("<II")


@dataclass(frozen=True, slots=True)
class Entry:
    key: str
    raw_bytes: int
    payload: bytes

    def inflate(self) -> bytes:
        return zlib.decompress(self.payload, RAW_DEFLATE)


@dataclass(frozen=True, slots=True)
class Row:
    key: str
    raw_bytes: int
    packed_bytes: int


def index(blob: bytes) -> tuple[list[Row], int]:
    magic, version, count = HEADER.unpack_from(blob, 0)

    if magic != MAGIC or version != VERSION:
        raise ValueError(f"{PACK.name} is not a version {VERSION} SPAK pack")

    rows: list[Row] = []
    at = HEADER.size

    for _ in range(count):
        (key_length,) = KEY_LENGTH.unpack_from(blob, at)
        at += KEY_LENGTH.size

        key = blob[at : at + key_length].decode("utf-8")
        at += key_length

        raw_bytes, packed_bytes = SIZES.unpack_from(blob, at)
        at += SIZES.size

        rows.append(Row(key, raw_bytes, packed_bytes))

    return rows, at


def entries(blob: bytes) -> dict[str, Entry]:
    rows, cursor = index(blob)
    found: dict[str, Entry] = {}

    for row in rows:
        found[row.key] = Entry(
            key=row.key,
            raw_bytes=row.raw_bytes,
            payload=blob[cursor : cursor + row.packed_bytes],
        )
        cursor += row.packed_bytes

    return found


def sources() -> dict[str, Path]:
    return {
        path.relative_to(SOURCES).with_suffix("").as_posix(): path
        for path in sorted(SOURCES.rglob("*.svg"))
    }


def problems(packed: dict[str, Entry], svgs: dict[str, Path]) -> Iterator[str]:
    for key in sorted(svgs.keys() - packed.keys()):
        yield f"no pack entry for {key}.svg"

    for key in sorted(packed.keys() - svgs.keys()):
        yield f"pack entry {key} has no source svg"

    for key in sorted(packed.keys() & svgs.keys()):
        if packed[key].inflate() != svgs[key].read_bytes():
            yield f"pack entry {key} is stale"


def main() -> int:
    packed = entries(PACK.read_bytes())
    svgs = sources()
    found = list(problems(packed, svgs))

    for problem in found:
        print(f"FAIL {problem}")

    if found:
        print("regenerate it: cargo test --lib regenerate_map_asset_pack -- --ignored")
        return 1

    print(f"ok   {PACK.name}: {len(packed)} entries match {len(svgs)} source svg files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
