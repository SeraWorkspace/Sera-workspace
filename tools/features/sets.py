from __future__ import annotations

import sys
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class FeatureSet:
    name: str
    features: tuple[str, ...] = ()

    @property
    def args(self) -> tuple[str, ...]:
        if not self.features:
            return ("--no-default-features",)

        return ("--no-default-features", "--features", ",".join(self.features))

    @property
    def flags(self) -> str:
        return " ".join(self.args)


WHEEL = ("python", "webapp", "sysmon", "telemetry-http", "resvg")
NATIVE_RELEASE = ("ffi", "sysmon", "telemetry-http", "resvg")

SETS: dict[str, FeatureSet] = {
    item.name: item
    for item in (
        FeatureSet("minimal"),
        FeatureSet("ffi", ("ffi",)),
        FeatureSet("js", ("js",)),
        FeatureSet("python", ("python",)),
        FeatureSet("wheel", WHEEL),
        FeatureSet("native-release", NATIVE_RELEASE),
        FeatureSet("audit", ("audit", "ffi")),
        FeatureSet("gpu", ("gpu",)),
        FeatureSet("metal", ("metal",)),
        FeatureSet("desktop", ("desktop",)),
    )
}


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[1] not in SETS:
        known = ", ".join(SETS)
        print(f"usage: sets.py <{known}>", file=sys.stderr)
        return 2

    print(SETS[argv[1]].flags)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
