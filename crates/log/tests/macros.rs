use std::sync::{Mutex, MutexGuard, PoisonError};

use log::Log;

/// One recorded call: (level, filename, line, column, message).
type Entry = (String, String, u32, u32, String);

/// Backend that records every call it receives.
struct Capture {
    entries: Mutex<Vec<Entry>>,
}

impl Capture {
    fn record(&self, level: &str, filename: &str, line: u32, column: u32, message: &str) {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((
                level.to_string(),
                filename.to_string(),
                line,
                column,
                message.to_string(),
            ));
    }

    fn take(&self) -> Vec<Entry> {
        std::mem::take(&mut *self.entries.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Log for Capture {
    fn debug(&self, filename: &str, line: u32, column: u32, message: &str) {
        self.record("debug", filename, line, column, message);
    }

    fn info(&self, filename: &str, line: u32, column: u32, message: &str) {
        self.record("info", filename, line, column, message);
    }

    fn warn(&self, filename: &str, line: u32, column: u32, message: &str) {
        self.record("warn", filename, line, column, message);
    }

    fn error(&self, filename: &str, line: u32, column: u32, message: &str) {
        self.record("error", filename, line, column, message);
    }

    fn fatal(&self, filename: &str, line: u32, column: u32, message: &str) {
        self.record("fatal", filename, line, column, message);
    }
}

static CAPTURE: Capture = Capture {
    entries: Mutex::new(Vec::new()),
};

/// The global backend is process-wide, so every test holds this lock from
/// installing the capture backend until it has finished asserting.
static SERIAL: Mutex<()> = Mutex::new(());

fn start() -> MutexGuard<'static, ()> {
    let guard = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    log::set_log(&CAPTURE);
    CAPTURE.take();
    guard
}

// [log.1]
#[test]
fn five_levels_reach_global_backend_as_distinct_levels() {
    let _serial = start();
    let backend = log::log();
    backend.debug("file.rs", 1, 1, "message");
    backend.info("file.rs", 1, 1, "message");
    backend.warn("file.rs", 1, 1, "message");
    backend.error("file.rs", 1, 1, "message");
    backend.fatal("file.rs", 1, 1, "message");
    let levels: Vec<String> = CAPTURE.take().into_iter().map(|entry| entry.0).collect();
    assert_eq!(levels, ["debug", "info", "warn", "error", "fatal"]);
}

// [log.2]
#[test]
fn macros_format_message_and_send_it_to_global_backend_at_their_level() {
    // `fatal!` panics, so it is only imported here to check that it exists.
    #[allow(unused_imports)]
    use log::fatal;

    let _serial = start();
    #[cfg(debug_assertions)]
    log::debug!("debug {}", 1);
    log::info!("x = {}", 42);
    log::warn!("{} and {:?}", "a", "b");
    log::error!("{}-{}", "e", 2);
    let entries = CAPTURE.take();
    let got: Vec<(&str, &str)> = entries
        .iter()
        .map(|entry| (entry.0.as_str(), entry.4.as_str()))
        .collect();
    #[cfg(debug_assertions)]
    assert_eq!(
        got,
        [
            ("debug", "debug 1"),
            ("info", "x = 42"),
            ("warn", "a and \"b\""),
            ("error", "e-2"),
        ]
    );
    #[cfg(not(debug_assertions))]
    assert_eq!(
        got,
        [
            ("info", "x = 42"),
            ("warn", "a and \"b\""),
            ("error", "e-2"),
        ]
    );
}

// [log.3]
#[test]
fn macros_pass_file_line_and_column_of_their_invocation() {
    let _serial = start();
    let first_line = line!() + 1;
    #[cfg(debug_assertions)]
    log::debug!("d");
    log::info!("i");
    log::warn!("w");
    log::error!("e");
    let entries = CAPTURE.take();
    let file = file!();
    // Invocations are indented by four spaces, so their 1-based column is 5.
    // The #[cfg(debug_assertions)] attribute occupies line first_line, so:
    //   debug! → first_line + 1, info! → first_line + 2, etc. in both profiles.
    let got: Vec<(&str, &str, u32, u32)> = entries
        .iter()
        .map(|entry| (entry.0.as_str(), entry.1.as_str(), entry.2, entry.3))
        .collect();
    #[cfg(debug_assertions)]
    assert_eq!(
        got,
        [
            ("debug", file, first_line + 1, 5),
            ("info", file, first_line + 2, 5),
            ("warn", file, first_line + 3, 5),
            ("error", file, first_line + 4, 5),
        ]
    );
    #[cfg(not(debug_assertions))]
    assert_eq!(
        got,
        [
            ("info", file, first_line + 2, 5),
            ("warn", file, first_line + 3, 5),
            ("error", file, first_line + 4, 5),
        ]
    );
}

// [log.3]
#[test]
fn fatal_macro_passes_file_line_and_column_of_its_invocation() {
    let _serial = start();
    let file = file!();
    let expected_line = line!() + 2;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        log::fatal!("loc");
    }));
    let entries = CAPTURE.take();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, "fatal");
    assert_eq!(entries[0].1, file);
    assert_eq!(entries[0].2, expected_line);
    assert!(entries[0].3 > 0);
}
