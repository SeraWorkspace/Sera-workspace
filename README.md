# Sera

**[Official site](https://seraworkspace.github.io/Sera-workspace/)** · [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [Sera Desktop](https://seraworkspace.github.io/Sera-workspace/tooling/desktop.html) · [VS Code](https://seraworkspace.github.io/Sera-workspace/tooling/vscode.html) · [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions)

[![PyPI](https://img.shields.io/pypi/v/seraplot)](https://pypi.org/project/seraplot/) [![PyPI downloads](https://img.shields.io/pypi/dm/seraplot?label=downloads)](https://pypistats.org/packages/seraplot) [![npm](https://img.shields.io/npm/v/seraplot)](https://www.npmjs.com/package/seraplot) [![NuGet](https://img.shields.io/nuget/v/SeraPlot)](https://www.nuget.org/packages/SeraPlot) [![Maven Central](https://img.shields.io/maven-central/v/io.github.feur25/seraplot)](https://central.sonatype.com/artifact/io.github.feur25/seraplot) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/SeraWorkspace/Sera-workspace/blob/main/LICENSE) [![Docs](https://img.shields.io/badge/docs-seraworkspace.github.io-2b4aa8)](https://seraworkspace.github.io/Sera-workspace/) [![Discussions](https://img.shields.io/github/discussions/SeraWorkspace/Sera-workspace)](https://github.com/SeraWorkspace/Sera-workspace/discussions)

**SeraPlot draws interactive charts in Rust and hands you one self-contained HTML file, from Python, JavaScript, C#, Java or C++.** 47 2D chart families, 55 3D charts and 7 map types: an open-source alternative to Plotly and Matplotlib, [measured against both](https://seraworkspace.github.io/Sera-workspace/compare/why-seraplot.html).

<p align="center">
  <img src="docs/theme/images/readme/bar_3d.png" alt="Interactive 3D bar chart rendered by SeraPlot" width="32%">
  <img src="docs/theme/images/readme/chord.png" alt="Chord diagram rendered by SeraPlot" width="32%">
  <img src="docs/theme/images/readme/choropleth.png" alt="Choropleth map of the United States rendered by SeraPlot" width="32%">
</p>

```bash
pip install seraplot          # Python
npm install seraplot          # JavaScript and TypeScript, through WebAssembly
dotnet add package SeraPlot   # C#
```

```python
import seraplot as sp

labels = ["Q1", "Q2", "Q3", "Q4"]
sp.bar("Revenue by quarter", labels=labels, values=[24, 38, 17, 42]).save("revenue.html")

sp.bar3d("Sales", labels=labels, series=[[24, 38, 17, 42], [18, 29, 33, 21]],
         series_names=["2025", "2026"], variant="grouped").save("sales3d.html")

sp.choropleth("GDP share", labels=["US", "CN", "DE", "JP"], values=[25, 18, 4.5, 4.2]).save("map.html")
```

Every file opens offline in any browser: no CDN, no server. Java (Maven `io.github.feur25:seraplot`) and [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp) call the same engine. Browse [every chart](https://seraworkspace.github.io/Sera-workspace/showcase.html), or compare with [Plotly](https://seraworkspace.github.io/Sera-workspace/compare/plotly.html) and [Matplotlib](https://seraworkspace.github.io/Sera-workspace/compare/matplotlib.html).

Sera is a framework that combines three tools into one ecosystem, providing cross-tool features such as native CPU/GPU optimizations, memory allocation management, chunking systems, alias management, and more.

The main goal of Sera is to be developed entirely in pure Rust, avoiding dependencies on external tools by providing a complete and self-contained ecosystem. The framework is designed with a more development-oriented approach, relying less on long method chains or complex callable patterns.

Sera gives developers full freedom to build the way they want: create custom configurations, define their own aliases, extend the framework, and adapt it to their own workflows.

The objective is also to be significantly faster and lighter than existing solutions. Since I am currently developing this project alone and not working on it full-time, I cannot yet provide tools as complete and mature as libraries such as **scikit-learn**, **pandas**, or **matplotlib** in such a short amount of time. However, the long-term goal is to progressively reach similar levels of functionality while maintaining Rust's performance, safety, and efficiency.

Sera was initially created to address my own needs, but it also aims to bring data visualization, machine learning, and dataframe manipulation capabilities to programming languages other than Python. One of the long-term goals is to make Sera available across multiple languages, especially through integrations such as **C#** bindings.

Feel free to open issues, suggest improvements, or discuss the architecture. You can also explore how the code is structured to create your own plots, themes, variants, and extensions.

The ecosystem is designed to remain clean, modular, and easy to contribute to. Contributions are more than welcome!

## Components

Sera is composed of three main tools:

- **SeraPlot** — Data visualization and graph generation.
- **SeraML** — Machine learning tools and algorithms.
- **SeraDFrame** — Dataframe manipulation, analysis, and tabular data processing.

Each component is designed to work independently while also benefiting from shared features provided by the Sera ecosystem.

You are free to explore the source code and contribute to the project.

## Links

| | |
|---|---|
| **Official site** | [seraworkspace.github.io/Sera-workspace](https://seraworkspace.github.io/Sera-workspace/) |
| **Docs** | [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Intro to SeraPlot](https://seraworkspace.github.io/Sera-workspace/getting-started/intro-seraplot.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [Sera Pulse](https://seraworkspace.github.io/Sera-workspace/seraplot/pulse.html) |
| **Examples** | [Notebook examples](https://github.com/SeraWorkspace/notebook-sera) |
| **Packages** | [PyPI](https://pypi.org/project/seraplot/) · [npm](https://www.npmjs.com/package/seraplot) · [NuGet](https://www.nuget.org/packages/SeraPlot) · [Maven Central](https://central.sonatype.com/artifact/io.github.feur25/seraplot) · [C++](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp) |
| **Tools** | [Sera Desktop](https://github.com/SeraWorkspace/sera-desktop) · [VS Code extension](https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode) |
| **Community** | [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions) · [Issues](https://github.com/SeraWorkspace/Sera-workspace/issues) · [Contributing](https://github.com/SeraWorkspace/Sera-workspace/blob/main/CONTRIBUTING.md) · [Code of conduct](https://github.com/SeraWorkspace/Sera-workspace/blob/main/CODE_OF_CONDUCT.md) · [Security](https://github.com/SeraWorkspace/Sera-workspace/blob/main/SECURITY.md) |
| **Releases** | [Releases and changelog](https://github.com/SeraWorkspace/Sera-workspace/releases) |

## Commit History

Every commit, packed by week, sized by lines changed, colored by insertions vs. deletions — built entirely with SeraPlot's own canvas and bar chart primitives. Refreshed automatically every Monday.

![Commit history graph](https://raw.githubusercontent.com/SeraWorkspace/Sera-workspace/main/docs/theme/images/commit-history-preview.png)

**<a href="https://seraworkspace.github.io/Sera-workspace/commit-history.html" target="_blank" rel="noopener">Open the live, interactive version →</a>**