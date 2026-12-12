---
id: TASK-003
title: Compare lossless native PNG output
status: To Do
assignee: []
created_date: '2026-12-12T06:37:45Z'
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
