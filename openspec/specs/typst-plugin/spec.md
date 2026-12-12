# Typst plugin

## Purpose

Define the inputs and output representations of the three WebAssembly
exports used by Typst callers.

For `eval_points`, convert coordinates with `points.map(pair => pair.map(float))`
before CBOR encoding in Typst, as in `benchmarks/compare.typ`. The current
decoder rejects integer coordinates in point arrays.

## Requirements

### Requirement: Numerical grid evaluation

`eval` SHALL accept four separately CBOR-encoded arguments containing the
expression string, parameter name, domain and `[width, height]`. The domain
uses `real` and `imag` or `radius` and `angle` bounds. The result SHALL be a
CBOR array of numerical rows containing complex values with `re` and `im` fields.

#### Scenario: Cartesian corners

- **WHEN** a caller evaluates `z` with real bounds `[-1, 2]`, imaginary bounds `[-2, 1]` and resolution `[2, 2]`
- **THEN** the first value decodes to `{"re": -1, "im": -2}` and the last to `{"re": 2, "im": 1}`

### Requirement: Explicit point evaluation

`eval_points` SHALL accept the CBOR-encoded expression and parameter followed
by a CBOR array of floating-point `[real, imaginary]` pairs. It SHALL return
a flat CBOR array of complex values in input order, including repeated points.

#### Scenario: Repeated points in a conditional expression

- **WHEN** a caller evaluates `if(z, 1, -1)` at `[[0.0, 0.0], [0.0, 1.0], [0.0, 0.0]]`
- **THEN** the real components are `[-1, 1, -1]` and all imaginary components are zero

### Requirement: Raw portrait bytes

`phase_rgb` SHALL accept the same four inputs as `eval` and return exactly
`width × height × 3` raw RGB8 bytes in the image order defined by the shared
phase portrait rules.

#### Scenario: Polar portrait in Typst

- **WHEN** a caller renders `z` over radii `[1, 2]` and angles `[0, π/2]` at `[1, 2]`
- **THEN** the returned bytes are `[128, 255, 0, 255, 0, 0]`, ready for Typst's RGB8 image decoder

#### Scenario: Zero width

- **WHEN** the caller requests resolution `[0, 1]`
- **THEN** the plugin returns an invalid resolution error
