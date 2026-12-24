# SeraPlot vs Plotly

<div class="lang-en">

Plotly and SeraPlot both produce interactive charts that open in a browser. Plotly draws them with plotly.js, a JavaScript library that the HTML file embeds or loads from a CDN. SeraPlot draws them in Rust and writes the finished SVG or canvas chart, with a small inline script for tooltips and zoom. This page compares the two on the numbers measured by the [SeraPlot benchmark suite](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) (SeraPlot 2.8.9, Plotly 5.24.1, Python 3.11, Docker containers limited to 1, 2 or 3 CPUs).

## Side by side

| | SeraPlot | Plotly |
|---|---|---|
| Rendering | Rust, chart written as SVG or canvas | plotly.js in the browser |
| Self-contained HTML file (bar chart) | 34.9 KB | 4,460 KB with `include_plotlyjs=True` |
| Time to write one self-contained file | 0.19 ms | 38.2 ms |
| Median build time, fresh process | 11× faster overall | baseline |
| 500 builds in one process, 1,000-point line | 1.13 ms per chart | 27.4 ms per chart |
| 100,000-point scatter in Chromium | 554 ms load, 1.85 MB heap | 953 ms load, 25.6 MB heap |
| Import time (median) | 8 ms | 3 ms |
| Languages | Python, JavaScript, C#, Java, C++ | Python, JavaScript, R, Julia and others |

## Build speed by chart type

Median speed-up of SeraPlot over Plotly, one fresh Python process per chart, computed per size (10 to 1,000,000 points) and resource tier:

| Chart type | Median | Range |
|---|---:|---:|
| Bar | 15.8× | 2.9× to 28.5× |
| Pie | 13.3× | 1.1× to 20.4× |
| Line | 9.3× | 2.1× to 18.6× |
| Scatter | 8.8× | 1.9× to 16.6× |
| Histogram | 8.7× | 1.2× to 15.2× |
| Box plot | 7.9× | 0.8× to 15.3× |

Plotly is faster in 3 of the 102 measured cells: box plots at 1,000,000 points, where SeraPlot runs at 0.80× to 0.93× of Plotly's speed.

## The same chart in both

<div class="sp-tabs" id="cmp-plotly">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('cmp-plotly','cmp-plotly-a',this)">SeraPlot</button>
<button class="sp-tb" onclick="spTab('cmp-plotly','cmp-plotly-b',this)">Plotly</button>
</div>
<div id="cmp-plotly-a" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
labels = ["Q1", "Q2", "Q3", "Q4"]
values = [24, 38, 17, 42]
sp.bar("Revenue by quarter", labels=labels, values=values).save("chart.html")</code></pre></div>
<div id="cmp-plotly-b" class="sp-tc"><pre><code class="language-python">import plotly.express as px
labels = ["Q1", "Q2", "Q3", "Q4"]
values = [24, 38, 17, 42]
fig = px.bar(x=labels, y=values, title="Revenue by quarter")
fig.write_html("chart.html", include_plotlyjs=True)</code></pre></div>
</div>

## When to choose which

**SeraPlot fits well when** you generate many charts (reports, batch jobs, dashboards that rebuild often), when files must stay small or open offline, when the same charts are needed from C#, Java, C++ or JavaScript, or when you want 3D charts and maps from one call without extra dependencies.

**Plotly fits well when** you build a Dash application, rely on Plotly's large community and long track record, need a chart type or layout feature SeraPlot does not have yet, or already have a code base and team built around plotly.js.

## Sources

