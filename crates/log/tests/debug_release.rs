//! Integration tests for `debug!` in release builds.
//!
//! These checks only apply without `debug_assertions`, so they run under
//! `cargo test --release`. In a debug-profile run this file contains no tests.
//! The global backend is process-wide, so the single `#[test]` below installs
//! its capturing backend once and performs both checks in turn.

#[cfg(not(debug_assertions))]
mod release {
    use std::sync::{Mutex, PoisonError};

    use log::Log;

    /// Records the message of every call it receives, at any level.
    struct Capture {
        messages: Mutex<Vec<String>>,
    }

    impl Capture {
        fn record(&self, message: &str) {
            self.messages
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(message.to_string());
        }

        /// Returns the messages received since the previous call, and clears them.
        fn take(&self) -> Vec<String> {
            std::mem::take(&mut *self.messages.lock().unwrap_or_else(PoisonError::into_inner))
        }
    }

    impl Log for Capture {
        fn debug(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
            self.record(message);
        }

        fn info(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
            self.record(message);
        }

        fn warn(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
            self.record(message);
        }

        fn error(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
            self.record(message);
        }

        fn fatal(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
            self.record(message);
        }
    }

    static CAPTURE: Capture = Capture {
        messages: Mutex::new(Vec::new()),
    };

    // [log::debug.1]
    // [log::debug.2]
    #[test]
    #[deny(unused_variables)]
    fn debug_in_release_logs_nothing_and_type_checks_arguments() {
        log::set_log(&CAPTURE);

        // The argument must be referenced by the expansion. If `debug!` dropped
        // its arguments, `n` would be unused, and `deny` turns that into an error.
        let n: u64 = 7;
        log::debug!("value = {}", n);
        assert!(
            CAPTURE.take().is_empty(),
            "debug! reached the global backend in a release build"
        );

        // Control: the same backend receives an `info!`, so the empty result
        // above cannot be explained by a backend that was never installed.
        log::info!("control");
        assert_eq!(CAPTURE.take(), ["control"]);
    }
}
