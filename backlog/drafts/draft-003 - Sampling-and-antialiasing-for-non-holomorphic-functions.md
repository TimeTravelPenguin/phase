---
id: DRAFT-003
title: Sampling and antialiasing for non-holomorphic functions
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
labels:
  - sampling
  - rendering
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. Earlier questions concerned undersampled features, blending and how to decide where extra samples might help when a complex derivative is unavailable. A change to sampling can change the picture and should be assessed separately from lossless file encoding.

What artefacts can be reproduced on ordinary and enhanced portraits? How would we distinguish losses from sampling, colour conversion or display scaling? How would we judge image quality near discontinuities, rapid phase changes and poles? What costs would be tolerable in a CLI render and a complete Typst compile?

See crates/core/src/sampling/grid.rs, crates/core/src/execution.rs and benchmarks/portrait.typ. No refinement rule, interpolation method or sample count has been selected.
<!-- SECTION:DESCRIPTION:END -->
