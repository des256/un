use std::sync::RwLock;

pub trait Log: Sync {
    fn debug(&self, filename: &str, line: u32, column: u32, message: &str);
    fn info(&self, filename: &str, line: u32, column: u32, message: &str);
    fn warn(&self, filename: &str, line: u32, column: u32, message: &str);
    fn error(&self, filename: &str, line: u32, column: u32, message: &str);
    fn fatal(&self, filename: &str, line: u32, column: u32, message: &str);
}

pub struct StdoutLog;

impl Log for StdoutLog {
    fn debug(&self, filename: &str, line: u32, column: u32, message: &str) {
        println!("DEBUG: {}:{}:{}: {}", filename, line, column, message);
    }

    fn info(&self, filename: &str, line: u32, column: u32, message: &str) {
        println!("INFO: {}:{}:{}: {}", filename, line, column, message);
    }

    fn warn(&self, filename: &str, line: u32, column: u32, message: &str) {
        println!("WARN: {}:{}:{}: {}", filename, line, column, message);
    }

    fn error(&self, filename: &str, line: u32, column: u32, message: &str) {
        println!("ERROR: {}:{}:{}: {}", filename, line, column, message);
    }

    fn fatal(&self, filename: &str, line: u32, column: u32, message: &str) {
        println!("FATAL: {}:{}:{}: {}", filename, line, column, message);
    }
}

static GLOBAL_LOG: RwLock<&dyn Log> = RwLock::new(&StdoutLog);

pub fn set_log(log: &'static dyn Log) {
    *GLOBAL_LOG.write().unwrap() = log;
}

pub fn log() -> &'static dyn Log {
    *GLOBAL_LOG.read().unwrap()
}

#[cfg(debug_assertions)]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {{
        let message = ::std::format!($($arg)*);
        $crate::log().debug(file!(), line!(), column!(), &message);
    }};
}

#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {{
        let _ = ::std::format!($($arg)*);
    }};
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        let message = ::std::format!($($arg)*);
        $crate::log().info(file!(), line!(), column!(), &message);
    }};
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {{
        let message = ::std::format!($($arg)*);
        $crate::log().warn(file!(), line!(), column!(), &message);
    }};
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        let message = ::std::format!($($arg)*);
        $crate::log().error(file!(), line!(), column!(), &message);
    }};
}

#[macro_export]
macro_rules! fatal {
    ($($arg:tt)*) => {{
        let message = ::std::format!($($arg)*);
        $crate::log().fatal(file!(), line!(), column!(), &message);
        panic!("{}", message);
    }};
}
