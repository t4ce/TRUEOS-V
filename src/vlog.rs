//! Thin structured-log facade over `vsys`.

use alloc::string::String;
use core::fmt::Write as _;

pub mod level {
    pub const ERROR: u8 = 1;
    pub const WARN: u8 = 2;
    pub const INFO: u8 = 3;
    pub const DEBUG: u8 = 4;
    pub const TRACE: u8 = 5;
    pub const IMPORTANT: u8 = 6;
}

#[inline]
pub fn log(level: u8, message: impl IntoLogMessage) {
    message.emit_log(level);
}

#[inline]
pub fn log_record(level: u8, target: &str, message: impl IntoLogMessage) -> i32 {
    message.emit_log_record(level, target)
}

#[inline]
fn emit_str(level: u8, line: &str) {
    let stream = if level <= level::ERROR { 2 } else { 1 };
    crate::vsys::write_stream(stream, line.as_bytes());
    if line.as_bytes().last().copied() != Some(b'\n') {
        crate::vsys::write_stream(stream, b"\n");
    }
}

pub trait IntoLogMessage {
    fn with_log_message<R>(self, f: impl FnOnce(&str) -> R) -> R;

    #[doc(hidden)]
    #[inline]
    fn emit_log(self, level: u8)
    where
        Self: Sized,
    {
        self.with_log_message(|line| emit_str(level, line));
    }

    #[doc(hidden)]
    #[inline]
    fn emit_log_record(self, level: u8, target: &str) -> i32
    where
        Self: Sized,
    {
        self.with_log_message(|message| crate::vsys::log_record(u32::from(level), target, message))
    }
}

impl IntoLogMessage for &str {
    #[inline]
    fn with_log_message<R>(self, f: impl FnOnce(&str) -> R) -> R {
        f(self)
    }

    #[inline]
    fn emit_log(self, level: u8) {
        emit_str(level, self);
    }

    #[inline]
    fn emit_log_record(self, level: u8, target: &str) -> i32 {
        crate::vsys::log_record(u32::from(level), target, self)
    }
}

impl IntoLogMessage for core::fmt::Arguments<'_> {
    #[inline]
    fn with_log_message<R>(self, f: impl FnOnce(&str) -> R) -> R {
        let mut out = String::new();
        let _ = out.write_fmt(self);
        f(out.as_str())
    }
}
