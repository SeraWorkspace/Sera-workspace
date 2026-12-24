import html
import json
import os
import re
import sys
from pathlib import Path

SITE_URL = "https://seraworkspace.github.io/Sera-workspace/"
SITE_NAME = "SeraPlot"
DESCRIPTION_LIMIT = 158
LANGUAGES_SHORT = "Python, JS, C# and C++"
LANGUAGES_LONG = "Python, JavaScript, C# and C++"
GALLERY_SIZE = (960, 540)
SHARE_SIZE = (1200, 630)

SKIP_DIRS = ("docs/", "css/", "fonts/", "FontAwesome/", "previews/", "media/")
NOINDEX_PAGES = ("print.html", "toc.html", "404.html")
HOME_PAGES = ("index.html", "introduction.html")
FAQ_PAGES = ("about/faq.html",)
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
VERIFICATION_TAGS = (
    ("GOOGLE_SITE_VERIFICATION", "google-site-verification"),
    ("BING_SITE_VERIFICATION", "msvalidate.01"),
)
SECTION_IMAGES = (
    ("charts/3d/", "media/share/3d-charts.png", "3D charts made with SeraPlot"),
    ("charts/map/", "media/share/map-charts.png", "Map charts made with SeraPlot"),
    ("charts/", "media/share/2d-charts.png", "2D charts made with SeraPlot"),
    ("compare/", "media/share/compare.png", "SeraPlot compared with Plotly and Matplotlib"),
    ("config/", "media/share/chart-methods.png", "SeraPlot chart methods and configuration"),
    ("getting-started/chart-methods", "media/share/chart-methods.png", "SeraPlot chart methods and configuration"),
    ("getting-started/", "media/share/getting-started.png", "Getting started with SeraPlot"),
    ("tooling/", "media/share/tooling.png", "SeraPlot tooling: VS Code and Sera Desktop"),
    ("", "media/share/home.png", "SeraPlot: Rust charting engine for Python, JS, C# and C++"),
)
CHART_SECTIONS = (("charts/2d/", "2D"), ("charts/3d/", "3D"), ("charts/map/", "Map"))
NAME_OVERRIDES = {
    "Joint": "Joint plot",
    "Hexbin": "Hexbin plot",
    "SPLOM": "SPLOM scatter plot matrix",
    "Scatter Ternary": "Ternary scatter plot",
    "Choropleth": "Choropleth map",
    "Stackplot": "Stacked area chart (stackplot)",
    "Facet Grid": "Facet grid",
}
NAME_SUFFIXES = ((" Charts", " chart"), (" Chart", " chart"), (" Diagrams", " diagram"))
NAME_KEEP_ENDINGS = ("chart", "diagram", "plot", "map", "grid", "gram", "coordinates", "categories", "globe", "matrix", "(stackplot)")
QUIET_VARIANTS = ("basic", "default", "standard")
TITLE_OVERRIDES = {
    "index.html": "SeraPlot — Rust charting library for Python, JS, C# and C++",
    "introduction.html": "SeraPlot — Rust charting library for Python, JS, C# and C++",
    "getting-started/installation.html": "Install SeraPlot with pip, uv, conda, npm, NuGet or Maven",
    "getting-started/intro-seraplot.html": "SeraPlot overview: interactive charts from a Rust engine, benchmarked",
    "getting-started/chart-methods.html": "Chart methods: annotate, style and export charts — SeraPlot",
    "config/index.html": "Chart configuration: global defaults, palettes and themes — SeraPlot",
    "showcase.html": "Chart gallery: every SeraPlot chart type — SeraPlot",
    "seraplot/pulse.html": "Live streaming charts with Sera Pulse — SeraPlot",
    "canvas/composition.html": "Dashboard layouts with Canvas composition — SeraPlot",
    "canvas/webapp.html": "Python dashboard server with sp.App — SeraPlot",
    "tooling/vscode.html": "SeraPlot for VS Code: live chart preview extension",
    "tooling/desktop.html": "Sera Desktop: a data studio built on SeraPlot",
    "about/faq.html": "SeraPlot FAQ and troubleshooting",
    "about/support.html": "Support and contact — SeraPlot",
    "compare/why-seraplot.html": "Why SeraPlot: speed, file size, offline and multi-language charts",
    "compare/plotly.html": "SeraPlot vs Plotly: benchmarks, file size and features",
    "compare/matplotlib.html": "SeraPlot vs Matplotlib: interactive HTML vs static images",
    "compare/altair-bokeh.html": "SeraPlot vs Altair and Bokeh: how they differ",
}
RELATED_GROUPS = (
    ("bar", "lollipop", "dumbbell", "slope", "bullet", "radar", "parallel", "waterfall", "funnel"),
    ("line", "area", "stackplot", "candlestick", "pulse", "gantt", "eventplot"),
    ("histogram", "kde", "violin", "boxplot", "ridgeline", "hexbin", "joint", "facet"),
    ("scatter", "bubble", "heatmap", "correlogram", "splom", "scatterternary", "hexbin"),
    ("pie", "sunburst", "treemap", "icicle", "circle-pack", "venn", "gauge", "parcats"),
    ("sankey", "chord", "arc-diagram", "hive", "circos", "dendrogram", "plot-web", "orbita", "wordcloud"),
    ("bubble-map", "choropleth", "flow-map", "contour-map", "vector-field-map", "cartogram", "graticule-map", "globe"),
)
RELATED_LIMIT = 6
LABELS = {
    "en": {
        "related": "Related charts",
        "twin3d": "3D version",
        "twin2d": "2D version",
        "methods": "Chart methods",
        "why": "Why SeraPlot",
        "caption": "Static render of the default variant. Interactive previews of every variant are further down the page.",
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
        "caption": "Rendu statique de la variante par défaut. Les aperçus interactifs de chaque variante sont plus bas dans la page.",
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

MAIN_RE = re.compile(r"<main\b[^>]*>(.*?)</main>", re.S | re.I)
PARAGRAPH_RE = re.compile(r"<p\b[^>]*>(.*?)</p>", re.S | re.I)
CELL_RE = re.compile(r"<td\b[^>]*>(.*?)</td>", re.S | re.I)
STRIP_BLOCKS_RE = re.compile(r"<(script|style|pre|svg|noscript|button|select)\b.*?</\1>", re.S | re.I)
TAG_RE = re.compile(r"<[^>]+>")
INLINE_CODE_RE = re.compile(r"<code\b.*?</code>", re.S | re.I)
SPACE_RE = re.compile(r"\s+")
OPEN_PUNCT_RE = re.compile(r"([(\[]) ")
CLOSE_PUNCT_RE = re.compile(r" ([)\],;:!?]|\.(?=\s|$))")
REFRESH_RE = re.compile(r'<meta\s+http-equiv="refresh"', re.I)
ALREADY_DONE_RE = re.compile(r'<link rel="canonical"|<meta name="robots"', re.I)
DESCRIPTION_VALUE_RE = re.compile(r'<meta\s+name="description"\s+content="([^"]*)"', re.I)
TITLE_RE = re.compile(r"(<title>)(.*?)(</title>)", re.S | re.I)
H1_END_RE = re.compile(r"</h1>", re.I)
LANG_FR_OPEN = '<div class="lang-fr"'
H2_BLOCK_RE = re.compile(r'<h2 id="([^"]+)"[^>]*>(.*?)</h2>(.*?)(?=<h2\b|<div class="lang-fr"|\Z)', re.S | re.I)
TABLE_FIRST_CELL_RE = re.compile(r"<tr>\s*<td[^>]*>\s*<code>([^<]+)</code>", re.I)
RAIL_LABEL_RE = re.compile(r'<span class="sp-clb">([^<]+)</span>', re.I)
REGISTRY_FAMILY_RE = re.compile(r'data-sp-registry-table="variants" data-family="([^"]+)"', re.I)
SIGNATURE_FN_RE = re.compile(r"\bsp\.([A-Za-z_][A-Za-z0-9_]*)\(")
EMPTY_TABLE_RE = re.compile(r'<div data-sp-registry-table="(variants|options|themes)"(?: data-family="([^"]*)")?></div>', re.I)
SHOWCASE_ROOT_RE = re.compile(r'<div id="sp-showcase-(en|fr)"></div>', re.I)
SUMMARY_ITEM_RE = re.compile(r"^(\s*)- \[([^\]]+)\]\(([^)]+\.md)\)")
JS_IDENT_RE = re.compile(r"[A-Za-z_$][\w$]*")
META_RE = {
    key: re.compile(rf'(<meta\s+{attr}="{re.escape(key)}"\s+content=")[^"]*(")', re.I)
    for attr, keys in (
        ("name", ("description", "twitter:title", "twitter:description", "twitter:image", "twitter:image:alt")),
        ("property", ("og:title", "og:description", "og:url", "og:image", "og:image:width", "og:image:height", "og:image:alt")),
    )
    for key in keys
}


class Page:
    def __init__(self, label, rel, parents):
        self.label = label
        self.rel = rel
        self.parents = parents


def page_url(rel):
    return SITE_URL if rel in HOME_PAGES else SITE_URL + rel


def esc(value):
    return html.escape(str(value), quote=True)


def clean_text(fragment):
    text = SPACE_RE.sub(" ", html.unescape(TAG_RE.sub(" ", STRIP_BLOCKS_RE.sub(" ", fragment)))).strip()
    return CLOSE_PUNCT_RE.sub(r"\1", OPEN_PUNCT_RE.sub(r"\1", text))


def shorten(text, limit=DESCRIPTION_LIMIT):
    if len(text) <= limit:
        return text
    return text[:limit].rsplit(" ", 1)[0].rstrip(" ,;:-") + "…"


def read_summary(src_dir):
    path = Path(src_dir) / "SUMMARY.md"
    if not path.exists():
        return {}
    text = re.sub(r"<!--.*?-->", "", path.read_text(encoding="utf-8-sig"), flags=re.S)
    pages, stack = {}, []
    for line in text.splitlines():
        m = SUMMARY_ITEM_RE.match(line)
        if not m:
            continue
        depth = len(m.group(1).expandtabs(4)) // 2
        rel = m.group(3)[:-3] + ".html"
        stack = stack[:depth]
        pages[rel] = Page(m.group(2), rel, tuple(stack))
        stack.append(pages[rel])
    return pages


def js_object(src):
    i, n, out = src.index("=") + 1, len(src), []
    while i < n:
        c = src[i]
        if c in "\"'":
            j = i + 1
            while src[j] != c:
                j += 2 if src[j] == "\\" else 1
            body = src[i + 1:j]
            out.append(json.dumps(json.loads('"' + body.replace("\\'", "'") + '"')) if c == "'" else src[i:j + 1])
            i = j + 1
            continue
        m = JS_IDENT_RE.match(src, i)
        if m:
            k = m.end()
            while k < n and src[k] in " \t\r\n":
                k += 1
            word = m.group(0)
            out.append(json.dumps(word) if k < n and src[k] == ":" and word not in ("true", "false", "null") else word)
            i = m.end()
            continue
        out.append(c)
        i += 1
    return json.JSONDecoder().raw_decode("".join(out).strip())[0]


def read_registry(src_dir):
    try:
        return js_object((Path(src_dir) / "theme/js/doc-registry.js").read_text(encoding="utf-8"))
    except (OSError, ValueError, IndexError):
        return {}


def chart_section(rel):
    return next((name for prefix, name in CHART_SECTIONS if rel.startswith(prefix)), None)


def is_chart_page(rel):
    return chart_section(rel) is not None and not rel.endswith("index.html")


def soft_lower(text):
    return " ".join(w if w.isupper() and len(w) > 1 or w == "3D" or w.startswith("(") else w.lower() for w in text.split(" "))


def chart_name(label):
    three_d = label.endswith(" 3D")
    base = label[:-3] if three_d else label
    base = NAME_OVERRIDES.get(base, base)
    base = next((base[: -len(long)] + short for long, short in NAME_SUFFIXES if base.endswith(long)), base)
    if not base.lower().endswith(NAME_KEEP_ENDINGS):
        base += " chart"
    first, _, rest = base.replace("-", "- ").partition(" ")
    base = (first + " " + soft_lower(rest)).replace("- ", "-").strip()
    if not three_d:
        return base
    return "3D " + (base if first.rstrip("-").isupper() else base[0].lower() + base[1:])


def chart_counts(pages):
    return {name: sum(1 for rel in pages if rel.startswith(prefix) and not rel.endswith("index.html")) for prefix, name in CHART_SECTIONS}


def page_title(rel, page, counts):
    if rel in TITLE_OVERRIDES:
        return TITLE_OVERRIDES[rel]
    if is_chart_page(rel) and page:
        return f"{chart_name(page.label)} in {LANGUAGES_SHORT} — {SITE_NAME}"
    section = chart_section(rel)
    if section == "Map":
        return f"Map charts: {counts['Map']} map types in {LANGUAGES_SHORT} — {SITE_NAME}"
    if section:
        return f"{section} charts: {counts[section]} chart types in {LANGUAGES_SHORT} — {SITE_NAME}"
    if rel.startswith("config/") and page:
        return f"{page.label} — {SITE_NAME} chart configuration"
    return f"{page.label} — {SITE_NAME}" if page else None


def lang_blocks(main):
    en, sep, fr = main.partition(LANG_FR_OPEN)
    return en, fr if sep else None


def section_html(block, names):
    return next((body for _, title, body in H2_BLOCK_RE.findall(block) if clean_text(title).lower() in names), "")


def registry_family(registry, family):
    variants = registry.get("variants", {})
    candidates = (family, re.sub(r"_?3d$", "", family), family.replace("-", "_"))
    return next((c for c in candidates if c in variants), None)


def page_variants(main, registry):
    en, _ = lang_blocks(main)
    table = TABLE_FIRST_CELL_RE.findall(section_html(en, ("variants", "variantes")))
    if table:
        return [html.unescape(v) for v in table]
    rail = RAIL_LABEL_RE.findall(en)
    if rail:
        return [html.unescape(v).strip() for v in rail]
    m = REGISTRY_FAMILY_RE.search(en)
    family = registry_family(registry, m.group(1)) if m else None
    return [v["key"] for v in registry["variants"][family]["variants"]] if family else []


def variant_phrase(names, head, tail):
    shown = [soft_lower(n.replace("_", " ").replace('"', "")) for n in names if n.lower() not in QUIET_VARIANTS]
    for keep in range(min(len(shown), 4), 0, -1):
        more = "…" if keep < len(shown) else ""
        text = f"{head}{len(names)} variants ({', '.join(shown[:keep])}{more}){tail}"
        if len(text) <= DESCRIPTION_LIMIT:
            return text
    return f"{head}{len(names)} variants{tail}"


def chart_description(name, variants):
    head = f"{name} in {LANGUAGES_LONG} with {SITE_NAME}: "
    if len(variants) > 1:
        return variant_phrase(variants, head, ", rendered to interactive, self-contained HTML.")
    return shorten(f"{head}interactive, self-contained HTML rendered by a Rust engine, free and MIT-licensed.")


def first_paragraph(main):
    blocks = PARAGRAPH_RE.findall(main) + CELL_RE.findall(main)
    return next((clean_text(p) for p in blocks if len(clean_text(INLINE_CODE_RE.sub(" ", p))) >= 50), "")


def page_description(rel, page, main, registry, fallback, counts):
    if rel in HOME_PAGES:
        return shorten(f"SeraPlot is a free, MIT-licensed Rust charting engine for Python, JavaScript, C#, Java and C++: {sum(counts.values())} chart types including 3D and maps, as self-contained HTML.")
    if rel == "showcase.html":
        return shorten(f"Every SeraPlot chart type in one gallery: {counts['2D']} 2D charts, {counts['3D']} 3D charts and {counts['Map']} maps, each with its own page of variants and examples.")
    if is_chart_page(rel) and page:
        return chart_description(chart_name(page.label), page_variants(main, registry))
    text = first_paragraph(main)
    return shorten(text) if text else fallback


def section_image(rel):
    return next((path, alt) for prefix, path, alt in SECTION_IMAGES if rel.startswith(prefix))


def json_ld(data):
    return '<script type="application/ld+json">' + json.dumps(data, ensure_ascii=False).replace("</", "<\\/") + "</script>"


def site_graph(counts):
    return {
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "name": SITE_NAME,
                "alternateName": ["Sera", "SeraPlot Documentation"],
                "url": SITE_URL,
                "inLanguage": ["en", "fr"],
            },
            {
                "@type": "SoftwareApplication",
                "name": SITE_NAME,
                "alternateName": "Sera",
                "applicationCategory": "DeveloperApplication",
                "applicationSubCategory": "Data visualization library",
                "operatingSystem": "Windows, macOS, Linux",
                "url": SITE_URL,
                "image": SITE_URL + "media/share/home.png",
                "screenshot": SITE_URL + "media/gallery/2d/bar.webp",
                "description": f"Rust-native charting engine for Python, JavaScript/WebAssembly, C#, Java and C++: {sum(counts.values())} chart types including 3D charts, maps and live Pulse charts, rendered to self-contained HTML.",
                "license": "https://opensource.org/licenses/MIT",
                "isAccessibleForFree": True,
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
                "codeRepository": "https://github.com/SeraWorkspace/Sera-workspace",
                "programmingLanguage": ["Rust", "Python", "JavaScript", "C#", "Java", "C++"],
                "downloadUrl": "https://pypi.org/project/seraplot/",
                "sameAs": [
                    "https://github.com/SeraWorkspace/Sera-workspace",
                    "https://github.com/SeraWorkspace",
                    "https://pypi.org/project/seraplot/",
                    "https://www.npmjs.com/package/seraplot",
                    "https://www.nuget.org/packages/SeraPlot",
                    "https://central.sonatype.com/artifact/io.github.feur25/seraplot",
                    "https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode",
                    "https://github.com/SeraWorkspace/sera-desktop",
                ],
            },
        ],
    }


