---
id: TASK-015
title: Control render diagnostics with verbosity flags
status: Done
assignee:
  - '@codex'
created_date: '2026-12-14T03:59:29Z'
updated_date: '2026-12-14T04:03:37Z'
labels:
  - cli
  - diagnostics
dependencies: []
references:
  - openspec/changes/add-render-diagnostics/proposal.md
type: enhancement
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer requested clap-verbosity-flag so users can control the native diagnostics from TASK-014 on the command line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Global -v and --verbose enable the existing render diagnostics before or after the subcommand. Repeating the flag selects trace detail.
- [x] #2 Quiet flags override PHASE_LOG=debug. Unflagged behaviour, visible errors, redaction, normal stdout and PNG data remain compatible.
- [x] #3 Document the flags and verify CLI tests and isolation from the Typst plugin.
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
- [ ] #10 For non-trivial code changes, the task or linked design explains the choice between local code, existing dependencies and suitable new crates.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Extend add-render-diagnostics. Test the CLI first, flatten the requested crate with its tracing integration, and verify flag precedence, help, output and dependency trees.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The original CLI rejected both new flag tests. After integration all 17 CLI tests passed. Verified top-level and render help, repeated --verbose, conflicting switches, trace-level licence redaction, quiet environment override, unchanged stdout and identical quiet and trace PNGs. cargo nextest run --workspace --locked --no-fail-fast had 56 passes and the same pre-existing five_pixels_sample_the_centres_of_their_cells failure. Clippy, formatting and strict validation passed. The WASM feature tree is unchanged. The CLI lockfile adds only clap-verbosity-flag 3.0.4 (tracing only) and terminal_size 0.4.4 for the required wrapped help. Both use MIT or Apache-2.0 licences.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added global verbosity controls with clap-verbosity-flag. A single -v shows render decisions, -vv adds the PNG overwrite policy, and -q suppresses diagnostics while preserving the summary and errors. Explicit flags override PHASE_LOG. All 17 CLI tests passed. The release example produced an identical PNG. The WASM plugin stayed byte-identical and Typst compiled the portrait. The workspace still has one unrelated pixel-centre test failure.
<!-- SECTION:FINAL_SUMMARY:END -->
