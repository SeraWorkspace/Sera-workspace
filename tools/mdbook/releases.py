import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from collections.abc import Callable
from dataclasses import dataclass
from functools import cache

from chapters import preprocess

API = "https://api.github.com/repos/{repo}/releases?per_page=10"

MARK = re.compile(r"\{\{latest (?P<repo>[\w.-]+/[\w.-]+)\}\}")

NUMBER = re.compile(r"v?(?P<version>\d+\.\d+\.\d+(?:\.post\d+)?)")

ATTEMPTS = 3

OFFLINE = "0.0.0"


@dataclass(frozen=True, slots=True)
class Release:
    version: str
    files: frozenset[str]

    def offers(self, wanted: frozenset[str], mark: str) -> bool:
        return all(name.replace(mark, self.version) in self.files for name in wanted)


def parse(entry: dict) -> Release | None:
    found = NUMBER.fullmatch(entry["tag_name"])

    if entry["draft"] or found is None:
        return None

    return Release(
        version=found["version"],
        files=frozenset(asset["name"] for asset in entry["assets"]),
    )


def request(repo: str) -> urllib.request.Request:
    token = os.environ.get("GITHUB_TOKEN")
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "docs-build"}

    if token:
        headers["Authorization"] = f"Bearer {token}"

    return urllib.request.Request(API.format(repo=repo), headers=headers)


@cache
def releases(repo: str) -> tuple[Release, ...]:
    for attempt in range(ATTEMPTS):
        try:
            with urllib.request.urlopen(request(repo), timeout=15) as answer:
                return tuple(filter(None, map(parse, json.load(answer))))

        except (urllib.error.URLError, TimeoutError) as error:
            print(f"releases of {repo}: {error}", file=sys.stderr)
            time.sleep(attempt)

    return ()


def linked_files(content: str, mark: str, repo: str) -> frozenset[str]:
    folder = f"https://github.com/{repo}/releases/download/v{mark}/"

    return frozenset(re.findall(re.escape(folder) + r'([^"]+)"', content))


def latest(content: str, repo: str, known: Callable[[str], tuple[Release, ...]]) -> str:
    mark = f"{{{{latest {repo}}}}}"
    wanted = linked_files(content, mark, repo)
    found = known(repo)

    for release in found:
        if release.offers(wanted, mark):
            return release.version

    if found or os.environ.get("CI"):
        raise SystemExit(f"no release of {repo} offers every file the page links to")

    return OFFLINE


def fill(content: str, known: Callable[[str], tuple[Release, ...]] = releases) -> str:
    versions = {repo: latest(content, repo, known) for repo in set(MARK.findall(content))}

    return MARK.sub(lambda match: versions[match["repo"]], content)


if __name__ == "__main__":
    preprocess(fill)
