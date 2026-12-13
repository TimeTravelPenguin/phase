---
id: TASK-008
title: Explore rendering enhanced portraits
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:24Z'
updated_date: '2026-12-13T10:11:06Z'
labels:
  - discussion
  - rendering
  - level-sets
milestone: m-1
dependencies:
  - TASK-006
references:
  - crates/core/src/rendering/portrait.rs
  - crates/core/src/rendering/colour.rs
  - crates/core/src/execution/native.rs
  - crates/core/tests/regions.rs
  - crates/core/src/execution/mod.rs
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: spike
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase currently maps each evaluated value to an RGB8 colour. Different moduli can give identical colours. What information does the enhancement need, at what stage, and with what effect on sampling, region boundaries and memory? Explore alternatives independently of public syntax.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The review relates proposed behaviour to the existing evaluation, sampling, rendering and output boundaries on native and WASM, including what information is available at each point.
- [x] #2 Examples expose likely failure modes such as false lines at a phase wrap, zeros or poles, discontinuities, polar seams, and joins between independently rendered strips.
- [x] #3 The record compares accuracy, extra evaluations, memory and end-to-end costs, identifies tests with known mathematical outcomes and lists assumptions that need verification before choosing an approach.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 All acceptance criteria have been satisfied and verified.
- [x] #2 Changes have been reviewed for correctness, maintainability and consistency with existing conventions.
- [x] #3 Relevant tests have been added or updated, and all applicable tests pass.
- [x] #4 Compatibility with native and WASM targets has been verified where applicable.
- [x] #5 Relevant documentation, examples and OpenSpec specifications have been updated where applicable.
- [x] #6 Performance-related changes are supported by reproducible benchmark results where applicable.
- [x] #7 Outstanding limitations, unresolved questions and follow-up work have been documented.
- [x] #8 A final summary records the outcome, significant decisions and verification results.
- [x] #9 All new or modified code matches style requirements and is appropriately documented.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Rendering discussion only. Start with an estimate of 12 questions, one at a time. Use the examples from doc-002 and keep public syntax separate.

1. Trace grid coordinates, complex samples and colour conversion through native strips and the Typst plugin. Compare the current endpoint grid with the reference illustration’s pixel centres.
2. Compare rendering from individual values, neighbouring samples and additional evaluations. Check isolated shading, line width, crowding, highlights and false contours against known examples, including non-holomorphic functions.
3. Examine polar seams, single-sample axes, partial batches and independently rendered strips. Compare memory and evaluation counts and identify what to measure in native renders and full Typst compiles.
4. Record evidence, trade-offs and outstanding checks for TASK-009. Leave implementation and contract changes for separate review.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Initial investigation before Question 1/12

Grid samples both endpoints of each multi-sample axis. A single sample uses the lower bound. Numerical rows ascend. Portraits reverse those rows, retaining the same coordinates. The evaluator visits complex values in batches of eight with padding excluded from the output, or individually for conditionals. Both portrait paths call phase_color while the complex values are available. After conversion to RGB8, modulus cannot be recovered.

The CLI streams RGB8 strips to its PNG encoder, targeting 128 KiB per worker with at least one complete row. The plugin returns the full RGB8 buffer. The separate numerical exports return complex values via CBOR. The region tests compare strips rendered in reverse order with a full image and exercise partial batches.

Checked the existing WASM build from Typst using z on [−2, 2]² at 5 × 5. The middle row from eval has real coordinates −2, −1, 0, 1, 2. The last two pixels from phase_rgb both equal [255, 0, 0], though only 1 lies on the unit circle. Calling eval_points at the five pixel centres instead gave −1.6, −0.8, 0, 0.8, 1.6. At radius 1 over [−π, π] the two endpoint rows represent the same direction, with imaginary components of opposite sign around 1.22 × 10⁻¹⁶. These are observations about the existing plugin. No sampling convention has been chosen for new portraits.

Question 1/12 — Portrait bounds

