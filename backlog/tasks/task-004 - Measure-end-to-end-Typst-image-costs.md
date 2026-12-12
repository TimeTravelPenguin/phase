---
id: TASK-004
title: Measure end-to-end Typst image costs
status: To Do
assignee: []
created_date: '2026-12-12T06:37:45Z'
labels:
  - benchmarks
  - typst
  - wasm
milestone: m-0
dependencies:
  - TASK-002
references:
  - crates/wasm/src/lib.rs
  - benchmarks/portrait.typ
  - benchmarks/compare.typ
  - benchmarks/numeric-grid.typ
  - benchmarks/run.py
documentation:
  - backlog/docs/doc-001 - Image-optimisation-evidence-and-open-questions.md
type: spike
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Different PNG sizes produced identical PDFs in the earlier square example. A stored file also omits guest evaluation and transfer. Would changing how Phase supplies pixels help someone compiling or editing a real document? The existing raw phase_rgb call is the comparison point.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Equivalent workloads compare the unchanged plugin and approved candidates through complete Typst compilation and PDF export. Stored-image controls are identified separately.
- [ ] #2 Results cover compile time, plugin and result sizes, final PDF bytes and host memory. Fresh compiles, cache reuse and invalidation are distinguished, with unavailable measurements explicitly identified.
- [ ] #3 Image equality, geometry and existing exports are checked. Raw trials and summary CSVs support a conclusion for Typst independent of the native PNG result.
<!-- AC:END -->
