# Phase benchmarks

Phase evaluates ordinary expressions eight points at a time using separate `[f64; 8]` arrays for the real and imaginary components. Expressions with `if` evaluate one point at a time so each point can take its own branch. The choice of layout is documented in the [non-SIMD comparison](non-simd.md).

Native release builds use optimisation level 3 throughout. Use `cargo build-wasm`
for the Typst plugin. It keeps Phase and the CBOR encoder at level 3, optimises
other dependencies for size and writes the plugin to the usual release path.

## Native core

```sh
just bench-native
just bench-native 600 20 > native-600.csv
just bench-native 2048 10 > native-2048.csv
```

The arguments are the side length of a square grid and the number of trials.
The defaults are 600 and 5. The benchmark runs in one native process on one
thread. It covers rational, polynomial, transcendental and conditional
expressions on Cartesian and polar grids.

| Stage | Timed work |
| --- | --- |
| `compile` | Parse the expression and parameter, build the evaluator and map its coefficients. This stage has no grid. |
| `grid` | Sample numerical rows, reusing a single row allocation. |
| `rgb` | Sample and colour a complete RGB8 image, including buffer allocation. |

Each case gets one untimed warm-up. Both grid stages reuse a compiled evaluator.
The CSV contains the median, sample standard deviation, millions of samples per
second at the median and every trial in milliseconds. A single trial leaves the
standard deviation blank. The RGB path colours batches directly, so subtracting
the grid time from the RGB time does not isolate colour conversion.

Use these timings to compare native builds. The Typst measurements below also
include process startup, Wasm loading and document export.

## Native PNG output

The release CLI rendered `(z^3 + 1) / (z^3 - 1)` on the default Cartesian
domain with one rendering thread on macOS arm64. Each size received one
warm-up followed by three fresh processes. Wall time includes process startup,
compilation of the expression, sampling, PNG encoding and file replacement.
Peak RSS covers the entire CLI process, measured with `wait4`.

| Size | Wall times (ms) | Median (ms) | Sample SD (ms) | Median peak RSS (MiB) | Full RGB8 size (MiB) |
| ---: | --- | ---: | ---: | ---: | ---: |
| 600² | 11.234, 11.058, 11.353 | 11.23 | 0.15 | 12.98 | 1.03 |
| 4096² | 307.464, 307.017, 313.951 | 307.46 | 3.88 | 13.05 | 48 |
| 8192² | 1122.522, 1114.930, 1126.515 | 1122.52 | 5.89 | 13.08 | 192 |

Streaming kept peak RSS close to 13 MiB across these sizes. The measurements
used restricted mode. To measure parallel scaling on a licensed machine, compare
`--threads 1` with higher limits at a fixed size and record the actual thread
count printed by the CLI. The decoded 600² PNG matched the Typst plugin's RGB
bytes, as did the 19 × 13 polar conditional and 9 × 3 pole fixtures.

## Typst plugin

```sh
just bench
just bench --workloads rational polynomial transcendental numeric-grid
just bench --workloads main.typ --runs 20 > main-times.csv
just bench --workloads numeric-grid --runs 20 > grid-times.csv
```

`just bench` builds the release Wasm and times the actual `main.typ`, three portrait fixtures and a numerical grid. The numerical fixture calls the production `eval` export on the same 600 × 600 rational function and reads the length of the returned CBOR. Each workload gets one warm-up and five timed compiles by default. Each compile starts a fresh Typst process. The runner shuffles workload order every round using seed 42. Its CSV contains the median, sample standard deviation, range endpoints and each trial in milliseconds. It requires Python 3, Typst and the project's Rust Wasm toolchain.

The second command runs only the checked-in fixtures, so it also works without
a local `main.typ`.

### Check plugin compatibility

Save the reference plugin before changing the code. Then rebuild and run the
[comparison fixture](compare.typ) from the workspace root.

```sh
cargo build-wasm --locked
cp target/wasm32-unknown-unknown/release/phase.wasm target/baseline.wasm
# Make the changes under test, then rebuild.
cargo build-wasm --locked
typst compile --root . --input baseline=/target/baseline.wasm benchmarks/compare.typ target/compare.pdf
```

