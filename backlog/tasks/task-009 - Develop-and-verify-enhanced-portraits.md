---
id: TASK-009
title: Develop and verify enhanced portraits
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T06:38:37Z'
updated_date: '2026-12-13T21:31:21Z'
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
  - openspec/changes/add-enhanced-portraits/proposal.md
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
- [x] #1 An explicitly reviewed scope and a linked OpenSpec change identify the intended behaviour, affected interfaces, examples and exclusions before implementation.
- [x] #2 The approved examples render the intended levels and handle the agreed edge cases. Tests and visual comparisons verify the result and continued ordinary portrait behaviour.
- [x] #3 Verification covers native and WASM compatibility, targeted performance and memory checks, and user documentation showing how to reproduce and interpret the examples.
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
Implement the reviewed renderer, Rust API, CLI shorthand and Typst support. Preserve numerical sampling. Follow the [design](../../openspec/changes/add-enhanced-portraits/design.md) and [checklist](../../openspec/changes/add-enhanced-portraits/tasks.md), deferring all CLI dependency changes and advanced JSON input. Verify examples, performance and memory before final review.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Prepared add-enhanced-portraits for review against TASK-006 through TASK-008 and the TASK-010 boundary. The proposal flags the ordinary coordinate and exceptional-colour changes, interface additions, CLI dependency requests and provisional rendering defaults. Strict change and workspace validation passed. No implementation, dependency change or archive has been approved. Review is pending.

Maintainer approved implementing the renderer and existing interfaces, deferring CLI dependency changes. Proceed with the reviewed pixel migration, enhanced Rust API, native streaming, CLI shorthand and configurable Typst export. Defer inline JSON, serde_json and Clap wrap_help changes. Keep manifests and lockfile unchanged. No archive approved. Baseline at 83267e8, rustc 1.102.0-nightly, Typst 0.15.1. All 49 pre-change tests passed when rerun with Symbolica thread permit access after a sandbox denial.

Implemented the approved Rust renderer, native PNG stream, CLI flags and versioned Typst phase_rgb_with export. Ordinary portraits now sample pixel centres and classify zero, infinity and NaN before styling. Numerical endpoints and CBOR output remain unchanged. The three linked contracts cover the reviewed scope. The manifests and lockfile are unchanged. Inline JSON and Clap wrap_help are deferred.

Verified all 102 workspace tests with cargo nextest run --workspace --locked and the rustdoc test. Formatting and Clippy with warnings denied passed. cargo build-wasm --locked and real Typst migration, comparison, 640² highlight and gallery fixtures passed. All 18 decoded CLI fixtures matched WASM exactly across 152,994 channels after correcting an antialiasing tie. Integrated line width and offset ray position errors stayed below 0.01 px. The isolated default unit band darkened 85 and 170 pixels under zoom due to RGB8 rounding, with geometric extents of 86 and 172 pixels. just build-docs passed with existing Typst HTML warnings. Strict OpenSpec validation passed for the change and all five workspace items.

See docs/src/portraits.md, examples/portraits.typ, benchmarks/portraits.md and benchmarks/portraits-arm64.csv. At 600², enhanced CLI medians were 132 ms preview and 266 ms standard. The standard full Typst compile took 10.98 s, increasing to 21.45 s with a unit highlight. Ordinary rendering also cost more than the endpoint baseline. The restricted Symbolica runtime allowed one worker. Licensed parallel runs and isolated guest peak memory remain unverified.

Keep TASK-009 In Progress for maintainer review of the five-page local comparison at target/task-009/review.pdf. Review the default budgets, isolated forward shading, fading thresholds, suppression of unresolved jumps and tolerances before closing checklist item 7.3. Finite samples can miss small loops. No archive authorised.
<!-- SECTION:NOTES:END -->
