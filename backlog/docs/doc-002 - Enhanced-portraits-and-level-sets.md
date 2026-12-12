---
id: doc-002
title: Enhanced portraits and level sets
type: other
created_date: '2026-12-12T06:34:49Z'
updated_date: '2026-12-12T07:27:34Z'
tags:
  - enhanced-portraits
  - level-sets
---
# Enhanced phase portraits

**Discussion notes · 12 December 2026**

What extra information should a reader be able to see in a portrait of a complex function? The term “enhanced” and the choices below remain open. The examples are prompts for discussion. They do not define a public interface or prescribe an algorithm.

For milestone m-1, TASK-006 covers the mathematical intent. TASK-007 and TASK-008 separate the public interface and internal feasibility questions. TASK-009 tracks future development after review. Related drafts cover Typst packaging (DRAFT-001), precomputed matrices (DRAFT-002) and sampling quality (DRAFT-003).

## Start with the picture

An ordinary Phase portrait colours each input point by the argument of the output. For an enhanced portrait, a recurring question is which sets of input points should stand out, and how a reader could identify their values.

| Question to ask with a sketch | Useful example |
| --- | --- |
| Would a single modulus level be useful? | For `f(z) = z`, the input points where the modulus equals 1 form the unit circle. |
| Should phase levels be available independently? | For `f(z) = z`, the phase `π/2` picks out the positive imaginary ray. The origin has no defined argument. |
| Would users want both families at once? | For `f(z) = z²`, a positive modulus level `c` lies at radius `√c`. A fixed phase selects two opposite rays away from zero. |
| What should a contour mean at an exceptional value? | For `1/z`, the origin is a pole. A constant function can put the entire domain on one level or leave that level empty. |
| What should stay legible at small sizes? | For `(z^3 + 1) / (z^3 - 1)`, compare regions near zeros and poles at different zooms and display sizes. |

Earlier discussions asked whether “enhanced” requires both phase and modulus contours. Do users want either, both, another visual cue, or a combination? Would ordinary phase colouring remain visible? A previous phase-only SVG experiment concerned PDF size. It did not settle the meaning of an enhanced portrait.

## How would users choose levels?

- Which quantity does a value refer to? Ask about `|f(z)| = c`, `arg f(z) = θ` modulo a full turn and any other intended quantities. A level of the function's modulus is distinct from the radius of an input point on a polar grid.
- Would someone ask for one value, a list such as `0.5, 1, 2`, a spacing rule, a count, or help choosing levels for a particular view? Should two plots be able to use exactly the same levels for comparison?
- If spacing is meaningful, when would users expect equal differences or equal ratios? How should units, periods, offsets, ranges and endpoints be expressed? Should `−π` and `π` describe the same requested level?
- What should happen for zero modulus, negative or non-finite values, duplicates, an empty selection, very dense levels or levels absent from the visible domain? Which cases deserve an error or a warning?
- Which cues would distinguish families and intersections? Are labels, legends, contrast, line weight or some other treatment needed? What should remain stable across zoom, resolution and final document size?

## Public interface questions

Which of Typst, the plugin exports, the CLI and the Rust API need to expose this behaviour? What would a minimal call and a deliberately customised call look like in the chosen surfaces? Can the same intent be expressed consistently? How should errors reach a user? What should an existing ordinary call produce if nothing new is specified?

The current Typst examples call `phase_rgb` directly with four CBOR arguments. That export returns raw RGB8. The CLI writes a PNG. There is no agreed package wrapper, option spelling, data representation, preset or default for this feature. A general Typst package and matrix input remain separate draft topics.

### Can ordinary and enhanced portraits share a Typst layout?

[The Typst package draft](<../drafts/draft-001 - A-Typst-package-and-worked-examples.md>) considers using Lilaq to colour a grid of phase values. For `f(z) = z`, the points `1` and `2` have the same phase, but only the first lies on the unit circle. Could a separate layer mark that circle accurately, or would Phase need to render the enhanced image itself? Could Lilaq place the same axes around either result? A circular colour bar could explain phase, but how would a reader identify the modulus level?

## Internal questions to keep separate from the API

- Which information must survive evaluation? The current [colour function](../../crates/core/src/rendering/colour.rs) maps the argument to RGB8. Two positive real values such as 1 and 2 have the same colour but lie on different modulus levels. Where would a renderer still have access to the required information?
- How should a renderer tell a true level crossing from an angular wrap, a pole, an undefined sample or a discontinuous conditional? What happens near a critical point or a constant region? Would any idea rely on a complex derivative or assume holomorphic input?
- Are neighbouring values or extra samples necessary? How would a choice affect independent row regions, partial batches, strip boundaries, memory, and the cost of evaluating a function? What happens when several levels cross a pixel?
- How should the result behave on a rectangular Cartesian grid and on a radius–angle grid? In the latter case, the displayed axes are radius and angle. How should the seam, the origin and single-sample axes behave?
- What belongs in shared Rust, and what belongs at the native or Typst boundary? How would we compare quality, elapsed time, full Typst compile cost and memory for plausible approaches?
- What would give reviewers confidence in the result? Consider analytically known levels, examples where a level should be absent, visual comparisons at publication size, joins between strips and regression checks for ordinary portraits.

## Where to resume

The [portrait contract](../../openspec/specs/phase-portraits/spec.md) describes existing sampling and colour. [Grid geometry](../../crates/core/src/sampling/grid.rs) and [row execution](../../crates/core/src/execution.rs) feed [portrait rendering](../../crates/core/src/rendering/portrait.rs). Numerical rows and image rows run in opposite vertical directions. [Region tests](../../crates/core/tests/regions.rs) check independent renders against the full image. The current [CLI](../../openspec/specs/cli-rendering/spec.md) and [plugin](../../openspec/specs/typst-plugin/spec.md) specs describe today's external behaviour.

Discuss the examples with the maintainer before treating any of these choices as requirements. An eventual OpenSpec proposal can distinguish agreed behaviour, remaining questions and deferred scope.
