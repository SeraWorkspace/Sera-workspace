import statistics
from collections.abc import Iterable
from dataclasses import asdict, dataclass

NOISY = 0.25


@dataclass(frozen=True, slots=True)
class Summary:
    runs: int
    median: float
    low: float
    high: float
    noisy: bool


def summarize(values: Iterable[float]) -> dict:
    runs = sorted(values)
    median = statistics.median(runs)

    low, _, high = (
        statistics.quantiles(runs, n=4, method="inclusive") if len(runs) > 1 else runs * 3
    )

    summary = Summary(
        runs=len(runs),
        median=round(median, 4),
        low=round(low, 4),
        high=round(high, 4),
        noisy=median > 0 and (high - low) / median > NOISY,
    )

    return asdict(summary)
