from __future__ import annotations

import math
from abc import ABC, abstractmethod
from pathlib import Path
from typing import Any

from .data import BINS, HEIGHT, TITLE, WIDTH, Data, seraplot_arguments
from .plan import Workload

LIBRARIES: dict[str, type[Library]] = {}

MARKER = 2
WEBGL_FROM = 1_000
DOTS_PER_INCH = 100
POINTS_PER_INCH = 72


class Library(ABC):
    name: str
    packages: tuple[str, ...]
    ready: str = ""

    def __init_subclass__(cls) -> None:
        LIBRARIES[cls.name] = cls

    @abstractmethod
    def load(self) -> None: ...

    @abstractmethod
    def png(self, figure: Any, path: Path) -> None: ...

    def figure(self, workload: Workload, data: Data) -> Any:
        return getattr(self, workload.method)(**data)

    def html(self, figure: Any) -> str:
        raise NotImplementedError(f"{self.name} writes no interactive HTML")

    def open_exporter(self) -> None:
        return None

    def close_exporter(self) -> None:
        return None

    def discard(self, figure: Any) -> None:
        return None


class SeraPlot(Library):
    name = "seraplot"
    packages = ("seraplot",)
    ready = "document.querySelector('svg [data-idx], svg .bar, svg path, canvas') !== null"

    def load(self) -> None:
        import seraplot

        seraplot.set_auto_display(False)
        self.sp = seraplot

    def figure(self, workload: Workload, data: Data) -> Any:
        return getattr(self.sp, workload.method)(**seraplot_arguments(workload))

    def html(self, figure: Any) -> str:
        return figure.html

    def png(self, figure: Any, path: Path) -> None:
        figure.export_png(str(path), 1.0)


class Plotly(Library):
    name = "plotly"
    packages = ("plotly", "kaleido")

    ready = (
        "document.querySelector('.js-plotly-plot .main-svg .trace, "
        ".js-plotly-plot .pielayer .slice, "
        ".js-plotly-plot .gl-container canvas') !== null"
    )

    def load(self) -> None:
        import plotly.graph_objects as go

        self.go = go

    def open_exporter(self) -> None:
        import kaleido

        self.kaleido = kaleido
        kaleido.start_sync_server(n=1)

    def close_exporter(self) -> None:
        self.kaleido.stop_sync_server()

    def show(self, trace: Any) -> Any:
        return self.go.Figure(
            data=[trace],
            layout={"title": {"text": TITLE}, "width": WIDTH, "height": HEIGHT},
        )

    def bar(self, labels, values):
        return self.show(self.go.Bar(x=labels, y=values))

    def pie(self, labels, values):
        return self.show(self.go.Pie(labels=labels, values=values))

    def histogram(self, values):
        return self.show(self.go.Histogram(x=values, nbinsx=BINS))

    def line(self, x, y):
        return self.show(self.points(len(x))(x=x, y=y, mode="lines"))

    def scatter(self, x, y):
        trace = self.points(len(x))

        return self.show(trace(x=x, y=y, mode="markers", marker={"size": MARKER}))

    def points(self, size: int) -> Any:
        return self.go.Scattergl if size > WEBGL_FROM else self.go.Scatter

    def html(self, figure: Any) -> str:
        return figure.to_html(include_plotlyjs=True)

    def png(self, figure: Any, path: Path) -> None:
        figure.write_image(path, width=WIDTH, height=HEIGHT, scale=1)


class Matplotlib(Library):
    name = "matplotlib"
    packages = ("matplotlib",)

    def load(self) -> None:
        import matplotlib

        matplotlib.use("Agg")

        import matplotlib.pyplot as plt

        self.plt = plt

    def axes(self) -> Any:
        size = (WIDTH / DOTS_PER_INCH, HEIGHT / DOTS_PER_INCH)
        _, axes = self.plt.subplots(figsize=size, dpi=DOTS_PER_INCH)
        axes.set_title(TITLE)

        return axes

    def bar(self, labels, values):
        axes = self.axes()
        axes.bar(labels, values)

        return axes.figure

    def pie(self, labels, values):
        axes = self.axes()
        axes.pie(values, labels=labels)

        return axes.figure

    def histogram(self, values):
        axes = self.axes()
        axes.hist(values, bins=BINS)

        return axes.figure

    def line(self, x, y):
        axes = self.axes()
        axes.plot(x, y)

        return axes.figure

    def scatter(self, x, y):
        axes = self.axes()
        axes.scatter(x, y, s=(MARKER * POINTS_PER_INCH / DOTS_PER_INCH) ** 2)

        return axes.figure

    def png(self, figure: Any, path: Path) -> None:
        figure.savefig(path, format="png")

    def discard(self, figure: Any) -> None:
        self.plt.close(figure)


