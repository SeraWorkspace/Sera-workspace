import os
import platform
import subprocess
from importlib import metadata
from pathlib import Path


def command(*parts: str, cwd: Path | None = None) -> str:
    try:
        done = subprocess.run(parts, capture_output=True, text=True, cwd=cwd, timeout=60)
    except (OSError, subprocess.TimeoutExpired):
        return ""

    lines = (done.stdout or done.stderr).strip().splitlines()

    return lines[0].strip() if done.returncode == 0 and lines else ""


def processor() -> str:
    cpuinfo = Path("/proc/cpuinfo")

    if cpuinfo.exists():
        for line in cpuinfo.read_text().splitlines():
            if line.startswith("model name"):
                return line.partition(":")[2].strip()

    if platform.system() == "Windows":
        query = "(Get-CimInstance Win32_Processor).Name"

        return command("powershell", "-NoProfile", "-Command", query)

    return command("sysctl", "-n", "machdep.cpu.brand_string") or platform.processor()


def memory_gb() -> float | None:
    if not hasattr(os, "sysconf") or "SC_PHYS_PAGES" not in os.sysconf_names:
        return None

    return round(os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") / 2**30, 1)


def describe() -> dict:
    return {
        "processor": processor(),
        "cores": os.cpu_count(),
        "memory_gb": memory_gb(),
        "system": platform.platform(),
        "python": platform.python_version(),
        "host": "GitHub-hosted runner" if os.environ.get("GITHUB_ACTIONS") else "local",
    }


TOOLS = {
    "rust": ("rustc", "--version"),
    "node": ("node", "--version"),
    "java": ("java", "-version"),
    "dotnet": ("dotnet", "--version"),
    "c++": ("c++", "--version"),
}


def versions(packages: tuple[str, ...]) -> dict[str, str]:
    installed = {name: metadata.version(name) for name in packages}
    tools = {name: command(*parts) for name, parts in TOOLS.items()}

    return {**installed, **{name: found for name, found in tools.items() if found}}