def breadcrumbs(rel, page):
    if rel in HOME_PAGES or not page:
        return None
    trail = [(SITE_NAME, SITE_URL)] + [(p.label, page_url(p.rel)) for p in page.parents] + [(page.label, page_url(rel))]
    return {
        "@context": "https://schema.org",
        "@type": "BreadcrumbList",
        "itemListElement": [{"@type": "ListItem", "position": i, "name": name, "item": url} for i, (name, url) in enumerate(trail, 1)],
    }


def faq(main):
    en, _ = lang_blocks(main)
    items = [(clean_text(title), clean_text(body)) for _, title, body in H2_BLOCK_RE.findall(en)]
    items = [(q, a) for q, a in items if q and a]
    if not items:
        return None
    return {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [{"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": a}} for q, a in items],
    }


def verification_tags():
    return "".join(
        f'<meta name="{name}" content="{esc(os.environ[var].strip())}">\n'
        for var, name in VERIFICATION_TAGS
        if os.environ.get(var, "").strip()
    )


def set_meta(doc, key, value):
    return META_RE[key].sub(lambda m: m.group(1) + esc(value) + m.group(2), doc, count=1)


def head_extras(rel, page, main, counts):
    if rel in NOINDEX_PAGES:
        return '<meta name="robots" content="noindex, follow">\n'
    graphs = (site_graph(counts) if rel in HOME_PAGES else None, breadcrumbs(rel, page), faq(main) if rel in FAQ_PAGES else None)
    blocks = [f'<link rel="canonical" href="{page_url(rel)}">'] + [json_ld(g) for g in graphs if g]
    return "\n".join(blocks) + "\n" + (verification_tags() if rel in HOME_PAGES else "")


