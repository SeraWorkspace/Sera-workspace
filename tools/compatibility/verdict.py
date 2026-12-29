from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from typing import Any

from plan import SCARCE

NOT_ACQUIRED = "not acquired by Runner"

Rule = Callable[["Job"], bool]
VERDICTS: dict[str, Rule] = {}


def api(path: str) -> Any:
    done = subprocess.run(
        ["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"],
        capture_output=True,
        check=True,
        encoding="utf-8",
    )

    return json.loads(done.stdout)


@dataclass(frozen=True, slots=True)
class Job:
    id: int
    name: str
    conclusion: str
    runner: str
    steps: int

    @property
    def platform(self) -> str | None:
        _, found, platform = self.name.rpartition(" on ")

        return platform if found else None

    @property
    def started(self) -> bool:
        return bool(self.runner) or self.steps > 0

    def messages(self) -> Iterator[str]:
        notes = api(f"check-runs/{self.id}/annotations")

        return (note["message"] for note in notes)


def verdict(name: str) -> Callable[[Rule], Rule]:
    def register(rule: Rule) -> Rule:
        VERDICTS[name] = rule
        return rule

    return register


@verdict("passed")
def passed(job: Job) -> bool:
    return job.conclusion == "success"


@verdict("no runner")
def no_runner(job: Job) -> bool:
    if job.platform not in SCARCE or job.started:
        return False

    return any(NOT_ACQUIRED in message for message in job.messages())


@verdict("failed")
def failed(job: Job) -> bool:
    return True


def judged(job: Job) -> str:
    return next(name for name, rule in VERDICTS.items() if rule(job))


def jobs(run: str) -> Iterator[Job]:
    found = api(f"actions/runs/{run}/jobs?filter=latest&per_page=100")

    for job in found["jobs"]:
        yield Job(
            id=job["id"],
            name=job["name"],
            conclusion=job["conclusion"] or "",
            runner=job["runner_name"] or "",
            steps=len(job["steps"]),
        )


def main() -> int:
    drawn = (job for job in jobs(os.environ["GITHUB_RUN_ID"]) if job.platform)
    results = tuple((job, judged(job)) for job in drawn)

    for job, result in results:
        print(f"{job.name}: {result}")

        if result == "no runner":
            print(f"::warning::{job.name}: GitHub had no runner, nothing was compared")

        if result == "failed":
            print(f"::error::{job.name}: {job.conclusion}, read the log of this job")

    if not results:
        print("::error::no system was compared")
        return 1

    return int(any(result == "failed" for _, result in results))


if __name__ == "__main__":
    sys.exit(main())
