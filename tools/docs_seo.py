import html
import json
import os
import re
import sys
from pathlib import Path

SITE_URL = "https://seraworkspace.github.io/Sera-workspace/"
SITE_NAME = "SeraPlot"
DESCRIPTION_LIMIT = 158

SKIP_DIRS = ("docs/", "css/", "fonts/", "FontAwesome/", "previews/", "media/")
NOINDEX_PAGES = ("print.html", "toc.html", "404.html")
HOME_PAGES = ("index.html", "introduction.html")
SITEMAP_PRIORITY = (
    ("index.html", "1.0"),
    ("introduction.html", "1.0"),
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

MAIN_RE = re.compile(r"<main\b[^>]*>(.*?)</main>", re.S | re.I)
PARAGRAPH_RE = re.compile(r"<p\b[^>]*>(.*?)</p>", re.S | re.I)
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
META_RE = {
    "description": re.compile(r'(<meta\s+name="description"\s+content=")[^"]*(")', re.I),
    "og:description": re.compile(r'(<meta\s+property="og:description"\s+content=")[^"]*(")', re.I),
    "twitter:description": re.compile(r'(<meta\s+name="twitter:description"\s+content=")[^"]*(")', re.I),
    "og:url": re.compile(r'(<meta\s+property="og:url"\s+content=")[^"]*(")', re.I),
}


def page_url(rel):
    return SITE_URL if rel in HOME_PAGES else SITE_URL + rel


def clean_text(fragment):
    text = SPACE_RE.sub(" ", html.unescape(TAG_RE.sub(" ", STRIP_BLOCKS_RE.sub(" ", fragment)))).strip()
    return CLOSE_PUNCT_RE.sub(r"\1", OPEN_PUNCT_RE.sub(r"\1", text))


def shorten(text):
    if len(text) <= DESCRIPTION_LIMIT:
        return text
    cut = text[:DESCRIPTION_LIMIT].rsplit(" ", 1)[0].rstrip(" ,;:-")
    return cut + "…"


def page_description(doc, fallback):
    main = MAIN_RE.search(doc)
    paragraphs = PARAGRAPH_RE.findall(main.group(1) if main else "")
    text = next((clean_text(p) for p in paragraphs if len(clean_text(INLINE_CODE_RE.sub(" ", p))) >= 50), "")
    return shorten(text) if text else fallback


def json_ld():
    data = {
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "name": SITE_NAME,
                "url": SITE_URL,
                "inLanguage": ["en", "fr"],
            },
            {
                "@type": "SoftwareApplication",
                "name": SITE_NAME,
                "applicationCategory": "DeveloperApplication",
                "applicationSubCategory": "Data visualization library",
                "operatingSystem": "Windows, macOS, Linux",
                "url": SITE_URL,
                "image": SITE_URL + "docs/theme/images/logo_banner.png",
                "description": "Rust-native charting engine for Python, JavaScript/WebAssembly, C#, Java and C++: 60+ chart families, 3D charts, maps and live Pulse charts rendered to self-contained HTML.",
                "license": "https://opensource.org/licenses/MIT",
                "isAccessibleForFree": True,
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
                "codeRepository": "https://github.com/SeraWorkspace/Sera-workspace",
                "programmingLanguage": ["Rust", "Python", "JavaScript", "C#", "Java", "C++"],
                "downloadUrl": "https://pypi.org/project/seraplot/",
                "sameAs": [
                    "https://github.com/SeraWorkspace/Sera-workspace",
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
    return '<script type="application/ld+json">' + json.dumps(data, ensure_ascii=False) + "</script>"


def verification_tags():
    return "".join(
        f'<meta name="{name}" content="{html.escape(os.environ[var].strip())}">\n'
        for var, name in VERIFICATION_TAGS
        if os.environ.get(var, "").strip()
    )


def set_meta(doc, key, value):
    return META_RE[key].sub(lambda m: m.group(1) + html.escape(value, quote=True) + m.group(2), doc, count=1)


def head_extras(rel):
    if rel in NOINDEX_PAGES:
        return '<meta name="robots" content="noindex, follow">\n'
    extras = f'<link rel="canonical" href="{page_url(rel)}">\n'
    return extras + (json_ld() + "\n" + verification_tags() if rel in HOME_PAGES else "")


def rewrite(doc, rel, fallback):
    description = page_description(doc, fallback)
    for key in ("description", "og:description", "twitter:description"):
        doc = set_meta(doc, key, description)
    doc = set_meta(doc, "og:url", page_url(rel))
    return TITLE_RE.sub(lambda m: m.group(0) + "\n" + head_extras(rel), doc, count=1)


def indexable(rel, doc):
    return not rel.startswith(SKIP_DIRS) and rel not in NOINDEX_PAGES and not REFRESH_RE.search(doc)


def priority(rel):
    return next((p for prefix, p in SITEMAP_PRIORITY if rel.startswith(prefix)), "0.5")


def sitemap(pages):
    urls = sorted({page_url(rel): priority(rel) for rel in pages}.items())
    body = "".join(f"  <url><loc>{html.escape(u)}</loc><priority>{p}</priority></url>\n" for u, p in urls)
    return f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n{body}</urlset>\n'


def robots():
    return f"User-agent: *\nAllow: /\nDisallow: /Sera-workspace/print.html\n\nSitemap: {SITE_URL}sitemap.xml\n"


def main(out_dir):
    root = Path(out_dir)
    found = DESCRIPTION_VALUE_RE.search((root / "index.html").read_text(encoding="utf-8"))
    fallback = html.unescape(found.group(1)) if found else SITE_NAME
    pages = []
    for path in sorted(root.rglob("*.html")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith(SKIP_DIRS):
            continue
        doc = path.read_text(encoding="utf-8")
        if indexable(rel, doc):
            pages.append(rel)
        if "<title>" in doc and not ALREADY_DONE_RE.search(doc):
            path.write_text(rewrite(doc, rel, fallback), encoding="utf-8")
    (root / "sitemap.xml").write_text(sitemap(pages), encoding="utf-8")
    (root / "robots.txt").write_text(robots(), encoding="utf-8")
    print(f"SEO tags written, {len(pages)} pages in sitemap.xml")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "book/html")