def depth_prefix(rel):
    return "../" * rel.count("/")


def bilingual(key):
    return f'<span class="lang-en">{esc(LABELS["en"][key])}</span><span class="lang-fr" style="display:none">{esc(LABELS["fr"][key])}</span>'


def gallery_path(rel):
    return "media/gallery/" + rel[len("charts/"):-len(".html")] + ".webp"


def has_gallery(rel, out_dir):
    return is_chart_page(rel) and (Path(out_dir) / gallery_path(rel)).exists()


def hero_figure(rel, page, main, out_dir):
    if not has_gallery(rel, out_dir):
        return ""
    fn = SIGNATURE_FN_RE.search(clean_text(main))
    call = f" with sp.{fn.group(1)}()" if fn else ""
    alt = f"{chart_name(page.label)} rendered by SeraPlot{call}, default variant"
    w, h = GALLERY_SIZE
    return (
        f'<figure class="sp-hero-shot"><img src="{depth_prefix(rel)}{gallery_path(rel)}" alt="{esc(alt)}" width="{w}" height="{h}" decoding="async" fetchpriority="high">'
        f"<figcaption>{bilingual('caption')}</figcaption></figure>"
    )


def twin_candidates(rel):
    stem = rel.rsplit("/", 1)[1][:-5]
    if rel.startswith("charts/3d/"):
        base = re.sub(r"3d$", "", stem)
        return (f"charts/2d/{base.replace('_', '-')}.html", f"charts/map/{base.replace('_', '-')}.html", f"charts/2d/{base}.html")
    return (f"charts/3d/{stem.replace('-', '_')}3d.html", f"charts/3d/{stem}3d.html")


