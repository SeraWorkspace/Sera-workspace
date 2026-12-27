# SeraPlot

**[Official site](https://seraworkspace.github.io/Sera-workspace/)** · [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [GitHub](https://github.com/SeraWorkspace/Sera-workspace) · [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions)

[![Downloads](https://img.shields.io/endpoint?url=https://seraworkspace.github.io/badges/downloads.json)](https://seraworkspace.github.io/#downloads)

Rust-native data visualization, compiled to WebAssembly and called directly --
no server, no interpreter, no bridge beyond the WASM boundary itself.

![A mosaic of SeraPlot chart types -- sunburst, radar, box plot, violin, sankey, heatmap, dendrogram, candlestick, treemap, network graph, chord diagram, pie, area, bar, bubble, and more](https://raw.githubusercontent.com/feur25/seraplot-documentation/main/image.png)

60+ chart families, 400+ named variants, discovered live from the engine's own
registry -- never a hand-maintained list drifting out of sync with what the
engine can actually do.

## Install

```
npm install seraplot
```

## Build a chart

```js
const seraplot = require('seraplot');

const chart = seraplot.buildBar(JSON.stringify({
  title: 'Q1-Q4',
  labels: ['Q1', 'Q2', 'Q3', 'Q4'],
  values: [24, 38, 17, 42],
}));

require('fs').writeFileSync('bar.html', chart);
```

Every chart family is exported directly, camelCase, straight off the engine's
registry (`buildBar`, `buildSankey`, `buildHeatmap`, ...) -- pass a JSON string,
get an HTML/SVG string back.

## Call by name, chain styling

```js
const chart = seraplot.call('bar', json)
  .call('grid_x')
  .call('no_hover')
  .call('set_bg', JSON.stringify({ color: '#111' }));

chart.save('bar.html');
```

`seraplot.call(name, json)` resolves through the same alias table the engine
ships with (family names, short names, anything you register yourself) and
returns a `Chart` -- chainable, since every call to `.call(...)` re-wraps the
result. `Chart` also has `.toSvg()`, `.save(path)`, and `.toString()`.

## When a call is wrong

A wrong call throws an `Error` that says what to change. Its `code`, `name`, `function`,
`argument`, `received`, `expected`, `fix` and `choices` are readable by a program:

```js
try {
  seraplot.call('bar', JSON.stringify({ labels: ['A'], values: [1], palete: ['#f00'] }));
} catch (error) {
  error.name;      // UnknownArgumentError
  error.argument;  // palete
  error.fix;       // rename "palete" to "palette"
}
```

`null` in the data is a missing value, not a mistake.

## Find out what's available

Nothing here is hand-typed into this package -- every name below comes straight
from the engine at runtime:

```js
JSON.parse(seraplot.list());          // every chart/utility function name
JSON.parse(seraplot.chartMethods());  // every chainable styling method name
JSON.parse(seraplot.chartVariants()); // every family and its named variants
JSON.parse(seraplot.chartAliases());  // built-in short names per family
seraplot.params('bar');               // accepted keyword arguments for a family
seraplot.chartThemes();
seraplot.scenes3d();
seraplot.docs();
seraplot.version();
```

## Aliases

```js
seraplot.aliasAdd('build_bar', 'b');
seraplot.call('b', json);             // resolves to build_bar
seraplot.aliasList();
```

## Why native

The engine behind these charts is the same one benchmarked at two to three
orders of magnitude faster than typical interpreted or browser-rendered
charting stacks on large series -- because it never leaves compiled code to
do it. This package doesn't add a layer on top of that; it's the same
compiled engine, called directly through WebAssembly.

## Links

- Official site and docs: https://seraworkspace.github.io/Sera-workspace/
- Getting started: https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html
- Chart catalog: https://seraworkspace.github.io/Sera-workspace/showcase.html
- Chart methods: https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html
- Notebook examples: https://github.com/SeraWorkspace/notebook-sera
- Source code: https://github.com/SeraWorkspace/Sera-workspace
- Issues: https://github.com/SeraWorkspace/Sera-workspace/issues
- Discussions: https://github.com/SeraWorkspace/Sera-workspace/discussions
- Contributing: https://github.com/SeraWorkspace/Sera-workspace/blob/main/CONTRIBUTING.md
- Releases and changelog: https://github.com/SeraWorkspace/Sera-workspace/releases
- SeraPlot in other languages: [Python (PyPI)](https://pypi.org/project/seraplot/) · [C# (NuGet)](https://www.nuget.org/packages/SeraPlot) · [Java (Maven Central)](https://central.sonatype.com/artifact/io.github.feur25/seraplot) · [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp)
- Sera Desktop, the SeraPlot studio app: https://seraworkspace.github.io/Sera-workspace/tooling/desktop.html
- VS Code extension: https://seraworkspace.github.io/Sera-workspace/tooling/vscode.html
