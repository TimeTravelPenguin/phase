---
id: TASK-009
title: Develop and verify enhanced portraits
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:37Z'
updated_date: '2026-12-13T10:15:24Z'
labels:
  - rendering
  - level-sets
milestone: m-1
dependencies:
  - TASK-007
  - TASK-008
references:
  - openspec/specs/phase-portraits/spec.md
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
  - crates/core/tests/regions.rs
  - crates/wasm/src/tests.rs
  - crates/cli/tests/render.rs
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This is a place to track future delivery once the mathematical examples, public API and internal trade-offs have been reviewed together. The maintainer has requested planning only. Do not infer approval from the existence of this task or completion of its dependencies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An explicitly reviewed scope and a linked OpenSpec change identify the intended behaviour, affected interfaces, examples and exclusions before implementation.
- [ ] #2 The approved examples render the intended levels and handle the agreed edge cases. Tests and visual comparisons verify the result and continued ordinary portrait behaviour.
- [ ] #3 Verification covers native and WASM compatibility, targeted performance and memory checks, and user documentation showing how to reproduce and interpret the examples.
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Prepare an OpenSpec proposal, design, contract changes and a staged verification checklist for maintainer review. Reconcile TASK-006 through TASK-008 with current callers and TASK-010. Stop before implementation or archive and await explicit approval.
<!-- SECTION:PLAN:END -->
