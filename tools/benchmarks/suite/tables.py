from __future__ import annotations

from collections.abc import Callable, Iterable, Iterator
from dataclasses import dataclass

LABELS = {
    "seraplot": "SeraPlot",
    "plotly": "Plotly",
    "matplotlib": "Matplotlib",
    "altair": "Altair",
    "bokeh": "Bokeh",
}

CHARTS = {
    "bar": {"en": "Bar", "fr": "Barres"},
    "pie": {"en": "Pie", "fr": "Camembert"},
    "histogram": {"en": "Histogram", "fr": "Histogramme"},
    "line": {"en": "Line", "fr": "Courbe"},
    "jagged": {"en": "Jagged line", "fr": "Courbe en dents de scie"},
    "scatter": {"en": "Scatter", "fr": "Nuage de points"},
}

WORDS = {
    "chart": {"en": "Chart", "fr": "Graphique"},
    "items": {"en": "Items", "fr": "Éléments"},
    "size": {"en": "File size", "fr": "Taille du fichier"},
    "import": {"en": "Import time", "fr": "Temps d'import"},
    "library": {"en": "Library", "fr": "Bibliothèque"},
    "stage": {"en": "Stage", "fr": "Étape"},
    "drawn": {"en": "marks on the page", "fr": "éléments affichés"},
    "settled": {"en": "entry animation finished", "fr": "animation d'entrée terminée"},
    "html": {"en": "HTML text in memory", "fr": "texte HTML en mémoire"},
    "png": {"en": "as PNG", "fr": "en PNG"},
    "decode": {"en": "Reading the input", "fr": "Lecture des données"},
    "engine": {"en": "Whole engine call", "fr": "Appel complet du moteur"},
    "page": {"en": "of which page assembly", "fr": "dont assemblage de la page"},
    "none": {"en": "not available", "fr": "indisponible"},
    "canvas": {"en": "drawn on a canvas", "fr": "dessiné sur un canvas"},
    "never": {
        "en": "None in this run.",
        "fr": "Aucun dans cette mesure.",
    },
    "comparison": {"en": "Comparison", "fr": "Comparaison"},
    "slower": {"en": "Faster than SeraPlot", "fr": "Plus rapides que SeraPlot"},
    "tied": {"en": "Tied with SeraPlot", "fr": "À égalité avec SeraPlot"},
    "machine": {
        "en": (
            "Measured on {date} at commit `{commit}`, {processor}, {cores} logical cores, "
            "{memory}{system}, Python {python} ({host}). Each value is the median of up to "
            "{runs} runs in {rounds} separate processes, after {warmup} warm-up runs per "
            "process, with the middle half of the runs in brackets. Browser and import times "
            "come from {repeat} runs in one pass. A `*` marks a value whose middle half is "
            "wider than 25% of the median."
        ),
        "fr": (
            "Mesuré le {date} au commit `{commit}`, {processor}, {cores} cœurs logiques, "
            "{memory}{system}, Python {python} ({host}). Chaque valeur est la médiane de "
            "{runs} mesures au plus dans {rounds} processus séparés, après {warmup} mesures "
            "de chauffe par processus, avec la moitié centrale des mesures entre "
            "parenthèses. Les temps du navigateur et d'import viennent de {repeat} mesures "
            "en une seule passe. Un `*` signale une moitié centrale plus large que 25 % de la "
            "médiane."
        ),
    },
}

HOSTS = {
    "GitHub-hosted runner": {"en": "GitHub-hosted runner", "fr": "machine hébergée par GitHub"},
    "local": {"en": "local machine", "fr": "machine locale"},
}

Block = Callable[["Report"], str]

BLOCKS: dict[str, Block] = {}


def block(build: Block) -> Block:
    BLOCKS[build.__name__] = build

    return build


def number(value: float) -> str:
    digits = 3 if value < 1 else 1 if value < 100 else 0

    return f"{value:,.{digits}f}"


def cell(summary: dict | None) -> str:
    if summary is None:
        return "–"

    low, high = number(summary["low"]), number(summary["high"])
    mark = "\\*" if summary["noisy"] else ""

    return f"{number(summary['median'])}{mark} ({low} to {high})"


