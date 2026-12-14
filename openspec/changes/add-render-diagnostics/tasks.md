# Tasks

## 1. TASK-014 · Native render diagnostics

- [x] 1.1 Add CLI tests for opt-in fields, unchanged normal output, identical pixels and redaction. Confirm the diagnostics test fails on the existing CLI.
- [x] 1.2 Wire native tracing and the CLI subscriber, document the switch and run the CLI tests.
- [x] 1.3 Run workspace tests, compare the release plugin and its dependencies to the baseline, exercise all three Typst exports and validate the change strictly.

## 2. TASK-015 · CLI verbosity

- [x] 2.1 Exercise short, long and repeated flags and quiet overrides in CLI tests. Confirm the existing CLI rejects the flags.
- [x] 2.2 Connect the verbosity level to the Phase subscriber, document usage, and check help, errors and output equivalence.
- [x] 2.3 Run workspace tests, compare the WASM dependency tree and validate the change strictly.
