import html
import json
import os
import re
import sys
from dataclasses import dataclass, field, replace
from functools import cache
from pathlib import Path
from string import Template
from typing import Callable, ClassVar, Generic, Iterable, Iterator, Mapping, TypeVar

T = TypeVar("T")

TEMPLATE_DIR = Path(__file__).with_name("seo_templates")


@dataclass(frozen=True, slots=True)
class Site:
    url: str = "https://seraworkspace.github.io/Sera-workspace/"
    name: str = "SeraPlot"
    description_limit: int = 158
    languages_short: str = "Python, JS, C# and C++"
    languages_long: str = "Python, JavaScript, C# and C++"
    gallery_size: tuple[int, int] = (960, 540)
    share_size: tuple[int, int] = (1200, 630)


@dataclass(frozen=True, slots=True)
class PageRules:
    skip_dirs: tuple[str, ...] = (
        "docs/",
        "css/",
        "fonts/",
        "FontAwesome/",
        "previews/",
        "media/",
    )
    noindex: tuple[str, ...] = ("print.html", "toc.html", "404.html")
    home: tuple[str, ...] = ("index.html", "introduction.html")
    faq: tuple[str, ...] = ("about/faq.html",)
    showcase: str = "showcase.html"


@dataclass(frozen=True, slots=True)
class ShareImage:
    prefix: str
    path: str
    alt: str


@dataclass(frozen=True, slots=True)
class ChartSection:
    prefix: str
    name: str


SITE = Site()

RULES = PageRules()

SITEMAP_PRIORITY = (
    ("index.html", "1.0"),
    ("introduction.html", "1.0"),
    ("compare/", "0.9"),
    ("getting-started/", "0.9"),
    ("showcase.html", "0.9"),
    ("tooling/", "0.8"),
    ("charts/", "0.7"),
    ("config/", "0.6"),
)

DEFAULT_PRIORITY = "0.5"

SITEMAP_NAMESPACES = {
    "sitemap_ns": "http://www.sitemaps.org/schemas/sitemap/0.9",
    "image_ns": "http://www.google.com/schemas/sitemap-image/1.1",
}

VERIFICATION_TAGS = {
    "GOOGLE_SITE_VERIFICATION": "google-site-verification",
    "BING_SITE_VERIFICATION": "msvalidate.01",
}

SHARE_IMAGES = (
    ShareImage(
        prefix="charts/3d/",
        path="media/share/3d-charts.png",
        alt="3D charts made with SeraPlot",
    ),
    ShareImage(
        prefix="charts/map/",
        path="media/share/map-charts.png",
        alt="Map charts made with SeraPlot",
    ),
    ShareImage(
        prefix="charts/",
        path="media/share/2d-charts.png",
        alt="2D charts made with SeraPlot",
    ),
    ShareImage(
        prefix="compare/",
        path="media/share/compare.png",
        alt="SeraPlot compared with Plotly and Matplotlib",
    ),
    ShareImage(
        prefix="config/",
        path="media/share/chart-methods.png",
        alt="SeraPlot chart methods and configuration",
    ),
    ShareImage(
        prefix="getting-started/chart-methods",
        path="media/share/chart-methods.png",
        alt="SeraPlot chart methods and configuration",
    ),
    ShareImage(
        prefix="getting-started/",
        path="media/share/getting-started.png",
        alt="Getting started with SeraPlot",
    ),
    ShareImage(
        prefix="tooling/",
        path="media/share/tooling.png",
        alt="SeraPlot tooling: VS Code and Sera Desktop",
    ),
    ShareImage(
        prefix="",
        path="media/share/home.png",
        alt="SeraPlot: Rust charting engine for Python, JS, C# and C++",
    ),
)

CHART_SECTIONS = (
    ChartSection(prefix="charts/2d/", name="2D"),
    ChartSection(prefix="charts/3d/", name="3D"),
    ChartSection(prefix="charts/map/", name="Map"),
)

NAME_OVERRIDES = {
    "Joint": "Joint plot",
    "Hexbin": "Hexbin plot",
    "SPLOM": "SPLOM scatter plot matrix",
    "Scatter Ternary": "Ternary scatter plot",
    "Choropleth": "Choropleth map",
    "Stackplot": "Stacked area chart (stackplot)",
    "Facet Grid": "Facet grid",
}

NAME_SUFFIXES = {
    " Charts": " chart",
    " Chart": " chart",
    " Diagrams": " diagram",
}

NAME_KEEP_ENDINGS = (
    "chart",
    "diagram",
    "plot",
    "map",
    "grid",
    "gram",
    "coordinates",
    "categories",
    "globe",
    "matrix",
    "(stackplot)",
)

QUIET_VARIANTS = ("basic", "default", "standard")

TITLE_OVERRIDES = {
    "index.html": "SeraPlot — Rust charting library for Python, JS, C# and C++",
    "introduction.html": "SeraPlot — Rust charting library for Python, JS, C# and C++",
    "getting-started/installation.html": (
        "Install SeraPlot with pip, uv, conda, npm, NuGet or Maven"
    ),
    "getting-started/intro-seraplot.html": (
        "SeraPlot overview: interactive charts from a Rust engine, benchmarked"
    ),
    "getting-started/chart-methods.html": (
        "Chart methods: annotate, style and export charts — SeraPlot"
    ),
    "config/index.html": (
        "Chart configuration: global defaults, palettes and themes — SeraPlot"
    ),
    "showcase.html": "Chart gallery: every SeraPlot chart type — SeraPlot",
    "seraplot/pulse.html": "Live streaming charts with Sera Pulse — SeraPlot",
    "canvas/composition.html": "Dashboard layouts with Canvas composition — SeraPlot",
    "canvas/webapp.html": "Python dashboard server with sp.App — SeraPlot",
    "tooling/vscode.html": "SeraPlot for VS Code: live chart preview extension",
    "tooling/desktop.html": "Sera Desktop: a data studio built on SeraPlot",
    "about/faq.html": "SeraPlot FAQ and troubleshooting",
    "about/support.html": "Support and contact — SeraPlot",
    "compare/why-seraplot.html": (
        "Why SeraPlot: speed, file size, offline and multi-language charts"
    ),
    "compare/plotly.html": "SeraPlot vs Plotly: benchmarks, file size and features",
    "compare/matplotlib.html": "SeraPlot vs Matplotlib: interactive HTML vs static images",
    "compare/altair-bokeh.html": "SeraPlot vs Altair and Bokeh: how they differ",
}

