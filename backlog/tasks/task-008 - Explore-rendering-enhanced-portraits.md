---
id: TASK-008
title: Explore rendering enhanced portraits
status: To Do
assignee: []
created_date: '2026-12-12T06:38:24Z'
labels:
  - discussion
  - rendering
  - level-sets
milestone: m-1
dependencies:
  - TASK-006
references:
  - crates/core/src/execution.rs
  - crates/core/src/rendering/portrait.rs
  - crates/core/src/rendering/colour.rs
  - crates/core/src/execution/native.rs
  - crates/core/tests/regions.rs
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
