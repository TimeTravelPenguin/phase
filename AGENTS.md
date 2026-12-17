<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->

<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:

- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->

# Phase workflow

After the Backlog overview, check `openspec list --json` and
`openspec list --specs --json`. Search Backlog with `backlog search "<topic>" --plain`
and read the relevant tasks, changes and specs before planning. Reuse existing work.
If a read-only Git directory blocks task creation, see the setup notes in
`backlog task view TASK-001 --plain`.

## Guided discussions

Ask one question at a time. Use the heading `Question <current>/<total>`
for each question, for example `Question 2/14`. Estimate the total at the
start and revise it as the discussion develops. Keep the same number for
clarifications and illustrations. When resuming a discussion in another
chat, continue from the last recorded question.

## Pairing on code

Use this process for **every coding task in Phase**, including tests, fixes
and refactors. The maintainer wants to be able to explain, challenge and
improve each change. A plan or an earlier approval of the overall direction
does not give permission to work through the remaining steps unattended.

1. Start from the current code, tests, relevant records and
   [Inside Phase](docs/src/inside-phase/index.md). Identify the last reviewed
   step and any pending decision. Preserve the maintainer's work.
2. **Before writing code**, propose one small, independently reviewable
   change. Explain the problem, the existing behaviour, what would change
   and why. Trace a concrete example. Derive the maths where relevant and
   explain the types, ownership, invariants, edge cases and costs that matter.
3. Raise new design choices before implementing them. Compare the trade-offs,
   recommend an option and invite feedback. Look for ways to prevent invalid
   states or accidental misuse through types and module boundaries. Follow
   the guided discussion format above. Wait for agreement on this step.
4. Implement only the agreed step. Prefer an independent test or worked
   expectation first. Add Rustdoc to public and private code, including tests,
   unless the purpose is obvious. Explain what each test protects and why.
   Run the relevant checks and update the book in the same step.
5. Walk through the actual diff and book changes with file links. Explain how
   the code works, the observed results, remaining failures and what is still
   disconnected. Check understanding and **pause for review**. Answer questions,
   revise and recheck as needed. Wait for the maintainer to continue before
   starting the next step. A clarification is not approval for further edits.

## Maintain the Inside Phase walkthrough

Keep the root README short. Preserve the maintainer's introduction and
existing sections. Limit additions to basic usage, example images and
developer setup. Put detailed explanations and migration guidance in the book.

Treat [Inside Phase](docs/src/inside-phase/index.md) in the mdBook as part of
every coding task. Carry each substantive explanation, decision and correction
into the relevant chapter as the work progresses, including insights from
design discussions and review. Revisit earlier pages when the design changes.
Do this even when a discussion changes the explanation without changing code.

- Write for someone who has never seen the conversation. Teach the reasoning
  through examples, diagrams, code and tests. Incorporate feedback into a
  coherent account. Omit chat transcripts, speaker attribution, private details
  and the chronology of the discussion.
- Distinguish current behaviour, implemented but unconnected code and proposed
  designs. Remove outdated qualifications when integration is complete.
- Follow [the book maintenance guide](docs/README.md). Register new chapters
  in `docs/src/SUMMARY.md`, run `just build-docs` and check the rendered pages,
  examples, diagrams and links. Include the pages and checks in the review.
- Keep planning and progress in the existing Backlog task and contracts in
  OpenSpec. Include the walkthrough in the task's plan and verification.

## Choosing where to record work

- OpenSpec describes observable behaviour. `openspec/specs/` holds current contracts.
  Use a change in `openspec/changes/` for a new capability or a change to a contract.
  Check the implementation and tests for behaviour the specs do not cover yet.
- Backlog tracks the deliverable, owner, dependencies, acceptance criteria, plan
  and verification. Use one task per independently deliverable outcome. An internal
  refactor or a fix restoring an existing contract can use Backlog alone.
- For questions and mechanical edits, consult the relevant records and follow
  the overview's guidance on when to skip task creation.

## Working on a change

Treat the existing Phase implementation as a proof of concept. Any component
or interface may be replaced if needed. Before implementing a replacement,
present a complete implementation plan and obtain the maintainer's explicit
approval. Agreement during exploration does not authorise implementation.

1. Read the relevant Backlog guide and task. For a new change, run
   `openspec new change <name>` with a short kebab-case name. Use
   `openspec status --change <name> --json` and
   `openspec instructions <artifact> --change <name> --json` to follow the
   configured schema. Write proposed requirements in the change directory.
2. Include the Backlog ID in the proposal and group the implementation checklist
   in `tasks.md` by task ID. Link back with
   `backlog task edit <id> --add-ref openspec/changes/<name>/proposal.md`.
   Keep the execution plan in Backlog short and refer to the design and
   checklist for detail.
3. Run `openspec validate <name> --type change --strict --no-interactive`.
   Respect the requested scope and any review or approval gates. A proposal or
   a completed checklist does not grant permission to implement or archive.
4. During implementation, follow the OpenSpec apply instructions, check off
   completed steps in `tasks.md` and record progress and test evidence in
   Backlog. Check each acceptance criterion against the actual result.
5. When archiving a verified change, review its spec updates, merge them once
   through the OpenSpec archive workflow and run
   `openspec validate --all --strict --no-interactive`. Use the Backlog CLI to
   replace moved references with their actual archive paths. Keep the final
   summary and task status in Backlog.

## Development workflow

- GitHub Projects governs the roadmap and milestones.
- Backlog.md governs tasks and implementation progress.
- OpenSpec governs specifications and technical designs.
- Do not introduce competing planning systems.

## Commit messages

Use Conventional Commits for every commit, including those created by
Backlog.md. Write the subject as `<type>(<optional scope>): <description>`,
omitting the parentheses when there is no scope. For example,
`docs(rendering): record pixel-centre sampling for TASK-008`.

Check the messages of any commits created automatically during your work.
Reword your own nonconforming local commits before sharing them.

## Reviewing dependencies

- When planning non-trivial code changes, check whether a crate could solve
  the problem better or improve reliability, even if no dependency change
  was proposed. Consider numerical routines, logging and testing, for example.
- Compare the standard library, current dependencies and local code with
  suitable maintained crates. Weigh correctness, performance and maintenance
  against licence terms, transitive dependencies and the cost on each affected
  target, including Typst plugin size. Keep native-only needs out of WASM.
- Record the choice and reasoning once in the Backlog task or linked OpenSpec
  design. Keeping the current approach is a valid outcome. At milestone
  reviews, revisit deferred options and recurring gaps across tasks.

## Verification

- Run `cargo nextest run --workspace --locked` for Rust changes. For shared
  or plugin changes, also run `cargo build-wasm --locked` and exercise the
  affected exports in Typst. See `benchmarks/portrait.typ` for a rendering example.
- For performance work, measure the unchanged baseline first. Compare native
  runs and full Typst compiles separately. Keep raw trials in CSV and report
  the mean, median, sample variance, standard deviation and relevant percentiles.
  Verify output equivalence before comparing speed. See `benchmarks/README.md`.
- Validate OpenSpec edits strictly and run `backlog doctor` after changing task
  relationships. Report any checks that could not run.
- Use systematic-debugging for unexpected behaviour.
- Use test-driven-development where appropriate.
- Use verification-before-completion for implementation.
- Use property-based-testing for mathematical invariants
  and algorithmic correctness.
- Use rust-skills for Rust implementation and review.
- Do not weaken existing tests to make changes pass.
