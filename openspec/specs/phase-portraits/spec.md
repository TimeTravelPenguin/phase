# Phase portraits

## Purpose

Define the sampling and colour rules shared by numerical evaluation, native
rendering and the Typst plugin.

## Requirements

### Requirement: Grid coordinates

Phase SHALL sample evenly across each axis, including both endpoints when
there are at least two samples and using the lower bound for a single sample.
Columns increase in real coordinate or radius. Numerical rows increase in
imaginary coordinate or polar angle in radians.

#### Scenario: Cartesian grid with a single column

- **WHEN** Phase evaluates `z` over real bounds `[2, 4]` and imaginary bounds `[-1, 1]` at 1 × 3
- **THEN** the numerical rows contain `2 - i`, `2` and `2 + i` in that order

#### Scenario: Polar coordinates

- **WHEN** Phase evaluates `z` over radii `[1, 2]` and angles `[0, π/2]` at 2 × 2
- **THEN** the numerical rows approximate `[1, 2]` followed by `[i, 2i]`

### Requirement: Valid sampling domain

Phase SHALL require positive grid dimensions, finite strictly increasing
bounds with a finite span, and nonnegative polar radii.

#### Scenario: Invalid sampling request

- **WHEN** a request specifies zero columns, equal axis endpoints or a negative minimum radius
- **THEN** Phase returns an error before rendering the grid

### Requirement: RGB8 image order and colour

Phase SHALL map the argument of each result to a fully saturated, full-value
HSV colour and round its RGB channels to eight bits. Image rows SHALL reverse
the numerical row order while retaining the column order.

#### Scenario: Imaginary axis

- **WHEN** the sampled values of `z` from bottom to top are `-i` and `i`
- **THEN** the top pixel is `[128, 255, 0]` and the bottom pixel is `[128, 0, 255]`

#### Scenario: Undefined argument

- **WHEN** the computed argument is NaN
- **THEN** the pixel is red, `[255, 0, 0]`

### Requirement: Independent row regions

The renderer SHALL produce the same RGB8 bytes for a full-width range of
image rows as for the corresponding slice of a full portrait. An invalid
range or buffer length SHALL leave the destination unchanged.

#### Scenario: Regions rendered out of order

- **WHEN** a caller renders the bottom rows before the top rows and assembles them in image order
- **THEN** the assembled bytes equal the single full render

#### Scenario: Insufficient space

- **WHEN** a caller provides 12 bytes for two rows of four pixels each
- **THEN** the renderer reports a buffer length error and leaves all 12 bytes untouched
