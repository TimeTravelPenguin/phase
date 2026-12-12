# CLI rendering

## Purpose

Specify how `phase-cli render` selects a sampling grid and safely writes a
phase portrait to a local PNG file.

## Requirements

### Requirement: Render arguments and defaults

The CLI SHALL default to parameter `z`, width 600 and height equal to the width.
Cartesian axes default to `[-1.5, 1.5]`. Either `--radius` or `--angle` selects
polar sampling, with defaults of `[0, 1.5]` and `[-π, π]` respectively. The CLI
SHALL reject mixed Cartesian and polar options.

#### Scenario: Square polar portrait

- **WHEN** a user renders `w` with `--parameter w --width 3 --radius 1 2` and no height or angle
- **THEN** the portrait has three columns and three rows, with angles from `-π` to `π`

#### Scenario: Conflicting coordinates

- **WHEN** a user supplies both `--imag` and `--angle`
- **THEN** the command fails without creating the requested output

### Requirement: Lossless PNG output

The CLI SHALL write an eight-bit RGB PNG whose decoded pixels match the
shared phase portrait for the requested grid and expression. The rendering
thread count SHALL respect the requested limit, available parallelism and
Symbolica's licence limit.

#### Scenario: Restricted rendering

- **WHEN** a user in restricted mode renders `z` at 257 × 347 with `--real -1 1 --imag -2 2 --threads 4`
- **THEN** the CLI reports one rendering thread and writes a 257 × 347 RGB8 PNG
- **AND** the top centre pixel is `[128, 255, 0]` and the bottom centre pixel is `[128, 0, 255]`

### Requirement: Protect existing files

The CLI SHALL replace an existing destination only when the caller passes
`--force` and the new PNG has been written successfully.

#### Scenario: Existing file without permission to overwrite

- **WHEN** the destination exists and the caller omits `--force`
- **THEN** the command fails and preserves the original bytes

#### Scenario: Failed replacement

- **WHEN** the destination exists and the caller renders the malformed expression `z + (` with `--force`
- **THEN** the command fails and preserves the original bytes
