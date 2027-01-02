# FAQ / Troubleshooting

<div class="lang-en">

## What is SeraPlot?

SeraPlot is an open-source charting library with a Rust engine. You call it from Python, JavaScript, C#, Java or C++, and each call returns an interactive chart as a self-contained HTML file: 47 2D chart families, 55 3D charts and 7 map types, most with several variants.

## Is SeraPlot free?

Yes. SeraPlot is released under the MIT license and every feature is free, including 3D charts, maps and live Sera Pulse charts.

## Which languages can I use SeraPlot from?

Python (`pip install seraplot`), JavaScript and TypeScript through WebAssembly (`npm install seraplot`), C# (`dotnet add package SeraPlot`), Java (Maven Central, `io.github.feur25:seraplot`) and C++. All of them call the same Rust core, so a chart has the same variants and options in every language. See [Installation](../getting-started/installation.md).

## Do SeraPlot charts work offline?

Yes. The HTML file holds the whole chart and its script and links to no CDN, so it opens from disk, from an email attachment or on a machine without network access. Charts can also be exported to SVG, or to PNG through `cairosvg` ([Export](../config/export.md)).

## Does SeraPlot work in Jupyter notebooks?

Yes. A chart displays inline when it is the last expression of a cell; [Auto Display](../config/auto-display.md) controls that behaviour.

## How does SeraPlot compare with Plotly and Matplotlib?

In the repository's benchmark suite, SeraPlot builds charts with a median speed-up of 11× over Plotly and 39× over Matplotlib in a fresh process, and writes a self-contained bar chart file in 0.19 ms (34.9 KB) against 38.2 ms (4,460 KB) for Plotly. Both libraries are faster in a few cases at 1,000,000 points. Details: [the benchmark suite and its raw results](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

## My chart renders empty / blank

The most common cause is a parameter shape mismatch — check the exact kwarg names and array shapes in that chart's doc page's `## Signature` section. A close second: `NaN`/`Infinity` values in a Python list are sanitized to `0` automatically rather than crashing, so an all-`NaN` column produces a technically-valid but visually empty chart. Call `.dropna()`/`.fillna()` on a `SeraDFrame` before charting if that's the cause. Empty input lists (`labels=[]`, `values=[]`) intentionally render nothing — that's a documented convention, not a bug.

## A method I see in the source isn't callable from Python

A small number of methods present in the Rust source (e.g. some ML estimator classes, `Chart.chart_iframe()`) are not currently wired through to the Python bindings — check `sp.docs()` or `dir(sp)` to confirm a symbol is actually exposed before relying on it; if it's missing, it's a known gap, not something you're doing wrong.

## My chart looks different depending on the browser

SeraPlot charts are tested against real Chromium, Firefox, and WebKit engines (see the accessibility/compatibility notes in the roadmap) and should render identically. If you see a real discrepancy, it's worth reporting — but first check whether a browser extension or a `prefers-contrast`/`prefers-reduced-motion` OS setting is intentionally altering the rendering, since SeraPlot charts respect both.

## `sp.App()` / webapp questions

- **Callback argument types are always strings.** The server has no way to know a slider's value should be a float — `handler(value: str)` must convert it itself.
- **Nothing updates when I click.** Confirm the component `id` you pass to `add_callback(inputs=[...])` matches the id used when creating the component (`app.dropdown("period", ...)` → `inputs=["period"]`), and that the app is actually running (`.serve()` blocks — check the terminal for the bound port).
- **Can I use `sp.App()` in production?** No — see the honest limitations section on its [documentation page](../canvas/webapp.md): no auth, no session isolation, no TLS. It's a local/internal dashboard tool.

## Large datasets are slow or produce huge HTML files

Pass `max_points=N` to `line()`/`bubble()`/`scatter()`/etc. for bounded, lossy downsampling (LTTB algorithm), or rely on the automatic Canvas2D fast path that kicks in above ~3000 points for `line()`/simple `bubble()` (full resolution, no data loss, adds pan/zoom). For `SeraDFrame`, filter/aggregate before charting rather than charting every raw row.

`pie()`, `donut()`, `lollipop()` and `funnel()` draw their marks on a canvas above 2,000 marks. Above 50,000, marks that fall on the same pixels are merged: the chart then says "Reduced view", and the tooltip of a merged mark gives the number of values, their total, the lowest and the highest.

## Where do I report a real bug?

Open a [GitHub issue](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose) — bug report and feature request templates are provided. Include a minimal reproduction (the smallest `sp.xxx(...)` call that shows the problem) and your SeraPlot/Python/OS versions.

</div>

<div class="lang-fr">

## Qu'est-ce que SeraPlot ?

SeraPlot est une bibliothèque de graphiques open source avec un moteur Rust. Vous l'appelez depuis Python, JavaScript, C#, Java ou C++, et chaque appel renvoie un graphique interactif sous forme de fichier HTML autonome : 47 familles 2D, 55 graphiques 3D et 7 types de cartes, la plupart avec plusieurs variantes.

## SeraPlot est-il gratuit ?

Oui. SeraPlot est publié sous licence MIT et toutes les fonctionnalités sont gratuites, y compris les graphiques 3D, les cartes et les graphiques en direct Sera Pulse.

## Depuis quels langages puis-je utiliser SeraPlot ?

