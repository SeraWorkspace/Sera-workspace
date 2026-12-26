from __future__ import annotations

import struct
import sys
import zipfile
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

ELF_MAGIC = b"\x7fELF"
ELF64 = 2

PT_DYNAMIC = 2
PT_TLS = 7
DT_NULL = 0
DT_FLAGS = 30
DF_STATIC_TLS = 0x10

PROGRAM_HEADER = struct.Struct("<IIQQQQQQ")
DYNAMIC_ENTRY = struct.Struct("<qQ")


@dataclass(frozen=True, slots=True)
class TlsReport:
    name: str
    tls_bytes: int
    static_tls: bool

    @property
    def line(self) -> str:
        verdict = "STATIC TLS, fails to dlopen on glibc" if self.static_tls else "dynamic TLS"
        return f"{self.name}: PT_TLS {self.tls_bytes} bytes, {verdict}"


def program_headers(data: bytes) -> Iterator[tuple[int, ...]]:
    offset = struct.unpack_from("<Q", data, 0x20)[0]
    size, count = struct.unpack_from("<HH", data, 0x36)

    for index in range(count):
        yield PROGRAM_HEADER.unpack_from(data, offset + index * size)


def dynamic_flags(data: bytes, offset: int, size: int) -> int:
    for index in range(size // DYNAMIC_ENTRY.size):
        tag, value = DYNAMIC_ENTRY.unpack_from(data, offset + index * DYNAMIC_ENTRY.size)

        if tag == DT_FLAGS:
            return value

        if tag == DT_NULL:
            break

    return 0


def inspect(name: str, data: bytes) -> TlsReport | None:
    if not data.startswith(ELF_MAGIC) or data[4] != ELF64:
        return None

    tls_bytes = 0
    flags = 0

    for p_type, _, p_offset, _, _, p_filesz, p_memsz, _ in program_headers(data):
        if p_type == PT_TLS:
            tls_bytes = p_memsz

        if p_type == PT_DYNAMIC:
            flags = dynamic_flags(data, p_offset, p_filesz)

    return TlsReport(name, tls_bytes, bool(flags & DF_STATIC_TLS))


def libraries(path: Path) -> Iterator[tuple[str, bytes]]:
    if path.suffix == ".whl":
        with zipfile.ZipFile(path) as wheel:
            for name in wheel.namelist():
                if name.endswith(".so"):
                    yield f"{path.name}/{name}", wheel.read(name)
        return

    yield path.name, path.read_bytes()


def main(argv: list[str]) -> int:
    reports = [
        report
        for argument in argv[1:]
        for name, data in libraries(Path(argument))
        if (report := inspect(name, data)) is not None
    ]

    for report in reports:
        print(report.line)

    if not reports:
        print("no ELF shared library found", file=sys.stderr)
        return 1

    return 1 if any(report.static_tls for report in reports) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
