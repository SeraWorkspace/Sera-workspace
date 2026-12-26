from __future__ import annotations

import re
import sys
from dataclasses import dataclass

from version import ROOT, Version, current


@dataclass(frozen=True)
class Manifest:
    path: str
    pattern: str
    flavour: str

    def stamp(self, version: Version) -> str:
        path = ROOT / self.path
        value = getattr(version, self.flavour)

        text, count = re.subn(
            self.pattern,
            lambda found: f"{found.group(1)}{value}{found.group(2)}",
            path.read_text(encoding="utf-8"),
            count=1,
            flags=re.MULTILINE,
        )

        if count != 1:
            raise ValueError(f"{self.path} carries no version")

        path.write_text(text, encoding="utf-8", newline="\n")

        return f"{self.path}: {value}"


MANIFESTS = (
    Manifest("Cargo.toml", r'^(version = ")[^"]+(")', "crate"),
    Manifest("pyproject.toml", r'^(version = ")[^"]+(")', "python"),
    Manifest("v2/npm/package.json", r'^(  "version": ")[^"]+(")', "semver"),
    Manifest(
        "v2/csharp/SeraPlot/SeraPlot.csproj",
        r"(<Version>)[^<]+(</Version>)",
        "semver",
    ),
    Manifest("v2/java/pom.xml", r"^(    <version>)[^<]+(</version>)", "maven"),
)


def main() -> int:
    version = current()

    for manifest in MANIFESTS:
        print(manifest.stamp(version))

    return 0


if __name__ == "__main__":
    sys.exit(main())
