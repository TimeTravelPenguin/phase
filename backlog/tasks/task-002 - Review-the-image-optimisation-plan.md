---
id: TASK-002
title: Review the image optimisation plan
status: To Do
assignee: []
created_date: '2026-12-12T06:37:20Z'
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