TEXTS = {
    "home": Template(
        "SeraPlot is a free, MIT-licensed Rust charting engine for Python, JavaScript, "
        "C#, Java and C++: $total chart types including 3D and maps, as self-contained HTML."
    ),
    "showcase": Template(
        "Every SeraPlot chart type in one gallery: $two_d 2D charts, $three_d 3D charts "
        "and $maps maps, each with its own page of variants and examples."
    ),
    "site_graph": Template(
        "Rust-native charting engine for Python, JavaScript/WebAssembly, C#, Java and C++: "
        "$total chart types including 3D charts, maps and live Pulse charts, "
        "rendered to self-contained HTML."
    ),
    "chart_title": Template("$name in $languages — $site"),
    "map_index_title": Template("Map charts: $count map types in $languages — $site"),
    "section_index_title": Template(
        "$section charts: $count chart types in $languages — $site"
    ),
    "config_title": Template("$label — $site chart configuration"),
    "default_title": Template("$label — $site"),
    "chart_head": Template("$name in $languages with $site: "),
    "chart_variants": Template("$head$count variants ($shown$more)$tail"),
    "chart_variants_short": Template("$head$count variants$tail"),
    "chart_variants_tail": ", rendered to interactive, self-contained HTML.",
    "chart_plain_tail": (
        "interactive, self-contained HTML rendered by a Rust engine, free and MIT-licensed."
    ),
    "hero_alt": Template("$name rendered by SeraPlot$call, default variant"),
    "card_alt": Template("$name made with SeraPlot"),
}

RELATED_GROUPS = (
    (
        "bar",
        "lollipop",
        "dumbbell",
        "slope",
        "bullet",
        "radar",
        "parallel",
        "waterfall",
        "funnel",
    ),
    ("line", "area", "stackplot", "candlestick", "pulse", "gantt", "eventplot"),
    ("histogram", "kde", "violin", "boxplot", "ridgeline", "hexbin", "joint", "facet"),
    ("scatter", "bubble", "heatmap", "correlogram", "splom", "scatterternary", "hexbin"),
    ("pie", "sunburst", "treemap", "icicle", "circle-pack", "venn", "gauge", "parcats"),
    (
        "sankey",
        "chord",
        "arc-diagram",
        "hive",
        "circos",
        "dendrogram",
        "plot-web",
        "orbita",
        "wordcloud",
    ),
    (
        "bubble-map",
        "choropleth",
        "flow-map",
        "contour-map",
        "vector-field-map",
        "cartogram",
        "graticule-map",
        "globe",
    ),
)

RELATED_LIMIT = 6

RELATED_PAGES = {
    "getting-started/chart-methods.html": "methods",
    "compare/why-seraplot.html": "why",
}

LABELS = {
    "en": {
        "related": "Related charts",
        "twin3d": "3D version",
        "twin2d": "2D version",
        "methods": "Chart methods",
        "why": "Why SeraPlot",
        "caption": (
            "Static render of the default variant. "
            "Interactive previews of every variant are further down the page."
        ),
        "variant": "Variant",
        "aliases": "Aliases",
        "params": "Params",
        "required": "Required",
        "parameter": "Parameter",
        "variants": "Variants",
        "theme": "Theme",
        "gallery": {"2D": "2D charts", "3D": "3D charts", "Map": "Map charts"},
    },
    "fr": {
        "related": "Graphiques associés",
        "twin3d": "Version 3D",
        "twin2d": "Version 2D",
        "methods": "Méthodes de graphique",
        "why": "Pourquoi SeraPlot",
        "caption": (
            "Rendu statique de la variante par défaut. "
            "Les aperçus interactifs de chaque variante sont plus bas dans la page."
        ),
        "variant": "Variante",
        "aliases": "Alias",
        "params": "Params",
        "required": "Requis",
        "parameter": "Paramètre",
        "variants": "Variantes",
        "theme": "Thème",
        "gallery": {"2D": "Graphiques 2D", "3D": "Graphiques 3D", "Map": "Cartes"},
    },
}

LANG_FR_OPEN = '<div class="lang-fr"'

