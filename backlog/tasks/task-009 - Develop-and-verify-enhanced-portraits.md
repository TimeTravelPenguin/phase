---
id: TASK-009
title: Develop and verify enhanced portraits
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:37Z'
updated_date: '2026-12-17T12:41:40Z'
labels:
  - rendering
  - level-sets
milestone: m-1
dependencies:
  - TASK-007
  - TASK-008
references:
  - openspec/specs/phase-portraits/spec.md
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
  - crates/core/tests/regions.rs
  - crates/wasm/src/tests.rs
  - crates/cli/tests/render.rs
  - openspec/changes/add-enhanced-portraits/proposal.md
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This is a place to track future delivery once the mathematical examples, public API and internal trade-offs have been reviewed together. The maintainer has requested planning only. Do not infer approval from the existence of this task or completion of its dependencies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An explicitly reviewed scope and a linked OpenSpec change identify the intended behaviour, affected interfaces, examples and exclusions before implementation.
- [ ] #2 The approved examples render the intended levels and handle the agreed edge cases. Tests and visual comparisons verify the result and continued ordinary portrait behaviour.
- [ ] #3 Verification covers native and WASM compatibility, targeted performance and memory checks, and user documentation showing how to reproduce and interpret the examples.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 All acceptance criteria have been satisfied and verified.
- [ ] #2 Changes have been reviewed for correctness, maintainability and consistency with existing conventions.
- [ ] #3 Relevant tests have been added or updated, and all applicable tests pass.
- [ ] #4 Compatibility with native and WASM targets has been verified where applicable.
- [ ] #5 Relevant documentation, examples and OpenSpec specifications have been updated where applicable.
- [ ] #6 Performance-related changes are supported by reproducible benchmark results where applicable.
- [ ] #7 Outstanding limitations, unresolved questions and follow-up work have been documented.
- [ ] #8 A final summary records the outcome, significant decisions and verification results.
- [ ] #9 All new or modified code matches style requirements and is appropriately documented.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Implement the reviewed renderer, Rust API, CLI shorthand and Typst support. Preserve numerical sampling. Follow the [design](../../openspec/changes/add-enhanced-portraits/design.md) and [checklist](../../openspec/changes/add-enhanced-portraits/tasks.md), deferring all CLI dependency changes and advanced JSON input. Verify examples, performance and memory before final review.

Review each coding step with the maintainer. Revise Inside Phase and verify its rendered examples alongside each implementation change.

After steps 2.5 and 2.6, review the proposed Typst API with the maintainer before starting 3.1. Walk through ordinary, combined and highlighted portraits, constructor arguments, defaults, units and diagnostics before deciding how to represent selections and styles in Rust. Treat the local helpers in 6.6 as prototypes. Revisit the full design when implementing the Typst library in DRAFT-001.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Prepared add-enhanced-portraits for review against TASK-006 through TASK-008 and the TASK-010 boundary. The proposal flags the ordinary coordinate and exceptional-colour changes, interface additions, CLI dependency requests and provisional rendering defaults. Strict change and workspace validation passed. No implementation, dependency change or archive has been approved. Review is pending.

Maintainer approved implementing the renderer and existing interfaces, deferring CLI dependency changes. Proceed with the reviewed pixel migration, enhanced Rust API, native streaming, CLI shorthand and configurable Typst export. Defer inline JSON, serde_json and Clap wrap_help changes. Keep manifests and lockfile unchanged. No archive approved. Baseline at 83267e8, rustc 1.102.0-nightly, Typst 0.15.1. All 49 pre-change tests passed when rerun with Symbolica thread permit access after a sandbox denial.

The maintainer requested a restart. The implementation has been rolled back to the pre-coding baseline. All 49 original tests pass. Wait for the maintainer to restart. Explain the purpose and algorithm for each proposed change, walk through the code and check understanding before proceeding. Give the maintainer a chance to review and approve each step.

