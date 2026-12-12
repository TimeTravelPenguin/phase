---
id: TASK-002
title: Review the image optimisation plan
status: To Do
assignee: []
created_date: '2026-12-12T06:37:20Z'
updated_date: '2026-12-12T11:25:17Z'
labels:
  - discussion
  - benchmarks
milestone: m-0
dependencies: []
references:
  - benchmarks/README.md
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
documentation:
  - backlog/docs/doc-001 - Image-optimisation-evidence-and-open-questions.md
type: spike
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The December review found different incentives for people saving a PNG and people compiling a Typst document. Revisit the original goals and the repository-specific evidence with the maintainer before starting any experiment or implementation. The revised plan is awaiting approval. Its suggested thresholds, dependencies and interfaces are open questions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The review identifies the workflows that matter on each target, the costs worth reducing and the trade-offs the maintainer would accept.
- [ ] #2 The record separates existing measurements from gaps, and identifies comparable baselines, pixel checks and success criteria for any approved comparisons.
- [ ] #3 The maintainer's response records what may proceed, what remains undecided and what to defer. Discussion alone grants no implementation approval.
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
