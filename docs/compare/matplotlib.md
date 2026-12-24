# SeraPlot vs Matplotlib

<div class="lang-en">

Matplotlib draws static figures: PNG, SVG or PDF images, the standard for papers and printed reports. SeraPlot draws interactive charts: an HTML file with tooltips, zoom and a legend you can click, that still exports to SVG or PNG when you need a picture. This page compares the two on the numbers measured by the [SeraPlot benchmark suite](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) (SeraPlot 2.8.9, Matplotlib 3.9.2, Python 3.11, Docker containers limited to 1, 2 or 3 CPUs).

## Side by side

| | SeraPlot | Matplotlib |
|---|---|---|
| Output | Interactive HTML, plus SVG and PNG export | Static PNG, SVG, PDF and more |
| One self-contained file (bar chart) | 0.19 ms, 34.9 KB HTML | 53.4 ms, 13.1 KB PNG |
| Median build time, fresh process | 39× faster overall | baseline |
| 500 builds in one process, 1,000-point line | 1.13 ms per chart | 65.4 ms per chart |
| 20 builds in one process, 1,000-bar chart | 0.62 ms per chart | 1,223 ms per chart |
| Import time (median) | 8 ms | 377 ms |
| Peak memory, cold run (median) | 28 MB | 70 MB |
| 3D charts and maps | Built in | 3D through `mplot3d`, maps through extra packages |

## Build speed by chart type

Median speed-up of SeraPlot over Matplotlib, one fresh Python process per chart, computed per size (10 to 1,000,000 points) and resource tier:

| Chart type | Median | Range |
|---|---:|---:|
| Bar | 134.9× | 70.5× to 605.1× |
| Pie | 70.8× | 38.9× to 186.7× |
| Histogram | 28.2× | 1.1× to 46.6× |
| Line | 27.7× | 0.6× to 53.2× |
| Scatter | 25.6× | 2.2× to 56.0× |
| Box plot | 22.8× | 0.3× to 50.3× |

Matplotlib is faster in 6 of the 96 measured cells, all at 1,000,000 points: box plots (SeraPlot at 0.35× to 0.40× of its speed) and line charts (0.62× to 0.71×). In the 500-build loop, Matplotlib did not finish the bar chart runs within the 90-second limit, which is why the bar figure above comes from a separate 20-build run.

## The same chart in both

<div class="sp-tabs" id="cmp-mpl">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('cmp-mpl','cmp-mpl-a',this)">SeraPlot</button>
<button class="sp-tb" onclick="spTab('cmp-mpl','cmp-mpl-b',this)">Matplotlib</button>
</div>
<div id="cmp-mpl-a" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
labels = ["Q1", "Q2", "Q3", "Q4"]
values = [24, 38, 17, 42]
chart = sp.bar("Revenue by quarter", labels=labels, values=values)
chart.save("chart.html")
chart.export_svg("chart.svg")</code></pre></div>
<div id="cmp-mpl-b" class="sp-tc"><pre><code class="language-python">import matplotlib.pyplot as plt
labels = ["Q1", "Q2", "Q3", "Q4"]
values = [24, 38, 17, 42]
fig, ax = plt.subplots()
ax.bar(labels, values)
ax.set_title("Revenue by quarter")
fig.savefig("chart.svg")</code></pre></div>
</div>

## When to choose which

**SeraPlot fits well when** readers open charts in a browser, a notebook or an email and should be able to hover and zoom, when you generate many charts per process, or when the same chart is needed from C#, Java, C++ or JavaScript.

**Matplotlib fits well when** you need print-quality static figures for papers (LaTeX text, PDF and EPS output), fine control over every element of a figure, the wide ecosystem built on it (seaborn, pandas plotting and many scientific packages), or very large line and box plots, where it is faster at 1,000,000 points.

## Sources

Every figure above comes from the raw CSV files in [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results), including `warm_supplementary_bar_pie.csv` for the 20-build bar run. The [methodology](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) shows how to reproduce them. See also [Why SeraPlot](why-seraplot.md) and [SeraPlot vs Plotly](plotly.md).

</div>

<div class="lang-fr" style="display:none">

Matplotlib dessine des figures statiques : des images PNG, SVG ou PDF, la référence pour les articles et les rapports imprimés. SeraPlot dessine des graphiques interactifs : un fichier HTML avec info-bulles, zoom et légende cliquable, qui s'exporte toujours en SVG ou PNG quand il faut une image. Cette page compare les deux sur les chiffres mesurés par la [suite de benchmarks SeraPlot](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) (SeraPlot 2.8.9, Matplotlib 3.9.2, Python 3.11, conteneurs Docker limités à 1, 2 ou 3 CPU).

## Côte à côte