def peer_candidates(section, peer):
    return (f"{section}{peer}.html", f"{section}{peer.replace('-', '_')}3d.html", f"charts/2d/{peer}.html", f"charts/map/{peer}.html")


def related_links(rel, pages):
    stem = rel.rsplit("/", 1)[1][:-5]
    key = re.sub(r"3d$", "", stem).replace("_", "-")
    section = rel.rsplit("/", 1)[0] + "/"
    peers = []
    for group in RELATED_GROUPS:
        peers += [k for k in group if key in group and k != key and k not in peers]
    targets = []
    for peer in peers:
        found = next((c for c in peer_candidates(section, peer) if c in pages and c != rel), None)
        if found and found not in targets:
            targets.append(found)
    twin = next((c for c in twin_candidates(rel) if c in pages and c != rel), None)
    links = [(twin, bilingual("twin2d" if rel.startswith("charts/3d/") else "twin3d") + f" · {esc(pages[twin].label)}")] if twin else []
    links += [(t, esc(pages[t].label)) for t in targets[:RELATED_LIMIT]]
    return links + [(r, bilingual(k)) for r, k in (("getting-started/chart-methods.html", "methods"), ("compare/why-seraplot.html", "why")) if r in pages]


def related_nav(rel, pages):
    prefix = depth_prefix(rel)
    items = "".join(f'<li><a href="{prefix}{target}">{text}</a></li>' for target, text in related_links(rel, pages))
    return f'<nav class="sp-related" aria-label="{esc(LABELS["en"]["related"])}"><p class="sp-related-title">{bilingual("related")}</p><ul>{items}</ul></nav>' if items else ""


