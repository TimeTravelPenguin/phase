---
id: TASK-016
title: Write the Phase user manual
status: To Do
assignee: []
created_date: '2026-12-17T05:49:52Z'
labels:
  - documentation
  - typst
dependencies: []
references:
  - README.md
  - docs/src/index.md
  - docs/src/SUMMARY.md
  - benchmarks/portrait.typ
  - openspec/specs/typst-plugin/spec.md
  - openspec/specs/cli-rendering/spec.md
documentation:
  - docs/README.md
type: docs
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The README tells Typst authors which features are available, and Inside Phase explains the implementation. For the first release, authors need a guide they can follow from a blank document to a finished portrait, then consult as they adapt it. Keep the manual aligned with the documented version of Phase. DRAFT-001 covers the package itself and TASK-009 tracks enhanced portraits.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new user can follow the setup and import instructions in a fresh Typst project, compile a minimal phase portrait and compare it with the illustrated result.
- [ ] #2 Worked examples explain how to interpret hue, change the expression, set Cartesian or polar bounds and choose an image resolution.
- [ ] #3 The reference describes the public Typst functions, arguments, units, defaults and return values for the documented version. It explains how to correct common input errors and clearly identifies any unreleased features.
- [ ] #4 An optional example shows how to render a high-resolution PNG with the Phase CLI and include it in a Typst document.
- [ ] #5 The README and mdBook navigation link to the manual. The book builds with `just build-docs`, the links and figures work in the rendered pages, and the runnable examples reproduce the documented results.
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
