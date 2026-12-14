---
id: TASK-014
title: Explain native render decisions on request
status: Done
assignee:
  - '@codex'
created_date: '2026-12-14T03:47:40Z'
updated_date: '2026-12-14T03:54:42Z'
labels:
  - cli
  - diagnostics
dependencies: []
references:
  - openspec/changes/add-render-diagnostics/proposal.md
type: enhancement
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users see the final thread count but cannot tell which limit applied. The maintainer approved tracing and tracing-subscriber for opt-in native diagnostics following the review in TASK-012.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opt-in stderr diagnostics show the requested limit, available parallelism, strip count and actual workers for a render.
- [x] #2 The default CLI output, status, error redaction and PNG pixels remain compatible. No licence values or expressions are traced.
- [x] #3 Document the switch, test the CLI and verify the release plugin remains unchanged.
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
Follow the add-render-diagnostics design and checklist. Add CLI tests before wiring the subscriber and native event. Check the feature trees, default output and Typst exports.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Approved with TASK-013. Baseline release plugin size 9,714,837 bytes. Before these changes five_pixels_sample_the_centres_of_their_cells failed at portrait.rs:118 because the current renderer samples endpoints.

The two diagnostic tests failed on missing fields before implementation. All 15 CLI tests passed with tracing, including normal and debug PNG equivalence, automatic and explicit thread requests, scalar and batched modes, and redacted licence failures. The CLI production dependency versions and feature sets match the baseline. The unchanged WASM tree produced identical bytes and the three export comparisons in benchmarks/compare.typ passed.

The README release example showed 4 requested threads, 14 available CPUs, 3 strips and 1 restricted worker. With logging off, stderr was empty and the PNG was byte-identical. cargo nextest run --workspace --locked --no-fail-fast reported 54 passes and only the baseline pixel-centre failure. cargo build-wasm --locked, both Typst fixtures, formatting, Clippy and strict OpenSpec validation passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
PHASE_LOG=debug now reports evaluator and worker decisions on stderr. The CLI owns the subscriber. All 15 CLI tests pass, and the release PNG and plugin comparisons are byte-identical. The pre-existing pixel-centre test remains outside this task.
<!-- SECTION:FINAL_SUMMARY:END -->
