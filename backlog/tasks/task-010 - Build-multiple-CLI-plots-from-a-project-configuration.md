---
id: TASK-010
title: Build multiple CLI plots from a project configuration
status: To Do
assignee: []
created_date: '2026-12-12T07:15:36Z'
updated_date: '2026-12-12T11:25:18Z'
labels: []
dependencies: []
references:
  - openspec/changes/add-cli-project-build/proposal.md
type: feature
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Building several plots currently requires a separate CLI invocation for each one. A project file would keep the plot details together and let users reproduce the collection in one command. This proposal is open for discussion. Review the decisions needed for the first build before implementation. Optional features can remain undecided.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A project file can describe multiple plots and all details needed to render each plot.
- [ ] #2 One CLI invocation builds the plots declared by the project file.
- [ ] #3 Existing single-plot rendering behavior and safe output replacement remain compatible.
- [ ] #4 The first build's format, invocation, schema, path rules, failure handling and execution policy are reviewed and documented. The review states whether a project alone can authorise replacement and which outputs permission covers.
- [ ] #5 Tests and user documentation cover project builds, invalid configuration and output protection.
- [ ] #6 A destination that refers to the input project file, directly or through an alias, causes a nonzero exit and a diagnostic naming the plot and path. The project is preserved even with overwrite permission.
- [ ] #7 Each plot follows the same validation rules as `phase-cli render`. Invalid settings, including mixed coordinates or out-of-range dimensions, identify the affected plot, fail the build and leave that plot's output untouched.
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
