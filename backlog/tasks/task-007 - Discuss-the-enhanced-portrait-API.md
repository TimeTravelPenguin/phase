---
id: TASK-007
title: Discuss the enhanced portrait API
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:24Z'
updated_date: '2026-12-13T08:42:48Z'
labels:
  - discussion
  - api
  - level-sets
milestone: m-1
dependencies:
  - TASK-006
references:
  - openspec/specs/typst-plugin/spec.md
  - openspec/specs/cli-rendering/spec.md
  - crates/wasm/src/lib.rs
  - crates/cli/src/render.rs
  - benchmarks/portrait.typ
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: spike
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
How would a user express the level sets they want and recognise them in the result? Typst currently calls a raw plugin export, while native users can render a PNG from the CLI. Discuss which public surfaces should support the feature and what should be easy on each. A Typst package is planned in DRAFT-001. The public syntax, package design and compatibility choices remain open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The discussion compares user-facing examples for the agreed use cases, including ordinary calls and deliberate level selection. It identifies the affected surfaces and any differences between them.
- [x] #2 The record covers how users could communicate values and units, distinguish families, and understand empty, equivalent or invalid choices. Optional styling and defaults are explicitly discussed or deferred.
- [x] #3 The maintainer can review the alternatives, compatibility impacts and remaining questions without committing to a rendering algorithm.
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
Exploratory discussion only. Start with an estimate of 14 questions, one at a time, showing the current number and updated total.

1. Establish which controls belong in Typst, the CLI and the public Rust API. Check compatibility with the existing four-argument plugin export and ordinary CLI calls.
2. Compare examples for an ordinary portrait, the combined defaults and explicit contours. Work through units, bounds, empty selections, combinations, styling and validation using the mathematical choices from doc-002.
3. Record the preferred examples, alternatives and unresolved questions. Keep rendering algorithms in TASK-008 and implementation in TASK-009.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Question 1/14 — Portrait features

Support the same portrait features through Typst and the CLI. Authors should be able to reproduce a portrait from either interface using the other. The native CLI serves bulk generation (TASK-010) and faster rendering, especially at high resolutions. The planned Typst package (DRAFT-001) will use the WASM plugin and provide figure layout, including axes and colour bars. See doc-002 for the discussion and remaining questions.

Question 2/14 — Figure composition

Feature parity covers the raster portrait. Typst composes the publication figure with vector axes and text alongside the raster image. Leave standalone decorated CLI output for possible future work.

Question 3/14 — Importing CLI portraits

For both single and bulk renders, support a companion file for each PNG. Typst loads that file to locate the image and obtain the actual domain and colour settings used for that render, including resolved defaults. This keeps the figure independent of subsequent edits to the source configuration. The file format remains open. Defer checksum generation and verification.

Exploratory checksum test, 13 December 2026 (retained for future reference)

On macOS arm64 with Typst 0.15.1, read a TOML record and load the PNG once as bytes. Compare a 10 cm PDF image with and without checking the SHA-256 digest using @preview/digestify:0.2.0. One warm-up per variant and 24 pairs of fresh compiles per size, with balanced order shuffled using seed 42, a cached package, system font discovery disabled and a fixed creation timestamp. The PNGs came from Phase's WASM renderer via Typst at 72 ppi for (z³ + 1)/(z³ − 1) over [−1.5, 1.5]². Symbolica could not acquire a thread permit for the native renderer. The timings exclude rendering those source images.

- 600², 104,409 bytes. Median compile time 17.36 ms unchecked and 25.30 ms checked. Median paired increase 7.94 ms.
- 4096², 1,727,216 bytes. Median compile time 254.01 ms unchecked and 370.63 ms checked. Median paired increase 116.94 ms. Python hashlib on the same in-memory bytes took 0.55 ms per native SHA-256 hash. This is a reference measurement, not a CLI benchmark.
- Every checked PDF matched the corresponding unchecked PDF byte for byte. Swapping the PNG or adding a PNG comment failed verification. Changing only the domain in the TOML record passed. A PNG digest alone cannot verify axis bounds or the freshness of a project configuration.
- If checksums are revisited, recheck incremental costs. Typst watch failed to detect edits in this environment, even for a plain text control. See benchmarks/typst-png-checksum-arm64.csv for the raw PDF, read-only and native hashing trials.

Question 4/14 — Public Rust API

