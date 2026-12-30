from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Workload:
    chart: str
    size: int

    @property
    def method(self) -> str:
        return DRAWN_BY.get(self.chart, self.chart)

    @property
    def key(self) -> str:
        return f"{self.chart}-{self.size}"


@dataclass(frozen=True, slots=True)
class Profile:
    warmup: int
    repeat: int
    rounds: int
    imports: int
    budget: float
    timeout: float
    sizes: slice


DRAWN_BY = {
    "jagged": "line",
}

SIZES = {
    "bar": (10, 100, 1_000),
    "pie": (5, 20, 100),
    "histogram": (100, 10_000, 100_000),
    "line": (100, 10_000, 100_000),
    "jagged": (10_000, 100_000),
    "scatter": (100, 10_000, 100_000),
}

PROFILES = {
    "smoke": Profile(
        warmup=1,
        repeat=2,
        rounds=1,
        imports=2,
        budget=5.0,
        timeout=180.0,
        sizes=slice(0, 1),
    ),
    "full": Profile(
        warmup=5,
        repeat=15,
        rounds=3,
        imports=15,
        budget=6.0,
        timeout=300.0,
        sizes=slice(None),
    ),
}


def workloads(profile: Profile) -> tuple[Workload, ...]:
    return tuple(
        Workload(chart, size)
        for chart, sizes in SIZES.items()
        for size in sizes[profile.sizes]
    )
