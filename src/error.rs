//! Boudoir's typed refusal: stable `BDR-*` code + a
//! message naming the offending field, id, or value.
//! Domain failures travel to the client as `isError`
//! content carrying this code (see `server.rs`); the
//! clothing family keeps its own contract codes (`GTM-*`,
//! in `garment.rs`) untouched.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BdrError {
    pub code: &'static str,
    pub message: String,
}

impl BdrError {
    pub fn new(code: &'static str, message: String) -> Self {
        BdrError { code, message }
    }

    pub fn field(message: String) -> Self {
        BdrError::new("BDR-FIELD", message)
    }

    pub fn format(message: String) -> Self {
        BdrError::new("BDR-FORMAT", message)
    }

    pub fn provenance(message: String) -> Self {
        BdrError::new("BDR-PROVENANCE", message)
    }

    pub fn freeze(message: String) -> Self {
        BdrError::new("BDR-FREEZE", message)
    }

    pub fn pending(message: String) -> Self {
        BdrError::new("BDR-PENDING", message)
    }

    pub fn not_found(message: String) -> Self {
        BdrError::new("BDR-NOTFOUND", message)
    }

    pub fn manifest(message: String) -> Self {
        BdrError::new("BDR-MANIFEST", message)
    }

    pub fn duplicate(message: String) -> Self {
        BdrError::new("BDR-DUPLICATE", message)
    }

    pub fn label(message: String) -> Self {
        BdrError::new("BDR-LABEL", message)
    }

    pub fn ache(message: String) -> Self {
        BdrError::new("BDR-ACHE", message)
    }

    pub fn io(message: String) -> Self {
        BdrError::new("BDR-IO", message)
    }
}

impl fmt::Display for BdrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for BdrError {}

pub type BdrResult<T> = Result<T, BdrError>;
