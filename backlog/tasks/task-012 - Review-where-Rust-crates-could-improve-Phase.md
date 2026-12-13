---
id: TASK-012
title: Review where Rust crates could improve Phase
status: To Do
assignee: []
created_date: '2026-12-13T03:39:22Z'
labels:
  - dependencies
  - quality
dependencies: []
references:
  - AGENTS.md
  - Cargo.toml
  - crates/core/Cargo.toml
  - crates/cli/Cargo.toml
  - crates/wasm/Cargo.toml
type: spike
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Phase may be maintaining numerical code that a crate handles more accurately or efficiently. It may also be missing capabilities that make failures easier to diagnose, such as logging. Review the current workspace for both kinds of opportunity. Reuse relevant findings from the image optimisation and Symbolica reviews where available. This task produces recommendations only. Dependency changes and feature implementation are separate work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The review identifies concrete use cases across phase-core, phase-cli and phase-wasm, including a numerical calculation and a situation where logging could help diagnose a problem.
- [ ] #2 For each use case, the findings compare local code, the standard library and existing dependencies with suitable maintained crates, explaining any lack of viable alternatives.
- [ ] #3 Each shortlisted crate has supporting evidence for its expected benefits, maintenance status, licence, transitive dependencies and costs on affected targets, including Typst plugin size where relevant. Unmeasured performance claims are identified as hypotheses.
- [ ] #4 Prioritised recommendations explain what to reuse, adopt, keep or defer, which crate in the workspace would be affected and what evidence would justify revisiting a deferred choice.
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
