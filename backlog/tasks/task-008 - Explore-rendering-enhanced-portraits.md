---
id: TASK-008
title: Explore rendering enhanced portraits
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:24Z'
updated_date: '2026-12-13T08:46:57Z'
labels:
  - discussion
  - rendering
  - level-sets
milestone: m-1
dependencies:
  - TASK-006
references:
  - crates/core/src/rendering/portrait.rs
  - crates/core/src/rendering/colour.rs
  - crates/core/src/execution/native.rs
  - crates/core/tests/regions.rs
  - crates/core/src/execution/mod.rs
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: spike
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase currently maps each evaluated value to an RGB8 colour. Different moduli can give identical colours. What information does the enhancement need, at what stage, and with what effect on sampling, region boundaries and memory? Explore alternatives independently of public syntax.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The review relates proposed behaviour to the existing evaluation, sampling, rendering and output boundaries on native and WASM, including what information is available at each point.
- [ ] #2 Examples expose likely failure modes such as false lines at a phase wrap, zeros or poles, discontinuities, polar seams, and joins between independently rendered strips.
- [ ] #3 The record compares accuracy, extra evaluations, memory and end-to-end costs, identifies tests with known mathematical outcomes and lists assumptions that need verification before choosing an approach.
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
