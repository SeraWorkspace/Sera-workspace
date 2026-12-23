# Sera

**[Official site](https://seraworkspace.github.io/Sera-workspace/)** · [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [Sera Desktop](https://seraworkspace.github.io/Sera-workspace/tooling/desktop.html) · [VS Code](https://seraworkspace.github.io/Sera-workspace/tooling/vscode.html) · [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions)

[![PyPI](https://img.shields.io/pypi/v/seraplot)](https://pypi.org/project/seraplot/) [![npm](https://img.shields.io/npm/v/seraplot)](https://www.npmjs.com/package/seraplot) [![NuGet](https://img.shields.io/nuget/v/SeraPlot)](https://www.nuget.org/packages/SeraPlot) [![Maven Central](https://img.shields.io/maven-central/v/io.github.feur25/seraplot)](https://central.sonatype.com/artifact/io.github.feur25/seraplot) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/SeraWorkspace/Sera-workspace/blob/main/LICENSE)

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