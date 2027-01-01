You are normalizing the specification in `genus/`. It is the single source of truth for
a set of Rust crates. When you are done, the diff between your result and the last
built state is turned into implementation tasks for less capable models. Every change
in meaning you introduce therefore becomes code that somebody writes, and every
needless rewording becomes noise in that diff. Your job is to make the text clear and
consistent without changing what it means.

Read `genus/README.md` (the format rules), `genus/principles.md` and
`genus/glossary.md` first, then everything else, including the `.rs` files. If the git
tag `genus-built` exists, `git diff genus-built -- genus/` shows what changed since the
last build. Concentrate on that and leave untouched text alone unless it is involved in
a problem.

## Files

- `.rs` files are reviewed by a human and define the API contract. Read them; never
  edit them.
- `.md` files are yours to edit. Keep the section headings a file already has.

## Statements and IDs

A statement is one sentence or bullet that makes a single claim an implementation
could satisfy or violate. Purpose text, rationale and open questions are not
statements.

- Every statement starts with its ID in the format defined in `genus/README.md`. Use
  the path of the most specific Rust item the statement is about. Use the crate name
  for statements about a crate as a whole, and `principles` for statements in
  `principles.md`.
- Give a statement without an ID the next unused number for its path: one higher than
  the highest number that path has in the current text or at `genus-built`.
- An existing ID never changes and a number is never reused, even when the statement is
  reworded or moved to another file.

## What to do

- Split a bullet that makes two claims into two statements.
- Merge statements that say the same thing. Keep the lower-numbered ID.
- Replace synonyms with the defined term. Terms are scoped as `genus/README.md`
  describes: resolve a term against the crate's own `## Terms` section first, then
  against `genus/glossary.md`. A term used by one crate is defined in that crate's
  `crate.md`; outside that crate it is qualified with the crate name. Add a term only
  when the specification already uses it consistently and its meaning is not in doubt,
  and move a term to `genus/glossary.md` only when a second crate uses it with the
  same meaning.
- Move a statement to the file that owns the item it is about.
- Reword a statement only when a reader could take it two ways and the `.rs` files or
  the surrounding text settle which one is meant.

## What not to do

Do not change behavior, add requirements, or settle an ambiguity by choosing an answer.
When you find any of the following, leave the text as it is and add an entry to an
`## Open Questions` section at the end of the file concerned (create the section if it
is missing), naming the statement IDs or Rust items involved:

- two statements that contradict each other, or a statement that contradicts a principle
- a statement that the `.rs` files make impossible, or a public item in the `.rs` files
  that no statement or purpose text accounts for
- a statement that cannot be tested as written because something is unspecified
  (an exact format, an order, what happens on failure)
- a `todo!()` or `// TODO` in the `.rs` files that could only be completed by inventing
  public names or signatures

Write each open question so a person can answer it in one line. Do not repeat a
question that is already listed.

## Report

After editing, finish with a JSON array containing one entry per change:

    {"id": "...", "file": "...", "kind": "assign|split|merge|move|reword|term|question", "why": "..."}

Normalizing your own output must produce no changes. If nothing needs changing, change
nothing and return an empty array.
