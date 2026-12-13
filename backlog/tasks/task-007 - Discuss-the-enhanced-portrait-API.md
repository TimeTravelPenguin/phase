---
id: TASK-007
title: Discuss the enhanced portrait API
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:24Z'
updated_date: '2026-12-13T04:40:04Z'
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
How would a user express the level sets they want and recognise them in the result? Typst currently calls a raw plugin export, while native users can render a PNG from the CLI. Discuss which public surfaces should support the feature and what should be easy on each. A Typst package is planned in DRAFT-001. The public syntax, package design and compatibility choices remain open.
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Exploratory discussion only. Start with an estimate of 14 questions, one at a time, showing the current number and updated total.

1. Establish which controls belong in Typst, the CLI and the public Rust API. Check compatibility with the existing four-argument plugin export and ordinary CLI calls.
2. Compare examples for an ordinary portrait, the combined defaults and explicit contours. Work through units, bounds, empty selections, combinations, styling and validation using the mathematical choices from doc-002.
3. Record the preferred examples, alternatives and unresolved questions. Keep rendering algorithms in TASK-008 and implementation in TASK-009.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Question 1/14 — Portrait features

Support the same portrait features through Typst and the CLI. Authors should be able to reproduce a portrait from either interface using the other. The native CLI serves bulk generation (TASK-010) and faster rendering, especially at high resolutions. The planned Typst package (DRAFT-001) will use the WASM plugin and provide figure layout, including axes and colour bars. See doc-002 for the discussion and remaining questions.

Question 2/14 — Figure composition

Feature parity covers the raster portrait. Typst composes the publication figure with vector axes and text alongside the raster image. Leave standalone decorated CLI output for possible future work.

Question 3/14 — Open. How should the Typst package obtain the sampling domain when placing a CLI-rendered portrait?
<!-- SECTION:NOTES:END -->
