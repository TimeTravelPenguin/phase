# Proposal

## Why

When a request for four threads runs on one, the current summary leaves the
user guessing whether CPUs, image size or Symbolica limited the work.

## What Changes

[TASK-014](<../../../backlog/tasks/task-014 - Explain-native-render-decisions-on-request.md>)
adds opt-in render diagnostics on stderr via `PHASE_LOG=debug`. Show the
chosen evaluator and worker limits without echoing expressions or keys.
[TASK-015](<../../../backlog/tasks/task-015 - Control-render-diagnostics-with-verbosity-flags.md>)
adds global verbosity flags so a single invocation can override the environment.

## Capabilities

### Modified Capabilities

- `cli-rendering` gains optional diagnostics for a native render.

## Impact

Use tracing in the CLI and the native part of phase-core. Keep the default
output, licence handling, pixel calculations, public APIs and Typst exports
unchanged. TASK-013 covers host tests independently.
