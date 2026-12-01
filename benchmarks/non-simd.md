# Non-SIMD evaluators in Typst

Eight points per evaluator call gave the shortest compile times on the 600 × 600 rational portrait. With Phase's complex arithmetic, ordinary `[f64; 8]` arrays beat the previous release's `wide` fallback in 77 of 150 matched confirmation rounds. The median paired differences in the two sessions were +0.06 ms and −0.54 ms. Phase subsequently adopted the `component-8` approach. The tables below identify the old `wide-8` build as the release control.

## What changed at eight points per batch

These are median compile times in milliseconds from the same 16 randomized rounds per workload. All four plugins ran scalar Wasm instructions. The first two ran the same Rust code for complex multiplication, division and integer powers. Only the real-component storage and its element-wise operations changed.

| Implementation | How it evaluates eight points | `main.typ` | Polynomial | `exp(z) + sin(z)` |
| --- | --- | ---: | ---: | ---: |
| `wide-8` (release) | Phase arithmetic on two portable `wide::f64x8` values | 284.0 | 238.0 | 541.5 |
| `component-8` | Phase arithmetic on two ordinary `[f64; 8]` arrays | 284.7 | 238.2 | 537.4 |
| `interleaved-8` | Symbolica scalar complex operations on `[Complex<f64>; 8]` | 350.1 | 309.6 | 541.7 |
| `split-8` | The same scalar complex operations with separate real and imaginary arrays | 351.3 | 305.7 | 545.2 |

On the rational portrait, keeping the layout split and changing the arithmetic reduced the median from 351.3 to 284.7 ms. Changing only the component storage from `wide` to plain arrays gave similar times. The transcendental workload showed a smaller spread across implementations. All four compute the complex sine and exponential separately for each point.

## Independent confirmation on `main.typ`

Each suite screened the candidates, then timed the release and the two fastest challengers on the real document in fresh rounds. A win means the challenger finished in less time than the release in the same round. A positive paired difference means the challenger took longer. SD and variance are sample statistics.

| Suite | Implementation | Runs | Median (ms) | Mean (ms) | SD (ms) | Variance (ms²) | Median paired difference (ms) | Wins vs release |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Layouts | Release | 90 | 283.48 | 285.11 | 5.28 | 27.83 | — | — |
| Layouts | `split-8` | 90 | 352.20 | 354.41 | 10.83 | 117.20 | +67.15 | 0/90 |
| Layouts | `split-16` | 90 | 346.95 | 349.92 | 7.03 | 49.47 | +64.93 | 0/90 |
| Components | Release | 90 | 282.99 | 286.91 | 9.07 | 82.31 | — | — |
| Components | `component-8` | 90 | 283.73 | 286.85 | 8.28 | 68.60 | +0.06 | 43/90 |
| Components | `component-16` | 90 | 333.53 | 335.76 | 9.39 | 88.11 | +48.70 | 0/90 |
| Widths | Release | 60 | 283.39 | 287.23 | 9.54 | 90.92 | — | — |
| Widths | `component-8` | 60 | 286.23 | 288.10 | 10.64 | 113.19 | −0.54 | 34/60 |
| Widths | `component-4` | 60 | 303.17 | 306.57 | 8.18 | 66.90 | +20.36 | 3/60 |

In the components suite, the middle half of the paired differences for the eight-point plain array ran from −4.78 to +4.77 ms. The one-point Symbolica evaluator took a median 414.7 ms in the layouts screening, compared with 284.9 ms for that session's release control.

## Batch width with identical arithmetic

The widths suite used the same Phase arithmetic with ordinary real arrays at every width. Over 21 screening rounds of `main.typ`, batching reduced compile time through eight points. The release control took 287.3 ms in these rounds.

| Points per batch | 1 | 2 | 4 | 8 | 12 | 16 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Median compile time (ms) | 405.2 | 352.8 | 306.8 | **285.6** | 320.3 | 328.2 |

Larger arrays also cost time on this document. In the separate components suite, the median was 336.9 ms at 32 points, 474.7 ms at 64 and 470.2 ms at 128. The transcendental workload behaved differently. The 8-, 16- and 32-point component arrays were within 1.3 ms of each other in screening. The independent confirmation rounds covered `main.typ` only.

## How the comparison was run

The machine was an Apple M3 Max running macOS 27.2.1, Typst 0.15.1, Rust 1.102.0-nightly and Symbolica 3.0.2. Each kernel had its own release Wasm with Phase at optimization level 3 and dependencies at `z`. The release control used the default build. The experimental modules selected one implementation at build time. Every module passed Binaryen validation with SIMD and relaxed SIMD disabled.

Before timing, each build compiled each workload once. The runner extracted the RGB images from the PDFs and compared their bytes with the release control. Timed rounds started a fresh Typst process and included plugin loading, parsing, numerical evaluation, colouring and PDF export. Cargo builds and image verification finished before timing started. The rational portrait used an unmodified copy of `main.typ`, including its package imports. The polynomial and transcendental portraits used the 600 × 600 benchmark fixture and the same `phase_rgb` entry point.

The layouts suite screened 12 kernels over 12 rounds per workload. The components suite screened eight kernels over 16 rounds per workload. The widths suite screened seven kernels over 21 rounds on `main.typ`. Every kernel occupied each position equally often within its workload and stage. The confirmation stages used separate random seeds from screening. The CSV contains all 1,683 measured compiles across 21 distinct kernels. In Excel, filter by `suite`, `stage` and `workload` before comparing `elapsed_ms`. The `round` column matches observations across kernels. [Individual timings and run order](non-simd-m3-max.csv)
