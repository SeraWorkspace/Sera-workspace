import re
from collections.abc import Iterable

from sections import ROOT, names, register, source

TYPES = "services/plot/chart_input/types.rs"

FFI = "bindings/chart_ffi.rs"

CPP_HEADER = "v2/cpp/include/seraplot.g.h"

CSHARP = (
    "v2/csharp/SeraPlot/SeraPlot.g.cs",
    "v2/csharp/SeraPlot/Chart.cs",
    "v2/csharp/SeraPlot/PulseApi.cs",
)

JAVA = (
    "v2/java/src/main/java/io/github/feur25/seraplot/Api.java",
    "v2/java/src/main/java/io/github/feur25/seraplot/Chart.java",
)

HTML_HOOKS = (
    "data-idx",
    "data-series",
    "sp-bg",
    "sp-gl",
    "sp-ttl",
    "sp-val",
    "sp-xl",
    "sp-xt",
    "sp-yl",
    "sp-yt",
)

RENDERERS = ("services", "bindings", "lib.rs")


@register("builder.keywords")
def keywords() -> Iterable[tuple[str, str]]:
    text = source(TYPES)

    for struct in ("ChartArgs", "ChartOpts"):
        body = re.search(rf"pub struct {struct} \{{(.*?)^\}}", text, re.DOTALL | re.MULTILINE)
        field = r'((?:^\s*#\[serde\([^\]]*\)\]\s*)*)^\s*pub (\w+):\s*(.+),$'

        for attributes, name, kind in re.findall(field, body.group(1), re.MULTILINE):
            yield name, kind

            for alias in re.findall(r'alias = "(\w+)"', attributes):
                yield alias, f"alias of {name}"


@register("c.abi")
def c_abi() -> Iterable[tuple[str, str]]:
    header = r"^\s*([\w\*]+) (sera(?:plot)?_\w+)\(([^)]*)\);"

    for result, name, arguments in re.findall(header, source(CPP_HEADER), re.MULTILINE):
        yield name, f"{result} ({arguments})"

    exported = r'extern "C" fn (sera_\w+)\('

    for name in re.findall(exported, source(FFI)):
        yield f"export/{name}", ""


@register("cpp.api")
def cpp() -> Iterable[tuple[str, str]]:
    yield from names(CPP_HEADER, r"^\s*inline [\w:<>\* ]+? (\w+)\(")

    for name, _ in names("v2/cpp/include/chart.hpp", r"^\s*(?!return)[\w:&<> ]+ (\w+)\([^;]*\{"):
        yield f"Chart.{name}", ""


@register("csharp.api")
def csharp() -> Iterable[tuple[str, str]]:
    member = r"^\s*public (?:static )?(?:extern )?(?:partial )?(?:override )?[\w<>\?\[\], ]+? (\w+)(?=\(|\s*=>|\s*$)"

    for path in CSHARP:
        yield from names(path, member)


@register("java.api")
def java() -> Iterable[tuple[str, str]]:
    member = r"^\s*public (?:static )?(?:final )?[\w<>\?\[\]\., ]+? (\w+)\("

    for path in JAVA:
        owner = path.rsplit("/", 1)[1].removesuffix(".java")

        for name, value in names(path, member):
            yield f"{owner}.{name}", value


@register("javascript.api")
def javascript() -> Iterable[tuple[str, str]]:
    yield from names("bindings/codegen/mod.rs", r'js_name = \\"(\w+)\\"')

    yield from names("v2/npm/index.d.ts", r"^export declare (?:class|function) (\w+)")

    for name, _ in names("v2/npm/index.d.ts", r"^  (\w+)\("):
        yield f"Chart.{name}", ""


@register("html.hooks")
def html_hooks() -> Iterable[tuple[str, str]]:
    files = [ROOT / name for name in RENDERERS if (ROOT / name).is_file()]

    for name in RENDERERS:
        files.extend((ROOT / name).rglob("*.rs"))

    emitted = "".join(path.read_text(encoding="utf-8") for path in files)

    return ((hook, "") for hook in HTML_HOOKS if hook in emitted)
