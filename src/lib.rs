//! wannier — estate scaffolder (clean-room, per SCAFFOLDER-SPEC.md).
//!
//! Five operations: copy, update, recopy, check-update, verify.
//! Determinism (SPEC E-1) is structural: the render context is closed
//! (answers + reserved values only), serialisation is canonical
//! (sorted keys), and git interaction shells out to the system git.

pub mod answers;
pub mod catalogue;
pub mod config;
pub mod error;
pub mod gitx;
pub mod mcp;
pub mod ops;
pub mod render;
pub mod report;

use std::fmt;

/// Exit codes per SPEC E-6.3.
pub mod exit {
    pub const OK: u8 = 0;
    pub const BROKEN: u8 = 1;
    pub const DRIFT_OR_UPDATE: u8 = 2;
    pub const CONFLICTS: u8 = 3;
    pub const MISSING_ANSWERS: u8 = 4;
    pub const INVALID_TEMPLATE: u8 = 5;
    pub const FAILURE: u8 = 6;
}

/// An error carrying the process exit code the CLI should return.
#[derive(Debug)]
pub struct Werr {
    pub code: u8,
    pub message: String,
}

impl Werr {
    pub fn new(code: u8, message: impl Into<String>) -> Self {
        Werr {
            code,
            message: message.into(),
        }
    }
    pub fn failure(message: impl Into<String>) -> Self {
        Werr::new(exit::FAILURE, message)
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Werr::new(exit::INVALID_TEMPLATE, message)
    }
    pub fn broken(message: impl Into<String>) -> Self {
        Werr::new(exit::BROKEN, message)
    }
}

impl fmt::Display for Werr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for Werr {}

pub type WResult<T> = Result<T, Werr>;

impl From<std::io::Error> for Werr {
    fn from(e: std::io::Error) -> Self {
        Werr::failure(format!("io: {e}"))
    }
}

impl From<serde_yaml::Error> for Werr {
    fn from(e: serde_yaml::Error) -> Self {
        Werr::failure(format!("yaml: {e}"))
    }
}

impl From<serde_json::Error> for Werr {
    fn from(e: serde_json::Error) -> Self {
        Werr::failure(format!("json: {e}"))
    }
}