Python (`pip install seraplot`), JavaScript et TypeScript via WebAssembly (`npm install seraplot`), C# (`dotnet add package SeraPlot`), Java (Maven Central, `io.github.feur25:seraplot`) et C++. Tous appellent le même cœur Rust : un graphique a les mêmes variantes et options dans chaque langage. Voir [Installation](../getting-started/installation.md).

## Les graphiques SeraPlot fonctionnent-ils hors ligne ?

Oui. Le fichier HTML contient tout le graphique et son script et ne pointe vers aucun CDN : il s'ouvre depuis le disque, depuis une pièce jointe ou sur une machine sans réseau. Les graphiques s'exportent aussi en SVG, ou en PNG via `cairosvg` ([Export](../config/export.md)).

## SeraPlot fonctionne-t-il dans les notebooks Jupyter ?

Oui. Un graphique s'affiche dans la cellule quand il en est la dernière expression ; [Auto Display](../config/auto-display.md) règle ce comportement.

## Comment SeraPlot se compare-t-il à Plotly et Matplotlib ?

Dans la suite de benchmarks du dépôt, SeraPlot construit les graphiques avec une accélération médiane de 11× face à Plotly et de 39× face à Matplotlib dans un nouveau processus, et écrit un fichier autonome de graphique en barres en 0,19 ms (34,9 Ko) contre 38,2 ms (4 460 Ko) pour Plotly. Les deux bibliothèques sont plus rapides dans quelques cas à 1 000 000 de points. Détails : [la suite de benchmarks et ses résultats bruts](https://github.com/SeraWorkspace/Sera-workspace/tree/main/tools/benchmarks).

## Mon chart s'affiche vide / blanc

La cause la plus fréquente est un décalage de forme de paramètre — vérifiez les noms de kwargs exacts et les formes de tableaux dans la section `## Signature` de la page de doc de ce chart. Deuxième cause fréquente : les valeurs `NaN`/`Infinity` dans une liste Python sont assainies en `0` automatiquement plutôt que de faire planter — une colonne entièrement `NaN` produit donc un chart techniquement valide mais visuellement vide. Appelez `.dropna()`/`.fillna()` sur un `SeraDFrame` avant de tracer si c'est la cause. Les listes vides en entrée (`labels=[]`, `values=[]`) rendent intentionnellement rien — c'est une convention documentée, pas un bug.

## Une méthode que je vois dans le code source n'est pas appelable depuis Python

Un petit nombre de méthodes présentes dans le code source Rust (ex. certaines classes d'estimateurs ML, `Chart.chart_iframe()`) ne sont pas actuellement câblées jusqu'aux bindings Python — vérifiez `sp.docs()` ou `dir(sp)` pour confirmer qu'un symbole est réellement exposé avant de vous y fier ; s'il manque, c'est un manque connu, pas une erreur de votre part.

## Mon chart a un rendu différent selon le navigateur

Les charts SeraPlot sont testés contre de vrais moteurs Chromium, Firefox et WebKit (voir les notes d'accessibilité/compatibilité dans la roadmap) et devraient se rendre à l'identique. Si vous constatez un vrai écart, cela vaut la peine d'être signalé — mais vérifiez d'abord qu'une extension navigateur ou un réglage système `prefers-contrast`/`prefers-reduced-motion` n'altère pas intentionnellement le rendu, car les charts SeraPlot respectent les deux.

## Questions sur `sp.App()` / webapp

- **Les arguments de callback sont toujours des chaînes.** Le serveur n'a aucun moyen de savoir que la valeur d'un slider doit être un flottant — `handler(value: str)` doit le convertir lui-même.
- **Rien ne se met à jour quand je clique.** Vérifiez que l'`id` du composant passé à `add_callback(inputs=[...])` correspond à l'id utilisé à la création du composant (`app.dropdown("period", ...)` → `inputs=["period"]`), et que l'app tourne réellement (`.serve()` est bloquant — vérifiez le terminal pour le port lié).
- **Puis-je utiliser `sp.App()` en production ?** Non — voir la section des limites honnêtes sur sa [page de documentation](../canvas/webapp.md) : pas d'authentification, pas d'isolation de session, pas de TLS. C'est un outil de tableau de bord local/interne.

## Les gros volumes de données sont lents ou produisent des fichiers HTML énormes

Passez `max_points=N` à `line()`/`bubble()`/`scatter()`/etc. pour un sous-échantillonnage borné avec perte (algorithme LTTB), ou reposez-vous sur le chemin rapide Canvas2D automatique qui s'active au-delà d'environ 3000 points pour `line()`/`bubble()` simple (pleine résolution, aucune perte de données, ajoute pan/zoom). Pour `SeraDFrame`, filtrez/agrégez avant de tracer plutôt que de tracer chaque ligne brute.

`pie()`, `donut()`, `lollipop()` et `funnel()` dessinent leurs marques sur un canvas au-delà de 2 000 marques. Au-delà de 50 000, les marques qui tombent sur les mêmes pixels sont fusionnées : le graphique affiche alors « Reduced view », et l'infobulle d'une marque fusionnée donne le nombre de valeurs, leur total, la plus basse et la plus haute.

## Où signaler un vrai bug ?

Ouvrez une [issue GitHub](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose) — des modèles de rapport de bug et de demande de fonctionnalité sont fournis. Incluez une reproduction minimale (le plus petit appel `sp.xxx(...)` qui montre le problème) ainsi que vos versions de SeraPlot/Python/OS.

</div>