Resumed with a reviewed PixelGrid boundary. Completed sampling steps 2.1 and 2.2. All seven coordinate tests failed on the endpoint renderer at f0d942e and passed after both image entry points switched to PixelGrid. The nine grid checks and the partition, thread and invalid-buffer tests pass. Workspace nextest ran 72 tests with 68 passing. Four endpoint-based expectations remain for separate review in step 2.4, covering the reversed numerical grid, huge single-row region, CLI polar PNG and WASM portrait binding. No expected values were changed. The locked WASM build and wasm32 test check passed. Temporary Typst checks against the saved pre-integration plugin found identical CBOR for seven eval cases and three eval_points cases. Four independent RGB checks passed including the walkthrough bottom row and the two polar examples. Rustfmt, private Rustdoc, the mdBook build and strict change validation passed. Inside Phase now explains the row loop and the failing image comparisons. Awaiting maintainer review before changing fixtures or colour handling.

Step 2.4, independent strip reference only. Reproduced the old 1 × 1 mismatch before replacing the reversed numerical grid in crates/core/tests/regions.rs. The test computes centres from the domain edges, evaluates the explicit coordinates and shares the existing colour conversion. Both full and reverse-assembled renders match the reference byte for byte in all 30 cases. Workspace nextest ran 72 tests with 69 passing. The huge single-row, CLI polar and WASM portrait fixtures still expect endpoint colours and remain separate review steps. Rustfmt, wasm32 compilation of the region test, the locked plugin build and Typst RGB checks passed. Inside Phase now explains the helper and the 9 × 7 example. Typst confirmed the bottom centre at byte 174. The book built and 105 chapter links and anchors passed browser checks.

Step 2.4, tall-image test. Reproduced the old first-row colour failure. The test now requests both end rows at usize::MAX height before comparing colours, resets the three-byte buffer to 42 between requests and checks [240, 255, 0] and [240, 0, 255] exactly. The focused test and all five region tests passed. Workspace nextest ran 72 tests with 70 passing. The CLI polar and WASM portrait expectations remain for review. Rustfmt and the wasm32 check for the region tests passed. Inside Phase explains the overflow, colours and buffer reuse. The book built and the offline browser checked 111 links and anchors.

Step 2.4, CLI polar PNG. Reproduced the endpoint mismatch before checking the full 3 × 3 image as three rows of RGB triples. At +60°, 0° and −60° the identity function gives yellow, red and magenta. Two borrowed slices expose all 27 expected bytes in image order. Grouped the CLI and region tests for readability. The focused test and all 17 CLI integration tests passed. Workspace nextest ran 72 tests with 71 passing. Only the WASM portrait binding test still expects endpoint colours and awaits separate review. Formatting, the wasm32 region test check, the locked plugin build and four Typst RGB checks passed. Inside Phase explains the angles, radii and byte comparison. The book built and 117 links and anchors passed offline browser checks. TASK-017 tracks named constants for numerical CLI arguments.

Step 2.4, WASM portrait tests. Split the binding test into Cartesian, polar and invalid-resolution cases with a private render_identity helper. With the old endpoint predictions, both image tests failed independently and both error checks passed. The centre predictions now match all 18 Cartesian and 6 polar bytes. All 74 locked workspace tests passed, including the region, tall-row and restricted 257 × 347 checks. The wasm32 test build check, locked plugin build, four RGB assertions in the local Typst smoke document, rustfmt, WASM test Clippy and strict OpenSpec validation passed. Inside Phase now covers the helper, both colour derivations and the error variants. The book built and 127 links and anchors passed the offline browser check. Marked 2.4 complete. No production changes. The permanent Typst migration fixture is still a separate step.

Step 2.3, finite colour regression tests only. Split the original combined test into rounding, finite extremes and current exceptional outputs. Preserved every existing case. Added the point just left of the positive imaginary axis and equal components at the smallest positive subnormal and largest finite f64. All three tests passed with phase_color unchanged. Independent Typst HSV calculations matched all four finite expectations, including blue just below 67.5 and red exactly 127.5. All 76 locked workspace tests passed. Rustfmt, core test Clippy, wasm32 core test compilation, the locked plugin build and four Typst RGB assertions passed. Inside Phase documents the inputs, rounding and independent checks. The book built and 134 links and anchors passed offline browser checks. Step 2.3 remains open for floating RGB and exceptional precedence.

