# Design

## Context

This discussion draft accompanies the [project build proposal](proposal.md) for TASK-010. Today `phase-cli render` accepts one plot. In `crates/cli/src/render.rs`, clap checks the command line before the renderer selects a grid, evaluates the expression and writes a PNG. The CLI configures the Symbolica licence before dispatch.

## Goals / Non-Goals

Keep project parsing, validation and file handling in `phase-cli`. Reuse the existing rendering path for each plot. Keep licence keys in the existing CLI and environment settings.

The proposal requires no changes to the shared renderer or WASM API.

## Decisions

### Validate each plot like a single render

Reading a file bypasses clap. Calling `Render::domain` directly with both `imag` and `angle` would select polar sampling and silently ignore `imag`. An axis with only one bound could also fall back to its default range.

Validate the effective settings for each plot before rendering it. Share checks between both input paths where practical. Enforce the same coordinate conflicts, two finite increasing bounds per supplied axis, nonnegative radii, dimensions from 1 through 2,147,483,647 and positive thread limits where supplied. Compare rejection cases with `crates/cli/tests/render.rs`. An invalid plot must leave its destination untouched.

### Protect the project file

Resolve each output using the chosen path rules. Reject it if it refers to the input project, even when replacement is authorised. Compare file identity for existing paths so that alternate spellings and links cannot bypass the check. Report the plot and conflicting path. This rule applies independently of how the build handles other plots.

### Decisions for the first build

Record the agreed user behaviour in the spec before implementation. Keep parser selection and dependency rationale in the design.

| Topic | Questions for review |
| --- | --- |
| Invocation and format | Should a user select the project with a command such as `build <file>` or an option on `render`? Which format (TOML, YAML or another) and parser should the first version support? |
| Plot descriptions | Should the file use a list or named entries? Which fields are required, which defaults apply and what happens with unknown fields or an empty collection? |
| Paths and conflicts | Are relative paths based on the project directory or working directory? What happens with missing directories and duplicate destinations? |
| Overwrite authority | Can the project file alone authorise replacement of an existing PNG? Does permission apply to one plot or the whole invocation? |
| Failures | Should the CLI check the whole project before writing or validate each plot in turn? Do later plots run after a failure? Which successful outputs remain? |
| Execution | Should plots run sequentially or concurrently? How does the build respect available CPUs, requested limits and the Symbolica licence? |

For overwrite review, take a shared project that requests replacement of an existing `portrait.png`. The caller runs it without a command-line overwrite flag. Requiring the caller to opt in, as `render --force` does, protects local files when someone shares a project. Allowing the file to grant permission would make repeated builds convenient but could replace files on the first run. Record the chosen outcome for this case. Neither option permits replacing the project itself.

### Optional features

Additional file formats, automatic project discovery, shared defaults and CLI overrides, schema versioning, automatic directory creation, configurable scheduling and progress summaries can wait. Their design only needs review if included in the first build.

## Risks / Trade-offs

- Preserve the existing temporary-file write and final rename so a failed render leaves the original file intact.
- Concurrent plots can multiply thread and memory use. Account for workers across the build if plots run concurrently.
- Compare decoded pixels with equivalent single renders to catch differences between the two input paths.
- Justify any new parser dependency and obtain approval before adding it to the native CLI. Keep it out of `phase-core` and `phase-wasm`.

## Migration Plan

Keep existing `render` calls working and document the selected format with a two-plot example. See [the checklist](tasks.md) for verification.