PATTERNS = {
    "main": re.compile(r"<main\b[^>]*>(.*?)</main>", re.S | re.I),
    "paragraph": re.compile(r"<p\b[^>]*>(.*?)</p>", re.S | re.I),
    "cell": re.compile(r"<td\b[^>]*>(.*?)</td>", re.S | re.I),
    "strip_blocks": re.compile(
        r"<(script|style|pre|svg|noscript|button|select)\b.*?</\1>",
        re.S | re.I,
    ),
    "tag": re.compile(r"<[^>]+>"),
    "inline_code": re.compile(r"<code\b.*?</code>", re.S | re.I),
    "space": re.compile(r"\s+"),
    "open_punct": re.compile(r"([(\[]) "),
    "close_punct": re.compile(r" ([)\],;:!?]|\.(?=\s|$))"),
    "refresh": re.compile(r'<meta\s+http-equiv="refresh"', re.I),
    "already_done": re.compile(r'<link rel="canonical"|<meta name="robots"', re.I),
    "description_value": re.compile(
        r'<meta\s+name="description"\s+content="([^"]*)"',
        re.I,
    ),
    "title": re.compile(r"(<title>)(.*?)(</title>)", re.S | re.I),
    "h1_end": re.compile(r"</h1>", re.I),
    "h2_block": re.compile(
        r'<h2 id="([^"]+)"[^>]*>(.*?)</h2>(.*?)(?=<h2\b|<div class="lang-fr"|\Z)',
        re.S | re.I,
    ),
    "table_first_cell": re.compile(r"<tr>\s*<td[^>]*>\s*<code>([^<]+)</code>", re.I),
    "rail_label": re.compile(r'<span class="sp-clb">([^<]+)</span>', re.I),
    "registry_family": re.compile(
        r'data-sp-registry-table="variants" data-family="([^"]+)"',
        re.I,
    ),
    "signature_fn": re.compile(r"\bsp\.([A-Za-z_][A-Za-z0-9_]*)\("),
    "empty_table": re.compile(
        r'<div data-sp-registry-table="(variants|options|themes)"'
        r'(?: data-family="([^"]*)")?></div>',
        re.I,
    ),
    "showcase_root": re.compile(r'<div id="sp-showcase-(en|fr)"></div>', re.I),
    "summary_item": re.compile(r"^(\s*)- \[([^\]]+)\]\(([^)]+\.md)\)"),
    "summary_comment": re.compile(r"<!--.*?-->", re.S),
    "js_identifier": re.compile(r"[A-Za-z_$][\w$]*"),
    "trailing_3d": re.compile(r"3d$"),
    "trailing_3d_family": re.compile(r"_?3d$"),
}

META_ATTRIBUTES = {
    "name": (
        "description",
        "twitter:title",
        "twitter:description",
        "twitter:image",
        "twitter:image:alt",
    ),
    "property": (
        "og:title",
        "og:description",
        "og:url",
        "og:image",
        "og:image:width",
        "og:image:height",
        "og:image:alt",
    ),
}

META_PATTERNS = {
    key: re.compile(
        rf'(<meta\s+{attribute}="{re.escape(key)}"\s+content=")[^"]*(")',
        re.I,
    )
    for attribute, keys in META_ATTRIBUTES.items()
    for key in keys
}


class Registry(Generic[T]):
    def __init__(self) -> None:
        self.entries: dict[str, T] = {}

    def register(self, name: str) -> Callable[[T], T]:
        def add(entry: T) -> T:
            self.entries[name] = entry
            return entry

        return add

    def __iter__(self) -> Iterator[T]:
        return iter(self.entries.values())

    def __getitem__(self, name: str) -> T:
        return self.entries[name]


def first(candidates: Iterable[T | None]) -> T | None:
    return next((candidate for candidate in candidates if candidate is not None), None)


def first_in(candidates: Iterable[str], *, pool: Mapping[str, object], exclude: str) -> str | None:
    found = (candidate for candidate in candidates if candidate in pool and candidate != exclude)
    return next(found, None)


@cache
def template(name: str) -> Template:
    text = (TEMPLATE_DIR / name).read_text(encoding="utf-8")

    if name.endswith(".html"):
        return Template("".join(line.strip() for line in text.splitlines()))

    return Template(text.removesuffix("\n"))


def render(template_name: str, /, **values: object) -> str:
    return template(template_name).substitute({key: str(value) for key, value in values.items()})


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def clean_text(fragment: str) -> str:
    text = PATTERNS["strip_blocks"].sub(" ", fragment)
    text = html.unescape(PATTERNS["tag"].sub(" ", text))
    text = PATTERNS["space"].sub(" ", text).strip()
    text = PATTERNS["open_punct"].sub(r"\1", text)

    return PATTERNS["close_punct"].sub(r"\1", text)


def shorten(text: str, *, limit: int = SITE.description_limit) -> str:
    if len(text) <= limit:
        return text

    return text[:limit].rsplit(" ", 1)[0].rstrip(" ,;:-") + "…"


def page_url(rel: str) -> str:
    return SITE.url if rel in RULES.home else SITE.url + rel


def depth_prefix(rel: str) -> str:
    return "../" * rel.count("/")


def page_stem(rel: str) -> str:
    return rel.rsplit("/", 1)[1][: -len(".html")]


def lang_blocks(main: str) -> tuple[str, str | None]:
    english, separator, french = main.partition(LANG_FR_OPEN)
    return english, french if separator else None


def section_html(block: str, *, names: tuple[str, ...]) -> str:
    sections = PATTERNS["h2_block"].findall(block)
    matching = (body for _, title, body in sections if clean_text(title).lower() in names)

    return next(matching, "")


def chart_section(rel: str) -> ChartSection | None:
    return first(section for section in CHART_SECTIONS if rel.startswith(section.prefix))


def is_chart_page(rel: str) -> bool:
    return chart_section(rel) is not None and not rel.endswith("index.html")


def gallery_path(rel: str) -> str:
    return "media/gallery/" + rel[len("charts/") : -len(".html")] + ".webp"


def has_gallery(rel: str, *, out_dir: Path) -> bool:
    return is_chart_page(rel) and (out_dir / gallery_path(rel)).exists()


def keeps_case(word: str) -> bool:
    return word.isupper() and len(word) > 1 or word == "3D" or word.startswith("(")


def soft_lower(text: str) -> str:
    return " ".join(word if keeps_case(word) else word.lower() for word in text.split(" "))


def chart_name(label: str) -> str:
    three_d = label.endswith(" 3D")
    base = label[:-3] if three_d else label
    base = NAME_OVERRIDES.get(base, base)

    suffix = first(long for long in NAME_SUFFIXES if base.endswith(long))

    if suffix:
        base = base[: -len(suffix)] + NAME_SUFFIXES[suffix]

    if not base.lower().endswith(NAME_KEEP_ENDINGS):
        base += " chart"

    head, _, rest = base.replace("-", "- ").partition(" ")
    base = (head + " " + soft_lower(rest)).replace("- ", "-").strip()

    if not three_d:
        return base

    if head.rstrip("-").isupper():
        return "3D " + base

    return "3D " + base[0].lower() + base[1:]


