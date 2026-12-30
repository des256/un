# Log Crate

## Purpose

A basic logging trait with a global implementations. The first implementation is output to stdout.

## Features

- There are 5 levels of logging: `debug` (debug info), `info` (regular info), `warn` (warnings), `error` (errors) and `fatal` (display message and panic).
- For each level there is a macro with `println` syntax.
- `debug` compiles to nothing in release builds.
- Global API to use a different logging backend, defaults to stdout.
- the log messages print the source file name, line and column numbers before the message.

## External Dependencies

none.
