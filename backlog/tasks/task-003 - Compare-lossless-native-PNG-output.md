---
id: TASK-003
title: Compare lossless native PNG output
status: To Do
assignee: []
created_date: '2026-12-12T06:37:45Z'
updated_date: '2026-12-12T11:25:17Z'
labels:
  - benchmarks
  - cli
milestone: m-0
dependencies:
  - TASK-002
references:
  - crates/cli/src/render.rs
  - crates/core/src/execution/native.rs
  - crates/cli/tests/render.rs
  - crates/core/benches/native.rs
documentation:
  - backlog/docs/doc-001 - Image-optimisation-evidence-and-open-questions.md
type: spike
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The CLI already streams RGB8 to a temporary PNG and protects existing files. The earlier size reduction came from processing a completed PNG. How much of that benefit could a user obtain during a normal render, and at what time and memory cost? Compare only the cases approved in the review.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The comparison uses an unchanged native baseline and matching inputs, including representative large images, with build details and actual worker counts recorded.
- [ ] #2 The evidence distinguishes encoding cost, complete CLI time, peak memory and PNG bytes. Decoded pixel equality and output integrity are checked independently.
- [ ] #3 Raw trials and summary CSVs report the agreed statistics, failures and limitations. The conclusion explains when a change would be useful or why the current writer should remain.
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
