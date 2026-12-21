# Spec Delta

## MODIFIED Requirements

### Requirement: Grid coordinates

For numerical grids Phase SHALL sample evenly across each axis, including
both endpoints when there are at least two samples and using the lower
bound for a single sample. Columns increase in real coordinate or radius.
Numerical rows increase in imaginary coordinate or polar angle in radians.

#### Scenario: Cartesian grid with a single column

- **WHEN** Phase evaluates `z` over real bounds `[2, 4]` and imaginary bounds `[-1, 1]` at 1 × 3
- **THEN** the numerical rows contain `2 - i`, `2` and `2 + i` in that order

#### Scenario: Polar coordinates

- **WHEN** Phase evaluates `z` over radii `[1, 2]` and angles `[0, π/2]` at 2 × 2
- **THEN** the numerical rows approximate `[1, 2]` followed by `[i, 2i]`

### Requirement: RGB8 image order and colour

Phase SHALL return RGB8 in row-major order from the highest imaginary
coordinate or polar angle downwards, with increasing real coordinate or
radius. Finite nonzero samples start at full saturation and value with
hue given by the output argument. Phase SHALL classify exceptional samples
before styling, weight floating-point colours by sampled area within each
pixel and round each channel to eight bits once. Geometry probes SHALL
contribute no extra colour weight.

#### Scenario: Imaginary axis

- **WHEN** the sampled values of `z` from bottom to top are `-i` and `i` in an ordinary portrait
- **THEN** the top pixel is `[128, 255, 0]` and the bottom pixel is `[128, 0, 255]`

#### Scenario: Undefined argument

- **WHEN** a sample contains a NaN component and neither component is infinite
- **THEN** its colour is neutral grey, `[128, 128, 128]`, including in an enhanced portrait

#### Scenario: Signed zero and infinity

- **WHEN** both components are zero with any signs
- **THEN** the sample is black, `[0, 0, 0]`
- **AND** an infinite component of either sign makes a sample white, `[255, 255, 255]`, even alongside NaN

#### Scenario: Exceptional subpixel

- **WHEN** one of four equally weighted samples is zero and the other three have final colour white
- **THEN** the pixel is `[191, 191, 191]`

### Requirement: Independent row regions

For ordinary and enhanced portraits on the same target, the renderer
SHALL produce the same RGB8 bytes for a full-width range of image rows
as for the corresponding slice of a full portrait, independent of
partitioning, worker count and order. An invalid range or buffer length
SHALL leave the destination unchanged.

#### Scenario: Regions rendered out of order

- **WHEN** a caller renders the bottom rows before the top rows and assembles them in image order
- **THEN** the assembled bytes equal the single full render

#### Scenario: Insufficient space

- **WHEN** a caller provides 12 bytes for two rows of four pixels each
- **THEN** the renderer reports a buffer length error and leaves all 12 bytes untouched

#### Scenario: Stroke across a row boundary

- **WHEN** a caller renders `z` at 600 × 144 on `[1, 2] × [-1, 1]` with a 0° stroke in ranges `0..72` and `72..144`
- **THEN** the shared edge between rows 71 and 72 has the same coverage as in a full render
- **AND** each range returns only its requested rows

## ADDED Requirements

### Requirement: Bounded row storage

Working storage for a fixed width, resolved stroke width, quality and
worker count SHALL be bounded independently of image height, excluding
the requested output. Rendering a valid region SHALL require only its
own output size to be representable.

#### Scenario: One row of a very tall image

- **WHEN** a caller requests the last row of a one-column ordinary image with the maximum representable row count
- **THEN** the renderer returns three bytes even if the full output size would overflow

### Requirement: Portrait pixel coordinates

Ordinary and enhanced images SHALL partition each axis into equal cells
whose outer edges are the domain bounds. The centre of ascending cell `i`
has fraction `(i + 0.5) / N` of the axis span. Each colour sample SHALL
lie inside its cell. A single sample per pixel SHALL use its centre.

#### Scenario: Midpoints on both axes

- **WHEN** an ordinary portrait uses `[-2, 2] × [2, 4]` at 5 × 1
- **THEN** the five real coordinates are approximately `-1.6, -0.8, 0, 0.8, 1.6` and the imaginary coordinate is 3

#### Scenario: Polar portrait

- **WHEN** an ordinary portrait uses radii `[1, 2]` and angles `[0, π/2]` at 1 × 2
- **THEN** the two centres have radius 1.5 and angles `3π/8` and `π/8` in image order

### Requirement: Opt-in enhancement

Phase SHALL accept an ordered union of phase and modulus selections on
the complex output of the function. Each family can appear alone or
repeatedly. An omitted selector in a requested family SHALL use that
family's defaults. An explicit empty list contributes no levels. With
no selected levels the renderer SHALL produce the ordinary portrait.

#### Scenario: Ordinary and combined presets

- **WHEN** the caller omits contours or requests only explicit empty lists
- **THEN** the bytes match an ordinary call
- **AND** selecting both default families requests 12 phases from 0° and modulus powers of `exp(π/6)` about 1 with equal emphasis

