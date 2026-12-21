# Tasks

**TASK-009 · Approved for implementation with CLI dependency changes deferred.** The [proposal](proposal.md) summarises the decisions. The [design](design.md) gives the algorithms, examples, costs and migration order. Each stage includes its own regression checks. Keep the current specs in force during review.

## 1. TASK-009 · Approve scope and capture the baseline

- [x] 1.1 Record explicit maintainer review of the [shared](specs/phase-portraits/spec.md), [CLI](specs/cli-rendering/spec.md) and [Typst](specs/typst-plugin/spec.md) contracts, pixel migration, interfaces, defaults, test targets and deferred companion work in Backlog. Confirm approval to implement before changing source.
- [x] 1.2 Record approval or revisions for CLI-only JSON decoding and Clap help wrapping. Check the approved dependency list against design section 8 before editing manifests.
- [x] 1.3 Follow the OpenSpec apply instructions and check the current task, callers, existing changes and test baseline. Record the revision, toolchain, licence mode and any existing failures.
- [x] 1.4 Before any code or dependency changes, preserve the release CLI, WASM, raw RGB and numerical CBOR fixtures. Run the existing native, PNG and full Typst workloads from the benchmark guide. Verify saved hashes, environment, timing boundaries, peak RSS and raw trial CSV.

## 2. TASK-009 · Migrate ordinary pixels and preserve numerical evaluation

- [x] 2.1 Add independent expected coordinates for Cartesian and polar images, odd, even, rectangular, singleton and very tall regions. Demonstrate the expected difference from the current endpoint renderer while retaining numerical endpoint tests.
- [x] 2.2 Add the raster transform in `sampling` and route ordinary full and regional renders through centre coordinates. Verify asymmetric bounds, exact odd-axis zero, orientation, extreme finite spans and the five-centre example.
- [x] 2.3 Separate floating colour from RGB8 rounding and implement exceptional precedence. Test all signs of zero, NaN, infinity, mixed pairs, very small finite values and existing hue-rounding boundaries.
- [x] 2.4 Migrate the region oracle, CLI polar tests and WASM pixel fixtures together using the design's independent expectations. Verify out-of-order strips, empty and invalid buffers, huge single-row reads and the restricted 257 × 347 case.
- [x] 2.5 Check the current plugin against independently expected Cartesian and polar RGB bytes in Tytanic. Retain `benchmarks/compare.typ` for like-for-like builds.
- [x] 2.6 Update grid, rendering and WASM export Rustdoc. Explain sampling and migration in Inside Phase. Verify ordinary calls with the release CLI and all three existing exports through Typst.

The dedicated two-plugin migration test and a separate ordinary RGB reference are deferred. DRAFT-001 covers rendered PNG comparisons once the Typst library can compose figures.

## 3. TASK-009 · Prepare selections and styles in phase-core

- [ ] 3.1 Add typed selections, styles, resolved quality, immutable prepared settings and indexed option errors. Test absent, empty, conflicting, malformed and non-finite inputs before evaluation. Compile the public Rust example.
- [ ] 3.2 Implement count, offset, wrap, unreduced spans and inclusive phase bounds. Check 0°, 15°, 300° to 60°, 360°, 450° and 720° plus generated whole-turn and idempotence properties.
- [ ] 3.3 Implement lazy geometric, arithmetic and explicit modulus lookup. Compare against a small enumerating oracle on generated positive intervals. Verify powers of two, altered references, extreme ratios and bounded work near zero.
- [ ] 3.4 Merge repeated selections, retain nominal band spacing and resolve shared styles by signed priority and then declaration order. Test omitted and explicit zero against negative and positive priorities, reversed red and blue lists, overlapping generated and explicit levels and nearby distinct moduli.
- [ ] 3.5 Implement forward shading and independent line and band controls. Check filtered and compressed intervals, the 350° wrap, isolated 1, the 1.2 midpoint, the gap before 2 and the final 4 to 8 band. Add matching selection and ramp examples to the book.

## 4. TASK-009 · Resolve geometry and colour

- [ ] 4.1 Gather complex samples in bounded rows through the existing evaluator. Compare scalar conditionals and batched results to direct evaluation at widths 1, 7, 8, 9 and 19. Verify padded lanes never contribute.
- [ ] 4.2 Implement fixed area samples and bounded global subdivision. Count probes on smooth, ambiguous and adversarial cells, assert the selected budget and verify geometry probes leave colour weights unchanged.
- [ ] 4.3 Resolve positive phase rays and modulus crossings. Check `z`, `z²`, the 179° cut, antipodes, tangencies, absent levels and the difference between a tiny missed loop and a resolved loop.
- [ ] 4.4 Add plateau, invalid neighbourhood, uncertainty and critical-point handling. Compare the step and steep crossing, shifted saddle and reference rational map with 9 and 12 levels. Check four resolved arms and no fabricated stroke.
- [ ] 4.5 Compute distance coverage, independent fading, compositing and final rounding. Test crossing priority, coverage and declaration ties, single opacity, narrow strokes, independent fading at different priorities, full contrast, disabled families and exceptional area blends. At a crossing, compare zero coverage, opacity or visibility with a tiny positive alpha. Check that shading survives when every stroke is transparent. Verify exact ordinary output for empty selections.
- [ ] 4.6 Produce standard, preview, uniform and dense reference comparisons for the design's identity, rational, isolated and crowded examples. Document the sampling limits and show the provisional jump, threshold and quality choices for visual review.

