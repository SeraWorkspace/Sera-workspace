from __future__ import annotations

import os
import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

GITHUB_HOST_KEY = (
    "github.com ssh-ed25519 "
    "AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl\n"
)

OPTIONS = (
    "IdentitiesOnly=yes",
    "BatchMode=yes",
    "StrictHostKeyChecking=yes",
    "HostKeyAlgorithms=ssh-ed25519",
)


def private_file(path: Path, content: str) -> str:
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)

    with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as file:
        file.write(content)

    return path.as_posix()


@contextmanager
def ssh_environment(key: str) -> Iterator[dict[str, str]]:
    if not key:
        yield dict(os.environ)
        return

    with tempfile.TemporaryDirectory(prefix="deploy-key-") as folder:
        room = Path(folder)
        identity = private_file(room / "identity", key.replace("\r", "").strip() + "\n")
        hosts = private_file(room / "known_hosts", GITHUB_HOST_KEY)

        options = " ".join(f"-o {option}" for option in OPTIONS)
        command = f'ssh -F /dev/null -i "{identity}" -o UserKnownHostsFile="{hosts}" {options}'

        yield {**os.environ, "GIT_SSH_COMMAND": command}
