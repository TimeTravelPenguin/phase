---
id: TASK-013
title: Test render partitions and numerical comparisons
status: Done
assignee:
  - '@codex'
created_date: '2026-12-14T03:47:40Z'
updated_date: '2026-12-14T03:54:22Z'
labels:
  - quality
  - testing
dependencies: []
references:
  - crates/core/tests/regions.rs
  - crates/core/src/evaluation/tests.rs
type: enhancement
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer approved host-only proptest and approx after the crate review in TASK-012. A fixed set of strip heights misses arbitrary splits, and floating-point assertions need to preserve the existing tolerance and special cases.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Generated row partitions match the full RGB8 image byte for byte, including out-of-order regions.
- [x] #2 Numerical comparisons have explicit tolerances, NaN and infinity treatment, without relaxing existing assertions.
- [x] #3 Native checks run and host test dependencies leave the Typst plugin dependency tree unchanged.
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
- [ ] #10 For non-trivial code changes, the task or linked design explains the choice between local code, existing dependencies and suitable new crates.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Generate bounded strip partitions with shrinking. Check polar radius with a relative-only tolerance across scales and keep the existing finite and exceptional-value fixtures intact. Verify targeted tests, the workspace and the release plugin against the baseline.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Use proptest 1.12.0 (MIT or Apache-2.0, October 2026 release) with std only. Unlike a seeded loop it shrinks failing partitions and replays regressions. The host test tree adds rand 0.10, chacha20 and getrandom 0.4 alongside the existing versions. No fork or timeout machinery. Reuse already locked approx 0.5.1 (Apache-2.0, num-traits) for explicit finite tolerances without a second version. Keep exact RGB, non-finite handling and independent fixtures. See https://docs.rs/crate/proptest/1.12.0 and https://docs.rs/crate/approx/0.5.1.

Generated Cartesian and polar row partitions are rendered backwards and compared with full RGB8 output. The integration test persists failures beside regions.rs. The polar identity check uses zero absolute epsilon and four machine epsilons of relative error for radii from 2^-900 to 2^900. An absolute floor could hide a lost small value, as recorded in TASK-012. Both tests passed with PROPTEST_CASES=1024 each. The existing branch-cut, pole, extreme-ratio and region tests passed. The release plugin feature tree and 9,714,837 bytes matched baseline exactly. The workspace had 54 passes and only the pre-existing five_pixels_sample_the_centres_of_their_cells failure. Formatting and Clippy passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added host-only property tests for strip assembly and polar magnitude. Existing RGB and special-value checks are unchanged. Both properties passed 1,024 cases each and the plugin is byte-identical. The independent pixel-centre test was already failing before this work.
<!-- SECTION:FINAL_SUMMARY:END -->
