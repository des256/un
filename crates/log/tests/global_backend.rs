//! Integration tests for the global logging backend.
//!
//! The global backend is process-wide, so every check runs from the single
//! `#[test]` at the bottom; the test runner cannot interleave their `set_log`
//! calls. Each check installs the backend it needs before it logs.

use std::collections::BTreeSet;
use std::sync::{Barrier, Mutex, PoisonError};
use std::thread;

use log::Log;

/// A backend that records the message of every call it receives.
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

static BACKEND_A: Capture = Capture {
    messages: Mutex::new(Vec::new()),
};
static BACKEND_B: Capture = Capture {
    messages: Mutex::new(Vec::new()),
};

/// Whether `log::log()` returns `backend` itself, not a copy or a stand-in.
fn is_global_backend(backend: &'static Capture) -> bool {
    std::ptr::addr_eq(log::log() as *const dyn Log, backend as *const Capture)
}

// [log::set_log.1]
fn set_log_replaces_global_backend() {
    log::set_log(&BACKEND_A);
    assert!(is_global_backend(&BACKEND_A));

    log::set_log(&BACKEND_B);
    assert!(is_global_backend(&BACKEND_B));
    assert!(!is_global_backend(&BACKEND_A));
}

// [log::set_log.2]
fn messages_go_to_backend_set_by_latest_set_log() {
    log::set_log(&BACKEND_A);
    BACKEND_A.take();
    BACKEND_B.take();
    log::info!("first");
    assert_eq!(BACKEND_A.take(), ["first"]);
    assert!(BACKEND_B.take().is_empty());

    log::set_log(&BACKEND_B);
    log::warn!("second");
    assert_eq!(BACKEND_B.take(), ["second"]);
    assert!(BACKEND_A.take().is_empty());
}

// [log::log.1]
fn log_returns_current_global_backend() {
    log::set_log(&BACKEND_A);
    BACKEND_A.take();
    BACKEND_B.take();
    log::log().debug("lib.rs", 1, 1, "through log()");
    assert_eq!(BACKEND_A.take(), ["through log()"]);
    assert!(BACKEND_B.take().is_empty());

    log::set_log(&BACKEND_B);
    log::log().error("lib.rs", 2, 2, "through log() again");
    assert_eq!(BACKEND_B.take(), ["through log() again"]);
    assert!(BACKEND_A.take().is_empty());
}

// [log.5]
fn global_backend_is_shared_across_threads() {
    // Installed on a spawned thread, the backend is what the main thread logs to.
    thread::spawn(|| log::set_log(&BACKEND_A))
        .join()
        .expect("set_log thread panicked");
    BACKEND_A.take();
    BACKEND_B.take();
    log::info!("from main");
    assert_eq!(BACKEND_A.take(), ["from main"]);
    assert!(BACKEND_B.take().is_empty());

    // And a message logged on another thread reaches it too.
    thread::spawn(|| log::info!("from other thread"))
        .join()
        .expect("logging thread panicked");
    assert_eq!(BACKEND_A.take(), ["from other thread"]);
    assert!(BACKEND_B.take().is_empty());
}

// [log.6]
fn backend_is_used_and_replaced_from_any_thread() {
    const THREADS: usize = 4;
    const MESSAGES: usize = 100;

    log::set_log(&BACKEND_A);
    BACKEND_A.take();
    BACKEND_B.take();

    // The logging threads and the replacing thread start together, so the
    // replacement races with the logging.
    let start = Barrier::new(THREADS + 1);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for t in 0..THREADS {
            let start = &start;
            handles.push(scope.spawn(move || {
                start.wait();
                for m in 0..MESSAGES {
                    log::info!("t{t}-m{m}");
                }
            }));
        }
        handles.push(scope.spawn(|| {
            start.wait();
            log::set_log(&BACKEND_B);
        }));
        for handle in handles {
            handle.join().expect("a thread panicked");
        }
    });

    // Every message was received by one of the two backends.
    let mut received = BACKEND_A.take();
    received.extend(BACKEND_B.take());
    let received: BTreeSet<String> = received.into_iter().collect();
    let expected: BTreeSet<String> = (0..THREADS)
        .flat_map(|t| (0..MESSAGES).map(move |m| format!("t{t}-m{m}")))
        .collect();
    assert_eq!(received, expected);

    // The replacing thread has been joined, so its replacement is in effect.
    log::info!("after");
    assert_eq!(BACKEND_B.take(), ["after"]);
    assert!(BACKEND_A.take().is_empty());
}

/// Runs every statement check in turn; see the module docs for why they share one test.
#[test]
fn global_backend() {
    set_log_replaces_global_backend();
    messages_go_to_backend_set_by_latest_set_log();
    log_returns_current_global_backend();
    global_backend_is_shared_across_threads();
    backend_is_used_and_replaced_from_any_thread();
}
