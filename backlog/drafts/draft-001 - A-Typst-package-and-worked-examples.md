---
id: DRAFT-001
title: A Typst package and worked examples
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
updated_date: '2026-12-13T03:11:53Z'
labels:
  - typst
  - api
  - documentation
dependencies: []
documentation:
  - backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. The tracked portrait example calls the WASM plugin directly and supplies CBOR, resolution and an RGB8 image format. The introductory docs still anticipate user-facing examples and an API reference.

What should someone writing their first Typst document need to know? Should Phase offer a package interface, and how would a reader install it, choose a domain and resolution, or reuse a native PNG? Which small example would best explain the colours and any future enhancements? The rational example (z^3 + 1) / (z^3 - 1) is already available for comparison.

See benchmarks/portrait.typ, docs/src/index.md and openspec/specs/typst-plugin/spec.md. No distribution method, wrapper or API has been selected.

### Composing a portrait in Typst

The Phase maintainer favours Lilaq for its development direction and expected performance relative to CeTZ. The choice is open. In discussion, the Lilaq developer suggested that an ordinary portrait could use a `colormesh` or contour plot with a supplied colour map. Mapping computed phase values to colours inside the plot could simplify placing the axes.

Can the same figure layout also frame an image rendered by Phase? An enhanced portrait may show different modulus levels at the same phase, which a colour map keyed only by phase cannot express. Compare both approaches on the same domain and resolution. Check the colours near the phase wrap, the alignment of the axes with the samples, and the time and memory needed to compile the complete Typst figure. Use the current `phase_rgb` example as a baseline.

- How would the Typst layout handle axes and ticks for both real–imaginary and radius–angle grids? Keep labelling out of the plugin. If labels are added later, use Lilaq for them (TASK-006, doc-002).
- How should the colour bar explain the phase of the output? A custom circular colour bar could show how −π and π meet. Leave its design for later and consider how to explain any extra cues in an enhanced portrait (doc-002).

The Lilaq developer welcomes feature suggestions. If a missing tool becomes a significant blocker, capture a minimal example and the desired figure for a possible upstream request.
<!-- SECTION:DESCRIPTION:END -->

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
