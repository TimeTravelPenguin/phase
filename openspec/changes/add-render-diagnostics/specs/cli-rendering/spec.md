# Spec Delta

## ADDED Requirements

### Requirement: Opt-in render diagnostics

Verbose mode SHALL report the evaluation mode, image dimensions,
requested thread limit or automatic selection, available CPUs,
strip count and selected workers on stderr once per successful render.
Diagnostics SHALL omit licence keys, environment file contents and expression
text. They SHALL leave standard output, exit status and PNG pixels unchanged.

#### Scenario: Restricted render

- **WHEN** a restricted user renders `z` at 257 × 347 with `--threads 4` and `PHASE_LOG=debug`
- **THEN** stderr identifies batched evaluation, four requested threads, three strips and one worker
- **AND** stdout and the decoded PNG match a render with diagnostics off

#### Scenario: Normal render

- **WHEN** a user renders `z` without verbosity flags or `PHASE_LOG`
- **THEN** Phase emits no render diagnostics

#### Scenario: Invalid licence

- **WHEN** a user supplies an invalid licence key with `PHASE_LOG=debug`
- **THEN** activation fails with the usual redacted error and no PNG is written

### Requirement: Command-line verbosity

The CLI SHALL accept `-v`/`--verbose` and `-q`/`--quiet` before or after
`render`. With no flags, `PHASE_LOG=debug` SHALL enable verbose mode.
Explicit flags SHALL override `PHASE_LOG`. Quiet mode SHALL suppress
render diagnostics while preserving normal stdout and error messages.

#### Scenario: Trace a render

- **WHEN** a user runs `phase-cli -vv render z -o plot.png` successfully
- **THEN** stderr includes the usual verbose diagnostics and a trace of the final PNG write

#### Scenario: Override debug logging

- **WHEN** a user runs `phase-cli render z --quiet -o plot.png` with `PHASE_LOG=debug`
- **THEN** the render succeeds with its usual summary and no Phase diagnostics
