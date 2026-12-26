import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent


def run(package, *args, timeout=None):
    env = {**os.environ, "PYTHONPATH": str(Path(package).resolve())}

    try:
        done = subprocess.run(
            [sys.executable, str(HERE / "worker.py"), *map(str, args)],
            capture_output=True,
            text=True,
            env=env,
            timeout=timeout,
        )
    except subprocess.TimeoutExpired:
        return None

    if done.returncode:
        raise SystemExit(done.stderr[-3000:])

    return json.loads(done.stdout.splitlines()[-1])