| | SeraPlot | Matplotlib |
|---|---|---|
| Sortie | HTML interactif, plus export SVG et PNG | PNG, SVG, PDF statiques et autres |
| Un fichier autonome (barres) | 0,19 ms, 34,9 Ko HTML | 53,4 ms, 13,1 Ko PNG |
| Temps de construction médian, nouveau processus | 39× plus rapide au global | référence |
| 500 constructions dans un processus, courbe de 1 000 points | 1,13 ms par graphique | 65,4 ms par graphique |
| 20 constructions dans un processus, 1 000 barres | 0,62 ms par graphique | 1 223 ms par graphique |
| Temps d'import (médiane) | 8 ms | 377 ms |
| Pic de mémoire à froid (médiane) | 28 Mo | 70 Mo |
| Graphiques 3D et cartes | Intégrés | 3D via `mplot3d`, cartes via des paquets supplémentaires |

## Vitesse de construction par type de graphique

Accélération médiane de SeraPlot face à Matplotlib, un nouveau processus Python par graphique, calculée par taille (10 à 1 000 000 de points) et niveau de ressources :

| Type | Médiane | Plage |
|---|---:|---:|
| Barres | 134,9× | 70,5× à 605,1× |
| Camembert | 70,8× | 38,9× à 186,7× |
| Histogramme | 28,2× | 1,1× à 46,6× |
| Courbe | 27,7× | 0,6× à 53,2× |
| Nuage de points | 25,6× | 2,2× à 56,0× |
| Boîte à moustaches | 22,8× | 0,3× à 50,3× |

Matplotlib est plus rapide dans 6 des 96 cellules mesurées, toutes à 1 000 000 de points : les boîtes à moustaches (SeraPlot à 0,35× à 0,40× de sa vitesse) et les courbes (0,62× à 0,71×). Dans la boucle de 500 constructions, Matplotlib n'a pas terminé les graphiques en barres dans la limite de 90 secondes : le chiffre des barres ci-dessus vient donc d'un essai séparé de 20 constructions.

## Le même graphique avec les deux

<div class="sp-tabs" id="cmp-mpl-fr">
<div class="sp-tab-btns">
<button class="sp-tb sp-act" onclick="spTab('cmp-mpl-fr','cmp-mpl-fr-a',this)">SeraPlot</button>
<button class="sp-tb" onclick="spTab('cmp-mpl-fr','cmp-mpl-fr-b',this)">Matplotlib</button>
</div>
<div id="cmp-mpl-fr-a" class="sp-tc sp-on"><pre><code class="language-python">import seraplot as sp
labels = ["T1", "T2", "T3", "T4"]
values = [24, 38, 17, 42]
chart = sp.bar("Chiffre d'affaires par trimestre", labels=labels, values=values)
chart.save("chart.html")
chart.export_svg("chart.svg")</code></pre></div>
<div id="cmp-mpl-fr-b" class="sp-tc"><pre><code class="language-python">import matplotlib.pyplot as plt
labels = ["T1", "T2", "T3", "T4"]
values = [24, 38, 17, 42]
fig, ax = plt.subplots()
ax.bar(labels, values)
ax.set_title("Chiffre d'affaires par trimestre")
fig.savefig("chart.svg")</code></pre></div>
</div>

## Lequel choisir

**SeraPlot convient bien quand** les lecteurs ouvrent les graphiques dans un navigateur, un notebook ou un e-mail et doivent pouvoir survoler et zoomer, quand vous générez beaucoup de graphiques par processus, ou quand le même graphique est nécessaire en C#, Java, C++ ou JavaScript.

**Matplotlib convient bien quand** il vous faut des figures statiques de qualité impression pour des articles (texte LaTeX, sortie PDF et EPS), un contrôle fin de chaque élément d'une figure, le vaste écosystème construit dessus (seaborn, les graphiques pandas et de nombreux paquets scientifiques), ou de très grandes courbes et boîtes à moustaches, où il est plus rapide à 1 000 000 de points.

## Sources

Chaque chiffre ci-dessus vient des fichiers CSV bruts de [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results), dont `warm_supplementary_bar_pie.csv` pour l'essai de 20 constructions. La [méthodologie](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) explique comment les reproduire. Voir aussi [Pourquoi SeraPlot](why-seraplot.md) et [SeraPlot ou Plotly](plotly.md).

</div>

<script>
function spTab(g,id,btn){var r=document.getElementById(g);r.querySelectorAll('.sp-tc').forEach(function(e){e.classList.remove('sp-on')});r.querySelectorAll('.sp-tb').forEach(function(b){b.classList.remove('sp-act')});document.getElementById(id).classList.add('sp-on');btn.classList.add('sp-act')}
</script>
