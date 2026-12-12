---
id: TASK-006
title: Clarify enhanced portraits and level sets
status: To Do
assignee: []
created_date: '2026-12-12T06:38:04Z'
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
ordinal: 6000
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
