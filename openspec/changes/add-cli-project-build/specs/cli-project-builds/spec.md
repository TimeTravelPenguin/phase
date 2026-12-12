# Project builds

## Purpose

Allow users to describe a collection of Phase plots in a project configuration file and build the collection through one CLI invocation.

## ADDED Requirements

### Requirement: Project plot descriptions

The CLI SHALL accept a project configuration describing multiple plots, including each plot's expression, parameter, image dimensions, sampling domain and output destination. The configuration SHALL be sufficient to determine each plot's rendering settings without separate per-plot CLI invocations.

#### Scenario: Two different plots in one project

- **WHEN** a valid project describes `z` on a 600 by 600 Cartesian grid and `z^2` on an 800 by 400 polar grid with distinct PNG destinations
- **THEN** the CLI obtains the settings for both plots from the project configuration

### Requirement: Validate each plot

The CLI SHALL apply the same validation rules as `phase-cli render` to each plot's effective rendering settings, including dimensions, coordinate systems, bounds and any supplied thread limit. It SHALL reject an invalid plot, identify it and exit unsuccessfully without creating or replacing that plot's output.

#### Scenario: Mixed coordinate systems

- **WHEN** a plot supplies both imaginary bounds `[-1, 1]` and angular bounds `[-1, 1]`
- **THEN** the build fails, identifies the conflicting plot and leaves its destination untouched

#### Scenario: Invalid dimensions

- **WHEN** a plot specifies a width of `0` or a height of `2147483648`
- **THEN** the build fails and identifies the plot and invalid dimension
- **AND** its destination remains untouched even if replacement was authorised

#### Scenario: Incomplete bounds

- **WHEN** a plot supplies only one real bound instead of a pair
- **THEN** the build fails, identifies the plot and leaves its destination untouched

### Requirement: Build a collection

The CLI SHALL provide one invocation that builds all plots declared in a valid project when rendering and output writes succeed.

#### Scenario: Successful collection build

- **WHEN** a user builds a valid project containing two renderable plots with writable, distinct destinations
- **THEN** both requested PNG files are produced using their respective plot settings
- **AND** the command exits successfully

### Requirement: Protect the input project

The CLI SHALL reject any plot whose destination refers to the input project file, including through an alternate path or file link. It SHALL report the conflicting plot and path, exit unsuccessfully and preserve the project file even when overwriting is authorised.

#### Scenario: Output names the project itself

- **WHEN** a plot targets the project file used for this build and overwriting is authorised
- **THEN** the build fails, identifies the plot and conflicting path and preserves the project's original bytes

#### Scenario: Output aliases the input

- **WHEN** the chosen output path resolves through a symbolic link to the input project file
- **THEN** the build fails and leaves both the link and the project file unchanged

### Requirement: Preserve rendering and output safety

Project builds SHALL produce the same decoded RGB8 pixels as equivalent single-plot renders. For an existing output other than the protected project file, the CLI SHALL require explicit overwrite permission and SHALL replace the file only after writing the new PNG successfully.

#### Scenario: Equivalent output

- **WHEN** a project plot and a single-plot render use identical expressions, parameters, dimensions and sampling domains
- **THEN** their decoded RGB8 pixels match

#### Scenario: Existing destination

- **WHEN** a plot targets an existing PNG and neither the caller nor the project requests replacement
- **THEN** the command exits unsuccessfully, identifies the affected plot and preserves the original bytes

#### Scenario: Failed replacement

- **WHEN** a project plot targeting an existing file fails to render with overwrite permission enabled
- **THEN** that file's original bytes are preserved

### Requirement: Report unsuccessful builds

The CLI SHALL exit unsuccessfully when the project cannot be read or parsed, or a declared plot fails to render or write. Diagnostics SHALL identify the project or affected plot sufficiently to locate the failure.

#### Scenario: Unreadable configuration

- **WHEN** the requested project file does not exist
- **THEN** the command exits unsuccessfully and identifies the requested file

#### Scenario: Plot failure

- **WHEN** a declared plot contains the malformed expression `z + (`
- **THEN** the command exits unsuccessfully and identifies the affected plot
