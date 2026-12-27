# Add your first variant

A variant is another way to draw an existing chart family: `funnel` has `stepped`, `rounded`,
`chevron` and more. It is the best first contribution: one new file and a few lines.

This guide follows `funnel` / `rounded` as it exists in the code. Pick an open
[`good first issue`](https://github.com/SeraWorkspace/Sera-workspace/labels/good%20first%20issue),
say in it that you are working on it, and use its family and variant name in place of these.

## 0. Set up

Follow [Development setup](CONTRIBUTING.md#development-setup). Every family lives in one folder:

```
services/plot/statistical/funnel/
  variant.rs     the list of variants and their aliases
  mod.rs         the dispatch from a variant to its renderer, and the builder
  config.rs      the settings every renderer receives
  common.rs      layout and drawing helpers shared by the variants
  rounded.rs     one renderer per variant
  layout3d.rs    the same variants drawn by funnel3d
```

Map families live in `services/plot/map/<family>/`, with the same layout.

## 1. Register the name

Add one line to the `plot_family!` list in
[`funnel/variant.rs`](services/plot/statistical/funnel/variant.rs):

```rust
Rounded    => "rounded" | "round" | "pill" | "smooth",
```

The first string is the name, the others are aliases. This line alone makes the variant appear in
`sp.chart_variants()` in every language. A name that is not listed here is not a variant of
the family, so check its spelling in that list before you look at the renderer.

## 2. Write the renderer

Create one file, here [`funnel/rounded.rs`](services/plot/statistical/funnel/rounded.rs). Copy the
closest existing variant and change the drawing. It has this shape:

```rust
#[crate::chart_demo(
    "labels=[\"Visits\",\"Signups\",\"Trial\",\"Paid\",\"Renewed\"], values=[1000,520,210,85,40]"
)]
pub fn render(cfg: &FunnelConfig) -> String {
    let p = match prepare(cfg) {
        Some(v) => v,
        None => return String::new(),
    };

    let mut b = Vec::<u8>::with_capacity(p.n * 320 + 1024);
    open_svg(&mut b, cfg);

    finalize(b, cfg)
}
```

- `#[crate::chart_demo(...)]` is required. It is the example shown to users and the data the chart
  audit renders.
- Tag every data mark with `data-idx="N"` or `data-series="N"`, and escape labels with
  `escape_xml`. Palette, legend and highlight methods rely on the tags.
- Reuse the helpers of `common.rs` for layout, labels and colors.
- Follow the code style: no comments, small functions, shared logic in `common.rs`.

## 3. Dispatch to it

In [`funnel/mod.rs`](services/plot/statistical/funnel/mod.rs), declare the module and add the arm
of the `match`:

```rust
pub mod rounded;

Rounded => rounded::render(cfg),
```

## 4. Draw it in 3D

Families with a 3D twin (`funnel3d`, listed in `GEOMETRY_TWINS` in [`lib.rs`](lib.rs)) handle every
variant in `layout3d.rs`. In [`funnel/layout3d.rs`](services/plot/statistical/funnel/layout3d.rs)
the whole 3D version of `rounded` is one arm:

```rust
Rounded => Recipe::of(Profile::Barrel),
```

The `match` is exhaustive, so the compiler points at every place that still needs your variant.

## 5. Test it

Put unit tests next to the code, in a `#[cfg(test)]` module, as the one at the end of
`funnel/mod.rs`. Cover normal, empty, single-value and non-finite input, then run:

```bash
cargo test --release --lib --no-default-features --features audit,ffi,sysmon -- statistical::funnel
```

Run the chart audit for your family. It renders every variant and checks the markup, the tags, the
size and the speed:

```bash
SERA_AUDIT_ONLY=funnel cargo test --release --no-default-features --features audit,ffi,sysmon --test audit
```

Read `target/tmp/audit/report.md`. Never add a line to `tests/audit/known.json` for new code.

Then look at it:

```bash
maturin develop
```

```python
import seraplot as sp

labels = ["Visits", "Signups", "Trial", "Paid", "Renewed"]
sp.funnel("Sales", labels=labels, values=[1000, 520, 210, 85, 40], variant="rounded").save("v.html")
```

## 6. Commit the generated registry

The build rewrites `docs/theme/js/doc-registry.js` with the new variant. The `Workspace` check
fails if it is not committed:

```bash
cargo check --lib --no-default-features --features ffi,sysmon
git add docs/theme/js/doc-registry.js v2
```

The C#, C++, Java and JavaScript bindings need no code: they reach the variant through the
registry.

A new name does not break the [public API check](CONTRIBUTING.md#public-api). Record it so that it
is protected from now on:

```bash
python tools/api/snapshot.py update
```

## 7. Open the pull request

Follow [Pull requests](CONTRIBUTING.md#pull-requests). Add a screenshot and the call that produced
it, and go through the checklist of your issue.
