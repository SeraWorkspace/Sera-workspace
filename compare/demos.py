import math

import seraplot as sp

sp.set_auto_display(False)


def arguments(family, variant):
    code = sp.demo(family, variant)

    if code is None:
        return None

    kept = {}

    class Catch:
        def __getattr__(self, name):
            def call(*title, **kwargs):
                kept.update({"title": title[0]} if title else {})
                kept.update(kwargs)
                return None

            return call

    exec(code.replace("import seraplot as sp", ""), {"sp": Catch()})

    return kept


def item(v, i, turn):
    if isinstance(v, bool):
        return v

    if isinstance(v, float):
        return v * (1 + 0.05 * math.sin(i * 0.618))

    if isinstance(v, str) and turn:
        return f"{v}{turn}"

    return v


def stretch(items, n):
    size = max(len(items), 1)

    return [item(items[i % size], i, i // size) for i in range(n)]


def stretch_rows(items, n):
    size = max(len(items), 1)

    return [
        [item(x, i, 0) for x in items[i % size]]
        if isinstance(items[i % size], list)
        else item(items[i % size], i, i // size)
        for i in range(n)
    ]


def plain(v):
    if isinstance(v, (list, tuple)):
        return [plain(x) for x in v]

    return v


def number(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)


def nested(a):
    return bool(a) and all(isinstance(x, list) and len(x) >= 2 and all(map(number, x)) for x in a)


def rows_of(a, width):
    return bool(a) and all(isinstance(x, list) and len(x) == width for x in a)


def scaled(kwargs, n):
    out = {k: plain(v) for k, v in kwargs.items()}
    lists = {k: v for k, v in out.items() if isinstance(v, list)}

    if "axes" in lists:
        width = len(lists["axes"])
        rows = next((len(a) for a in lists.values() if rows_of(a, width)), None)

        if rows:
            for k, a in lists.items():
                if k != "axes" and (rows_of(a, width) or len(a) == rows):
                    out[k] = stretch_rows(a, n)

            return out

    counts = {}

    for a in lists.values():
        if len(a) >= 2 and not any(isinstance(x, (list, dict)) for x in a):
            counts[len(a)] = counts.get(len(a), 0) + 1

    primary = max(counts, key=lambda size: (counts[size], size), default=None)
    groups = {len(a) for a in lists.values() if nested(a)}
    grew = False

    for k, a in lists.items():
        if nested(a):
            out[k] = [stretch(inner, n) for inner in a]
            grew = True
        elif len(a) == primary and primary not in groups:
            out[k] = stretch(a, n)
            grew = True

    return out if grew else None


def build(family, variant, kwargs):
    kwargs = dict(kwargs)
    chart = getattr(sp, family)(**kwargs)

    return chart.html if hasattr(chart, "html") else str(chart)


def catalog():
    for family, entry in sorted(sp.chart_variants().items()):
        for variant in entry["variants"]:
            yield family, variant["key"], entry["kind"]
