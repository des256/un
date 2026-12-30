pub trait Log {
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

    // TODO: implement the other methods
}

pub static GLOBAL_LOG: &dyn Log = &StdoutLog;

#[cfg(debug_assertions)]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        GLOBAL_LOG.debug(file!(), line!(), column!(), format_args!($($arg)*).to_string());
    };
}

#[cfg(not(debug_assertions))]
macro_rules! debug {
    ($($arg:tt)*) => {
        // do nothing
    };
}

// TODO: implement the other macros
