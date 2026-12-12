---
id: DRAFT-002
title: Rendering precomputed complex matrices
status: Draft
assignee: []
created_date: '2026-12-12T06:39:06Z'
labels:
  - typst
  - rendering
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For later discussion. An earlier use case involved people who can evaluate a function in Typst or elsewhere and already have its complex values. Could they render those samples without supplying a symbolic expression? The current eval_points export accepts coordinates and still evaluates an expression.

What should a grid mean, and who owns its dimensions, ordering, domain, precision and missing values? Numerical rows and image rows currently run in opposite vertical directions. What is the cost of constructing, transferring and holding large inputs in Typst and WASM? Which operations would need samples the caller cannot supply?

See crates/wasm/src/lib.rs, crates/core/src/sampling/grid.rs and openspec/specs/phase-portraits/spec.md. No input format or new export has been agreed.
<!-- SECTION:DESCRIPTION:END -->