Design phase-core for direct use as a standalone Rust library. This makes the responsibilities of the core, CLI and WASM plugin easier to reason about. Publication remains undecided.

Question 5/14 — Typst portrait function

Use one portrait function for ordinary and enhanced portraits. Omit enhancements for an ordinary portrait. Provide constructor functions for structured Typst arguments so authors can build and reuse settings without assembling dictionaries by hand. The example names and shorthand forms remain open.

Question 6/14 — Composable contour constructors

Give phase and modulus selections independent constructors. Authors can combine them in a single array, including multiple selections from one family. An explicit highlight can emphasise the unit contour in a geometric family. Draw shared levels once. Names and argument spelling remain illustrative.

Question 7/14 — Combined default contours

Provide a convenience constructor that returns an array containing the two default selections. Authors can spread the array to add a highlight. The working name is phase.default-contours(). Omission still produces an ordinary portrait.

Question 8/14 — Typst angular units

Require native Typst angle values for phase levels, offsets and angular bounds. Convert them to radians in the package before calling the plugin. Preserve the full span of the bounds. A local Typst check confirmed that converting 450deg yields 5π/2 radians.

Question 9/14 — CLI phase angles

Accept optional deg and rad suffixes for phase contour levels, offsets and angular bounds. Interpret bare numbers as radians. Convert to radians while retaining the angular span. This choice concerns output phase and leaves the existing polar sampling arguments unchanged.

Question 10/14 — CLI flags and project files

Keep flags focused on common requests. Use the structured project configuration proposed in TASK-010 for advanced combinations, even for a single plot. Preserve the full range of portrait features across the CLI as a whole. The sample flags and TOML are illustrative. File format, schema and invocation remain open.

Question 11/14 — Reusable contour styles

Use a dedicated style constructor, provisionally named phase.contour-style(). Pass the resulting style to phase or modulus selections. Authors can reuse the same appearance across selections and figures while choosing the mathematical levels independently.

Question 12/14 — Overlapping styles

Draw a shared contour once. An explicit highlight takes precedence over an ordinary style. Among selections of equal priority, the last declared style wins for the shared level.

Question 13/14 — Selection validation

Accept at most one selection method per constructor. Phase uses count or explicit levels. Modulus uses ratio, step or explicit levels. Omission uses the requested family's defaults. Explicitly empty levels select nothing. Reject conflicting methods and direct the caller to combine separate selections.

Question 14/14 — Compatibility and approval

The maintainer regards the whole existing implementation as a proof of concept. Any component or interface may be replaced if needed, including the CLI, Rust library and WASM exports. There is no blanket requirement to preserve signatures or add wrappers. Present a complete implementation plan and obtain explicit maintainer approval before implementing a replacement. No specific change was authorised. Recorded this rule in AGENTS.md for future discussions.

Verification and scope

- AC 1. Compared the ordinary and customised Typst and CLI examples in doc-002 and the Rust alternatives with the current core signature, plugin export, benchmark caller and CLI examples. DRAFT-001 covers figure composition.
- AC 2. Reviewed defaults, empty and explicit levels, equivalent angles, invalid inputs, style precedence and overlapping selections against TASK-006. Checked 0°, 90°, 360° and 450° in Typst 0.15.1. All four Typst example blocks compiled against a temporary module with stub constructors. This checks syntax and argument composition only.
- AC 3. Reviewed the existing RGB8 and four-input plugin contracts, impacts on callers, the exceptional-colour proposal, TASK-010's compatibility criterion and open choices. No rendering algorithm was selected. TASK-008 covers rendering alternatives.
- All 12 local links and images in doc-002 resolved. Rechecked the reported PDF compile medians against the 144 timing records. The checksum experiment remains exploratory, with limitations recorded under question 3.
- This task covers discussion and documentation only. No changes to executable code, dependencies, performance, tests or OpenSpec contracts. The code style, build, target execution and performance regression checks do not apply. No implementation has been approved.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Completed all 14 interface questions. Recorded shared raster features for the CLI and Typst, Typst figure composition, the public Rust library, contour selection and styling, and per-image metadata in doc-002. Checked examples with Typst stubs, verified angle conversions and links, and reviewed compatibility against current contracts. Any proof-of-concept component may be replaced after a complete implementation plan and explicit maintainer approval. Exact signatures and formats remain open. TASK-008 will explore rendering alternatives.
<!-- SECTION:FINAL_SUMMARY:END -->