The maintainer prefers the domain bounds to be the outer edges of the raster for both ordinary and enhanced portraits. With one sample per pixel, use the pixel centre. On [a, b] with N pixels the centre of pixel i is a + (i + 1/2)(b − a)/N for zero-based i. A single pixel uses the midpoint. Retain the endpoint-inclusive grid for numerical evaluation, including its lower-bound rule for a single sample. This would change the portrait contract and existing reference pixels. No implementation is authorised.

Example for Question 2/12 — A crossing and a jump

Checked the existing Typst plugin with eval_points on the real axis at 0, 0.25, 0.5, 0.75 and 1. The expression z + 1/2 returned 0.5, 0.75, 1, 1.25, 1.5. The conditional if(z, 3/2, 1/2) returned 0.5, 1.5, 1.5, 1.5, 1.5. With adjacent centres at 0 and 1, the samples agree at both centres. Only the first expression attains modulus 1. A midpoint sample distinguishes these cases. A finite sample set cannot rule out every possible jump or missed crossing.

Question 2/12 — Adaptive sampling

The maintainer favours selective extra evaluations with a bounded refinement depth. Investigate discontinuity detection separately. The depth, refinement criteria and any uniform base sampling remain open.

The discussion compared f(z) = z + 1/2 and g(z) = if(z, 3/2, 1/2). Start with 25 centres at the integer coordinates from −2 through 2 on both axes. Halve the grid spacing twice, either everywhere or only in cells whose corner moduli span 1, including equality. Reuse coincident samples. Uniform refinement used 289 distinct points per function. Adaptive refinement used 110 for f and 57 for g. Both refinements produced the same interpolated contours in these examples. The estimate approached the true circle for f. For g the false diamond shrank but persisted, with its positive real intercept moving from 0.5 to 0.125. These are illustrative sample counts, not timing results or proposed defaults. A contour wholly inside a cell could evade this refinement rule.

Example for Question 3/12 — Unresolved crossings

Using the existing WASM eval_points in Typst, h(z) = 3/2 − exp(−256z) and g both returned 0.5, 1.5, 1.5, 1.5, 1.5 at real inputs 0, 0.25, 0.5, 0.75 and 1 after rounding. At ln(2)/256 ≈ 0.0027076061740622863 the plugin returned 1 for h and 1.5 for g. Along this segment h genuinely crosses modulus 1 while g skips it. A policy for ambiguous crossings at the refinement limit remains open.

Question 3/12 — Unresolved crossings

The maintainer provisionally favours A. Suppress a suspected false line if bounded refinement leaves the crossing uncertain. Keep B, drawing the estimated line anyway, as a possible override to evaluate with hands-on comparisons. The override and the final default remain open until the behaviour can be tried. No detection rule, threshold or interface was chosen.

Illustration for Question 4/12 — Shading at a jump

Compare two maps with the same input phase. For nonzero z with radius r and angle θ, the first modulus is 1 + 0.2 tanh(k(r − 1)), with k = 2 + 510 max(0, sin θ)^6. The second jumps at radius 1 from 0.8 inside to 1.2 outside. Only the first has a unit contour. As an illustration, flag a crossing when neither of two radial probes at 1 ± δ comes within 0.1 of unit modulus. For δ = 1/512 the first map loses about 14% of the circle under A. At δ = 1/2048 the full circle returns. The second map remains flagged everywhere for both spacings. B draws both circles.

With directional shading from the sampled modulus alone, the jump still changes brightness from 1 to about 0.837 across the circle under A. This follows the reference logarithmic ramp starting at 0.75 with ratio exp(π/6). The comparison uses known geometry to illustrate the policies and makes no claim about the reliability of a general detector.

Question 4/12 — Shading at a discontinuity

Use A provisionally. If Phase suppresses an uncertain contour stroke, retain the directional shading computed from each actual sample. The maintainer considers this an unusual edge case and wants to revisit it once a working renderer is available. In TASK-009, compare the jump and steep continuous example at preview and print sizes with strokes suppressed, both with and without local shading suppression. Check whether readers mistake the remaining brightness edge for a genuine contour or see a distracting gap where shading was suppressed. Revisit the Question 3 override at the same time. Neither choice is final.