The assertions compare RGB and CBOR bytes for seven grids and three sets of
explicit point evaluations. The compiled page is intentionally blank.

## Native and Wasm build separation

The comparison used commit `73dcbba` and the refactored workspace with the same
native benchmark harness on macOS arm64, rustc 1.102.0-nightly (65ce8611f),
Symbolica 3.0.2 and Typst 0.15.1. It measures the combined effect of the build
settings and code changes. Both builds used one thread for native evaluation.

| Workload | Grid | Before (ms) | After (ms) | Paired change | Faster pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native rational RGB | 600² | 5.574 ± 0.140 | 5.123 ± 0.099 | −8.70% | 20/20 |
| Native polynomial RGB | 600² | 5.125 ± 0.182 | 4.732 ± 0.078 | −7.23% | 20/20 |
| Native transcendental RGB | 600² | 10.750 ± 0.229 | 10.646 ± 0.158 | −1.08% | 13/20 |
| Native conditional RGB | 600² | 9.725 ± 0.180 | 8.864 ± 0.135 | −8.65% | 20/20 |
| Native rational RGB | 2048² | 63.450 ± 0.149 | 59.063 ± 1.606 | −6.95% | 6/6 |
| Native conditional numerical grid | 2048² | 68.296 ± 1.029 | 69.126 ± 1.351 | +1.52% | 1/6 |
| Typst portrait (`main.typ`) | 600² | 267.41 ± 4.24 | 269.90 ± 5.69 | +0.75% | 7/16 |
| Typst numerical grid | 600² | 456.18 ± 6.03 | 457.44 ± 4.00 | +0.19% | 7/16 |

All rows in the table use Cartesian grids. Times show median ± sample standard
deviation. Paired change is the median of `100 × (after / before − 1)` across
rounds. Each build ran first equally often in shuffled order (seed 20261210)
after one untimed pair. Each native process warmed up each case once before
timing it. Every Typst compile used a fresh process.

Large conditional numerical grids were slower in five of six pairs on both
coordinate systems. The median paired increase was 1.04% on the polar grid.
Both Typst changes were small compared with run-to-run variation. All 17
plugin output comparisons passed, and the example PDF was byte-identical.
[Individual timings and run order for all workloads](workspace-arm64.csv)

## Crate cleanup

On the Apple M3 Max with Typst 0.15.1, each of 36 matched rounds timed the portrait and numerical-grid workloads in fresh processes. The portrait had three configurations so the effect of removing the example's unused package imports could be measured independently. Each configuration received one warm-up. Within each workload, the runner balanced build order in blocks of six rounds and shuffled the workload order (seed 20261202).

| Workload | Build and document | Median (ms) | Sample SD (ms) | Median peak RSS (MiB) |
| --- | --- | ---: | ---: | ---: |
| `main.typ` | Plain-batching milestone | 290.40 | 7.83 | 69.88 |
| `main.typ` | Updated crate, original example | 290.54 | 6.96 | 69.91 |
| `main.typ` | Updated crate and example | 252.76 | 5.48 | 47.05 |
| Numerical grid | Plain-batching milestone | 503.39 | 7.66 | 90.41 |
| Numerical grid | Updated crate | 448.99 | 6.07 | 84.96 |

With the updated crate held fixed, removing the unused imports saved a median 35.39 ms within rounds and won all 36 comparisons. Holding the original example fixed, the updated crate was faster in 22 of 36 rounds, with a median paired saving of 2.18 ms. All three configurations produced identical RGB bytes for the 600 × 600 portrait.

The numerical export reuses one row while writing CBOR. The release profile optimizes `ciborium` and `ciborium-ll` for speed alongside Phase. The updated build returned identical CBOR bytes across the full grid, finished faster in all 36 rounds and saved a median 53.71 ms and 5.44 MiB within rounds. RSS measures the whole Typst process. The release Wasm grew by 5,027 bytes. [Individual timings, run order and peak memory](crate-review-m3-max.csv)

## Plain-batching milestone

On the Apple M3 Max with Typst 0.15.1, each of 36 matched rounds compiled the same `main.typ` once with each build. All builds used the mixed release profile and disabled Wasm SIMD128. After one warm-up per build, each block of six rounds used all six build orders in a shuffled sequence (seed 20261201).