def bilingual(key: str) -> str:
    return render(
        "bilingual.html",
        en=esc(LABELS["en"][key]),
        fr=esc(LABELS["fr"][key]),
    )


def json_ld(data: Mapping[str, object]) -> str:
    encoded = json.dumps(data, ensure_ascii=False).replace("</", "<\\/")
    return render("json-ld.html", data=encoded)


def code_list(items: Iterable[str]) -> str:
    present = [item for item in items if item]

    if not present:
        return "-"

    return ", ".join(f"<code>{esc(item)}</code>" for item in present)


def table_row(cells: Iterable[str], *, tag: str = "td") -> str:
    return "".join(f"<{tag}>{cell}</{tag}>" for cell in cells)


def table(*, head: Iterable[str], rows: Iterable[Iterable[str]]) -> str:
    body = "".join(f"<tr>{table_row(row)}</tr>" for row in rows)
    return render("table.html", head=table_row(head, tag="th"), body=body)


@dataclass(frozen=True, slots=True)
class Page:
    label: str
    rel: str
    parents: tuple["Page", ...] = ()


@dataclass(frozen=True, slots=True)
class VariantRow:
    key: str
    aliases: tuple[str, ...]
    params: tuple[str, ...]
    required: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class SitemapEntry:
    url: str
    priority: str
    images: tuple[str, ...] = ()


class SummaryReader:
    def __init__(self, *, src_dir: Path) -> None:
        self.path = src_dir / "SUMMARY.md"

    def read(self) -> dict[str, Page]:
        if not self.path.exists():
            return {}

        text = self.path.read_text(encoding="utf-8-sig")
        text = PATTERNS["summary_comment"].sub("", text)

        pages: dict[str, Page] = {}
        stack: list[Page] = []

        for line in text.splitlines():
            match = PATTERNS["summary_item"].match(line)

            if not match:
                continue

            depth = len(match.group(1).expandtabs(4)) // 2
            rel = match.group(3)[: -len(".md")] + ".html"
            stack = stack[:depth]

            pages[rel] = Page(label=match.group(2), rel=rel, parents=tuple(stack))
            stack.append(pages[rel])

        return pages


class JsObjectReader:
    literals = ("true", "false", "null")

    def __init__(self, source: str) -> None:
        self.source = source
        self.position = source.index("=") + 1

    def read(self) -> object:
        text = "".join(self.tokens()).strip()
        return json.JSONDecoder().raw_decode(text)[0]

    def tokens(self) -> Iterator[str]:
        while self.position < len(self.source):
            char = self.source[self.position]

            if char in "\"'":
                yield self.string(char)
                continue

            match = PATTERNS["js_identifier"].match(self.source, self.position)

            if match:
                yield self.identifier(match)
                continue

            yield char
            self.position += 1

    def string(self, quote: str) -> str:
        start = self.position
        end = start + 1

        while self.source[end] != quote:
            end += 2 if self.source[end] == "\\" else 1

        self.position = end + 1

        if quote != "'":
            return self.source[start : end + 1]

        body = self.source[start + 1 : end].replace("\\'", "'")
        return json.dumps(json.loads('"' + body + '"'))

    def identifier(self, match: re.Match[str]) -> str:
        word = match.group(0)
        after = match.end()

        while after < len(self.source) and self.source[after] in " \t\r\n":
            after += 1

        self.position = match.end()
        is_key = after < len(self.source) and self.source[after] == ":"

        return json.dumps(word) if is_key and word not in self.literals else word


class DocRegistry:
    def __init__(self, *, src_dir: Path) -> None:
        self.data = self.load(src_dir / "theme/js/doc-registry.js")

    @staticmethod
    def load(path: Path) -> dict:
        try:
            return JsObjectReader(path.read_text(encoding="utf-8")).read()
        except (OSError, ValueError, IndexError):
            return {}

    @property
    def variants(self) -> dict:
        return self.data.get("variants", {})

    def family(self, name: str) -> str | None:
        candidates = (
            name,
            PATTERNS["trailing_3d_family"].sub("", name),
            name.replace("-", "_"),
        )

        return first(candidate for candidate in candidates if candidate in self.variants)

    def variant_keys(self, family: str) -> list[str]:
        return [variant["key"] for variant in self.variants[family]["variants"]]

    def rows(self, family: str) -> list[VariantRow]:
        entry = self.variants[family]
        default = entry.get("default", "")

        return [
            self.row(family=family, variant=variant, default=default)
            for variant in entry.get("variants", [])
        ]

    def row(self, *, family: str, variant: dict, default: str) -> VariantRow:
        key = variant["key"]
        aliases = [alias for alias in variant.get("aliases", []) if alias != key]

        if key == default and "default" not in aliases:
            aliases.append("default")

        lookup = f"{family}:{key}"

        return VariantRow(
            key=key,
            aliases=tuple(aliases),
            params=tuple(self.listed(section="required", key=lookup)),
            required=tuple(self.listed(section="trueRequired", key=lookup)),
        )

    def listed(self, *, section: str, key: str) -> list:
        value = self.data.get(section, {}).get(key)
        return value if isinstance(value, list) else []

    def themes(self) -> list[dict]:
        return self.data.get("themes", {}).get("themes", [])


@dataclass(frozen=True, slots=True)
class Book:
    out_dir: Path
    src_dir: Path
    pages: Mapping[str, Page]
    registry: DocRegistry
    counts: Mapping[str, int]
    fallback: str

    @property
    def total(self) -> int:
        return sum(self.counts.values())


