# Why SeraPlot

<div class="lang-en">

SeraPlot is a charting engine written in Rust. You call it from Python, JavaScript, C#, Java or C++ and it returns a finished chart: one HTML file that holds the SVG or canvas drawing and the small script that makes it interactive. This page lists what that design gives you, with the numbers behind each point and where they come from.

## At a glance

| | SeraPlot |
|---|---|
| **Languages** | Python ([PyPI](https://pypi.org/project/seraplot/)), JavaScript and TypeScript through WebAssembly ([npm](https://www.npmjs.com/package/seraplot)), C# ([NuGet](https://www.nuget.org/packages/SeraPlot)), Java ([Maven Central](https://central.sonatype.com/artifact/io.github.feur25/seraplot)), [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp) |
| **Chart types** | [47 2D chart families](../charts/2d/index.md), [55 3D charts](../charts/3d/index.md) and [7 map types](../charts/map/index.md), most with several variants |
| **Output** | Self-contained HTML with no CDN and no server, SVG export, PNG export through `cairosvg` |
| **Maps** | 193 built-in region sets, from world countries down to states and provinces |
| **Live data** | [Sera Pulse](../seraplot/pulse.md) pushes new points into a chart that is already on screen |
| **Notebooks** | Charts display inline in Jupyter ([Auto Display](../config/auto-display.md)) |
| **License** | MIT, free for any use |

## Fast to build, in a fresh process or a long-running one

The [benchmark suite](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) runs SeraPlot 2.8.9, Plotly 5.24.1 and Matplotlib 3.9.2 on Python 3.11, inside Docker containers limited to 1, 2 or 3 CPUs. It covers six chart types (bar, line, scatter, histogram, pie, box plot) from 10 to 1,000,000 points.

- **One fresh Python process per chart** (import, data, build and render all timed): the median SeraPlot speed-up is **11× against Plotly** and **39× against Matplotlib**, computed per chart type, size and resource tier. By chart type, the medians go from 7.9× (box plot) to 15.8× (bar) against Plotly, and from 22.8× (box plot) to 134.9× (bar) against Matplotlib.
- **One process building 500 charts in a row**, the way a dashboard or a report job does: a 1,000-point line chart takes 1.13 ms with SeraPlot, 27.4 ms with Plotly and 65.4 ms with Matplotlib.
- **Memory**: the median peak memory of a cold run is 28 MB for SeraPlot, 62 MB for Plotly and 70 MB for Matplotlib.

## Small files that work offline

The delivery benchmark writes 1,000 real, self-contained chart files to disk per trial (a bar chart, Plotly with `include_plotlyjs=True` so nothing is loaded from a CDN):

| | Time per file | File size | Interactive |
|---|---:|---:|:---:|
| SeraPlot | **0.19 ms** | **34.9 KB** HTML | yes |
| Plotly | 38.2 ms | 4,460 KB HTML | yes |
| Matplotlib | 53.4 ms | 13.1 KB PNG | no |

A SeraPlot file links to nothing outside itself, so it opens from disk, from an email attachment or on a machine with no network.

## Light in the browser

On a 100,000-point scatter chart opened in a real Chromium window (median of 30 runs), the SeraPlot page loads in 554 ms against 953 ms for Plotly's WebGL scatter, uses 1.85 MB of JavaScript heap against 25.6 MB, and pans in 217 ms against 433 ms. Zooming is a tie (176 ms against 181 ms). Details are in [`tools/benchmarks/interactive`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive).

## One engine, every language

The same Rust core is compiled into the Python extension, the WebAssembly package for npm and the native libraries used by C#, Java and C++. A chart has the same variants, options and look in every language, and every chart page of this site shows its example in Python, JavaScript, C# and C++ (use the language menu at the top).

## Where SeraPlot is not the fastest

- At 1,000,000 points, Plotly builds box plots faster (SeraPlot runs at 0.80× to 0.93× of its speed), and Matplotlib draws box plots and line charts faster (0.35× to 0.71×).
- Plotly's import is quicker: 3 ms median against 8 ms for SeraPlot (Matplotlib: 377 ms).
- A Matplotlib PNG is smaller than a SeraPlot HTML file (13.1 KB against 34.9 KB). The HTML file carries the tooltips, zoom, legend and accessibility script; the PNG is a picture.

## How the numbers were measured

Every number on this page comes from the raw CSV files in [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results): 10,548 cold trials, 1,620 warm-loop runs of 500 builds each and 90 delivery trials, with the environment of each run recorded next to it. The [methodology](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) explains how to run the suite on your own machine.

## Next steps

- [Install SeraPlot](../getting-started/installation.md)
- [Browse every chart type](../showcase.md)
- Compare in detail: [SeraPlot vs Plotly](plotly.md) · [SeraPlot vs Matplotlib](matplotlib.md) · [SeraPlot vs Altair and Bokeh](altair-bokeh.md)

</div>

<div class="lang-fr" style="display:none">

SeraPlot est un moteur de graphiques écrit en Rust. Vous l'appelez depuis Python, JavaScript, C#, Java ou C++ et il renvoie un graphique terminé : un fichier HTML qui contient le dessin SVG ou canvas et le petit script qui le rend interactif. Cette page liste ce que cette conception vous apporte, avec les chiffres derrière chaque point et leur source.

## En bref

| | SeraPlot |
|---|---|
| **Langages** | Python ([PyPI](https://pypi.org/project/seraplot/)), JavaScript et TypeScript via WebAssembly ([npm](https://www.npmjs.com/package/seraplot)), C# ([NuGet](https://www.nuget.org/packages/SeraPlot)), Java ([Maven Central](https://central.sonatype.com/artifact/io.github.feur25/seraplot)), [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp) |
| **Types de graphiques** | [47 familles 2D](../charts/2d/index.md), [55 graphiques 3D](../charts/3d/index.md) et [7 types de cartes](../charts/map/index.md), la plupart avec plusieurs variantes |
| **Sortie** | HTML autonome sans CDN ni serveur, export SVG, export PNG via `cairosvg` |
| **Cartes** | 193 jeux de régions intégrés, des pays du monde jusqu'aux États et provinces |
| **Données en direct** | [Sera Pulse](../seraplot/pulse.md) ajoute de nouveaux points à un graphique déjà affiché |
| **Notebooks** | Les graphiques s'affichent dans Jupyter ([Auto Display](../config/auto-display.md)) |
| **Licence** | MIT, gratuit pour tout usage |

## Rapide à construire, dans un nouveau processus comme dans un processus long

La [suite de benchmarks](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks) exécute SeraPlot 2.8.9, Plotly 5.24.1 et Matplotlib 3.9.2 sous Python 3.11, dans des conteneurs Docker limités à 1, 2 ou 3 CPU. Elle couvre six types de graphiques (barres, courbe, nuage de points, histogramme, camembert, boîte à moustaches) de 10 à 1 000 000 de points.

- **Un nouveau processus Python par graphique** (import, données, construction et rendu chronométrés) : l'accélération médiane de SeraPlot est de **11× face à Plotly** et de **39× face à Matplotlib**, calculée par type de graphique, taille et niveau de ressources. Par type, les médianes vont de 7,9× (boîte à moustaches) à 15,8× (barres) face à Plotly, et de 22,8× à 134,9× face à Matplotlib.
- **Un processus qui construit 500 graphiques d'affilée**, comme un tableau de bord ou une génération de rapports : une courbe de 1 000 points prend 1,13 ms avec SeraPlot, 27,4 ms avec Plotly et 65,4 ms avec Matplotlib.
- **Mémoire** : le pic de mémoire médian d'une exécution à froid est de 28 Mo pour SeraPlot, 62 Mo pour Plotly et 70 Mo pour Matplotlib.

## Des fichiers légers qui fonctionnent hors ligne

Le benchmark de livraison écrit 1 000 vrais fichiers autonomes sur le disque par essai (un graphique en barres, Plotly avec `include_plotlyjs=True` pour ne rien charger depuis un CDN) :

| | Temps par fichier | Taille | Interactif |
|---|---:|---:|:---:|
| SeraPlot | **0,19 ms** | **34,9 Ko** HTML | oui |
| Plotly | 38,2 ms | 4 460 Ko HTML | oui |
| Matplotlib | 53,4 ms | 13,1 Ko PNG | non |

Un fichier SeraPlot ne pointe vers rien d'extérieur : il s'ouvre depuis le disque, depuis une pièce jointe ou sur une machine sans réseau.

## Léger dans le navigateur

Sur un nuage de 100 000 points ouvert dans une vraie fenêtre Chromium (médiane de 30 essais), la page SeraPlot se charge en 554 ms contre 953 ms pour le nuage WebGL de Plotly, utilise 1,85 Mo de tas JavaScript contre 25,6 Mo, et se déplace en 217 ms contre 433 ms. Le zoom est à égalité (176 ms contre 181 ms). Les détails sont dans [`tools/benchmarks/interactive`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/interactive).

## Un seul moteur pour tous les langages

Le même cœur Rust est compilé dans l'extension Python, le paquet WebAssembly pour npm et les bibliothèques natives utilisées par C#, Java et C++. Un graphique a les mêmes variantes, options et rendu dans chaque langage, et chaque page de graphique de ce site montre son exemple en Python, JavaScript, C# et C++ (menu de langage en haut de page).

## Là où SeraPlot n'est pas le plus rapide

- À 1 000 000 de points, Plotly construit les boîtes à moustaches plus vite (SeraPlot tourne à 0,80× à 0,93× de sa vitesse), et Matplotlib dessine plus vite les boîtes à moustaches et les courbes (0,35× à 0,71×).
- L'import de Plotly est plus rapide : 3 ms en médiane contre 8 ms pour SeraPlot (Matplotlib : 377 ms).
- Un PNG Matplotlib est plus léger qu'un fichier HTML SeraPlot (13,1 Ko contre 34,9 Ko). Le fichier HTML embarque les info-bulles, le zoom, la légende et l'accessibilité ; le PNG est une image.

## Comment les chiffres ont été mesurés

Chaque chiffre de cette page vient des fichiers CSV bruts de [`tools/benchmarks/results`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks/results) : 10 548 essais à froid, 1 620 boucles de 500 constructions et 90 essais de livraison, avec l'environnement de chaque exécution enregistré à côté. La [méthodologie](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/benchmarks/README.md) explique comment lancer la suite sur votre machine.

## Pour aller plus loin

- [Installer SeraPlot](../getting-started/installation.md)
- [Parcourir tous les types de graphiques](../showcase.md)
- Comparer en détail : [SeraPlot ou Plotly](plotly.md) · [SeraPlot ou Matplotlib](matplotlib.md) · [SeraPlot, Altair et Bokeh](altair-bokeh.md)

</div>
