# Spec Delta

## MODIFIED Requirements

### Requirement: Lossless PNG output

The CLI SHALL write an eight-bit RGB PNG whose decoded pixels match the
shared phase portrait for the requested grid, expression and resolved
portrait settings. The rendering thread count SHALL respect the requested
limit, available parallelism and Symbolica's licence limit.

#### Scenario: Restricted rendering

- **WHEN** a user in restricted mode renders `z` at 257 × 347 with `--real -1 1 --imag -2 2 --threads 4`
- **THEN** the CLI reports one rendering thread and writes a 257 × 347 RGB8 PNG
- **AND** the top centre pixel is `[128, 255, 0]` and the bottom centre pixel is `[128, 0, 255]`

#### Scenario: Ordinary polar centres

- **WHEN** a user renders `z` at 3 × 3 with `--radius 1 2 --angle -1.5707963267948966 1.5707963267948966`
- **THEN** the three rows are yellow, red and magenta in that order

#### Scenario: Enhanced rendering

- **WHEN** a user renders `z` with `--phase-count 12 --modulus-ratio 2`
- **THEN** the decoded PNG matches the shared renderer with both requested families
- **AND** varying the permitted thread count leaves the pixels unchanged

## ADDED Requirements

### Requirement: Single-plot selections

`phase-cli render` SHALL default to an ordinary portrait. `--enhanced`
selects both default families. Individual flags SHALL allow a phase
count or repeated phase levels and a modulus ratio, step or repeated
modulus levels. Phase offsets and bounds and modulus references and
bounds SHALL filter or position the appropriate family. Phase values
accept `deg` and `rad` suffixes and bare radians. `--angle` retains its
polar input meaning.

#### Scenario: One family at a time

- **WHEN** a caller adds only `--modulus-level 1` to an ordinary render
- **THEN** the result has the unit contour and its directional band with no phase contours

#### Scenario: Offsets and bounds

- **WHEN** a user supplies `--phase-count 4 --phase-offset 45deg --phase-bounds 0deg 450deg`
- **THEN** 45°, 135°, 225° and 315° appear once
- **AND** `0.7853981633974483rad` and `0.7853981633974483` give the same offset without changing the sampling domain

#### Scenario: Negative direction

- **WHEN** a user renders with `--phase-level=-10deg`
- **THEN** the same ray is selected as with `--phase-level 350deg`

### Requirement: Reproducible quality

`--enhanced` SHALL accept `--quality` and
exclude family flags. CLI and Typst defaults SHALL match.

#### Scenario: Explicit preview

- **WHEN** a user requests `--enhanced --quality preview`
- **THEN** the renderer uses a lower sampling budget with the same two default families

### Requirement: Portrait option failures

The CLI SHALL reject malformed options, unknown flags and conflicting
selections with an actionable diagnostic.
Failure SHALL leave an existing destination intact even with `--force`
and SHALL leave no new destination behind.

#### Scenario: Conflicting selectors

- **WHEN** a user supplies `--phase-count 12 --phase-level 15deg`
- **THEN** the command fails naming both selectors and describing how to supply separate selections

#### Scenario: Invalid option with overwrite permission

- **WHEN** a caller supplies `--force --modulus-ratio 1` for an existing destination
- **THEN** the command fails identifying the ratio and preserves the original bytes

#### Scenario: Conflicting sources

- **WHEN** a caller supplies `--modulus-step 2` together with `--enhanced`
- **THEN** the command rejects the combination before producing any output file
