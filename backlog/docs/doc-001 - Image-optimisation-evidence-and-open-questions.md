---
id: doc-001
title: Image optimisation evidence and open questions
type: other
created_date: '2026-12-12T06:34:45Z'
updated_date: '2026-12-12T06:39:44Z'
tags:
  - image-optimisation
  - benchmarks
---
# Lossless image optimisation

**For discussion · 12 December 2026**

The revised plan still needs review. The measurements below describe one build. No encoder, representation, dependency, setting, interface or performance threshold has been agreed.

For milestone m-0, start with the review in TASK-002. TASK-003 and TASK-004 cover native and Typst evidence respectively. TASK-005 tracks what to do with the results. DRAFT-004 keeps the separate SVG question available for later discussion.

## What should improve for the user?

A CLI user may render a large file once and care about storage or peak memory. A Typst author may care more about the time between an edit and a preview, or about the final PDF. Which workloads matter most? What trade-offs would justify a new option, changing a default, or leaving a target alone?

## Evidence worth retaining

On 11 December, revision `1918a67` rendered `(z^3 + 1) / (z^3 - 1)` on an Apple M3 Max. Typst was 0.15.1. Native rendering reported one thread in restricted mode. Each process case had a warm-up and 32 timed fresh launches in balanced order. The square used Cartesian bounds [−1.5, 1.5] on both axes. The wide case used real bounds [−8/3, 8/3] and the same imaginary bounds.

| Workload | Median ms | p95 ms | Median peak RSS MiB | Output bytes |
| --- | ---: | ---: | ---: | ---: |
| CLI to PNG, 600 × 600 | 12.14 | 13.34 | 13.04 | 322,896 |
| CLI to PNG, 1200 × 675 | 19.93 | 21.12 | 13.08 | 507,090 |
| Plugin through Typst to PDF, 600 × 600 | 267.04 | 276.21 | 44.91 | 171,307 |
| Plugin through Typst to PDF, 1200 × 675 | 526.95 | 533.70 | 50.14 | 233,308 |
| External Oxipng 10.2.1 on the existing square PNG, preset 2, one thread | 382.17 | 394.12 | 14.68 | 62,000 |

- The original square PNG, the smaller PNG and raw plugin output all gave a byte-identical 171,307-byte PDF. The 382.17 ms measures a separate PNG reprocessing command. Direct encoding and in-plugin compression remain unmeasured.
- Both rasters used 1,530 distinct RGB triples. An exact indexed PNG can contain at most 256 colours. Rounding colours to fit would change pixels. Other fixtures may have fewer colours.
- The release plugin measured 9,714,767 bytes. RSS covers the whole process. Guest-only peaks, cache hits, invalidated recompiles and licensed multicore scaling remain open. The watch probes observed only initial compilation.
- The historical comparison used one machine and one expression for full runs. Recheck the unchanged build under comparable conditions before comparing candidates.

The earlier plan floated compression and filtering settings in the existing writer, direct encoding, a separate optimiser, exact palettes on eligible fixtures and alternative plugin output. These are comparisons to discuss. The CLI already uses `png` with `Compression::Fastest`. Oxipng was an external benchmark, and using it in Phase would introduce a dependency. Recheck target support and the Typst plugin environment before assuming that a native result transfers to WASM.

## Questions for the review

| Area | Questions to resolve |
| --- | --- |
| Native output | How much smaller or faster is useful at typical and large sizes? What memory growth, latency or extra dependency would be acceptable? Can output stay streamed? |
| Typst | What happens to cold and repeat compile times, module size, result transfer, decoding, memory and PDF bytes? How does a stored image compare with a fresh plugin call? |
| Representation | Are any real images eligible for exact indexing? Does the cost of finding out pay off? Would an alternative to raw RGB8 justify another public interface? |
| Product | Would a user ever need a control? Which defaults, if any, should differ by target? Which proposals should be dropped? |

## Evidence needed for a later decision

- Preserve existing interfaces and rendering behaviour. Keep optimisation lossless unless explicitly configured otherwise. Compare dimensions, every decoded RGB byte, orientation, colour interpretation and displayed size. Keep CLI failure safety, numerical exports and the existing plugin contract in view.
- Compare like inputs and builds. Record versions, features, expression, domain, resolution, requested and actual threads, trial order, cache state, output hashes, peak memory and failures. Include contrasting functions, polar and rectangular grids, edge sizes and large renders. Which cases, sample sizes and tolerances should decide the result?
- Export individual observations and summaries as Excel-readable CSV. Include counts, means, medians, sample variances and standard deviations, relevant percentiles and uncertainty for paired comparisons. The December summary used p05, p25, p75 and p95 with Excel's inclusive interpolation. Keep failed and missing observations distinguishable from zero. A smaller PNG alone cannot establish a Typst benefit.
- Treat enhanced colouring or added samples as separate changes to the input raster. Recheck representative enhanced fixtures if that work proceeds. Neither milestone requires the other to ship.

## Where to resume

The December review is saved as `phase-image-optimisation-revised-plan.md`, alongside `phase-image-baseline-raw.csv` and `phase-image-baseline-summary.csv`. The original `phase-image-optimisation-plan.md` predates repository inspection. The revised plan contains proposed thresholds and experiment details for discussion. The raw file has 256 timed process runs, 640 native core observations and four diagnostics.

- [CLI writer](../../crates/cli/src/render.rs) uses `Render::write_png` and the existing `png` dependency. [Native execution](../../crates/core/src/execution/native.rs) streams full-width strips via `stream_phase_rgb`.
- [Plugin exports](../../crates/wasm/src/lib.rs) include `phase_rgb`, which returns packed RGB8. [Typst portrait fixture](../../benchmarks/portrait.typ) displays those bytes. [Export comparisons](../../benchmarks/compare.typ) cover numerical and image calls.
- [Benchmark notes](../../benchmarks/README.md), [process runner](../../benchmarks/run.py) and [native harness](../../crates/core/benches/native.rs) describe the existing measurements. Revisit the [CLI](../../openspec/specs/cli-rendering/spec.md) and [plugin](../../openspec/specs/typst-plugin/spec.md) contracts when discussing changes.
