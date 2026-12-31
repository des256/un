# Log Crate

## Purpose

A basic logging trait with a swappable global backend. The first backend implementation writes to stdout.

## Terms

- **backend**: An implementation of `Log` that log messages are sent to. The **global backend** is the one backend that the logging macros send to.
- **level**: The severity of a log message: one of `debug`, `info`, `warn`, `error` and `fatal`.

## Features

- [log.1] There are 5 levels of logging: `debug` (debug info), `info` (regular info), `warn` (warnings), `error` (errors) and `fatal` (fatal errors).
- [log.2] For each level there is a macro with `println!` syntax that formats the message and sends it to the global backend (except `debug!` in release build).
- [log.3] Each macro (except `debug!` in release build) passes the source file name, line and column of its invocation to the global backend, along with the formatted message.
- [log::debug.1] In release builds, `debug!` logs nothing.
- [log::debug.2] In release builds, the arguments of `debug!` are still type-checked.
- [log::fatal.1] `fatal!` sends the message to the global backend and then panics with the formatted message.
- [log.4] The global backend defaults to `StdoutLog`.
- [log::set_log.1] `set_log()` replaces the global backend.
- [log::set_log.2] Messages logged after a `set_log()` call go to the new backend.
- [log::log.1] `log()` returns the current global backend.
- [log.5] The global backend is global state.
- [log.6] The global backend may be used and replaced from any thread.
- [log::StdoutLog.1] `StdoutLog` writes each message to stdout as one line formatted as `LEVEL: filename:line:column: message`, with the level in upper case.

## External Dependencies

none.