#### Scenario: Output levels under a change of view

- **WHEN** the caller requests modulus 4 and phase 0° for `z²` and zooms the domain
- **THEN** the candidates remain the circle of radius 2 and the two real rays away from zero
- **AND** a level with no visible points produces no stroke or warning

### Requirement: Phase selection

Phase SHALL support a positive integral count `n` with optional offset
(default 12 and zero), or explicit finite angles. Regular members are
`offset + 2πk/n` for `0 ≤ k < n`. Equivalent angles denote a single level.
Inclusive bounds filter existing levels in the direction of increasing
phase, wrapping as necessary. Equal endpoints select only a matching
level. An unreduced span of at least one turn in magnitude selects all
members once.

#### Scenario: Wrapped and complete intervals

- **WHEN** the default phase family is bounded from 300° to 60°
- **THEN** only 300°, 330°, 0°, 30° and 60° remain
- **AND** bounds from 30° to 390°, 0° to 450° or 0° to 720° each retain all 12 once

#### Scenario: Point interval and repeated directions

- **WHEN** both bounds are 15° on the default phase family
- **THEN** the selection is empty
- **AND** explicit angles `[-10°, 350°, 710°]` in an unbounded selection produce one direction

### Requirement: Modulus selection

Phase SHALL support explicit positive finite moduli, geometric levels
`reference × ratio^k` for integer `k` (positive reference, ratio greater
than one), and positive integral multiples of a positive arithmetic step.
The default geometric reference is 1 and ratio is `exp(π/6)`. Inclusive
bounds SHALL filter levels without inserting endpoints or moving the
reference.

#### Scenario: Bounded powers

- **WHEN** the ratio is 2 and the bounds are `[0.25, 4]`
- **THEN** the levels are `0.25, 0.5, 1, 2, 4`
- **AND** raising the lower bound to 0.3 removes only 0.25

#### Scenario: Arithmetic progression

- **WHEN** the step is 2 and the bounds are `[1, 7]`
- **THEN** the levels are `2, 4, 6`

### Requirement: Invalid selections

Phase SHALL reject the whole request for conflicting selectors, invalid
counts, non-finite numbers, invalid spacing, nonpositive modulus values
or reversed modulus bounds. Errors SHALL identify the conflicting
fields or the offending field and value. Bounds and styles SHALL be
validated even when the selection would be empty.

#### Scenario: Conflicting selectors

- **WHEN** a single phase selection specifies both count 12 and an explicit list
- **THEN** the error names count and levels and explains how to use separate selections

#### Scenario: Invalid member of a union

- **WHEN** a valid phase selection is followed by modulus levels `[1, 0, 2]`
- **THEN** the request fails identifying the zero in the second selection

### Requirement: Directional shading

Each selection SHALL support strokes and shading independently, both on
by default. A band darkens at its level and brightens towards increasing
output phase or modulus. Use linear progress in forward angle, log modulus
for geometric spacing and modulus for arithmetic spacing. Explicit levels
default to 30° or geometric ratio `exp(π/6)`. Each band ends at its nominal
end or the next distinct selected level in the family, whichever comes first.

#### Scenario: Wrapped isolated and compressed bands

- **WHEN** 350° is the only selected phase with a 30° band
- **THEN** shading crosses 0° smoothly and ends at 20° without a stroke there
- **AND** adding 10° compresses the first gradient to 20° of arc and the second band ends at 40°

#### Scenario: Filtered family spacing

- **WHEN** a phase family of count 4 is bounded to 0° alone
- **THEN** the nominal band still spans `2π/4` and ends at 90°
- **AND** filtering modulus families likewise preserves the nominal end `c × ratio` or `c + step` for a selected level `c`

#### Scenario: Isolated unit contour

- **WHEN** only modulus 1 is selected at the default ratio with strokes off
- **THEN** the shading extends outwards from radius 1 to `exp(π/6)` for `z` and inwards to `exp(-π/6)` for `1/conj(z)`
- **AND** the end of the band creates no new level

#### Scenario: Nearby and distant levels

- **WHEN** explicit moduli 1 and 1.2 use the default geometric band
- **THEN** the first ramp is halfway at `√1.2` and completes just before 1.2
- **AND** substituting 2 for 1.2 leaves an unshaded gap from `exp(π/6)` to 2

#### Scenario: Final band and linear progress

- **WHEN** the last selected power of two is 4
- **THEN** its geometric ramp continues to 8 without a stroke at 8
- **AND** for an explicit band from 1 to 4, half progress is at 2 for ratio 4 and at 2.5 for arithmetic step 3

### Requirement: Styles and crossings

Style `priority` SHALL be a signed integer defaulting to 0. Phase SHALL
resolve a shared level once by higher priority then later declaration.
At each sample, only distinct strokes with positive effective alpha
SHALL compete by higher priority, then greater coverage, then later
declaration. Apply the winner once. Phase and modulus brightness factors
multiply. Crossings SHALL retain all resolved branches. A region constant
on a level SHALL have no interior stroke.

#### Scenario: A guide below the default

