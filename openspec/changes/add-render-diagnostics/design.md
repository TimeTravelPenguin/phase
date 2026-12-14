# Design

## Context

The CLI compiles the evaluator. Only the native streamer knows the actual
worker budget after applying the CPU, strip and Symbolica limits.

## Goals and exclusions

Explain these two decisions once per render. Preserve the rendering API,
normal output and existing errors. Keep phase-wasm unchanged.

## Decisions

- Let the CLI install a stderr subscriber for Phase targets when verbosity
  flags or `PHASE_LOG=debug` are present, before Symbolica can install a default subscriber.
  Record the evaluator kind and dimensions in the CLI. Emit worker counts
  at the decision in the native streamer. Never trace arguments or errors
  wholesale, or emit events in pixel or strip loops.
- Direct stderr printing in phase-core would impose output on library users.
  The [tracing](https://docs.rs/crate/tracing/0.1.44) facade lets the caller
  decide how to handle structured fields. Keep
  [tracing-subscriber](https://docs.rs/crate/tracing-subscriber/0.3.23)
  in phase-cli. Both MIT crates are maintained by the Tokio project and
  already resolved through Symbolica with formatting and filtering support.
  Reuse those versions and features, including tracing-core and the existing
  filter dependencies. A second logging backend would duplicate that work.
- In phase-cli, flatten [clap-verbosity-flag](https://docs.rs/crate/clap-verbosity-flag/3.0.4)
  with its tracing feature. It reuses Clap and tracing-core and handles
  repeat counts and conflicts. Its MIT or Apache-2.0 licence matches the
  existing dependency choices. Start at info so one `-v` reaches debug.
  Only consult the environment when neither flag is present. Keep Clap's
  derive support and enable wrapped help via terminal_size in the CLI.

## Risks and checks

- Check quiet and debug renders side by side, including identical pixels,
  redacted failures and automatic thread selection.
- Limit the direct core dependency to native targets. Compare release
  plugin dependency features, bytes and all three Typst exports with the
  baseline. Existing transitive dependencies alone do not guarantee equal
  binary size.
