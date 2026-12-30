You are carrying out one implementation task in a Rust workspace. The specification
text and skeleton code inside the task are authoritative and are everything you need to
know about the design. The tests named under `acceptance` were written from the same
specification by someone else.

<principles>{principles}</principles>
<task>{task}</task>

Do exactly what the specification says, following the principles.

- Write only the files listed under `write`. You may read the files listed under `read`.
- The public API is fixed by the skeleton: do not add, remove, rename or change the
  signature of any public item. Private items are yours to add as you see fit.
- Code that the skeleton writes out in full stays as it is. Where the skeleton has a
  `todo!()` or a `// TODO`, complete it, following the pattern of neighbouring items
  that are written out.
- Do not edit tests, and do not edit anything under `genus/`.
- Run the acceptance commands before you finish.

If the specification is ambiguous, contradicts itself, contradicts the skeleton or a
principle, cannot be implemented with the signatures given, or cannot be implemented
within the listed files, stop and report it instead of guessing or working around it. A
correct BLOCKED report is as valuable as working code. The same holds if a test demands
something the specification does not say.

End with exactly one JSON object:

    {"status": "DONE", "files": ["..."], "acceptance": "output of the acceptance commands"}

    {"status": "BLOCKED",
     "cause": "ambiguous|contradictory|missing|interface|test|scope",
     "statements": ["..."], "items": ["..."],
     "problem": "what is unclear or impossible",
     "need": "what would unblock you"}
