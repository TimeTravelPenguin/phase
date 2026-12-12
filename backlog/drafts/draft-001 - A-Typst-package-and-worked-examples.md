---
id: DRAFT-001
title: A Typst package and worked examples
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
labels:
  - typst
  - api
  - documentation
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. The tracked portrait example calls the WASM plugin directly and supplies CBOR, resolution and an RGB8 image format. The introductory docs still anticipate user-facing examples and an API reference.

What should someone writing their first Typst document need to know? Should Phase offer a package interface, and how would a reader install it, choose a domain and resolution, or reuse a native PNG? Which small example would best explain the colours and any future enhancements? The rational example (z^3 + 1) / (z^3 - 1) is already available for comparison.

See benchmarks/portrait.typ, docs/src/index.md and openspec/specs/typst-plugin/spec.md. No distribution method, wrapper or API has been selected.
<!-- SECTION:DESCRIPTION:END -->