@dataclass(slots=True)
class PageView:
    rel: str
    page: Page | None
    book: Book
    source_main: str
    main: str | None
    title: str | None = None
    meta: dict[str, object] = field(default_factory=dict)
    head: list[str] = field(default_factory=list)
    head_tail: list[str] = field(default_factory=list)
    sitemap: SitemapEntry | None = None

    @property
    def is_home(self) -> bool:
        return self.rel in RULES.home

    @property
    def is_noindex(self) -> bool:
        return self.rel in RULES.noindex

    @property
    def is_chart(self) -> bool:
        return is_chart_page(self.rel) and self.page is not None

    @property
    def has_main(self) -> bool:
        return self.main is not None

    @property
    def section(self) -> ChartSection | None:
        return chart_section(self.rel)


class RegistryTable:
    def render(self, *, family: str | None, lang: str, registry: DocRegistry) -> str:
        raise NotImplementedError


class FamilyTable(RegistryTable):
    def render(self, *, family: str | None, lang: str, registry: DocRegistry) -> str:
        resolved = registry.family(family or "")

        if not resolved:
            return ""

        return self.build(rows=registry.rows(resolved), labels=LABELS[lang])

    def build(self, *, rows: list[VariantRow], labels: Mapping[str, object]) -> str:
        raise NotImplementedError


TABLES: Registry[type[RegistryTable]] = Registry()


@TABLES.register("variants")
class VariantsTable(FamilyTable):
    def build(self, *, rows: list[VariantRow], labels: Mapping[str, object]) -> str:
        cells = (
            (
                f"<code>{esc(row.key)}</code>",
                code_list(row.aliases),
                code_list(row.params),
                code_list(row.required),
            )
            for row in rows
        )
        head = (
            labels["variant"],
            labels["aliases"],
            labels["params"],
            labels["required"],
        )

        return table(head=head, rows=cells)


@TABLES.register("options")
class OptionsTable(FamilyTable):
    def build(self, *, rows: list[VariantRow], labels: Mapping[str, object]) -> str:
        use_required = any(row.required for row in rows)
        by_param: dict[str, list[str]] = {}

        for row in rows:
            for param in row.required if use_required else row.params:
                by_param.setdefault(param, []).append(row.key)

        if not by_param:
            return ""

        cells = (
            (f"<code>{esc(param)}</code>", code_list(variants))
            for param, variants in sorted(by_param.items())
        )

        return table(head=(labels["parameter"], labels["variants"]), rows=cells)


@TABLES.register("themes")
class ThemesTable(RegistryTable):
    def render(self, *, family: str | None, lang: str, registry: DocRegistry) -> str:
        themes = registry.themes()

        if not themes:
            return ""

        labels = LABELS[lang]
        cells = (
            (
                f"<code>{esc(theme['key'])}</code>",
                code_list(alias for alias in theme.get("aliases", []) if alias != theme["key"]),
            )
            for theme in themes
        )

        return table(head=(labels["theme"], labels["aliases"]), rows=cells)


Rule = Callable[[PageView], str | None]

TITLE_RULES: Registry[Rule] = Registry()

DESCRIPTION_RULES: Registry[Rule] = Registry()


@TITLE_RULES.register("override")
def override_title(view: PageView) -> str | None:
    return TITLE_OVERRIDES.get(view.rel)


@TITLE_RULES.register("chart")
def chart_title(view: PageView) -> str | None:
    if not view.is_chart:
        return None

    return TEXTS["chart_title"].substitute(
        name=chart_name(view.page.label),
        languages=SITE.languages_short,
        site=SITE.name,
    )


@TITLE_RULES.register("map_index")
def map_index_title(view: PageView) -> str | None:
    if view.section is None or view.section.name != "Map":
        return None

    return TEXTS["map_index_title"].substitute(
        count=view.book.counts["Map"],
        languages=SITE.languages_short,
        site=SITE.name,
    )


@TITLE_RULES.register("section_index")
def section_index_title(view: PageView) -> str | None:
    if view.section is None:
        return None

    return TEXTS["section_index_title"].substitute(
        section=view.section.name,
        count=view.book.counts[view.section.name],
        languages=SITE.languages_short,
        site=SITE.name,
    )


@TITLE_RULES.register("config")
def config_title(view: PageView) -> str | None:
    if not view.rel.startswith("config/") or view.page is None:
        return None

    return TEXTS["config_title"].substitute(label=view.page.label, site=SITE.name)


@TITLE_RULES.register("default")
def default_title(view: PageView) -> str | None:
    if view.page is None:
        return None

    return TEXTS["default_title"].substitute(label=view.page.label, site=SITE.name)


def page_variants(*, main: str, registry: DocRegistry) -> list[str]:
    english, _ = lang_blocks(main)
    variants = section_html(english, names=("variants", "variantes"))
    listed = PATTERNS["table_first_cell"].findall(variants)

    if listed:
        return [html.unescape(value) for value in listed]

    rail = PATTERNS["rail_label"].findall(english)

    if rail:
        return [html.unescape(value).strip() for value in rail]

    match = PATTERNS["registry_family"].search(english)
    family = registry.family(match.group(1)) if match else None

    return registry.variant_keys(family) if family else []


def shown_variants(names: list[str]) -> list[str]:
    readable = (name.replace("_", " ").replace('"', "") for name in names)
    return [soft_lower(name) for name in readable if name.lower() not in QUIET_VARIANTS]


def variant_phrase(*, names: list[str], head: str, tail: str) -> str:
    shown = shown_variants(names)

    for keep in range(min(len(shown), 4), 0, -1):
        text = TEXTS["chart_variants"].substitute(
            head=head,
            count=len(names),
            shown=", ".join(shown[:keep]),
            more="…" if keep < len(shown) else "",
            tail=tail,
        )

        if len(text) <= SITE.description_limit:
            return text

    return TEXTS["chart_variants_short"].substitute(head=head, count=len(names), tail=tail)


def first_paragraph(main: str) -> str:
    blocks = PATTERNS["paragraph"].findall(main) + PATTERNS["cell"].findall(main)
    readable = (
        clean_text(block)
        for block in blocks
        if len(clean_text(PATTERNS["inline_code"].sub(" ", block))) >= 50
    )

    return next(readable, "")


