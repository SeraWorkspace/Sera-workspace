# Contributing to SeraPlot

Thanks for considering a contribution. This document covers the practical workflow — branching,
commits, pull requests, code style, and testing. For how the codebase itself is laid out, read
[ARCHITECTURE.md](ARCHITECTURE.md) first. Adding a new chart type or variant? Use
[NEW_CHART_TYPE.md](NEW_CHART_TYPE.md)'s checklist instead of copying the closest existing family
and hoping nothing's missed.

## Before you start

- Looking for a task? Start with
  [`good first issue`](https://github.com/SeraWorkspace/Sera-workspace/labels/good%20first%20issue)
  or [`help wanted`](https://github.com/SeraWorkspace/Sera-workspace/labels/help%20wanted), and say
  in the issue that you are working on it.
- Open or find a [GitHub Issue](https://github.com/SeraWorkspace/Sera-workspace/issues) describing the bug or
  feature before writing code, so the work isn't duplicated or built on a misunderstanding of
  scope.
- Check [ARCHITECTURE.md § Known inconsistencies](ARCHITECTURE.md#8-known-inconsistencies) first, so
  you do not rediscover a tracked gap.

## Development setup

You need Git, a stable [Rust toolchain](https://rustup.rs/) and Python 3.9 to 3.12. On Windows,
rustup also asks for the Visual Studio C++ build tools. A first build takes several minutes and a
few gigabytes of disk.

Fork the repository on GitHub, then:

```bash
git clone https://github.com/<your-account>/Sera-workspace.git
cd Sera-workspace

python -m venv .venv
source .venv/bin/activate          # Windows PowerShell: .venv\Scripts\Activate.ps1
pip install maturin numpy
maturin develop                    # builds the Python extension into .venv

python -c "import seraplot as sp; sp.bar('Hi', labels=['a', 'b'], values=[1, 2]).save('hi.html')"
```

Open `hi.html` in a browser. To work on the JavaScript package, install
[wasm-pack](https://drager.github.io/wasm-pack/) and run:

```bash
wasm-pack build --target nodejs --out-dir v2/npm/pkg --no-default-features --features js
```

New to the code? Read [ARCHITECTURE.md](ARCHITECTURE.md), then
[add your first variant](FIRST_VARIANT.md).

## Branching

Branch off `main` in your fork, one branch per logical change:

```
<type>/<short-description>
```

using the same `<type>` vocabulary as commits (below) — e.g. `fix/color-hex-data-idx-fallback`,
`feat/vector-field-streamlines`, `docs/architecture-overview`.

Anyone can contribute this way, member of the team or not: pick an issue, work in your fork, open a
pull request.

Members with write access can also work in this repository, on a branch named
`contrib/<short-description>`. Every other branch belongs to the leaders: only they can create it,
push to it or delete it.

## Commit messages — Conventional Commits

This project follows [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/).
Every commit message is:

```
<type>[optional scope]: <short, imperative description>

[optional body]

[optional footer(s)]
```

**Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
A breaking change is flagged either with `!` after the type/scope (`fix!: …`) or a
`BREAKING CHANGE:` footer — either way, explain what breaks and how to migrate in the body.

**Scopes** should name the area touched, matching the module map in ARCHITECTURE.md — e.g.
`chart-methods`, `dispatch`, `map`, `pulse`, `ffi`, `wasm`, `vscode`, `docs`, `macros`, `release`.

```
fix(chart-methods): make color_hex fall back to data-idx when no data-series exists
feat(map): add isoline labels to contour_map
docs(architecture): document the three rendering architectures
fix(dispatch)!: apply_method_kwargs now runs before the native fast path, not after

BREAKING CHANGE: charts built through the native fast path (bar/line/scatter/... above the
render threshold) now apply constructor kwargs that were previously silently ignored.
```

Keep commits small and scoped to one change — prefer several small, clearly-scoped commits over
one large one, even for small fixes. This keeps `git log`/`git bisect` useful and makes review
easier.

## Pull requests

1. Push your branch to your fork and open a PR against `main`.
2. Describe *why*, not just *what* — link the issue it closes (`Closes #123`).
3. Make sure the tests in [Testing](#testing) pass and, if you touched chart-method
   behaviour, that you manually verified it end to end (rebuild the Python extension with
   `maturin develop` and actually call the method against a real chart — a passing test suite
   verifies correctness, not that a visual/behavioural fix actually shows up).
4. **Only the repository owner ([@feur25](https://github.com/feur25)) merges pull requests.**
   Do not merge your own PR, even once approved and green — wait for it to be merged for you.
   This keeps a single person accountable for what lands on `main`.

## Code style

- **No comments that restate what the code does.** Identifiers should make that unnecessary. A
  comment is only justified when it captures a non-obvious *why* — a hidden constraint, a
  workaround for a specific bug, a convention a reader couldn't otherwise infer. This matches the
  existing codebase; new code should read the same way.
- **Reuse the existing patterns instead of inventing a new one.** Before writing dispatch logic,
  a new per-chart lookup, or a new struct, check whether `inventory`/the registries described in
  [ARCHITECTURE.md § 5](ARCHITECTURE.md#5-the-registrymacro-system) already cover it — most new
  chart-level behaviour is one `#[sera_doc]`/`#[sera_sig]`-annotated method, not a new mechanism.
- **One `#[sera_impl] impl Chart` block per feature file** under `bindings/chart_methods/` —
  don't scatter related methods across files, and don't add a second `impl Chart` block to a
  file that already has one.
- **Never break an existing registry.** Renaming or removing a chart-method's Rust name without
  keeping its documented aliases (`aliases(...)` in `#[sera_doc]`) breaks every binding at once,
  not just Python.
- **If a method's "already applied?" guard would skip an explicit call that's trying to change
  something** (a different position, a different color, ...), replace the existing effect instead
  of no-opping — see ARCHITECTURE.md §6's note on this recurring bug class.

## Testing

```bash
cargo test --release --lib --no-default-features --features audit,ffi,sysmon
```

These are the features the `Chart audit` workflow tests with. The registries behind
`#[sera_impl]`, `#[sera_builder]` and `#[sera_doc]` are populated whatever features are enabled, so
any feature set from [ARCHITECTURE.md § 7](ARCHITECTURE.md#7-build--test) gives meaningful results.
The `Feature matrix` workflow runs the registry tests for each of them.

For anything that changes rendered HTML/behaviour, also verify it against a live chart after
`maturin develop`:

```python
import seraplot as sp
sp.set_auto_display(False)
c = sp.bar("demo", labels=["a", "b"], values=[1, 2])
out = c.your_method(...)
assert out.html != c.html
```

A green test suite proves the code compiles and the units you tested behave as asserted; it does
not by itself prove a chart method does something meaningful on every chart family and variant.
When in doubt, check more than one chart family and variant, including at least one 3D family and
the `joint` family (see [ARCHITECTURE.md § 6](ARCHITECTURE.md#6-three-different-rendering-architectures--know-which-one-youre-editing)).

## Chart audit

Every chart family and variant must pass the chart audit before its pull request is merged. The
audit is compiled out of normal builds, so you have to turn it on:

```bash
cargo test --release --no-default-features --features audit,ffi,sysmon --test audit
```

The report is written to `target/tmp/audit/report.md`, or to `$SERA_AUDIT_OUT` if you set it.

| Variable | Effect |
|---|---|
| `SERA_AUDIT_ONLY=bar,pie` | audit only these families (demo, scaled, decimation and their contracts) |
| `SERA_AUDIT_SCALED=0` | skip the 1k/100k/1M runs, demo data only (fast) |
| `SERA_AUDIT_OUT=dir` | where `report.json`/`report.md` go |
| `SERA_AUDIT_BLESS=1` | rewrite `tests/audit/known.json` with the current failures |
| `SERA_AUDIT_GATE_TIME=1` | also fail on `gen_ms.*` budgets (off by default: timings depend on the machine) |
| `SERA_AUDIT_MEM_MB=2048` | memory cap of each isolated scaled case; a case above it is killed and reported as a failure |
| `SERA_AUDIT_TRACE=1` | print each family and case to stderr as it runs, to find the case a crash or a killed run stopped on |

Rules:

- A new family or variant has no entry in `tests/audit/known.json`. It passes every `fail`-level
  metric, or the pull request is not ready.
- Never add a line to `known.json` to get CI green. That file lists failures that predate the
  audit and are tracked, and it only ever shrinks. When the runner prints "known failures now pass",
  delete those lines in the same pull request.
- A fix for a chart-specific kwarg (a color, a range, a legend switch) comes with a `Contract` in
  `core/audit/contracts.rs`, so the audit catches it if it regresses.
- Budgets live in `core/audit/metric.rs` next to the claim they enforce. Change one only together
  with the documentation that publishes that claim.
- Memory is broken down by scope, so every allocation lands in the category that caused it. A new
  helper that writes page markup or the hover runtime gets
  `#[cfg_attr(feature = "audit", crate::sera_audit(phase = Emit))]`, one that writes JSON into the
  page gets `phase = Serialize`, and a new binding entry point gets `binding = "<language>"`.
  Without the tag its allocations are counted against whatever encloses it.
- Watch `residue_kb.demo`: a call should keep nothing after it returns apart from the chart
  itself. Anything else is a cache or a registry that grows with every chart.

The `Chart audit` workflow runs this on Linux and Windows for every pull request, uploads the
report as an artifact, and fails on any new failure. Timing budgets (`gen_ms.*`) are always
measured and reported, but they only gate the run with `SERA_AUDIT_GATE_TIME=1`, because shared
CI runners are too noisy for a millisecond budget; check them on your own machine with a release
build before you open the pull request. Its `zero-cost` job checks that a release
build without the feature contains no audit code. See
[ARCHITECTURE.md § 9](ARCHITECTURE.md#9-the-chart-audit-audit-feature) for how the probes work.

### Browser fluidity

Build time and size do not tell you how a chart feels once it is open. The browser stage opens every
variant at 10,000 points in headless Chromium and measures what a reader feels:

```bash
SERA_AUDIT_HTML=target/tmp/audit/html cargo test --release --no-default-features --features audit,ffi,sysmon --test audit
pip install playwright && python -m playwright install chromium
SERA_AUDIT_HTML=target/tmp/audit/html python tests/audit/browser.py
```

`SERA_AUDIT_HTML` adds a 10k tier to the Rust run and keeps its HTML. `browser.py` reads the
budgets from `report.json` and writes `browser.json` and `browser.md` next to it.

| Metric | What it measures |
|---|---|
| `ready_ms.10k` | navigation start to the first frame painted after `load` |
| `tbt_ms.10k` | total blocking time of the long tasks before that frame |
| `hover_fps.10k`, `hover_ms.10k` | frame rate during a hover sweep, and 95th-percentile latency from a pointer move to the painted tooltip update |
| `drag_fps.10k` | frame rate during a drag (zoom box, pan or rotation) and the double-click reset |
| `legend_fps.10k` | frame rate while legend entries are toggled |
| `heap_mb.10k`, `dom_nodes.10k` | JavaScript heap and element count once the chart is ready |

`SERA_AUDIT_RUNS` sets the runs per variant (median, 3 by default). `dom_nodes` and `heap_mb` always
gate against `tests/audit/known_browser.json`; the timing metrics only gate with
`SERA_AUDIT_GATE_TIME=1`. Measure on an idle machine: no build running, nothing else in the browser.

### Frame rates on large data

Every family must stay fluid with 10,000, 100,000 and 1,000,000 points. This measurement opens the
default variant of each family in headless Chromium and records the frame rate and the longest frame
while hovering, zooming and dragging (a drag rotates a 3D chart), the time to the first frame, the
memory and the number of elements:

```bash
cargo test --release --no-run --no-default-features --features audit,ffi,sysmon --test audit
pip install playwright && python -m playwright install chromium
python tests/audit/frames.py target/release/deps/audit-<hash> --only pie,bar --sizes 10k,100k
```

| Option | Effect |
|---|---|
| `--only pie,bar` | only these families |
| `--kinds 2d,3d,map` | only these kinds of chart |
| `--sizes 10k,100k,1m` | only these sizes |
| `--every-variant` | all variants, not only the default one |
| `--tries 3` | read a chart again before a loss counts |
| `--bless` | raise `tests/audit/frames_baseline.json` to the rates of this run |

The target is 60 frames per second. 55 is accepted, because a browser that holds 60 loses a few
frames to the measurement itself. A family that reaches 55 must keep it. A slower one must stay near
the rate recorded in `frames_baseline.json`: it may read up to 35% and 2 frames lower. Two full runs
on shared runners stayed within that for 96% of the slow rates, so the workflow reads a chart up to
three times (`--tries 3`) and counts a loss only if it repeats. The baseline only goes up: `--bless`
never lowers a rate. `null` stands for a chart that shows no frame within 60 seconds; larger sizes of
that chart are not tried.

The `Frame rates` workflow measures every family with 100,000 points on a pull request, and all three
sizes on `main`. GitHub runners have no graphics card, so charts drawn with WebGL are slower there
than on a reader's machine.

## Public API

[`tools/api/public_api.json`](tools/api/public_api.json) records every public name, signature,
keyword and alias. The `Wheels` workflow fails when one disappears or changes. What counts as public
and how a name is deprecated is in [docs/about/stability.md](docs/about/stability.md).

After `maturin develop`:

```bash
python tools/api/snapshot.py check    # what continuous integration runs
python tools/api/snapshot.py update   # record new names, or a change made on purpose
```

Commit the updated file with your change. If something recorded breaks, say what and why in the pull
request.

## Internal builds

This section is for maintainers: the repository it names is private.

Every push to `main` that touches the library builds an unreleased SeraPlot for Python, npm, NuGet,
Java and C++ (`Internal builds` workflow, also runnable by hand). Nothing is published. Versions
name the commit, in the form `X.Y.Z.dev<date>+g<commit>`.

Packages that pass their smoke test on at least one platform go to the `latest` branch of the private
`SeraWorkspace/seraplot-builds` repository, next to a
`manifest.json` with the commit, version, size, sha256 and test result of each one. The branch holds
a single commit, replaced by each build:

```bash
git clone --depth 1 --branch latest git@github.com:SeraWorkspace/seraplot-builds.git
```

In a workflow, this installs the newest wheel, checks its sha256, and falls back to PyPI with a
warning. Wheels cover Python 3.11 on Linux x64, Windows x64 and macOS arm64, and 3.12 on Linux x64:

```yaml
- uses: actions/setup-python@v5
  with:
    python-version: "3.11"

- uses: SeraWorkspace/Sera-workspace/.github/actions/install-internal@main
  with:
    read-key: ${{ secrets.SERAPLOT_BUILDS_READ_KEY }}
```

The public run keeps only the manifest: its packages are deleted once delivered, and expire after a
day otherwise. A red `Internal delivery` run means the packages were built but not pushed. To build
again after a delivery, re-run all jobs, not only the failed ones.

## Reporting bugs / proposing features

Use [GitHub Issues](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose) and pick a
form. Questions go to [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions).
Security reports follow [SECURITY.md](SECURITY.md), never a public issue. Include:

- what you called (method, chart family, variant) and what you expected,
- what actually happened — ideally the rendered HTML diff or a screenshot,
- which binding (Python / JavaScript / C# / Java / C++) if it's not the Python one.