Question 5/12 — Single modulus contour

The maintainer prefers a line with directional shading by default for a single explicit modulus level. Keep a line without shading available as a less common choice. For z and 1/conj(z), the unit circle and phase colours agree away from the origin. The shaded band extends outwards for z and inwards for 1/conj(z).

Checked the illustrative pair at 384 × 384 using 2 × 2 subpixel centres, bounds [−2, 2]² and [−4, 4]², and ratios 1.25, exp(π/6) and e. Line-only pixels matched between the maps. At the geometric midpoints of the isolated bands the brightness matched the corresponding full-family illustration. No extra stroke appeared at the far edge of either isolated band. These comparisons use known geometry. Repeat them against the working renderer.

Illustration for Question 6/12 — Explicit phase contours

For z, a single 350° ray shades forward through 0° to 20°. Adding 10° compresses the first band to 20° of angular width. The second runs from 10° to 40°. Checked equivalent starts of −10° and 350°, continuity through 0°, and full brightness at the unselected ends of the bands. The illustrative brightness at 0° is 13/15 with one ray and 0.9 with both. Checked the three appearance choices in full and cropped views.

Question 6/12 — Single phase contour

The maintainer prefers line and directional shading by default for explicit phase contours as well as modulus contours. Retain independent styling controls for the two families.

Illustration for Question 7/12 — Fading across resolutions

Compare z^6 and 1/z^6 on [−2, 2]², with 12 phase levels and modulus ratio exp(π/6). Both have 72 rays and local spacing πr/36 for radius r in pixels. The reference half-width of 0.007 input units scales in pixels with resolution. Keep all levels fixed. Compare full contrast with two ways of fading ordinary lines and shading towards the phase colours. Use a smooth cubic transition between the two thresholds.

At 128 × 128 both examples of fading use spacings from 2 to 4 pixels. At 256 × 256, A keeps 2 to 4 pixels and B doubles the thresholds to 4 and 8 pixels. At unit radius, local spacing rises from about 2.79 to 5.59 pixels. The retained contrast rises from about 35% to 100% under A and remains about 35% under B. These are illustrative settings.

Checked the computed portraits for both functions at both resolutions with 1 × 1, 2 × 2 and 8 × 8 subpixel centres. The two fading variants matched byte for byte at 128 and differed at 256 in all cases. At both sizes, outer samples retained full contrast and inner samples showed the underlying phase colours under both fading rules. Inspected the z^6 comparisons at 2 × 2. This illustration uses the known geometry and does not measure renderer performance.

Question 7/12 — Fading across resolutions

The maintainer chose B as the working default. When the resolution increases for the same domain, aspect ratio and physical figure size, scale the spacing thresholds with the resolution so the apparent extent of fading is preserved. Revisit this with a working renderer. In TASK-009, compare a Typst preview and a higher-resolution CLI image at the same physical size. Check for detail lost unnecessarily near zeros and poles. The threshold values and transition curve remain open.

Illustration for Question 8/12 — Unequal spacing between families

For z on [−2, 2]² at 320 × 320 with 3 × 3 samples per pixel, compare two ways of fading ordinary contours. A uses the local spacing within each family for its lines and shading. B applies the smaller visibility factor to both. The illustrative transition is 5 to 10 pixels at this resolution. For radius r in pixels, use r times the angular step in radians and r times the natural log of the modulus ratio as local spacings.

With 96 rays and modulus ratio exp(π/6), the spacings at the unit circle are about 5.24 and 41.89 pixels respectively. Only A keeps the circle clearly visible. With 12 rays and ratio exp(π/48), A preserves the rays amongst crowded circles. Checked the illustrative images in both directions. With 12 rays and ratio exp(π/6), the two images matched byte for byte. No contours were highlighted in this comparison.

Question 8/12 — Independent fading

The maintainer chose A. Compute visibility separately for phase and modulus using the local spacing within each family. Apply it to the corresponding lines and shading. Crowded rays should leave clearly separated rings visible, and vice versa. Individually highlighted contours retain the exemption agreed in TASK-006.

Illustration for Question 9/12 — Polar seam

