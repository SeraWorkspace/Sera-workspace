from collections.abc import Iterable
from functools import cache
from types import ModuleType

from sections import Signatures, register

PLUMBING = frozenset({"functools", "json", "os"})

CATALOGS = (
    ("chart_themes", "themes"),
    ("scenes3d", "scenes"),
    ("map_regions", "regions"),
)


@cache
def engine() -> ModuleType:
    import seraplot

    return seraplot


def public(owner: object) -> Iterable[tuple[str, object]]:
    for name in dir(owner):
        if name.startswith("_"):
            continue

        value = getattr(owner, name)

        if getattr(value, "__module__", None) in PLUMBING or isinstance(value, ModuleType):
            continue

        yield name, value


def classes() -> Iterable[tuple[str, type]]:
    return ((name, value) for name, value in public(engine()) if isinstance(value, type))


def described(value: object) -> str:
    name = getattr(value, "__name__", "object")

    return "function" if name.startswith("_") else name


@register("python.module")
def module_names() -> Iterable[tuple[str, str]]:
    for name, value in public(engine()):
        yield name, described(value)


@register("python.members")
def members() -> Iterable[tuple[str, str]]:
    for owner, cls in classes():
        for name, _ in public(cls):
            yield f"{owner}.{name}", ""


@register("python.signatures", Signatures)
def signatures() -> Iterable[tuple[str, str]]:
    for owner, cls in classes():
        for name, value in public(cls):
            text = getattr(value, "__text_signature__", None)

            if text:
                yield f"{owner}.{name}", text


@register("builder.aliases")
def builder_aliases() -> Iterable[tuple[str, str]]:
    return ((f"{alias}/{target}", "") for alias, target in engine()._sera_aliases())


@register("registry.aliases")
def registry_aliases() -> Iterable[tuple[str, str]]:
    for doc in engine().docs():
        for alias in doc["aliases"]:
            yield f"{doc['name']}/{alias}", doc["category"]


@register("registry.parameters")
def registry_parameters() -> Iterable[tuple[str, str]]:
    for doc in engine().docs():
        for param in doc["params"]:
            yield f"{doc['name']}/{param['name']}", param["ty"]


@register("charts.variants")
def variants() -> Iterable[tuple[str, str]]:
    for family, entry in engine().chart_variants().items():
        yield family, f"{entry['kind']}, default {entry['default']}"

        for variant in entry["variants"]:
            yield f"{family}/{variant['key']}", ""

            for alias in variant["aliases"]:
                yield f"{family}/alias/{alias}", variant["key"]

        for axis, choices in entry.get("axes", {}).items():
            for key in choices["keys"]:
                yield f"{family}/{axis}/{key}", ""


@register("charts.catalogs")
def catalogs() -> Iterable[tuple[str, str]]:
    for function, field in CATALOGS:
        for entry in getattr(engine(), function)()[field]:
            yield f"{function}/{entry['key']}", ""

            for alias in entry["aliases"]:
                yield f"{function}/alias/{alias}", entry["key"]

    for theme in engine().themes():
        yield f"themes/{theme}", ""
