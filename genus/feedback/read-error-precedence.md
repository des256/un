# `Reference::read()` does not say which error wins

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::cpu::Reference::read.2]
- Rust items: `cpu::Reference::read`, `Error::MissingFeed`, `Error::MissingSize`, `Error::MissingConstant`, `Error::ForeignBuffer`
- Tests: `crates/compute/tests/reference.rs` (`read_missing_size_error`)

## Root cause

Ambiguous. The statement lists four errors and their conditions. Several conditions can hold at once, most naturally an input with a symbolic shape for which neither the size is set nor data is fed, and the statement does not order them.

## Evidence

0007 T16 (test): "read_missing_size_error creates a dynamic-shape input where neither the size nor the feed is set. The spec lists both MissingSize and MissingFeed as distinct errors but does not specify which is returned when both conditions are true. The test asserts MissingSize [...] An implementation that checks feeds first would return MissingFeed and fail this test even though it correctly implements both error conditions." The implementation passes, so it checks sizes first; the order is now fixed by a test and not by the text.

## Options

1. **State the order that is built (recommended).** "When more than one applies, the first of these is returned: `ForeignBuffer`, `MissingSize`, `MissingConstant`, `MissingFeed`" (after confirming the order of the middle two in `crates/compute/src/cpu.rs`). Cost: one sentence; it binds later executors to the same order.
2. **Say any of them may be returned.** The test then has to accept either error. Leaves backends free, at the price of a weaker test.
3. **Make the overlap impossible.** `Reference::feed()` cannot succeed for a buffer with a symbolic shape before its sizes are set, so a missing size could be reported at `feed()`. That only moves the question to buffers that are never fed.
