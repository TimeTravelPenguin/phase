---
id: TASK-005
title: Follow up on the optimisation evidence
status: To Do
assignee: []
created_date: '2026-12-12T06:38:04Z'
labels:
  - rendering
  - review
milestone: m-0
dependencies:
  - TASK-003
  - TASK-004
references:
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
  - openspec/specs/phase-portraits/spec.md
  - benchmarks/README.md
documentation:
  - backlog/docs/doc-001 - Image-optimisation-evidence-and-open-questions.md
type: enhancement
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The native and Typst results may point in different directions. Review the evidence with the maintainer and record a separate outcome for each target. Keeping current behaviour is a valid result. Any development is conditional on explicit approval of its scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each target has a recorded outcome with supporting evidence, trade-offs, and the maintainer's decision to proceed, defer or keep the existing behaviour.
- [ ] #2 Any approved change preserves lossless output, the agreed public contracts and native and WASM compatibility. Verification includes regressions, target builds and representative end-to-end comparisons.
- [ ] #3 The record links any approved change, tests, measurements and user documentation, or explains why no implementation followed.
<!-- AC:END -->