def weight(size: int) -> str:
    return f"{size / 1024:,.0f} KB"


def table(head: Iterable[str], rows: Iterable[Iterable[str]], left: int = 1) -> str:
    head = tuple(head)
    rule = ("---" if i < left else "---:" for i in range(len(head)))
    lines = (head, tuple(rule), *rows)

    return "\n".join(f"| {' | '.join(line)} |" for line in lines)


@dataclass(frozen=True)
class Report:
    results: dict
    language: str

    def word(self, name: str) -> str:
        return WORDS[name][self.language]

    def cell(self, summary: dict | None) -> str:
        text = cell(summary)

        return text.replace(" to ", " à ") if self.language == "fr" else text

    def workloads(self) -> tuple[tuple[str, int], ...]:
        rows = self.results["html"] + self.results["png"]

        return tuple(dict.fromkeys((row["chart"], row["size"]) for row in rows))

    def called(self) -> Iterator[tuple[str, int]]:
        found = self.results["languages"].values()

        for chart, size in self.workloads():
            if any(f"{chart}-{size}" in stages for stages in found):
                yield chart, size

    def lead(self, chart: str, size: int) -> tuple[str, str]:
        return CHARTS[chart][self.language], f"{size:,}"

    def find(self, stage: str, library: str, chart: str, size: int) -> dict | None:
        wanted = (library, chart, size)

        return next(
            (
                row
                for row in self.results[stage]
                if (row["library"], row["chart"], row["size"]) == wanted
            ),
            None,
        )

    def libraries(self, stage: str) -> tuple[str, ...]:
        present = {row["library"] for row in self.results[stage]}

        return tuple(name for name in LABELS if name in present)

    def grid(self, names: Iterable[str], value: Callable[[str, str, int], str]) -> str:
        names = tuple(names)
        head = (self.word("chart"), self.word("items"), *(LABELS[name] for name in names))

        rows = (
            (*self.lead(chart, size), *(value(name, chart, size) for name in names))
            for chart, size in self.workloads()
        )

        return table(head, rows)

    def moment(self, name: str, library: str, chart: str, size: int) -> dict | None:
        runs = self.results["paint"].get("runs", {})

        return runs.get(f"{library}-{chart}-{size}", {}).get(name)

    def on_screen(self, moment: str, library: str, chart: str, size: int) -> dict | None:
        page = self.find("html", library, chart, size)
        shown = self.moment(moment, library, chart, size)

        if page is None or shown is None:
            return None

        parts = (page["total"], shown)
        bounds = {key: sum(part[key] for part in parts) for key in ("median", "low", "high")}

        return {**bounds, "noisy": any(part["noisy"] for part in parts)}

    def drawn(self, *where) -> dict | None:
        return self.on_screen("drawn", *where)

    def settled(self, *where) -> dict | None:
        return self.on_screen("settled", *where)

    def written(self, library: str, chart: str, size: int) -> dict | None:
        row = self.find("html", library, chart, size)

        return row and row["total"]

    def image(self, library: str, chart: str, size: int) -> dict | None:
        row = self.find("png", library, chart, size)

        return row and row["total"]


def spread(summary: dict) -> tuple[float, float]:
    return summary["low"], summary["high"]


def browser_version(results: dict) -> dict:
    painted = results.get("paint") or {}

    return {name: painted[name] for name in ("chromium",) if name in painted}


@block
def machine(report: Report) -> str:
    meta = report.results["meta"]
    host = meta["machine"]
    protocol = meta["protocol"]
    memory = f"{host['memory_gb']:g} GB, " if host["memory_gb"] else ""

    facts = report.word("machine").format(
        date=meta["date"],
        commit=meta["commit"][:8],
        processor=host["processor"],
        cores=host["cores"],
        memory=memory,
        system=host["system"],
        python=host["python"],
        host=HOSTS[host["host"]][report.language],
        repeat=protocol["repeat"],
        runs=protocol["repeat"] * protocol["rounds"],
        rounds=protocol["rounds"],
        warmup=protocol["warmup"],
    )

    installed = meta["versions"] | browser_version(report.results)
    versions = ", ".join(f"{name} {version}" for name, version in installed.items())

    return f"{facts}\n\nVersions: {versions}."


