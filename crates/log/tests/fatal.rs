//! Integration tests for `fatal!`.
//!
//! The global backend is process-wide, so the single `#[test]` below installs
//! its capturing backend once and performs every check in turn.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::{Mutex, PoisonError};

use log::Log;

/// Records the message of every `fatal` call it receives.
struct Capture {
    fatal: Mutex<Vec<String>>,
}

impl Capture {
    fn snapshot(&self) -> Vec<String> {
        self.fatal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Log for Capture {
    fn debug(&self, _filename: &str, _line: u32, _column: u32, _message: &str) {}

    fn info(&self, _filename: &str, _line: u32, _column: u32, _message: &str) {}

    fn warn(&self, _filename: &str, _line: u32, _column: u32, _message: &str) {}

    fn error(&self, _filename: &str, _line: u32, _column: u32, _message: &str) {}

    fn fatal(&self, _filename: &str, _line: u32, _column: u32, message: &str) {
        self.fatal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message.to_string());
    }
}

static CAPTURE: Capture = Capture {
    fatal: Mutex::new(Vec::new()),
};

/// The `fatal` messages the backend had received when the panic hook ran.
static SEEN_AT_PANIC: Mutex<Option<Vec<String>>> = Mutex::new(None);

// [log::fatal.1]
#[test]
fn fatal_sends_message_to_global_backend_then_panics() {
    log::set_log(&CAPTURE);

    // The hook runs as the panic starts, before any unwinding. It records what
    // the backend had received by then, and then defers to the default hook.
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info: &PanicHookInfo<'_>| {
        *SEEN_AT_PANIC.lock().unwrap_or_else(PoisonError::into_inner) = Some(CAPTURE.snapshot());
        previous(info);
    }));

    let result: Result<(), Box<dyn Any + Send>> =
        panic::catch_unwind(AssertUnwindSafe(|| log::fatal!("boom {}", 1)));

    let payload = result.expect_err("fatal! returned instead of panicking");
    let text = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied());
    assert_eq!(text, Some("boom 1"));

    assert_eq!(CAPTURE.snapshot(), ["boom 1"]);

    // `resume_unwind` panics without running the hook, so the ordering check
    // applies only when the hook ran.
    let seen = SEEN_AT_PANIC
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(seen) = seen {
        assert_eq!(seen, ["boom 1"]);
    }
}
