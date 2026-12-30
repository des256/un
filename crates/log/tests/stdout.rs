//! Integration tests for the default global backend and `StdoutLog`.
//!
//! Stdout of the test process cannot be captured with the standard library, so
//! each check re-runs this test binary as a child process and inspects the
//! child's stdout. The child runs only the one `#[test]` named in
//! `LOG_STDOUT_TEST_CHILD`; in a normal run every child test returns at once.

use std::env;
use std::process::{Command, Output};

use log::{Log, StdoutLog};

/// Names the one child test that a child process should run.
const CHILD_ENV: &str = "LOG_STDOUT_TEST_CHILD";

const DIRECT_CHILD: &str = "child_stdout_log_direct_calls";
const DEFAULT_CHILD: &str = "child_global_backend_default";

/// Whether this process was started as the child for the test named `name`.
fn is_child_for(name: &str) -> bool {
    env::var(CHILD_ENV).is_ok_and(|value| value == name)
}

/// Runs this test binary with only the child test `name`, capturing its output.
fn run_child(name: &str) -> Output {
    Command::new(env::current_exe().expect("test binary path"))
        .args(["--exact", name, "--nocapture"])
        .env(CHILD_ENV, name)
        .output()
        .expect("failed to run the test binary as a child process")
}

/// Whether `text` is `<line>:<column>` with both parts decimal numbers.
fn is_line_and_column(text: &str) -> bool {
    match text.split_once(':') {
        Some((line, column)) => line.parse::<u32>().is_ok() && column.parse::<u32>().is_ok(),
        None => false,
    }
}

// [log::StdoutLog.1]
#[test]
fn child_stdout_log_direct_calls() {
    if !is_child_for(DIRECT_CHILD) {
        return;
    }
    let backend = StdoutLog;
    backend.debug("src/x.rs", 3, 7, "hello world");
    backend.info("src/x.rs", 3, 7, "hello world");
    backend.warn("src/x.rs", 3, 7, "hello world");
    backend.error("src/x.rs", 3, 7, "hello world");
    backend.fatal("src/x.rs", 3, 7, "hello world");
}

// [log::StdoutLog.1]
#[test]
fn stdout_log_writes_each_level_as_one_upper_case_line() {
    let output = run_child(DIRECT_CHILD);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "DEBUG: src/x.rs:3:7: hello world",
        "INFO: src/x.rs:3:7: hello world",
        "WARN: src/x.rs:3:7: hello world",
        "ERROR: src/x.rs:3:7: hello world",
        "FATAL: src/x.rs:3:7: hello world",
    ] {
        let count = stdout.lines().filter(|line| *line == expected).count();
        assert_eq!(
            count, 1,
            "expected exactly one line {expected:?} in child stdout, found {count}:\n{stdout}"
        );
    }
}

// [log.4]
#[test]
fn child_global_backend_default() {
    if !is_child_for(DEFAULT_CHILD) {
        return;
    }
    // No `set_log` call: the global backend is whatever it defaults to.
    log::warn!("from default");
}

// [log.4]
#[test]
fn global_backend_defaults_to_stdout_log() {
    let output = run_child(DEFAULT_CHILD);
    assert!(
        output.status.success(),
        "child process failed: {:?}",
        output.status
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    // The macro passes this file's name, so the line must start with it.
    let prefix = format!("WARN: {}:", file!());
    let found = stdout.lines().any(|line| {
        line.strip_prefix(prefix.as_str())
            .and_then(|rest| rest.strip_suffix(": from default"))
            .is_some_and(is_line_and_column)
    });
    assert!(
        found,
        "no line `{prefix}<line>:<column>: from default` in child stdout:\n{stdout}"
    );
}
