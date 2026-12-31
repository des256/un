# `debug!` in release builds contradicts "every macro sends to the global backend"

Cycle: 0001

## Involved

- Statements: [log.2], [log.3], [log::debug.1]
- Rust items: `log::debug!` (both `cfg` variants in `genus/crates/log/lib.rs`)
- Tests: `crates/log/tests/macros.rs`

## Root cause

Contradictory. [log.2] and [log.3] make a claim about every level's macro without exception. [log::debug.1] says `debug!` logs nothing in release builds. Read literally, no implementation satisfies all three in a release build. The skeleton follows [log::debug.1].

## Evidence

`cargo test --workspace --release` fails in two tests that were written from [log.2] and [log.3] (`cycles/0001/integration.txt`):

    test macros_format_message_and_send_it_to_global_backend_at_their_level ... FAILED
      left: [("info", "x = 42"), ("warn", "a and \"b\""), ("error", "e-2")]
     right: [("debug", "debug 1"), ("info", "x = 42"), ("warn", "a and \"b\""), ("error", "e-2")]
    test macros_pass_file_line_and_column_of_their_invocation ... FAILED

The debug profile passes, and no acceptance command of T2 or T7 used the release profile, so every task finished DONE.

Three workers saw the problem and said so in prose, outside the JSON report:

- T2 (test): "the `debug!` assertions need the debug profile, as the task specified. Under `--release` the `log.2` and `log.3` tests will fail."
- T7 (impl): "[log.2] says every macro sends to the global backend, but the `debug!` variant in `lib.rs` under `cfg(not(debug_assertions))` only formats and discards the message. [...] Either the spec should state that `debug!` is compiled out in release builds, or the `cfg` split should be removed. I did not pick one because `lib.rs` is the authoritative contract for this task."
- T11 (impl): "`cargo test -p log --release` fails in `tests/macros.rs` [...] The fix belongs in the test file, which I'm not allowed to edit, so I've left it."

## Options

1. **Scope [log.2] and [log.3] (recommended).** Add the exception to the statements, for example "... except `debug!` in release builds (see [log::debug.1])". The skeleton stays as it is. The next cycle sees two modified statements and plans one test task that gates the `debug!` expectations in `macros.rs` on `debug_assertions`. Cost: two statements get slightly longer.
2. **Drop the release behavior.** Remove [log::debug.1] and [log::debug.2] and the `cfg` split in the skeleton, so `debug!` always logs. The statements become uniform and the existing tests pass in both profiles; `debug_release.rs` is removed. Cost: debug logging is no longer free in release builds, which was the point of the split.
3. **Leave the statements, fix only the tests.** Gate the tests by hand. Cheapest now, but the contradiction stays in the text, and the next test worker reading [log.2] alone will write the same failing test again.