@DESCRIPTION_RULES.register("home")
def home_description(view: PageView) -> str | None:
    if not view.is_home:
        return None

    return shorten(TEXTS["home"].substitute(total=view.book.total))


@DESCRIPTION_RULES.register("showcase")
def showcase_description(view: PageView) -> str | None:
    if view.rel != RULES.showcase:
        return None

    counts = view.book.counts
    text = TEXTS["showcase"].substitute(
        two_d=counts["2D"],
        three_d=counts["3D"],
        maps=counts["Map"],
    )

    return shorten(text)


@DESCRIPTION_RULES.register("chart")
def chart_description(view: PageView) -> str | None:
    if not view.is_chart:
        return None

    head = TEXTS["chart_head"].substitute(
        name=chart_name(view.page.label),
        languages=SITE.languages_long,
        site=SITE.name,
    )
    variants = page_variants(main=view.source_main, registry=view.book.registry)

    if len(variants) > 1:
        return variant_phrase(names=variants, head=head, tail=TEXTS["chart_variants_tail"])

    return shorten(head + TEXTS["chart_plain_tail"])


@DESCRIPTION_RULES.register("paragraph")
def paragraph_description(view: PageView) -> str | None:
    text = first_paragraph(view.source_main)
    return shorten(text) if text else view.book.fallback


class Enhancer:
    stage: ClassVar[str] = "meta"

    def applies(self, view: PageView) -> bool:
        return True

    def apply(self, view: PageView) -> None:
        raise NotImplementedError


class MainEnhancer(Enhancer):
    stage: ClassVar[str] = "main"

    def applies(self, view: PageView) -> bool:
        return view.has_main


