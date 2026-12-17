---
id: TASK-017
title: Support named numerical constants in CLI arguments
status: To Do
assignee: []
created_date: '2026-12-17T07:25:29Z'
labels:
  - cli
dependencies: []
references:
  - crates/cli/src/render.rs
  - crates/cli/tests/render.rs
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Allow named numerical constants such as pi and e in real-valued CLI bounds. The polar example in TASK-009 currently needs decimal approximations for angles. The CLI parses these bounds separately from the function expressions covered by TASK-011. Decide during design whether to support signs and arithmetic such as --angle -pi/2 pi/2.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The CLI accepts pi and e in the supported bounds and resolves them to the same values as their decimal equivalents.
- [ ] #2 CLI tests and documentation cover the supported options, decimal input and unrecognised names.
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
