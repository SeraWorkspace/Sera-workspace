# SeraPlot

**[Official site](https://seraworkspace.github.io/Sera-workspace/)** · [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [GitHub](https://github.com/SeraWorkspace/Sera-workspace) · [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions)

[![Downloads](https://img.shields.io/endpoint?url=https://seraworkspace.github.io/badges/downloads.json)](https://seraworkspace.github.io/#downloads)

Rust-native data visualization, compiled straight to a native library and called
through .NET's own P/Invoke. One hop: your C# code calls into `seraplot.dll`
directly, the same binary a C++ or a browser build links against. No interpreter,
no bridge, nothing in between.

![A mosaic of SeraPlot chart types -- sunburst, radar, box plot, violin, sankey, heatmap, dendrogram, candlestick, treemap, network graph, chord diagram, pie, area, bar, bubble, and more](https://raw.githubusercontent.com/feur25/seraplot-documentation/main/image.png)

60+ chart families, 400+ named variants, discovered live from the engine's own
registry -- never a hand-maintained list drifting out of sync with what the
engine can actually do.

## Install

```
dotnet add package SeraPlot
```

Targets `net48` and `net6.0` through `net10.0`. Ships the native library for
`win-x64`, `win-arm64`, `linux-x64`, `linux-arm64`, `osx-x64` and `osx-arm64`
inside the package -- nothing else to install.

## Build a chart

```csharp
using SeraPlot;

var chart = Api.Call("Bar", """{"title":"Q1-Q4","labels":["Q1","Q2","Q3","Q4"],"values":[24,38,17,42]}""");
chart.Save("bar.html");
```

`Api.Call` takes a chart family name and a JSON payload, and returns a `Chart` --
an HTML/SVG document you can save, print, or hand to a browser control. Family
names are PascalCase (`Bar`, `BuildBar`, `Sankey`, `Heatmap`, ...) generated at
runtime from the engine's live name list, so a family the engine adds tomorrow
is callable today without a package update.

## Chain styling calls

Every chart carries its own set of ~460 chainable methods -- grid lines, axis
visibility, backgrounds, annotations, themes -- resolved the same way:

```csharp
var chart = Api.Call("Bar", json)
    .Call("GridX")
    .Call("NoHover")
    .Call("SetBg", """{"color":"#111"}""");
```

`Chart` keeps its native handle alive across the whole chain -- a five-call
chain on a large chart costs one round-trip in, one out, not five of each.
`Chart` implements `IDisposable`; wrap it in `using` for anything long-lived.

## When a call is wrong

A wrong call throws a `SeraPlotException` that says what to change. Its `Code`,
`Name`, `Function`, `Variant`, `Argument`, `Problem`, `Received`, `Expected`,
`Fix`, `Choices` and `Others` are the same in every language SeraPlot ships for:

```csharp
try
{
    Api.Call("Bar", """{"labels":["A"],"values":[1],"palete":["#f00"]}""");
}
catch (SeraPlotException error)
{
    Console.WriteLine(error.Code);      // unknown_argument
    Console.WriteLine(error.Argument);  // palete
    Console.WriteLine(error.Fix);       // rename "palete" to "palette"
}
```

`null` in the data is a missing value, not a mistake.

## Find out what's available

Nothing here is hand-typed into this package -- every name below comes straight
from the engine at runtime:

```csharp
Api.List();                 // every chart/utility function name
Api.Names;                  // PascalCase name -> canonical name, e.g. "Bar" -> "build_bar"
Api.ChartVariants();        // every family and its named variants, as JSON
Api.ChartMethods();         // every chainable styling method name
Api.Params("bar");          // accepted keyword arguments for a family
Api.ChartThemes();
Api.Scenes3d();
Api.Docs();
```

## Aliases

Give any family a short name of your own, shared across every language SeraPlot
ships bindings for:

```csharp
Api.AliasAdd("build_bar", "b");
Api.Call("b", json);        // resolves to build_bar
Api.AliasList();
Api.AliasSave();            // persists to disk, picked up automatically next run
```

## Why native

The engine behind these charts is the same one benchmarked at two to three
orders of magnitude faster than typical interpreted or browser-rendered
charting stacks on large series -- because it never leaves compiled code to
do it. This package doesn't add a layer on top of that; it's the same
compiled engine, called directly.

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
- SeraPlot in other languages: [Python (PyPI)](https://pypi.org/project/seraplot/) · [JavaScript/WASM (npm)](https://www.npmjs.com/package/seraplot) · [Java (Maven Central)](https://central.sonatype.com/artifact/io.github.feur25/seraplot) · [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp)
- Sera Desktop, the SeraPlot studio app: https://seraworkspace.github.io/Sera-workspace/tooling/desktop.html
- VS Code extension: https://seraworkspace.github.io/Sera-workspace/tooling/vscode.html
