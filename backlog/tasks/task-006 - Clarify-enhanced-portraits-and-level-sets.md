---
id: TASK-006
title: Clarify enhanced portraits and level sets
status: In Progress
assignee: []
created_date: '2026-12-12T06:38:04Z'
updated_date: '2026-12-12T14:17:15Z'
labels:
  - discussion
  - level-sets
milestone: m-1
dependencies: []
references:
  - openspec/specs/phase-portraits/spec.md
  - crates/core/src/rendering/colour.rs
  - crates/core/src/sampling/grid.rs
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
type: spike
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A reader may want to see where a function has a given modulus, a given argument or some combination. What should “enhanced” mean in Phase? For the identity map, would someone want the unit circle, a ray, both, or another cue? Keep this question distinct from option names or rendering techniques.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Examples reviewed with the maintainer distinguish ordinary colouring from the intended enhancements and identify which level families, if any, are independently useful.
- [ ] #2 The discussion records how users want to choose levels, including a single level, multiple levels, spacing, comparison across plots and any expected automatic behaviour.
- [ ] #3 The outcome distinguishes agreed scope from unresolved questions, including zeros, poles, periodic angles, and visibility at different scales.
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

## Comments

<!-- COMMENTS:BEGIN -->
author: @codex
created: 2026-12-12T12:33:31Z

---

The preferred combined portrait has 12 equally spaced phase levels (30°) and a modulus ratio of exp(π/6). See doc-002, “Visual reference for TASK-008”, for the two chosen example plots and the shading, line width and sampling details. These are discussion preferences. Behaviour at singularities and at different scales is still open.

---

author: @codex
created: 2026-12-12T14:17:15Z

---

Single modulus contours should keep the directional shading of their band in the full family. See doc-002, “Testing isolated contours in TASK-008 and TASK-009”, for the comparisons to explore and repeat during implementation. The treatment of overlapping bands is still open.

---
<!-- COMMENTS:END -->
