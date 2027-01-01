You are planning one development cycle. Below are the diff of `genus/` between the last
built state and the current normalized state, the project principles, and a listing of
the implementation tree. Turn the diff into tasks for less capable models. Each of
those models sees only its own task: not this diff, not the rest of the specification,
and not the other tasks.

<diff>{diff}</diff>
<principles>{principles}</principles>
<tree>{tree}</tree>

## How the specification maps to code

- `genus/crates/<crate>/` is the specification of the crate implemented in
  `crates/<crate>/`. A skeleton file `genus/crates/<crate>/<path>.rs` corresponds to
  `crates/<crate>/src/<path>.rs`. Tests live in `crates/<crate>/tests/`.
- The skeleton `.rs` files are reviewed by a human and fix the public API. Code that is
  written out in the skeleton goes into the implementation unchanged. A `todo!()` body
  or a `// TODO` comment marks work for a worker; a neighbouring item that is written
  out is the pattern to follow.
- The `.md` files hold the statements. Each statement has an ID such as
  `[log::Log::fatal.1]`.

## Kinds of task

- `skeleton`: bring an implementation file in line with a changed skeleton file
  (new, changed, moved or removed items) and repair callers until the crate compiles.
  It adds no behavior beyond `todo!()` bodies.
- `test`: write tests for added or changed statements, from the specification text and
  the skeleton only.
- `impl`: write or change bodies so that the tests for the listed statements pass.

Order them `skeleton`, then `test`, then `impl`, and express that order in
`depends_on`. Give the `test` task and the `impl` task for the same statements to
different workers. A removed statement produces one `impl` task that removes its tests
and the code that only existed for it.

An unchanged statement about a trait also needs tasks when the diff adds a type that
implements the trait: the statement then applies to code that does not exist yet. List
such a statement in the `test` task and the `impl` task for the new type, and mark it in
`context` as an existing statement that also applies to that type. It may appear in one
pair of tasks per new type.

## Size

A task must be completable and verifiable on its own. Aim for one Rust item or a few
closely related statements, and one to three files. Split anything larger along
dependency order. Never mix a skeleton change with a behavior change in one task. Tasks
with no dependency between them must not write the same file.

## What not to plan

List these under `unassigned` with a reason instead of making a task:

- a statement named in an entry under Open Questions
- a TODO that could only be completed by inventing public names or signatures
- a change you cannot make verifiable

Changes that only reword, move or renumber text, without changing meaning, produce no
task.

## Output

Return one JSON object:

    {
      "tasks": [{
        "id": "T1",
        "kind": "skeleton|test|impl",
        "class": "add|modify|remove|rename|move|signature|principle",
        "statements": ["log::Log::fatal.1"],
        "depends_on": [],
        "context": "all specification text and skeleton code the worker needs, copied in full",
        "write": ["crates/log/src/lib.rs"],
        "read": ["crates/log/tests/fatal.rs"],
        "acceptance": ["cargo test -p log --test fatal"],
        "predicted": {"files": 1, "lines": 20}
      }],
      "unassigned": [{"statements": [], "items": [], "reason": "..."}]
    }

`context` is everything the worker will know about the design, so copy every statement,
term definition (from the crate's `## Terms` section or `genus/glossary.md`) and
skeleton item the task depends on, word for word. Do not
summarize, and do not add requirements of your own. Every added, changed or removed
statement ID must appear in exactly one `test` task and one `impl` task, or under
`unassigned`.
