---
id: TASK-007
title: Discuss the enhanced portrait API
status: To Do
assignee: []
created_date: '2026-12-12T06:38:24Z'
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