Step 2.3, RGB representation review. A local array and a private struct both carry three f64 channels without a heap allocation. The struct can separate normalised colours from running sums. Reviewed the cached rgb 0.8.53 (MIT, optional bytemuck enabled by default) and palette 0.7.7 (MIT or Apache-2.0, requires palette_math and palette_derive). Both expose writable channels and would still need a local boundary to preserve finite values in [0, 1] and the existing Typst rounding convention. Recommend retaining the current dependency set on native and WASM. No plugin size or speed change assumed. Inside Phase describes the proposed alternatives and the worked area-average example. The book built and 139 links and anchors passed. The representation is awaiting review.

Step 2.3, revised crate review. Typst 0.15.1 itself uses palette for f32 HSV to sRGB (crates/typst-library/src/visualize/color.rs) and its published lockfile lists 0.7.6. This makes a private wrapper around palette::Srgb<f64> worth comparing with local fields. Consider reusing its f32 conversion and Mix, widening before compositing. Keep classification and final byte rounding in Phase. The palette 0.7.7 f64 to u8 path rounds ties to even (src/stimulus.rs lines 161–177). For half of a red byte, Typst calc.round and Phase give 1, whereas that rule gives 0. strict-num can validate individual channels but leaves conversion to Phase. Before adding any dependency, review a comparison of bytes, native and Typst performance and release plugin size with minimal features. No trial or dependency change approved. Inside Phase covers the decision and example. The book built and 146 link and anchor checks passed, including five external references verified separately.

Step 2.3, local floating RGB. The maintainer chose private named f64 channels. Defer palette and other new dependencies until a concrete need justifies revisiting them. Rgb::from_phase preserves the existing f32 hue sectors and exceptional colours. Rgb::new checks the channel range in debug builds. Rgb::to_rgb8 performs final scaling and rounding. Tests cover the exact half-red fraction at i and the half-byte tie. All five colour tests and all 78 workspace tests passed. Three CLI PNGs matched the baseline byte for byte (Cartesian, reciprocal, polar). In Typst four phase_rgb outputs matched the saved pre-refactor plugin, including a near-90° case. Four independent RGB predictions also passed. The release plugin grew from 9,715,559 to 9,715,953 bytes. Rustfmt, core Clippy, private Rustdoc, wasm32 test compilation and the locked plugin build passed. Inside Phase traces i through both methods. The book built and 146 link and anchor checks passed. Exceptional classification remains open for review.

Step 2.3 complete. The private SampleValue classifier checks infinity before NaN, then both components for zero. Only ordinary outputs reach the hue calculation. The signed zero, infinity and undefined colour tests all failed on the old code before passing alongside the finite cases. Added a grey-fraction check and a native property test for bitwise preservation of ordinary outputs. All 82 workspace tests passed. At the origin the CLI and Typst gave red for z + 1, black for z, white for 1/z and grey for sin(1/z). Only the centre pixel changed for 257 × 347 identity and 65 × 65 reciprocal renders. The 3 × 4096 polar image was identical. Seven eval and three eval_points CBOR comparisons with the previous plugin were byte-identical. The locked plugin grew by 284 bytes. Wasm32 test compilation, private Rustdoc, formatting, core Clippy, Typst assertions and strict OpenSpec validation passed. Updated the Inside Phase evaluation, testing and contour chapters. The book built and 150 link and anchor checks passed. Contour interpolation, styling and area averaging remain future steps.

Step 2.3 follow-up. SampleValue::colour selects Rgb::BLACK, Rgb::WHITE and Rgb::GREY. A private const fn takes one byte and sets all channels to the corresponding fraction, preserving 128/255 for grey. All 82 workspace tests passed. The release WASM hash was identical before and after the refactor. All 17 like-for-like Typst comparisons passed, as did the independent RGB checks, formatting, core Clippy, private Rustdoc and wasm32 test compilation. Updated Inside Phase and checked the rendered book, including 152 links and anchors. For step 2.5 a one-off Typst check against the pre-migration plugin confirmed identical numerical CBOR for the 3 × 2 identity grid and a top-left blue byte changing from 64 to 98. The separate migration fixture is proposed for review.

Step 2.5, Cartesian test. The maintainer chose Tytanic for Typst regression tests. Tytanic 0.4.1 matches Typst 0.15.1 and runs as a development tool without adding dependencies to the WASM plugin. Added tests/portrait/cartesian/test.typ as a compile-only test. It checks all 18 channel values for the 3 × 2 identity portrait against independently predicted pixel-centre colours. In an isolated root the saved pre-migration plugin failed the same assertion with 64 instead of 98 in the first blue channel. After cargo build-wasm --locked the test passed by name and via tt --root . run. All 82 workspace tests passed with the required Symbolica thread permission. Updated Inside Phase with the invocation, CBOR arguments and readable assertion. The book built and 157 link and anchor checks passed. The two-plugin migration check and new ordinary RGB reference remain open.

