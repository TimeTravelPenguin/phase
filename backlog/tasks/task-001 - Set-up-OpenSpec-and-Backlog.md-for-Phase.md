---
id: TASK-001
title: Set up OpenSpec and Backlog.md for Phase
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T06:19:09Z'
updated_date: '2026-12-12T11:25:17Z'
labels: []
dependencies: []
references:
  - AGENTS.md
  - openspec/config.yaml
  - backlog/config.yml
  - openspec/specs/phase-portraits/spec.md
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
modified_files:
  - AGENTS.md
  - backlog/config.yml
  - openspec/config.yaml
  - openspec/specs/phase-portraits/spec.md
  - openspec/specs/cli-rendering/spec.md
  - openspec/specs/typst-plugin/spec.md
type: chore
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase has starter configurations for both tools. Future contributors need to find the current behaviour, relate proposals to delivery work and verify changes without maintaining two independent task lists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Project instructions describe discovery, links between tasks and proposals, verification and archiving.
- [x] #2 OpenSpec resolves Phase guidance and validates the documented rendering, CLI and Typst contracts against existing behaviour.
- [x] #3 Backlog can find and update the setup task locally and diagnostics report no conflicts.
- [x] #4 The workflow is exercised without changing Phase code, dependencies or opening a product change.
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
1. Compare the installed commands and upstream workflows with the existing project configuration. Keep branch checks local where automatic fetches fail.
2. Connect the two workflows in the repository instructions and OpenSpec rules. Use existing tests to describe the current public contracts.
3. Verify strict validation, discovery, task updates and a temporary change lifecycle. Run the workspace tests and a Typst smoke test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
OpenSpec 2.3.0 and Backlog.md 1.57.4 were already initialised. Remote refresh failed on the read-only Git directory. Disabled Backlog automatic fetches and kept active local branch checks. The initial task was created in a single worktree with the per-command global ID lock disabled because its Git metadata path was read-only.

Keep normal task ID locking enabled. In this read-only Git environment, creation failed before writing a task. With one worktree, no other writer and no matching task, a single invocation of USE_GLOBAL_TASK_ID_LOCK=false backlog task create succeeded. Check for duplicates with backlog doctor immediately afterwards. Avoid this override with concurrent writers. To restore remote branch discovery in a writable checkout, run backlog config set remoteOperations true.

Exercised the spec-driven workflow in a temporary copy. The CLI supplied the Phase rules for all four artifacts and guidance for apply and archive. The sample change went from blocked to ready to all_done, passed strict validation, merged exactly one added requirement and retained its link after moving the Backlog reference. The real project has no active proposals.

Verified 3 current specs with 10 requirements and 16 scenarios. All 49 workspace tests passed. Offline locked builds passed for the release CLI and WASM plugin. Typst compiled the portrait and verified eval, eval_points and phase_rgb. The point decoder requires float coordinates, verified with the conversion in benchmarks/compare.typ. The CLI wrote 3 × 3 polar and 600 × 600 default RGB8 PNGs. Both diagnostic commands passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Connected Backlog task IDs to OpenSpec proposals, checklists and archived references. Recorded the current portrait, CLI and Typst contracts without changing the implementation. Strict validation, both diagnostics, the isolated lifecycle, 49 tests and native and Typst checks passed. Backlog checks local branches because automatic Git fetches are blocked in this workspace.
<!-- SECTION:FINAL_SUMMARY:END -->
