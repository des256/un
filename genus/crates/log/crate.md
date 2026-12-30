# Log Crate

## Purpose

A basic logging trait with a swappable global backend. The first backend implementation writes to stdout.

## Terms

- **backend**: An implementation of `Log` that log messages are sent to. The **global backend** is the one backend that the logging macros send to.
- **level**: The severity of a log message: one of `debug`, `info`, `warn`, `error` and `fatal`.

## Features

- There are 5 levels of logging: `debug` (debug info), `info` (regular info), `warn` (warnings), `error` (errors) and `fatal` (fatal errors).
- For each level there is a macro with `println` syntax that formats the message and sends it to the global backend.
- Each macro passes the source file name, line and column of its invocation to the backend, along with the formatted message.
- In release builds, `debug!` logs nothing; its arguments are still type-checked.
- `fatal!` sends the message to the global backend and then panics with the formatted message.
- The global backend defaults to `StdoutLog`.
- `set_log()` replaces the global backend; messages logged after the call go to the new backend.
- `log()` returns the current global backend.
- The global backend is global state and may be used and replaced from any thread.
- `StdoutLog` writes each message to stdout as one line: the level in upper case, the source file name, line and column, and the message.

## Terms

- **level**: The logging level used.
- **backend**: The logging backend.

## External Dependencies

none.
