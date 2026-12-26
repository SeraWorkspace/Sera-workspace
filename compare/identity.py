import sys

from runner import run

base, head = (run(package, "identity") for package in sys.argv[1:3])

changed = [key for key in base if base[key] != head.get(key)]
failed = [key for key, value in head.items() if isinstance(value, str)]

print(f"{len(base)} charts compared, {len(changed)} differ, {len(failed)} not rendered")

for key in changed:
    print("differs:", key, base[key], head.get(key))

for key in failed[:20]:
    print("not rendered:", key, head[key])

sys.exit(bool(changed))
