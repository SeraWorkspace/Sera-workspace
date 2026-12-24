# SeraPlot vs Altair and Bokeh

<div class="lang-en">

Altair, Bokeh and SeraPlot all produce interactive charts for the browser, but they split the work differently between Python and JavaScript. This page describes those differences. It has no speed figures: the [SeraPlot benchmark suite](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) measures Plotly and Matplotlib only, and numbers for Altair and Bokeh will be added here once they are measured the same way.

## How each one draws a chart

| | SeraPlot | Altair | Bokeh |
|---|---|---|---|
| What your code produces | A finished chart: SVG or canvas drawn by a Rust engine, plus a small inline script | A Vega-Lite JSON specification | A document of models for the BokehJS library |
| Who draws it | The Rust engine, before the file is written | The Vega and Vega-Lite JavaScript libraries, in the browser | BokehJS, in the browser |
| Style of API | One function per chart family, with a `variant` keyword | Declarative grammar of graphics: marks, encodings, transforms | Figures and glyphs, plus layouts and widgets |
| Interactive apps | [sp.App](../canvas/webapp.md) for small local dashboards, [Sera Pulse](../seraplot/pulse.md) for live charts | Selections and parameters inside the chart | Bokeh server for full applications |
| Languages | Python, JavaScript, C#, Java, C++ | Python | Python |

## What this means in practice

- **One file, nothing to load.** A SeraPlot HTML file does not reference any external script, so it opens offline and stays the same size whatever the chart family. The Altair and Bokeh documentation describe how to embed or link their JavaScript libraries when you save a chart; check them for the option that fits your case.
- **Same chart outside Python.** SeraPlot exposes the same chart families, variants and options from JavaScript (through WebAssembly), C#, Java and C++, because they all call the same Rust core.
- **Grammar or catalog.** Altair builds a chart from a grammar (a mark, encodings, transforms), which is very flexible for exploratory statistics. SeraPlot ships a catalog of ready chart families, including 3D charts and 193 map region sets, where one call gives a finished chart.

## Help measure it

Adding Altair and Bokeh to the benchmark suite is open to contributors: each worker in [`tools/benchmarks`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) has one `run_<library>()` function per library, so a new library needs one function per worker and one line in the Dockerfile. Say hello in [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions) or open an [issue](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose).

See also [Why SeraPlot](why-seraplot.md), [SeraPlot vs Plotly](plotly.md) and [SeraPlot vs Matplotlib](matplotlib.md).

</div>

<div class="lang-fr" style="display:none">

Altair, Bokeh et SeraPlot produisent tous des graphiques interactifs pour le navigateur, mais ils répartissent différemment le travail entre Python et JavaScript. Cette page décrit ces différences. Elle ne donne pas de chiffres de vitesse : la [suite de benchmarks SeraPlot](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) mesure seulement Plotly et Matplotlib, et les chiffres d'Altair et de Bokeh seront ajoutés ici une fois mesurés de la même façon.

## Comment chacun dessine un graphique

| | SeraPlot | Altair | Bokeh |
|---|---|---|---|
| Ce que votre code produit | Un graphique terminé : SVG ou canvas dessiné par un moteur Rust, plus un petit script intégré | Une spécification JSON Vega-Lite | Un document de modèles pour la bibliothèque BokehJS |
| Qui le dessine | Le moteur Rust, avant l'écriture du fichier | Les bibliothèques JavaScript Vega et Vega-Lite, dans le navigateur | BokehJS, dans le navigateur |
| Style d'API | Une fonction par famille de graphiques, avec un mot-clé `variant` | Grammaire déclarative des graphiques : marques, encodages, transformations | Figures et glyphes, plus mises en page et widgets |
| Applications interactives | [sp.App](../canvas/webapp.md) pour de petits tableaux de bord locaux, [Sera Pulse](../seraplot/pulse.md) pour les graphiques en direct | Sélections et paramètres dans le graphique | Serveur Bokeh pour des applications complètes |
| Langages | Python, JavaScript, C#, Java, C++ | Python | Python |

## Ce que cela change en pratique

- **Un fichier, rien à charger.** Un fichier HTML SeraPlot ne référence aucun script externe : il s'ouvre hors ligne et garde la même taille quelle que soit la famille de graphique. Les documentations d'Altair et de Bokeh expliquent comment intégrer ou lier leurs bibliothèques JavaScript à l'enregistrement ; consultez-les pour l'option adaptée à votre cas.
- **Le même graphique hors de Python.** SeraPlot expose les mêmes familles, variantes et options depuis JavaScript (via WebAssembly), C#, Java et C++, car tous appellent le même cœur Rust.
- **Grammaire ou catalogue.** Altair construit un graphique à partir d'une grammaire (une marque, des encodages, des transformations), très souple pour les statistiques exploratoires. SeraPlot fournit un catalogue de familles prêtes à l'emploi, dont des graphiques 3D et 193 jeux de régions cartographiques, où un appel donne un graphique terminé.

## Aidez à mesurer

Ajouter Altair et Bokeh à la suite de benchmarks est ouvert aux contributions : chaque worker de [`tools/benchmarks`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) a une fonction `run_<bibliothèque>()` par bibliothèque : une nouvelle bibliothèque demande une fonction par worker et une ligne dans le Dockerfile. Passez dire bonjour dans les [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions) ou ouvrez une [issue](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose).

Voir aussi [Pourquoi SeraPlot](why-seraplot.md), [SeraPlot ou Plotly](plotly.md) et [SeraPlot ou Matplotlib](matplotlib.md).

</div>