Step 2.5, test recipe. Added just test-typst to build the locked plugin before running Tytanic. Both the default suite and just test-typst portrait/cartesian passed. An unknown test name reached Tytanic and its error propagated through just. Updated Inside Phase and verified the book build and 158 links and anchors.

Step 2.5, polar test. Added tests/portrait/polar/test.typ for the 1 × 2 identity portrait over radii [1, 2] and angles [0, π/2]. Its six expected bytes check the 67.5° and 22.5° centres in image order. The core coordinate test checks radius separately. With the saved endpoint plugin in an isolated test root the assertion failed as expected with [128, 255, 0, 255, 0, 0]. The current locked WASM build passed just test-typst portrait/polar and both tests passed just test-typst. Updated Inside Phase with the focused command and how to recognise endpoints and reversed rows. The book built and 161 link and anchor checks passed. The numerical migration comparison and new ordinary RGB reference remain open.

Step 2.5 review. Defer the dedicated Tytanic migration test that would require a historical WASM binary. Keep the existing Cartesian and polar checks against independently predicted RGB bytes, the numerical binding tests and benchmarks/compare.typ for like-for-like builds. Both Tytanic tests passed with the current plugin. The previous one-off comparison found identical 81-byte eval responses on the 3 × 2 identity grid. The separate ordinary RGB reference remains open. DRAFT-001 covers visual PNG comparisons once the library can render figures. Updated Inside Phase and the OpenSpec migration plan. Strict change validation, the book build and 164 links and anchors passed.

Step 2.5 complete for the agreed scope. The maintainer also deferred saving a standalone ordinary RGB reference. Both that reference and the two-plugin migration test are outside the current checklist. Keep the two Tytanic assertions on the current build. DRAFT-001 records the planned PNG comparisons.

Step 2.6, sampling guidance and interface verification. Corrected the README endpoint and singleton guidance, added migration notes and traced one asymmetric pixel in Inside Phase. The locked release CLI produced all four README examples at the expected sizes. For seven small portraits the decoded RGB8 bytes matched phase_rgb through Typst, including Cartesian and polar samples, zero, infinity and NaN. With the identity on [2, 6] × [−4, −2] at 1 × 1, eval returned 2 − 4i while the centre 4 − 3i produced [255, 0, 157]. Verified the 1 × 3 numerical grid and eval_points order including a repeated point. Both Tytanic tests, strict OpenSpec validation, the book build and 165 link and anchor checks passed. Rustdoc remains for separate review.

Step 2.6, core Rustdoc. Documented Grid construction, numerical endpoints, cell centres, RGB allocation and region validation. Inside Phase traces the six bytes of row 2..3 in a 2 × 3 image and explains when a buffer can have partial results. Typst confirmed the last six bytes at offset 12. The maintainer restored a shorter README. Preserved it and directed detailed sampling and migration guidance to the book in the project instructions and change plan. Public and private Rustdoc built with strict link checks. Formatting, 82 workspace tests, locked WASM build, both Tytanic tests, strict OpenSpec validation and the book build passed. Checked 168 book links and anchors. The release WASM hash was unchanged. WASM export documentation remains for review.

Step 2.6 complete. Documented the three WASM exports, CBOR arguments, numerical order, pixel centres, return formats and error categories. The Inside Phase example compiled against the rebuilt plugin and verified nested eval rows, a flat eval_points result with a repeated point and raw phase_rgb bytes. Checked the errors for integer point pairs, zero width, reversed bounds and a malformed expression. All 82 workspace tests and both Tytanic tests passed. The locked release WASM remained 9,716,237 bytes. Only three source line numbers changed, and the existing comparison fixture found all 17 output pairs byte-identical. Public and private Rustdoc link checks, formatting, strict OpenSpec validation, the book build and 170 book link and anchor checks passed. The README was untouched. Pause for the agreed Typst API review before step 3.1.
<!-- SECTION:NOTES:END -->
