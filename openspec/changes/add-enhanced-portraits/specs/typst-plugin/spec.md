# Spec Delta

## MODIFIED Requirements

### Requirement: Raw portrait bytes

`phase_rgb` SHALL accept the same four inputs as `eval` and return exactly
`width × height × 3` raw RGB8 bytes in the image order defined by the shared
phase portrait rules. It SHALL use ordinary pixel centres while `eval`
continues to use numerical grid coordinates.

#### Scenario: Polar portrait in Typst

- **WHEN** a caller renders `z` over radii `[1, 2]` and angles `[0, π/2]` at `[1, 2]`
- **THEN** the returned bytes are `[223, 255, 0, 255, 96, 0]`, ready for Typst's RGB8 image decoder

#### Scenario: Zero width

- **WHEN** the caller requests resolution `[0, 1]`
- **THEN** the plugin returns an invalid resolution error

## ADDED Requirements

### Requirement: Configurable portrait bytes

`phase_rgb_with` SHALL accept the same four independently CBOR-encoded
inputs as `phase_rgb` plus a fifth CBOR map with `version: 1`, an ordered
`contours` array and optional `quality`. It SHALL support the shared phase
and modulus selections and styles with independent `priority` and `fade`
fields. Fading is configured only inside `style`. Numeric angles use radians.
The result SHALL contain exactly
`width × height × 3` raw RGB8 bytes in shared image order.

#### Scenario: Empty options

- **WHEN** a caller uses `{"version":1,"contours":[]}` with the same inputs as `phase_rgb`
- **THEN** both exports return identical bytes on that target

#### Scenario: Combined preset with a styled unit contour

- **WHEN** a caller supplies default phase and modulus selections plus a higher-priority unit level with `fade: false` at 640 × 640
- **THEN** Typst can decode 1,228,800 bytes directly as RGB8 with the unit level drawn once in its requested style

#### Scenario: Numerical isolation

- **WHEN** a caller renders an enhanced portrait then evaluates `z` with `eval` on `[2, 4] × [-1, 1]` at `[1, 3]`
- **THEN** numerical results remain CBOR rows containing `2 - i`, `2` and `2 + i`
- **AND** repeated floating-point input pairs passed to `eval_points` retain their order and multiplicity

### Requirement: Typst portrait arguments

Typst helpers SHALL support ordinary and enhanced portraits, reusable
selections and styles, and the combined preset. The portrait helper SHALL
expand `contours: auto` to that preset before encoding. Phase levels, offsets
and bounds SHALL accept Typst angles and preserve the interval span in
radians. Standard and preview settings SHALL resolve as in the native CLI.

#### Scenario: Ordinary portrait by default

- **WHEN** an author omits `contours` or passes `contours: ()`
- **THEN** the helper requests an ordinary portrait

#### Scenario: Combined preset shorthand

- **WHEN** an author uses `contours: auto` or `contours: default-contours()`
- **THEN** the plugin receives the same ordered array of default phase and modulus selections

#### Scenario: Reusable style

- **WHEN** an author passes `contour-style(priority: 1, fade: false)` to a phase selection and a modulus selection
- **THEN** each selection carries `priority: 1` and `fade: false` inside its `style` map
- **AND** neither setting changes the requested stroke width, colour or opacity

#### Scenario: Signed style priority

- **WHEN** an author uses `contour-style(priority: -1)` for a guide ray
- **THEN** the plugin receives the integer −1 in the style's `priority` field
- **AND** a style with omitted priority has the same precedence as `priority: 0`

#### Scenario: Opting into fading through a style

- **WHEN** an author applies `contour-style(fade: true)` to two phase selections and leaves the modulus selection unstyled
- **THEN** both phase selections carry `fade: true` in their styles and the modulus selection retains full contrast
- **AND** omitting `fade` from a style has the same effect as `fade: false`

#### Scenario: Full turn survives conversion

- **WHEN** a Typst author requests 12 phases with bounds `(0deg, 450deg)`
- **THEN** the plugin receives bounds from zero to `5π/2` radians and selects all 12 once

#### Scenario: Ambiguous units

- **WHEN** a Typst author passes the bare number `90` as a phase offset to the helper
- **THEN** the helper requests an angle such as `90deg` before calling the plugin

### Requirement: Explicit contour levels in Typst

Both contour constructors SHALL require an array whenever `levels` is
supplied. They SHALL reject a scalar before calling the plugin and
suggest a correction appropriate to the family.

#### Scenario: One explicit level

- **WHEN** an author uses `levels: (3deg,)` for phase or `levels: (3,)` for modulus
- **THEN** each selection contains exactly one level

#### Scenario: A number mistaken for a count

- **WHEN** an author passes `levels: 3` to the phase constructor
- **THEN** the error distinguishes `count: 3` from `levels: (3deg,)`

#### Scenario: Missing array

- **WHEN** an author passes `levels: 90deg` for phase or `levels: 1` for modulus
- **THEN** the error suggests `levels: (90deg,)` or `levels: (1,)` respectively

### Requirement: Invalid configurable requests

The plugin SHALL reject malformed CBOR, missing or unsupported versions,
unknown fields, invalid selections and unrepresentable image sizes
with an error identifying the cause. It SHALL return no partial pixels
and SHALL preserve the existing numerical export conventions.

#### Scenario: Unsupported version

- **WHEN** the fifth argument contains `{"version":2,"contours":[]}`
- **THEN** the plugin reports the unsupported version without returning an image

#### Scenario: Invalid style

- **WHEN** a selection supplies negative stroke width
- **THEN** the plugin reports the selection and invalid width before rendering