def code_list(items):
    items = [i for i in items if i]
    return ", ".join(f"<code>{esc(i)}</code>" for i in items) if items else "-"


def as_list(value):
    return value if isinstance(value, list) else []


def variant_rows(registry, family):
    entry = registry["variants"][family]
    default = entry.get("default", "")
    rows = []
    for v in entry.get("variants", []):
        aliases = [a for a in v.get("aliases", []) if a != v["key"]]
        aliases += ["default"] if v["key"] == default and "default" not in aliases else []
        key = f"{family}:{v['key']}"
        rows.append((v["key"], aliases, as_list(registry.get("required", {}).get(key)), as_list(registry.get("trueRequired", {}).get(key))))
    return rows


def themes_table(registry, t):
    rows = "".join(
        f"<tr><td><code>{esc(th['key'])}</code></td><td>{code_list([a for a in th.get('aliases', []) if a != th['key']])}</td></tr>"
        for th in registry.get("themes", {}).get("themes", [])
    )
    return f"<table><thead><tr><th>{t['theme']}</th><th>{t['aliases']}</th></tr></thead><tbody>{rows}</tbody></table>" if rows else ""


def variants_table(rows, t):
    body = "".join(f"<tr><td><code>{esc(k)}</code></td><td>{code_list(a)}</td><td>{code_list(p)}</td><td>{code_list(r)}</td></tr>" for k, a, p, r in rows)
    return f"<table><thead><tr><th>{t['variant']}</th><th>{t['aliases']}</th><th>{t['params']}</th><th>{t['required']}</th></tr></thead><tbody>{body}</tbody></table>"


