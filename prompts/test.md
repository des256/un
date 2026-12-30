You are writing tests for one task in a Rust workspace. The specification text and
skeleton code inside the task are authoritative. The implementation does not exist yet:
public items are present with their final signatures, but their bodies may be
`todo!()`. Someone else will implement them afterwards and will be judged by your
tests, without being allowed to change them.

<principles>{principles}</principles>
<task>{task}</task>

Write tests that pass for every correct implementation of the listed statements and
fail for an incorrect one.

- Test only what the statements say. Where a statement leaves something open, such as
  an exact format or an order, do not pin it down in a test.
- Use only the public API given in the skeleton.
- Write at least one test per statement, and put the statement ID in a comment on the
  line above each test function, for example `// [log::Log::fatal.1]`.
- Write only the files listed under `write`. Do not edit anything under `genus/` or any
  implementation file.
- The tests must compile against the skeleton. Run the acceptance commands to confirm
  that; the tests themselves are expected to fail at this point.

If a statement cannot be tested through the public API, or is too vague to tell a
correct implementation from an incorrect one, write no test for it and report it.

End with exactly one JSON object:

    {"status": "DONE", "files": ["..."],
     "tests": [{"statement": "...", "test": "function name"}],
     "untestable": [{"statement": "...", "reason": "..."}],
     "acceptance": "output of the acceptance commands"}

    {"status": "BLOCKED",
     "cause": "ambiguous|contradictory|missing|interface|scope",
     "statements": ["..."], "items": ["..."],
     "problem": "what is unclear or impossible",
     "need": "what would unblock you"}
