//! Stderr logger with millisecond timestamp, level, target, and optional file location.
//!
//! Usage:
//! ```ignore
//! tiny_log::init().expect("logger already set");
//! log::info!("app started");
//! ```
//!
//! Filtering is done at **compile time** via the `log` crate's `max_level_*` features.
//! Set them in your main `Cargo.toml`:
//! ```toml
//! [features]
//! log-info = ["log/max_level_info", "log/release_max_level_info"]
//! ```
//!
//! Format:
//! - `info!` and above:  `HH:MM:SS.mmm [LEVEL] [target] message`
//! - `debug!` and below: `HH:MM:SS.mmm [LEVEL] [target] file:line — message`

use log::{LevelFilter, Log, Metadata, Record, SetLoggerError};

struct StderrLogger;

impl Log for StderrLogger {
    fn enabled(&self, _metadata: &Metadata) -> bool {
        true // actual filtering is done at compile time by `log` macros
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let ts = current_timestamp();
        let level = record.level();
        let target = record.target();
        let msg = record.args();

        // Include file & line for debug and lower
        if level <= log::Level::Debug {
            let file = record.file().unwrap_or("<unknown>");
            let line = record.line().unwrap_or(0);
            eprintln!("{ts} [{level:<5}] [{target}] {file}:{line} — {msg}");
        } else {
            eprintln!("{ts} [{level:<5}] [{target}] {msg}");
        }
    }

    fn flush(&self) {
        use std::io::Write;
        let _ = std::io::stderr().flush();
    }
}

/// Initialise the logger. Must be called once at startup.
pub fn init() -> Result<(), SetLoggerError> {
    log::set_logger(&StderrLogger)?;
    log::set_max_level(LevelFilter::Trace); // compile-time features do the real filtering
    Ok(())
}

/// Returns UTC timestamp with milliseconds: `HH:MM:SS.mmm`
fn current_timestamp() -> String {
    let now =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs();
    let ms = now.subsec_millis();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}