class ChartEnhancer(MainEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.has_main and view.is_chart


class HeadEnhancer(Enhancer):
    stage: ClassVar[str] = "head"

    def applies(self, view: PageView) -> bool:
        return not view.is_noindex


class SitemapEnhancer(Enhancer):
    stage: ClassVar[str] = "sitemap"


ENHANCERS: Registry[type[Enhancer]] = Registry()

register = ENHANCERS.register

PAGE_STAGES = ("main", "meta", "head")

SITEMAP_STAGES = ("sitemap",)


@register("static_tables")
class StaticTables(MainEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.has_main and bool(view.book.registry.variants)

    def apply(self, view: PageView) -> None:
        registry = view.book.registry
        english, french = lang_blocks(view.main)
        filled = self.fill(english, lang="en", registry=registry)

        if french is not None:
            filled += LANG_FR_OPEN + self.fill(french, lang="fr", registry=registry)

        view.main = filled

    @staticmethod
    def fill(block: str, *, lang: str, registry: DocRegistry) -> str:
        def filled(match: re.Match[str]) -> str:
            builder = TABLES[match.group(1)]()
            content = builder.render(family=match.group(2), lang=lang, registry=registry)

            return match.group(0)[: -len("</div>")] + content + "</div>"

        return PATTERNS["empty_table"].sub(filled, block)


@register("showcase")
class Showcase(MainEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.has_main and view.rel == RULES.showcase

    def apply(self, view: PageView) -> None:
        def filled(match: re.Match[str]) -> str:
            gallery = self.gallery(lang=match.group(1), book=view.book)
            return match.group(0)[: -len("</div>")] + gallery + "</div>"

        view.main = PATTERNS["showcase_root"].sub(filled, view.main)

    def gallery(self, *, lang: str, book: Book) -> str:
        return "".join(
            self.section(section=section, lang=lang, book=book) for section in CHART_SECTIONS
        )

    def section(self, *, section: ChartSection, lang: str, book: Book) -> str:
        cards = "".join(
            self.card(rel=rel, page=page)
            for rel, page in book.pages.items()
            if rel.startswith(section.prefix) and has_gallery(rel, out_dir=book.out_dir)
        )

        if not cards:
            return ""

        return render(
            "showcase-section.html",
            title=esc(LABELS[lang]["gallery"][section.name]),
            cards=cards,
        )

    @staticmethod
    def card(*, rel: str, page: Page) -> str:
        width, height = SITE.gallery_size

        return render(
            "showcase-card.html",
            href=rel,
            src=gallery_path(rel),
            alt=TEXTS["card_alt"].substitute(name=esc(chart_name(page.label))),
            width=width,
            height=height,
            label=esc(page.label),
        )


@register("chart_render")
class ChartRender(ChartEnhancer):
    def apply(self, view: PageView) -> None:
        figure = self.figure(view)

        view.main = PATTERNS["h1_end"].sub(
            lambda match: match.group(0) + figure,
            view.main,
            count=1,
        )

    @staticmethod
    def figure(view: PageView) -> str:
        if not has_gallery(view.rel, out_dir=view.book.out_dir):
            return ""

        function = PATTERNS["signature_fn"].search(clean_text(view.main))
        call = f" with sp.{function.group(1)}()" if function else ""
        alt = TEXTS["hero_alt"].substitute(name=chart_name(view.page.label), call=call)
        width, height = SITE.gallery_size

        return render(
            "hero.html",
            src=depth_prefix(view.rel) + gallery_path(view.rel),
            alt=esc(alt),
            width=width,
            height=height,
            caption=bilingual("caption"),
        )


@register("related_links")
class RelatedLinks(ChartEnhancer):
    def apply(self, view: PageView) -> None:
        prefix = depth_prefix(view.rel)
        items = "".join(
            render("related-item.html", href=prefix + target, text=text)
            for target, text in self.links(view)
        )

        if not items:
            return

        view.main += render(
            "related.html",
            label=esc(LABELS["en"]["related"]),
            title=bilingual("related"),
            items=items,
        )

    def links(self, view: PageView) -> list[tuple[str, str]]:
        pages = view.book.pages
        links: list[tuple[str, str]] = []
        twin = first_in(self.twins(view.rel), pool=pages, exclude=view.rel)

        if twin:
            key = "twin2d" if view.rel.startswith("charts/3d/") else "twin3d"
            links.append((twin, bilingual(key) + f" · {esc(pages[twin].label)}"))

        peers = self.peers(view.rel, pages=pages)
        links += [(target, esc(pages[target].label)) for target in peers]
        links += [(rel, bilingual(key)) for rel, key in RELATED_PAGES.items() if rel in pages]

        return links

    @staticmethod
    def twins(rel: str) -> tuple[str, ...]:
        stem = page_stem(rel)

        if not rel.startswith("charts/3d/"):
            return (
                f"charts/3d/{stem.replace('-', '_')}3d.html",
                f"charts/3d/{stem}3d.html",
            )

        base = PATTERNS["trailing_3d"].sub("", stem)

        return (
            f"charts/2d/{base.replace('_', '-')}.html",
            f"charts/map/{base.replace('_', '-')}.html",
            f"charts/2d/{base}.html",
        )

    @staticmethod
    def group_peers(key: str) -> list[str]:
        names: list[str] = []

        for group in RELATED_GROUPS:
            names += [
                name for name in group if key in group and name != key and name not in names
            ]

        return names

    @classmethod
    def peers(cls, rel: str, *, pages: Mapping[str, Page]) -> list[str]:
        key = PATTERNS["trailing_3d"].sub("", page_stem(rel)).replace("_", "-")
        section = rel.rsplit("/", 1)[0] + "/"
        targets: list[str] = []

        for name in cls.group_peers(key):
            candidates = (
                f"{section}{name}.html",
                f"{section}{name.replace('-', '_')}3d.html",
                f"charts/2d/{name}.html",
                f"charts/map/{name}.html",
            )
            found = first_in(candidates, pool=pages, exclude=rel)

            if found and found not in targets:
                targets.append(found)

        return targets[:RELATED_LIMIT]


@register("title")
class TitleTags(Enhancer):
    def apply(self, view: PageView) -> None:
        view.title = first(rule(view) for rule in TITLE_RULES)

        if view.title:
            view.meta["og:title"] = view.title
            view.meta["twitter:title"] = view.title


@register("description")
class DescriptionTags(Enhancer):
    keys = ("description", "og:description", "twitter:description")

    def apply(self, view: PageView) -> None:
        description = first(rule(view) for rule in DESCRIPTION_RULES)

        for key in self.keys:
            view.meta[key] = description


@register("share_image")
class ShareImageTags(Enhancer):
    def apply(self, view: PageView) -> None:
        image = first(image for image in SHARE_IMAGES if view.rel.startswith(image.prefix))
        width, height = SITE.share_size

        view.meta.update(
            {
                "og:image": SITE.url + image.path,
                "twitter:image": SITE.url + image.path,
                "og:image:width": width,
                "og:image:height": height,
                "og:image:alt": image.alt,
                "twitter:image:alt": image.alt,
            }
        )


@register("noindex")
class NoIndex(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.is_noindex

    def apply(self, view: PageView) -> None:
        view.head.append(render("noindex.html"))


@register("canonical")
class Canonical(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return True

    def apply(self, view: PageView) -> None:
        view.meta["og:url"] = page_url(view.rel)

        if not view.is_noindex:
            view.head.append(render("canonical.html", url=page_url(view.rel)))


@register("site_graph")
class SiteGraph(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.is_home and not view.is_noindex

    def apply(self, view: PageView) -> None:
        text = render(
            "site-graph.json",
            site_name=SITE.name,
            site_url=SITE.url,
            description=TEXTS["site_graph"].substitute(total=view.book.total),
        )

        view.head.append(json_ld(json.loads(text)))


@register("breadcrumbs")
class Breadcrumbs(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return not view.is_noindex and not view.is_home and view.page is not None

    def apply(self, view: PageView) -> None:
        parents = [(parent.label, page_url(parent.rel)) for parent in view.page.parents]
        trail = [(SITE.name, SITE.url), *parents, (view.page.label, page_url(view.rel))]
        items = [
            {"@type": "ListItem", "position": position, "name": name, "item": url}
            for position, (name, url) in enumerate(trail, 1)
        ]
        data = {
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": items,
        }

        view.head.append(json_ld(data))


@register("faq")
class FaqSchema(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return not view.is_noindex and view.rel in RULES.faq

    def apply(self, view: PageView) -> None:
        english, _ = lang_blocks(view.source_main)
        pairs = (
            (clean_text(title), clean_text(body))
            for _, title, body in PATTERNS["h2_block"].findall(english)
        )
        questions = [
            self.question(name=name, answer=answer)
            for name, answer in pairs
            if name and answer
        ]

        if not questions:
            return

        data = {
            "@context": "https://schema.org",
            "@type": "FAQPage",
            "mainEntity": questions,
        }

        view.head.append(json_ld(data))

    @staticmethod
    def question(*, name: str, answer: str) -> dict[str, object]:
        return {
            "@type": "Question",
            "name": name,
            "acceptedAnswer": {"@type": "Answer", "text": answer},
        }


@register("verification")
class Verification(HeadEnhancer):
    def applies(self, view: PageView) -> bool:
        return view.is_home and not view.is_noindex

    def apply(self, view: PageView) -> None:
        for variable, name in VERIFICATION_TAGS.items():
            token = os.environ.get(variable, "").strip()

            if not token:
                continue

            tag = render("verification.html", name=name, content=esc(token))
            view.head_tail.append(tag + "\n")


@register("sitemap")
class SitemapUrl(SitemapEnhancer):
    def apply(self, view: PageView) -> None:
        matching = (value for prefix, value in SITEMAP_PRIORITY if view.rel.startswith(prefix))
        priority = next(matching, DEFAULT_PRIORITY)

        view.sitemap = SitemapEntry(url=page_url(view.rel), priority=priority)


@register("image_sitemap")
class ImageSitemap(SitemapEnhancer):
    def applies(self, view: PageView) -> bool:
        return has_gallery(view.rel, out_dir=view.book.out_dir)

    def apply(self, view: PageView) -> None:
        image = SITE.url + gallery_path(view.rel)
        view.sitemap = replace(view.sitemap, images=(*view.sitemap.images, image))


class Pipeline:
    def __init__(self, *, enhancers: Iterable[type[Enhancer]]) -> None:
        self.enhancers = tuple(enhancer() for enhancer in enhancers)

    def run(self, view: PageView, *, stages: Iterable[str]) -> None:
        for stage in stages:
            for enhancer in self.enhancers:
                if enhancer.stage == stage and enhancer.applies(view):
                    enhancer.apply(view)


class DocumentWriter:
    @staticmethod
    def set_meta(document: str, *, key: str, value: object) -> str:
        return META_PATTERNS[key].sub(
            lambda match: match.group(1) + esc(value) + match.group(2),
            document,
            count=1,
        )

    @staticmethod
    def set_title(document: str, *, title: str) -> str:
        return PATTERNS["title"].sub(
            lambda match: match.group(1) + esc(title) + match.group(3),
            document,
            count=1,
        )

    @staticmethod
    def add_head(document: str, *, view: PageView) -> str:
        head = "\n".join(view.head) + "\n" + "".join(view.head_tail)

        return PATTERNS["title"].sub(
            lambda match: match.group(0) + "\n" + head,
            document,
            count=1,
        )

    def compose(self, document: str, *, view: PageView, span: tuple[int, int] | None) -> str:
        if span is not None:
            start, end = span
            document = document[:start] + view.main + document[end:]

        for key, value in view.meta.items():
            document = self.set_meta(document, key=key, value=value)

        if view.title:
            document = self.set_title(document, title=view.title)

        return self.add_head(document, view=view)


class SitemapWriter:
    def render(self, entries: Iterable[SitemapEntry]) -> str:
        unique = {entry.url: entry for entry in entries}
        urls = "".join(self.url(entry) for _, entry in sorted(unique.items()))

        return render("sitemap.xml", entries=urls, **SITEMAP_NAMESPACES) + "\n"

    @staticmethod
    def url(entry: SitemapEntry) -> str:
        images = "".join(render("sitemap-image.xml", loc=esc(image)) for image in entry.images)
        line = render(
            "sitemap-url.xml",
            loc=esc(entry.url),
            priority=entry.priority,
            images=images,
        )

        return line + "\n"


class SeoBuild:
    def __init__(self, *, out_dir: Path, src_dir: Path) -> None:
        self.out_dir = out_dir
        self.book = self.load_book(out_dir=out_dir, src_dir=src_dir)
        self.pipeline = Pipeline(enhancers=ENHANCERS)
        self.writer = DocumentWriter()

    @staticmethod
    def chart_counts(pages: Mapping[str, Page]) -> dict[str, int]:
        return {
            section.name: sum(
                1
                for rel in pages
                if rel.startswith(section.prefix) and not rel.endswith("index.html")
            )
            for section in CHART_SECTIONS
        }

    @classmethod
    def load_book(cls, *, out_dir: Path, src_dir: Path) -> Book:
        index = (out_dir / "index.html").read_text(encoding="utf-8")
        found = PATTERNS["description_value"].search(index)

        pages = SummaryReader(src_dir=src_dir).read()
        home = Page(label=SITE.name, rel="index.html")
        pages["index.html"] = pages.get("introduction.html", home)

        return Book(
            out_dir=out_dir,
            src_dir=src_dir,
            pages=pages,
            registry=DocRegistry(src_dir=src_dir),
            counts=cls.chart_counts(pages),
            fallback=html.unescape(found.group(1)) if found else SITE.name,
        )

    def html_files(self) -> Iterator[tuple[str, Path]]:
        for path in sorted(self.out_dir.rglob("*.html")):
            rel = path.relative_to(self.out_dir).as_posix()

            if not rel.startswith(RULES.skip_dirs):
                yield rel, path

    def view(self, *, rel: str, document: str) -> tuple[PageView, tuple[int, int] | None]:
        found = PATTERNS["main"].search(document)
        main = found.group(1) if found else None

        view = PageView(
            rel=rel,
            page=self.book.pages.get(rel),
            book=self.book,
            source_main=main or "",
            main=main,
        )

        return view, found.span(1) if found else None

    @staticmethod
    def indexable(*, rel: str, document: str) -> bool:
        return rel not in RULES.noindex and not PATTERNS["refresh"].search(document)

    @staticmethod
    def needs_rewrite(document: str) -> bool:
        return "<title>" in document and not PATTERNS["already_done"].search(document)

    def write(self, name: str, text: str) -> None:
        (self.out_dir / name).write_text(text, encoding="utf-8")

    def run(self) -> int:
        entries: list[SitemapEntry] = []

        for rel, path in self.html_files():
            document = path.read_text(encoding="utf-8")
            view, span = self.view(rel=rel, document=document)

            if self.indexable(rel=rel, document=document):
                self.pipeline.run(view, stages=SITEMAP_STAGES)
                entries.append(view.sitemap)

            if self.needs_rewrite(document):
                self.pipeline.run(view, stages=PAGE_STAGES)
                path.write_text(
                    self.writer.compose(document, view=view, span=span),
                    encoding="utf-8",
                )

        self.write("sitemap.xml", SitemapWriter().render(entries))
        self.write("robots.txt", render("robots.txt", site_url=SITE.url) + "\n")

        return len(entries)


def main(argv: list[str]) -> None:
    out_dir = Path(argv[1] if len(argv) > 1 else "book/html")
    src_dir = Path(argv[2] if len(argv) > 2 else "docs")
    count = SeoBuild(out_dir=out_dir, src_dir=src_dir).run()

    print(f"SEO tags written, {count} pages in sitemap.xml")


if __name__ == "__main__":
    main(sys.argv)