For f(z) = z − 1 at input angle 0°, the output has phase 0° for radius greater than 1 and 180° for radius less than 1. At radius 1 the output is zero. For input angle 180° every radius maps to a negative real value. A raw angular difference across the negative real axis could invent a 0° contour.

With a 360-row pixel-centred view of [0°, 360°], the top and bottom centres are 359.5° and 0.5°. Checked these points through the existing Typst eval_points export. At radius 0.5 their principal output angles were approximately −179.50° and 179.50°. At radius 1.5 they were −1.50° and 1.50°. Only the second pair straddles the positive real ray.

The illustration uses the known geometry with radius from 0 to 2. Shifting the [−180°, 180°] portrait by half its height gives the [0°, 360°] view. The illustrative eight-row stroke at 0° splits into four rows at each edge. Checked both phase levels and the shifted image bytes. This is an example for review, not a test of an enhanced plugin.

Question 9/12 — Polar edges

The maintainer agrees that opposite angular edges act as neighbours when the displayed span is a positive whole number of turns. Split a stroke on that seam naturally between the edges. Keep the edges independent for other spans, including a full turn plus a fractional turn. Never wrap the radial axis. This concerns input geometry. Output phase stays periodic on every domain. Test 360°, 720°, partial and 450° views, including independent strips at the seam. Floating-point recognition of whole turns remains to be specified.

Illustration for Question 10/12 — A critical crossing

For f(z) = (z − 1)/(z² + z + 1), the imaginary part is y(3 − |z − 1|²)/|z² + z + 1|² away from the poles. Near z = 1 − √3, the real axis and the circle |z − 1| = √3 both map to negative reals. The derivative vanishes at their crossing, but f is finite and nonzero there. In the existing Typst plugin, eval_points returned approximately −2.15470054 at the saddle. Checked seven points along the two branches, including the saddle. All had negative real parts and imaginary parts below 1e−12 in absolute value. The imaginary signs alternated around four nearby quadrants.

The comparison uses the exact branches within a 1.44 × 1.44 crop around the saddle. A keeps their strokes continuous with a single opacity at the crossing. B applies the previous illustrative fade to the distance to the other branch and leaves a gap. This is an illustrative comparison. Detection of true crossings from finite samples remains to be verified.

Question 10/12 — Preserve crossings

The maintainer chose A. Keep both branches of a genuine crossing continuous, with a single application of stroke opacity at their intersection. The convergence of the branches at a saddle is insufficient reason to fade them. Distinguish a confirmed crossing from genuinely crowded levels and from the unresolved discontinuities in Question 3. A vanishing derivative alone cannot make this distinction. Check the rational saddle, a constant region with no line through its interior and a near miss in TASK-009.

Example for Question 11/12 — Independent strips and sample storage

At 600 × 144 the native 128 KiB RGB8 target gives two 72-row strips. With the proposed centre sampling, f(z) = z over [1, 2] × [−1, 1] has its 0° contour precisely at their join. The existing Typst eval_points export confirmed positive real parts and imaginary parts +1/144 and −1/144 across all 1,200 samples of rows 71 and 72. Searching for adjacent samples inside each strip alone misses this crossing. Test assembled bytes against a full render, including reversed and single-row requests, partial batches, the polar seam and different worker counts. Preserve invalid-range and untouched-buffer guarantees.

One illustrative method keeps three reusable complex rows per worker and reads a neighbouring row beyond each interior edge. Use global coordinates and deterministic local refinement so results are independent of job order. This model assumes one sample per pixel before refinement, two f64 components per sample, and a one-row neighbourhood. Wider strokes or more distant probes may need more context. A sequential pass can reuse rows across joins.

At 4096² a full field is 256 MiB of complex samples alone. Three rows take 192 KiB per worker. Independent 10-row jobs with one extra row per interior edge use 120 KiB of RGB8 per worker and repeat 818 rows across 409 joins, or 3,350,528 extra samples (19.97%). At 64 rows per job, RGB8 costs 768 KiB per worker and 63 joins repeat 516,096 samples (3.08%). These are calculated examples, excluding evaluator workspaces, adaptive samples, codecs and host storage. The existing WASM portrait output alone is another 48 MiB at 4096². It can use a sequential pass internally. No elapsed-time claim or strip size decision is implied.

