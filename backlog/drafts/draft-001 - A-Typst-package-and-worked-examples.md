---
id: DRAFT-001
title: A Typst package and worked examples
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
updated_date: '2026-12-12T07:27:27Z'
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

- Which parts of the figure can Lilaq handle, and which would Phase need to draw? Consider axes, ticks and labels for both real–imaginary and radius–angle grids.
- How should the colour bar explain the phase of the output? A custom circular colour bar could show how −π and π meet. Leave its design for later and consider how to explain any extra cues in an enhanced portrait (doc-002).

The Lilaq developer welcomes feature suggestions. If a missing tool becomes a significant blocker, capture a minimal example and the desired figure for a possible upstream request.
<!-- SECTION:DESCRIPTION:END -->
