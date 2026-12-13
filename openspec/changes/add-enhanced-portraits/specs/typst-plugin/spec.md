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
`contours` array and optional `quality`. It SHALL support the shared
phase and modulus selections, styles, highlighting and fading, with
numeric angles in radians. The result SHALL contain exactly
`width × height × 3` raw RGB8 bytes in shared image order.

#### Scenario: Empty options

- **WHEN** a caller uses `{"version":1,"contours":[]}` with the same inputs as `phase_rgb`
- **THEN** both exports return identical bytes on that target

#### Scenario: Combined preset with highlight

- **WHEN** a caller supplies default phase and modulus selections followed by a highlighted unit level at 640 × 640
- **THEN** Typst can decode 1,228,800 bytes directly as RGB8 with the unit level emphasised once

#### Scenario: Numerical isolation

- **WHEN** a caller renders an enhanced portrait then evaluates `z` with `eval` on `[2, 4] × [-1, 1]` at `[1, 3]`
- **THEN** numerical results remain CBOR rows containing `2 - i`, `2` and `2 + i`
- **AND** repeated floating-point input pairs passed to `eval_points` retain their order and multiplicity

### Requirement: Typst portrait arguments

The Typst helpers SHALL let callers construct ordinary and enhanced
portraits, reusable contour selections and styles, and the combined
preset. They SHALL accept Typst angle values for phase levels, offsets
and bounds and preserve the interval span during conversion to radians.
The standard and preview settings SHALL resolve as in the native CLI.

#### Scenario: Full turn survives conversion

- **WHEN** a Typst author requests 12 phases with bounds `(0deg, 450deg)`
- **THEN** the plugin receives bounds from zero to `5π/2` radians and selects all 12 once

#### Scenario: Ambiguous units

- **WHEN** a Typst author passes the bare number `90` as a phase offset to the helper
- **THEN** the helper requests an angle such as `90deg` before calling the plugin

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