@block
def html(report: Report) -> str:
    def value(name: str, chart: str, size: int) -> str:
        row = report.find("html", name, chart, size)

        return report.cell(row and row["total"])

    return report.grid(report.libraries("html"), value)


@block
def size(report: Report) -> str:
    def value(name: str, chart: str, size: int) -> str:
        row = report.find("html", name, chart, size)

        return weight(row["bytes"]) if row else "–"

    return report.grid(report.libraries("html"), value)


@block
def drawn(report: Report) -> str:
    return report.grid(
        report.libraries("html"),
        lambda *where: report.cell(report.drawn(*where)),
    )


@block
def settled(report: Report) -> str:
    return report.grid(
        report.libraries("html"),
        lambda *where: report.cell(report.settled(*where)),
    )


@block
def png(report: Report) -> str:
    def value(*where) -> str:
        found = report.image(*where)

        return report.cell(found) if found else report.word("none")

    return report.grid(report.libraries("png"), value)


@block
def imports(report: Report) -> str:
    found = report.results["import"]

    return table(
        (report.word("library"), report.word("import")),
        ((LABELS[name], report.cell(found[name])) for name in LABELS if name in found),
    )


@block
def engine(report: Report) -> str:
    found = report.results["languages"].get("Rust", {})
    stages = ("decode", "engine", "page")

    def row(chart: str, size: int) -> tuple[str, ...]:
        stage = found.get(f"{chart}-{size}", {})
        cells = [report.cell(stage.get(name)) for name in stages]

        if stage and "page" not in stage:
            cells[-1] = report.word("canvas")

        return (*report.lead(chart, size), *cells)

    return table(
        (report.word("chart"), report.word("items"), *map(report.word, stages)),
        (row(*workload) for workload in report.called()),
    )


@block
def languages(report: Report) -> str:
    found = report.results["languages"]
    names = tuple(found)

    def value(name: str, key: str) -> str:
        stages = found[name].get(key, {})

        return report.cell(stages.get("engine") or stages.get("call"))

    return table(
        (report.word("chart"), report.word("items"), *names),
        (
            (*report.lead(chart, size), *(value(name, f"{chart}-{size}") for name in names))
            for chart, size in report.called()
        ),
    )


COMPARISONS = (
    ("html", "html", Report.written),
    ("drawn", "html", Report.drawn),
    ("settled", "html", Report.settled),
    ("png", "png", Report.image),
)


def judge(ours: dict | None, theirs: dict) -> str | None:
    if ours is None:
        return "slower"

    our_low, our_high = spread(ours)
    their_low, their_high = spread(theirs)

    if their_low <= our_high and our_low <= their_high:
        return "tied"

    return "slower" if theirs["median"] < ours["median"] else None


def named(rivals: Iterable[tuple[str, dict]]) -> str:
    return ", ".join(f"{LABELS[name]} {number(found['median'])}" for name, found in rivals)


def verdicts(report: Report) -> Iterator[tuple[str, ...]]:
    for where, stage, measure in COMPARISONS:
        rivals = [name for name in report.libraries(stage) if name != "seraplot"]

        for chart, size in report.workloads():
            ours = measure(report, "seraplot", chart, size)
            sides: dict[str | None, list] = {"slower": [], "tied": [], None: []}

            for name in rivals:
                theirs = measure(report, name, chart, size)

                if theirs:
                    sides[judge(ours, theirs)].append((name, theirs))

            if sides["slower"] or sides["tied"]:
                yield (
                    report.word(where),
                    *report.lead(chart, size),
                    number(ours["median"]) if ours else report.word("none"),
                    named(sides["slower"]) or "–",
                    named(sides["tied"]) or "–",
                )


@block
def losses(report: Report) -> str:
    rows = tuple(verdicts(report))

    if not rows:
        return report.word("never")

    head = map(report.word, ("comparison", "chart", "items"))
    sides = map(report.word, ("slower", "tied"))

    return table((*head, "SeraPlot", *sides), rows, left=2)
