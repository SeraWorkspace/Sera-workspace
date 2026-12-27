import random
from collections import defaultdict
from typing import Callable, NamedTuple

import seraplot as sp


class Case(NamedTuple):
    name: str
    sizes: tuple
    build: Callable


GROUPS = defaultdict(list)


def case(group, name, *sizes):
    def register(build):
        GROUPS[group].append(Case(name, sizes, build))
        return build

    return register


def rnd(n):
    return random.Random(n * 7 + 1)


def names(prefix, n, k=None):
    return [f"{prefix}{i % (k or n)}" for i in range(n)]


def uniform(r, n, low=1.0, high=50.0):
    return [r.uniform(low, high) for _ in range(n)]


def colors(r, n):
    return [r.randrange(0xFFFFFF) for _ in range(n)]


@case("palette", "pie, one color per slice", 200, 1_000, 4_000)
def pie(n):
    r = rnd(n)
    kwargs = dict(labels=names("L", n), values=uniform(r, n), palette=colors(r, n))

    return lambda: sp.pie("t", **kwargs)


@case("palette", "pie, no palette (control)", 200, 1_000, 4_000)
def pie_plain(n):
    r = rnd(n)
    kwargs = dict(labels=names("L", n), values=uniform(r, n))

    return lambda: sp.pie("t", **kwargs)


@case("palette", "lollipop, one color per item", 200, 1_000, 4_000)
def lollipop(n):
    r = rnd(n)
    kwargs = dict(labels=names("L", n), values=uniform(r, n), palette=colors(r, n))

    return lambda: sp.lollipop("t", **kwargs)


@case("palette", "pie then color_hex", 200, 1_000)
def pie_hex(n):
    r = rnd(n)
    kwargs = dict(labels=names("L", n), values=uniform(r, n))

    return lambda: sp.pie("t", **kwargs).color_hex("#336699")


PLACED = ("categorical", "labeled", "outlined")


def bubble_case(variant, *sizes):
    @case("category", f"bubble/{variant}", *sizes)
    def build(n):
        r = rnd(n)
        k = max(2, n // 18)

        kwargs = dict(sizes=uniform(r, n), categories=names("c", n, k), variant=variant)

        if variant in PLACED:
            kwargs.update(x=uniform(r, n), y=uniform(r, n))
        else:
            kwargs.update(
                x_values=uniform(r, n),
                x_categories=names("x", n, k),
                y_categories=names("y", n, 7),
                labels=names("L", n),
            )

        return lambda: sp.bubble("t", **kwargs)


for variant in ("split", "categorical", "radial_rows", "burst", "labeled", "outlined"):
    bubble_case(variant, 300, 10_000, 100_000)


@case("category", "lollipop/office", 300, 10_000, 100_000)
def office(n):
    r = rnd(n)
    kwargs = dict(
        labels=names("L", n),
        values=uniform(r, n),
        groups=names("g", n, max(2, n // 18)),
        variant="office",
    )

    return lambda: sp.lollipop("t", **kwargs)


@case("category", "histogram/stacked", 300, 10_000, 100_000)
def stacked(n):
    r = rnd(n)
    kwargs = dict(
        values=uniform(r, n),
        color_groups=names("g", n, max(2, n // 18)),
        variant="stacked",
    )

    return lambda: sp.histogram("t", **kwargs)


@case("category", "circos/basic", 200, 1_000, 10_000)
def circos(n):
    kwargs = dict(
        labels=names("L", n),
        categories=names("g", n, max(2, n // 18)),
        edges_i=list(range(n - 1)),
        edges_j=list(range(1, n)),
    )

    return lambda: sp.circos("t", **kwargs)


@case("category", "bar, color groups", 300, 10_000, 100_000)
def bar(n):
    r = rnd(n)
    kwargs = dict(
        labels=names("L", n),
        values=uniform(r, n),
        color_groups=names("g", n, max(2, n // 18)),
    )

    return lambda: sp.bar("t", **kwargs)


@case("category", "scatter, color groups", 300, 10_000, 100_000)
def scatter(n):
    r = rnd(n)
    kwargs = dict(x=uniform(r, n), y=uniform(r, n), color_groups=names("g", n, max(2, n // 18)))

    return lambda: sp.scatter("t", **kwargs)


def hexbin_case(variant, *sizes):
    @case("geometry", f"hexbin/{variant}", *sizes)
    def build(n):
        r = rnd(n)
        kwargs = dict(
            x=[r.gauss(50, 15) for _ in range(n)],
            y=[r.gauss(50, 15) for _ in range(n)],
            variant=variant,
        )

        return lambda: sp.hexbin("t", **kwargs)


for variant in ("voronoi", "neural", "bloom"):
    hexbin_case(variant, 100, 2_000, 10_000, 100_000)


def cartogram_case(variant, *sizes):
    @case("geometry", f"cartogram/{variant}", *sizes)
    def build(n):
        r = rnd(n)
        kwargs = dict(
            labels=names("R", n),
            values=uniform(r, n, 1, 100),
            lats=uniform(r, n, -60, 70),
            lons=uniform(r, n, -180, 180),
            variant=variant,
        )

        return lambda: sp.cartogram("t", **kwargs)


for variant in ("dorling", "demers"):
    cartogram_case(variant, 24, 1_000, 10_000)


@case("geometry", "circle_pack/bubble", 24, 400, 10_000)
def circle_pack(n):
    r = rnd(n)
    kwargs = dict(labels=names("L", n), values=uniform(r, n), variant="bubble")

    return lambda: sp.circle_pack("t", **kwargs)


def map_case(family, variant):
    @case("maps", f"{family}/{variant}", 0)
    def build(n):
        import demos

        kwargs = demos.arguments(family, variant)

        return lambda: getattr(sp, family)(**kwargs)


for name in (
    "choropleth/sequential",
    "choropleth/polar",
    "choropleth/orthographic",
    "bubble_map/pulse",
    "flow_map/arc",
    "contour_map/filled",
    "graticule_map/lines",
    "vector_field_map/streamlines",
    "cartogram/dorling",
):
    map_case(*name.split("/"))
