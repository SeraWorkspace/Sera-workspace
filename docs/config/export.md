# Export (SVG / PNG / HTML)

<div class="lang-en">

A chart is exported with methods on `Chart`: in Python below, and in JavaScript at the
end of this page.

---

## `chart.save(path)` / `chart.export_html(path)`

Write the **complete HTML** of the chart to disk. The file is fully
self-contained: it embeds the SVG, its scripts and styles. It can be opened in
any browser, attached to an email, or served statically — no server, no CDN.

```python
import seraplot as sp

chart = sp.bar(title="Revenue", labels=["Q1", "Q2"], values=[120, 180])
chart.save("revenue.html")
```

---

## `chart.export_svg(path)`

Extracts the `<svg>...</svg>` block from the chart and writes it to `path`.
Useful for embedding into a LaTeX / Word / Illustrator workflow, or
post-processing the geometry (CSS overrides, masks, custom filters).

```python
chart.export_svg("plot.svg")
```

---

## `chart.export_png(path)`

Rasterizes the chart to PNG inside the engine: no browser and no other package to
install. `scale` multiplies the size (default 2.0). 3D charts have no SVG to rasterize
and raise an error.

```python
chart.export_png("plot.png")
```

---

## `sp.chart_info(chart) -> str`

Returns a JSON string with structural metadata about the rendered chart. Handy
for logging or asserting chart complexity in unit tests.

```python
import json

info = json.loads(sp.chart_info(chart))
print(info)
```

```json
{"size": 25488, "paths": 0, "rects": 3, "circles": 0, "has_svg": true}
```

---

## JavaScript

`sp.call(...)` returns a `Chart` with the same exports. `chartInfo()` returns the same
JSON as `sp.chart_info(chart)` in Python.

```js
const sp = require("seraplot");

const chart = sp.call("bar", JSON.stringify({
  title: "Revenue",
  labels: ["Q1", "Q2"],
  values: [120, 180],
}));

chart.save("revenue.html");

const svg = chart.exportSvg();
const info = JSON.parse(chart.chartInfo());
```

`exportPng(scale)` draws the SVG on a canvas and returns a promise of an `image/png`
`Blob`. It needs a browser, and rejects with a message in Node or on a 3D chart, which
has no SVG. The default scale is 2. In a browser, load the module once with `init()`.

```js
import init, { call } from "seraplot";

await init();

const chart = call("bar", JSON.stringify({ labels: ["Q1", "Q2"], values: [120, 180] }));
const blob = await chart.exportPng();
```

The WebAssembly module cannot write files itself: `sp.exportHtmlFile` returns
`{"ok":false,...}` in Node and in the browser. Use `chart.save(path)` in Node.

</div>

<div class="lang-fr">

Un graphique s'exporte avec des méthodes de `Chart` : en Python ci-dessous, et en
JavaScript à la fin de cette page.

---

## `chart.save(path)` / `chart.export_html(path)`

Écrit l'**intégralité du HTML** du chart sur disque. Le fichier est
auto-suffisant : il embarque le SVG, ses scripts et ses styles. Il s'ouvre
dans n'importe quel navigateur, peut être joint à un mail ou servi en
statique — aucun serveur, aucun CDN.

```python
import seraplot as sp

chart = sp.bar(title="Chiffre d'affaires", labels=["T1", "T2"], values=[120, 180])
chart.save("revenue.html")
```

---

## `chart.export_svg(path)`

Extrait le bloc `<svg>...</svg>` du chart et l'écrit sous `path`. Utile pour
l'intégrer dans un flux LaTeX / Word / Illustrator, ou post-traiter la
géométrie (overrides CSS, masques, filtres custom).

```python
chart.export_svg("plot.svg")
```

---

## `chart.export_png(path)`

Rasterise le graphique en PNG dans le moteur : ni navigateur ni autre paquet à
installer. `scale` multiplie la taille (2.0 par défaut). Les graphiques 3D n'ont pas de
SVG à rasteriser et lèvent une erreur.

```python
chart.export_png("plot.png")
```

---

## `sp.chart_info(chart) -> str`

Retourne une chaîne JSON contenant des métadonnées structurelles sur le chart
rendu. Pratique pour le logging, la télémétrie ou pour tester la complexité
d'un chart dans des tests unitaires.

```python
import json

info = json.loads(sp.chart_info(chart))
print(info)
```

```json
{"size": 25488, "paths": 0, "rects": 3, "circles": 0, "has_svg": true}
```

---

## JavaScript

`sp.call(...)` renvoie un `Chart` avec les mêmes exports. `chartInfo()` renvoie le même
JSON que `sp.chart_info(chart)` en Python.

```js
const sp = require("seraplot");

const chart = sp.call("bar", JSON.stringify({
  title: "Chiffre d'affaires",
  labels: ["T1", "T2"],
  values: [120, 180],
}));

chart.save("revenue.html");

const svg = chart.exportSvg();
const info = JSON.parse(chart.chartInfo());
```

`exportPng(scale)` dessine le SVG sur un canvas et renvoie la promesse d'un `Blob`
`image/png`. Il faut un navigateur : dans Node, ou sur un graphique 3D qui n'a pas de
SVG, la promesse est rejetée avec un message. L'échelle par défaut est 2. Dans un
navigateur, chargez le module une fois avec `init()`.

```js
import init, { call } from "seraplot";

await init();

const chart = call("bar", JSON.stringify({ labels: ["T1", "T2"], values: [120, 180] }));
const blob = await chart.exportPng();
```

Le module WebAssembly ne peut pas écrire de fichier lui-même : `sp.exportHtmlFile`
renvoie `{"ok":false,...}` dans Node et dans le navigateur. Dans Node, utilisez
`chart.save(path)`.

</div>
