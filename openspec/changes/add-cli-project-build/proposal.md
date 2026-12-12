# Proposal

**Discussion draft · [TASK-010](<../../../backlog/tasks/task-010 - Build-multiple-CLI-plots-from-a-project-configuration.md>)**

## Why

Building a collection of Phase plots currently requires separate CLI invocations and repeated arguments. A project configuration would keep all plot details together and let users build the collection in one invocation.

## What Changes

- Add a CLI project build entry point that reads a configuration file and renders its declared plots.
- Allow each plot to describe its expression, parameter, dimensions, sampling domain and destination, with rendering controls as appropriate.
- Apply the same validation rules to each plot as `phase-cli render` and preserve single-plot rendering behaviour.
- Reject any destination that refers to the project file, even with overwrite permission. Protect other existing files until replacement is authorised and the new PNG is complete.

The [design](design.md) separates decisions for the first build from optional features. The format (such as TOML or YAML), invocation, schema, batch behaviour and who can authorise overwrites remain open for discussion.

## Capabilities

### New Capabilities

- `cli-project-builds`: Describe and build a collection of plots from a project file.

### Modified Capabilities

None. The existing `cli-rendering` requirements remain in force.

## Impact

The change affects `crates/cli/src/main.rs`, `crates/cli/src/render.rs`, CLI configuration handling, integration tests and README examples. The native CLI would parse the file and coordinate plots using the existing `phase-core` renderer. A parser dependency may be needed after format selection and requires approval before introduction.

No changes to WASM exports, Typst interfaces or rendering mathematics are proposed. Watch mode, incremental builds, templates, parameter sweeps, remote execution and new output formats are outside this initial proposal.
