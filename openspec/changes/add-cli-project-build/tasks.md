# Tasks

This checklist is provisional. Review the first build in section 1 before implementation. Optional features in [the design](design.md) can remain open.

## 1. TASK-010 — Review the first build

- [ ] 1.1 Review the decisions for the first build in design.md with the maintainer. Record the chosen invocation, format, schema, defaults, path rules, collision handling, failure behaviour and execution policy. Confirm any new dependencies have approval before adding them.
- [ ] 1.2 Decide who can authorise overwrites and how far permission extends. Add a spec scenario for an existing PNG when only the project requests replacement. Verify that the chosen policy always protects the input project.
- [ ] 1.3 Add a concrete two-plot configuration and command to the spec, with expected outputs and failure cases. Align this checklist with the agreed scope and pass strict OpenSpec validation.

## 2. TASK-010 — Implement the reviewed project build

- [ ] 2.1 Parse and document the reviewed schema in the native CLI. Verify the documented project parses and malformed and unreadable files produce useful errors.
- [ ] 2.2 Validate each plot against the same rules as `render`. Test mixed coordinates, incomplete or invalid bounds and out-of-range dimensions. If thread limits are configurable, test rejection of zero. Verify each invalid plot leaves its output untouched.
- [ ] 2.3 Resolve destinations and protect the input project. Test direct, equivalent relative and linked paths with overwrite permission. Check the exit status, diagnostic and original project bytes.
- [ ] 2.4 Apply the agreed overwrite and duplicate destination rules. Test refused, successful and failed replacements, including a request from the project alone. Document exactly what grants permission.
- [ ] 2.5 Connect the CLI entry point to the existing renderer. Compare decoded Cartesian and polar plots with equivalent single renders and run the documented two-plot example. Verify failures and remaining outputs follow the agreed execution policy.

## 3. TASK-010 — Verify the complete feature

- [ ] 3.1 Run `cargo nextest run --workspace --locked` and verify project builds and existing single-plot behaviour pass. Record evidence against each Backlog acceptance criterion.
- [ ] 3.2 Confirm project parsing and filesystem dependencies remain CLI-only. If shared or plugin code changed, run `cargo build-wasm --locked` and exercise affected exports in Typst, recording results or blockers.
- [ ] 3.3 Run strict OpenSpec validation and `backlog doctor`, and verify task references still resolve before requesting final review.