| Build | Median (ms) | Sample SD (ms) | Sample variance (ms²) | Min–max (ms) |
| --- | ---: | ---: | ---: | ---: |
| Previous release, `wide-8` | 290.90 | 4.87 | 23.70 | 284.57–302.70 |
| Benchmark candidate, `component-8` | 289.46 | 5.63 | 31.71 | 283.38–305.27 |
| Plain-batching milestone | 290.53 | 5.51 | 30.40 | 284.34–309.30 |

The milestone was faster than the previous release in 17 of 36 rounds. Subtracting the previous release time within each round gave a median difference of +0.41 ms and an interquartile range of −4.35 to +4.59 ms. Against the benchmark candidate the milestone was faster in 18 of 36 rounds, with a median difference of +0.09 ms. In Excel, pivot by `round` in rows, `build` in columns and `elapsed_ms` in values to compare matched compiles. [Individual timings and run order](plain-batching-main-m3-max.csv)

All three builds produced identical RGB8 bytes for the full 600 × 600 portrait. The numerical and RGB exports also matched byte-for-byte on the Cartesian, polar and explicit-point fixtures, including partial batches, poles and mixed conditional branches.

## Original rendering comparison

The 600 × 600 portrait in `main.typ` went from **3.409 s to 0.294 s** on an Apple M3 Max, an **11.6× speedup**. These are median wall times for seven fresh Typst processes per version, interleaved in random order after one warm-up each. The measured ranges were 3.324–3.543 s and 0.285–0.295 s. The documents produced identical RGB bytes for all 360,000 pixels.

The original Wasm was built from commit `70be9a5`. The document received 9,001,803 bytes of CBOR, decoded 360,000 complex values, and computed the phase and HSV colour in Typst. The new `phase_rgb` export evaluates each batch and writes its pixels straight to a 1,080,000-byte RGB8 buffer. It visits rows from the highest imaginary coordinate down. The `eval` and `eval_points` exports still return complex values for callers that need numerical data.

Stopping the original document immediately after the plugin returned took 1.014 s. Decoding the CBOR took the cumulative time to 1.065 s, and computing all the phases took it to 1.396 s. Each figure is the median of four compiles. In the benchmark fixture, holding the four-lane kernel and the original size optimization fixed, moving the colour calculation and RGB packing into Rust reduced compile time from 3.360 s to 0.528 s.

## Evaluator width

Median times in milliseconds to evaluate each expression and compile its portrait to PDF, with Wasm SIMD128 disabled and Phase optimized at level 3.

| Expression | Scalar | 2 lanes | 4 lanes | 8 lanes |
| --- | ---: | ---: | ---: | ---: |
| `(z^3 + 1) / (z^3 - 1)` | 395.6 | 325.0 | 277.0 | **257.0** |
| `z^5 + (2 + 3𝑖)z - 1` | 373.2 | 306.7 | 265.0 | **244.3** |
| `exp(z) + sin(z)` | 647.1 | 594.6 | 554.4 | **546.4** |

For the rational function, sampling the grid alone took 276.1 ms with the scalar evaluator and 140.0 ms with eight lanes, including process startup. One Symbolica evaluator call processed a whole batch. The benefit was smaller for `exp(z) + sin(z)`, where the complex transcendental calls ran separately in each lane. The batched kernels in this comparison used `wide`.

## Wasm SIMD128

These paired runs held the eight-point batch size, release profile and Typst workload fixed.

| Portrait | SIMD128 enabled | SIMD128 disabled |
| --- | ---: | ---: |
| Rational | 283.3 ms | **257.0 ms** |
| Polynomial | 258.7 ms | **244.3 ms** |
| Transcendental | 574.1 ms | **546.4 ms** |

Eight-point batching still amortizes the evaluator's instruction dispatch when `wide` uses its portable implementation. All three portraits compiled faster with SIMD128 disabled on this Typst installation. SIMD128 is off by default for `wasm32-unknown-unknown` on the tested Rust toolchain.

### Run-to-run variation on `main.typ`

In the original seven compiles per build, SIMD128 off ranged from 284.5 to 295.0 ms (sample SD 4.49 ms). SIMD128 on ranged from 308.5 to 323.6 ms (sample SD 5.04 ms).