## 5. TASK-009 · Integrate regions and native streaming

- [ ] 5.1 Derive overlap from maximum resolved width and stencil support. Check clipped edges, origin, single rows, angular seam rotation, `z − 1`, 360°, 450°, 720° and nonperiodic radial edges.
- [ ] 5.2 Implement rolling coverage rows and bounded accumulation blocks with checked reservations. Verify constant live-row bounds as height grows, including a stroke wider than one strip and a final partial strip.
- [ ] 5.3 Route prepared full and region calls through the same engine. Verify byte equality for every partition of small images, reversed requests and the 600 × 144 join between rows 71 and 72. Retest unchanged destinations on invalid input.
- [ ] 5.4 Add the configurable native stream and retain ordinary wrappers. Test ordered writes, interruption on writer failure, buffer recycling and actual worker limits in restricted and available licensed modes. Document RGB strip versus working storage.

## 6. TASK-009 · Expose equivalent native and Typst requests

- [ ] 6.1 Add strict version 1 input mapping and boundary default resolution. Round-trip independent `priority` and `fade` fields within styles. Verify that omitted and false style fading agree and leave default strokes and shading on. Check mixed styles within one family and reuse a fading style across families. Reject fading fields outside the style map. Test missing, unknown and duplicate fields, invalid styles, unsupported versions and equivalent explicit and omitted defaults.
- [ ] 6.2 Confirm the dependency deferral with unchanged manifests, lockfile and native and `wasm32-unknown-unknown` feature trees. Check that native CLI dependencies stay outside the release plugin.
- [ ] 6.3 Add render shorthand and angular parsing with existing Clap features. Test 45° equivalent units, negative values, full spans, selector and preset conflicts, help output, unchanged input domain flags and the ordinary command. Defer inline JSON.
- [ ] 6.4 Stream configured PNGs through the existing safe destination handling. Decode fixtures against native RGB and test no-clobber, successful replacement and preserved destinations on parse, render and output failure. Run the README CLI examples.
- [ ] 6.5 Add `phase_rgb_with` and strict fifth-argument decoding. Test raw length, ordering, invalid CBOR, trailing data, unrepresentable sizes and exact empty-selection equivalence. Check the plugin's size diagnostic with a guaranteed dimension product overflow, without exhausting memory or hard-coding an allocation ceiling. Build the release plugin and exercise all four exports from Typst.
- [ ] 6.6 Supply runnable Typst constructors, reusable styles and combined defaults. Check that omitted and empty contours stay ordinary and that `contours: auto` and `default-contours()` encode the same ordered selections. Test empty and single-element `levels` arrays in both families and reject scalar numbers and angles with helpful corrections. Compile ordinary, styled and bounded examples. Reuse one style across families, check its encoded priority and fading, reject bare helper angles and confirm a 450° interval survives encoding. Check that invalid resolution arguments and calculation errors have clear messages. Verify the corrected call renders.
- [ ] 6.7 Publish paired Rust, CLI and Typst recipes and interpretation notes in the book. Verify each recipe from a clean output directory, including preset equivalence and notation for priority, fading, shading, zoom and exceptional samples.

## 7. TASK-009 · Verify integration and present evidence

- [ ] 7.1 Compare native, decoded PNG and real Typst results for the complete design matrix. Record exact fixture checks, differences by location and channel, analytic width and position errors, visual panels at fixed print size and the zoom pair. Resolve unexplained discrepancies.
- [ ] 7.2 Repeat the saved baseline workloads and measure enhanced variants separately. Include full Typst compiles at the 1200 × 1200 default to review its cost once enhanced portraits work. Verify equivalence before speed comparisons. Report raw CSV, mean, median, sample variance and deviation, p5, p95, range, peak memory, plugin size, active rows, actual evaluations, overlaps and workers.
- [ ] 7.3 Review the working tool's visual and performance evidence with the maintainer. Revisit [the transition to zero](design.md#6-compose-one-pixel) by inspecting a guide crossing a higher-priority ring as opacity or crowding makes it fully transparent. Check for a sudden gap or reappearance and record whether the rule needs adjustment. Hold shading fixed and compare identical views near zeros and poles with style fading on and off. Revisit whether fading should stay off by default and where the transition should occur. Record the decision on default budgets, isolated bands, unresolved jumps, tolerances and any follow-up. Revalidate any changed settings across both interfaces.
- [ ] 7.4 Run `cargo nextest run --workspace --locked`, `cargo build-wasm --locked`, the real Typst fixtures, `just build-docs` and `openspec validate add-enhanced-portraits --type change --strict --no-interactive`. Record results and unavailable checks in Backlog.
- [ ] 7.5 Review the final diff for scope and API compatibility. Match TASK-009 AC 1 to approval and contracts, AC 2 to examples and ordinary regressions, and AC 3 to target, benchmark and documentation evidence. Check only verified criteria through the Backlog workflow and report remaining limitations.

## Workflow follow-up

- Keep archive and finalisation separate from implementation approval. After authorisation, review and merge the proposed deltas once through the archive workflow, update the plugin purpose and run `openspec validate --all --strict --no-interactive`.
- Refresh moved references through Backlog, run `backlog doctor`, and record the final summary and status through the finalisation workflow.
