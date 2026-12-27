# SeraPlot (Java)

**[Official site](https://seraworkspace.github.io/Sera-workspace/)** · [Getting started](https://seraworkspace.github.io/Sera-workspace/getting-started/installation.html) · [Chart catalog](https://seraworkspace.github.io/Sera-workspace/showcase.html) · [Chart methods](https://seraworkspace.github.io/Sera-workspace/getting-started/chart-methods.html) · [GitHub](https://github.com/SeraWorkspace/Sera-workspace) · [Discussions](https://github.com/SeraWorkspace/Sera-workspace/discussions)

JNA bindings over the same Rust core that ships to PyPI, npm and NuGet, generated from the same function registry -- no hand-maintained method list, no feature gap with the Python package.

## Install

```xml
<dependency>
    <groupId>io.github.feur25</groupId>
    <artifactId>seraplot</artifactId>
    <version>2.8.9</version>
</dependency>
```

Published on [Maven Central](https://central.sonatype.com/artifact/io.github.feur25/seraplot) with the native library for Windows, Linux and macOS, x64 and ARM64.

## Layout

- `src/main/java/io/github/feur25/seraplot/SeraPlotNative.java` -- generated in place by `build.rs` on every `cargo build`/`cargo check` (see `bindings/codegen/java.rs`, `gen_java_native`), committed, and checked by the `Workspace` workflow. The raw JNA interface over the native `cdylib`.
- `src/main/java/io/github/feur25/seraplot/Api.java` -- also generated (`gen_java_api`). Static wrapper over the native interface, one camelCase method per registered function, JSON in, JSON or HTML string out, matching the Python API's own kwargs shape.
- `src/main/java/io/github/feur25/seraplot/Chart.java` -- hand-written fluent wrapper (`.call(name, json)`, `.toSvg()`, `.save(path)`, Pulse recording/export methods).
- `src/main/java/io/github/feur25/seraplot/Json.java` -- a small hand-rolled JSON parser/serializer, the only JSON support this module needs.
- `src/main/java/io/github/feur25/seraplot/Pair.java` -- a minimal immutable tuple, used to walk `[name, alias]` pairs from the alias registry.
- `src/main/resources/<jna-platform>/seraplot.<ext>` -- the compiled Rust `cdylib`, one per supported platform, placed here by CI right before packaging (never committed, see `.gitignore`). JNA finds it automatically at runtime via its own platform-resource convention.

## Building the native library

```
cd v2/src
cargo build --release --features ffi
```

Windows: copy `target/release/seraplot.dll` to `v2/java/src/main/resources/win32-x86-64/seraplot.dll`.
Linux: copy `target/release/libseraplot.so` to `v2/java/src/main/resources/linux-x86-64/libseraplot.so`.
macOS: copy `target/release/libseraplot.dylib` to `v2/java/src/main/resources/darwin-x86-64/libseraplot.dylib` (or `darwin-aarch64` on Apple Silicon).

(`v2/src` is its own Cargo workspace, so the build lands in `v2/src/target/release/`, not `v2/target/`.)

## Build, test, package

```
cd v2/java
mvn test
mvn package
```

The jar lands in `target/seraplot-<version>.jar`, with the native library embedded for whichever platform you built it for.

## Use it

```java
import io.github.feur25.seraplot.Api;
import io.github.feur25.seraplot.Chart;

try (Chart chart = Api.call("bar", "{\"title\":\"Q1-Q4\",\"labels\":[\"Q1\",\"Q2\",\"Q3\",\"Q4\"],\"values\":[24,38,17,42]}")) {
    chart.call("gridX").call("noLegend");
    chart.save("bar.html");
}
```

`Chart` is `AutoCloseable` -- use try-with-resources so the native handle is freed deterministically.

## When a call is wrong

A wrong call throws a `SeraPlotException` that says what to change. `getCode()`,
`getName()`, `getFunction()`, `getVariant()`, `getArgument()`, `getProblem()`,
`getReceived()`, `getExpected()`, `getFix()`, `getChoices()` and `getOthers()`
are the same in every language SeraPlot ships for:

```java
try {
    Api.call("bar", "{\"labels\":[\"A\"],\"values\":[1],\"palete\":[\"#f00\"]}");
} catch (SeraPlotException error) {
    error.getCode();      // unknown_argument
    error.getArgument();  // palete
    error.getFix();       // rename "palete" to "palette"
}
```

`null` in the data is a missing value, not a mistake.

## Linux: a required JVM environment variable

glibc only reserves a small surplus for thread-local storage requested by libraries loaded after process startup (which is how JNA loads native libraries, via `dlopen`). This `cdylib`'s TLS usage exceeds that default surplus, so loading it on Linux fails with:

```
UnsatisfiedLinkError: ... cannot allocate memory in static TLS block
```

This can only be fixed before the JVM starts (the dynamic linker reads it once, at process exec). Set it in the environment of whatever launches `java`:

```
GLIBC_TUNABLES=glibc.rtld.optional_static_tls=0x1000 java -jar yourapp.jar
```

`Api` detects this specific failure and rethrows a clearer error pointing here, instead of the bare `UnsatisfiedLinkError`. Not needed on Windows or macOS.
