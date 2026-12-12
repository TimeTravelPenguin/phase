---
id: DRAFT-004
title: Vector or SVG portraits for smaller PDFs
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
labels:
  - typst
  - svg
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. A previous phase-only experiment asked whether vector output could reduce the size of a Typst PDF while preserving a smooth-looking field of phase colours. The interest was in colouring an arbitrary function, independently of level curves.

Can a vector representation reproduce the intended appearance at different zoom levels? Which examples would expose seams, banding or excessive geometry? How would final PDF bytes, compile time, memory and visual fidelity compare with the existing raster at the same display size? Keep any approximation explicit and separate from lossless image optimisation.

See benchmarks/portrait.typ and the image optimisation notes in doc-001. No output format or fidelity trade-off has been approved.
<!-- SECTION:DESCRIPTION:END -->
