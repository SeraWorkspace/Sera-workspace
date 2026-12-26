import json
import sys
from collections import Counter

first, second = (json.load(open(p)) for p in sys.argv[1:3])
print("first ", first["source"])
print("second", second["source"])
a, b = first["renders"], second["renders"]
bad = [k for k in a if a[k] != b.get(k)]
print(len(a), "renders,", len({k.split("|")[0] for k in a}), "variants,", len(bad), "renders differ in", len({k.split("|")[0] for k in bad}), "variants;", len(set(b) - set(a)), "only in the second")
print(Counter(k.split("|")[1] for k in bad))
print(Counter(k.split("/")[0] for k in bad).most_common(60))
for k in bad[: int(sys.argv[3]) if len(sys.argv) > 3 else 15]:
    print(k, a[k], "->", b.get(k))
