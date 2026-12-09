//! Wannier's typed refusal for the catalogue surface:
//! a stable `WNR-*` code plus a message naming the
//! offending field, id, or value. Domain failures travel
//! to MCP clients as `isError` content carrying this code
//! (see `mcp::server`); the CLI catalogue verbs print it
//! verbatim. Malformed tool arguments are a separate
//! params failure (`WNR-PARAMS`, surfaced as `-32602`)
//! raised in `mcp::tools`, never here.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WnrError {
    pub code: &'static str,
    pub message: String,
}

impl WnrError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        WnrError {
            code,
            message: message.into(),
        }
    }

    /// A document field is unknown, missing, or ill-typed.
    pub fn field(message: impl Into<String>) -> Self {
        WnrError::new("WNR-FIELD", message)
    }

    /// The document's `format` is not one this registry serves.
    pub fn format(message: impl Into<String>) -> Self {
        WnrError::new("WNR-FORMAT", message)
    }

    /// Enrolment provenance is absent or thin.
    pub fn provenance(message: impl Into<String>) -> Self {
        WnrError::new("WNR-PROVENANCE", message)
    }

    /// A freeze hash does not match the bytes it pins.
    pub fn freeze(message: impl Into<String>) -> Self {
        WnrError::new("WNR-FREEZE", message)
    }

    /// The entry is a pending slot, not yet enrolled.
    pub fn pending(message: impl Into<String>) -> Self {
        WnrError::new("WNR-PENDING", message)
    }

    /// No catalogue entry carries the requested id.
    pub fn not_found(message: impl Into<String>) -> Self {
        WnrError::new("WNR-NOTFOUND", message)
    }

    /// The catalogue manifest itself is malformed.
    pub fn manifest(message: impl Into<String>) -> Self {
        WnrError::new("WNR-MANIFEST", message)
    }

    /// An enrolled entry already carries the id.
    pub fn duplicate(message: impl Into<String>) -> Self {
        WnrError::new("WNR-DUPLICATE", message)
    }

    /// The Bloch content label is not admissible on this side.
    pub fn label(message: impl Into<String>) -> Self {
        WnrError::new("WNR-LABEL", message)
    }

    /// A cell or document breaks its own family's law
    /// (bad wannier.yml, unrenderable template, ...).
    pub fn invalid(message: impl Into<String>) -> Self {
        WnrError::new("WNR-INVALID", message)
    }

    /// Resolve could not collect a complete answer set.
    pub fn answers(message: impl Into<String>) -> Self {
        WnrError::new("WNR-ANSWERS", message)
    }

    /// Resolve does not bind this family.
    pub fn resolve_unsupported(message: impl Into<String>) -> Self {
        WnrError::new("WNR-RESOLVE-UNSUPPORTED", message)
    }

    pub fn io(message: impl Into<String>) -> Self {
        WnrError::new("WNR-IO", message)
    }
}

impl fmt::Display for WnrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for WnrError {}

pub type WnrResult<T> = Result<T, WnrError>;

impl From<std::io::Error> for WnrError {
    fn from(e: std::io::Error) -> Self {
        WnrError::io(format!("io: {e}"))
    }
}

/// The scaffolder core's errors become catalogue `invalid`
/// refusals, except the missing-answers case, which keeps
/// its own code so resolve clients can act on it.
impl From<crate::Werr> for WnrError {
    fn from(e: crate::Werr) -> Self {
        if e.code == crate::exit::MISSING_ANSWERS {
            WnrError::answers(e.message)
        } else {
            WnrError::invalid(e.message)
        }
    }
}
