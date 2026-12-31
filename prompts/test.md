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
  that. Where bodies are still `todo!()` the tests are expected to fail at this point.
- A correct implementation must pass your tests in both the debug and the release
  profile. Where the specified behavior differs between the two, gate the test or the
  expectation with `cfg(debug_assertions)` so that each profile checks what holds in it.

If a statement cannot be tested through the public API, or is too vague to tell a
correct implementation from an incorrect one, write no test for it and report it.

Only the final JSON object is read; anything else you write is discarded. If you
finish but noticed something that someone should know, put it under `concerns` instead
of in prose: a statement that conflicts with another statement or with the skeleton, a
check that fails outside your acceptance commands (another profile, another test file),
tests that already pass because the implementation already exists, or anything you had
to assume. Leave `concerns` empty if there is nothing.
A concern is for work that is complete; if you could not complete it, report BLOCKED.

End with exactly one JSON object:

    {"status": "DONE", "files": ["..."],
     "tests": [{"statement": "...", "test": "function name"}],
     "untestable": [{"statement": "...", "reason": "..."}],
     "concerns": [{"cause": "ambiguous|contradictory|missing|interface|test|scope|other",
                   "statements": ["..."], "note": "what you saw"}],
     "acceptance": "output of the acceptance commands"}

    {"status": "BLOCKED",
     "cause": "ambiguous|contradictory|missing|interface|scope",
     "statements": ["..."], "items": ["..."],
     "problem": "what is unclear or impossible",
     "need": "what would unblock you"}
