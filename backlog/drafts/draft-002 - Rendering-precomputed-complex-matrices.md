---
id: DRAFT-002
title: Rendering precomputed complex matrices
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
updated_date: '2026-12-12T11:25:19Z'
labels:
  - typst
  - rendering
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. An earlier use case involved people who can evaluate a function in Typst or elsewhere and already have its complex values. Could they render those samples without supplying a symbolic expression? The current eval_points export accepts coordinates and still evaluates an expression.

What should a grid mean, and who owns its dimensions, ordering, domain, precision and missing values? Numerical rows and image rows currently run in opposite vertical directions. What is the cost of constructing, transferring and holding large inputs in Typst and WASM? Which operations would need samples the caller cannot supply?

See crates/wasm/src/lib.rs, crates/core/src/sampling/grid.rs and openspec/specs/phase-portraits/spec.md. No input format or new export has been agreed.
<!-- SECTION:DESCRIPTION:END -->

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
