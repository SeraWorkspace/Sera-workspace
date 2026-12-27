from __future__ import annotations

import json
import subprocess
import sys
from collections import defaultdict
from collections.abc import Iterator
from datetime import datetime, timezone
from pathlib import Path

from . import data, machine
from .languages import LANGUAGES, REPO
from .libraries import LIBRARIES
from .plan import PROFILES, Profile, Workload, workloads
from .stats import summarize

ROOT = Path(__file__).resolve().parent.parent

HTML_LIBRARIES = tuple(name for name, library in LIBRARIES.items() if library.ready)


def say(text: str) -> None:
    print(text, file=sys.stderr, flush=True)


def last_line(text: str) -> str:
    return next(reversed(text.strip().splitlines()), "no output")


def module(name: str, *args: object, timeout: float) -> object:
    done = subprocess.run(
        [sys.executable, "-m", f"suite.{name}", *map(str, args)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=timeout,
    )

    if done.returncode:
        raise RuntimeError(last_line(done.stderr)[:200])

    return json.loads(last_line(done.stdout))


def rotated(names: tuple[str, ...], turn: int) -> tuple[str, ...]:
    cut = turn % len(names)

    return names[cut:] + names[:cut]


class Session:
    def __init__(self, profile_name: str, work: Path) -> None:
        self.profile_name = profile_name
        self.profile: Profile = PROFILES[profile_name]
        self.workloads = workloads(self.profile)
        self.work = work
        self.errors: list[dict] = []

    def attempt(self, where: dict, run):
        try:
            return run()
        except (RuntimeError, OSError, subprocess.TimeoutExpired, ValueError) as error:
            reason = "timeout" if isinstance(error, subprocess.TimeoutExpired) else str(error)
            self.errors.append({**where, "reason": reason})
            say(f"  failed: {where} {reason}")

            return None

    def worker(self, stage: str, library: str, *args: object) -> object:
        return module("worker", stage, library, *args, timeout=self.profile.timeout)

    def stage(self, stage: str, names: tuple[str, ...]) -> Iterator[dict]:
        profile = self.profile

        for workload in self.workloads:
            say(f"{stage}: {workload.key}")

            runs = defaultdict(list)
            stopped = set()

            for turn in range(profile.rounds):
                for name in rotated(names, turn):
                    if name in stopped:
                        continue

                    where = {
                        "stage": stage,
                        "library": name,
                        "chart": workload.chart,
                        "size": workload.size,
                    }

                    found = self.attempt(
                        where,
                        lambda: self.worker(
                            stage,
                            name,
                            *("--chart", workload.chart, "--size", workload.size),
                            *("--warmup", profile.warmup, "--repeat", profile.repeat),
                            *("--budget", profile.budget),
                        ),
                    )

                    if found is None:
                        stopped.add(name)
                    else:
                        runs[name] += found

            for name in names:
                if runs[name]:
                    yield self.row(stage, name, workload, runs[name])

    def row(self, stage: str, name: str, workload: Workload, runs: list[dict]) -> dict:
        return {
            "stage": stage,
            "library": name,
            "chart": workload.chart,
            "size": workload.size,
            "bytes": runs[-1]["bytes"],
            "figure": summarize(run["figure"] for run in runs),
            "output": summarize(run[stage] for run in runs),
            "total": summarize(run["figure"] + run[stage] for run in runs),
        }

    def imports(self) -> dict:
        say("import")

        runs = defaultdict(list)

        for turn in range(self.profile.imports):
            for name in rotated(tuple(LIBRARIES), turn):
                found = self.attempt(
                    {"stage": "import", "library": name},
                    lambda: self.worker("import", name),
                )

                runs[name] += [run["import"] for run in found or []]

        return {name: summarize(values) for name, values in runs.items() if values}

    def paint(self) -> dict:
        say("paint")

        folder = self.work / "pages"
        folder.mkdir(parents=True, exist_ok=True)

        for stale in folder.glob("*.html"):
            stale.unlink()

        for workload in self.workloads:
            for name in HTML_LIBRARIES:
                page = folder / f"{name}-{workload.key}.html"
                where = {"stage": "page", "library": name, "chart": workload.key}

                self.attempt(
                    where,
                    lambda: self.worker(
                        "page",
                        name,
                        *("--chart", workload.chart, "--size", workload.size),
                        *("--page", page),
                    ),
                )

        found = self.attempt(
            {"stage": "paint"},
            lambda: module(
                "paint",
                folder,
                min(self.profile.warmup, 2),
                self.profile.repeat,
                timeout=3_600,
            ),
        )

        if found is None:
            return {}

        self.errors += [
            {"stage": "paint", "page": page, "reason": reason}
            for page, reason in found["failed"].items()
        ]

        return {
            "chromium": found["chromium"],
            "runs": {
                page: {moment: summarize(values) for moment, values in moments.items()}
                for page, moments in found["runs"].items()
            },
        }

    def languages(self) -> dict:
        payloads = self.work / "payloads"
        data.write_payloads(payloads, self.workloads)

        results = {}

        for name, language in LANGUAGES.items():
            missing = language.missing()

            if missing:
                self.errors.append({"language": name, "reason": f"needs {', '.join(missing)}"})
                continue

            say(f"language: {name}")
            driver = language(self.work)

            found = self.attempt(
                {"language": name},
                lambda: self.run_driver(driver, payloads),
            )

            if found:
                results[name] = {
                    key: {stage: summarize(values) for stage, values in stages.items()}
                    for key, stages in found.items()
                }

        return results

    def run_driver(self, driver, payloads: Path) -> dict:
        driver.build()

        merged: dict = {}

        for _ in range(self.profile.rounds):
            found = driver.measure(payloads, self.profile.warmup, self.profile.repeat)

            for key, stages in found.items():
                kept = merged.setdefault(key, defaultdict(list))

                for stage, values in stages.items():
                    kept[stage] += values

        return merged

    def meta(self) -> dict:
        packages = tuple(p for library in LIBRARIES.values() for p in library.packages)
        profile = self.profile

        return {
            "date": datetime.now(timezone.utc).date().isoformat(),
            "commit": machine.command("git", "rev-parse", "HEAD", cwd=REPO),
            "profile": self.profile_name,
            "protocol": {
                "warmup": profile.warmup,
                "repeat": profile.repeat,
                "rounds": profile.rounds,
                "imports": profile.imports,
                "budget_seconds": profile.budget,
            },
            "page": {"width": data.WIDTH, "height": data.HEIGHT},
            "machine": machine.describe(),
            "versions": machine.versions(("numpy", *packages)),
        }

    def html(self) -> list[dict]:
        return list(self.stage("html", HTML_LIBRARIES))

    def png(self) -> list[dict]:
        return list(self.stage("png", tuple(LIBRARIES)))

    def results(self, skipped: frozenset[str] = frozenset()) -> dict:
        measured = {
            name: empty() if name in skipped else getattr(self, method)()
            for name, (method, empty) in SECTIONS.items()
        }

        return {"meta": self.meta(), **measured, "errors": self.errors}


SECTIONS = {
    "import": ("imports", dict),
    "html": ("html", list),
    "png": ("png", list),
    "paint": ("paint", dict),
    "languages": ("languages", dict),
}
