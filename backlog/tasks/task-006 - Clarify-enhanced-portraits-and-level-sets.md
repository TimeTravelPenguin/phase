---
id: TASK-006
title: Clarify enhanced portraits and level sets
status: Done
assignee: []
created_date: '2026-12-12T06:38:04Z'
updated_date: '2026-12-13T04:18:38Z'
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
- [x] #1 Examples reviewed with the maintainer distinguish ordinary colouring from the intended enhancements and identify which level families, if any, are independently useful.
- [x] #2 The discussion records how users want to choose levels, including a single level, multiple levels, spacing, comparison across plots and any expected automatic behaviour.
- [x] #3 The outcome distinguishes agreed scope from unresolved questions, including zeros, poles, periodic angles, and visibility at different scales.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 All acceptance criteria have been satisfied and verified.
- [x] #2 Changes have been reviewed for correctness, maintainability and consistency with existing conventions.
- [x] #3 Relevant tests have been added or updated, and all applicable tests pass.
- [x] #4 Compatibility with native and WASM targets has been verified where applicable.
- [x] #5 Relevant documentation, examples and OpenSpec specifications have been updated where applicable.
- [x] #6 Performance-related changes are supported by reproducible benchmark results where applicable.
- [x] #7 Outstanding limitations, unresolved questions and follow-up work have been documented.
- [x] #8 A final summary records the outcome, significant decisions and verification results.
- [x] #9 All new or modified code matches style requirements and is appropriately documented.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The maintainer reviewed 43 questions and the accompanying examples. The working choices in doc-002 supersede the earlier open points in the comments about exceptional samples, overlapping bands and zoom.

- AC 1. The identity map distinguishes phase colour, a single ray, a single circle and the two families together. The reference figure also shows the rational map and its critical point.
- AC 2. The examples cover explicit selections, counts, offsets, spacing and inclusive bounds. Fading preserves the selected levels. Automatic selection is deferred.
- AC 3. The notes distinguish the proposed exceptional colours from the current contract, describe angular wraparound and full turns, and identify remaining checks for isolated shading and crowded contours.

Verification for this discussion task consisted of checking the worked examples, inspecting the reference figure, checking the documentation links and reviewing the current contract. The project changes are records only. Native and WASM builds, renderer tests, code style checks, performance benchmarks and OpenSpec changes do not apply to this discussion.
<!-- SECTION:NOTES:END -->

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

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Agreed on independent phase and modulus contours, directional shading and optional emphasis. The preferred combined example uses 12 phase levels and a modulus ratio of exp(π/6). Preserve the angular span before normalising endpoints so that one or more full turns include each selected level once.

Checked all nine angular interval examples, modulus bounds, band widths and the reference saddle. Verified all 11 links and image references in doc-002 and inspected the reference plots. TASK-007 covers the public interface and TASK-008 covers feasibility and rendering experiments. No implementation or contract change was approved.
<!-- SECTION:FINAL_SUMMARY:END -->
