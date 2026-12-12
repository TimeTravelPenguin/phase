---
id: TASK-011
title: Review whether Phase needs default_constants()
status: To Do
assignee: []
created_date: '2026-12-12T11:23:18Z'
labels:
  - core
  - expressions
  - symbolica
dependencies: []
references:
  - crates/core/src/expressions.rs
  - crates/core/src/evaluation/compiler.rs
  - crates/core/src/evaluation/tests.rs
  - Cargo.toml
type: spike
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The public phase_core::expressions::default_constants() helper lists pi, e and phi (the golden ratio). No in-workspace callers were found when this task was filed. It is unclear which names Symbolica resolves to numerical values on its own, which need Phase support and whether users need other symbols. A name that parses successfully may still be a free variable. Keep the outcome open until this is checked.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For pi, e and phi, reproducible examples show what the Symbolica version used by Phase parses and evaluates without the helper, including any relevant spelling or target differences.
- [ ] #2 The review identifies any additional constants or aliases worth supporting, with reasons and potential conflicts with user-defined names.
- [ ] #3 The findings justify keeping, revising or retiring the helper, accounting for its public API and compatibility with native and WASM callers. Any necessary changes or follow-up work are recorded.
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
