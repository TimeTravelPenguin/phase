---
id: doc-002
title: Enhanced portraits and level sets
type: other
created_date: '2026-12-12T06:34:49Z'
updated_date: '2026-12-13T10:09:38Z'
tags:
  - enhanced-portraits
  - level-sets
---
# Enhanced phase portraits

**Discussion notes · 12–13 December 2026**

The maintainer reviewed the mathematical examples in TASK-006, the public interface in TASK-007 and the rendering trade-offs in TASK-008. The existing [portrait contract](../../openspec/specs/phase-portraits/spec.md) still describes current behaviour.

| Task | Discussion and next steps |
| --- | --- |
| TASK-007 · Public interface | Reviewed the examples, validation rules and compatibility trade-offs below. The names and signatures are illustrative. |
| TASK-008 · Rendering | Reviewed sampling, visibility, exceptional cases and memory. See the [rendering review](#rendering-review-for-task-008) for the working choices and remaining checks. |
| TASK-009 · Future development | Present a complete implementation plan, including proposed contract changes, and obtain explicit maintainer approval before implementation. |

Related drafts cover Typst packaging (DRAFT-001), precomputed matrices (DRAFT-002) and sampling quality (DRAFT-003).

## Working choices for TASK-006

An ordinary portrait colours each input point by the phase of its image. An enhanced phase portrait represents that phase and adds visual cues that reveal or emphasise a property of the mapping. A single highlighted level is enough. A monochrome polar checkerboard can show phase through angular divisions. We grouped a plain Cartesian checkerboard and modulus-only rings under other domain colourings.

For the identity map, 1 and 2 have the same phase colour. A unit modulus contour passes through 1 alone. The zero-phase contour follows the positive real ray through both points. An author can request either contour or combine them.

**Initial scope.** Focus on phase and modulus contours, directional shading and the ability to highlight individual contours. Leave alternative colouring such as polar checkerboards and highlighting whole regions such as `|f(z)| < 1` for later exploration. Both fit the broader definition of an enhanced portrait.

- Use either level family independently or combine both. Allow explicit values and unions of selections within each family. Draw a shared level once.
- Prefer geometric spacing for the modulus. Keep arithmetic spacing and individually specified levels available. Keep the chosen levels or spacing rule fixed across functions and views.
- Give all levels equal visual weight by default, including `|f| = 1`. Let the user emphasise particular levels separately.
- For a conventional combined portrait, the preferred starting point is **12 phase levels**, 30° apart, with modulus ratio `q = exp(2π/12) ≈ 1.6881`. This matches the angular interval to the step in natural log modulus, giving square cells in log-polar coordinates. The phase count and modulus spacing can be chosen independently.

### Choosing levels

Enhancements are opt-in. Apply defaults only to a requested family when the author leaves its configuration open. An explicitly empty selection contributes no levels. With both families empty and no other enhancements, show the ordinary portrait.

**Phase.** Choose a regular family by a positive integer count `n` (default 12) and optional offset `θ₀` (default 0). Before filtering, the levels are `θ₀ + 2πk/n` for `k = 0, …, n − 1`. A count of 2 at zero offset gives 0° and 180°. Use explicit angles for irregular selections. Omit a separate angular increment option.

**Modulus.** Allow explicit positive levels, geometric spacing with a positive reference modulus (initially 1), or arithmetic spacing. Optional inclusive lower and upper bounds filter the family while preserving its spacing and reference. The powers of two in `[0.25, 4]` are `0.25, 0.5, 1, 2, 4`. Raising the lower bound to `0.3` removes `0.25` without adding a level at `0.3`.

### Angular bounds and equivalent angles

Normalise individual phase levels modulo one turn and merge duplicates silently. For bounds, preserve the span before normalising the endpoints. Follow increasing argument, wrapping through 0° where needed. Any interval covering at least one full turn selects every member of the family once.

Bounds are inclusive and filter existing levels. They leave the underlying phase colours unchanged. With 12 levels at zero offset, the examples below show why the original span matters.

| Angular interval | Selected levels |
| --- | --- |
| 0° → 0° | 0° only |
| 15° → 15° | None. An author can request 15° explicitly. |
| 300° → 60° | 300°, 330°, 0°, 30°, 60° |
| 60° → 300° | Nine levels, from 60° through 180° to 300° |
| 0° → 90° | 0°, 30°, 60°, 90° |
| 0° → 360° or 30° → 390° | All 12 once |
| 0° → 450° or 0° → 720° | All 12 once |

### Exceptional values and visibility

- Reject the whole request if a modulus level is nonpositive or non-finite, or a phase level is non-finite. Identify the offending value.
- In ordinary and enhanced portraits, prefer black for sampled zeros, white for infinite values and neutral grey for NaN. Apply the convention to each sample before blending. This would change current behaviour, including the red used for an undefined argument.
- A pole or zero may fall between samples. These colours describe sampled values. Numerical detection of zeros and poles and guaranteed markers remain deferred.
- Silently omit levels absent from the visible domain. If a level fills a region, leave its interior unobscured by line contours. Highlighting a region is a separate choice.

### Bounds and nearby modulus levels

Bounds filter modulus levels. Each selected contour keeps its usual shading band, even when the band extends beyond the upper bound. For example, with ratio 2 and bounds `[0.25, 4]`, the final contour at 4 darkens on the side of increasing modulus. Its shading returns to full brightness at 8 without drawing a contour there. With contour lines hidden, the brightness jump at 4 still marks that level.

For nearby explicit modulus levels, compress the full brightness gradient into the available interval. With geometric spacing, a band starting at `c` reaches full brightness at the smaller of `c q` and the next higher selected level. If there is no higher level, use `c q`. Leave any gap beyond the usual band unshaded by that contour.

### Level selection across views

Use only the requested values or those defined by the phase count and offset, modulus spacing or family defaults. For example, a request for 12 evenly spaced phase levels keeps the same 12 angles at every zoom. A wider view may reveal more curves belonging to those angles, or more members of a fixed modulus family. Fading changes the visibility of a contour without changing the selection.

**Deferred for future discussion.** Automatic level selection would let the user delegate the choice of levels to Phase. If revisited, one idea is to retain existing levels during refinement and insert new ones between them. For example, the interval from 1 to `q` could gain `√q`, then `q^(1/4)` and `q^(3/4)`. When to refine and which levels to remove when zooming out remain open.

### Crowded contours

Prefer **B, gradual fading**, by default when adjacent contours are too close to distinguish. Keep the selected levels fixed. A user should be able to disable fading and retain **A, full contrast**. TASK-007 can explore how to expose that choice. Keep individually highlighted contours exempt from automatic fading. Normal antialiasing still applies.

### Contour appearance

Allow independent styling of the two families, with a common initial appearance. Avoid accumulating opacity at intersections and give highlighted contours precedence over ordinary ones. Allow lines and graduated shading separately or together. The preferred conventional combined portrait uses both.

Leave labels and legends out of the plugin. Authors can explain selected levels and highlighting in the caption or surrounding text. If the Typst package later supports labelling, Lilaq would handle it. No labelling feature is planned at this stage.

Scale contour line thickness proportionally with rendering resolution by default. For a fixed domain, aspect ratio and final figure size, doubling both pixel dimensions doubles the stroke width in pixels so the printed line weight stays the same. At a fixed rendering resolution, keep the line width in pixels constant when zooming. The shading follows the mathematical levels, so its apparent width can change with the view.

### Brightness within a band

For explicitly listed modulus levels, use geometric shading by default unless the user selects arithmetic shading. Keep the supplied levels exactly as given and do not infer a spacing rule from the pattern of values.

For arithmetic modulus spacing, increase brightness linearly with the modulus. For geometric spacing, increase it linearly with the logarithm of the modulus. For phase, increase it linearly with the angle measured forwards from the start of the band, including across a full turn. Use the actual endpoints if a band is compressed.

For example, when 1 and 4 are consecutive levels in a family, half the brightness change occurs at modulus 2.5 for arithmetic spacing and at modulus 2 for geometric spacing.

### Shading a single modulus level

**Working preference, subject to further testing.** When shading is enabled for a single level `|f(z)| = c`, keep the same directional shading that level would have in a complete family with the chosen spacing. Omit the other levels and their shading. The jump tells the reader which side of a regular contour leads towards larger modulus. Shading entire regions on either side of a threshold (option C in the single-level comparison) is a separate idea for future exploration.

For geometric spacing with ratio `q > 1`, start the dark side just above `c` and brighten on a logarithmic scale until `c q`. The shading ends there without drawing a second contour or starting another band. With the preferred `q = exp(π/6)`, a unit contour shades only `1 < |f(z)| < exp(π/6) ≈ 1.6881`. This width is measured in output modulus. Its apparent width in the image depends on the function.

### Shading selected phase levels

Follow increasing output phase around the circle. Each selected angle starts a band with the same angular width as in the full family (30° for 12 levels). If the next distinct selected angle is closer, compress the complete brightness gradient into that shorter arc. Leave any gap after a completed band unshaded by that contour. Crossing 360° must not cause a reset unless 0° itself is selected.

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

### Checking contour line thickness at publication size

Compare the same portrait at 500 × 500, 1000 × 1000 and 2000 × 2000 pixels. Display all three at the same physical size and compare well-separated contours. For example, a 1 px line at 500 × 500 should correspond to 2 px and 4 px in the larger renders. These widths illustrate scaling only. Include a WASM preview and a higher-resolution CLI render in the comparison.

For a separate zoom comparison, render the unit modulus contour of `f(z) = z` at 1000 × 1000 pixels on `[−4, 4]²` and then `[−2, 2]²`. A 2 px stroke should remain 2 px in both views. With `q = exp(π/6)`, the radial width of the shaded band should double from about 86 px to 172 px.

### Comparing full contrast and gradual fading in TASK-008

Experiment with both A and B before settling on a fading rule. Compare phase legibility near zeros and poles and check whether B hides contours that are still distinguishable. Hold the levels, resolution and stroke widths fixed when varying supersampling. Then compare output resolutions at a common display size.

The discussion example used `f(z) = z^6` on the same square with 12 phase levels and the same modulus ratio. At 128 × 128 pixels, compare 1 × 1, 2 × 2 and 8 × 8 samples per pixel. Supersampling smoothed the contours, but the dense centre remained dark in A. In B the lines and tile shading faded towards the underlying phase colours as the local spacing fell from four pixels to two. These thresholds are illustrative and remain open for testing.

### Testing isolated contours in TASK-008 and TASK-009

Explore the single-level preference in TASK-008 and revisit it during implementation and verification in TASK-009. Wegert’s *Visual Complex Functions*, §2.5, pp. 32–33, describes repeated sawtooth shading. Isolating one band is a proposal for Phase.

- Compare the unit contour alone with its band in the full family at the same spacing and contrast. Check the direction of increasing modulus and look for an unintended second edge where the shading ends.
- Try `f(z) = z` and `g(z) = 1/conj(z)` away from zero. Both have the same phase and unit circle. The shaded band should extend outwards for the first and inwards for the second.
- Vary zoom, output resolution and supersampling. Compare the preferred ratio with the narrower 1.25 and wider `e` used in the sketches. Check whether the direction remains legible without the shading looking like a whole region has been filled.
- Test the explicit levels 1 and 1.2 with `q = exp(π/6)`. The first band should approach full brightness just before 1.2, where the second band starts. Check that the first gradient remains complete and the two bands do not compound. Compare with levels 1 and 2, where the first band should still end at about 1.6881.
- For the identity map at 30° spacing, compare a single 350° level with the pair 350° and 10°. The single band ends at 20°. With both levels, the first band passes smoothly through 0° and reaches full brightness just before 10°. The second band runs from 10° to 40°. Check that replacing 350° with −10° gives the same result.

## Original discussion prompts

The questions below preserve the starting point for TASK-006. The working choices above record the answers.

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

## Public interface discussion for TASK-007

**Portrait features.** An author should be able to reproduce any portrait from Typst with the native CLI and vice versa. This includes level selection, directional shading, highlighting and styling. For example, the same 12 phase levels and highlighted unit modulus contour should be available for a document preview and a high-resolution print render.

**Rust library.** Design `phase-core` for direct Rust callers as well as the CLI and WASM plugin. A documented standalone API helps keep portrait configuration and rendering independent of command-line arguments, plugin encoding and Typst layout. Whether to publish the crate remains open.

**CLI.** The two goals are bulk generation and faster rendering. TASK-010 explores building several plots together. Native optimisations can help with large, high-resolution portraits that are costly to render through WASM.

**Typst package.** The planned package will call the WASM plugin and compose figures with axes and colour bars. Today the Typst examples call `phase_rgb` directly with four CBOR arguments and receive raw RGB8 pixels. The CLI writes PNG files. The CLI and plugin share responsibility for the raster portrait. The Typst package composes the finished figure, keeping axes, ticks and text as vector elements when placing a portrait in a PDF. Standalone decorated CLI output could be revisited later.

**Typst calls.** Use a single `portrait` function with optional enhancements. An ordinary call omits them. Provide constructors for structured arguments so authors can build and reuse settings without writing dictionaries by hand. The package can handle the underlying representation internally.

**Contour constructors.** Provide separate constructors for phase and modulus selections. Authors can combine their results in an array and reuse it across plots. For example, a geometric modulus family with ratio 2 and reference 1 already contains the unit contour. A second selection can highlight that level without drawing it twice.

**Selection validation.** Each constructor accepts at most one way of choosing levels. For phase, choose `count` or `levels`. For modulus, choose `ratio`, `step` or `levels`. If the author omits all selectors, use that family's defaults. An explicit `levels: ()` selects nothing. Reject conflicting selectors and identify them in the error. An illustrative diagnostic for `phase.phase-contours(count: 12, levels: (15deg,))` is “Choose either count or levels. To include both, use two phase contour selections.”

```typst
#let contours = (
  phase.phase-contours(count: 12),
  phase.phase-contours(levels: (15deg, 45deg)),
)
```

**Contour styles.** Provide a dedicated constructor for appearance settings such as stroke and shading. Pass the resulting style to a phase or modulus constructor. Authors can reuse a style across selections and figures while defining the levels separately.

**Style precedence.** Draw each shared level once. An explicit highlight takes precedence over an ordinary style regardless of order. Where priorities match, use the last declared style for the shared level. For example, a red selection of modulus levels 1 and 2 followed by a blue selection of 2 and 4 produces red at 1 and blue at 2 and 4. Reversing those selections changes only the colour at 2.

**Combined defaults.** Provide a convenience constructor that returns the same array as `(phase.phase-contours(), phase.modulus-contours())`. It selects 12 phase levels and a modulus ratio of `exp(π/6)`. Authors can extend the array with additional selections or highlights.

Illustrative Typst calls, with `domain` defined by the caller.

```typst
// Ordinary portrait
#phase.portrait("z", domain: domain)

// Combined defaults
#phase.portrait("z", domain: domain, contours: phase.default-contours())

// Combined defaults with a highlighted unit contour
#let emphasis = phase.contour-style(stroke: 1pt + black)
#let highlighted = (
  ..phase.default-contours(),
  phase.modulus-contours(levels: (1,), style: emphasis),
)
#phase.portrait("z", domain: domain, contours: highlighted)
```

The two families can also share a style while keeping their selections independent.

```typst
#let fine = phase.contour-style(stroke: 0.5pt + black, shading: true)
#let contours = (
  phase.phase-contours(count: 12, style: fine),
  phase.modulus-contours(ratio: 2, style: fine),
)
#phase.portrait("z", domain: domain, contours: contours)
```

**Angular units in Typst.** Require Typst `angle` values for explicit phase levels, offsets and bounds. Convert them to radians with `.rad()` before passing them to the WASM plugin. Preserve full turns in the bounds. For example, `450deg` converts to `5π/2` while `90deg` converts to `π/2`. A contour count remains a positive integer.

```typst
#let regular = phase.phase-contours(count: 12, offset: 15deg)
#let bounded = phase.phase-contours(count: 12, bounds: (300deg, 60deg))
#let custom = phase.phase-contours(levels: (0deg, 45deg, 1rad))
```

**Angular units in the CLI.** Accept `deg` and `rad` suffixes for phase levels, offsets and bounds. Bare numbers denote radians. For example, `90deg` and `1.5707963267948966rad` specify the same offset as `1.5707963267948966`. Preserve the interval span when converting to radians. The existing `--angle` option describes the polar sampling domain and is unchanged by this choice.

**CLI flags and project files.** Keep `phase-cli render` convenient for ordinary portraits and common contour selections. For advanced combinations, use the project configuration proposed in TASK-010, including projects with a single plot. For example, a project could request 12 phase levels, a geometric modulus family of ratio 2 and a separate highlight at modulus 1. The full CLI workflow should express the same portrait choices as Typst. The file format, schema, invocation and flag names remain open.

```sh
# Existing ordinary call
phase-cli render "z" -o ordinary.png

# Illustrative flags for a common selection
phase-cli render "z" --phase-count 12 --modulus-ratio 2 -o enhanced.png
```

The project file supplies the requested settings. The companion file records the settings actually used for each rendered image.

**Importing CLI portraits.** For a single render or a bulk build, support one companion file per PNG. The Typst package reads this file to find the image and recover the domain and colour settings used for the render, including defaults. This avoids repeating the bounds in Typst or relying on a project configuration that may have changed since the render. The file format remains open. Defer checksums. Authors will need to keep each image with its matching record.

### Compatibility before the first release

The entire existing Phase implementation is a proof of concept. Any component or interface may be replaced if needed, including the CLI. No specific replacement has been approved. Before implementing one, present a complete implementation plan and obtain the maintainer’s explicit approval.

For example, Rust currently calls `render_phase_rgb(&mut evaluator, domain, resolution)`. Keeping it alongside a new `render_phase_rgb_with` would preserve ordinary calls but give the library two entry points to document and maintain. A single configurable function could instead take `PortraitOptions::default()` for an ordinary portrait or caller-supplied options for an enhanced portrait. Existing Rust callers would then need to supply that argument. The same trade-off applies to keeping the four-input WASM export alongside a configurable export. Compatibility wrappers are optional.

A plan proposing a change should identify affected callers and show how to migrate and verify them. For example, [the Typst benchmark](../../benchmarks/portrait.typ) encodes the expression, parameter name, domain and resolution separately as CBOR and expects raw RGB8. Changing that interface affects direct plugin callers, tests and examples. A CLI change could affect scripts and would need to address TASK-010’s existing single-plot compatibility criterion.

Pixel colours can change even if signatures stay the same. The current contract specifies red for a NaN argument. TASK-006 proposes black for sampled zeros, white for infinities and neutral grey for NaN in both ordinary and enhanced portraits. This also needs explicit review.

**Open details.** The exact Rust types, function names, WASM encoding, supported stroke settings and presentation of errors remain open. The CLI project schema belongs to TASK-010. The companion file format and the Typst layout remain undecided. Precomputed matrix input remains a separate draft topic.

### Can ordinary and enhanced portraits share a Typst layout?

[The Typst package draft](<../drafts/draft-001 - A-Typst-package-and-worked-examples.md>) considers using Lilaq to colour a grid of phase values. For `f(z) = z`, the points `1` and `2` have the same phase, but only the first lies on the unit circle. Could a separate layer mark that circle accurately, or would Phase need to render the enhanced image itself? Could Lilaq place the same axes around either result? A caption can identify the modulus levels. Any future labelling would belong in the Lilaq layout.

## Original rendering questions for TASK-008

- Which information must survive evaluation? The current [colour function](../../crates/core/src/rendering/colour.rs) maps the argument to RGB8. Two positive real values such as 1 and 2 have the same colour but lie on different modulus levels. Where would a renderer still have access to the required information?
- How should a renderer tell a true level crossing from an angular wrap, a pole, an undefined sample or a discontinuous conditional? What happens near a critical point or a constant region? Would any idea rely on a complex derivative or assume holomorphic input?
- Are neighbouring values or extra samples necessary? How would a choice affect independent row regions, partial batches, strip boundaries, memory, and the cost of evaluating a function? What happens when several levels cross a pixel?
- How should the result behave on a rectangular Cartesian grid and on a radius–angle grid? In the latter case, the displayed axes are radius and angle. How should the seam, the origin and single-sample axes behave?
- What belongs in shared Rust, and what belongs at the native or Typst boundary? How would we compare quality, elapsed time, full Typst compile cost and memory for plausible approaches?
- What would give reviewers confidence in the result? Consider analytically known levels, examples where a level should be absent, visual comparisons at publication size, joins between strips and regression checks for ordinary portraits.

## Rendering review for TASK-008

The [twelve questions and worked examples](<../tasks/task-008 - Explore-rendering-enhanced-portraits.md>) record the maintainer’s preferences. The illustrations used known geometry. A renderer still has to infer that geometry from samples.

### Working choices

| Questions | Working choice | What to verify |
| --- | --- | --- |
| 1 · Coordinates | For both ordinary and enhanced images, the bounds describe pixel edges. Sample pixel centres, including the midpoint on a one-pixel axis. Numerical grids keep their endpoints and the lower bound on a one-sample axis. | A five-pixel image over [−2, 2] has centres at −1.6, −0.8, 0, 0.8 and 1.6. Review changes to ordinary images and existing tests explicitly. |
| 2 · Sampling | Allow bounded adaptive refinement. | Vary the starting grid and refinement limit. A small closed loop can fit entirely between probes. |
| 3–4 · Jumps | Provisionally suppress a suspected false line when uncertainty persists. Keep shading from actual samples. | Revisit the possible override to draw the line and the remaining brightness edge at a jump. Compare with a steep continuous crossing. |
| 5–6 · Appearance | Default to a line and directional shading for either family, including a single level. Keep the controls independent. | Check opposite shading directions for `z` and `1/conj(z)`. A 350° band passes through 0° without a new edge. |
| 7–8 · Crowding | Fade each family independently. For a fixed physical figure size, provisionally scale the spacing thresholds with resolution. Preserve highlights and allow full contrast. | Compare preview and print sizes for `z^6` and `1/z^6`. Highlight the unit contour amongst crowded rings. Check that fading changes visibility alone. |
| 9 · Polar boundaries | Wrap angular neighbours for a positive whole number of turns only. Keep radial edges independent. | Compare 360°, 450° and 720°. For `z − 1` at input angle 0°, only radii above 1 belong to the 0° output contour. The origin and single-row views need explicit tests. |
| 10 · Critical points | Preserve genuine crossings at a single stroke opacity. | The reference saddle at `1 − √3` has two branches at 180°. A constant function on a level should have no interior stroke. |
| 11 · Memory | Reuse a bounded number of rows. Preserve identical RGB8 bytes for independent regions and the corresponding full-image slice on each target. | Render a crossing exactly at a strip boundary, reverse the processing order and vary worker counts. |
| 12 · Quality defaults | Let the CLI and Typst supply the same defaults for now. Pass resolved settings to the shared renderer. | Revisit defaults at the interface boundaries once both workflows can be tried. Sampling budgets, preview controls and cross-target numerical tolerances remain open. |

### Where the renderer needs complex values

The [evaluator](../../crates/core/src/evaluation/mod.rs) visits up to eight complex values at once and excludes padded samples from the final partial batch. Conditional expressions run one sample at a time. Today the renderer immediately converts each value to RGB8. Both 1 and 2 become red, so the finished image cannot identify a unit modulus contour.

Keep complex values available in shared Rust until the renderer has classified exceptional samples, located the requested levels and estimated their coverage. A bounded row buffer can supply neighbouring values across batch boundaries. Use global pixel coordinates for refinement so changing a strip boundary cannot change a sampling decision. Combine subpixel colours before rounding to RGB8. The [native stream](../../crates/core/src/execution/native.rs) can send completed strips to the PNG encoder. The [Typst plugin](../../crates/wasm/src/lib.rs) still returns a complete RGB8 image.

### Alternatives and costs

- **Individual samples** suffice for evaluating a brightness ramp. A fixed tolerance in output modulus can give very different stroke widths across the picture. The reference illustration uses the derivative to estimate width at regular analytic points. The derivative vanishes at the saddle and is unavailable for some maps.
- **Neighbouring samples** supply estimates of change in the two displayed directions. Check phase differences around the circle. For example, moving from 179° to −179° need not cross 0°. Interpolating across a discontinuity can invent a line.
- **Uniform supersampling** gives predictable work. A 600² image with 2 × 2 samples per pixel takes 1,440,000 evaluations before any repeated boundary work. **Adaptive refinement** can concentrate extra evaluations near candidate contours. It must also handle crowded cells, missed features and the cost of regrouping samples for batched evaluation.
- **Full-grid storage** takes 256 MiB for one complex value per pixel at 4096². Three rolling rows take 192 KiB per worker. With one row of overlap on each interior edge, independent 64-row strips repeat about 3.08% of base evaluations. These figures exclude refinement and evaluator storage. The complete WASM RGB8 result adds 48 MiB at this size.

### Verification for TASK-009

The existing plugin returned `(∞, NaN)` for `1/z` at zero in a Typst check. Define which exceptional colour takes precedence for mixed components. A numerical result alone cannot establish that the input is a mathematical pole. Check signed zero, non-finite values, missed singularities and very small finite values separately.

Compare the simple grid, uniform supersampling and bounded refinement against known geometry and a dense reference. Include the isolated bands, line widths, highlights, critical crossing and polar seam above. At a 600 × 144 strip join, `z` on [1, 2] × [−1, 1] places the 0° contour exactly between rows 71 and 72. Keep only the requested rows in the output.

Measure native evaluation and PNG output separately from full Typst compiles. Record actual evaluations, peak memory, plugin size and end-to-end times with matched workloads. The [historical measurements](<doc-001 - Image-optimisation-evidence-and-open-questions.md>) cover ordinary portraits. Enhanced rendering costs remain unmeasured.

## Where to resume

The [portrait contract](../../openspec/specs/phase-portraits/spec.md) describes existing sampling and colour. [Grid geometry](../../crates/core/src/sampling/grid.rs) and [row execution](../../crates/core/src/execution/mod.rs) feed [portrait rendering](../../crates/core/src/rendering/portrait.rs). Numerical rows and image rows run in opposite vertical directions. [Region tests](../../crates/core/tests/regions.rs) check independent renders against the full image. The current [CLI](../../openspec/specs/cli-rendering/spec.md) and [plugin](../../openspec/specs/typst-plugin/spec.md) specs describe today's external behaviour.

[TASK-009](<../tasks/task-009 - Develop-and-verify-enhanced-portraits.md>) remains at the planning stage. Review proposed contract changes and a complete implementation plan with the maintainer before replacing any component. These discussions do not authorise implementation.