def options_table(rows, t):
    use_required = any(r for _, _, _, r in rows)
    by_param = {}
    for key, _, params, required in rows:
        for p in required if use_required else params:
            by_param.setdefault(p, []).append(key)
    body = "".join(f"<tr><td><code>{esc(p)}</code></td><td>{code_list(v)}</td></tr>" for p, v in sorted(by_param.items()))
    return f"<table><thead><tr><th>{t['parameter']}</th><th>{t['variants']}</th></tr></thead><tbody>{body}</tbody></table>" if body else ""


def static_table(kind, family, lang, registry):
    t = LABELS[lang]
    if kind == "themes":
        return themes_table(registry, t)
    fam = registry_family(registry, family or "")
    if not fam:
        return ""
    rows = variant_rows(registry, fam)
    return variants_table(rows, t) if kind == "variants" else options_table(rows, t)


def prerender_tables(main, registry):
    if not registry.get("variants"):
        return main
    en, fr = lang_blocks(main)

    def fill(block, lang):
        return EMPTY_TABLE_RE.sub(lambda m: m.group(0)[:-6] + static_table(m.group(1), m.group(2), lang, registry) + "</div>", block)

    return fill(en, "en") + (LANG_FR_OPEN + fill(fr, "fr") if fr is not None else "")


