---
id: doc-002
title: Enhanced portraits and level sets
type: other
created_date: '2026-12-12T06:34:49Z'
updated_date: '2026-12-12T14:17:15Z'
tags:
  - enhanced-portraits
  - level-sets
---
# Enhanced phase portraits

**Discussion notes · 12–13 December 2026**

These notes capture the maintainer’s working preferences and the illustrations that informed them. The original discussion prompts follow the reference. Public interfaces and implementation choices remain open.

For milestone m-1, TASK-006 covers the mathematical intent. TASK-007 and TASK-008 separate the public interface and internal feasibility questions. TASK-009 tracks future development after review. Related drafts cover Typst packaging (DRAFT-001), precomputed matrices (DRAFT-002) and sampling quality (DRAFT-003).

## Working choices for TASK-006

An enhanced phase portrait explicitly represents the output phase and uses further visual cues to reveal or emphasise a property of the map. A single highlighted level is enough. Phase can be expressed by hue or by angular divisions, as in a monochrome polar checkerboard. We grouped a plain Cartesian checkerboard and modulus-only rings under other domain colourings.

- Use either level family independently or combine both. Allow explicit values and unions of selections within each family. Draw a shared level once.
- Prefer geometric spacing for the modulus. Keep arithmetic spacing and individually specified levels available. Use fixed levels by default for comparison across functions and views. Adaptive selection is optional and its rule remains open.
- Give all levels equal visual weight by default, including `|f| = 1`. Let the user emphasise particular levels separately.
- For a conventional combined portrait, the preferred starting point is **12 phase levels**, 30° apart, with modulus ratio `q = exp(2π/12) ≈ 1.6881`. This matches the angular interval to the step in natural log modulus, giving square cells in log-polar coordinates. Allow independent spacing when requested.

### Level selection and exceptional values

- Allow a phase offset, initially zero. Treat finite angles that differ by whole turns as the same level and merge duplicates silently. Allow a positive reference modulus for geometric spacing, initially 1.
- Enhancements are opt-in. Apply defaults to a requested family when the user leaves its configuration open. An explicitly empty selection contributes no levels. With both families empty and no other enhancements, show the ordinary portrait.
- Reject the whole request if a modulus level is nonpositive or non-finite, or a phase level is non-finite. Identify the offending value. Leave numerical detection of zero sets and guaranteed markers for future discussion.
- In both ordinary and enhanced portraits, prefer black for sampled zeros, white for infinite values and neutral grey for NaN. This would change the existing ordinary portrait behaviour. Apply the convention to each sample before blending. An isolated exceptional point may be missed or blend into the surrounding colours.
- Silently omit levels absent from the visible domain. If a level fills a region, leave its interior unobscured by line contours. Highlighting a region is a separate choice.

### Crowded contours

Prefer **B, gradual fading**, by default when adjacent contours are too close to distinguish. Keep the selected levels fixed. A user should be able to disable fading and retain **A, full contrast**. TASK-007 can explore how to expose that choice. Keep individually highlighted contours exempt from automatic fading. Normal antialiasing still applies.

### Contour appearance

Allow independent styling of the two families, with a common initial appearance. Avoid accumulating opacity at intersections and give highlighted contours precedence over ordinary ones. Allow lines and graduated shading separately or together. The preferred conventional combined portrait uses both.

### Shading a single modulus level

**Working preference, subject to further testing.** When shading is enabled for a single level `|f(z)| = c`, keep the same directional shading that level would have in a complete family with the chosen spacing. Omit the other levels and their shading. The jump tells the reader which side of a regular contour leads towards larger modulus. Shading entire regions on either side of a threshold (option C in the single-level comparison) is a separate idea for future exploration.

For geometric spacing with ratio `q > 1`, start the dark side just above `c` and brighten on a logarithmic scale until `c q`. The shading ends there without drawing a second contour or starting another band. With the preferred `q = exp(π/6)`, a unit contour shades only `1 < |f(z)| < exp(π/6) ≈ 1.6881`. This width is measured in output modulus. Its apparent width in the image depends on the function.

## Visual reference for TASK-008

The maintainer preferred the 12-level illustration after comparing 8, 9 and 12. Preserve the saturated hues, gently shaded tiles and fine dark contours in future comparisons. The following values reproduce the sketch. TASK-008 can evaluate how best to achieve this appearance.

![Twelve phase levels. The identity map shows concentric circles and rays on the left. A rational function shows the saddle, zero and two poles on the right.](assets/contours-12.webp)

The left panel shows `f(z) = z`. The right shows `f(z) = (z − 1)/(z² + z + 1)` from Elias Wegert’s *Visual Complex Functions*, §2.5. Both use the square `[−2, 2] × [−2, 2]` with the imaginary axis pointing up, zero angular offset and a modulus level at 1. Look for the crossing on the cyan negative-real phase level at `z = 1 − √3` in the right panel. Both 8 and 12 levels include that phase at this offset. Nine misses it.

### How the illustration was drawn

At each finite, nonzero output `w = f(z)`, measure phase in turns and modulus on a natural logarithmic scale. The two fractional parts below give the position within a tile. Use `frac(x) = x − floor(x)`, including for negative values.

```text
n = 12
a = atan2(Im w, Re w) / (2π)
b = ln(|w|) / (2π)
s = frac(n a)
t = frac(n b)
tile = (0.80 + 0.20 s) (0.75 + 0.25 t)
```

