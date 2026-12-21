# Proposal

**[TASK-009](<../../../backlog/tasks/task-009 - Develop-and-verify-enhanced-portraits.md>) · Approved for implementation with CLI dependency changes deferred**

## Why

The values 1 and 2 have the same phase colour, yet only 1 lies on the unit modulus contour. The [TASK-006 through TASK-008 discussions](<../../../backlog/docs/doc-002 - Enhanced-portraits-and-level-sets.md>) established how authors want to see that distinction in both a Typst preview and a native print render.

![Reference illustration of the identity and rational maps, with phase rays and modulus contours](../../../backlog/docs/assets/contours-12.webp)

*Reference illustration from TASK-008.* The left panel shows `z`. The right shows `(z − 1)/(z² + z + 1)`. The crossing on the cyan contour is a test case for the proposed renderer.

## What Changes

- Let authors add phase rays, modulus contours or both to an ordinary portrait. Offer 12 evenly spaced phases and modulus ratio `exp(π/6)` as a combined preset. Support explicit, bounded and overlapping selections. Let authors set priority and fading independently in reusable contour styles.
- Enable strokes and directional shading by default for selected contours. Preserve crossings and keep the requested levels fixed across views. Let authors opt into fading through a contour style. Measure crowding separately for phase and modulus.
- **BREAKING** Treat image bounds as pixel edges. Sample ordinary images at pixel centres and enhanced images inside the same cells. A single pixel spans the axis and its centre is the midpoint. Numerical grids retain endpoint sampling.
- **BREAKING** Colour sampled zeros black, infinities white and NaNs grey in both modes. Propose white when the components include both infinity and NaN. These colours describe samples and cannot guarantee a marker at every zero or pole.
- Preserve ordinary Rust calls, `phase-cli render`, the four-input `phase_rgb` export and both numerical exports. Add configurable rendering in shared Rust, native PNG output and a separate configurable WASM export with worked Typst helpers.
- Compare the identity and rational reference portraits, isolated bands, critical points, discontinuities, crowded levels, polar seams and strip joins. Measure native and Typst costs separately before choosing final quality settings.

## Capabilities

### New Capabilities

None. Enhanced and ordinary portraits share the same rendering contract.

### Modified Capabilities

- `phase-portraits` — separate [numerical and image coordinates](specs/phase-portraits/spec.md), define colour, selection, visibility, quality and independent regions.
- `cli-rendering` — extend [single-plot rendering](specs/cli-rendering/spec.md) with contour options and preserve safe PNG replacement and thread limits.
- `typst-plugin` — update the [ordinary pixel example and configurable RGB8 interface](specs/typst-plugin/spec.md) while preserving numerical CBOR results.

## Impact

The [design](design.md) covers the three crates, existing callers, fixture migration, dependency choices and review examples. The [implementation checklist](tasks.md) maps work and evidence to TASK-009. The maintainer approved the renderer and existing interfaces. Current specs remain in force until archive.

| Decision for review | Recommendation |
| --- | --- |
| Existing callers | Keep signatures and document the two pixel changes above. Regenerate affected fixtures from independent calculations. |
| Shared settings | Resolve matching defaults at the CLI and Typst boundaries. Use an ordered list of selections. Keep advanced combinations in Rust and Typst while native JSON input is deferred. |
| Rendering | Start with bounded refinement, suppress unresolved strokes, retain sampled shading and revisit quality, fading and jump handling with actual renders. |
| Dependencies | Retain the existing dependencies and feature flags across all targets. |
| Delivery boundary | Deliver reproducible standalone PNG and Typst examples here. Coordinate companion files with [TASK-010](../add-cli-project-build/proposal.md) and DRAFT-001 once their file and import contracts are agreed. |

TASK-010 owns project files and bulk builds. This change leaves package publication, Lilaq layout, labels, legends, precomputed matrices, automatic level selection, region fills, alternative colourings and symbolic singularity detection for separate work.