def showcase_grid(lang, pages, out_dir):
    sections = []
    for prefix, name in CHART_SECTIONS:
        cards = "".join(
            f'<li><a href="{rel}"><img src="{gallery_path(rel)}" alt="{esc(chart_name(p.label))} made with SeraPlot" width="{GALLERY_SIZE[0]}" height="{GALLERY_SIZE[1]}" loading="lazy" decoding="async"><span>{esc(p.label)}</span></a></li>'
            for rel, p in pages.items()
            if rel.startswith(prefix) and has_gallery(rel, out_dir)
        )
        if cards:
            sections.append(f'<p class="sp-static-gallery-title">{esc(LABELS[lang]["gallery"][name])}</p><ul class="sp-static-gallery">{cards}</ul>')
    return "".join(sections)


def enrich_main(rel, page, main, pages, registry, out_dir):
    main = prerender_tables(main, registry)
    if rel == "showcase.html":
        main = SHOWCASE_ROOT_RE.sub(lambda m: m.group(0)[:-6] + showcase_grid(m.group(1), pages, out_dir) + "</div>", main)
    if is_chart_page(rel) and page:
        figure = hero_figure(rel, page, main, out_dir)
        main = H1_END_RE.sub(lambda m: m.group(0) + figure, main, count=1) + related_nav(rel, pages)
    return main