class Altair(Library):
    name = "altair"
    packages = ("altair", "vl-convert-python", "pandas")
    ready = "document.querySelector('.vega-embed canvas, .vega-embed svg') !== null"

    def load(self) -> None:
        import altair
        import pandas

        altair.data_transformers.disable_max_rows()

        self.alt = altair
        self.pd = pandas

    def base(self, **columns) -> Any:
        frame = self.pd.DataFrame(columns)

        return self.alt.Chart(
            frame,
            title=TITLE,
            width=WIDTH,
            height=HEIGHT,
            autosize={"type": "fit", "contains": "padding"},
        )

    def bar(self, labels, values):
        return self.base(x=labels, y=values).mark_bar().encode(
            x=self.alt.X("x:N", sort=None),
            y="y:Q",
            tooltip=["x:N", "y:Q"],
        )

    def pie(self, labels, values):
        return self.base(label=labels, value=values).mark_arc().encode(
            theta="value:Q",
            color=self.alt.Color("label:N", sort=None),
            tooltip=["label:N", "value:Q"],
        )

    def histogram(self, values):
        return self.base(value=values).mark_bar().encode(
            x=self.alt.X("value:Q", bin=self.alt.Bin(maxbins=BINS)),
            y="count()",
            tooltip=["count()"],
        )

    def line(self, x, y):
        return self.base(x=x, y=y).mark_line().encode(x="x:Q", y="y:Q", tooltip=["x:Q", "y:Q"])

    def scatter(self, x, y):
        mark = self.base(x=x, y=y).mark_circle(size=math.pi * MARKER**2 / 4)

        return mark.encode(x="x:Q", y="y:Q", tooltip=["x:Q", "y:Q"])

    def html(self, figure: Any) -> str:
        return figure.to_html(inline=True)

    def png(self, figure: Any, path: Path) -> None:
        figure.save(str(path), format="png", scale_factor=1)


class Bokeh(Library):
    name = "bokeh"
    packages = ("bokeh", "selenium")

    ready = (
        "typeof Bokeh !== 'undefined' && Bokeh.documents.length > 0 "
        "&& Bokeh.documents[0].is_idle"
    )

    def load(self) -> None:
        import bokeh.embed
        import bokeh.palettes
        import bokeh.plotting
        import bokeh.resources
        import numpy

        self.np = numpy
        self.embed = bokeh.embed
        self.inline = bokeh.resources.INLINE
        self.palette = bokeh.palettes.Category20[20]
        self.plotting = bokeh.plotting

    def open_exporter(self) -> None:
        import bokeh.io

        from selenium import webdriver

        options = webdriver.ChromeOptions()

        for flag in ("--headless=new", "--no-sandbox", "--hide-scrollbars"):
            options.add_argument(flag)

        self.export = bokeh.io.export_png
        self.driver = webdriver.Chrome(options=options)

    def close_exporter(self) -> None:
        self.driver.quit()

    def show(self, **options) -> Any:
        return self.plotting.figure(
            title=TITLE,
            width=WIDTH,
            height=HEIGHT,
            tools="pan,wheel_zoom,box_zoom,reset,hover",
            **options,
        )

    def bar(self, labels, values):
        figure = self.show(x_range=labels)
        figure.vbar(x=labels, top=values, width=0.9)

        return figure

    def pie(self, labels, values):
        turns = self.np.concatenate([[0.0], values.cumsum() / values.sum()]) * 2 * math.pi

        source = {
            "label": labels,
            "start": turns[:-1],
            "end": turns[1:],
            "color": [self.palette[i % 20] for i in range(len(labels))],
        }

        figure = self.show(x_range=(-1.98, 1.98), y_range=(-1.1, 1.1))

        figure.wedge(
            x=0,
            y=0,
            radius=1,
            start_angle="start",
            end_angle="end",
            color="color",
            legend_field="label",
            source=source,
        )

        return figure

    def histogram(self, values):
        counts, edges = self.np.histogram(values, bins=BINS)

        figure = self.show()
        figure.quad(top=counts, bottom=0, left=edges[:-1], right=edges[1:])

        return figure

    def line(self, x, y):
        figure = self.show()
        figure.line(x, y)

        return figure

    def scatter(self, x, y):
        figure = self.show()
        figure.scatter(x, y, size=MARKER)

        return figure

    def html(self, figure: Any) -> str:
        return self.embed.file_html(figure, self.inline, TITLE)

    def png(self, figure: Any, path: Path) -> None:
        self.export(figure, filename=str(path), webdriver=self.driver)
