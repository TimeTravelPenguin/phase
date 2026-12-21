# Design

**TASK-009 · Approved implementation scope**

The maintainer deferred CLI dependency changes. Use the existing Clap features for shorthand and leave `--portrait-options`, `serde_json` and `wrap_help` for later review. The JSON sketch and dependency comparison below document the deferred option. The versioned CBOR map remains available through Typst.

For the public calls, start with [the shared model](#2-share-one-validated-portrait-model) and [the CLI and Typst examples](#3-define-a-common-input-for-the-adapters). For the rendering trade-offs, see [sampling](#5-locate-contours-in-displayed-pixel-coordinates), [row storage](#7-stream-rows-with-sufficient-overlap) and [the verification matrix](#9-verify-the-result-in-layers).

## Context

The [proposal](proposal.md) marks the two changes to existing pixels. The [discussion record](<../../../backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md>) distinguishes working preferences from the illustrative renderer. The current [grid](../../../crates/core/src/sampling/grid.rs) feeds numerical evaluation and images. The [portrait path](../../../crates/core/src/rendering/portrait.rs) reverses rows and immediately maps each complex result to RGB8. At that point 1 and 2 are indistinguishable. Both the [native stream](../../../crates/core/src/execution/native.rs) and [plugin](../../../crates/wasm/src/lib.rs) rely on this path.

## Goals / Non-Goals

Keep complex samples available long enough to locate levels, estimate coverage and colour a pixel once. Support direct Rust callers, identical region joins on each target and reproducible settings across the CLI and Typst. Keep the ordinary path cheap.

The renderer returns raster pixels. It does not need symbolic derivatives, paths suitable for vector export, a retained complex grid or knowledge of the final document layout. The mathematical examples constrain the output. The implementation must also work with non-analytic and conditional expressions.

## Decisions

### 1. Separate cell geometry from numerical sampling

Keep `Grid::new`, domain validation, `Grid::row`, `evaluate_expression`, `evaluate_rows` and explicit coordinate evaluation intact. Add a raster coordinate view inside `sampling` derived from the same validated axis bounds and counts. For column `x`, image row `y` and within-cell fractions `u,v` measured right and down, use

```text
horizontal = left   + (right - left)  × ((x + u) / width)
vertical   = bottom + (top - bottom) × ((height - 1 - y + (1 - v)) / height)
```

Use integer index differences before conversion, compute fractions before multiplying by the span, and use the nearer bound for precision. Define shared edges by a canonical global index so either adjacent cell evaluates the same point. Midpoints on symmetric odd axes must land at zero. Avoid multiplying a huge row count by a subdivision factor. Resolve polar coordinates after interpolation, reusing the rotation along each row. Test rounding near tiny spans and large finite endpoints.

The ordinary path visits centres once without constructing contour data. Keep the finite nonzero f32 hue-sector convention of [`phase_color`](../../../crates/core/src/rendering/colour.rs), split out floating RGB and round only at the end. Classify any infinity first, then any NaN, then both components zero including signed zeros. Use white, grey `128/255` and black respectively. The plugin produced `(∞, NaN)` at `1/z` evaluated at zero during TASK-008. White records the infinite component without inferring a pole. Very small finite values retain a hue.

### 2. Share one validated portrait model

Proposed Rust API in `phase_core::rendering`, shown as call shapes. Domain and resolution validation still use `Grid`.

```rust
let options = PortraitOptions::combined(Quality::Standard);
let portrait = PreparedPortrait::new(grid, options)?;
let pixels = portrait.render_rgb(&mut evaluator)?;
portrait.render_region(&mut evaluator, rows, &mut destination)?;
```

- `PortraitOptions` holds ordered typed selections and a resolved sampling budget. Provide ordinary, combined and individual selection constructors with reusable `ContourStyle`. Direct callers can compose typed phase and modulus variants without serialisation. A separate `PortraitOptionsError` covers invalid configuration at construction, including the selection index, field and value. Keep existing render and stream error types for validated rendering.
- `PreparedPortrait` owns the copyable grid and immutable compiled settings. Methods delegate to a single region engine. Full output reserves checked RGB space once. Add `execution::stream_portrait` taking a prepared portrait in place of the grid on native targets. Keep `render_phase_rgb`, `render_phase_region`, the evaluation re-export and `stream_phase_rgb` as ordinary entry points through the same engine. This avoids a mandatory argument for every current caller.
- Keep a strict versioned input representation separate from the validated Rust types. Reuse Serde for the data shape and conversions in core. Each adapter chooses its default preset and passes it explicitly to the same resolver. No checks of platform, thread count, zoom or detected speed in the renderer select quality. Allow read-only access to resolved selections and settings so TASK-010 can later record actual defaults.
- Validate the whole request before evaluating anything or touching output. Reject malformed shapes, unknown or duplicate keys, wrong versions, invalid combinations, non-finite fields and out-of-range styles. Return an indexed diagnostic such as `contours[1].levels[0] must be positive, got 0`. Check limits on dimensions, bytes and reservations with fallible arithmetic. Region validation checks only the requested range and buffer. Empty valid ranges do no work.

### 3. Define a common input for the adapters

For review, this version 1 map represents 12 rays, powers of two and a red unit circle. The deferred CLI example uses JSON. WASM receives the corresponding CBOR map.

```json
{
  "version": 1,
  "quality": "standard",
  "contours": [
    {"family": "phase", "count": 12},
    {"family": "modulus", "ratio": 2},
    {"family": "modulus", "levels": [1],
     "style": {"colour": [255, 0, 0], "width": 1.5, "opacity": 1,
               "priority": 1, "fade": false}}
  ]
}
```

| Field | Proposed meaning |
| --- | --- |
| `version`, `contours` | Required integer 1 and ordered array. Empty array selects ordinary rendering. |
| `quality` | Optional `standard` or `preview`. |
| `family: phase` | Either positive `count` with optional `offset` or `levels`. Defaults to count 12, offset 0. Optional two-element `bounds`. All wire angles use radians. Optional `band_angle` in `(0, 2π]` for explicit levels. |
| `family: modulus` | Choose `ratio` with optional `reference`, `step`, or `levels`. Default to geometric spacing. Optional pair of inclusive positive `bounds`. Explicit lists accept one of `band_ratio` or `band_step` to set shading independently of level selection. |
| `style` | Optional `line` and `shading` booleans, both true by default. `colour` is a stroke RGB8 triple, default black. `width` is a finite positive multiplier of reference width. `opacity` and `depth` are stroke opacity and shading depth in [0, 1]. |
| `style.priority` | Signed integer, default 0. Higher values win shared levels and overlapping strokes. A guide at −1 yields to an ordinary style. A style at 1 takes precedence over both. Priority leaves width, colour, opacity and fading unchanged. |
| `style.fade` | Optional boolean, default false. True lets crowding reduce the stroke opacity and shading depth of levels using this style. |

Configure fading exclusively through `ContourStyle`. Resolve omission to false when preparing the style. The same style keeps its setting wherever an author reuses it. At a shared level the winning style supplies the setting. Find neighbouring levels across all selections of the same family, including those whose styles disable fading. See [how two styles share one family](../../../docs/src/inside-phase/typst-contours.md#two-styles-in-one-family).

The default visibility multiplier is 1, preserving the configured stroke opacity and band depth even when levels crowd together. Enabling fading can keep dense lines from merging into a solid patch. A level alone in its family has no neighbour to crowd it. Revisit the style default and transition thresholds with the working renderer. Compare identical views near zeros and poles with shading held fixed.

Numeric fields accept integers or floats where real values are needed. Require exact integers for version, count, priority and channels. Compare signed priorities directly to avoid overflow when two values are far apart. Preserve omission separately from an empty list. A disabled line leaves shading available. A disabled band still leaves its level in the set used to limit earlier bands. If both effects are off for every selection, use ordinary sampling. Reject an offset with explicit levels and a reference with step or explicit levels. Non-default fields must belong to the selected family.

**Native CLI.** Extend the existing Clap `Render` arguments in [render.rs](../../../crates/cli/src/render.rs). Keep expression, parameter, resolution, Cartesian and polar defaults, `--angle` in radians, output, licence handling, `--threads` and `--force` unchanged. Map these forms to the same input model.

```sh
phase-cli render 'z' -o ordinary.png
phase-cli render 'z' --enhanced --quality preview -o preview.png
phase-cli render 'z' --phase-level 350deg --phase-level 10deg -o wrap.png
phase-cli render 'z' --phase-count 12 --modulus-ratio 2 -o powers.png
phase-cli render 'z' --portrait-options '{"version":1,"contours":[{"family":"phase","count":12},{"family":"modulus","ratio":2},{"family":"modulus","levels":[1],"style":{"colour":[255,0,0],"width":1.5,"opacity":1,"priority":1,"fade":false}}]}' -o unit.png
```

Support `--phase-offset`, `--phase-bounds START END`, `--modulus-reference`, `--modulus-step`, repeated `--modulus-level` and `--modulus-bounds MIN MAX`. Family flags request only those families, phase before modulus. Use `--phase-level=-10deg` for a negative value and test negative pairs. Convert `deg`, `rad` and bare radians before filtering. Reject conflicting selectors. `--enhanced` accepts `--quality` alone among portrait flags. `--portrait-options` supplies all portrait settings and excludes all other portrait flags. It reads one value, with no path lookup. A single JSON value provides immediate parity without defining a project file grammar. Document shell quoting and the host argument length limit.

Keep checked PNG dimensions, streamed writes to a temporary file beside the destination, encoder completion, flushing, and no-clobber persistence unless `--force` was given. Exercise parse, validation, worker, I/O and finalisation errors. TASK-010 can later feed the same request from each project plot. Coordinate the per-PNG companion format, collision protection, pair publication on failure and Typst import with that work and DRAFT-001. No companion is written here.

**WASM and Typst.** Keep `eval`, `eval_points` and `phase_rgb`. Add `phase_rgb_with` in `crates/wasm/src/lib.rs` using the same four separately encoded arguments and a fifth CBOR argument. Decode the map with Ciborium, reject trailing bytes in that argument, validate version and settings, then reuse the compiler and renderer. Check the protocol's result length and fallible allocation before returning contiguous raw RGB8. Map errors through the plugin error type without exposing partial pixels. A separate export avoids changing the arity of existing documents.

Provide runnable local helpers in `examples/portraits.typ` for review before packaging. Require the expression and domain as positional arguments to `portrait` so Typst reports a missing domain before rendering. The `cartesian` constructor requires named `real` and `imag` ranges so the two pairs are easy to distinguish. Use `none` to detect an omitted range and identify the missing axis before calling the plugin.

Default the named `parameter` argument to `"z"`, matching the CLI. Accept an explicit override such as `portrait("w^2 + 1", domain, parameter: "w")`. Pass the selected name as the second CBOR argument without inferring it from the expression.

Omitting `resolution` in Typst requests a 1200 × 1200 raster and preserves the supplied domain, including rectangular bounds. At 100 mm wide this gives about 305 ppi. See the [print calculations and publisher guidance](../../../docs/src/inside-phase/typst.md#sizing-a-portrait-for-publication). For a Cartesian resolution, accept two explicit pixel counts or allow `auto` in either position when the other count is supplied. Derive the missing count from the ratio of the domain spans to give equal scale on both axes up to integer rounding.

Use `resolution((16, 9), width: 1200)` or `resolution((16, 9), height: 675)` to construct the reusable pair `(1200, 675)`. Require a positional width-to-height ratio and exactly one named pixel count. This calculation is independent of the domain.

For both `resolution` and Cartesian `auto`, preserve the supplied count and round only the calculated dimension to the nearest pixel, with exact halves rounded up. An ideal count of 0.5 therefore gives one pixel. If the result rounds to zero, report the calculated dimension and suggest increasing the supplied count or requesting an explicit single row or column. Validate both dimensions in Typst before encoding two positive integers for the plugin.

Typst checks the arguments and its own arithmetic. Leave target-specific size checks and fallible buffer allocation to Rust. Preserve the requested size without a pixel cap or a second calculation of Rust's allocation limits in Typst. For invalid input, name the argument and suggest a correction. For recoverable size or allocation failures, aim for a short plugin error with the dimensions and a suggestion to reduce the resolution. Host failures may prevent a diagnostic. See the [worked example](../../../docs/src/inside-phase/typst.md#explaining-a-failed-render).

The helper chooses the ordinary or configurable call, supplies quality, encodes arguments separately, then hands the bytes to Typst's RGB8 decoder at the requested dimensions. Require native angle values in phase constructors and convert with `.rad()` before reduction. Use dimensionless width multipliers at this layer. Physical strokes in points need the final layout size.

```typst
#let domain = cartesian(real: (-2, 2), imag: (-1, 1))
#let emphasis = contour-style(
  colour: rgb("#ff0000"),
  width: 1.5,
  opacity: 1.0,
  priority: 1,
  fade: false,
)

#let selections = (
  phase-contours(count: 12),
  modulus-contours(ratio: 2),
  modulus-contours(levels: (1,), style: emphasis),
)
#portrait("z", domain, resolution: (1200, auto), contours: selections)
```

Omitting `contours` or passing `contours: ()` requests an ordinary portrait. Accept `contours: auto` as shorthand for `contours: default-contours()`. Resolve it in Typst before encoding so the plugin receives the same ordered array, `(phase-contours(), modulus-contours())`, in either case. Keep the constructor available for [styling the unit contour](../../../docs/src/inside-phase/typst-contours.md#highlighting-the-unit-contour). Supply runnable imports, domain and plugin path in the example. Include equivalent calls in the documentation.

Require an array for `levels` in both Typst constructors. A scalar such as `levels: 3` could be read as a count. For phase, suggest `count: 3` for three directions or `levels: (3deg,)` for one direction at 3°. For modulus, suggest `levels: (3,)` for one value. Reject scalar angles too. Preserve the [distinction between an empty array and omitted selectors](../../../docs/src/inside-phase/typst-contours.md#a-count-or-a-list-of-values).

### 4. Resolve levels and bands without expanding an infinite family

Normalise finite angles modulo a turn after checking the original bound span. Treat spans of at least one turn in magnitude as complete. For shorter spans compare the positive circular distance from the start with the directed arc length. Preserve exact equal endpoints as a singleton test. For polar neighbour wrapping require a positive integer turn count within rounding error. Start with a tolerance of eight floating-point spacings at the represented multiple of `2π` and test just inside and outside it. A 450° view covers every phase in a selection but its input rows do not wrap.

Keep sorted explicit values and compact regular descriptors. Find predecessors and successors by binary search for lists, angular index for rays, log ratios for geometric powers and division for arithmetic multiples. Clamp indices to the permitted bounds and verify neighbouring candidates against their actual values. Use scaled norms and log differences to handle tiny and large finite components. Use `ln_1p` near ratio 1. Avoid computing an overflowing `c × ratio` when comparing a band in log space.

Merge equivalent directions including the wrap and coincident modulus values across selections. Compare normalized directions with a small turn-relative rounding allowance and positive magnitudes with a local representable-value tolerance. Start with eight floating-point spacings, test near distinct values and prevent transitive chains by comparing to one fixed representative. Preserve distinct explicitly supplied nearby moduli. For a shared level, use the style with the highest priority, breaking ties by later declaration. Keep nominal spacing separate. When an explicit level wins and coincides with a generated level, retain the last matching generator's spacing unless the explicit selection overrides its band. Otherwise use the winning selection's spacing. Restyling the unit contour in powers of two keeps its band from 1 to 2.

At each finite nonzero sample find the preceding selected level and next distinct member of **the whole family**. Use cyclic neighbours only for phase. Measure the forward distance from the preceding level in radians, log modulus or modulus. Divide by the smaller of its nominal span and the distance to the next selection in those units. The band is half-open. At its start progress is zero, at or beyond its end the factor is one. No lower modulus neighbour means no shading. For example a unit contour at ratio 2 shades towards 2 even when the upper filter is 1.

Never loop from a vanishing modulus through all powers. Split an ambiguous cell before enumerating many crossings. At the depth limit test the nearest bracketing levels per descriptor at each probe, including explicit selections even when a generated family is dense. Resolve priority only among verified strokes. A high priority cannot restore an unresolved crossing. Collapse indistinguishable generated neighbours at floating-point precision and bound index correction steps. Retain full-contrast shading at sampled points when fading is disabled. Document that unresolved subpixel curves can still be missed. Cost scales with the number of requested selections, with logarithmic searches in explicit lists.

### 5. Locate contours in displayed pixel coordinates

Keep `evaluation::visit_samples` as the shared route to Symbolica. Gather complete rows or bounded groups of points for eight-lane evaluators and use scalar evaluation for conditionals. Exclude padded lanes, preserve stable global positions and use one evaluator workspace per worker. Process neighbourhoods across batch boundaries. A tolerance in output units would make the same stroke change width with the function. An analytic derivative would fail at critical points and for expressions such as `conj(z)`.

Proposed initial budgets for the two interfaces follow. These are experiments to measure after approval.

| Mode | Colour samples per pixel | Geometry per source pixel |
| --- | --- | --- |
| Ordinary or empty | Centre only | None |
| Enhanced preview | Centre only | Corners, centre and edge midpoints, up to one subdivision |
| Enhanced standard | 2 × 2 at quarters | Same probes, up to two subdivisions |
| Reference tests | 8 × 8 or denser | Independent analytic distances where known, denser sampling elsewhere |

For each source pixel, retain a small cache of corners, edge midpoints and centre. Subdivide into four equal cells where probes disagree on crossings, wrapping, curvature, local extrema, jumps or invalid values. Reuse the dyadic positions. At depth two, the union of geometry probes fits on a 9 × 9 lattice per source pixel, at depth one on 5 × 5. Use interpolation for final root estimates inside that budget. Colour samples retain their area weights even when reused as probes. Compare with simple centre and uniform 2 × 2 paths to quantify the extra work.

1. **Find candidate levels.** Compare local bracketing levels at the probes. For a phase ray at θ, rotate the scaled complex value by `−θ`. Seek a zero of its imaginary component with positive real component at the crossing. This rejects the opposite ray and handles the principal argument cut. For positive modulus use signed log distance from the selected value or a scaled direct difference. Exclude exceptional samples from interpolation and refine any cells they touch.
2. **Resolve local geometry.** Estimate edge roots by interpolation. Check shrinking residuals and midpoint consistency along subdivided edges against the observed range. Refine near-zero interior extrema and near tangencies even when corner signs agree. Preserve verified on-level edges with a consistent owner. Suppress interior lines on a constant patch. For four alternating crossings, use centre and edge probes to establish connectivity. Where a stationary point lies on the level, fit a local quadratic from the stencil, verify opposite curvature and a near-zero stationary value, and join all four arms there. Test translated saddles away from pixel centres.
3. **Handle uncertainty.** Use a scale-normalised residual and screen displacement to decide whether successive approximations agree. Start by refining if midpoint deviation exceeds one quarter of local variation or estimated crossing movement exceeds 0.25 px. Treat a bracket with a persistent value gap, no approaching intermediate values or an invalid interior as suspect. If still unresolved at the cap, suppress its stroke and retain actual sampled shading. Compare a shrinking bracket on a steep continuous map with a synthetic step. Keep a draw-anyway comparison in the test harness for review before exposing an override.
4. **Cover samples.** Use shortest distance to verified segments in image space. Extend each segment's affected box by half the stroke width plus antialiasing support. Clip at nonperiodic edges. For a positive integral-turn polar domain, use periodic angular source rows with unwrapped local distances and split seam coverage between edges. Avoid duplicate contributions on one-row or very short views. Never join the radial edges. At radius zero use the single Cartesian origin, with no inferred output phase for a sampled zero.

### 6. Compose one pixel

Use the [reference illustration](../../../backlog/docs/assets/contours-12.webp) as the starting appearance. Its 0.007 input-unit half-width on a square of side 4 suggests a default full width of `0.0035 × min(width, height)` pixels, or 2.24 px at 640². Hold the pixel width fixed under zoom. Reject an unrepresentable scaled width before computing row indices. Compute coverage with a linear transition over one colour sample's width around the stroke boundary, integrating both edges for thinner lines. Take the maximum coverage of repeated pieces of one stroke.

Estimate local spacing as the nearest distinct same-family level difference divided by the magnitude of the local change per displayed pixel, using circular differences for phase and the corresponding band coordinates for modulus. Use the closest of the two sides. A single selected level has no crowding neighbour. Use measured segment distances where a local gradient degenerates. Where fading is enabled, scale stroke opacity and ramp depth together using a smooth cubic transition from invisible to full strength over `[2, 4] × min(width, height) / 128` pixels. Call this multiplier `visibility`. With fading disabled it is 1, so coverage, opacity and depth still apply. Priority never sets visibility. Revisit these provisional thresholds at print size.

```text
band factor = 1 − visibility × depth × (1 − progress)
tile        = phase factor × modulus factor
alpha       = coverage × visibility × opacity
sample RGB  = (1 − alpha) × tile × hue RGB + alpha × stroke RGB
```

For each colour sample, exclude distinct strokes with zero effective alpha before comparing priority, coverage and declaration order. Use the floating-point product above without an epsilon or RGB8 rounding. Even a faint positive contribution competes. Apply the winner once. If none qualify, keep the shaded phase colour. This step leaves the earlier choice of style for a shared level and the separate band calculation intact. Check that translucent lines stay equally dark at crossings.

During visual review, [inspect the transition to zero](../../../docs/src/inside-phase/typst-contours.md#when-a-stroke-becomes-transparent) where a higher-priority ring crosses a guide. Compare a faint positive alpha with exactly zero, once by changing opacity and once through crowding. Look for an abrupt change in the guide as it becomes visible through the intersection.

Use depth 0.20 for phase and 0.25 for modulus, default stroke opacity 0.71, and factor 1 outside a band. Exceptional colour samples bypass all styling. Average in floating RGB as in the illustration. Quantise once. Check full resolution and fixed physical display size separately.

### 7. Stream rows with sufficient overlap

Keep the existing native 128 KiB RGB strip target, minimum one complete row. Derive source overlap on both sides of an output strip from `ceil(maximum half-width + antialias support)` plus one row for the derivative stencil. Clip with checked arithmetic or wrap only at angular seams. A fixed one-row overlap cannot support thick strokes. Generate geometry in global source-cell order and deposit coverage into a rolling window of destination rows. Flush only after every possible contributor has been processed. Emit just the requested range, with no dependence on earlier calls. Cap periodic lookups to distinct physical rows and use distance modulo the image height. Use a stable tie break for equal candidates.

Reuse a bounded set of complex probe rows, a local subdivision cache and a ring of accumulated colour and coverage rows. Stream segments directly into the active window. Reserve fallibly and account for line width, quality and actual worker count. Memory per worker is proportional to width times active row count, plus evaluated expression state and one RGB strip. For very thick strokes, process fixed-height destination blocks with rescanned source overlap to cap accumulation storage. Preserve the huge-height region path without allocating a full-image index. The plugin also needs its final `3 × width × height` bytes. Keep the existing single-thread path, bounded channels, ordered writes, licence inheritance, worker error propagation and buffer recycling in native execution.

For scale, at 4096² one complex value per pixel would take 256 MiB and three complex rows take 192 KiB per worker. The RGB result alone takes 48 MiB. These numbers exclude coverage, colour samples and adaptive caches. A 4096-wide native strip currently holds ten rows. Measure redundant halo evaluations before changing that target. Larger strips reduce repetition but increase memory and may reduce parallelism. Do not alter scheduling unless identical bytes and measured gains justify it.

### 8. Review dependencies before changing manifests

| Choice | Reason and target cost |
| --- | --- |
| Standard Rust math and existing Symbolica, Serde and thiserror | Use `atan2`, `hypot`, `ln_1p` and `rem_euclid` with scaled comparisons and tested special cases. Keep local cell geometry so probes and output can stream together. Reuse Ciborium and the existing plugin protocol. No additional core or WASM runtime dependency. Measure the cost of new monomorphised code in the release plugin. |
| Defer [contour 0.13.1](https://docs.rs/crate/contour/0.13.1) | Its regular scalar-grid isolines could help with a vector export. The renderer needs positive complex rays, local refinement, strip ownership and exceptional samples. Adapting whole-grid paths adds storage and still requires special handling. Its [MIT or Apache-2.0 manifest](https://raw.githubusercontent.com/mthh/contour-rs/master/Cargo.toml) includes geo-types, slab, rustc-hash and lazy_static. Reassess maintenance and target cost if that use case arises. |
| Start with deterministic generated tests | Seeded domain generation and independent oracles fit the existing host tests. [Proptest](https://docs.rs/crate/proptest/1.12.0) offers shrinking and regression persistence if geometry failures prove hard to minimise. Its [MIT or Apache-2.0 manifest](https://raw.githubusercontent.com/proptest-rs/proptest/main/proptest/Cargo.toml) includes random generation and optional regex and process features. Revisit as a host dev dependency only. |
| Request CLI-only approval | Use the already locked `serde_json` 1.0.154 for inline maps, with float round-trip decoding. It currently appears as a WASM crate **dev** dependency. Its MIT or Apache-2.0 dependency tree includes serde_core, itoa, memchr and zmij. Clap already has `derive`. Enabling `wrap_help` adds [terminal_size](https://docs.rs/crate/terminal_size/0.4.4) (MIT or Apache-2.0, rustix or windows-sys depending on target). Keep both changes in `phase-cli`. Review the lockfile, licences and native and WASM feature trees before accepting the change. |

A handwritten options parser would duplicate validation and introduce another syntax. If CLI dependency approval is withheld, revisit the scope of advanced CLI input with the maintainer before promising parity. No dependency, tool installation or project format is authorised by this plan.

### 9. Verify the result in layers

Use independent coordinate and distance calculations, with fixed edge cases alongside generated examples. Generate valid bounds and ordered ranges by construction. Include widths 1, 7, 8, 9, 19 and 257, singleton heights, odd final strips, negative angles and near-coincident levels. Record the seed and reduce any counterexample into a permanent fixture. Test normalisation twice, whole-turn shifts, union order without ties, monotone band progress, exact area conservation, exhaustive small strip partitions and reverse assembly. Generate malformed requests separately. Check the expected failure and untouched output.

| Review set | Evidence and pass condition |
| --- | --- |
| Ordinary migration | Numerical grid and point CBOR remain byte-identical. New ordinary RGB matches a separately derived centre oracle. Empty selections and wrappers match exactly. Preserve finite HSV rounding cases. |
| Identity and reference rational map | Recreate the [two panels](../../../backlog/docs/assets/contours-12.webp) at 640² on `[-2, 2]²`. Inspect equal emphasis, 12 directions and powers of `exp(π/6)`. Locate the 180° crossing at `1 − √3` with four arms and single opacity. Repeat with nine rays to exclude it. |
| Ray, circle and bands | Check positive half-ray, `z²`, constant and absent levels, 350° alone and with 10°, power bounds, isolated unit level on `z` and `1/conj(z)`, ratios 1.25, `exp(π/6)` and `e`, levels 1, 1.2 and 2, and arithmetic versus log midpoint. Verify exact ramp factors independently of strokes. |
| Sampling limits | Compare centre, uniform, preview and standard against dense and analytic references. Include a tiny translated loop between probes, tangency, steep crossing, unresolved jump, cut, zero, pole, signed zero, subnormal, NaN and mixed components. Inspect false lines and missed features explicitly. |
| Visibility | Compare `z^6` and `1/z^6` at 128² with 1, 4 and 64 colour samples per pixel. Inspect each family alone, mixed styles within one family, a style reused across families and coincident intersections. Test the unit contour with raised priority alone, fading enabled alone and both together. Compare 500², 1000² and 2000² at one print size and fixed 1000² zoom from `[-4, 4]²` to `[-2, 2]²`. Measure stroke width and check that the isolated band grows from about 86 to 172 px. |
| Joins and polar domains | Compare 600 × 144 at rows 71/72, shifted joins, widths crossing evaluator batches, thick strokes, 360°, 450°, 720°, a partial turn, centre-of-origin and single-row fixtures. Require exact same-target bytes between full, region and stream runs, including out-of-order calls and all available worker counts. |
| Interfaces | Decode PNG against direct native output. Compile real Typst fixtures exercising all four exports, valid and invalid CBOR, strict field validation, conflicting flags, replacement failures and equivalent options. Check identical resolved settings, layout, dimensions, branch topology and exceptional colours. |

For review, target at most 0.5 px displacement on isolated analytic contours and 0.5 px error in integrated stroke width on straight test cuts at standard quality. Require exact bytes for discrete fixtures shared across targets. For general floating-point portraits report count and location of differences, maximum channel error and error percentiles. Investigate any difference above one channel unit or any change in level membership or topology. Document any proposed tolerance change with the failing example for maintainer review. Do not mask failures with a global image similarity score.

**Cost and memory.** Follow the [benchmark guide](../../../benchmarks/README.md). Before modifying source or dependencies, save the revision, lockfile identity, toolchains, hardware, licence mode, ordinary release binaries, plugin, raw outputs and baseline trials. Use a fresh filename for every baseline. Keep historical results separate. Establish a second reference after the approved pixel migration. Use that reference for lossless optimisation comparisons. Require equivalent outputs first. Report intentional sampling changes and different quality presets as separate cost and accuracy measurements.

- Use the existing native compile, grid and RGB stages for rational, polynomial, transcendental and conditional cases. Add prepared enhanced RGB, count actual scalar points, padded lanes, subdivisions and repeated overlap work separately. Time full release CLI PNG processes with one thread and an available higher limit, recording the actual worker count.
- Time fresh **complete Typst compiles** for matched ordinary, combined and styled unit-contour fixtures, plus numerical controls. Cover Cartesian and polar 600², a larger 2048² render where supported, and native 4096² streaming. Vary height at fixed width and resolved stroke width. Record peak process RSS, maximum live rows and scratch bytes per worker, WASM high-water memory where observable, plugin bytes and any allocation failures. Distinguish process RSS from plugin memory.
- Use one untimed warm-up per workload, interleave variants in a reproducible balanced order and collect 20 trials per main case. Record raw CSV at full precision with run order, dimensions, quality, worker count and timing boundaries. Report mean, median, sample variance, sample standard deviation, p5, p95 and range. For large runs document any smaller sample size. Investigate ordinary regressions and growth with image height. Report unresolved trade-offs and review the default budgets with the visual evidence before release.

## Risks / Trade-offs

| Risk | Mitigation |
| --- | --- |
| Existing images change silently | Show the sampling change in a before/after table in Inside Phase, keep separate coordinate and colour fixtures, and flag the migration in the release notes. |
| Missed fine features or inferred jumps | Retain the reference cases and compare both policies on actual images. State the finite sampling limits in user documentation. |
| Very dense families, extreme zoom or very thick strokes | Bound per-cell probes, query neighbours lazily, reserve fallibly and record worst-case work. Include adversarial inputs and very tall regions. |
| Boundary defaults drift | Exercise one common corpus through Rust, CLI and Typst. Version the options and document effective settings. |
| Native and plugin costs differ | Keep preview explicit. Review print and preview measurements before changing either default. Flag any unavailable licensed parallel run instead of claiming it passed. |

## Migration Plan

1. Obtain explicit approval of the [scope](proposal.md), proposed contracts, CLI dependencies and checklist. Preserve the baseline before editing. Record approval and unresolved conditions in TASK-009.
2. Land the coordinate and exceptional-colour migration as an independently reviewable step across the core, both callers and fixtures. Preserve numerical endpoint assertions. Replace the old reversed-grid image oracle in [regions.rs](../../../crates/core/tests/regions.rs) with separately sampled cell centres. Keep invalid ranges, overflow, empty ranges and very tall image checks. In the one-column tall fixture the real coordinate becomes 0.5 and the end rows become `[240, 255, 0]` and `[240, 0, 255]`.
3. Update [WASM tests](../../../crates/wasm/src/tests.rs) for `z` on `[-1, 1]²` at 3 × 2. The top row becomes `[0, 255, 98] [128, 255, 0] [255, 157, 0]` and the bottom row `[0, 98, 255] [128, 0, 255] [255, 0, 157]`. Check the [polar example](specs/typst-plugin/spec.md) and [CLI polar rows](specs/cli-rendering/spec.md). Run the [Cartesian](../../../tests/portrait/cartesian/test.typ) and [polar](../../../tests/portrait/polar/test.typ) Tytanic tests against the current plugin alone. Keep numerical checks separate and retain [compare.typ](../../../benchmarks/compare.typ) for like-for-like builds. Defer the dedicated two-plugin migration test. Once the Typst library can compose figures, compare rendered pages with reviewed PNG references in DRAFT-001.
4. Add the prepared model, renderer, strip stream, adapters, examples and evidence in the [checklist order](tasks.md). Verify the ordinary path at each stage. Update the Rust API examples, book and benchmarks. Review actual results before accepting visual defaults or marking the task complete.
5. If a stage fails, isolate it and restore the last verified behaviour in a reviewed corrective change. Disable new entry points and revert their callers together if needed. Rolling back the pixel migration also restores the previous colour and coordinate fixtures. Preserve numerical APIs and user outputs. No stored project data needs conversion.
6. Seek separate authorisation to archive after verification. Merge approved deltas once through OpenSpec, update the plugin purpose's export count at that time, validate all specs and refresh moved Backlog references. Until then, active specs describe the current implementation.