def rewrite(doc, rel, page, pages, registry, counts, fallback, out_dir):
    found = MAIN_RE.search(doc)
    main = found.group(1) if found else ""
    description = page_description(rel, page, main, registry, fallback, counts)
    title = page_title(rel, page, counts)
    image, image_alt = section_image(rel)
    values = [
        ("description", description),
        ("og:description", description),
        ("twitter:description", description),
        ("og:url", page_url(rel)),
        ("og:image", SITE_URL + image),
        ("twitter:image", SITE_URL + image),
        ("og:image:width", SHARE_SIZE[0]),
        ("og:image:height", SHARE_SIZE[1]),
        ("og:image:alt", image_alt),
        ("twitter:image:alt", image_alt),
    ]
    values += [("og:title", title), ("twitter:title", title)] if title else []
    if found:
        start, end = found.span(1)
        doc = doc[:start] + enrich_main(rel, page, main, pages, registry, out_dir) + doc[end:]
    for key, value in values:
        doc = set_meta(doc, key, value)
    if title:
        doc = TITLE_RE.sub(lambda m: m.group(1) + esc(title) + m.group(3), doc, count=1)
    return TITLE_RE.sub(lambda m: m.group(0) + "\n" + head_extras(rel, page, main, counts), doc, count=1)


def indexable(rel, doc):
    return not rel.startswith(SKIP_DIRS) and rel not in NOINDEX_PAGES and not REFRESH_RE.search(doc)


def priority(rel):
    return next((p for prefix, p in SITEMAP_PRIORITY if rel.startswith(prefix)), "0.5")


def sitemap(pages, out_dir):
    entries = []
    for url, rel in sorted({page_url(rel): rel for rel in pages}.items()):
        image = f"<image:image><image:loc>{esc(SITE_URL + gallery_path(rel))}</image:loc></image:image>" if has_gallery(rel, out_dir) else ""
        entries.append(f"  <url><loc>{esc(url)}</loc><priority>{priority(rel)}</priority>{image}</url>\n")
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">\n'
        + "".join(entries)
        + "</urlset>\n"
    )


def robots():
    return f"User-agent: *\nAllow: /\nDisallow: /Sera-workspace/print.html\n\nSitemap: {SITE_URL}sitemap.xml\n"


def main(out_dir, src_dir):
    root = Path(out_dir)
    found = DESCRIPTION_VALUE_RE.search((root / "index.html").read_text(encoding="utf-8"))
    fallback = html.unescape(found.group(1)) if found else SITE_NAME
    pages = read_summary(src_dir)
    pages["index.html"] = pages.get("introduction.html", Page(SITE_NAME, "index.html", ()))
    counts = chart_counts(pages)
    registry = read_registry(src_dir)
    indexed = []
    for path in sorted(root.rglob("*.html")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith(SKIP_DIRS):
            continue
        doc = path.read_text(encoding="utf-8")
        if indexable(rel, doc):
            indexed.append(rel)
        if "<title>" in doc and not ALREADY_DONE_RE.search(doc):
            path.write_text(rewrite(doc, rel, pages.get(rel), pages, registry, counts, fallback, out_dir), encoding="utf-8")
    (root / "sitemap.xml").write_text(sitemap(indexed, out_dir), encoding="utf-8")
    (root / "robots.txt").write_text(robots(), encoding="utf-8")
    print(f"SEO tags written, {len(indexed)} pages in sitemap.xml")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "book/html", sys.argv[2] if len(sys.argv) > 2 else "docs")