- **WHEN** a 15° phase ray at priority −1 crosses the unit ring with omitted priority and both strokes have positive effective alpha
- **THEN** the ring wins the overlap in either declaration order
- **AND** explicitly setting the ring's priority to 0 gives the same result

#### Scenario: Shared levels

- **WHEN** red modulus levels 1 and 2 precede blue levels 2 and 4 at equal priority
- **THEN** 1 is red and 2 and 4 are blue
- **AND** giving the red style higher priority makes 2 red in either order

#### Scenario: Restyling a generated level

- **WHEN** a higher-priority style selects modulus 1 within the powers of two without specifying a band override
- **THEN** the unit level uses that style once and its geometric band still extends to 2

#### Scenario: Crossing strokes

- **WHEN** a phase ray and a modulus ring both have positive effective alpha at a sample
- **THEN** the higher priority wins even if its coverage is smaller
- **AND** at equal priority the greater coverage wins, with later declaration deciding equal coverage

#### Scenario: Completely transparent stroke at a crossing

- **WHEN** a higher-priority ring has zero opacity or has faded completely at a sample on a visible guide ray
- **THEN** the guide stroke contributes at that sample
- **AND** any positive product of coverage, visibility and opacity keeps the ring eligible before RGB8 rounding

#### Scenario: No stroke contributes

- **WHEN** every stroke has zero effective alpha at a sample
- **THEN** the sample retains its phase colour and any applicable band shading

#### Scenario: Saddle and plateau

- **WHEN** the 180° contour of `(z − 1)/(z² + z + 1)` is resolved around `1 − √3`
- **THEN** two branches cross at a single stroke opacity
- **AND** the constant function `-1` produces no interior stroke for the same selection

### Requirement: Scale and crowding

At fixed aspect ratio, doubling both image dimensions SHALL double the
default stroke width and the local spacing thresholds in pixels. Zoom
alone SHALL preserve width in pixels. Phase SHALL measure crowding
between distinct levels of the same family across all selections,
regardless of their style. Fading SHALL leave priority, level selection
and antialiasing intact.

#### Scenario: Adjacent levels with different styles

- **WHEN** two nearby rings have separate styles and only one enables fading
- **THEN** the ring with fading enabled counts the other ring as a neighbour
- **AND** the other ring retains its configured contrast

### Requirement: Contour style fading

Phase SHALL control fading solely through the `fade` boolean on each
contour style. It defaults to false. When true, the stroke and directional
shading gradually lose contrast as levels crowd together. When several
selections share a level, the winning style SHALL determine its fading.

#### Scenario: Default contrast

- **WHEN** a caller requests both default contour selections
- **THEN** the result matches setting `fade: false` on both styles with strokes and directional shading enabled

#### Scenario: A shared unit level

- **WHEN** a geometric selection enables fading and a higher-priority unit level omits `fade`
- **THEN** the unit ring retains its contrast while crowded neighbouring rings and their shading fade

#### Scenario: Reusing a style across families

- **WHEN** crowded rays and a single modulus ring use the same style with `fade: true`
- **THEN** the rays fade and the ring keeps its contrast because it has no modulus neighbour

#### Scenario: Independent style controls

- **WHEN** a caller increases only the priority of a crowded ring whose style has `fade: true`
- **THEN** the ring still fades with its neighbours and keeps the same configured width, colour and opacity
- **AND** setting only `fade: false` on another ring preserves contrast without giving it precedence

### Requirement: Bounded contour detection

Phase SHALL bound refinement per cell, exclude exceptional samples from
contour interpolation, and suppress a suspected crossing that remains
unresolved at the limit. Shading SHALL still come from actual colour
samples. Sampling does not guarantee detection of every small feature,
zero or pole.

#### Scenario: Discontinuity and steep continuous change

- **WHEN** a function jumps from 0.5 to 2 without attaining 1 and the probes show a persistent jump
- **THEN** there is no invented unit stroke and sampled shading is retained
- **AND** a verified continuous crossing of 1 in the same range has a stroke

#### Scenario: Phase cut and opposite direction

- **WHEN** neighbouring nonzero outputs follow the short arc from 179° to −179°
- **THEN** the 180° level can cross that arc and the 0° level does not

### Requirement: Polar boundary continuity

On a radius–angle image Phase SHALL wrap angular neighbours only for
a positive whole number of turns. Radial edges SHALL remain independent.
Strokes SHALL use distances in the displayed image and distinguish the
output phase from the input angle.

#### Scenario: Complete and partial turns

- **WHEN** the angular extent is 360°, 450° or 720°
- **THEN** the first and last rows are neighbours for 360° and 720° only

#### Scenario: Split seam stroke

- **WHEN** a 0° stroke on `z` over radii `[1, 2]` is centred on the seam of a 360-row, one-turn view
- **THEN** its coverage is split across both edges and matches the interior stroke after a 180-row circular shift of the view

#### Scenario: Positive output at the seam

- **WHEN** `z − 1` is rendered over radii `[0, 2]` and angles `[0, 2π]` with a 0° output contour
- **THEN** the seam carries that contour only for radii greater than 1
