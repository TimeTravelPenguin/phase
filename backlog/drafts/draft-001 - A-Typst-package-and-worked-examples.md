---
id: DRAFT-001
title: A Typst package and worked examples
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
updated_date: '2026-12-17T11:07:13Z'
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
Phase needs a Typst package that calls the WASM plugin and composes the resulting portrait into a figure. The package should offer axes, ticks and colour bars. For publication, combine a raster portrait with vector axes and text in Typst. This lets authors reuse a high-resolution render when they change the typography or layout. Standalone figure composition in the CLI is deferred. Keep labels and legends outside the plugin. The package API, distribution method and layout details remain open.

The tracked example currently calls the plugin directly, passing CBOR arguments and interpreting the returned RGB8 bytes. A worked example should show how an author can make an ordinary portrait and then add enhancements through the package. The rational function `(z^3 + 1) / (z^3 - 1)` is available for comparison.

TASK-007 covers the shared portrait controls and the relationship between the Typst package and CLI. Include an example of importing a high-resolution PNG through its companion file. The Typst package uses the recorded domain and colour settings to place the image, axes and colour bar in the same layout as a plugin-rendered portrait. See doc-002 for the working choices.

See benchmarks/portrait.typ, docs/src/index.md and openspec/specs/typst-plugin/spec.md.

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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Begin library implementation with a full design review with the maintainer. Revisit the public API, defaults, units, validation, diagnostics, plugin calls and packaging, figure layout, CLI image imports, examples and tests. Evaluate the local Typst helpers from TASK-009 against those needs. Decide what to keep, revise or replace during this review. Earlier API discussions and working prototypes leave all library choices open.

Once the library can render figures, add regular Tytanic rendering tests that compare the finished pages with reviewed PNG references. Exercise the public library calls and check the alignment of the portrait with axes, ticks and colour bars using the current plugin. Keep numerical results and CBOR encoding covered separately.
<!-- SECTION:PLAN:END -->