Question 11/12 — Bounded working memory

The maintainer chose A. Prefer reusable rolling rows and bounded local sampling for enhanced portraits. Accept some repeated evaluations at region boundaries. Retain byte-for-byte agreement between independent regions and the corresponding full render on the same target with the same settings. A full complex grid must not be required. The number of rows, strip sizes and reuse across workers remain to be tested. The plugin still needs room for its complete RGB8 result.

Context for Question 12/12 — Quality defaults across targets

A 600 × 600 portrait needs 360,000 base evaluations for one sample per pixel or 1,440,000 for 2 × 2 before any adaptive probes or repeated boundary work. Sample counts do not translate directly into elapsed time. Ordinary expressions use batches of eight and conditionals use scalar evaluation. Grouping additional points, inactive lanes and the fraction of pixels needing refinement matter.

For context, doc-001 reports median fresh process times of 12.14 ms for a single-threaded CLI PNG and 267.04 ms for the full Typst plugin-to-PDF compile at 600² on revision 1918a67. These are historical ordinary portraits with different end-to-end costs. They neither isolate plugin evaluation time nor predict enhanced rendering performance. TASK-007 calls for reproducible portraits across interfaces. Whether the default quality settings should match is a separate question.

Question 12/12 — Quality defaults at the boundaries

The maintainer chose A provisionally. Start with the same quality defaults in the CLI and Typst. Each interface supplies its defaults at the boundary, so they can be adjusted there after trying both workflows. Pass the resolved settings into shared rendering. An explicit lower-cost preview is an option to evaluate. No preset, sample count, refinement threshold or cross-target byte guarantee was chosen.

Review and verification

- AC 1. Traced Grid, visit_samples, visit_row, phase_color and the full and regional portrait paths. Reviewed scalar conditionals, batch padding, image order, native worker strips, PNG output, numerical CBOR and the complete WASM RGB8 buffer. The rendering review in doc-002 records what must remain available before colour conversion.
- AC 2. Verified the discussion illustrations with local calculation and interaction checks. Used the current Typst plugin to check grid coordinates, identical RGB8 at different moduli, jumps and steep crossings, the phase wrap, polar edges, the saddle and both rows at a strip join. At the origin, 1/z returned (+∞, NaN) and the ordinary plugin produced red. Settle the mixed exceptional-value rule during contract review.
- AC 3. Compared neighbouring samples, uniform and adaptive sampling, analytic derivatives and storage choices. Verified the example row counts, memory arithmetic and zoom widths. Checked the 1 to 1.2 compressed logarithmic band midpoint, the gap before 2, and four unit-modulus samples of z^6 for a highlight test. Separate actual evaluation counts, native PNG performance and full Typst compile times in future trials. All enhanced-render costs here are estimates. No enhanced renderer has been measured.
- All twelve questions are recorded. All 19 links and image references in doc-002 resolved. Checked the nine interactive illustrations, the signed documentation changes, whitespace and Backlog diagnostics. This spike changed records and contributor guidance only. No production code, dependency, public contract or benchmark changed. Rust tests, rebuilds, OpenSpec changes and performance regression runs do not apply to this discussion.
- Revisit suspected discontinuities, shading, fading at print size and boundary defaults with a working tool. Verify stroke widths, highlight precedence, numerical tolerances, refinement limits, memory bounds and target parity with real renders. TASK-009 still requires a complete reviewed plan and explicit approval before implementation.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Completed the 12-question rendering review in doc-002. The working direction uses pixel-centred portraits, bounded adaptive sampling, independent contour fading and reusable rows. The CLI and Typst initially supply matching quality defaults. Checked nine illustrations, existing Typst exports, analytical examples, memory estimates and documentation links. The discontinuity policy, fading thresholds, quality defaults and mixed non-finite colours need further review. No implementation or contract change was approved.
<!-- SECTION:FINAL_SUMMARY:END -->