A second session compared the same eight-lane production builds with the mixed release profile. Each pair compiled the unmodified `main.typ` twice, back-to-back, in fresh Typst processes. After three warm-ups per build, each build ran first five times per block of ten pairs, in randomized order (seed 20261201). The preflight confirmed identical RGB pixels for both builds.

| Wasm SIMD128 | Runs | Median (ms) | Mean (ms) | Sample SD (ms) | Sample variance (ms²) | Min–max (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Disabled | 100 | 285.49 | 286.92 | 4.62 | 21.37 | 281.48–301.64 |
| Enabled | 100 | 309.93 | 311.01 | 4.83 | 23.33 | 303.54–326.23 |

Enabling SIMD128 increased compile time in all 100 pairs. The median within-pair increase was 23.81 ms. The middle half of the increases ranged from 20.94 to 28.15 ms, and the smallest was 4.87 ms. These measurements cover the 600 × 600 rational portrait on the M3 Max with Typst 0.15.1. [Download the paired timings and run order](main-simd128-pairs-m3-max.csv)

The follow-up measured scalar loops and plain Rust arrays with SIMD128 disabled throughout. It compares memory layouts, complex arithmetic and batch width independently on the production rendering path. [Non-SIMD benchmarks](non-simd.md)

## Compiler settings

The initial compiler comparison held Wasm SIMD128 enabled, as in the original project.

| Optimization level | Rational RGB-to-PDF, 8 lanes | Benchmark Wasm size |
| --- | ---: | ---: |
| `z` throughout | 473.1 ms | 9.52 MiB |
| `3` for Phase, `z` for dependencies | 276.0 ms | 9.62 MiB |
| `3` throughout | 274.4 ms | 15.68 MiB |

Optimizing every dependency saved 1.6 ms on this fixture with SIMD128 enabled. The modules in the table include all four evaluators. A separate comparison on the actual `main.typ` used production modules and included the document's imports.

| Production build | Wasm size | Median compile time |
| --- | ---: | ---: |
| Original four lanes and Typst colouring | 9.46 MiB | 3,408.9 ms |
| Eight lanes, SIMD128 enabled, Phase at level 3 | 9.52 MiB | 315.2 ms |
| Eight lanes, SIMD128 disabled, Phase at level 3 | **9.65 MiB** | **293.7 ms** |
| Eight lanes, SIMD128 disabled, all crates at level 3 | 15.68 MiB | 310.7 ms |

The initial release profile optimized Phase for speed and dependencies for size. In the SIMD128-disabled production comparison this saved 6.03 MiB and 17.0 ms per compile. All four production builds produced the same embedded image.

## How the original measurements were collected

Each case received one untimed warm-up. The runner shuffled the cases in each round with a fixed seed. Times included Typst and Wasm startup, expression parsing, sampling and PDF export. Cargo builds finished before timing. All four kernels shared one module per profile, giving them the same Wasm loading cost. A preflight compared each renderer's bytes with Typst's HSV conversion on a 19 × 13 grid. The rational workload also checked the production renderer against the four-lane reference across the full 600 × 600 image.

The odd-sized grid includes the exact zero at `z = -1`, where phase is undefined. The scalar and SIMD evaluators can return different signs of floating-point zero there, which `atan2` distinguishes. Comparing each renderer with its own numerical values tests the colour conversion at that point. The production renderer also matched the original at that zero.

| Output | Work performed |
| --- | --- |
| `grid` | Build the complete numerical grid, return an empty buffer, and export a blank page. |
| `rgb` | Evaluate and colour directly into RGB8, then embed the image in a PDF. |
| `reference` | Evaluate four lanes at a time, encode the grid as CBOR, and run the original Typst colour calculation. |

The measured environment used macOS 27.2.1 arm64, Typst 0.15.1, rustc 1.102.0-nightly (65ce8611f) and Symbolica 3.0.2. All timed portraits use the PDF target and the 600 × 600 Cartesian grid on `[-1.5, 1.5]²`. The benchmark fixture has no package imports. The direct comparison of `main.typ` above includes its original imports. The CSV contains the individual runs, medians and ranges. [Download the measurements](results-m3-max.csv)