Every figure above comes from the raw CSV files in [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results) and [`tools/benchmarks/interactive/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive/results). The [methodology](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) shows how to reproduce them. See also [Why SeraPlot](why-seraplot.md) and [SeraPlot vs Matplotlib](matplotlib.md).

</div>

<div class="lang-fr" style="display:none">

Plotly et SeraPlot produisent tous deux des graphiques interactifs qui s'ouvrent dans un navigateur. Plotly les dessine avec plotly.js, une bibliothèque JavaScript que le fichier HTML embarque ou charge depuis un CDN. SeraPlot les dessine en Rust et écrit le graphique SVG ou canvas terminé, avec un petit script intégré pour les info-bulles et le zoom. Cette page compare les deux sur les chiffres mesurés par la [suite de benchmarks SeraPlot](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) (SeraPlot 2.8.9, Plotly 5.24.1, Python 3.11, conteneurs Docker limités à 1, 2 ou 3 CPU).

## Côte à côte

| | SeraPlot | Plotly |
|---|---|---|
| Rendu | Rust, graphique écrit en SVG ou canvas | plotly.js dans le navigateur |
| Fichier HTML autonome (barres) | 34,9 Ko | 4 460 Ko avec `include_plotlyjs=True` |
| Temps pour écrire un fichier autonome | 0,19 ms | 38,2 ms |
| Temps de construction médian, nouveau processus | 11× plus rapide au global | référence |
| 500 constructions dans un processus, courbe de 1 000 points | 1,13 ms par graphique | 27,4 ms par graphique |
| Nuage de 100 000 points dans Chromium | 554 ms de chargement, 1,85 Mo de tas | 953 ms de chargement, 25,6 Mo de tas |
| Temps d'import (médiane) | 8 ms | 3 ms |
| Langages | Python, JavaScript, C#, Java, C++ | Python, JavaScript, R, Julia et d'autres |

## Vitesse de construction par type de graphique

Accélération médiane de SeraPlot face à Plotly, un nouveau processus Python par graphique, calculée par taille (10 à 1 000 000 de points) et niveau de ressources :

| Type | Médiane | Plage |
|---|---:|---:|
| Barres | 15,8× | 2,9× à 28,5× |
| Camembert | 13,3× | 1,1× à 20,4× |
| Courbe | 9,3× | 2,1× à 18,6× |
| Nuage de points | 8,8× | 1,9× à 16,6× |
| Histogramme | 8,7× | 1,2× à 15,2× |
| Boîte à moustaches | 7,9× | 0,8× à 15,3× |

Plotly est plus rapide dans 3 des 102 cellules mesurées : les boîtes à moustaches à 1 000 000 de points, où SeraPlot tourne à 0,80× à 0,93× de la vitesse de Plotly.

## Le même graphique avec les deux

<div class="sp-tabs" id="cmp-plotly-fr">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('cmp-plotly-fr','cmp-plotly-fr-a',this)">SeraPlot</button>
<button class="sp-tb" onclick="spTab('cmp-plotly-fr','cmp-plotly-fr-b',this)">Plotly</button>
</div>
<div id="cmp-plotly-fr-a" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
labels = ["T1", "T2", "T3", "T4"]
values = [24, 38, 17, 42]
sp.bar("Chiffre d'affaires par trimestre", labels=labels, values=values).save("chart.html")</code></pre></div>
<div id="cmp-plotly-fr-b" class="sp-tc"><pre><code class="language-python">import plotly.express as px
labels = ["T1", "T2", "T3", "T4"]
values = [24, 38, 17, 42]
fig = px.bar(x=labels, y=values, title="Chiffre d'affaires par trimestre")
fig.write_html("chart.html", include_plotlyjs=True)</code></pre></div>
</div>

## Lequel choisir

**SeraPlot convient bien quand** vous générez beaucoup de graphiques (rapports, traitements par lots, tableaux de bord souvent reconstruits), quand les fichiers doivent rester légers ou s'ouvrir hors ligne, quand les mêmes graphiques sont nécessaires en C#, Java, C++ ou JavaScript, ou quand vous voulez des graphiques 3D et des cartes en un appel, sans dépendance supplémentaire.

**Plotly convient bien quand** vous construisez une application Dash, comptez sur sa grande communauté et son long historique, avez besoin d'un type de graphique ou d'une option de mise en page que SeraPlot n'a pas encore, ou avez déjà une base de code et une équipe organisées autour de plotly.js.

## Sources

Chaque chiffre ci-dessus vient des fichiers CSV bruts de [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results) et [`tools/benchmarks/interactive/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive/results). La [méthodologie](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) explique comment les reproduire. Voir aussi [Pourquoi SeraPlot](why-seraplot.md) et [SeraPlot ou Matplotlib](matplotlib.md).

</div>

<script>
function spTab(g,id,btn){var r=document.getElementById(g);r.querySelectorAll('.sp-tc').forEach(function(e){e.classList.remove('sp-on')});r.querySelectorAll('.sp-tb').forEach(function(b){b.classList.remove('sp-act')});document.getElementById(id).classList.add('sp-on');btn.classList.add('sp-act')}
</script>