Both ramps brighten across the tile and reset at the next level. Darken the nearest edge once, even at an intersection. For these two analytic examples, the local scale `|f′(z)/f(z)|` converts a target half-width of 0.007 input units into a fraction of a tile.

```text
d = min(s, 1 − s, t, 1 − t)
h = min(0.31, 0.007 n |f′(z)/f(z)| / (2π))
coverage = clamp(0.5 + (h − d) / max(1e−12, 0.48 h), 0, 1)
value = tile (1 − 0.71 coverage)
rgb = HSV_to_RGB(hue = frac(a) turns, saturation = 1, value = value)
```

Each 640 × 640 panel used a regular 2 × 2 grid of subpixel centres (¼ and ¾ along each pixel axis). Average the four floating-point RGB triples, then scale by 255 and round to RGB8. The small preview displayed the same images at reduced size.

The width, ramps, coverage cap and sampling pattern are specific to this illustration. The sketch assumes an analytic derivative at regular points. Revisit apparent line width under zoom, crossings where `f′ = 0`, zeros, poles, dense contours and inputs without a complex derivative. Phase’s existing grid samples endpoints, so the subpixel convention needs separate review.

### Comparing full contrast and gradual fading in TASK-008

Experiment with both A and B before settling on a fading rule. Compare phase legibility near zeros and poles and check whether B hides contours that are still distinguishable. Hold the levels, resolution and stroke widths fixed when varying supersampling. Then compare output resolutions at a common display size.

The discussion example used `f(z) = z^6` on the same square with 12 phase levels and the same modulus ratio. At 128 × 128 pixels, compare 1 × 1, 2 × 2 and 8 × 8 samples per pixel. Supersampling smoothed the contours, but the dense centre remained dark in A. In B the lines and tile shading faded towards the underlying phase colours as the local spacing fell from four pixels to two. These thresholds are illustrative and remain open for testing.

### Testing isolated contours in TASK-008 and TASK-009

Explore the single-level preference in TASK-008 and revisit it during implementation and verification in TASK-009. Wegert’s *Visual Complex Functions*, §2.5, pp. 32–33, describes repeated sawtooth shading. Isolating one band is a proposal for Phase.

- Compare the unit contour alone with its band in the full family at the same spacing and contrast. Check the direction of increasing modulus and look for an unintended second edge where the shading ends.
- Try `f(z) = z` and `g(z) = 1/conj(z)` away from zero. Both have the same phase and unit circle. The shaded band should extend outwards for the first and inwards for the second.
- Vary zoom, output resolution and supersampling. Compare the preferred ratio with the narrower 1.25 and wider `e` used in the sketches. Check whether the direction remains legible without the shading looking like a whole region has been filled.
- How to handle overlapping bands for closely spaced explicit levels remains open.

## Original discussion prompts

### Start with the picture

An ordinary Phase portrait colours each input point by the argument of the output. For an enhanced portrait, a recurring question is which sets of input points should stand out, and how a reader could identify their values.

| Question to ask with a sketch | Useful example |
| --- | --- |
| Would a single modulus level be useful? | For `f(z) = z`, the input points where the modulus equals 1 form the unit circle. |
| Should phase levels be available independently? | For `f(z) = z`, the phase `π/2` picks out the positive imaginary ray. The origin has no defined argument. |
| Would users want both families at once? | For `f(z) = z²`, a positive modulus level `c` lies at radius `√c`. A fixed phase selects two opposite rays away from zero. |
| What should a contour mean at an exceptional value? | For `1/z`, the origin is a pole. A constant function can put the entire domain on one level or leave that level empty. |
| What should stay legible at small sizes? | For `(z^3 + 1) / (z^3 - 1)`, compare regions near zeros and poles at different zooms and display sizes. |

Earlier discussions asked whether “enhanced” requires both phase and modulus contours. Do users want either, both, another visual cue, or a combination? Would ordinary phase colouring remain visible? A previous phase-only SVG experiment concerned PDF size. It did not settle the meaning of an enhanced portrait.

### How would users choose levels?

- Which quantity does a value refer to? Ask about `|f(z)| = c`, `arg f(z) = θ` modulo a full turn and any other intended quantities. A level of the function's modulus is distinct from the radius of an input point on a polar grid.
- Would someone ask for one value, a list such as `0.5, 1, 2`, a spacing rule, a count, or help choosing levels for a particular view? Should two plots be able to use exactly the same levels for comparison?
- If spacing is meaningful, when would users expect equal differences or equal ratios? How should units, periods, offsets, ranges and endpoints be expressed? Should `−π` and `π` describe the same requested level?
- What should happen for zero modulus, negative or non-finite values, duplicates, an empty selection, very dense levels or levels absent from the visible domain? Which cases deserve an error or a warning?
- Which cues would distinguish families and intersections? Are labels, legends, contrast, line weight or some other treatment needed? What should remain stable across zoom, resolution and final document size?

## Public interface questions

Which of Typst, the plugin exports, the CLI and the Rust API need to expose this behaviour? What would a minimal call and a deliberately customised call look like in the chosen surfaces? Can the same intent be expressed consistently? How should errors reach a user? What should an existing ordinary call produce if nothing new is specified?

The current Typst examples call `phase_rgb` directly with four CBOR arguments. That export returns raw RGB8. The CLI writes a PNG. The package wrapper, option spelling, data representation and public defaults remain open. A general Typst package and matrix input remain separate draft topics.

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
