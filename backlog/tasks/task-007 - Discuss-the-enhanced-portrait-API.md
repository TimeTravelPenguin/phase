---
id: TASK-007
title: Discuss the enhanced portrait API
status: To Do
assignee: []
created_date: '2026-12-12T06:38:24Z'
updated_date: '2026-12-12T11:25:18Z'
labels:
  - discussion
  - api
  - level-sets
milestone: m-1
dependencies:
  - TASK-006
references:
  - openspec/specs/typst-plugin/spec.md
  - openspec/specs/cli-rendering/spec.md
  - crates/wasm/src/lib.rs
  - crates/cli/src/render.rs
  - benchmarks/portrait.typ
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: spike
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
How would a user express the level sets they want and recognise them in the result? Typst currently calls a raw plugin export, while native users can render a PNG from the CLI. Discuss which public surfaces should support the feature and what should be easy on each. No syntax, defaults or package wrapper have been chosen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The discussion compares user-facing examples for the agreed use cases, including ordinary calls and deliberate level selection. It identifies the affected surfaces and any differences between them.
- [ ] #2 The record covers how users could communicate values and units, distinguish families, and understand empty, equivalent or invalid choices. Optional styling and defaults are explicitly discussed or deferred.
- [ ] #3 The maintainer can review the alternatives, compatibility impacts and remaining questions without committing to a rendering algorithm.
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
